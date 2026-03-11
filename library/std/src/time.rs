//! 時間量化。
//!
//! # 範例
//!
//! 有多種方式可以建立新的 [`Duration`]：
//!
//! ```
//! # use std::time::Duration;
//! let five_seconds = Duration::from_secs(5);
//! assert_eq!(five_seconds, Duration::from_millis(5_000));
//! assert_eq!(five_seconds, Duration::from_micros(5_000_000));
//! assert_eq!(five_seconds, Duration::from_nanos(5_000_000_000));
//!
//! let ten_seconds = Duration::from_secs(10);
//! let seven_nanos = Duration::from_nanos(7);
//! let total = ten_seconds + seven_nanos;
//! assert_eq!(total, Duration::new(10, 7));
//! ```
//!
//! 使用 [`Instant`] 來計算一個函式執行所花費的時間：
//!
//! ```ignore (incomplete)
//! let now = Instant::now();
//!
//! // Calling a slow function, it may take a while
//! slow_function();
//!
//! let elapsed_time = now.elapsed();
//! println!("Running slow_function() took {} seconds.", elapsed_time.as_secs());
//! ```

#![stable(feature = "time", since = "1.3.0")]

#[stable(feature = "time", since = "1.3.0")]
pub use core::time::Duration;
#[stable(feature = "duration_checked_float", since = "1.66.0")]
pub use core::time::TryFromFloatSecsError;

use crate::error::Error;
use crate::fmt;
use crate::ops::{Add, AddAssign, Sub, SubAssign};
use crate::sys::{FromInner, IntoInner, time};

