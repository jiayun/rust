use crate::cell::UnsafeCell;
use crate::fmt;
use crate::marker::PhantomData;
use crate::mem::{self, ManuallyDrop, forget};
use crate::ops::{Deref, DerefMut};
use crate::ptr::NonNull;
use crate::sync::{LockResult, PoisonError, TryLockError, TryLockResult, poison};
use crate::sys::sync as sys;

/// 一種讀寫鎖
///
/// 這種型別的鎖允許在任意時間點有多個讀取者或最多一個寫入者。
/// 此鎖的寫入部分通常允許修改底層資料（獨佔存取），而讀取部分
/// 通常允許唯讀存取（共享存取）。
///
/// 相比之下，[`Mutex`] 不區分取得鎖定的讀取者或寫入者，
/// 因此會阻塞所有等待鎖定變為可用的執行緒。`RwLock` 允許
/// 任意數量的讀取者取得鎖定，只要寫入者未持有鎖定即可。
///
/// 鎖的優先策略取決於底層作業系統的實作，此型別不保證
/// 使用任何特定策略。特別是，等待在 `write` 中取得鎖定的
/// 寫入者可能會或不會阻塞對 `read` 的並行呼叫，例如：
///
/// <details><summary>潛在死結範例</summary>
///
/// ```text
/// // Thread 1              |  // Thread 2
/// let _rg1 = lock.read();  |
///                          |  // will block
///                          |  let _wg = lock.write();
/// // may deadlock          |
/// let _rg2 = lock.read();  |
/// ```
///
/// </details>
///
/// 型別參數 `T` 代表此鎖所保護的資料。它要求 `T` 滿足 [`Send`]
/// 以便在執行緒間共享，以及 [`Sync`] 以允許透過讀取者進行
/// 並行存取。從鎖定方法回傳的 RAII 守衛實作了 [`Deref`]
/// （以及寫入方法的 [`DerefMut`]）以允許存取鎖的內容。
///
/// # 中毒
///
/// `RwLock` 和 [`Mutex`] 一樣，[通常] 會在 panic 時中毒。但請注意，
/// `RwLock` 只有在以獨佔模式（寫入模式）鎖定時發生 panic 才會中毒。
/// 如果 panic 發生在任何讀取者中，則鎖不會中毒。
///
/// [通常]: super::Mutex#poisoning
///
/// # 範例
///
/// ```
/// use std::sync::RwLock;
///
/// let lock = RwLock::new(5);
///
/// // many reader locks can be held at once
/// {
///     let r1 = lock.read().unwrap();
///     let r2 = lock.read().unwrap();
///     assert_eq!(*r1, 5);
///     assert_eq!(*r2, 5);
/// } // read locks are dropped at this point
///
/// // only one write lock may be held, however
/// {
///     let mut w = lock.write().unwrap();
///     *w += 1;
///     assert_eq!(*w, 6);
/// } // write lock is dropped here
/// ```
///
/// [`Mutex`]: super::Mutex
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "RwLock")]
pub struct RwLock<T: ?Sized> {
    /// 同步執行緒存取受保護資料的內部 [`sys::RwLock`]。
    inner: sys::RwLock,
    /// 表示此 `RwLock` 是否已中毒的旗標。
    poison: poison::Flag,
    /// 受鎖保護的資料。
    data: UnsafeCell<T>,
}

#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T: ?Sized + Send> Send for RwLock<T> {}

#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T: ?Sized + Send + Sync> Sync for RwLock<T> {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Guards
////////////////////////////////////////////////////////////////////////////////////////////////////

/// 當被 drop 時用於釋放鎖的共享讀取存取的 RAII 結構。
///
/// 此結構由 [`RwLock`] 的 [`read`] 和 [`try_read`] 方法建立。
///
/// [`read`]: RwLock::read
/// [`try_read`]: RwLock::try_read
#[must_use = "if unused the RwLock will immediately unlock"]
#[must_not_suspend = "holding a RwLockReadGuard across suspend \
                      points can cause deadlocks, delays, \
                      and cause Futures to not implement `Send`"]
