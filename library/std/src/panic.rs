//! 標準函式庫中的 panic 支援。

#![stable(feature = "std_panic", since = "1.9.0")]

use crate::any::Any;
use crate::sync::atomic::{Atomic, AtomicU8, Ordering};
use crate::sync::{Condvar, Mutex, RwLock};
use crate::thread::Result;
use crate::{collections, fmt, panicking};

#[stable(feature = "panic_hooks", since = "1.10.0")]
#[deprecated(
    since = "1.82.0",
    note = "use `PanicHookInfo` instead",
    suggestion = "std::panic::PanicHookInfo"
)]
/// 提供 panic 相關資訊的結構體。
///
/// `PanicInfo` 已更名為 [`PanicHookInfo`]，以避免與
/// [`core::panic::PanicInfo`] 混淆。
pub type PanicInfo<'a> = PanicHookInfo<'a>;

/// 提供 panic 相關資訊的結構體。
///
/// `PanicHookInfo` 結構體會被傳遞給由 [`set_hook`] 函式設定的 panic hook。
///
/// # 範例
///
/// ```should_panic
/// use std::panic;
///
/// panic::set_hook(Box::new(|panic_info| {
///     println!("panic occurred: {panic_info}");
/// }));
///
/// panic!("critical system failure");
/// ```
///
/// [`set_hook`]: ../../std/panic/fn.set_hook.html
#[stable(feature = "panic_hook_info", since = "1.81.0")]
#[derive(Debug)]
pub struct PanicHookInfo<'a> {
    payload: &'a (dyn Any + Send),
    location: &'a Location<'a>,
    can_unwind: bool,
    force_no_backtrace: bool,
}

impl<'a> PanicHookInfo<'a> {
    #[inline]
    pub(crate) fn new(
        location: &'a Location<'a>,
        payload: &'a (dyn Any + Send),
        can_unwind: bool,
        force_no_backtrace: bool,
    ) -> Self {
        PanicHookInfo { payload, location, can_unwind, force_no_backtrace }
    }

    /// 回傳與 panic 相關聯的 payload。
    ///
    /// 這通常（但不一定）是 `&'static str` 或 [`String`]。
    /// 如果只關心此類 payload，請改用 [`payload_as_str`]。
    ///
    /// 在 Rust 2021 或更新版本中呼叫 `panic!()` 巨集，
    /// 一定會產生型別為 `&'static str` 或 `String` 的 panic payload。
    ///
    /// 只有呼叫 [`panic_any`]
    /// （或在 Rust 2018 及更早版本中，`panic!(x)` 其中 `x` 不是字串）
    /// 才可能產生非 `&'static str` 或 `String` 的 panic payload。
    ///
    /// [`String`]: ../../std/string/struct.String.html
    /// [`payload_as_str`]: PanicHookInfo::payload_as_str
    ///
    /// # 範例
    ///
    /// ```should_panic
    /// use std::panic;
    ///
    /// panic::set_hook(Box::new(|panic_info| {
    ///     if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
    ///         println!("panic occurred: {s:?}");
    ///     } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
    ///         println!("panic occurred: {s:?}");
    ///     } else {
    ///         println!("panic occurred");
    ///     }
    /// }));
    ///
    /// panic!("Normal panic");
    /// ```
    #[must_use]
    #[inline]
    #[stable(feature = "panic_hooks", since = "1.10.0")]
    pub fn payload(&self) -> &(dyn Any + Send) {
        self.payload
    }

