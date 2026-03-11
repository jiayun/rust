//! 「一次性初始化」原語
//!
//! 此原語用於執行一次性初始化。一個典型的使用案例是初始化 FFI 函式庫。

use crate::fmt;
use crate::panic::{RefUnwindSafe, UnwindSafe};
use crate::sys::sync as sys;

/// 用於一次性全域執行的低階同步原語。
///
/// 過去，這是 `std` 中唯一的「執行一次」同步機制。
/// 其他函式庫在 [`OnceLock<T>`] 或 [`LazyLock<T, F>`] 被加入 `std` 之前，
/// 就已使用 `Once` 實作了新穎的同步型別。
/// 特別是 `OnceLock<T>` 在功能上已取代 `Once`，
/// 當 `Once` 與資料相關聯時，應優先使用 `OnceLock<T>`。
///
/// 此型別只能透過 [`Once::new()`] 建構。
///
/// # 範例
///
/// ```
/// use std::sync::Once;
///
/// static START: Once = Once::new();
///
/// START.call_once(|| {
///     // run initialization here
/// });
/// ```
///
/// [`OnceLock<T>`]: crate::sync::OnceLock
/// [`LazyLock<T, F>`]: crate::sync::LazyLock
#[stable(feature = "rust1", since = "1.0.0")]
pub struct Once {
    inner: sys::Once,
}

#[stable(feature = "sync_once_unwind_safe", since = "1.59.0")]
impl UnwindSafe for Once {}

#[stable(feature = "sync_once_unwind_safe", since = "1.59.0")]
impl RefUnwindSafe for Once {}

/// 傳遞給 [`Once::call_once_force()`] 閉包參數的狀態。
/// 此狀態可用於查詢 [`Once`] 的中毒（poison）狀態。
#[stable(feature = "once_poison", since = "1.51.0")]
pub struct OnceState {
    pub(crate) inner: sys::OnceState,
}

/// 用於不同平台上 `sys::sync::once` 的內部實作以及
/// [`LazyLock`](crate::sync::LazyLock) 實作。
pub(crate) enum OnceExclusiveState {
    Incomplete,
    Poisoned,
    Complete,
}

/// 靜態 [`Once`] 值的初始化值。
///
/// # 範例
///
/// ```
/// use std::sync::{Once, ONCE_INIT};
///
/// static START: Once = ONCE_INIT;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(
    since = "1.38.0",
    note = "the `Once::new()` function is now preferred",
    suggestion = "Once::new()"
)]
pub const ONCE_INIT: Once = Once::new();

impl Once {
    /// 建立一個新的 `Once` 值。
    #[inline]
    #[stable(feature = "once_new", since = "1.2.0")]
    #[rustc_const_stable(feature = "const_once_new", since = "1.32.0")]
    #[must_use]
    pub const fn new() -> Once {
        Once { inner: sys::Once::new() }
    }

    /// 執行一次且僅執行一次初始化程序。若這是 `call_once` 第一次被呼叫，
    /// 將執行給定的閉包，否則該程序將*不*被呼叫。
    ///
    /// 若另一個初始化程序正在執行中，此方法將阻塞呼叫的執行緒。
    ///
    /// 當此函式回傳時，保證某些初始化已執行且完成
    /// （不一定是指定的閉包）。同時也保證，
    /// 在此時間點，其他執行緒可以可靠地觀察到由已執行閉包所進行的任何記憶體寫入
    /// （閉包與回傳後執行的程式碼之間存在 happens-before 關係）。
    ///
    /// 若給定的閉包遞迴地在同一個 [`Once`] 實例上呼叫 `call_once`，
    /// 確切行為未有規範：允許的結果是 panic 或死鎖。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::Once;
    ///
    /// static mut VAL: usize = 0;
    /// static INIT: Once = Once::new();
    ///
    /// // Accessing a `static mut` is unsafe much of the time, but if we do so
    /// // in a synchronized fashion (e.g., write once or read all) then we're
    /// // good to go!
    /// //
    /// // This function will only call `expensive_computation` once, and will
    /// // otherwise always return the value returned from the first invocation.
    /// fn get_cached_val() -> usize {
    ///     unsafe {
    ///         INIT.call_once(|| {
    ///             VAL = expensive_computation();
    ///         });
    ///         VAL
    ///     }
    /// }
    ///
    /// fn expensive_computation() -> usize {
    ///     // ...
    /// # 2
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// 即使在許多執行緒中並發呼叫，閉包 `f` 也只會執行一次。
    /// 但如果該閉包發生 panic，則會*中毒*（poison）此 [`Once`] 實例，
    /// 導致所有未來對 `call_once` 的呼叫也會 panic。
    ///
    /// 這類似於[互斥鎖中毒][poison]，但此機制保證絕不會跳過 `f` 中的 panic。
    ///
    /// [poison]: struct.Mutex.html#poisoning
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[track_caller]
    #[rustc_should_not_be_called_on_const_items]
    pub fn call_once<F>(&self, f: F)
    where
        F: FnOnce(),
    {
        // Fast path check
        if self.inner.is_completed() {
            return;
        }

        let mut f = Some(f);
        self.inner.call(false, &mut |_| f.take().unwrap()());
    }