/// 單調非遞減時鐘的計量值。
/// 不透明型別，僅能與 [`Duration`] 搭配使用。
///
/// 除非遭遇[平台錯誤][platform bugs]，`Instant` 始終保證不小於之前所測量的任何時刻，
/// 因此常用於基準測試或計算某項操作所需時間等任務。
///
/// 但請注意，`Instant` **不**保證是**穩定**的。換句話說，底層時鐘的每個刻度長度可能不同
///（例如某些秒可能比其他秒更長）。時刻可能向前跳躍或發生時間膨脹（變快或變慢），
/// 但永遠不會向後退。
/// 作為這項非保證的一部分，系統暫停是否計入已過時間也未作規定，
/// 此行為因平台和 Rust 版本而異。
///
/// `Instant` 是不透明型別，只能與彼此進行比較。沒有方法可以從 `Instant` 取得
/// 「秒數」，它只允許測量兩個時刻之間的持續時間（或比較兩個時刻）。
///
/// `Instant` 結構體的大小可能因目標作業系統而異。
///
/// 範例：
///
/// ```no_run
/// use std::time::{Duration, Instant};
/// use std::thread::sleep;
///
/// fn main() {
///    let now = Instant::now();
///
///    // we sleep for 2 seconds
///    sleep(Duration::new(2, 0));
///    // it prints '2'
///    println!("{}", now.elapsed().as_secs());
/// }
/// ```
///
/// [platform bugs]: Instant#monotonicity
///
/// # 作業系統特定行為
///
/// `Instant` 是系統特定型別的包裝器，其行為可能因底層作業系統而異。例如，
/// 下列程式碼片段在 Linux 上可正常執行，但在 macOS 上會 panic：
///
/// ```no_run
/// use std::time::{Instant, Duration};
///
/// let now = Instant::now();
/// let days_per_10_millennia = 365_2425;
/// let solar_seconds_per_day = 60 * 60 * 24;
/// let millennium_in_solar_seconds = 31_556_952_000;
/// assert_eq!(millennium_in_solar_seconds, days_per_10_millennia * solar_seconds_per_day / 10);
///
/// let duration = Duration::new(millennium_in_solar_seconds, 0);
/// println!("{:?}", now + duration);
/// ```
///
/// 對於跨平台程式碼，您可以放心使用最長約一百年的持續時間。
///
/// # 底層系統呼叫
///
/// 以下系統呼叫是 `now()` [目前][currently]用於取得目前時間的方式：
///
/// |  平台     |               系統呼叫                                               |
/// |-----------|----------------------------------------------------------------------|
/// | SGX       | [`insecure_time` usercall]. More information on [timekeeping in SGX] |
/// | UNIX      | [clock_gettime] with `CLOCK_MONOTONIC`                               |
/// | Darwin    | [clock_gettime] with `CLOCK_UPTIME_RAW`                              |
/// | VXWorks   | [clock_gettime] with `CLOCK_MONOTONIC`                               |
/// | SOLID     | `get_tim`                                                            |
/// | WASI      | [__wasi_clock_time_get] with `monotonic`                             |
/// | Windows   | [QueryPerformanceCounter]                                            |
///
/// [currently]: crate::io#platform-specific-behavior
/// [QueryPerformanceCounter]: https://docs.microsoft.com/en-us/windows/win32/api/profileapi/nf-profileapi-queryperformancecounter
/// [`insecure_time` usercall]: https://edp.fortanix.com/docs/api/fortanix_sgx_abi/struct.Usercalls.html#method.insecure_time
/// [timekeeping in SGX]: https://edp.fortanix.com/docs/concepts/rust-std/#codestdtimecode
/// [__wasi_clock_time_get]: https://github.com/WebAssembly/WASI/blob/main/legacy/preview1/docs.md#clock_time_get
/// [clock_gettime]: https://pubs.opengroup.org/onlinepubs/9799919799/functions/clock_getres.html
///
/// **免責聲明：** 這些系統呼叫可能隨時間而改變。
///
/// > 注意：像 [`add`] 這樣的數學運算，若底層結構無法表示新的時間點，可能會 panic。
///
/// [`add`]: Instant::add
///
/// ## 單調性
///
/// 在所有平台上，`Instant` 會嘗試使用提供單調行為保證的 OS API（若可用），
/// 所有[第一層][tier 1]平台均適用此保證。
/// 實務上，在罕見情況下，此保證可能因硬體、虛擬化或作業系統錯誤而遭到破壞。
/// 為了解決這些錯誤及不提供單調時鐘的平台，
/// [`duration_since`]、[`elapsed`] 和 [`sub`] 會飽和至零。
/// 在較舊的 Rust 版本中，這會導致 panic。
/// [`checked_duration_since`] 可用於偵測和處理單調性被違反，
/// 或 `Instant` 以錯誤順序相減的情況。
///
/// 此解決方案會遮蓋程式中較早和較晚時刻意外互換的錯誤。
/// 因此，未來的 Rust 版本可能會重新引入 panic。
///
/// [tier 1]: https://doc.rust-lang.org/rustc/platform-support.html
/// [`duration_since`]: Instant::duration_since
/// [`elapsed`]: Instant::elapsed
/// [`sub`]: Instant::sub
/// [`checked_duration_since`]: Instant::checked_duration_since
///
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[stable(feature = "time2", since = "1.8.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "Instant")]
pub struct Instant(time::Instant);

/// 系統時鐘的計量值，適用於與檔案系統或其他行程等外部實體通訊。
///
/// 與 [`Instant`] 型別不同，此時間計量**不是單調的**。這意味著您可以先儲存一個檔案
/// 到檔案系統，然後再儲存另一個檔案，**而第二個檔案的 `SystemTime` 計量值可能早於
/// 第一個**。換句話說，在實際時間上發生於另一操作之後的操作，其 `SystemTime` 可能更早！
///
/// 因此，比較兩個 `SystemTime` 實例以了解它們之間的持續時間時，
/// 會回傳 [`Result`] 而非不可失敗的 [`Duration`]，
/// 以表示這種時間漂移可能發生且需要處理。
///
/// 雖然 `SystemTime` 無法直接檢查，但此模組中提供了 [`UNIX_EPOCH`] 常數作為
/// 時間錨點，用於了解 `SystemTime` 的相關資訊。透過計算與此固定時間點的持續時間，
/// `SystemTime` 可以轉換為人類可讀的時間，或其他字串表示。
///
/// `SystemTime` 結構體的大小可能因目標作業系統而異。
///
/// `SystemTime` 不計算閏秒。
/// `SystemTime::now()` 在閏秒附近的行為與作業系統的掛鐘相同。
/// 閏秒附近的精確行為（例如時鐘看起來是否變慢、變快、停止或跳躍）
/// 取決於平台和設定，因此不應依賴此行為。
///
/// 範例：
///
/// ```no_run
/// use std::time::{Duration, SystemTime};
/// use std::thread::sleep;
///
/// fn main() {
///    let now = SystemTime::now();
///
///    // we sleep for 2 seconds
///    sleep(Duration::new(2, 0));
///    match now.elapsed() {
///        Ok(elapsed) => {
///            // it prints '2'
///            println!("{}", elapsed.as_secs());
///        }
///        Err(e) => {
///            // the system clock went backwards!
///            println!("Great Scott! {e:?}");
///        }
///    }
/// }
/// ```
///
/// # 平台特定行為
///
/// `SystemTime` 的精度可能取決於底層作業系統特定的時間格式。
/// 例如，Windows 上時間以 100 奈秒為單位表示，而 Linux 可以表示奈秒間隔。
///
/// 以下系統呼叫是 `now()` [目前][currently]用於取得目前時間的方式：
///
/// |  平台     |               系統呼叫                                               |
/// |-----------|----------------------------------------------------------------------|
/// | SGX       | [`insecure_time` usercall]. More information on [timekeeping in SGX] |
/// | UNIX      | [clock_gettime (Realtime Clock)]                                     |
/// | Darwin    | [clock_gettime (Realtime Clock)]                                     |
/// | VXWorks   | [clock_gettime (Realtime Clock)]                                     |
/// | SOLID     | `SOLID_RTC_ReadTime`                                                 |
/// | WASI      | [__wasi_clock_time_get (Realtime Clock)]                             |
/// | Windows   | [GetSystemTimePreciseAsFileTime] / [GetSystemTimeAsFileTime]         |
///
/// [currently]: crate::io#platform-specific-behavior
/// [`insecure_time` usercall]: https://edp.fortanix.com/docs/api/fortanix_sgx_abi/struct.Usercalls.html#method.insecure_time
/// [timekeeping in SGX]: https://edp.fortanix.com/docs/concepts/rust-std/#codestdtimecode
/// [clock_gettime (Realtime Clock)]: https://pubs.opengroup.org/onlinepubs/9799919799/functions/clock_getres.html
/// [__wasi_clock_time_get (Realtime Clock)]: https://github.com/WebAssembly/WASI/blob/main/legacy/preview1/docs.md#clock_time_get
/// [GetSystemTimePreciseAsFileTime]: https://docs.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemtimepreciseasfiletime
/// [GetSystemTimeAsFileTime]: https://docs.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemtimeasfiletime
///
/// **免責聲明：** 這些系統呼叫可能隨時間而改變。
///
/// > 注意：像 [`add`] 這樣的數學運算，若底層結構無法表示新的時間點，可能會 panic。
///
/// [`add`]: SystemTime::add
/// [`UNIX_EPOCH`]: SystemTime::UNIX_EPOCH
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[stable(feature = "time2", since = "1.8.0")]
pub struct SystemTime(time::SystemTime);

/// 從 `SystemTime` 的 `duration_since` 和 `elapsed` 方法回傳的錯誤，
/// 用於了解系統時間在相反方向上偏離了多遠。
///
/// # 範例
///
/// ```no_run
/// use std::thread::sleep;
/// use std::time::{Duration, SystemTime};
///
/// let sys_time = SystemTime::now();
/// sleep(Duration::from_secs(1));
/// let new_sys_time = SystemTime::now();
/// match sys_time.duration_since(new_sys_time) {
///     Ok(_) => {}
///     Err(e) => println!("SystemTimeError difference: {:?}", e.duration()),
/// }
/// ```
#[derive(Clone, Debug)]
#[stable(feature = "time2", since = "1.8.0")]
pub struct SystemTimeError(Duration);

impl Instant {
    /// 回傳對應於「現在」的時刻。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::time::Instant;
    ///
    /// let now = Instant::now();
    /// ```
    #[must_use]
    #[stable(feature = "time2", since = "1.8.0")]
    #[cfg_attr(not(test), rustc_diagnostic_item = "instant_now")]
    pub fn now() -> Instant {
        Instant(time::Instant::now())
    }

    /// 回傳從另一個時刻到此時刻所經過的時間量，
    /// 若該時刻晚於此時刻則回傳零持續時間。
    ///
    /// # Panics
    ///
    /// 先前的 Rust 版本在 `earlier` 晚於 `self` 時會 panic。目前此方法會飽和處理。
    /// 未來版本可能在某些情況下重新引入 panic。
    /// 請參閱 [Monotonicity]。
    ///
    /// [Monotonicity]: Instant#monotonicity
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::time::{Duration, Instant};
    /// use std::thread::sleep;
    ///
    /// let now = Instant::now();
    /// sleep(Duration::new(1, 0));
    /// let new_now = Instant::now();
    /// println!("{:?}", new_now.duration_since(now));
    /// println!("{:?}", now.duration_since(new_now)); // 0ns
    /// ```
    #[must_use]
    #[stable(feature = "time2", since = "1.8.0")]
    pub fn duration_since(&self, earlier: Instant) -> Duration {
        self.checked_duration_since(earlier).unwrap_or_default()
    }

    /// 回傳從另一個時刻到此時刻所經過的時間量，
    /// 若該時刻晚於此時刻則回傳 None。
    ///
    /// 由於[單調性錯誤][monotonicity bugs]，即使傳入的 `Instant` 在邏輯上順序正確，
    /// 此方法也可能回傳 `None`。
    ///
    /// [monotonicity bugs]: Instant#monotonicity
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::time::{Duration, Instant};
    /// use std::thread::sleep;
    ///
    /// let now = Instant::now();
    /// sleep(Duration::new(1, 0));
    /// let new_now = Instant::now();
    /// println!("{:?}", new_now.checked_duration_since(now));
    /// println!("{:?}", now.checked_duration_since(new_now)); // None
    /// ```
    #[must_use]
    #[stable(feature = "checked_duration_since", since = "1.39.0")]
    pub fn checked_duration_since(&self, earlier: Instant) -> Option<Duration> {
        self.0.checked_sub_instant(&earlier.0)
    }

    /// 回傳從另一個時刻到此時刻所經過的時間量，
    /// 若該時刻晚於此時刻則回傳零持續時間。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::time::{Duration, Instant};
    /// use std::thread::sleep;
    ///
    /// let now = Instant::now();
    /// sleep(Duration::new(1, 0));
    /// let new_now = Instant::now();
    /// println!("{:?}", new_now.saturating_duration_since(now));
    /// println!("{:?}", now.saturating_duration_since(new_now)); // 0ns
    /// ```
    #[must_use]
    #[stable(feature = "checked_duration_since", since = "1.39.0")]
    pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
        self.checked_duration_since(earlier).unwrap_or_default()
    }

    /// 回傳自此時刻起所經過的時間量。
    ///
    /// # Panics
    ///
    /// 先前的 Rust 版本在目前時間早於 self 時會 panic。目前此方法在該情況下
    /// 回傳零 Duration。未來版本可能重新引入 panic。
    /// 請參閱 [Monotonicity]。
    ///
    /// [Monotonicity]: Instant#monotonicity
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::thread::sleep;
    /// use std::time::{Duration, Instant};
    ///
    /// let instant = Instant::now();
    /// let three_secs = Duration::from_secs(3);
    /// sleep(three_secs);
    /// assert!(instant.elapsed() >= three_secs);
    /// ```
    #[must_use]
    #[stable(feature = "time2", since = "1.8.0")]
    pub fn elapsed(&self) -> Duration {
        Instant::now() - *self
    }

    /// 若 `t` 可表示為 `Instant`（意即在底層資料結構的範圍內），
    /// 則回傳 `Some(t)`，其中 `t` 為時間 `self + duration`，否則回傳 `None`。
    #[stable(feature = "time_checked_add", since = "1.34.0")]
    pub fn checked_add(&self, duration: Duration) -> Option<Instant> {
        self.0.checked_add_duration(&duration).map(Instant)
    }

    /// 若 `t` 可表示為 `Instant`（意即在底層資料結構的範圍內），
    /// 則回傳 `Some(t)`，其中 `t` 為時間 `self - duration`，否則回傳 `None`。
    #[stable(feature = "time_checked_add", since = "1.34.0")]
    pub fn checked_sub(&self, duration: Duration) -> Option<Instant> {
        self.0.checked_sub_duration(&duration).map(Instant)
    }

    // Used by platform specific `sleep_until` implementations such as the one used on Linux.
    #[cfg_attr(
        not(target_os = "linux"),
        allow(unused, reason = "not every platform has a specific `sleep_until`")
    )]
    pub(crate) fn into_inner(self) -> time::Instant {
        self.0
    }
}

