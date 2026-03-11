use crate::cell::UnsafeCell;
use crate::fmt;
use crate::marker::PhantomData;
use crate::mem::{self, ManuallyDrop};
use crate::ops::{Deref, DerefMut};
use crate::ptr::NonNull;
use crate::sync::{LockResult, PoisonError, TryLockError, TryLockResult, poison};
use crate::sys::sync as sys;

/// 一種用於保護共享資料的互斥原語
///
/// 此互斥鎖會阻塞等待鎖定變為可用的執行緒。
/// 互斥鎖可透過 [`new`] 建構子建立。每個互斥鎖有一個型別參數，
/// 代表它所保護的資料。資料只能透過 [`lock`] 和 [`try_lock`] 回傳的
/// RAII 守衛來存取，這保證資料只在互斥鎖被鎖定時才能被存取。
///
/// # 中毒
///
/// 此模組中的互斥鎖實作了一種稱為「中毒」的策略，當互斥鎖
/// 識別到持有它的執行緒發生了 panic 時，它就會中毒。
///
/// 一旦互斥鎖中毒，預設情況下所有其他執行緒都無法存取資料，
/// 因為這些資料可能已受到污染（某些不變條件未被維護）。對於
/// 互斥鎖而言，這表示 [`lock`] 和 [`try_lock`] 方法會回傳一個
/// [`Result`]，指示互斥鎖是否已中毒。大多數互斥鎖的使用
/// 只會對這些結果呼叫 [`unwrap()`]，將 panic 傳播至各執行緒，
/// 以確保不會觀察到可能無效的不變條件。
///
/// 中毒只是建議性的：[`PoisonError`] 型別有一個 [`into_inner`]
/// 方法，它將回傳在成功鎖定時本應回傳的守衛。這允許存取資料，
/// 即使鎖定已中毒。
///
/// 此外，panic 偵測並不理想，因此即使是未中毒的互斥鎖也需要
/// 謹慎處理，因為某些 panic 可能已被跳過。
/// 以下是可能發生這種情況的非完整列表：
///
/// - 如果在 panic 進行中鎖定互斥鎖（例如在 [`Drop`]
///   實作或 [panic hook] 中），在持有鎖定的情況下第二次 panic
///   將使互斥鎖保持未中毒狀態。請注意，雖然雙重 panic 通常會
///   中止程式，但 [`catch_unwind`] 可以防止這種情況。
///
/// - 跨不同 panic 上下文鎖定和解鎖互斥鎖（例如透過在
///   [`Drop::drop`] 中將守衛儲存到 [`Cell`] 並在外部存取，
///   或反之），可能會以意外的方式影響中毒狀態。
///
/// - 外部例外目前不會觸發中毒，即使沒有其他 panic 也是如此。
///
/// 雖然這在實際程式碼中很少發生，但 `unsafe` 程式碼不能依賴
/// 中毒來保證健全性，因為中毒的行為可能取決於外部上下文。
/// 以下是**錯誤**使用中毒的範例：
///
/// ```rust
/// use std::sync::Mutex;
///
/// struct MutexBox<T> {
///     data: Mutex<*mut T>,
/// }
///
/// impl<T> MutexBox<T> {
///     pub fn new(value: T) -> Self {
///         Self {
///             data: Mutex::new(Box::into_raw(Box::new(value))),
///         }
///     }
///
///     pub fn replace_with(&self, f: impl FnOnce(T) -> T) {
///         let ptr = self.data.lock().expect("poisoned");
///         // While `f` is running, the data is moved out of `*ptr`. If `f`
///         // panics, `*ptr` keeps pointing at a dropped value. The intention
///         // is that this will poison the mutex, so the following calls to
///         // `replace_with` will panic without reading `*ptr`. But since
///         // poisoning is not guaranteed to occur if this is run from a panic
///         // hook, this can lead to use-after-free.
///         unsafe {
///             (*ptr).write(f((*ptr).read()));
///         }
///     }
/// }
/// ```
///
/// [`new`]: Self::new
/// [`lock`]: Self::lock
/// [`try_lock`]: Self::try_lock
/// [`unwrap()`]: Result::unwrap
/// [`PoisonError`]: super::PoisonError
/// [`into_inner`]: super::PoisonError::into_inner
/// [panic hook]: crate::panic::set_hook
/// [`catch_unwind`]: crate::panic::catch_unwind
/// [`Cell`]: crate::cell::Cell
///
/// # 範例
///
/// ```
/// use std::sync::{Arc, Mutex};
/// use std::thread;
/// use std::sync::mpsc::channel;
///
/// const N: usize = 10;
///
/// // Spawn a few threads to increment a shared variable (non-atomically), and
/// // let the main thread know once all increments are done.
/// //
/// // Here we're using an Arc to share memory among threads, and the data inside
/// // the Arc is protected with a mutex.
/// let data = Arc::new(Mutex::new(0));
///
/// let (tx, rx) = channel();
/// for _ in 0..N {
///     let (data, tx) = (Arc::clone(&data), tx.clone());
///     thread::spawn(move || {
///         // The shared state can only be accessed once the lock is held.
///         // Our non-atomic increment is safe because we're the only thread
///         // which can access the shared state when the lock is held.
///         //
///         // We unwrap() the return value to assert that we are not expecting
///         // threads to ever fail while holding the lock.
///         let mut data = data.lock().unwrap();
///         *data += 1;
///         if *data == N {
///             tx.send(()).unwrap();
///         }
///         // the lock is unlocked here when `data` goes out of scope.
///     });
/// }
///
/// rx.recv().unwrap();
/// ```
///
/// 從已中毒的互斥鎖中恢復：
///
/// ```
/// use std::sync::{Arc, Mutex};
/// use std::thread;
///
/// let lock = Arc::new(Mutex::new(0_u32));
/// let lock2 = Arc::clone(&lock);
///
/// let _ = thread::spawn(move || -> () {
///     // This thread will acquire the mutex first, unwrapping the result of
///     // `lock` because the lock has not been poisoned.
///     let _guard = lock2.lock().unwrap();
///
///     // This panic while holding the lock (`_guard` is in scope) will poison
///     // the mutex.
///     panic!();
/// }).join();
///
/// // The lock is poisoned by this point, but the returned result can be
/// // pattern matched on to return the underlying guard on both branches.
/// let mut guard = match lock.lock() {
///     Ok(guard) => guard,
///     Err(poisoned) => poisoned.into_inner(),
/// };
///
/// *guard += 1;
/// ```
///
/// 若要在封閉作用域結束前提前解鎖互斥鎖守衛，
/// 可以建立一個內部作用域或手動 drop 守衛。
///
/// ```
/// use std::sync::{Arc, Mutex};
/// use std::thread;
///
/// const N: usize = 3;
///
/// let data_mutex = Arc::new(Mutex::new(vec![1, 2, 3, 4]));
/// let res_mutex = Arc::new(Mutex::new(0));
///
/// let mut threads = Vec::with_capacity(N);
/// (0..N).for_each(|_| {
///     let data_mutex_clone = Arc::clone(&data_mutex);
///     let res_mutex_clone = Arc::clone(&res_mutex);
///
///     threads.push(thread::spawn(move || {
///         // Here we use a block to limit the lifetime of the lock guard.
///         let result = {
///             let mut data = data_mutex_clone.lock().unwrap();
///             // This is the result of some important and long-ish work.
///             let result = data.iter().fold(0, |acc, x| acc + x * 2);
///             data.push(result);
///             result
///             // The mutex guard gets dropped here, together with any other values
///             // created in the critical section.
///         };
///         // The guard created here is a temporary dropped at the end of the statement, i.e.
///         // the lock would not remain being held even if the thread did some additional work.
///         *res_mutex_clone.lock().unwrap() += result;
///     }));
/// });
///
/// let mut data = data_mutex.lock().unwrap();
/// // This is the result of some important and long-ish work.
/// let result = data.iter().fold(0, |acc, x| acc + x * 2);
/// data.push(result);
/// // We drop the `data` explicitly because it's not necessary anymore and the
/// // thread still has work to do. This allows other threads to start working on
/// // the data immediately, without waiting for the rest of the unrelated work
/// // to be done here.
/// //
/// // It's even more important here than in the threads because we `.join` the
/// // threads after that. If we had not dropped the mutex guard, a thread could
/// // be waiting forever for it, causing a deadlock.
/// // As in the threads, a block could have been used instead of calling the
/// // `drop` function.
/// drop(data);
/// // Here the mutex guard is not assigned to a variable and so, even if the
/// // scope does not end after this line, the mutex is still released: there is
/// // no deadlock.
/// *res_mutex.lock().unwrap() += result;
///
/// threads.into_iter().for_each(|thread| {
///     thread
///         .join()
///         .expect("The thread creating or execution failed !")
/// });
///
/// assert_eq!(*res_mutex.lock().unwrap(), 800);
/// ```
///
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "Mutex")]
pub struct Mutex<T: ?Sized> {
    inner: sys::Mutex,
    poison: poison::Flag,
    data: UnsafeCell<T>,
}