#[stable(feature = "rust1", since = "1.0.0")]
#[clippy::has_significant_drop]
#[cfg_attr(not(test), rustc_diagnostic_item = "RwLockReadGuard")]
pub struct RwLockReadGuard<'rwlock, T: ?Sized + 'rwlock> {
    /// 指向 `RwLock` 保護資料的指標。請注意，我們在此使用指標而非
    /// `&'rwlock T` 以避免 `noalias` 違規，因為 `RwLockReadGuard` 實例只在
    /// drop 之前持有不可變性，而非整個作用域。
    /// `NonNull` 優先於 `*const T` 以允許利基最佳化。`NonNull` 也
    /// 對 `T` 是協變的，就像使用 `&T` 一樣。
    data: NonNull<T>,
    /// 我們已讀取鎖定的內部 [`sys::RwLock`] 的參照。
    inner_lock: &'rwlock sys::RwLock,
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> !Send for RwLockReadGuard<'_, T> {}

#[stable(feature = "rwlock_guard_sync", since = "1.23.0")]
unsafe impl<T: ?Sized + Sync> Sync for RwLockReadGuard<'_, T> {}

/// 當被 drop 時用於釋放鎖的獨佔寫入存取的 RAII 結構。
///
/// 此結構由 [`RwLock`] 的 [`write`] 和 [`try_write`] 方法建立。
///
/// [`write`]: RwLock::write
/// [`try_write`]: RwLock::try_write
#[must_use = "if unused the RwLock will immediately unlock"]
#[must_not_suspend = "holding a RwLockWriteGuard across suspend \
                      points can cause deadlocks, delays, \
                      and cause Future's to not implement `Send`"]
#[stable(feature = "rust1", since = "1.0.0")]
#[clippy::has_significant_drop]
#[cfg_attr(not(test), rustc_diagnostic_item = "RwLockWriteGuard")]
pub struct RwLockWriteGuard<'rwlock, T: ?Sized + 'rwlock> {
    /// 我們已寫入鎖定的 [`RwLock`] 的參照。
    lock: &'rwlock RwLock<T>,
    /// 中毒守衛。更多資訊請見 [`poison`] 模組。
    poison: poison::Guard,
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> !Send for RwLockWriteGuard<'_, T> {}

#[stable(feature = "rwlock_guard_sync", since = "1.23.0")]
unsafe impl<T: ?Sized + Sync> Sync for RwLockWriteGuard<'_, T> {}

/// 當被 drop 時用於釋放鎖的共享讀取存取的 RAII 結構，
/// 可以指向受保護資料的子欄位。
///
/// 此結構由 [`RwLockReadGuard`] 的 [`map`] 和 [`filter_map`] 方法建立。
///
/// [`map`]: RwLockReadGuard::map
/// [`filter_map`]: RwLockReadGuard::filter_map
#[must_use = "if unused the RwLock will immediately unlock"]
#[must_not_suspend = "holding a MappedRwLockReadGuard across suspend \
                      points can cause deadlocks, delays, \
                      and cause Futures to not implement `Send`"]
#[unstable(feature = "mapped_lock_guards", issue = "117108")]
#[clippy::has_significant_drop]
pub struct MappedRwLockReadGuard<'rwlock, T: ?Sized + 'rwlock> {
    /// 指向 `RwLock` 保護資料的指標。請注意，我們在此使用指標而非
    /// `&'rwlock T` 以避免 `noalias` 違規，因為 `MappedRwLockReadGuard` 實例只在
    /// drop 之前持有不可變性，而非整個作用域。
    /// `NonNull` 優先於 `*const T` 以允許利基最佳化。`NonNull` 也
    /// 對 `T` 是協變的，就像使用 `&T` 一樣。
    data: NonNull<T>,
    /// 我們已讀取鎖定的內部 [`sys::RwLock`] 的參照。
    inner_lock: &'rwlock sys::RwLock,
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> !Send for MappedRwLockReadGuard<'_, T> {}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
unsafe impl<T: ?Sized + Sync> Sync for MappedRwLockReadGuard<'_, T> {}

/// 當被 drop 時用於釋放鎖的獨佔寫入存取的 RAII 結構，
/// 可以指向受保護資料的子欄位。
///
/// 此結構由 [`RwLockWriteGuard`] 的 [`map`] 和 [`filter_map`] 方法建立。
///
/// [`map`]: RwLockWriteGuard::map
/// [`filter_map`]: RwLockWriteGuard::filter_map
#[must_use = "if unused the RwLock will immediately unlock"]
#[must_not_suspend = "holding a MappedRwLockWriteGuard across suspend \
                      points can cause deadlocks, delays, \
                      and cause Future's to not implement `Send`"]
#[unstable(feature = "mapped_lock_guards", issue = "117108")]
#[clippy::has_significant_drop]
pub struct MappedRwLockWriteGuard<'rwlock, T: ?Sized + 'rwlock> {
    /// 指向 `RwLock` 保護資料的指標。請注意，我們在此使用指標而非
    /// `&'rwlock T` 以避免 `noalias` 違規，因為 `MappedRwLockWriteGuard` 實例只在
    /// drop 之前持有唯一性，而非整個作用域。
    /// `NonNull` 優先於 `*const T` 以允許利基最佳化。
    data: NonNull<T>,
    /// `NonNull` 對 `T` 是協變的，因此我們在此新增一個 `PhantomData<&'rwlock mut T>` 欄位
    /// 以強制對 `T` 進行正確的不變性。
    _variance: PhantomData<&'rwlock mut T>,
    /// 我們已寫入鎖定的內部 [`sys::RwLock`] 的參照。
    inner_lock: &'rwlock sys::RwLock,
    /// 原始 `RwLock` 中毒狀態的參照。
    poison_flag: &'rwlock poison::Flag,
    /// 中毒守衛。更多資訊請見 [`poison`] 模組。
    poison_guard: poison::Guard,
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> !Send for MappedRwLockWriteGuard<'_, T> {}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
unsafe impl<T: ?Sized + Sync> Sync for MappedRwLockWriteGuard<'_, T> {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Implementations
////////////////////////////////////////////////////////////////////////////////////////////////////

impl<T> RwLock<T> {
    /// 建立一個未鎖定的新 `RwLock<T>` 實例。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::RwLock;
    ///
    /// let lock = RwLock::new(5);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_locks", since = "1.63.0")]
    #[inline]
    pub const fn new(t: T) -> RwLock<T> {
        RwLock { inner: sys::RwLock::new(), poison: poison::Flag::new(), data: UnsafeCell::new(t) }
    }

