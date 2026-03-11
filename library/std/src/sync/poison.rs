//! 採用中毒策略的同步物件。
//!
//! # 中毒
//!
//! 此模組中的所有同步物件都實作了一種稱為「中毒」的策略，
//! 當一個原語識別到某個執行緒在持有該原語授予的獨佔存取時
//! 發生了 panic，該原語就會中毒。此資訊隨後傳播到所有其他
//! 執行緒，以表示由此原語保護的資料可能已受到污染
//! （某些不變條件未被維護）。
//!
//! 這種「中毒」狀態如何影響其他執行緒，以及 panic 是可靠地
//! 被識別還是以盡力而為的方式，取決於具體的原語。
//! 請見下方的[概覽](#overview)。
//!
//! 此模組中的同步物件在 [`std::sync::nonpoison`] 模組中有
//! 不採用中毒策略的替代實作。
//!
//! [`std::sync::nonpoison`]: crate::sync::nonpoison
//!
//! # 概覽
//!
//! 以下是此模組提供的同步物件列表，包含每個物件的高階概覽
//! 以及它如何採用「中毒」策略的說明。
//!
//! - [`Condvar`]：條件變數，提供在等待事件發生時阻塞
//!   執行緒的能力。
//!
//!   條件變數通常與一個布林謂詞（條件）和一個互斥鎖相關聯。
//!   此實作與 [`poison::Mutex`](Mutex) 相關聯，後者採用中毒策略。
//!   因此，[`Condvar::wait()`] 將回傳一個 [`LockResult`]，
//!   就像 [`poison::Mutex::lock()`](Mutex::lock) 一樣。
//!
//! - [`Mutex`]：互斥機制，確保一次最多只有一個執行緒能
//!   存取某些資料。
//!
//!   在持有鎖定時發生 panic 通常會使互斥鎖中毒，但並不保證
//!   在所有情況下都能偵測到此條件。
//!   [`Mutex::lock()`] 回傳一個 [`LockResult`]，提供處理
//!   中毒狀態的方式。更多資訊請見
//!   [`Mutex` 的文件](Mutex#poisoning)。
//!
//! - [`RwLock`]：提供互斥機制，允許同時有多個讀取者，
//!   但一次只允許一個寫入者。在某些情況下，這比互斥鎖
//!   更有效率。
//!
//!   此實作與 [`Mutex`] 一樣，通常在 panic 時中毒。
//!   但請注意，`RwLock` 只有在以獨佔模式（寫入模式）鎖定時
//!   發生 panic 才會中毒。如果 panic 發生在任何讀取者中，
//!   則鎖不會中毒。
//!
//! 請注意，[`Once`] 型別也採用中毒策略，但由於它有非中毒
//! 的 `force` 方法可用，因此沒有單獨的 `nonpoison` 和 `poison`
//! 版本。
//!
//! [`Once`]: crate::sync::Once

// If we are not unwinding, `PoisonError` is uninhabited.
#![cfg_attr(not(panic = "unwind"), expect(unreachable_code))]

#[stable(feature = "rust1", since = "1.0.0")]
pub use self::condvar::Condvar;
#[unstable(feature = "mapped_lock_guards", issue = "117108")]
pub use self::mutex::MappedMutexGuard;
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::mutex::{Mutex, MutexGuard};
#[unstable(feature = "mapped_lock_guards", issue = "117108")]
pub use self::rwlock::{MappedRwLockReadGuard, MappedRwLockWriteGuard};
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::rwlock::{RwLock, RwLockReadGuard, RwLockWriteGuard};
use crate::error::Error;
use crate::fmt;
#[cfg(panic = "unwind")]
use crate::sync::atomic::{Atomic, AtomicBool, Ordering};
#[cfg(panic = "unwind")]
use crate::thread;

mod condvar;
#[stable(feature = "rust1", since = "1.0.0")]
mod mutex;
mod rwlock;

pub(crate) struct Flag {
    #[cfg(panic = "unwind")]
    failed: Atomic<bool>,
}

// Note that the Ordering uses to access the `failed` field of `Flag` below is
// always `Relaxed`, and that's because this isn't actually protecting any data,
// it's just a flag whether we've panicked or not.
//
// The actual location that this matters is when a mutex is **locked** which is
// where we have external synchronization ensuring that we see memory
// reads/writes to this flag.
//
// As a result, if it matters, we should see the correct value for `failed` in
// all cases.

impl Flag {
    #[inline]
    pub const fn new() -> Flag {
        Flag {
            #[cfg(panic = "unwind")]
            failed: AtomicBool::new(false),
        }
    }

