use crate::fmt;
use crate::sync::WaitTimeoutResult;
use crate::sync::poison::{self, LockResult, MutexGuard, PoisonError, mutex};
use crate::sys::sync as sys;
use crate::time::{Duration, Instant};

/// 條件變數
///
/// 條件變數代表阻塞執行緒的能力，使其在等待事件發生時不佔用
/// CPU 時間。條件變數通常與一個布林謂詞（條件）和一個互斥鎖
/// 相關聯。謂詞在確定執行緒必須阻塞之前，總是在互斥鎖內部
/// 進行驗證。
///
/// 此模組中的函式將阻塞當前的**執行緒**執行。
/// 請注意，任何嘗試在同一個條件變數上使用多個互斥鎖的行為
/// 可能會導致執行時 panic。
///
/// # 範例
///
/// ```
/// use std::sync::{Arc, Mutex, Condvar};
/// use std::thread;
///
/// let pair = Arc::new((Mutex::new(false), Condvar::new()));
/// let pair2 = Arc::clone(&pair);
///
/// // Inside of our lock, spawn a new thread, and then wait for it to start.
/// thread::spawn(move || {
///     let (lock, cvar) = &*pair2;
///     let mut started = lock.lock().unwrap();
///     *started = true;
///     // We notify the condvar that the value has changed.
///     cvar.notify_one();
/// });
///
/// // Wait for the thread to start up.
/// let (lock, cvar) = &*pair;
/// let mut started = lock.lock().unwrap();
/// while !*started {
///     started = cvar.wait(started).unwrap();
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
pub struct Condvar {
    inner: sys::Condvar,
}

impl Condvar {
    /// 建立一個新的條件變數，準備好被等待和通知。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::Condvar;
    ///
    /// let condvar = Condvar::new();
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_locks", since = "1.63.0")]
    #[must_use]
    #[inline]
    pub const fn new() -> Condvar {
        Condvar { inner: sys::Condvar::new() }
    }

