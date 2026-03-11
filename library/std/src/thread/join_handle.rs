use super::Result;
use super::lifecycle::JoinInner;
use super::thread::Thread;
use crate::fmt;
use crate::sys::{AsInner, IntoInner, thread as imp};

/// 等待執行緒完成（阻塞直到其終止）的擁有權。
///
/// 當 `JoinHandle` 被丟棄時，關聯的執行緒會被*分離*，
/// 這意味著不再有任何執行緒 handle，也無法對其執行 `join`。
///
/// 由於平台限制，無法對此 handle 進行 [`Clone`]：
/// join 執行緒的能力是唯一擁有的權限。
///
/// 這個 `struct` 由 [`thread::spawn`] 函式和
/// [`thread::Builder::spawn`] 方法建立。
///
/// # 範例
///
/// 從 [`thread::spawn`] 建立：
///
/// ```
/// use std::thread;
///
/// let join_handle: thread::JoinHandle<_> = thread::spawn(|| {
///     // some work here
/// });
/// ```
///
/// 從 [`thread::Builder::spawn`] 建立：
///
/// ```
/// use std::thread;
///
/// let builder = thread::Builder::new();
///
/// let join_handle: thread::JoinHandle<_> = builder.spawn(|| {
///     // some work here
/// }).unwrap();
/// ```
///
/// 執行緒被分離並比建立它的執行緒存活更久：
///
/// ```no_run
/// use std::thread;
/// use std::time::Duration;
///
/// let original_thread = thread::spawn(|| {
///     let _detached_thread = thread::spawn(|| {
///         // Here we sleep to make sure that the first thread returns before.
///         thread::sleep(Duration::from_millis(10));
///         // This will be called, even though the JoinHandle is dropped.
///         println!("♫ Still alive ♫");
///     });
/// });
///
/// original_thread.join().expect("The thread being joined has panicked");
/// println!("Original thread is joined.");
///
/// // We make sure that the new thread has time to run, before the main
/// // thread returns.
///
/// thread::sleep(Duration::from_millis(1000));
/// ```
///
/// [`thread::Builder::spawn`]: super::Builder::spawn
/// [`thread::spawn`]: super::spawn
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(target_os = "teeos", must_use)]
pub struct JoinHandle<T>(pub(super) JoinInner<'static, T>);

#[stable(feature = "joinhandle_impl_send_sync", since = "1.29.0")]
unsafe impl<T> Send for JoinHandle<T> {}
#[stable(feature = "joinhandle_impl_send_sync", since = "1.29.0")]
unsafe impl<T> Sync for JoinHandle<T> {}

impl<T> JoinHandle<T> {
    /// 提取底層執行緒的 handle。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// let builder = thread::Builder::new();
    ///
    /// let join_handle: thread::JoinHandle<_> = builder.spawn(|| {
    ///     // some work here
    /// }).unwrap();
    ///
    /// let thread = join_handle.thread();
    /// println!("thread id: {:?}", thread.id());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    pub fn thread(&self) -> &Thread {
        self.0.thread()
    }

    /// 等待關聯的執行緒完成。
    ///
    /// 如果關聯的執行緒已完成，此函式將立即回傳。
    ///
    /// 以[原子記憶體排序]術語來說，關聯執行緒的完成
    /// 與此函式的回傳同步。換句話說，該執行緒執行的所有操作
    /// [發生在](https://doc.rust-lang.org/nomicon/atomics.html#data-accesses)
    /// `join` 回傳後發生的所有操作之前。
    ///
    /// 如果關聯的執行緒 panic，則回傳包含傳遞給
    /// [`panic!`] 的參數的 [`Err`]（不過請參閱下面的備註）。
    ///
    /// [`Err`]: crate::result::Result::Err
    /// [原子記憶體排序]: crate::sync::atomic
    ///
    /// # Panics
    ///
    /// 在某些平台上，如果執行緒嘗試 join 自身，此函式可能 panic，
    /// 或者可能以其他方式與 join 執行緒產生死鎖。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// let builder = thread::Builder::new();
    ///
    /// let join_handle: thread::JoinHandle<_> = builder.spawn(|| {
    ///     // some work here
    /// }).unwrap();
    /// join_handle.join().expect("Couldn't join on the associated thread");
    /// ```
    ///
    /// # Notes
    ///
    /// 如果「外部」展開操作（例如從 C++ 程式碼拋出的例外，
    /// 或在以不同執行環境編譯或連結的 Rust 程式碼中的 `panic!`）
    /// 展開到執行緒根部，行程可能會中止；請參閱 [`thread::spawn`] 上的 Notes。
    /// 如果行程未中止，此函式將回傳包含不透明型別的 `Result::Err`。
    ///
    /// [`catch_unwind`]: ../../std/panic/fn.catch_unwind.html
    /// [`thread::spawn`]: super::spawn
    #[stable(feature = "rust1", since = "1.0.0")]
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
    #[stable(feature = "thread_is_running", since = "1.61.0")]
    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }
}

impl<T> AsInner<imp::Thread> for JoinHandle<T> {
    fn as_inner(&self) -> &imp::Thread {
        self.0.as_inner()
    }
}

impl<T> IntoInner<imp::Thread> for JoinHandle<T> {
    fn into_inner(self) -> imp::Thread {
        self.0.into_inner()
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl<T> fmt::Debug for JoinHandle<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JoinHandle").finish_non_exhaustive()
    }
}
