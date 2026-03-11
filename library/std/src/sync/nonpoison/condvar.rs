use crate::fmt;
use crate::ops::DerefMut;
use crate::sync::WaitTimeoutResult;
use crate::sync::nonpoison::{MutexGuard, mutex};
use crate::sys::sync as sys;
use crate::time::{Duration, Instant};

/// 條件變數
///
/// 關於條件變數的更多資訊，請參閱此型別的中毒變體文件，位於 [`poison::Condvar`]。
///
/// # 範例
///
/// 請注意，此 `Condvar` **不**傳播關於在持有鎖時發生恐慌的執行緒資訊。
/// 如果您需要此功能，請參閱 [`poison::Mutex`] 和 [`poison::Condvar`]。
///
/// ```
/// #![feature(nonpoison_mutex)]
/// #![feature(nonpoison_condvar)]
///
/// use std::sync::nonpoison::{Mutex, Condvar};
/// use std::sync::Arc;
/// use std::thread;
///
/// let pair = Arc::new((Mutex::new(false), Condvar::new()));
/// let pair2 = Arc::clone(&pair);
///
/// // Inside of our lock, spawn a new thread, and then wait for it to start.
/// thread::spawn(move || {
///     let (lock, cvar) = &*pair2;
///     let mut started = lock.lock();
///     *started = true;
///     // We notify the condvar that the value has changed.
///     cvar.notify_one();
/// });
///
/// // Wait for the thread to start up.
/// let (lock, cvar) = &*pair;
/// let mut started = lock.lock();
/// while !*started {
///     cvar.wait(&mut started);
/// }
/// ```
///
/// [`poison::Mutex`]: crate::sync::poison::Mutex
/// [`poison::Condvar`]: crate::sync::poison::Condvar
#[unstable(feature = "nonpoison_condvar", issue = "134645")]
pub struct Condvar {
    inner: sys::Condvar,
}

impl Condvar {
    /// 建立一個新的條件變數，可以等待和通知。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::Condvar;
    ///
    /// let condvar = Condvar::new();
    /// ```
    #[unstable(feature = "nonpoison_condvar", issue = "134645")]
    #[must_use]
    #[inline]
    pub const fn new() -> Condvar {
        Condvar { inner: sys::Condvar::new() }
    }