/// 要讓 [`Mutex`] 實作 `Send`，`T` 必須是 `Send`，
/// 因為可以透過 [`into_inner`] 從 `Mutex` 取得擁有的 `T`。
///
/// [`into_inner`]: Mutex::into_inner
#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T: ?Sized + Send> Send for Mutex<T> {}

/// 要讓 [`Mutex`] 實作 `Sync`，`T` 必須是 `Send`。
/// 這確保受保護的資料可以安全地從多個執行緒存取，
/// 而不會導致資料競爭或其他不安全行為。
///
/// [`Mutex<T>`] 一次只提供一個執行緒對 `T` 的可變存取。然而，
/// 對 `T` 來說是 `Send` 是必不可少的，因為非 `Send` 的結構
/// 以這種方式存取是不安全的。例如，考慮 [`Rc`]，一個非原子的
/// 參照計數智慧指標，它不是 `Send`。使用 `Rc` 時，我們可以有
/// 多個副本指向同一個堆積配置，且具有非原子的參照計數。如果我們
/// 使用 `Mutex<Rc<_>>`，它只會保護一個 `Rc` 實例免受共享存取，
/// 使其他副本容易受到潛在的資料競爭影響。
///
/// 另請注意，如果 `T` 不是 `Sync`，則不需要 `T` 是 `Sync`，
/// 因為 `&T` 一次只提供給一個執行緒。
///
/// [`Rc`]: crate::rc::Rc
#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T: ?Sized + Send> Sync for Mutex<T> {}

