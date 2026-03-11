use crate::fmt::{self, Display};
use crate::panic::Location;

/// 提供 panic 資訊的結構體。
///
/// `PanicInfo` 結構體被傳遞給由 `#[panic_handler]` 定義的 panic 處理程序。
///
/// 關於 `std` 中 panic hook 機制所使用的型別，請參閱 [`std::panic::PanicHookInfo`]。
///
/// [`std::panic::PanicHookInfo`]: ../../std/panic/struct.PanicHookInfo.html
#[lang = "panic_info"]
#[stable(feature = "panic_hooks", since = "1.10.0")]
#[derive(Debug)]
pub struct PanicInfo<'a> {
    message: &'a fmt::Arguments<'a>,
    location: &'a Location<'a>,
    can_unwind: bool,
    force_no_backtrace: bool,
}

/// 傳遞給 `panic!()` 巨集的訊息。
///
/// 此型別的 [`Display`] 實作將使用傳遞給 `panic!()` 巨集的參數格式化訊息。
///
/// 請參閱 [`PanicInfo::message`]。
#[stable(feature = "panic_info_message", since = "1.81.0")]
pub struct PanicMessage<'a> {
    message: &'a fmt::Arguments<'a>,
}

impl<'a> PanicInfo<'a> {
    #[inline]
    pub(crate) fn new(
        message: &'a fmt::Arguments<'a>,
        location: &'a Location<'a>,
        can_unwind: bool,
        force_no_backtrace: bool,
    ) -> Self {
        PanicInfo { location, message, can_unwind, force_no_backtrace }
    }

    /// 傳遞給 `panic!` 巨集的訊息。
    ///
    /// # 範例
    ///
    /// 此方法回傳的型別實作了 `Display`，因此可以直接傳遞給 [`write!()`] 和類似的巨集。
    ///
    /// [`write!()`]: core::write
    ///
    /// ```ignore (no_std)
    /// #[panic_handler]
    /// fn panic_handler(panic_info: &PanicInfo<'_>) -> ! {
    ///     write!(DEBUG_OUTPUT, "panicked: {}", panic_info.message());
    ///     loop {}
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "panic_info_message", since = "1.81.0")]
    pub fn message(&self) -> PanicMessage<'_> {
        PanicMessage { message: self.message }
    }

    /// 回傳關於 panic 起源位置的資訊（若可用）。
    ///
    /// 此方法目前總是回傳 [`Some`]，但這在未來版本中可能會改變。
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
    #[stable(feature = "panic_hooks", since = "1.10.0")]
    pub fn location(&self) -> Option<&Location<'_>> {
        // NOTE: If this is changed to sometimes return None,
        // deal with that case in std::panicking::default_hook and core::panicking::panic_fmt.
        Some(&self.location)
    }

    /// 回傳與 panic 關聯的有效載荷。
    ///
    /// 在此型別 `core::panic::PanicInfo` 上，此方法永遠不會回傳任何有用的內容。
    /// 它的存在只是為了與 [`std::panic::PanicHookInfo`] 相容，後者曾與此型別相同。
    ///
    /// 請參閱 [`std::panic::PanicHookInfo::payload`]。
    ///
    /// [`std::panic::PanicHookInfo`]: ../../std/panic/struct.PanicHookInfo.html
    /// [`std::panic::PanicHookInfo::payload`]: ../../std/panic/struct.PanicHookInfo.html#method.payload
    #[deprecated(since = "1.81.0", note = "this never returns anything useful")]
    #[stable(feature = "panic_hooks", since = "1.10.0")]
    #[allow(deprecated, deprecated_in_future)]
    pub fn payload(&self) -> &(dyn crate::any::Any + Send) {
        struct NoPayload;
        &NoPayload
    }

    /// 回傳 panic 處理程序是否被允許從 panic 發生點展開堆疊。
    ///
    /// 對於大多數種類的 panic 這是 true，但嘗試從 `Drop` 實作展開或
    /// ABI 不支援展開的函式所造成的 panic 除外。
    ///
    /// 即使此函式回傳 false，panic 處理程序展開堆疊也是安全的，
    /// 但這只會導致 panic 處理程序再次被呼叫。
    #[must_use]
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
impl Display for PanicInfo<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("panicked at ")?;
        self.location.fmt(formatter)?;
        formatter.write_str(":\n")?;
        formatter.write_fmt(*self.message)?;
        Ok(())
    }
}

impl<'a> PanicMessage<'a> {
    /// 取得格式化後的訊息，若在執行期沒有需要格式化的參數。
    ///
    /// 這可用於在某些情況下避免分配。
    ///
    /// # 保證
    ///
    /// 對於 `panic!("just a literal")`，此函式保證回傳 `Some("just a literal")`。
    ///
    /// 對於大多數包含佔位符的情況，此函式將回傳 `None`。
    ///
    /// 詳情請參閱 [`fmt::Arguments::as_str`]。
    #[stable(feature = "panic_info_message", since = "1.81.0")]
    #[rustc_const_stable(feature = "const_arguments_as_str", since = "1.84.0")]
    #[must_use]
    #[inline]
    pub const fn as_str(&self) -> Option<&'static str> {
        self.message.as_str()
    }
}

#[stable(feature = "panic_info_message", since = "1.81.0")]
impl Display for PanicMessage<'_> {
    #[inline]
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_fmt(*self.message)
    }
}

#[stable(feature = "panic_info_message", since = "1.81.0")]
impl fmt::Debug for PanicMessage<'_> {
    #[inline]
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_fmt(*self.message)
    }
}
