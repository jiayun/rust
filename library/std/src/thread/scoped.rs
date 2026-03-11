use super::Result;
use super::builder::Builder;
use super::current::current_or_unnamed;
use super::lifecycle::{JoinInner, spawn_unchecked};
use super::thread::Thread;
use crate::marker::PhantomData;
use crate::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use crate::sync::Arc;
use crate::sync::atomic::{Atomic, AtomicBool, AtomicUsize, Ordering};
use crate::{fmt, io};

/// 用於建立有範圍執行緒的範圍。
///
/// 詳情請參閱 [`scope`]。
#[stable(feature = "scoped_threads", since = "1.63.0")]
pub struct Scope<'scope, 'env: 'scope> {
    data: Arc<ScopeData>,
    /// 對 'scope 的不變性，以確保 'scope 不能縮短，
    /// 這對於健全性是必要的。
    ///
    /// 沒有不變性，以下程式碼會編譯通過但不健全：
    ///
    /// ```compile_fail,E0373
    /// std::thread::scope(|s| {
    ///     s.spawn(|| {
    ///         let a = String::from("abcd");
    ///         s.spawn(|| println!("{a:?}")); // might run after `a` is dropped
    ///     });
    /// });
    /// ```
    scope: PhantomData<&'scope mut &'scope ()>,
    env: PhantomData<&'env mut &'env ()>,
}

/// 等待有範圍執行緒完成（阻塞直到其終止）的擁有權。
///
/// 詳情請參閱 [`Scope::spawn`]。
#[stable(feature = "scoped_threads", since = "1.63.0")]
pub struct ScopedJoinHandle<'scope, T>(JoinInner<'scope, T>);

pub(super) struct ScopeData {
    num_running_threads: Atomic<usize>,
    a_thread_panicked: Atomic<bool>,
    main_thread: Thread,
}

impl ScopeData {
    pub(super) fn increment_num_running_threads(&self) {
        // We check for 'overflow' with usize::MAX / 2, to make sure there's no
        // chance it overflows to 0, which would result in unsoundness.
        if self.num_running_threads.fetch_add(1, Ordering::Relaxed) > usize::MAX / 2 {
            // This can only reasonably happen by mem::forget()'ing a lot of ScopedJoinHandles.
            self.overflow();
        }
    }

    #[cold]
    fn overflow(&self) {
        self.decrement_num_running_threads(false);
        panic!("too many running threads in thread scope");
    }

    pub(super) fn decrement_num_running_threads(&self, panic: bool) {
        if panic {
            self.a_thread_panicked.store(true, Ordering::Relaxed);
        }
        if self.num_running_threads.fetch_sub(1, Ordering::Release) == 1 {
            self.main_thread.unpark();
        }
    }
}