    /// 檢查旗標以進行未守衛的借用，此時我們只關心現有的中毒。
    #[inline]
    pub fn borrow(&self) -> LockResult<()> {
        if self.get() { Err(PoisonError::new(())) } else { Ok(()) }
    }

    /// 檢查旗標以進行守衛的借用，此時我們也可能在 `done` 時設定中毒。
    #[inline]
    pub fn guard(&self) -> LockResult<Guard> {
        let ret = Guard {
            #[cfg(panic = "unwind")]
            panicking: thread::panicking(),
        };
        if self.get() { Err(PoisonError::new(ret)) } else { Ok(ret) }
    }

    #[inline]
    #[cfg(panic = "unwind")]
    pub fn done(&self, guard: &Guard) {
        if !guard.panicking && thread::panicking() {
            self.failed.store(true, Ordering::Relaxed);
        }
    }

    #[inline]
    #[cfg(not(panic = "unwind"))]
    pub fn done(&self, _guard: &Guard) {}

    #[inline]
    #[cfg(panic = "unwind")]
    pub fn get(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }

    #[inline(always)]
    #[cfg(not(panic = "unwind"))]
    pub fn get(&self) -> bool {
        false
    }

    #[inline]
    pub fn clear(&self) {
        #[cfg(panic = "unwind")]
        self.failed.store(false, Ordering::Relaxed)
    }
}

#[derive(Clone)]
pub(crate) struct Guard {
    #[cfg(panic = "unwind")]
    panicking: bool,
}

/// 一種在取得鎖定時可能回傳的錯誤型別。
///
/// 當執行緒在持有鎖定時失敗，[`Mutex`] 和 [`RwLock`] 都會中毒。
/// 鎖定何時中毒的精確語義記錄在每個鎖定上。對於處於中毒狀態的
/// 鎖定，除非手動清除狀態，否則所有未來的取得操作都將回傳此錯誤。
///
/// # 範例
///
/// ```
/// use std::sync::{Arc, Mutex};
/// use std::thread;
///
/// let mutex = Arc::new(Mutex::new(1));
///
/// // poison the mutex
/// let c_mutex = Arc::clone(&mutex);
/// let _ = thread::spawn(move || {
///     let mut data = c_mutex.lock().unwrap();
///     *data = 2;
///     panic!();
/// }).join();
///
/// match mutex.lock() {
///     Ok(_) => unreachable!(),
///     Err(p_err) => {
///         let data = p_err.get_ref();
///         println!("recovered: {data}");
///     }
/// };
/// ```
/// [`Mutex`]: crate::sync::Mutex
/// [`RwLock`]: crate::sync::RwLock
#[stable(feature = "rust1", since = "1.0.0")]
pub struct PoisonError<T> {
    data: T,
    #[cfg(not(panic = "unwind"))]
    _never: !,
}

/// 與 [`TryLockResult`] 相關的可能錯誤列舉，在嘗試透過
/// [`Mutex`] 的 [`try_lock`] 方法或 [`RwLock`] 的
/// [`try_read`] 和 [`try_write`] 方法取得鎖定時可能發生。
///
/// [`try_lock`]: crate::sync::Mutex::try_lock
/// [`try_read`]: crate::sync::RwLock::try_read
/// [`try_write`]: crate::sync::RwLock::try_write
/// [`Mutex`]: crate::sync::Mutex
/// [`RwLock`]: crate::sync::RwLock
#[stable(feature = "rust1", since = "1.0.0")]
pub enum TryLockError<T> {
    /// 鎖定無法取得，因為另一個執行緒在持有鎖定時失敗。
    #[stable(feature = "rust1", since = "1.0.0")]
    Poisoned(#[stable(feature = "rust1", since = "1.0.0")] PoisonError<T>),
    /// 此時鎖定無法取得，因為操作否則將會阻塞。
    #[stable(feature = "rust1", since = "1.0.0")]
    WouldBlock,
}

/// 可能中毒的鎖定方法結果的型別別名。
///
/// 此結果的 [`Ok`] 變體表示原語未中毒，操作結果包含在其中。
/// [`Err`] 變體表示原語已中毒。請注意，[`Err`] 變體*也*攜帶
/// 由鎖定方法指定的關聯值，可以透過 [`into_inner`] 方法取得。
/// 關聯值的語義取決於對應的鎖定方法。
///
/// [`into_inner`]: PoisonError::into_inner
#[stable(feature = "rust1", since = "1.0.0")]
pub type LockResult<T> = Result<T, PoisonError<T>>;

/// 非阻塞鎖定方法結果的型別別名。
///
/// 更多資訊請見 [`LockResult`]。`TryLockResult` 不一定在
/// [`Err`] 型別中持有關聯的守衛，因為鎖定可能因其他原因
/// 而未被取得。
#[stable(feature = "rust1", since = "1.0.0")]
pub type TryLockResult<Guard> = Result<Guard, TryLockError<Guard>>;

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> fmt::Debug for PoisonError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PoisonError").finish_non_exhaustive()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> fmt::Display for PoisonError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        "poisoned lock: another task failed inside".fmt(f)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> Error for PoisonError<T> {}

impl<T> PoisonError<T> {
    /// 建立一個 `PoisonError`。
    ///
    /// 這通常由 [`Mutex::lock`](crate::sync::Mutex::lock)
    /// 或 [`RwLock::read`](crate::sync::RwLock::read) 等方法建立。
    ///
    /// 如果 std 是以 `panic="abort"` 建置的，此方法可能會 panic。
    #[cfg(panic = "unwind")]
    #[stable(feature = "sync_poison", since = "1.2.0")]
    pub fn new(data: T) -> PoisonError<T> {
        PoisonError { data }
    }