    /// 阻塞當前執行緒直到此條件變數收到通知。
    ///
    /// 此函式將原子地解鎖指定的互斥鎖（由 `guard` 表示）並阻塞
    /// 當前執行緒。這表示在互斥鎖解鎖後邏輯上發生的任何
    /// [`notify_one`] 或 [`notify_all`] 呼叫都是喚醒此執行緒的
    /// 候選。當此函式呼叫回傳時，指定的鎖將已被重新取得。
    ///
    /// 請注意，此函式容易出現虛假喚醒。條件變數通常與它們
    /// 相關聯的布林謂詞，每次此函式回傳時都必須檢查謂詞
    /// 以防止虛假喚醒。
    ///
    /// # 錯誤
    ///
    /// 如果此執行緒重新取得鎖時，正在等待的互斥鎖已中毒，
    /// 此函式將回傳錯誤。更多資訊，請見 [`Mutex`] 型別上
    /// 關於 [poisoning] 的資訊。
    ///
    /// # Panics
    ///
    /// 如果此函式隨時間與超過一個互斥鎖一起使用，可能會
    /// [`panic!`]。
    ///
    /// [`notify_one`]: Self::notify_one
    /// [`notify_all`]: Self::notify_all
    /// [poisoning]: super::Mutex#poisoning
    /// [`Mutex`]: super::Mutex
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex, Condvar};
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock().unwrap();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock().unwrap();
    /// // As long as the value inside the `Mutex<bool>` is `false`, we wait.
    /// while !*started {
    ///     started = cvar.wait(started).unwrap();
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn wait<'a, T>(&self, guard: MutexGuard<'a, T>) -> LockResult<MutexGuard<'a, T>> {
        let poisoned = unsafe {
            let lock = mutex::guard_lock(&guard);
            self.inner.wait(lock);
            mutex::guard_poison(&guard).get()
        };
        if poisoned { Err(PoisonError::new(guard)) } else { Ok(guard) }
    }

    /// 阻塞當前執行緒直到提供的條件變為 false。
    ///
    /// `condition` 會立即被檢查；如果不滿足（回傳 `true`），這將
    /// [`wait`] 下一個通知然後再次檢查。這將重複直到 `condition`
    /// 回傳 `false`，此時此函式回傳。
    ///
    /// 此函式將原子地解鎖指定的互斥鎖（由 `guard` 表示）並阻塞
    /// 當前執行緒。這表示在互斥鎖解鎖後邏輯上發生的任何
    /// [`notify_one`] 或 [`notify_all`] 呼叫都是喚醒此執行緒的
    /// 候選。當此函式呼叫回傳時，指定的鎖將已被重新取得。
    ///
    /// # 錯誤
    ///
    /// 如果此執行緒重新取得鎖時，正在等待的互斥鎖已中毒，
    /// 此函式將回傳錯誤。更多資訊，請見 [`Mutex`] 型別上
    /// 關於 [poisoning] 的資訊。
    ///
    /// [`wait`]: Self::wait
    /// [`notify_one`]: Self::notify_one
    /// [`notify_all`]: Self::notify_all
    /// [poisoning]: super::Mutex#poisoning
    /// [`Mutex`]: super::Mutex
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex, Condvar};
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(true), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut pending = lock.lock().unwrap();
    ///     *pending = false;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// // As long as the value inside the `Mutex<bool>` is `true`, we wait.
    /// let _guard = cvar.wait_while(lock.lock().unwrap(), |pending| { *pending }).unwrap();
    /// ```
    #[stable(feature = "wait_until", since = "1.42.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn wait_while<'a, T, F>(
        &self,
        mut guard: MutexGuard<'a, T>,
        mut condition: F,
    ) -> LockResult<MutexGuard<'a, T>>
    where
        F: FnMut(&mut T) -> bool,
    {
        while condition(&mut *guard) {
            guard = self.wait(guard)?;
        }
        Ok(guard)
    }

    /// 在此條件變數上等待通知，在指定持續時間後逾時。
    ///
    /// 此函式的語義等同於 [`wait`]，但執行緒將被阻塞大約
    /// 不超過 `ms` 毫秒。由於搶佔或平台差異等異常情況，
    /// 此方法不應用於精確計時，這些情況可能導致實際等待
    /// 時間與 `ms` 不完全相符。
    ///
    /// 請注意，盡力確保等待時間使用單調時鐘測量，
    /// 且不受系統時間變更的影響。
    ///
    /// 只有在已知逾時已過時，回傳的布林值才為 `false`。
    ///
    /// 和 [`wait`] 一樣，指定的鎖將在此函式回傳時被重新取得，
    /// 無論逾時是否已過。
    ///
    /// [`wait`]: Self::wait
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex, Condvar};
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock().unwrap();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock().unwrap();
    /// // As long as the value inside the `Mutex<bool>` is `false`, we wait.
    /// loop {
    ///     let result = cvar.wait_timeout_ms(started, 10).unwrap();
    ///     // 10 milliseconds have passed, or maybe the value changed!
    ///     started = result.0;
    ///     if *started == true {
    ///         // We received the notification and the value has been updated, we can leave.
    ///         break
    ///     }
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    #[deprecated(since = "1.6.0", note = "replaced by `std::sync::Condvar::wait_timeout`")]
    pub fn wait_timeout_ms<'a, T>(
        &self,
        guard: MutexGuard<'a, T>,
        ms: u32,
    ) -> LockResult<(MutexGuard<'a, T>, bool)> {
        let res = self.wait_timeout(guard, Duration::from_millis(ms as u64));
        poison::map_result(res, |(a, b)| (a, !b.timed_out()))
    }

    /// 在此條件變數上等待通知，在指定持續時間後逾時。
    ///
    /// 此函式的語義等同於 [`wait`]，但執行緒將被阻塞大約
    /// 不超過 `dur`。由於搶佔或平台差異等異常情況，此方法
    /// 不應用於精確計時，這些情況可能導致實際等待時間與
    /// `dur` 不完全相符。
    ///
    /// 請注意，盡力確保等待時間使用單調時鐘測量，且不受
    /// 系統時間變更的影響。此函式容易出現虛假喚醒。條件
    /// 變數通常與它們相關聯的布林謂詞，每次此函式回傳時
    /// 都必須檢查謂詞以防止虛假喚醒。此外，由於逾時是
    /// 相對於此函式被呼叫的時刻給出的，在迴圈中呼叫此
    /// 函式時需要進行調整。[`wait_timeout_while`] 方法讓您
    /// 在謂詞為 true 時帶逾時等待，同時處理所有這些問題。
    ///
    /// 回傳的 [`WaitTimeoutResult`] 值指示逾時是否已過。
    ///
    /// 和 [`wait`] 一樣，指定的鎖將在此函式回傳時被重新取得，
    /// 無論逾時是否已過。
    ///
    /// [`wait`]: Self::wait
    /// [`wait_timeout_while`]: Self::wait_timeout_while
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex, Condvar};
    /// use std::thread;
    /// use std::time::Duration;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock().unwrap();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // wait for the thread to start up
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock().unwrap();
    /// // as long as the value inside the `Mutex<bool>` is `false`, we wait
    /// loop {
    ///     let result = cvar.wait_timeout(started, Duration::from_millis(10)).unwrap();
    ///     // 10 milliseconds have passed, or maybe the value changed!
    ///     started = result.0;
    ///     if *started == true {
    ///         // We received the notification and the value has been updated, we can leave.
    ///         break
    ///     }
    /// }
    /// ```
    #[stable(feature = "wait_timeout", since = "1.5.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn wait_timeout<'a, T>(
        &self,
        guard: MutexGuard<'a, T>,
        dur: Duration,
    ) -> LockResult<(MutexGuard<'a, T>, WaitTimeoutResult)> {
        let (poisoned, result) = unsafe {
            let lock = mutex::guard_lock(&guard);
            let success = self.inner.wait_timeout(lock, dur);
            (mutex::guard_poison(&guard).get(), WaitTimeoutResult(!success))
        };
        if poisoned { Err(PoisonError::new((guard, result))) } else { Ok((guard, result)) }
    }

    /// 在此條件變數上等待通知，在指定持續時間後逾時。
    ///
    /// 此函式的語義等同於 [`wait_while`]，但執行緒將被阻塞
    /// 大約不超過 `dur`。由於搶佔或平台差異等異常情況，
    /// 此方法不應用於精確計時，這些情況可能導致實際等待
    /// 時間與 `dur` 不完全相符。
    ///
    /// 請注意，盡力確保等待時間使用單調時鐘測量，且不受
    /// 系統時間變更的影響。
    ///
    /// 回傳的 [`WaitTimeoutResult`] 值指示逾時是否已過且
    /// 條件未被滿足。
    ///
    /// 和 [`wait_while`] 一樣，指定的鎖將在此函式回傳時被
    /// 重新取得，無論逾時是否已過。
    ///
    /// [`wait_while`]: Self::wait_while
    /// [`wait_timeout`]: Self::wait_timeout
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex, Condvar};
    /// use std::thread;
    /// use std::time::Duration;
    ///
    /// let pair = Arc::new((Mutex::new(true), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut pending = lock.lock().unwrap();
    ///     *pending = false;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // wait for the thread to start up
    /// let (lock, cvar) = &*pair;
    /// let result = cvar.wait_timeout_while(
    ///     lock.lock().unwrap(),
    ///     Duration::from_millis(100),
    ///     |&mut pending| pending,
    /// ).unwrap();
    /// if result.1.timed_out() {
    ///     // timed-out without the condition ever evaluating to false.
    /// }
    /// // access the locked mutex via result.0
    /// ```
    #[stable(feature = "wait_timeout_until", since = "1.42.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn wait_timeout_while<'a, T, F>(
        &self,
        mut guard: MutexGuard<'a, T>,
        dur: Duration,
        mut condition: F,
    ) -> LockResult<(MutexGuard<'a, T>, WaitTimeoutResult)>
    where
        F: FnMut(&mut T) -> bool,
    {
        let start = Instant::now();
        loop {
            if !condition(&mut *guard) {
                return Ok((guard, WaitTimeoutResult(false)));
            }
            let timeout = match dur.checked_sub(start.elapsed()) {
                Some(timeout) => timeout,
                None => return Ok((guard, WaitTimeoutResult(true))),
            };
            guard = self.wait_timeout(guard, timeout)?.0;
        }
    }

    /// 喚醒此條件變數上的一個被阻塞的執行緒。
    ///
    /// 如果此條件變數上有被阻塞的執行緒，則它將從對 [`wait`]
    /// 或 [`wait_timeout`] 的呼叫中被喚醒。`notify_one` 的呼叫
    /// 不會以任何方式被緩衝。
    ///
    /// 若要喚醒所有執行緒，請見 [`notify_all`]。
    ///
    /// [`wait`]: Self::wait
    /// [`wait_timeout`]: Self::wait_timeout
    /// [`notify_all`]: Self::notify_all
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex, Condvar};
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock().unwrap();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock().unwrap();
    /// // As long as the value inside the `Mutex<bool>` is `false`, we wait.
    /// while !*started {
    ///     started = cvar.wait(started).unwrap();
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn notify_one(&self) {
        self.inner.notify_one()
    }

    /// 喚醒此條件變數上所有被阻塞的執行緒。
    ///
    /// 此方法將確保條件變數上任何當前等待者都被喚醒。
    /// `notify_all()` 的呼叫不會以任何方式被緩衝。
    ///
    /// 若只要喚醒一個執行緒，請見 [`notify_one`]。
    ///
    /// [`notify_one`]: Self::notify_one
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::{Arc, Mutex, Condvar};
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock().unwrap();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_all();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock().unwrap();
    /// // As long as the value inside the `Mutex<bool>` is `false`, we wait.
    /// while !*started {
    ///     started = cvar.wait(started).unwrap();
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_should_not_be_called_on_const_items]
    pub fn notify_all(&self) {
        self.inner.notify_all()
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Condvar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Condvar").finish_non_exhaustive()
    }
}

#[stable(feature = "condvar_default", since = "1.10.0")]
impl Default for Condvar {
    /// 建立一個準備好被等待和通知的 `Condvar`。
    fn default() -> Condvar {
        Condvar::new()
    }
}