    /// 阻塞目前執行緒，直到此條件變數收到通知。
    ///
    /// 此函式將原子性地解鎖指定的互斥鎖（由 `guard` 表示）並阻塞目前執行緒。
    /// 這意味著在互斥鎖解鎖後邏輯上發生的任何 [`notify_one`] 或 [`notify_all`] 呼叫，
    /// 都是喚醒此執行緒的候選者。當此函式呼叫回傳時，指定的鎖定將已被重新取得。
    ///
    /// 請注意，此函式容易受到虛假喚醒的影響。條件變數通常有一個關聯的布林謂詞，
    /// 每次此函式回傳時都必須檢查謂詞以防止虛假喚醒。
    ///
    /// # Panics
    ///
    /// 如果此函式隨時間使用了超過一個互斥鎖，可能會 [`panic!`]。
    ///
    /// [`notify_one`]: Self::notify_one
    /// [`notify_all`]: Self::notify_all
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(nonpoison_mutex)]
    /// #![feature(nonpoison_condvar)]
    ///
    /// use std::sync::nonpoison::{Mutex, Condvar};
    /// use std::sync::Arc;
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock();
    /// // As long as the value inside the `Mutex<bool>` is `false`, we wait.
    /// while !*started {
    ///     cvar.wait(&mut started);
    /// }
    /// ```
    #[unstable(feature = "nonpoison_condvar", issue = "134645")]
    pub fn wait<T>(&self, guard: &mut MutexGuard<'_, T>) {
        unsafe {
            let lock = mutex::guard_lock(guard);
            self.inner.wait(lock);
        }
    }

    /// 阻塞目前執行緒，直到提供的條件變為 false。
    ///
    /// `condition` 立即被檢查；如果未滿足（回傳 `true`），將 [`wait`] 下一個通知後再次檢查。
    /// 重複此過程直到 `condition` 回傳 `false`，此時此函式回傳。
    ///
    /// 此函式將原子性地解鎖指定的互斥鎖（由 `guard` 表示）並阻塞目前執行緒。
    /// 這意味著在互斥鎖解鎖後邏輯上發生的任何 [`notify_one`] 或 [`notify_all`] 呼叫，
    /// 都是喚醒此執行緒的候選者。當此函式呼叫回傳時，指定的鎖定將已被重新取得。
    ///
    /// [`wait`]: Self::wait
    /// [`notify_one`]: Self::notify_one
    /// [`notify_all`]: Self::notify_all
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(nonpoison_mutex)]
    /// #![feature(nonpoison_condvar)]
    ///
    /// use std::sync::nonpoison::{Mutex, Condvar};
    /// use std::sync::Arc;
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(true), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut pending = lock.lock();
    ///     *pending = false;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// // As long as the value inside the `Mutex<bool>` is `true`, we wait.
    /// let mut guard = lock.lock();
    /// cvar.wait_while(&mut guard, |pending| { *pending });
    /// ```
    #[unstable(feature = "nonpoison_condvar", issue = "134645")]
    pub fn wait_while<T, F>(&self, guard: &mut MutexGuard<'_, T>, mut condition: F)
    where
        F: FnMut(&mut T) -> bool,
    {
        while condition(guard.deref_mut()) {
            self.wait(guard);
        }
    }

    /// 在此條件變數上等待通知，超過指定持續時間後逾時。
    ///
    /// 此函式的語義等同於 [`wait`]，但執行緒阻塞時間大致不超過 `dur`。
    /// 由於搶佔或平台差異等異常情況，此方法不應用於精確計時，這些情況可能導致
    /// 實際等待時間不精確地為 `dur`。
    ///
    /// 請注意，我們盡力確保等待時間以單調時鐘測量，且不受系統時間變更的影響。
    /// 此函式容易受到虛假喚醒的影響。條件變數通常有一個關聯的布林謂詞，
    /// 每次此函式回傳時都必須檢查謂詞以防止虛假喚醒。此外，由於逾時是相對於
    /// 呼叫此函式的時刻給出的，在迴圈中呼叫此函式時需要調整。
    /// [`wait_timeout_while`] 方法讓您在謂詞為 true 時等待加上逾時，並處理所有這些問題。
    ///
    /// 回傳的 [`WaitTimeoutResult`] 值表示逾時是否已確定過期。
    ///
    /// 如同 [`wait`]，無論逾時是否發生，此函式回傳時，指定的鎖定都將已被重新取得。
    ///
    /// [`wait`]: Self::wait
    /// [`wait_timeout_while`]: Self::wait_timeout_while
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(nonpoison_mutex)]
    /// #![feature(nonpoison_condvar)]
    ///
    /// use std::sync::nonpoison::{Mutex, Condvar};
    /// use std::sync::Arc;
    /// use std::thread;
    /// use std::time::Duration;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // wait for the thread to start up
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock();
    /// // as long as the value inside the `Mutex<bool>` is `false`, we wait
    /// loop {
    ///     let result = cvar.wait_timeout(&mut started, Duration::from_millis(10));
    ///     // 10 milliseconds have passed, or maybe the value changed!
    ///     if *started == true {
    ///         // We received the notification and the value has been updated, we can leave.
    ///         break
    ///     }
    /// }
    /// ```
    #[unstable(feature = "nonpoison_condvar", issue = "134645")]
    pub fn wait_timeout<T>(
        &self,
        guard: &mut MutexGuard<'_, T>,
        dur: Duration,
    ) -> WaitTimeoutResult {
        let success = unsafe {
            let lock = mutex::guard_lock(guard);
            self.inner.wait_timeout(lock, dur)
        };
        WaitTimeoutResult(!success)
    }

    /// 在此條件變數上等待通知，超過指定持續時間後逾時。
    ///
    /// 此函式的語義等同於 [`wait_while`]，但執行緒阻塞時間大致不超過 `dur`。
    /// 由於搶佔或平台差異等異常情況，此方法不應用於精確計時，這些情況可能導致
    /// 實際等待時間不精確地為 `dur`。
    ///
    /// 請注意，我們盡力確保等待時間以單調時鐘測量，且不受系統時間變更的影響。
    ///
    /// 回傳的 [`WaitTimeoutResult`] 值表示逾時是否已在條件未滿足的情況下過期。
    ///
    /// 如同 [`wait_while`]，無論逾時是否發生，此函式回傳時，指定的鎖定都將已被重新取得。
    ///
    /// [`wait_while`]: Self::wait_while
    /// [`wait_timeout`]: Self::wait_timeout
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(nonpoison_mutex)]
    /// #![feature(nonpoison_condvar)]
    ///
    /// use std::sync::nonpoison::{Mutex, Condvar};
    /// use std::sync::Arc;
    /// use std::thread;
    /// use std::time::Duration;
    ///
    /// let pair = Arc::new((Mutex::new(true), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut pending = lock.lock();
    ///     *pending = false;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // wait for the thread to start up
    /// let (lock, cvar) = &*pair;
    /// let mut guard = lock.lock();
    /// let result = cvar.wait_timeout_while(
    ///     &mut guard,
    ///     Duration::from_millis(100),
    ///     |&mut pending| pending,
    /// );
    /// if result.timed_out() {
    ///     // timed-out without the condition ever evaluating to false.
    /// }
    /// // access the locked mutex via guard
    /// ```
    #[unstable(feature = "nonpoison_condvar", issue = "134645")]
    pub fn wait_timeout_while<T, F>(
        &self,
        guard: &mut MutexGuard<'_, T>,
        dur: Duration,
        mut condition: F,
    ) -> WaitTimeoutResult
    where
        F: FnMut(&mut T) -> bool,
    {
        let start = Instant::now();

        while condition(guard.deref_mut()) {
            let timeout = match dur.checked_sub(start.elapsed()) {
                Some(timeout) => timeout,
                None => return WaitTimeoutResult(true),
            };

            self.wait_timeout(guard, timeout);
        }

        WaitTimeoutResult(false)
    }

    /// 喚醒此條件變數上一個被阻塞的執行緒。
    ///
    /// 如果此條件變數上有一個被阻塞的執行緒，它將從其對 [`wait`] 或 [`wait_timeout`] 的呼叫中被喚醒。
    /// `notify_one` 的呼叫不會以任何方式被緩衝。
    ///
    /// 若要喚醒所有執行緒，請參閱 [`notify_all`]。
    ///
    /// [`wait`]: Self::wait
    /// [`wait_timeout`]: Self::wait_timeout
    /// [`notify_all`]: Self::notify_all
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(nonpoison_mutex)]
    /// #![feature(nonpoison_condvar)]
    ///
    /// use std::sync::nonpoison::{Mutex, Condvar};
    /// use std::sync::Arc;
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_one();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock();
    /// // As long as the value inside the `Mutex<bool>` is `false`, we wait.
    /// while !*started {
    ///     cvar.wait(&mut started);
    /// }
    /// ```
    #[unstable(feature = "nonpoison_condvar", issue = "134645")]
    pub fn notify_one(&self) {
        self.inner.notify_one()
    }

    /// 喚醒此條件變數上所有被阻塞的執行緒。
    ///
    /// 此方法將確保條件變數上目前所有等待者都被喚醒。`notify_all()` 的呼叫不會以任何方式被緩衝。
    ///
    /// 若只喚醒一個執行緒，請參閱 [`notify_one`]。
    ///
    /// [`notify_one`]: Self::notify_one
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(nonpoison_mutex)]
    /// #![feature(nonpoison_condvar)]
    ///
    /// use std::sync::nonpoison::{Mutex, Condvar};
    /// use std::sync::Arc;
    /// use std::thread;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///     let mut started = lock.lock();
    ///     *started = true;
    ///     // We notify the condvar that the value has changed.
    ///     cvar.notify_all();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// let mut started = lock.lock();
    /// // As long as the value inside the `Mutex<bool>` is `false`, we wait.
    /// while !*started {
    ///     cvar.wait(&mut started);
    /// }
    /// ```
    #[unstable(feature = "nonpoison_condvar", issue = "134645")]
    pub fn notify_all(&self) {
        self.inner.notify_all()
    }
}

#[unstable(feature = "nonpoison_condvar", issue = "134645")]
impl fmt::Debug for Condvar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Condvar").finish_non_exhaustive()
    }
}

#[unstable(feature = "nonpoison_condvar", issue = "134645")]
impl Default for Condvar {
    /// 建立一個可以等待和通知的 `Condvar`。
    fn default() -> Condvar {
        Condvar::new()
    }
}