    /// 執行與 [`call_once()`] 相同的功能，但忽略中毒狀態。
    ///
    /// 與 [`call_once()`] 不同，若此 [`Once`] 已被中毒
    /// （即先前對 [`call_once()`] 或 [`call_once_force()`] 的呼叫導致 panic），
    /// 呼叫 [`call_once_force()`] 仍會呼叫閉包 `f` 且_不會_立即 panic。
    /// 若 `f` 發生 panic，[`Once`] 將保持中毒狀態。
    /// 若 `f` _未_ panic，[`Once`] 將不再處於中毒狀態，
    /// 且所有未來對 [`call_once()`] 或 [`call_once_force()`] 的呼叫都將成為無操作。
    ///
    /// 閉包 `f` 會收到一個 [`OnceState`] 結構，可用於查詢 [`Once`] 的中毒狀態。
    ///
    /// [`call_once()`]: Once::call_once
    /// [`call_once_force()`]: Once::call_once_force
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::Once;
    /// use std::thread;
    ///
    /// static INIT: Once = Once::new();
    ///
    /// // poison the once
    /// let handle = thread::spawn(|| {
    ///     INIT.call_once(|| panic!());
    /// });
    /// assert!(handle.join().is_err());
    ///
    /// // poisoning propagates
    /// let handle = thread::spawn(|| {
    ///     INIT.call_once(|| {});
    /// });
    /// assert!(handle.join().is_err());
    ///
    /// // call_once_force will still run and reset the poisoned state
    /// INIT.call_once_force(|state| {
    ///     assert!(state.is_poisoned());
    /// });
    ///
    /// // once any success happens, we stop propagating the poison
    /// INIT.call_once(|| {});
    /// ```
    #[inline]
    #[stable(feature = "once_poison", since = "1.51.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn call_once_force<F>(&self, f: F)
    where
        F: FnOnce(&OnceState),
    {
        // Fast path check
        if self.inner.is_completed() {
            return;
        }

        let mut f = Some(f);
        self.inner.call(true, &mut |p| f.take().unwrap()(p));
    }

    /// 若某次 [`call_once()`] 呼叫已成功完成，則回傳 `true`。
    /// 具體而言，在下列情況下 `is_completed` 將回傳 false：
    ///   * [`call_once()`] 從未被呼叫，
    ///   * [`call_once()`] 已被呼叫，但尚未完成，
    ///   * 此 [`Once`] 實例已被中毒
    ///
    /// 此函式回傳 `false` 不代表 [`Once`] 尚未被執行。例如，
    /// 它可能在 `is_completed` 開始執行和回傳之間的時間內被執行，
    /// 在這種情況下 `false` 的回傳值將是過時的（但仍然允許）。
    ///
    /// [`call_once()`]: Once::call_once
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::Once;
    ///
    /// static INIT: Once = Once::new();
    ///
    /// assert_eq!(INIT.is_completed(), false);
    /// INIT.call_once(|| {
    ///     assert_eq!(INIT.is_completed(), false);
    /// });
    /// assert_eq!(INIT.is_completed(), true);
    /// ```
    ///
    /// ```
    /// use std::sync::Once;
    /// use std::thread;
    ///
    /// static INIT: Once = Once::new();
    ///
    /// assert_eq!(INIT.is_completed(), false);
    /// let handle = thread::spawn(|| {
    ///     INIT.call_once(|| panic!());
    /// });
    /// assert!(handle.join().is_err());
    /// assert_eq!(INIT.is_completed(), false);
    /// ```
    #[stable(feature = "once_is_completed", since = "1.43.0")]
    #[inline]
    pub fn is_completed(&self) -> bool {
        self.inner.is_completed()
    }