/// 互斥鎖「作用域鎖定」的 RAII 實作。當此結構被 drop
/// （離開作用域）時，鎖定將被解除。
///
/// 互斥鎖保護的資料可透過此守衛的 [`Deref`] 和 [`DerefMut`]
/// 實作來存取。
///
/// 此結構由 [`Mutex`] 的 [`lock`] 和 [`try_lock`] 方法建立。
///
/// [`lock`]: Mutex::lock
/// [`try_lock`]: Mutex::try_lock
#[must_use = "if unused the Mutex will immediately unlock"]
#[must_not_suspend = "holding a MutexGuard across suspend \
                      points can cause deadlocks, delays, \
                      and cause Futures to not implement `Send`"]
#[stable(feature = "rust1", since = "1.0.0")]
#[clippy::has_significant_drop]
#[cfg_attr(not(test), rustc_diagnostic_item = "MutexGuard")]
pub struct MutexGuard<'a, T: ?Sized + 'a> {
    lock: &'a Mutex<T>,
    poison: poison::Guard,
}

/// [`MutexGuard`] 不是 `Send` 的，以最大化平台可攜性。
///
/// 在使用 POSIX 執行緒（通常稱為 pthreads）的平台上，有一個要求
/// 是在取得互斥鎖的同一執行緒上釋放互斥鎖。
/// 因此，[`MutexGuard`] 不得實作 `Send` 以防止它從另一個執行緒被 drop。
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> !Send for MutexGuard<'_, T> {}