#[stable(feature = "time2", since = "1.8.0")]
impl Add<Duration> for Instant {
    type Output = Instant;

    /// # Panics
    ///
    /// 若結果時間點無法由底層資料結構表示，此函式可能會 panic。
    /// 請參閱不會 panic 的版本 [`Instant::checked_add`]。
    fn add(self, other: Duration) -> Instant {
        self.checked_add(other).expect("overflow when adding duration to instant")
    }
}

#[stable(feature = "time_augmented_assignment", since = "1.9.0")]
impl AddAssign<Duration> for Instant {
    fn add_assign(&mut self, other: Duration) {
        *self = *self + other;
    }
}

#[stable(feature = "time2", since = "1.8.0")]
impl Sub<Duration> for Instant {
    type Output = Instant;

    fn sub(self, other: Duration) -> Instant {
        self.checked_sub(other).expect("overflow when subtracting duration from instant")
    }
}

#[stable(feature = "time_augmented_assignment", since = "1.9.0")]
impl SubAssign<Duration> for Instant {
    fn sub_assign(&mut self, other: Duration) {
        *self = *self - other;
    }
}

#[stable(feature = "time2", since = "1.8.0")]
impl Sub<Instant> for Instant {
    type Output = Duration;

    /// 回傳從另一個時刻到此時刻所經過的時間量，
    /// 若該時刻晚於此時刻則回傳零持續時間。
    ///
    /// # Panics
    ///
    /// 先前的 Rust 版本在 `other` 晚於 `self` 時會 panic。目前此方法會飽和處理。
    /// 未來版本可能在某些情況下重新引入 panic。
    /// 請參閱 [Monotonicity]。
    ///
    /// [Monotonicity]: Instant#monotonicity
    fn sub(self, other: Instant) -> Duration {
        self.duration_since(other)
    }
}