    /// 若 panic 的 payload 是字串，則回傳該 payload。
    ///
    /// 若 payload 型別為 `&'static str` 或 `String`，則回傳該 payload。
    ///
    /// 在 Rust 2021 或更新版本中呼叫 `panic!()` 巨集，
    /// 一定會產生 `payload_as_str` 回傳 `Some` 的 panic payload。
    ///
    /// 只有呼叫 [`panic_any`]
    /// （或在 Rust 2018 及更早版本中，`panic!(x)` 其中 `x` 不是字串）
    /// 才可能產生 `payload_as_str` 回傳 `None` 的 panic payload。
    ///
    /// # 範例
    ///
    /// ```should_panic
    /// std::panic::set_hook(Box::new(|panic_info| {
    ///     if let Some(s) = panic_info.payload_as_str() {
    ///         println!("panic occurred: {s:?}");
    ///     } else {
    ///         println!("panic occurred");
    ///     }
    /// }));
    ///
    /// panic!("Normal panic");
    /// ```
    #[must_use]
    #[inline]
    #[stable(feature = "panic_payload_as_str", since = "1.91.0")]
    pub fn payload_as_str(&self) -> Option<&str> {
        if let Some(s) = self.payload.downcast_ref::<&str>() {
            Some(s)
        } else if let Some(s) = self.payload.downcast_ref::<String>() {
            Some(s)
        } else {
            None
        }
    }

    /// 回傳 panic 發生位置的相關資訊（若有的話）。
    ///
    /// 此方法目前一定會回傳 [`Some`]，但在未來版本中可能會改變。
    ///
    /// # 範例
    ///
    /// ```should_panic
    /// use std::panic;
    ///
    /// panic::set_hook(Box::new(|panic_info| {
    ///     if let Some(location) = panic_info.location() {
    ///         println!("panic occurred in file '{}' at line {}",
    ///             location.file(),
    ///             location.line(),
    ///         );
    ///     } else {
    ///         println!("panic occurred but can't get location information...");
    ///     }
    /// }));
    ///
    /// panic!("Normal panic");
    /// ```
    #[must_use]
    #[inline]
    #[stable(feature = "panic_hooks", since = "1.10.0")]
    pub fn location(&self) -> Option<&Location<'_>> {
        // NOTE: If this is changed to sometimes return None,
        // deal with that case in std::panicking::default_hook and core::panicking::panic_fmt.
        Some(&self.location)
    }

    /// 回傳 panic 處理器是否允許從 panic 發生的位置展開堆疊。
    ///
    /// 對大多數類型的 panic 而言，此值為 true，但以下情況除外：
    /// 嘗試從 `Drop` 實作中展開，或函式的 ABI 不支援展開。
    ///
    /// 即使此函式回傳 false，panic 處理器仍可安全地展開堆疊，
    /// 但這只會導致 panic 處理器再次被呼叫。
    #[must_use]
    #[inline]
    #[unstable(feature = "panic_can_unwind", issue = "92988")]
    pub fn can_unwind(&self) -> bool {
        self.can_unwind
    }

    #[unstable(
        feature = "panic_internals",
        reason = "internal details of the implementation of the `panic!` and related macros",
        issue = "none"
    )]
    #[doc(hidden)]
    #[inline]
    pub fn force_no_backtrace(&self) -> bool {
        self.force_no_backtrace
    }
}

#[stable(feature = "panic_hook_display", since = "1.26.0")]
impl fmt::Display for PanicHookInfo<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("panicked at ")?;
        self.location.fmt(formatter)?;
        if let Some(payload) = self.payload_as_str() {
            formatter.write_str(":\n")?;
            formatter.write_str(payload)?;
        }
        Ok(())
    }
}

#[doc(hidden)]
#[unstable(feature = "edition_panic", issue = "none", reason = "use panic!() instead")]
#[allow_internal_unstable(libstd_sys_internals, const_format_args, panic_internals, rt)]
#[cfg_attr(not(test), rustc_diagnostic_item = "std_panic_2015_macro")]
#[rustc_macro_transparency = "semiopaque"]
pub macro panic_2015 {
    () => ({
        $crate::rt::begin_panic("explicit panic")
    }),
    ($msg:expr $(,)?) => ({
        $crate::rt::begin_panic($msg);
    }),
    // Special-case the single-argument case for const_panic.
    ("{}", $arg:expr $(,)?) => ({
        $crate::rt::panic_display(&$arg);
    }),
    ($fmt:expr, $($arg:tt)+) => ({
        // Semicolon to prevent temporaries inside the formatting machinery from
        // being considered alive in the caller after the panic_fmt call.
        $crate::rt::panic_fmt($crate::const_format_args!($fmt, $($arg)+));
    }),
}