/// 要讓 [`MutexGuard<T>`] 實作 `Sync`，`T` 必須是 `Sync`，
/// 因為可以從 `&MutexGuard`（透過 `Deref`）取得 `&T`。
#[stable(feature = "mutexguard", since = "1.19.0")]
unsafe impl<T: ?Sized + Sync> Sync for MutexGuard<'_, T> {}

/// 由 `MutexGuard::map` 回傳的 RAII 互斥鎖守衛，可以指向
/// 受保護資料的子欄位。當此結構被 drop（離開作用域）時，
/// 鎖定將被解除。
///
/// `MappedMutexGuard` 和 [`MutexGuard`] 的主要區別在於，
/// 前者不能與 [`Condvar`] 一起使用，因為如果另一個執行緒在
/// `Mutex` 未鎖定時修改了鎖定物件，可能會引入健全性問題。
///
/// 互斥鎖保護的資料可透過此守衛的 [`Deref`] 和 [`DerefMut`]
/// 實作來存取。
///
/// 此結構由 [`MutexGuard`] 的 [`map`] 和 [`filter_map`] 方法建立。
///
/// [`map`]: MutexGuard::map
/// [`filter_map`]: MutexGuard::filter_map
/// [`Condvar`]: crate::sync::Condvar
#[must_use = "if unused the Mutex will immediately unlock"]
#[must_not_suspend = "holding a MappedMutexGuard across suspend \
                      points can cause deadlocks, delays, \
                      and cause Futures to not implement `Send`"]
#[unstable(feature = "mapped_lock_guards", issue = "117108")]
#[clippy::has_significant_drop]
pub struct MappedMutexGuard<'a, T: ?Sized + 'a> {
    // NB: we use a pointer instead of `&'a mut T` to avoid `noalias` violations, because a
    // `MappedMutexGuard` argument doesn't hold uniqueness for its whole scope, only until it drops.
    // `NonNull` is covariant over `T`, so we add a `PhantomData<&'a mut T>` field
    // below for the correct variance over `T` (invariance).
    data: NonNull<T>,
    inner: &'a sys::Mutex,
    poison_flag: &'a poison::Flag,
    poison: poison::Guard,
    _variance: PhantomData<&'a mut T>,
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> !Send for MappedMutexGuard<'_, T> {}
#[unstable(feature = "mapped_lock_guards", issue = "117108")]
unsafe impl<T: ?Sized + Sync> Sync for MappedMutexGuard<'_, T> {}

impl<T> Mutex<T> {
    /// 建立一個處於解鎖狀態、準備好使用的新互斥鎖。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::Mutex;
    ///
    /// let mutex = Mutex::new(0);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_locks", since = "1.63.0")]
    #[inline]
    pub const fn new(t: T) -> Mutex<T> {
        Mutex { inner: sys::Mutex::new(), poison: poison::Flag::new(), data: UnsafeCell::new(t) }
    }

    /// 透過複製回傳包含的值。
    ///
    /// # 錯誤
    ///
    /// 如果此互斥鎖的另一個使用者在持有互斥鎖時發生了 panic，
    /// 則此呼叫將回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(lock_value_accessors)]
    ///
    /// use std::sync::Mutex;
    ///
    /// let mut mutex = Mutex::new(7);
    ///
    /// assert_eq!(mutex.get_cloned().unwrap(), 7);
    /// ```
    #[unstable(feature = "lock_value_accessors", issue = "133407")]
    pub fn get_cloned(&self) -> Result<T, PoisonError<()>>
    where
        T: Clone,
    {
        match self.lock() {
            Ok(guard) => Ok((*guard).clone()),
            Err(_) => Err(PoisonError::new(())),
        }
    }