    /// 建立一個 `PoisonError`。
    ///
    /// 這通常由 [`Mutex::lock`](crate::sync::Mutex::lock)
    /// 或 [`RwLock::read`](crate::sync::RwLock::read) 等方法建立。
    ///
    /// 如果 std 是以 `panic="abort"` 建置的，此方法可能會 panic。
    #[cfg(not(panic = "unwind"))]
    #[stable(feature = "sync_poison", since = "1.2.0")]
    #[track_caller]
    pub fn new(_data: T) -> PoisonError<T> {
        panic!("PoisonError created in a libstd built with panic=\"abort\"")
    }

    /// 消耗此表示鎖定已中毒的錯誤，回傳關聯的資料。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::collections::HashSet;
    /// use std::sync::{Arc, Mutex};
    /// use std::thread;
    ///
    /// let mutex = Arc::new(Mutex::new(HashSet::new()));
    ///
    /// // poison the mutex
    /// let c_mutex = Arc::clone(&mutex);
    /// let _ = thread::spawn(move || {
    ///     let mut data = c_mutex.lock().unwrap();
    ///     data.insert(10);
    ///     panic!();
    /// }).join();
    ///
    /// let p_err = mutex.lock().unwrap_err();
    /// let data = p_err.into_inner();
    /// println!("recovered {} items", data.len());
    /// ```
    #[stable(feature = "sync_poison", since = "1.2.0")]
    pub fn into_inner(self) -> T {
        self.data
    }

    /// 深入此表示鎖定已中毒的錯誤，回傳關聯資料的參照。
    #[stable(feature = "sync_poison", since = "1.2.0")]
    pub fn get_ref(&self) -> &T {
        &self.data
    }

    /// 深入此表示鎖定已中毒的錯誤，回傳關聯資料的可變參照。
    #[stable(feature = "sync_poison", since = "1.2.0")]
    pub fn get_mut(&mut self) -> &mut T {
        &mut self.data
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> From<PoisonError<T>> for TryLockError<T> {
    fn from(err: PoisonError<T>) -> TryLockError<T> {
        TryLockError::Poisoned(err)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> fmt::Debug for TryLockError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            #[cfg(panic = "unwind")]
            TryLockError::Poisoned(..) => "Poisoned(..)".fmt(f),
            #[cfg(not(panic = "unwind"))]
            TryLockError::Poisoned(ref p) => match p._never {},
            TryLockError::WouldBlock => "WouldBlock".fmt(f),
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> fmt::Display for TryLockError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            #[cfg(panic = "unwind")]
            TryLockError::Poisoned(..) => "poisoned lock: another task failed inside",
            #[cfg(not(panic = "unwind"))]
            TryLockError::Poisoned(ref p) => match p._never {},
            TryLockError::WouldBlock => "try_lock failed because the operation would block",
        }
        .fmt(f)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> Error for TryLockError<T> {
    #[allow(deprecated)]
    fn cause(&self) -> Option<&dyn Error> {
        match *self {
            #[cfg(panic = "unwind")]
            TryLockError::Poisoned(ref p) => Some(p),
            #[cfg(not(panic = "unwind"))]
            TryLockError::Poisoned(ref p) => match p._never {},
            _ => None,
        }
    }
}

pub(crate) fn map_result<T, U, F>(result: LockResult<T>, f: F) -> LockResult<U>
where
    F: FnOnce(T) -> U,
{
    match result {
        Ok(t) => Ok(f(t)),
        #[cfg(panic = "unwind")]
        Err(PoisonError { data }) => Err(PoisonError::new(f(data))),
    }
}