    /// 透過複製回傳包含的值。
    ///
    /// # 錯誤
    ///
    /// 如果 `RwLock` 已中毒，此函式將回傳錯誤。
    /// 當寫入者在持有獨佔鎖定時發生 panic，`RwLock` 就會中毒。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(lock_value_accessors)]
    ///
    /// use std::sync::RwLock;
    ///
    /// let mut lock = RwLock::new(7);
    ///
    /// assert_eq!(lock.get_cloned().unwrap(), 7);
    /// ```
    #[unstable(feature = "lock_value_accessors", issue = "133407")]
    pub fn get_cloned(&self) -> Result<T, PoisonError<()>>
    where
        T: Clone,
    {
        match self.read() {
            Ok(guard) => Ok((*guard).clone()),
            Err(_) => Err(PoisonError::new(())),
        }
    }

    /// 設定包含的值。
    ///
    /// # 錯誤
    ///
    /// 如果 `RwLock` 已中毒，此函式將回傳包含所提供 `value` 的錯誤。
    /// 當寫入者在持有獨佔鎖定時發生 panic，`RwLock` 就會中毒。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(lock_value_accessors)]
    ///
    /// use std::sync::RwLock;
    ///
    /// let mut lock = RwLock::new(7);
    ///
    /// assert_eq!(lock.get_cloned().unwrap(), 7);
    /// lock.set(11).unwrap();
    /// assert_eq!(lock.get_cloned().unwrap(), 11);
    /// ```
    #[unstable(feature = "lock_value_accessors", issue = "133407")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn set(&self, value: T) -> Result<(), PoisonError<T>> {
        if mem::needs_drop::<T>() {
            // If the contained value has non-trivial destructor, we
            // call that destructor after the lock being released.
            self.replace(value).map(drop)
        } else {
            match self.write() {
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
    /// 如果 `RwLock` 已中毒，此函式將回傳包含所提供 `value` 的錯誤。
    /// 當寫入者在持有獨佔鎖定時發生 panic，`RwLock` 就會中毒。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(lock_value_accessors)]
    ///
    /// use std::sync::RwLock;
    ///
    /// let mut lock = RwLock::new(7);
    ///
    /// assert_eq!(lock.replace(11).unwrap(), 7);
    /// assert_eq!(lock.get_cloned().unwrap(), 11);
    /// ```
    #[unstable(feature = "lock_value_accessors", issue = "133407")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn replace(&self, value: T) -> LockResult<T> {
        match self.write() {
            Ok(mut guard) => Ok(mem::replace(&mut *guard, value)),
            Err(_) => Err(PoisonError::new(value)),
        }
    }
}

impl<T: ?Sized> RwLock<T> {
    /// 以共享讀取存取鎖定此 `RwLock`，阻塞當前執行緒直到可以取得為止。
    ///
    /// 呼叫執行緒將被阻塞，直到沒有更多持有鎖定的寫入者。當此方法
    /// 回傳時，鎖內可能有其他讀取者。此方法對於有爭議的讀取者或
    /// 寫入者將優先取得鎖定不提供任何保證。
    ///
    /// 回傳一個 RAII 守衛，當被 drop 時將釋放此執行緒的共享存取。
    ///
    /// # 錯誤
    ///
    /// 如果 `RwLock` 已中毒，此函式將回傳錯誤。當寫入者在持有獨佔
    /// 鎖定時發生 panic，`RwLock` 就會中毒。失敗將在取得鎖定後立即
    /// 發生。已取得的鎖定守衛將包含在回傳的錯誤中。
    ///
    /// # Panics
    ///
    /// 如果鎖定已被當前執行緒持有，呼叫此函式時可能會 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, RwLock};
    /// use std::thread;
    ///
    /// let lock = Arc::new(RwLock::new(1));
    /// let c_lock = Arc::clone(&lock);
    ///
    /// let n = lock.read().unwrap();
    /// assert_eq!(*n, 1);
    ///
    /// thread::spawn(move || {
    ///     let r = c_lock.read();
    ///     assert!(r.is_ok());
    /// }).join().unwrap();
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn read(&self) -> LockResult<RwLockReadGuard<'_, T>> {
        unsafe {
            self.inner.read();
            RwLockReadGuard::new(self)
        }
    }