#[stable(feature = "time2", since = "1.8.0")]
impl fmt::Debug for Instant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl SystemTime {
    /// 可用於建立新 `SystemTime` 實例或了解 `SystemTime` 所在時間位置的時間錨點。
    //
    // NOTE! this documentation is duplicated, here and in std::time::UNIX_EPOCH.
    // The two copies are not quite identical, because of the difference in naming.
    ///
    /// 此常數在所有系統上定義為相對於系統時鐘的「1970-01-01 00:00:00 UTC」。
    /// 對現有的 `SystemTime` 實例使用 `duration_since`，可以了解該計量值距此時間點
    /// 有多遠，而使用 `UNIX_EPOCH + duration` 可以建立代表另一固定時間點的
    /// `SystemTime` 實例。
    ///
    /// `duration_since(UNIX_EPOCH).unwrap().as_secs()` 回傳
    /// 自 1970 UTC 開始以來的非閏秒數。
    /// 這是一個 POSIX `time_t`（以 `u64` 表示），
    /// 與許多網際網路協定中使用的時間表示方式相同。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::time::SystemTime;
    ///
    /// match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
    ///     Ok(n) => println!("1970-01-01 00:00:00 UTC was {} seconds ago!", n.as_secs()),
    ///     Err(_) => panic!("SystemTime before UNIX EPOCH!"),
    /// }
    /// ```
    #[stable(feature = "assoc_unix_epoch", since = "1.28.0")]
    pub const UNIX_EPOCH: SystemTime = UNIX_EPOCH;