    /// 設定包含的值。
    ///
    /// # 錯誤
    ///
    /// 如果此互斥鎖的另一個使用者在持有互斥鎖時發生了 panic，
    /// 則此呼叫將回傳包含所提供 `value` 的錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(lock_value_accessors)]
    ///
    /// use std::sync::Mutex;
    ///
    /// let mut mutex = Mutex::new(7);
    ///
    /// assert_eq!(mutex.get_cloned().unwrap(), 7);
    /// mutex.set(11).unwrap();
    /// assert_eq!(mutex.get_cloned().unwrap(), 11);
    /// ```
    #[unstable(feature = "lock_value_accessors", issue = "133407")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn set(&self, value: T) -> Result<(), PoisonError<T>> {
        if mem::needs_drop::<T>() {
            // If the contained value has non-trivial destructor, we
            // call that destructor after the lock being released.
            self.replace(value).map(drop)
        } else {
            match self.lock() {
                Ok(mut guard) => {
                    *guard = value;

                    Ok(())
                }
                Err(_) => Err(PoisonError::new(value)),
            }
        }
    }

    /// 用 `value` 替換包含的值，並回傳舊的包含值。
    ///
    /// # 錯誤
    ///
    /// 如果此互斥鎖的另一個使用者在持有互斥鎖時發生了 panic，
    /// 則此呼叫將回傳包含所提供 `value` 的錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(lock_value_accessors)]
    ///
    /// use std::sync::Mutex;
    ///
    /// let mut mutex = Mutex::new(7);
    ///
    /// assert_eq!(mutex.replace(11).unwrap(), 7);
    /// assert_eq!(mutex.get_cloned().unwrap(), 11);
    /// ```
    #[unstable(feature = "lock_value_accessors", issue = "133407")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn replace(&self, value: T) -> LockResult<T> {
        match self.lock() {
            Ok(mut guard) => Ok(mem::replace(&mut *guard, value)),
            Err(_) => Err(PoisonError::new(value)),
        }
    }
}