    /// 嘗試以共享讀取存取取得此 `RwLock`。
    ///
    /// 如果此時無法授予存取，則回傳 `Err`。
    /// 否則，回傳一個 RAII 守衛，當被 drop 時將釋放共享存取。
    ///
    /// 此函式不阻塞。
    ///
    /// 此函式對於有爭議的讀取者或寫入者將優先取得鎖定不提供任何保證。
    ///
    /// # 錯誤
    ///
    /// 如果 `RwLock` 已中毒，此函式將回傳 [`Poisoned`] 錯誤。
    /// 當寫入者在持有獨佔鎖定時發生 panic，`RwLock` 就會中毒。
    /// 只有在鎖定本可被取得時才會回傳 `Poisoned`。
    /// 已取得的鎖定守衛將包含在回傳的錯誤中。
    ///
    /// 如果 `RwLock` 因已被獨佔鎖定而無法取得，此函式將回傳
    /// [`WouldBlock`] 錯誤。
    ///
    /// [`Poisoned`]: TryLockError::Poisoned
    /// [`WouldBlock`]: TryLockError::WouldBlock
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::RwLock;
    ///
    /// let lock = RwLock::new(1);
    ///
    /// match lock.try_read() {
    ///     Ok(n) => assert_eq!(*n, 1),
    ///     Err(_) => unreachable!(),
    /// };
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn try_read(&self) -> TryLockResult<RwLockReadGuard<'_, T>> {
        unsafe {
            if self.inner.try_read() {
                Ok(RwLockReadGuard::new(self)?)
            } else {
                Err(TryLockError::WouldBlock)
            }
        }
    }

    /// 以獨佔寫入存取鎖定此 `RwLock`，阻塞當前執行緒直到可以取得為止。
    ///
    /// 當其他寫入者或讀取者目前有存取鎖定時，此函式不會回傳。
    ///
    /// 回傳一個 RAII 守衛，當被 drop 時將釋放此 `RwLock` 的寫入存取。
    ///
    /// # 錯誤
    ///
    /// 如果 `RwLock` 已中毒，此函式將回傳錯誤。當寫入者在持有獨佔
    /// 鎖定時發生 panic，`RwLock` 就會中毒。取得鎖定時將回傳錯誤。
    /// 已取得的鎖定守衛將包含在回傳的錯誤中。
    ///
    /// # Panics
    ///
    /// 如果鎖定已被當前執行緒持有，呼叫此函式時可能會 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::RwLock;
    ///
    /// let lock = RwLock::new(1);
    ///
    /// let mut n = lock.write().unwrap();
    /// *n = 2;
    ///
    /// assert!(lock.try_read().is_err());
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn write(&self) -> LockResult<RwLockWriteGuard<'_, T>> {
        unsafe {
            self.inner.write();
            RwLockWriteGuard::new(self)
        }
    }

    /// 嘗試以獨佔寫入存取鎖定此 `RwLock`。
    ///
    /// 如果此時無法取得鎖定，則回傳 `Err`。
    /// 否則，回傳一個 RAII 守衛，當被 drop 時將釋放鎖定。
    ///
    /// 此函式不阻塞。
    ///
    /// 此函式對於有爭議的讀取者或寫入者將優先取得鎖定不提供任何保證。
    ///
    /// # 錯誤
    ///
    /// 如果 `RwLock` 已中毒，此函式將回傳 [`Poisoned`] 錯誤。
    /// 當寫入者在持有獨佔鎖定時發生 panic，`RwLock` 就會中毒。
    /// 只有在鎖定本可被取得時才會回傳 `Poisoned`。
    /// 已取得的鎖定守衛將包含在回傳的錯誤中。
    ///
    /// 如果 `RwLock` 因已被鎖定而無法取得，此函式將回傳
    /// [`WouldBlock`] 錯誤。
    ///
    /// [`Poisoned`]: TryLockError::Poisoned
    /// [`WouldBlock`]: TryLockError::WouldBlock
    ///
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::RwLock;
    ///
    /// let lock = RwLock::new(1);
    ///
    /// let n = lock.read().unwrap();
    /// assert_eq!(*n, 1);
    ///
    /// assert!(lock.try_write().is_err());
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn try_write(&self) -> TryLockResult<RwLockWriteGuard<'_, T>> {
        unsafe {
            if self.inner.try_write() {
                Ok(RwLockWriteGuard::new(self)?)
            } else {
                Err(TryLockError::WouldBlock)
            }
        }
    }

    /// 判斷鎖是否已中毒。
    ///
    /// 如果另一個執行緒處於活動狀態，鎖仍可能在任何時候中毒。
    /// 在沒有額外同步的情況下，不應信任 `false` 值來保證
    /// 程式的正確性。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, RwLock};
    /// use std::thread;
    ///
    /// let lock = Arc::new(RwLock::new(0));
    /// let c_lock = Arc::clone(&lock);
    ///
    /// let _ = thread::spawn(move || {
    ///     let _lock = c_lock.write().unwrap();
    ///     panic!(); // the lock gets poisoned
    /// }).join();
    /// assert_eq!(lock.is_poisoned(), true);
    /// ```
    #[inline]
    #[stable(feature = "sync_poison", since = "1.2.0")]
    pub fn is_poisoned(&self) -> bool {
        self.poison.get()
    }