    /// 代表此平台上 [`SystemTime`] 可表示的最大值。
    ///
    /// 此值在不同平台之間差異很大，但始終保證：對 [`SystemTime::MAX`] 進行任何正向加法，
    /// 若 [`Duration`] 的值大於或等於作業系統的時間精度，則會失敗。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(time_systemtime_limits)]
    /// use std::time::{Duration, SystemTime};
    ///
    /// // Adding zero will change nothing.
    /// assert_eq!(SystemTime::MAX.checked_add(Duration::ZERO), Some(SystemTime::MAX));
    ///
    /// // But adding just one second will already fail ...
    /// //
    /// // Keep in mind that this in fact may succeed, if the Duration is
    /// // smaller than the time precision of the operating system, which
    /// // happens to be 1ns on most operating systems, with Windows being the
    /// // notable exception by using 100ns, hence why this example uses 1s.
    /// assert_eq!(SystemTime::MAX.checked_add(Duration::new(1, 0)), None);
    ///
    /// // Utilize this for saturating arithmetic to improve error handling.
    /// // In this case, we will use a certificate with a timestamp in the
    /// // future as a practical example.
    /// let configured_offset = Duration::from_secs(60 * 60 * 24);
    /// let valid_after =
    ///     SystemTime::now()
    ///         .checked_add(configured_offset)
    ///         .unwrap_or(SystemTime::MAX);
    /// ```
    #[unstable(feature = "time_systemtime_limits", issue = "149067")]
    pub const MAX: SystemTime = SystemTime(time::SystemTime::MAX);