impl<T: ?Sized> Mutex<T> {
    /// 取得互斥鎖，阻塞當前執行緒直到能夠取得為止。
    ///
    /// 此函式將阻塞本地執行緒，直到它可以取得互斥鎖。
    /// 回傳時，該執行緒是唯一持有鎖定的執行緒。
    /// 回傳一個 RAII 守衛以允許作用域解鎖。當守衛離開作用域時，
    /// 互斥鎖將被解鎖。
    ///
    /// 在已持有鎖定的執行緒中再次鎖定互斥鎖的確切行為未指定。
    /// 但是，此函式在第二次呼叫時不會回傳（例如可能 panic 或死結）。
    ///
    /// # 錯誤
    ///
    /// 如果此互斥鎖的另一個使用者在持有互斥鎖時發生了 panic，
    /// 則此呼叫在取得互斥鎖後將回傳錯誤。已取得的互斥鎖守衛
    /// 將包含在回傳的錯誤中。
    ///
    /// # Panics
    ///
    /// 如果鎖定已被當前執行緒持有，呼叫此函式時可能會 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex};
    /// use std::thread;
    ///
    /// let mutex = Arc::new(Mutex::new(0));
    /// let c_mutex = Arc::clone(&mutex);
    ///
    /// thread::spawn(move || {
    ///     *c_mutex.lock().unwrap() = 10;
    /// }).join().expect("thread::spawn failed");
    /// assert_eq!(*mutex.lock().unwrap(), 10);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn lock(&self) -> LockResult<MutexGuard<'_, T>> {
        unsafe {
            self.inner.lock();
            MutexGuard::new(self)
        }
    }

    /// 嘗試取得此鎖定。
    ///
    /// 如果此時無法取得鎖定，則回傳 [`Err`]。
    /// 否則，回傳一個 RAII 守衛。當守衛被 drop 時，鎖定將被解除。
    ///
    /// 此函式不阻塞。
    ///
    /// # 錯誤
    ///
    /// 如果此互斥鎖的另一個使用者在持有互斥鎖時發生了 panic，
    /// 且互斥鎖本可被取得，則此呼叫將回傳 [`Poisoned`] 錯誤。
    /// 已取得的鎖定守衛將包含在回傳的錯誤中。
    ///
    /// 如果互斥鎖因已被鎖定而無法取得，則此呼叫將回傳
    /// [`WouldBlock`] 錯誤。
    ///
    /// [`Poisoned`]: TryLockError::Poisoned
    /// [`WouldBlock`]: TryLockError::WouldBlock
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex};
    /// use std::thread;
    ///
    /// let mutex = Arc::new(Mutex::new(0));
    /// let c_mutex = Arc::clone(&mutex);
    ///
    /// thread::spawn(move || {
    ///     let mut lock = c_mutex.try_lock();
    ///     if let Ok(ref mut mutex) = lock {
    ///         **mutex = 10;
    ///     } else {
    ///         println!("try_lock failed");
    ///     }
    /// }).join().expect("thread::spawn failed");
    /// assert_eq!(*mutex.lock().unwrap(), 10);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn try_lock(&self) -> TryLockResult<MutexGuard<'_, T>> {
        unsafe {
            if self.inner.try_lock() {
                Ok(MutexGuard::new(self)?)
            } else {
                Err(TryLockError::WouldBlock)
            }
        }
    }

    /// 判斷互斥鎖是否已中毒。
    ///
    /// 如果另一個執行緒處於活動狀態，互斥鎖仍可能在任何時候
    /// 中毒。在沒有額外同步的情況下，不應信任 `false` 值
    /// 來保證程式的正確性。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex};
    /// use std::thread;
    ///
    /// let mutex = Arc::new(Mutex::new(0));
    /// let c_mutex = Arc::clone(&mutex);
    ///
    /// let _ = thread::spawn(move || {
    ///     let _lock = c_mutex.lock().unwrap();
    ///     panic!(); // the mutex gets poisoned
    /// }).join();
    /// assert_eq!(mutex.is_poisoned(), true);
    /// ```
    #[inline]
    #[stable(feature = "sync_poison", since = "1.2.0")]
    pub fn is_poisoned(&self) -> bool {
        self.poison.get()
    }

    /// 清除互斥鎖的中毒狀態。
    ///
    /// 如果互斥鎖已中毒，它將保持中毒狀態直到呼叫此函式。這
    /// 允許從中毒狀態恢復並標記已恢復。例如，如果值被一個
    /// 已知良好的值覆寫，則互斥鎖可以被標記為未中毒。或者，
    /// 可以檢查值以確定它是否處於一致狀態，如果是，則移除中毒。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex};
    /// use std::thread;
    ///
    /// let mutex = Arc::new(Mutex::new(0));
    /// let c_mutex = Arc::clone(&mutex);
    ///
    /// let _ = thread::spawn(move || {
    ///     let _lock = c_mutex.lock().unwrap();
    ///     panic!(); // the mutex gets poisoned
    /// }).join();
    ///
    /// assert_eq!(mutex.is_poisoned(), true);
    /// let x = mutex.lock().unwrap_or_else(|mut e| {
    ///     **e.get_mut() = 1;
    ///     mutex.clear_poison();
    ///     e.into_inner()
    /// });
    /// assert_eq!(mutex.is_poisoned(), false);
    /// assert_eq!(*x, 1);
    /// ```
    #[inline]
    #[stable(feature = "mutex_unpoison", since = "1.77.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn clear_poison(&self) {
        self.poison.clear();
    }

    /// 消耗此互斥鎖，回傳底層資料。
    ///
    /// # 錯誤
    ///
    /// 如果此互斥鎖的另一個使用者在持有互斥鎖時發生了 panic，
    /// 則此呼叫將回傳包含底層資料的錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::Mutex;
    ///
    /// let mutex = Mutex::new(0);
    /// assert_eq!(mutex.into_inner().unwrap(), 0);
    /// ```
    #[stable(feature = "mutex_into_inner", since = "1.6.0")]
    pub fn into_inner(self) -> LockResult<T>
    where
        T: Sized,
    {
        let data = self.data.into_inner();
        poison::map_result(self.poison.borrow(), |()| data)
    }

    /// 回傳底層資料的可變參照。
    ///
    /// 由於此呼叫可變地借用 `Mutex`，因此無需實際進行鎖定——
    /// 可變借用靜態保證在此參照存在期間不能取得新的鎖定。
    /// 請注意，此方法不會清除任何先前被放棄的鎖定
    /// （例如，透過對 [`MutexGuard`] 呼叫 [`forget()`]）。
    ///
    /// # 錯誤
    ///
    /// 如果此互斥鎖的另一個使用者在持有互斥鎖時發生了 panic，
    /// 則此呼叫將回傳包含底層資料可變參照的錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::Mutex;
    ///
    /// let mut mutex = Mutex::new(0);
    /// *mutex.get_mut().unwrap() = 10;
    /// assert_eq!(*mutex.lock().unwrap(), 10);
    /// ```
    ///
    /// [`forget()`]: mem::forget
    #[stable(feature = "mutex_get_mut", since = "1.6.0")]
    pub fn get_mut(&mut self) -> LockResult<&mut T> {
        let data = self.data.get_mut();
        poison::map_result(self.poison.borrow(), |()| data)
    }

    /// 回傳底層資料的原始指標。
    ///
    /// 回傳的指標始終非空且對齊正確，但使用者有責任確保
    /// 透過它的任何讀取和寫入都已正確同步以避免資料競爭，
    /// 且在互斥鎖被 drop 後不會透過它讀取或寫入。
    #[unstable(feature = "mutex_data_ptr", issue = "140368")]
    pub const fn data_ptr(&self) -> *mut T {
        self.data.get()
    }
}