    /// 清除鎖的中毒狀態。
    ///
    /// 如果鎖已中毒，它將保持中毒狀態直到呼叫此函式。這允許從
    /// 中毒狀態恢復並標記已恢復。例如，如果值被一個已知良好的
    /// 值覆寫，則鎖可以被標記為未中毒。或者，可以檢查值以確定
    /// 它是否處於一致狀態，如果是，則移除中毒。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, RwLock};
    /// use std::thread;
    ///
    /// let lock = Arc::new(RwLock::new(0));
    /// let c_lock = Arc::clone(&lock);
    ///
    /// let _ = thread::spawn(move || {
    ///     let _lock = c_lock.write().unwrap();
    ///     panic!(); // the lock gets poisoned
    /// }).join();
    ///
    /// assert_eq!(lock.is_poisoned(), true);
    /// let guard = lock.write().unwrap_or_else(|mut e| {
    ///     **e.get_mut() = 1;
    ///     lock.clear_poison();
    ///     e.into_inner()
    /// });
    /// assert_eq!(lock.is_poisoned(), false);
    /// assert_eq!(*guard, 1);
    /// ```
    #[inline]
    #[stable(feature = "mutex_unpoison", since = "1.77.0")]
    pub fn clear_poison(&self) {
        self.poison.clear();
    }

    /// 消耗此 `RwLock`，回傳底層資料。
    ///
    /// # 錯誤
    ///
    /// 如果 `RwLock` 已中毒，此函式將回傳包含底層資料的錯誤。
    /// 當寫入者在持有獨佔鎖定時發生 panic，`RwLock` 就會中毒。
    /// 只有在鎖定本可被取得時才會回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::RwLock;
    ///
    /// let lock = RwLock::new(String::new());
    /// {
    ///     let mut s = lock.write().unwrap();
    ///     *s = "modified".to_owned();
    /// }
    /// assert_eq!(lock.into_inner().unwrap(), "modified");
    /// ```
    #[stable(feature = "rwlock_into_inner", since = "1.6.0")]
    pub fn into_inner(self) -> LockResult<T>
    where
        T: Sized,
    {
        let data = self.data.into_inner();
        poison::map_result(self.poison.borrow(), |()| data)
    }

    /// 回傳底層資料的可變參照。
    ///
    /// 由於此呼叫可變地借用 `RwLock`，因此無需實際進行鎖定——
    /// 可變借用靜態保證在此參照存在期間不能取得新的鎖定。
    /// 請注意，此方法不會清除任何先前被放棄的鎖定
    /// （例如，透過對 [`RwLockReadGuard`] 或 [`RwLockWriteGuard`]
    /// 呼叫 [`forget()`]）。
    ///
    /// # 錯誤
    ///
    /// 如果 `RwLock` 已中毒，此函式將回傳包含底層資料可變參照的錯誤。
    /// 當寫入者在持有獨佔鎖定時發生 panic，`RwLock` 就會中毒。
    /// 只有在鎖定本可被取得時才會回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::RwLock;
    ///
    /// let mut lock = RwLock::new(0);
    /// *lock.get_mut().unwrap() = 10;
    /// assert_eq!(*lock.read().unwrap(), 10);
    /// ```
    #[stable(feature = "rwlock_get_mut", since = "1.6.0")]
    pub fn get_mut(&mut self) -> LockResult<&mut T> {
        let data = self.data.get_mut();
        poison::map_result(self.poison.borrow(), |()| data)
    }