    /// 代表此平台上 [`SystemTime`] 可表示的最小值。
    ///
    /// 此值在不同平台之間差異很大，但始終保證：對 [`SystemTime::MIN`] 進行任何正向減法，
    /// 若 [`Duration`] 的值大於或等於作業系統的時間精度，則會失敗。
    ///
    /// 根據平台不同，此值可能小於或等於 [`SystemTime::UNIX_EPOCH`]，
    /// 取決於作業系統是否支援 Unix epoch 之前的時間戳記表示。
    /// 但始終保證 [`SystemTime::UNIX_EPOCH`] 介於 [`SystemTime::MIN`] 和
    /// [`SystemTime::MAX`] 之間。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(time_systemtime_limits)]
    /// use std::time::{Duration, SystemTime};
    ///
    /// // Subtracting zero will change nothing.
    /// assert_eq!(SystemTime::MIN.checked_sub(Duration::ZERO), Some(SystemTime::MIN));
    ///
    /// // But subtracting just one second will already fail.
    /// //
    /// // Keep in mind that this in fact may succeed, if the Duration is
    /// // smaller than the time precision of the operating system, which
    /// // happens to be 1ns on most operating systems, with Windows being the
    /// // notable exception by using 100ns, hence why this example uses 1s.
    /// assert_eq!(SystemTime::MIN.checked_sub(Duration::new(1, 0)), None);
    ///
    /// // Utilize this for saturating arithmetic to improve error handling.
    /// // In this case, we will use a cache expiry as a practical example.
    /// let configured_expiry = Duration::from_secs(60 * 3);
    /// let expiry_threshold =
    ///     SystemTime::now()
    ///         .checked_sub(configured_expiry)
    ///         .unwrap_or(SystemTime::MIN);
    /// ```
    #[unstable(feature = "time_systemtime_limits", issue = "149067")]
    pub const MIN: SystemTime = SystemTime(time::SystemTime::MIN);

