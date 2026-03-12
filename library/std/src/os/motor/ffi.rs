//! [`std::ffi`] 模組中基本功能的 Motor OS 特定擴充功能。
#![unstable(feature = "motor_ext", issue = "147456")]

use crate::ffi::{OsStr, OsString};
use crate::sealed::Sealed;
use crate::sys::{AsInner, IntoInner};

/// [`OsString`][OsString] 的 Motor OS 特定擴充功能。
///
/// 此特徵是密封的：不能在標準函式庫外部實作。
/// 這是為了確保未來新增的方法不會造成破壞性變更。
pub trait OsStringExt: Sealed {
    /// 產生此 [`OsString`][OsString] 的底層 UTF-8 字串。
    ///
    /// Motor OS 上的 OS 字串保證是 UTF-8，因此就是一般的字串。
    fn into_string(self) -> String;
}

impl OsStringExt for OsString {
    #[inline]
    fn into_string(self) -> String {
        self.into_inner().inner
    }
}

/// [`OsString`][OsString] 的 Motor OS 特定擴充功能。
///
/// 此特徵是密封的：不能在標準函式庫外部實作。
/// 這是為了確保未來新增的方法不會造成破壞性變更。
pub trait OsStrExt: Sealed {
    /// 取得 [`OsStr`][OsStr] 切片的底層 UTF-8 字串檢視。
    ///
    /// Motor OS 上的 OS 字串保證是 UTF-8，因此就是一般的字串。
    fn as_str(&self) -> &str;
}

impl OsStrExt for OsStr {
    #[inline]
    fn as_str(&self) -> &str {
        &self.as_inner().inner
    }
}