    /// 回傳底層資料的原始指標。
    ///
    /// 回傳的指標始終非空且對齊正確，但使用者有責任確保
    /// 透過它的任何讀取和寫入都已正確同步以避免資料競爭，
    /// 且在鎖被 drop 後不會透過它讀取或寫入。
    #[unstable(feature = "rwlock_data_ptr", issue = "140368")]
    pub const fn data_ptr(&self) -> *mut T {
        self.data.get()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized + fmt::Debug> fmt::Debug for RwLock<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut d = f.debug_struct("RwLock");
        match self.try_read() {
            Ok(guard) => {
                d.field("data", &&*guard);
            }
            Err(TryLockError::Poisoned(err)) => {
                d.field("data", &&**err.get_ref());
            }
            Err(TryLockError::WouldBlock) => {
                d.field("data", &format_args!("<locked>"));
            }
        }
        d.field("poisoned", &self.poison.get());
        d.finish_non_exhaustive()
    }
}

#[stable(feature = "rw_lock_default", since = "1.10.0")]
impl<T: Default> Default for RwLock<T> {
    /// 建立一個新的 `RwLock<T>`，使用 T 的 `Default` 值。
    fn default() -> RwLock<T> {
        RwLock::new(Default::default())
    }
}

#[stable(feature = "rw_lock_from", since = "1.24.0")]
impl<T> From<T> for RwLock<T> {
    /// 建立一個未鎖定的新 `RwLock<T>` 實例。
    /// 這等同於 [`RwLock::new`]。
    fn from(t: T) -> Self {
        RwLock::new(t)
    }
}

impl<'rwlock, T: ?Sized> RwLockReadGuard<'rwlock, T> {
    /// 從 `RwLock<T>` 建立一個新的 `RwLockReadGuard<T>` 實例。
    ///
    /// # Safety
    ///
    /// 此函式只有在同一執行緒已成功且安全地呼叫
    /// `lock.inner.read()`、`lock.inner.try_read()` 或
    /// `lock.inner.downgrade()` 後才是安全的。
    unsafe fn new(lock: &'rwlock RwLock<T>) -> LockResult<RwLockReadGuard<'rwlock, T>> {
        poison::map_result(lock.poison.borrow(), |()| RwLockReadGuard {
            data: unsafe { NonNull::new_unchecked(lock.data.get()) },
            inner_lock: &lock.inner,
        })
    }

    /// 為借用資料的組成部分（例如列舉變體）建立一個 [`MappedRwLockReadGuard`]。
    ///
    /// `RwLock` 已被讀取鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `RwLockReadGuard::map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `RwLockReadGuard` 內容中同名的方法。
    ///
    /// # Panics
    ///
    /// 如果閉包 panic，守衛將被 drop（解鎖），且 RwLock 不會中毒。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn map<U, F>(orig: Self, f: F) -> MappedRwLockReadGuard<'rwlock, U>
    where
        F: FnOnce(&T) -> &U,
        U: ?Sized,
    {
        // SAFETY: the conditions of `RwLockReadGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the
        // reference passed to it. If the closure panics, the guard will be dropped.
        let data = NonNull::from(f(unsafe { orig.data.as_ref() }));
        let orig = ManuallyDrop::new(orig);
        MappedRwLockReadGuard { data, inner_lock: &orig.inner_lock }
    }

    /// 為借用資料的組成部分建立一個 [`MappedRwLockReadGuard`]。
    /// 如果閉包回傳 `None`，則原始守衛以 `Err(...)` 形式回傳。
    ///
    /// `RwLock` 已被讀取鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `RwLockReadGuard::filter_map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `RwLockReadGuard` 內容中同名的方法。
    ///
    /// # Panics
    ///
    /// 如果閉包 panic，守衛將被 drop（解鎖），且 RwLock 不會中毒。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn filter_map<U, F>(orig: Self, f: F) -> Result<MappedRwLockReadGuard<'rwlock, U>, Self>
    where
        F: FnOnce(&T) -> Option<&U>,
        U: ?Sized,
    {
        // SAFETY: the conditions of `RwLockReadGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the
        // reference passed to it. If the closure panics, the guard will be dropped.
        match f(unsafe { orig.data.as_ref() }) {
            Some(data) => {
                let data = NonNull::from(data);
                let orig = ManuallyDrop::new(orig);
                Ok(MappedRwLockReadGuard { data, inner_lock: &orig.inner_lock })
            }
            None => Err(orig),
        }
    }
}

impl<'rwlock, T: ?Sized> RwLockWriteGuard<'rwlock, T> {
    /// 從 `RwLock<T>` 建立一個新的 `RwLockWriteGuard<T>` 實例。
    ///
    /// # Safety
    ///
    /// 此函式只有在同一執行緒已成功且安全地呼叫
    /// `lock.inner.write()`、`lock.inner.try_write()` 或
    /// `lock.inner.try_upgrade` 後才是安全的。
    unsafe fn new(lock: &'rwlock RwLock<T>) -> LockResult<RwLockWriteGuard<'rwlock, T>> {
        poison::map_result(lock.poison.guard(), |guard| RwLockWriteGuard { lock, poison: guard })
    }

    /// 將寫入鎖定的 `RwLockWriteGuard` 降級為讀取鎖定的 [`RwLockReadGuard`]。
    ///
    /// 由於我們擁有 `RwLockWriteGuard`，[`RwLock`] 必定已被寫入鎖定，
    /// 因此此方法不會失敗。
    ///
    /// 降級後，其他讀取者將被允許讀取受保護的資料。
    ///
    /// # 範例
    ///
    /// `downgrade` 取得 `RwLockWriteGuard` 的所有權並回傳一個 [`RwLockReadGuard`]。
    ///
    /// ```
    /// use std::sync::{RwLock, RwLockWriteGuard};
    ///
    /// let rw = RwLock::new(0);
    ///
    /// let mut write_guard = rw.write().unwrap();
    /// *write_guard = 42;
    ///
    /// let read_guard = RwLockWriteGuard::downgrade(write_guard);
    /// assert_eq!(42, *read_guard);
    /// ```
    ///
    /// `downgrade` 將_原子地_將 [`RwLock`] 的狀態從獨佔模式切換到共享模式。
    /// 這表示在呼叫 `downgrade` 的執行緒和其之後執行的任何讀取之間，
    /// 不可能有另一個寫入執行緒插入。
    ///
    /// ```
    /// use std::sync::{Arc, RwLock, RwLockWriteGuard};
    ///
    /// let rw = Arc::new(RwLock::new(1));
    ///
    /// // Put the lock in write mode.
    /// let mut main_write_guard = rw.write().unwrap();
    ///
    /// let rw_clone = rw.clone();
    /// let evil_handle = std::thread::spawn(move || {
    ///     // This will not return until the main thread drops the `main_read_guard`.
    ///     let mut evil_guard = rw_clone.write().unwrap();
    ///
    ///     assert_eq!(*evil_guard, 2);
    ///     *evil_guard = 3;
    /// });
    ///
    /// *main_write_guard = 2;
    ///
    /// // Atomically downgrade the write guard into a read guard.
    /// let main_read_guard = RwLockWriteGuard::downgrade(main_write_guard);
    ///
    /// // Since `downgrade` is atomic, the writer thread cannot have changed the protected data.
    /// assert_eq!(*main_read_guard, 2, "`downgrade` was not atomic");
    /// #
    /// # drop(main_read_guard);
    /// # evil_handle.join().unwrap();
    /// #
    /// # let final_check = rw.read().unwrap();
    /// # assert_eq!(*final_check, 3);
    /// ```
    #[stable(feature = "rwlock_downgrade", since = "1.92.0")]
    pub fn downgrade(s: Self) -> RwLockReadGuard<'rwlock, T> {
        let lock = s.lock;

        // We don't want to call the destructor since that calls `write_unlock`.
        forget(s);

        // SAFETY: We take ownership of a write guard, so we must already have the `RwLock` in write
        // mode, satisfying the `downgrade` contract.
        unsafe { lock.inner.downgrade() };

        // SAFETY: We have just successfully called `downgrade`, so we fulfill the safety contract.
        unsafe { RwLockReadGuard::new(lock).unwrap_or_else(PoisonError::into_inner) }
    }