#[stable(feature = "panic_hooks", since = "1.10.0")]
pub use core::panic::Location;
#[doc(hidden)]
#[unstable(feature = "edition_panic", issue = "none", reason = "use panic!() instead")]
pub use core::panic::panic_2021;
#[stable(feature = "catch_unwind", since = "1.9.0")]
pub use core::panic::{AssertUnwindSafe, RefUnwindSafe, UnwindSafe};

#[unstable(feature = "panic_update_hook", issue = "92649")]
pub use crate::panicking::update_hook;
#[stable(feature = "panic_hooks", since = "1.10.0")]
pub use crate::panicking::{set_hook, take_hook};

/// 以給定的訊息作為 panic payload，讓目前的執行緒發生 panic。
///
/// 訊息可以是任何型別（`Any + Send`），不限於字串。
///
/// 訊息會被包裝在 `Box<'static + Any + Send>` 中，
/// 之後可透過 [`PanicHookInfo::payload`] 存取。
///
/// 有關 panic 的更多資訊，請參閱 [`panic!`] 巨集。
#[stable(feature = "panic_any", since = "1.51.0")]
#[inline]
#[track_caller]
#[cfg_attr(not(test), rustc_diagnostic_item = "panic_any")]
pub fn panic_any<M: 'static + Any + Send>(msg: M) -> ! {
    crate::panicking::begin_panic(msg);
}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl<T: ?Sized> UnwindSafe for Mutex<T> {}
#[stable(feature = "catch_unwind", since = "1.9.0")]
impl<T: ?Sized> UnwindSafe for RwLock<T> {}
#[stable(feature = "catch_unwind", since = "1.9.0")]
impl UnwindSafe for Condvar {}

#[stable(feature = "unwind_safe_lock_refs", since = "1.12.0")]
impl<T: ?Sized> RefUnwindSafe for Mutex<T> {}
#[stable(feature = "unwind_safe_lock_refs", since = "1.12.0")]
impl<T: ?Sized> RefUnwindSafe for RwLock<T> {}
#[stable(feature = "unwind_safe_lock_refs", since = "1.12.0")]
impl RefUnwindSafe for Condvar {}

// https://github.com/rust-lang/rust/issues/62301
#[stable(feature = "hashbrown", since = "1.36.0")]
impl<K, V, S> UnwindSafe for collections::HashMap<K, V, S>
where
    K: UnwindSafe,
    V: UnwindSafe,
    S: UnwindSafe,
{
}

#[unstable(feature = "abort_unwind", issue = "130338")]
pub use core::panic::abort_unwind;