#[stable(feature = "mutex_from", since = "1.24.0")]
impl<T> From<T> for Mutex<T> {
    /// 建立一個處於解鎖狀態、準備好使用的新互斥鎖。
    /// 這等同於 [`Mutex::new`]。
    fn from(t: T) -> Self {
        Mutex::new(t)
    }
}

#[stable(feature = "mutex_default", since = "1.10.0")]
impl<T: Default> Default for Mutex<T> {
    /// 建立一個 `Mutex<T>`，使用 T 的 `Default` 值。
    fn default() -> Mutex<T> {
        Mutex::new(Default::default())
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized + fmt::Debug> fmt::Debug for Mutex<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut d = f.debug_struct("Mutex");
        match self.try_lock() {
            Ok(guard) => {
                d.field("data", &&*guard);
            }
            Err(TryLockError::Poisoned(err)) => {
                d.field("data", &&**err.get_ref());
            }
            Err(TryLockError::WouldBlock) => {
                d.field("data", &"<locked>");
            }
        }
        d.field("poisoned", &self.poison.get());
        d.finish_non_exhaustive()
    }
}

impl<'mutex, T: ?Sized> MutexGuard<'mutex, T> {
    unsafe fn new(lock: &'mutex Mutex<T>) -> LockResult<MutexGuard<'mutex, T>> {
        poison::map_result(lock.poison.guard(), |guard| MutexGuard { lock, poison: guard })
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> Deref for MutexGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        unsafe { &*self.lock.data.get() }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.lock.data.get() }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> Drop for MutexGuard<'_, T> {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            self.lock.poison.done(&self.poison);
            self.lock.inner.unlock();
        }
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl<T: ?Sized + fmt::Debug> fmt::Debug for MutexGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

#[stable(feature = "std_guard_impls", since = "1.20.0")]
impl<T: ?Sized + fmt::Display> fmt::Display for MutexGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

/// For use in [`nonpoison::condvar`](super::condvar).
pub(super) fn guard_lock<'a, T: ?Sized>(guard: &MutexGuard<'a, T>) -> &'a sys::Mutex {
    &guard.lock.inner
}

/// For use in [`nonpoison::condvar`](super::condvar).
pub(super) fn guard_poison<'a, T: ?Sized>(guard: &MutexGuard<'a, T>) -> &'a poison::Flag {
    &guard.lock.poison
}