/// 建立一個用於建立有範圍執行緒的範圍。
///
/// 傳遞給 `scope` 的函式將收到一個 [`Scope`] 物件，
/// 透過該物件可以[建立][`Scope::spawn`]有範圍的執行緒。
///
/// 與非有範圍執行緒不同，有範圍執行緒可以借用非 `'static` 資料，
/// 因為範圍保證所有執行緒都將在範圍結束時被 join。
///
/// 在範圍內建立但未手動 join 的所有執行緒
/// 將在此函式回傳之前自動被 join。
///
/// # Panics
///
/// 如果任何自動 join 的執行緒 panic，此函式將 panic。
///
/// 如果你想處理建立的執行緒的 panic，
/// 請在範圍結束之前 [`join`][ScopedJoinHandle::join] 它們。
///
/// # Example
///
/// ```
/// use std::thread;
///
/// let mut a = vec![1, 2, 3];
/// let mut x = 0;
///
/// thread::scope(|s| {
///     s.spawn(|| {
///         println!("hello from the first scoped thread");
///         // We can borrow `a` here.
///         dbg!(&a);
///     });
///     s.spawn(|| {
///         println!("hello from the second scoped thread");
///         // We can even mutably borrow `x` here,
///         // because no other threads are using it.
///         x += a[0] + a[2];
///     });
///     println!("hello from the main thread");
/// });
///
/// // After the scope, we can modify and access our variables again:
/// a.push(4);
/// assert_eq!(x, a.len());
/// ```
///
/// # 生命週期
///
/// 有範圍執行緒涉及兩個生命週期：`'scope` 和 `'env`。
///
/// `'scope` 生命週期代表範圍本身的生命週期。
/// 也就是說：可以建立新的有範圍執行緒的時間，
/// 以及它們可能仍在執行的時間。
/// 一旦這個生命週期結束，所有有範圍的執行緒都會被 join。
/// 這個生命週期在 `scope` 函式中、在 `f`（`scope` 的引數）開始之前開始。
/// 它在 `f` 回傳且所有有範圍執行緒都已 join 後、但在 `scope` 回傳之前結束。
///
/// `'env` 生命週期代表有範圍執行緒借用的任何內容的生命週期。
/// 這個生命週期必須比對 `scope` 的呼叫更長，因此不能比 `'scope` 更短。
/// 它可以與對 `scope` 的呼叫一樣短，這意味著任何在此呼叫之後存在的內容，
/// 例如在範圍之前定義的局部變數，都可以被有範圍執行緒借用。
///
/// `'env: 'scope` 限制是 `Scope` 型別定義的一部分。
#[track_caller]
#[stable(feature = "scoped_threads", since = "1.63.0")]
pub fn scope<'env, F, T>(f: F) -> T
where
    F: for<'scope> FnOnce(&'scope Scope<'scope, 'env>) -> T,
{
    // We put the `ScopeData` into an `Arc` so that other threads can finish their
    // `decrement_num_running_threads` even after this function returns.
    let scope = Scope {
        data: Arc::new(ScopeData {
            num_running_threads: AtomicUsize::new(0),
            main_thread: current_or_unnamed(),
            a_thread_panicked: AtomicBool::new(false),
        }),
        env: PhantomData,
        scope: PhantomData,
    };

    // Run `f`, but catch panics so we can make sure to wait for all the threads to join.
    let result = catch_unwind(AssertUnwindSafe(|| f(&scope)));

    // Wait until all the threads are finished.
    while scope.data.num_running_threads.load(Ordering::Acquire) != 0 {
        // SAFETY: this is the main thread, the handle belongs to us.
        unsafe { scope.data.main_thread.park() };
    }

    // Throw any panic from `f`, or the return value of `f` if no thread panicked.
    match result {
        Err(e) => resume_unwind(e),
        Ok(_) if scope.data.a_thread_panicked.load(Ordering::Relaxed) => {
            panic!("a scoped thread panicked")
        }
        Ok(result) => result,
    }
}

impl<'scope, 'env> Scope<'scope, 'env> {
    /// 在範圍內建立新執行緒，並回傳其 [`ScopedJoinHandle`]。
    ///
    /// 與非有範圍執行緒不同，使用此函式建立的執行緒可以
    /// 從範圍外借用非 `'static` 資料。詳情請參閱 [`scope`]。
    ///
    /// join handle 提供了一個 [`join`] 方法，可用於等待所建立的執行緒完成。
    /// 如果所建立的執行緒 panic，[`join`] 將回傳包含 panic 有效載荷的 [`Err`]。
    ///
    /// 如果 join handle 被丟棄，所建立的執行緒將在範圍結束時隱式地被 join。
    /// 在這種情況下，如果所建立的執行緒 panic，[`scope`] 將
    /// 在所有執行緒都被 join 後 panic。
    ///
    /// 這個函式使用 [`Builder`] 的預設參數建立執行緒。
    /// 若要指定新執行緒的堆疊大小或名稱，請使用 [`Builder::spawn_scoped`]。
    ///
    /// # Panics
    ///
    /// 如果作業系統建立執行緒失敗則 panic；使用 [`Builder::spawn_scoped`]
    /// 可以從此類錯誤中恢復。
    ///
    /// [`join`]: ScopedJoinHandle::join
    #[stable(feature = "scoped_threads", since = "1.63.0")]
    pub fn spawn<F, T>(&'scope self, f: F) -> ScopedJoinHandle<'scope, T>
    where
        F: FnOnce() -> T + Send + 'scope,
        T: Send + 'scope,
    {
        Builder::new().spawn_scoped(self, f).expect("failed to spawn thread")
    }
}

impl Builder {
    /// 使用透過此 `Builder` 設定的設定建立新的有範圍執行緒。
    ///
    /// 與 [`Scope::spawn`] 不同，此方法回傳 [`io::Result`] 以
    /// 捕獲在作業系統層面建立執行緒失敗的情況。
    ///
    /// # Panics
    ///
    /// 如果設定了執行緒名稱且包含空位元組，則 panic。
    ///
    /// # Example
    ///
    /// ```
    /// use std::thread;
    ///
    /// let mut a = vec![1, 2, 3];
    /// let mut x = 0;
    ///
    /// thread::scope(|s| {
    ///     thread::Builder::new()
    ///         .name("first".to_string())
    ///         .spawn_scoped(s, ||
    ///     {
    ///         println!("hello from the {:?} scoped thread", thread::current().name());
    ///         // We can borrow `a` here.
    ///         dbg!(&a);
    ///     })
    ///     .unwrap();
    ///     thread::Builder::new()
    ///         .name("second".to_string())
    ///         .spawn_scoped(s, ||
    ///     {
    ///         println!("hello from the {:?} scoped thread", thread::current().name());
    ///         // We can even mutably borrow `x` here,
    ///         // because no other threads are using it.
    ///         x += a[0] + a[2];
    ///     })
    ///     .unwrap();
    ///     println!("hello from the main thread");
    /// });
    ///
    /// // After the scope, we can modify and access our variables again:
    /// a.push(4);
    /// assert_eq!(x, a.len());
    /// ```
    #[stable(feature = "scoped_threads", since = "1.63.0")]
    pub fn spawn_scoped<'scope, 'env, F, T>(
        self,
        scope: &'scope Scope<'scope, 'env>,
        f: F,
    ) -> io::Result<ScopedJoinHandle<'scope, T>>
    where
        F: FnOnce() -> T + Send + 'scope,
        T: Send + 'scope,
    {
        let Builder { name, stack_size, no_hooks } = self;
        Ok(ScopedJoinHandle(unsafe {
            spawn_unchecked(name, stack_size, no_hooks, Some(scope.data.clone()), f)
        }?))
    }
}

impl<'scope, T> ScopedJoinHandle<'scope, T> {
    /// 提取底層執行緒的 handle。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// thread::scope(|s| {
    ///     let t = s.spawn(|| {
    ///         println!("hello");
    ///     });
    ///     println!("thread id: {:?}", t.thread().id());
    /// });
    /// ```
    #[must_use]
    #[stable(feature = "scoped_threads", since = "1.63.0")]
    pub fn thread(&self) -> &Thread {
        self.0.thread()
    }