/// 呼叫一個閉包，並在發生展開式 panic 時捕捉其原因。
///
/// 若閉包未發生 panic，此函式會回傳包含閉包結果的 `Ok`；
/// 若閉包發生 panic，則回傳 `Err(cause)`，其中 `cause` 是
/// 最初觸發 panic 所使用的物件。
///
/// 預期會從不支援展開的外部程式碼（例如以 `-fno-exceptions` 編譯的 C 程式碼）
/// 呼叫的 Rust 函式，應定義為 `extern "C"`，這樣即使 Rust 程式碼發生 panic，
/// 也會自動捕捉並中止行程。若這是預期的行為，則無需明確使用 `catch_unwind`。
/// 當需要更優雅的錯誤處理時，才應使用此函式。
///
/// **不**建議將此函式用作一般的 try/catch 機制。對於可能常態性失敗的函式，
/// 使用 [`Result`] 型別更為適合。此外，此函式不保證能捕捉所有 panic，
/// 請參閱下方「注意事項」節。
///
/// 傳入的閉包必須符合 [`UnwindSafe`] trait，以確保所有被捕捉的變數
/// 都能安全地跨越這個邊界。這個限制的目的是在型別系統中編碼
/// [例外安全性][rfc] 的概念。大多數情況下，在不使用 `unsafe` 程式碼時，
/// 程式自然地就是展開安全的，因此無需擔心此限制。若遇到問題，
/// 可以使用 [`AssertUnwindSafe`] 包裝器結構體來快速斷言此處的使用確實是展開安全的。
///
/// [rfc]: https://github.com/rust-lang/rfcs/blob/master/text/1236-stabilize-catch-panic.md
///
/// # 注意事項
///
/// 此函式**可能無法捕捉所有 Rust panic**。Rust 的 panic 並非總是透過展開實作，
/// 也可能透過中止行程來實作。此函式*只能*捕捉展開式 panic，
/// 無法捕捉中止行程的 panic。
///
/// 若設定了自訂的 panic hook，它會在 panic 被捕捉之前、展開之前被呼叫。
///
/// 雖然透過適當的 ABI（例如 `"C-unwind"`）將外部例外（例如從 C++ 程式碼拋出的例外，
/// 或使用不同執行時期編譯或連結的 Rust 程式碼中的 `panic!`）展開至 Rust 程式碼是允許的，
/// 但使用此函式捕捉這類例外將有以下兩種行為之一，且無法確定哪種會發生：
///
/// * 行程中止，在執行完 `f` 及其呼叫的函式的所有解構器之後。
/// * 函式回傳包含不透明型別的 `Result::Err`。
///
/// 最後，請**謹慎處理此函式的回傳結果**。若結果是 `Err`，
/// 它包含 panic payload，而丟棄該 payload 本身可能再次引發 panic！
///
/// # 範例
///
/// ```
/// use std::panic;
///
/// let result = panic::catch_unwind(|| {
///     println!("hello!");
/// });
/// assert!(result.is_ok());
///
/// let result = panic::catch_unwind(|| {
///     panic!("oh no!");
/// });
/// assert!(result.is_err());
/// ```
#[stable(feature = "catch_unwind", since = "1.9.0")]
pub fn catch_unwind<F: FnOnce() -> R + UnwindSafe, R>(f: F) -> Result<R> {
    unsafe { panicking::catch_unwind(f) }
}

/// 觸發 panic 而不呼叫 panic hook。
///
/// 這是設計來與 [`catch_unwind`] 搭配使用的，例如將 panic 傳遞跨過一層 C 程式碼。
///
/// # 注意事項
///
/// 請注意，Rust 的 panic 並非總是透過展開實作，
/// 也可能透過中止行程來實作。若在 panic 以此方式實作時呼叫此函式，
/// 則此函式將中止行程，而非觸發展開。
///
/// # 範例
///
/// ```should_panic
/// use std::panic;
///
/// let result = panic::catch_unwind(|| {
///     if 1 != 2 {
///         panic!("oh no!");
///     }
/// });
///
/// if let Err(err) = result {
///     panic::resume_unwind(err);
/// }
/// ```
#[stable(feature = "resume_unwind", since = "1.9.0")]
pub fn resume_unwind(payload: Box<dyn Any + Send>) -> ! {
    panicking::resume_unwind(payload)
}

/// 使所有未來的 panic 直接中止，不執行 panic hook 也不展開堆疊。
///
/// 此操作無法復原；效果會持續到行程結束或執行 exec（或相等操作）為止。
///
/// # fork 之後的使用
///
/// 此函式在呼叫 `libc::fork` 之後特別有用。`fork` 之後，在多執行緒程式中，
/// 在許多平台上呼叫記憶體分配器是不安全的。同時，讓展開跨過 `fork` 也是
/// 非常不理想的，因為這會導致展開傳播到只預期在父行程中執行的程式碼。
///
/// `panic::always_abort()` 有助於避免這兩個問題。它直接避免任何進一步的展開，
/// 而且如果發生 panic，只要 panic 的參數可以在不分配記憶體的情況下格式化，
/// 中止就會在不分配記憶體的情況下發生。
///
/// 範例
///
/// ```no_run
/// #![feature(panic_always_abort)]
/// use std::panic;
///
/// panic::always_abort();
///
/// let _ = panic::catch_unwind(|| {
///     panic!("inside the catch");
/// });
///
/// // We will have aborted already, due to the panic.
/// unreachable!();
/// ```
#[unstable(feature = "panic_always_abort", issue = "84438")]
pub fn always_abort() {
    crate::panicking::panic_count::set_always_abort();
}