    /// 為借用資料的組成部分（例如列舉變體）建立一個 [`MappedRwLockWriteGuard`]。
    ///
    /// `RwLock` 已被寫入鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `RwLockWriteGuard::map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `RwLockWriteGuard` 內容中同名的方法。
    ///
    /// # Panics
    ///
    /// 如果閉包 panic，守衛將被 drop（解鎖），且 RwLock 將會中毒。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn map<U, F>(orig: Self, f: F) -> MappedRwLockWriteGuard<'rwlock, U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: ?Sized,
    {
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the
        // reference passed to it. If the closure panics, the guard will be dropped.
        let data = NonNull::from(f(unsafe { &mut *orig.lock.data.get() }));
        let orig = ManuallyDrop::new(orig);
        MappedRwLockWriteGuard {
            data,
            inner_lock: &orig.lock.inner,
            poison_flag: &orig.lock.poison,
            poison_guard: orig.poison.clone(),
            _variance: PhantomData,
        }
    }

    /// 為借用資料的組成部分建立一個 [`MappedRwLockWriteGuard`]。
    /// 如果閉包回傳 `None`，則原始守衛以 `Err(...)` 形式回傳。
    ///
    /// `RwLock` 已被寫入鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `RwLockWriteGuard::filter_map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `RwLockWriteGuard` 內容中同名的方法。
    ///
    /// # Panics
    ///
    /// 如果閉包 panic，守衛將被 drop（解鎖），且 RwLock 將會中毒。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn filter_map<U, F>(orig: Self, f: F) -> Result<MappedRwLockWriteGuard<'rwlock, U>, Self>
    where
        F: FnOnce(&mut T) -> Option<&mut U>,
        U: ?Sized,
    {
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the
        // reference passed to it. If the closure panics, the guard will be dropped.
        match f(unsafe { &mut *orig.lock.data.get() }) {
            Some(data) => {
                let data = NonNull::from(data);
                let orig = ManuallyDrop::new(orig);
                Ok(MappedRwLockWriteGuard {
                    data,
                    inner_lock: &orig.lock.inner,
                    poison_flag: &orig.lock.poison,
                    poison_guard: orig.poison.clone(),
                    _variance: PhantomData,
                })
            }
            None => Err(orig),
        }
    }
}

impl<'rwlock, T: ?Sized> MappedRwLockReadGuard<'rwlock, T> {
    /// 為借用資料的組成部分（例如列舉變體）建立一個 [`MappedRwLockReadGuard`]。
    ///
    /// `RwLock` 已被讀取鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `MappedRwLockReadGuard::map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `MappedRwLockReadGuard` 內容中同名的方法。
    ///
    /// # Panics
    ///
    /// 如果閉包 panic，守衛將被 drop（解鎖），且 RwLock 不會中毒。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn map<U, F>(orig: Self, f: F) -> MappedRwLockReadGuard<'rwlock, U>
    where
        F: FnOnce(&T) -> &U,
        U: ?Sized,
    {
        // SAFETY: the conditions of `RwLockReadGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the
        // reference passed to it. If the closure panics, the guard will be dropped.
        let data = NonNull::from(f(unsafe { orig.data.as_ref() }));
        let orig = ManuallyDrop::new(orig);
        MappedRwLockReadGuard { data, inner_lock: &orig.inner_lock }
    }