    /// 回傳對應於「現在」的系統時間。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::time::SystemTime;
    ///
    /// let sys_time = SystemTime::now();
    /// ```
    #[must_use]
    #[stable(feature = "time2", since = "1.8.0")]
    pub fn now() -> SystemTime {
        SystemTime(time::SystemTime::now())
    }

    /// 回傳從較早時間點起所經過的時間量。
    ///
    /// 此函式可能失敗，因為較早的計量值不保證總是早於較晚的計量值
    ///（由於系統時鐘被向前或向後調整等異常情況）。
    /// 若要在不承擔此失敗風險的情況下測量已過時間，可使用 [`Instant`]。
    ///
    /// 若成功，回傳 <code>[Ok]\([Duration])</code>，其中持續時間代表從指定計量值
    /// 到此計量值所經過的時間量。
    ///
    /// 若 `earlier` 晚於 `self`，則回傳 [`Err`]，且錯誤包含時間距 `self` 有多遠。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::time::SystemTime;
    ///
    /// let sys_time = SystemTime::now();
    /// let new_sys_time = SystemTime::now();
    /// let difference = new_sys_time.duration_since(sys_time)
    ///     .expect("Clock may have gone backwards");
    /// println!("{difference:?}");
    /// ```
    #[stable(feature = "time2", since = "1.8.0")]
    pub fn duration_since(&self, earlier: SystemTime) -> Result<Duration, SystemTimeError> {
        self.0.sub_time(&earlier.0).map_err(SystemTimeError)
    }

    /// 回傳從此系統時間到目前時鐘時間的差值。
    ///
    /// 此函式可能失敗，因為底層系統時鐘容易受到漂移和更新的影響
    ///（例如系統時鐘可能向後退），因此此函式不一定總能成功。
    /// 若成功，回傳 <code>[Ok]\([Duration])</code>，其中持續時間代表從此時間計量值
    /// 到目前時間所經過的時間量。
    ///
    /// 若要可靠地測量已過時間，請改用 [`Instant`]。
    ///
    /// 若 `self` 晚於目前系統時間，則回傳 [`Err`]，且錯誤包含 `self` 距目前系統時間有多遠。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::thread::sleep;
    /// use std::time::{Duration, SystemTime};
    ///
    /// let sys_time = SystemTime::now();
    /// let one_sec = Duration::from_secs(1);
    /// sleep(one_sec);
    /// assert!(sys_time.elapsed().unwrap() >= one_sec);
    /// ```
    #[stable(feature = "time2", since = "1.8.0")]
    pub fn elapsed(&self) -> Result<Duration, SystemTimeError> {
        SystemTime::now().duration_since(*self)
    }

    /// 若 `t` 可表示為 `SystemTime`（意即在底層資料結構的範圍內），
    /// 則回傳 `Some(t)`，其中 `t` 為時間 `self + duration`，否則回傳 `None`。
    ///
    /// 若 `duration` 小於作業系統的時間精度，將回傳 `Some(self)`。
    #[stable(feature = "time_checked_add", since = "1.34.0")]
    pub fn checked_add(&self, duration: Duration) -> Option<SystemTime> {
        self.0.checked_add_duration(&duration).map(SystemTime)
    }

    /// 若 `t` 可表示為 `SystemTime`（意即在底層資料結構的範圍內），
    /// 則回傳 `Some(t)`，其中 `t` 為時間 `self - duration`，否則回傳 `None`。
    ///
    /// 若 `duration` 小於作業系統的時間精度，將回傳 `Some(self)`。
    #[stable(feature = "time_checked_add", since = "1.34.0")]
    pub fn checked_sub(&self, duration: Duration) -> Option<SystemTime> {
        self.0.checked_sub_duration(&duration).map(SystemTime)
    }
}

#[stable(feature = "time2", since = "1.8.0")]
impl Add<Duration> for SystemTime {
    type Output = SystemTime;