impl<'a, T: ?Sized> MutexGuard<'a, T> {
    /// 為借用資料的組成部分（例如列舉變體）建立一個 [`MappedMutexGuard`]。
    ///
    /// `Mutex` 已被鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `MutexGuard::map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `MutexGuard` 內容中同名的方法。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn map<U, F>(orig: Self, f: F) -> MappedMutexGuard<'a, U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: ?Sized,
    {
        // SAFETY: the conditions of `MutexGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the reference
        // passed to it. If the closure panics, the guard will be dropped.
        let data = NonNull::from(f(unsafe { &mut *orig.lock.data.get() }));
        let orig = ManuallyDrop::new(orig);
        MappedMutexGuard {
            data,
            inner: &orig.lock.inner,
            poison_flag: &orig.lock.poison,
            poison: orig.poison.clone(),
            _variance: PhantomData,
        }
    }

    /// 為借用資料的組成部分建立一個 [`MappedMutexGuard`]。
    /// 如果閉包回傳 `None`，則原始守衛以 `Err(...)` 形式回傳。
    ///
    /// `Mutex` 已被鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `MutexGuard::filter_map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `MutexGuard` 內容中同名的方法。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn filter_map<U, F>(orig: Self, f: F) -> Result<MappedMutexGuard<'a, U>, Self>
    where
        F: FnOnce(&mut T) -> Option<&mut U>,
        U: ?Sized,
    {
        // SAFETY: the conditions of `MutexGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the reference
        // passed to it. If the closure panics, the guard will be dropped.
        match f(unsafe { &mut *orig.lock.data.get() }) {
            Some(data) => {
                let data = NonNull::from(data);
                let orig = ManuallyDrop::new(orig);
                Ok(MappedMutexGuard {
                    data,
                    inner: &orig.lock.inner,
                    poison_flag: &orig.lock.poison,
                    poison: orig.poison.clone(),
                    _variance: PhantomData,
                })
            }
            None => Err(orig),
        }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> Deref for MappedMutexGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        unsafe { self.data.as_ref() }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> DerefMut for MappedMutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { self.data.as_mut() }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> Drop for MappedMutexGuard<'_, T> {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            self.poison_flag.done(&self.poison);
            self.inner.unlock();
        }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized + fmt::Debug> fmt::Debug for MappedMutexGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized + fmt::Display> fmt::Display for MappedMutexGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

impl<'a, T: ?Sized> MappedMutexGuard<'a, T> {
    /// 為借用資料的組成部分（例如列舉變體）建立一個 [`MappedMutexGuard`]。
    ///
    /// `Mutex` 已被鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `MappedMutexGuard::map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `MutexGuard` 內容中同名的方法。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn map<U, F>(mut orig: Self, f: F) -> MappedMutexGuard<'a, U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: ?Sized,
    {
        // SAFETY: the conditions of `MutexGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the reference
        // passed to it. If the closure panics, the guard will be dropped.
        let data = NonNull::from(f(unsafe { orig.data.as_mut() }));
        let orig = ManuallyDrop::new(orig);
        MappedMutexGuard {
            data,
            inner: orig.inner,
            poison_flag: orig.poison_flag,
            poison: orig.poison.clone(),
            _variance: PhantomData,
        }
    }

    /// 為借用資料的組成部分建立一個 [`MappedMutexGuard`]。
    /// 如果閉包回傳 `None`，則原始守衛以 `Err(...)` 形式回傳。
    ///
    /// `Mutex` 已被鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `MappedMutexGuard::filter_map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `MutexGuard` 內容中同名的方法。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn filter_map<U, F>(mut orig: Self, f: F) -> Result<MappedMutexGuard<'a, U>, Self>
    where
        F: FnOnce(&mut T) -> Option<&mut U>,
        U: ?Sized,
    {
        // SAFETY: the conditions of `MutexGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the reference
        // passed to it. If the closure panics, the guard will be dropped.
        match f(unsafe { orig.data.as_mut() }) {
            Some(data) => {
                let data = NonNull::from(data);
                let orig = ManuallyDrop::new(orig);
                Ok(MappedMutexGuard {
                    data,
                    inner: orig.inner,
                    poison_flag: orig.poison_flag,
                    poison: orig.poison.clone(),
                    _variance: PhantomData,
                })
            }
            None => Err(orig),
        }
    }
}