    /// 為借用資料的組成部分建立一個 [`MappedRwLockReadGuard`]。
    /// 如果閉包回傳 `None`，則原始守衛以 `Err(...)` 形式回傳。
    ///
    /// `RwLock` 已被讀取鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `MappedRwLockReadGuard::filter_map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `MappedRwLockReadGuard` 內容中同名的方法。
    ///
    /// # Panics
    ///
    /// 如果閉包 panic，守衛將被 drop（解鎖），且 RwLock 不會中毒。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn filter_map<U, F>(orig: Self, f: F) -> Result<MappedRwLockReadGuard<'rwlock, U>, Self>
    where
        F: FnOnce(&T) -> Option<&U>,
        U: ?Sized,
    {
        // SAFETY: the conditions of `RwLockReadGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the
        // reference passed to it. If the closure panics, the guard will be dropped.
        match f(unsafe { orig.data.as_ref() }) {
            Some(data) => {
                let data = NonNull::from(data);
                let orig = ManuallyDrop::new(orig);
                Ok(MappedRwLockReadGuard { data, inner_lock: &orig.inner_lock })
            }
            None => Err(orig),
        }
    }
}

impl<'rwlock, T: ?Sized> MappedRwLockWriteGuard<'rwlock, T> {
    /// 為借用資料的組成部分（例如列舉變體）建立一個 [`MappedRwLockWriteGuard`]。
    ///
    /// `RwLock` 已被寫入鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `MappedRwLockWriteGuard::map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `MappedRwLockWriteGuard` 內容中同名的方法。
    ///
    /// # Panics
    ///
    /// 如果閉包 panic，守衛將被 drop（解鎖），且 RwLock 將會中毒。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn map<U, F>(mut orig: Self, f: F) -> MappedRwLockWriteGuard<'rwlock, U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: ?Sized,
    {
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the
        // reference passed to it. If the closure panics, the guard will be dropped.
        let data = NonNull::from(f(unsafe { orig.data.as_mut() }));
        let orig = ManuallyDrop::new(orig);
        MappedRwLockWriteGuard {
            data,
            inner_lock: orig.inner_lock,
            poison_flag: orig.poison_flag,
            poison_guard: orig.poison_guard.clone(),
            _variance: PhantomData,
        }
    }

    /// 為借用資料的組成部分建立一個 [`MappedRwLockWriteGuard`]。
    /// 如果閉包回傳 `None`，則原始守衛以 `Err(...)` 形式回傳。
    ///
    /// `RwLock` 已被寫入鎖定，因此此操作不會失敗。
    ///
    /// 這是一個關聯函式，需要以
    /// `MappedRwLockWriteGuard::filter_map(...)` 的方式使用。方法會干擾
    /// 透過 `Deref` 使用的 `MappedRwLockWriteGuard` 內容中同名的方法。
    ///
    /// # Panics
    ///
    /// 如果閉包 panic，守衛將被 drop（解鎖），且 RwLock 將會中毒。
    #[unstable(feature = "mapped_lock_guards", issue = "117108")]
    pub fn filter_map<U, F>(
        mut orig: Self,
        f: F,
    ) -> Result<MappedRwLockWriteGuard<'rwlock, U>, Self>
    where
        F: FnOnce(&mut T) -> Option<&mut U>,
        U: ?Sized,
    {
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        // The signature of the closure guarantees that it will not "leak" the lifetime of the
        // reference passed to it. If the closure panics, the guard will be dropped.
        match f(unsafe { orig.data.as_mut() }) {
            Some(data) => {
                let data = NonNull::from(data);
                let orig = ManuallyDrop::new(orig);
                Ok(MappedRwLockWriteGuard {
                    data,
                    inner_lock: orig.inner_lock,
                    poison_flag: orig.poison_flag,
                    poison_guard: orig.poison_guard.clone(),
                    _variance: PhantomData,
                })
            }
            None => Err(orig),
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> Drop for RwLockReadGuard<'_, T> {
    fn drop(&mut self) {
        // SAFETY: the conditions of `RwLockReadGuard::new` were satisfied when created.
        unsafe {
            self.inner_lock.read_unlock();
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> Drop for RwLockWriteGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.poison.done(&self.poison);
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when created.
        unsafe {
            self.lock.inner.write_unlock();
        }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> Drop for MappedRwLockReadGuard<'_, T> {
    fn drop(&mut self) {
        // SAFETY: the conditions of `RwLockReadGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        unsafe {
            self.inner_lock.read_unlock();
        }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> Drop for MappedRwLockWriteGuard<'_, T> {
    fn drop(&mut self) {
        self.poison_flag.done(&self.poison_guard);
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        unsafe {
            self.inner_lock.write_unlock();
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> Deref for RwLockReadGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the conditions of `RwLockReadGuard::new` were satisfied when created.
        unsafe { self.data.as_ref() }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> Deref for RwLockWriteGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when created.
        unsafe { &*self.lock.data.get() }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized> DerefMut for RwLockWriteGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when created.
        unsafe { &mut *self.lock.data.get() }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> Deref for MappedRwLockReadGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the conditions of `RwLockReadGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        unsafe { self.data.as_ref() }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> Deref for MappedRwLockWriteGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        unsafe { self.data.as_ref() }
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized> DerefMut for MappedRwLockWriteGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the conditions of `RwLockWriteGuard::new` were satisfied when the original guard
        // was created, and have been upheld throughout `map` and/or `filter_map`.
        unsafe { self.data.as_mut() }
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl<T: ?Sized + fmt::Debug> fmt::Debug for RwLockReadGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

#[stable(feature = "std_guard_impls", since = "1.20.0")]
impl<T: ?Sized + fmt::Display> fmt::Display for RwLockReadGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl<T: ?Sized + fmt::Debug> fmt::Debug for RwLockWriteGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

#[stable(feature = "std_guard_impls", since = "1.20.0")]
impl<T: ?Sized + fmt::Display> fmt::Display for RwLockWriteGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized + fmt::Debug> fmt::Debug for MappedRwLockReadGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized + fmt::Display> fmt::Display for MappedRwLockReadGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized + fmt::Debug> fmt::Debug for MappedRwLockWriteGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
impl<T: ?Sized + fmt::Display> fmt::Display for MappedRwLockWriteGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}