    /// # Panics
    ///
    /// 若結果時間點無法由底層資料結構表示，此函式可能會 panic。
    /// 請參閱不會 panic 的版本 [`SystemTime::checked_add`]。
    fn add(self, dur: Duration) -> SystemTime {
        self.checked_add(dur).expect("overflow when adding duration to instant")
    }
}

#[stable(feature = "time_augmented_assignment", since = "1.9.0")]
impl AddAssign<Duration> for SystemTime {
    fn add_assign(&mut self, other: Duration) {
        *self = *self + other;
    }
}

#[stable(feature = "time2", since = "1.8.0")]
impl Sub<Duration> for SystemTime {
    type Output = SystemTime;

    fn sub(self, dur: Duration) -> SystemTime {
        self.checked_sub(dur).expect("overflow when subtracting duration from instant")
    }
}

#[stable(feature = "time_augmented_assignment", since = "1.9.0")]
impl SubAssign<Duration> for SystemTime {
    fn sub_assign(&mut self, other: Duration) {
        *self = *self - other;
    }
}

#[stable(feature = "time2", since = "1.8.0")]
impl fmt::Debug for SystemTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// 可用於建立新 `SystemTime` 實例或了解 `SystemTime` 所在時間位置的時間錨點。
//
// NOTE! this documentation is duplicated, here and in SystemTime::UNIX_EPOCH.
// The two copies are not quite identical, because of the difference in naming.
///
/// 此常數在所有系統上定義為相對於系統時鐘的「1970-01-01 00:00:00 UTC」。
/// 對現有的 [`SystemTime`] 實例使用 `duration_since`，可以了解該計量值距此時間點
/// 有多遠，而使用 `UNIX_EPOCH + duration` 可以建立代表另一固定時間點的
/// [`SystemTime`] 實例。
///
/// `duration_since(UNIX_EPOCH).unwrap().as_secs()` 回傳
/// 自 1970 UTC 開始以來的非閏秒數。
/// 這是一個 POSIX `time_t`（以 `u64` 表示），
/// 與許多網際網路協定中使用的時間表示方式相同。
///
/// # 範例
///
/// ```no_run
/// use std::time::{SystemTime, UNIX_EPOCH};
///
/// match SystemTime::now().duration_since(UNIX_EPOCH) {
///     Ok(n) => println!("1970-01-01 00:00:00 UTC was {} seconds ago!", n.as_secs()),
///     Err(_) => panic!("SystemTime before UNIX EPOCH!"),
/// }
/// ```
#[stable(feature = "time2", since = "1.8.0")]
pub const UNIX_EPOCH: SystemTime = SystemTime(time::UNIX_EPOCH);

impl SystemTimeError {
    /// 回傳正的持續時間，表示第二個系統時間比第一個超前了多少。
    ///
    /// 每當第二個系統時間代表比方法呼叫的 `self` 更晚的時間點時，
    /// [`SystemTime::duration_since`] 和 [`SystemTime::elapsed`] 方法就會回傳
    /// `SystemTimeError`。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::thread::sleep;
    /// use std::time::{Duration, SystemTime};
    ///
    /// let sys_time = SystemTime::now();
    /// sleep(Duration::from_secs(1));
    /// let new_sys_time = SystemTime::now();
    /// match sys_time.duration_since(new_sys_time) {
    ///     Ok(_) => {}
    ///     Err(e) => println!("SystemTimeError difference: {:?}", e.duration()),
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "time2", since = "1.8.0")]
    pub fn duration(&self) -> Duration {
        self.0
    }
}

#[stable(feature = "time2", since = "1.8.0")]
impl Error for SystemTimeError {}

#[stable(feature = "time2", since = "1.8.0")]
impl fmt::Display for SystemTimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "second time provided was later than self")
    }
}

impl FromInner<time::SystemTime> for SystemTime {
    fn from_inner(time: time::SystemTime) -> SystemTime {
        SystemTime(time)
    }
}

impl IntoInner<time::SystemTime> for SystemTime {
    fn into_inner(self) -> time::SystemTime {
        self.0
    }
}