    /// 等待關聯的執行緒完成。
    ///
    /// 如果關聯的執行緒已完成，此函式將立即回傳。
    ///
    /// 以[原子記憶體排序]術語來說，關聯執行緒的完成
    /// 與此函式的回傳同步。
    /// 換句話說，該執行緒執行的所有操作
    /// [發生在](https://doc.rust-lang.org/nomicon/atomics.html#data-accesses)
    /// `join` 回傳後發生的所有操作之前。
    ///
    /// 如果關聯的執行緒 panic，則回傳包含 panic 有效載荷的 [`Err`]。
    ///
    /// [原子記憶體排序]: crate::sync::atomic
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// thread::scope(|s| {
    ///     let t = s.spawn(|| {
    ///         panic!("oh no");
    ///     });
    ///     assert!(t.join().is_err());
    /// });
    /// ```
    #[stable(feature = "scoped_threads", since = "1.63.0")]
    pub fn join(self) -> Result<T> {
        self.0.join()
    }

    /// 檢查關聯的執行緒是否已完成執行其主函式。
    ///
    /// `is_finished` 支援實作非阻塞的 join 操作，透過檢查
    /// `is_finished`，並在其回傳 `true` 時呼叫 `join`。此函式不阻塞。若要
    /// 阻塞等待執行緒完成，請使用 [`join`][Self::join]。
    ///
    /// 在執行緒的主函式回傳後、但執行緒本身停止執行之前，
    /// 這可能在短暫的時間內回傳 `true`。
    /// 但是，一旦回傳 `true`，可以預期 [`join`][Self::join]
    /// 會快速回傳，而不會長時間阻塞。
    #[stable(feature = "scoped_threads", since = "1.63.0")]
    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }
}

#[stable(feature = "scoped_threads", since = "1.63.0")]
impl fmt::Debug for Scope<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scope")
            .field("num_running_threads", &self.data.num_running_threads.load(Ordering::Relaxed))
            .field("a_thread_panicked", &self.data.a_thread_panicked.load(Ordering::Relaxed))
            .field("main_thread", &self.data.main_thread)
            .finish_non_exhaustive()
    }
}

#[stable(feature = "scoped_threads", since = "1.63.0")]
impl<'scope, T> fmt::Debug for ScopedJoinHandle<'scope, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScopedJoinHandle").finish_non_exhaustive()
    }
}