    /// 阻塞當前執行緒直到初始化完成。
    ///
    /// # Example
    ///
    /// ```rust
    /// use std::sync::Once;
    /// use std::thread;
    ///
    /// static READY: Once = Once::new();
    ///
    /// let thread = thread::spawn(|| {
    ///     READY.wait();
    ///     println!("everything is ready");
    /// });
    ///
    /// READY.call_once(|| println!("performing setup"));
    /// ```
    ///
    /// # Panics
    ///
    /// 若此 [`Once`] 因初始化閉包 panic 而被中毒，此方法也會 panic。
    /// 若不需要此行為，請使用 [`wait_force`](Self::wait_force)。
    #[stable(feature = "once_wait", since = "1.86.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn wait(&self) {
        if !self.inner.is_completed() {
            self.inner.wait(false);
        }
    }

    /// 阻塞當前執行緒直到初始化完成，忽略中毒狀態。
    ///
    /// 若此 [`Once`] 已被中毒，此函式將阻塞直到它完成，
    /// 不同於 [`Once::wait()`] 在此情況下會 panic。
    #[stable(feature = "once_wait", since = "1.86.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn wait_force(&self) {
        if !self.inner.is_completed() {
            self.inner.wait(true);
        }
    }

    /// 回傳 `Once` 實例的當前狀態。
    ///
    /// 由於此方法接受可變參照，因此當前不可能有初始化正在進行，
    /// 所以狀態必定是「未完成」、「已中毒」或「已完成」之一。
    #[inline]
    pub(crate) fn state(&mut self) -> OnceExclusiveState {
        self.inner.state()
    }

    /// 設定 `Once` 實例的當前狀態。
    ///
    /// 由於此方法接受可變參照，因此當前不可能有初始化正在進行，
    /// 所以狀態必定是「未完成」、「已中毒」或「已完成」之一。
    #[inline]
    pub(crate) fn set_state(&mut self, new_state: OnceExclusiveState) {
        self.inner.set_state(new_state);
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Once {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Once").finish_non_exhaustive()
    }
}

impl OnceState {
    /// 若在傳遞給 [`Once::call_once_force()`] 的閉包被呼叫之前，
    /// 相關聯的 [`Once`] 已被中毒，則回傳 `true`。
    ///
    /// # 範例
    ///
    /// 已中毒的 [`Once`]：
    ///
    /// ```
    /// use std::sync::Once;
    /// use std::thread;
    ///
    /// static INIT: Once = Once::new();
    ///
    /// // poison the once
    /// let handle = thread::spawn(|| {
    ///     INIT.call_once(|| panic!());
    /// });
    /// assert!(handle.join().is_err());
    ///
    /// INIT.call_once_force(|state| {
    ///     assert!(state.is_poisoned());
    /// });
    /// ```
    ///
    /// 未中毒的 [`Once`]：
    ///
    /// ```
    /// use std::sync::Once;
    ///
    /// static INIT: Once = Once::new();
    ///
    /// INIT.call_once_force(|state| {
    ///     assert!(!state.is_poisoned());
    /// });
    #[stable(feature = "once_poison", since = "1.51.0")]
    #[inline]
    pub fn is_poisoned(&self) -> bool {
        self.inner.is_poisoned()
    }

    /// 在不明確 panic 的情況下中毒相關聯的 [`Once`]。
    // NOTE: This is currently only exposed for `OnceLock`.
    #[inline]
    pub(crate) fn poison(&self) {
        self.inner.poison();
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for OnceState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OnceState").field("poisoned", &self.is_poisoned()).finish()
    }
}
