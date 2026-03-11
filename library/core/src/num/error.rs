//! 整數型別轉換的錯誤型別。

use crate::convert::Infallible;
use crate::error::Error;
use crate::fmt;

/// 當帶檢查的整數型別轉換失敗時所回傳的錯誤型別。
#[stable(feature = "try_from", since = "1.34.0")]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct TryFromIntError(pub(crate) ());

#[stable(feature = "try_from", since = "1.34.0")]
impl fmt::Display for TryFromIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        "out of range integral type conversion attempted".fmt(f)
    }
}

#[stable(feature = "try_from", since = "1.34.0")]
impl Error for TryFromIntError {}

#[stable(feature = "try_from", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl const From<Infallible> for TryFromIntError {
    fn from(x: Infallible) -> TryFromIntError {
        match x {}
    }
}

#[unstable(feature = "never_type", issue = "35121")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl const From<!> for TryFromIntError {
    #[inline]
    fn from(never: !) -> TryFromIntError {
        // Match rather than coerce to make sure that code like
        // `From<Infallible> for TryFromIntError` above will keep working
        // when `Infallible` becomes an alias to `!`.
        match never {}
    }
}

/// 解析整數時可能回傳的錯誤型別。
///
/// 舉例來說，此錯誤由原始整數型別（例如 [`i8::from_str_radix`]）上的
/// `from_str_radix()` 函式回傳，並在其 [`FromStr`] 實作中用作錯誤型別。
///
/// [`FromStr`]: crate::str::FromStr
///
/// # 可能的原因
///
/// 除其他原因外，`ParseIntError` 可能因字串開頭或結尾有空白字元而被觸發，
/// 例如從標準輸入取得的字串。使用 [`str::trim()`] 方法可確保解析前不含空白字元。
///
/// # 範例
///
/// ```
/// if let Err(e) = i32::from_str_radix("a12", 10) {
///     println!("Failed conversion to i32: {e}");
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct ParseIntError {
    pub(super) kind: IntErrorKind,
}

/// 用於儲存可能導致整數解析失敗的各種錯誤型別的列舉。
///
/// # 範例
///
/// ```
/// # fn main() {
/// if let Err(e) = i32::from_str_radix("a12", 10) {
///     println!("Failed conversion to i32: {:?}", e.kind());
/// }
/// # }
/// ```
#[stable(feature = "int_error_matching", since = "1.55.0")]
#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
#[non_exhaustive]
pub enum IntErrorKind {
    /// 被解析的值為空。
    ///
    /// 解析空字串時將建構此變體。
    #[stable(feature = "int_error_matching", since = "1.55.0")]
    Empty,
    /// 在其上下文中包含無效的數字字元。
    ///
    /// 除其他原因外，解析包含非 ASCII 字元的字串時將建構此變體。
    ///
    /// 當 `+` 或 `-` 單獨出現或位於數字中間（位置不正確）時，也會建構此變體。
    #[stable(feature = "int_error_matching", since = "1.55.0")]
    InvalidDigit,
    /// 整數太大，無法儲存於目標整數型別中。
    #[stable(feature = "int_error_matching", since = "1.55.0")]
    PosOverflow,
    /// 整數太小，無法儲存於目標整數型別中。
    #[stable(feature = "int_error_matching", since = "1.55.0")]
    NegOverflow,
    /// 值為零
    ///
    /// 當解析的字串值為零時將發出此變體，而零對非零型別而言是不合法的。
    #[stable(feature = "int_error_matching", since = "1.55.0")]
    Zero,
}

impl ParseIntError {
    /// 輸出整數解析失敗的詳細原因。
    #[must_use]
    #[rustc_const_stable(feature = "const_int_from_str", since = "1.82.0")]
    #[stable(feature = "int_error_matching", since = "1.55.0")]
    pub const fn kind(&self) -> &IntErrorKind {
        &self.kind
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Display for ParseIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            IntErrorKind::Empty => "cannot parse integer from empty string",
            IntErrorKind::InvalidDigit => "invalid digit found in string",
            IntErrorKind::PosOverflow => "number too large to fit in target type",
            IntErrorKind::NegOverflow => "number too small to fit in target type",
            IntErrorKind::Zero => "number would be zero for non-zero type",
        }
        .fmt(f)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Error for ParseIntError {}