/// 預設 panic hook 是否捕捉並顯示回溯資訊的設定。
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[unstable(feature = "panic_backtrace_config", issue = "93346")]
#[non_exhaustive]
pub enum BacktraceStyle {
    /// 印出較簡潔的回溯，理想情況下只包含相關資訊。
    Short,
    /// 印出包含所有可能資訊的回溯。
    Full,
    /// 停用回溯的收集和顯示。
    Off,
}

impl BacktraceStyle {
    pub(crate) fn full() -> Option<Self> {
        if cfg!(feature = "backtrace") { Some(BacktraceStyle::Full) } else { None }
    }

    fn as_u8(self) -> u8 {
        match self {
            BacktraceStyle::Short => 1,
            BacktraceStyle::Full => 2,
            BacktraceStyle::Off => 3,
        }
    }

    fn from_u8(s: u8) -> Option<Self> {
        match s {
            1 => Some(BacktraceStyle::Short),
            2 => Some(BacktraceStyle::Full),
            3 => Some(BacktraceStyle::Off),
            _ => None,
        }
    }
}

// Tracks whether we should/can capture a backtrace, and how we should display
// that backtrace.
//
// Internally stores equivalent of an Option<BacktraceStyle>.
static SHOULD_CAPTURE: Atomic<u8> = AtomicU8::new(0);

/// 設定預設 panic hook 是否捕捉並顯示回溯資訊。
///
/// 此設定的預設值可透過 `RUST_BACKTRACE` 環境變數設定；
/// 詳情請參閱 [`get_backtrace_style`]。
#[unstable(feature = "panic_backtrace_config", issue = "93346")]
pub fn set_backtrace_style(style: BacktraceStyle) {
    if cfg!(feature = "backtrace") {
        // If the `backtrace` feature of this crate is enabled, set the backtrace style.
        SHOULD_CAPTURE.store(style.as_u8(), Ordering::Relaxed);
    }
}

/// 檢查標準函式庫的 panic hook 是否會捕捉並印出回溯資訊。
///
/// 若尚未透過 [`set_backtrace_style`] 設定回溯風格，此函式會讀取
/// 環境變數 `RUST_BACKTRACE` 以決定回溯格式的預設值：
///
/// 若 `set_backtrace_style` 尚未被呼叫以覆蓋預設值，
/// 第一次呼叫 `get_backtrace_style` 時可能會讀取 `RUST_BACKTRACE` 環境變數。
/// 在呼叫 `set_backtrace_style` 或 `get_backtrace_style` 之後，
/// 對 `RUST_BACKTRACE` 的任何更改都不會有效果。
///
/// `RUST_BACKTRACE` 根據以下規則讀取：
///
/// * `0` 對應 `BacktraceStyle::Off`
/// * `full` 對應 `BacktraceStyle::Full`
/// * `1` 對應 `BacktraceStyle::Short`
/// * 其他值目前對應 `BacktraceStyle::Short`，但未來可能改變
///
/// 若目前不支援回溯，回傳 `None`。
#[unstable(feature = "panic_backtrace_config", issue = "93346")]
pub fn get_backtrace_style() -> Option<BacktraceStyle> {
    if !cfg!(feature = "backtrace") {
        // If the `backtrace` feature of this crate isn't enabled quickly return
        // `Unsupported` so this can be constant propagated all over the place
        // to optimize away callers.
        return None;
    }

    let current = SHOULD_CAPTURE.load(Ordering::Relaxed);
    if let Some(style) = BacktraceStyle::from_u8(current) {
        return Some(style);
    }

    let format = match crate::env::var_os("RUST_BACKTRACE") {
        Some(x) if &x == "0" => BacktraceStyle::Off,
        Some(x) if &x == "full" => BacktraceStyle::Full,
        Some(_) => BacktraceStyle::Short,
        None if crate::sys::backtrace::FULL_BACKTRACE_DEFAULT => BacktraceStyle::Full,
        None => BacktraceStyle::Off,
    };

    match SHOULD_CAPTURE.compare_exchange(0, format.as_u8(), Ordering::Relaxed, Ordering::Relaxed) {
        Ok(_) => Some(format),
        Err(new) => BacktraceStyle::from_u8(new),
    }
}
