//! [`std::ffi`] 模組中基礎型別的 Windows 特定擴充。
//!
//! # 概覽
//!
//! 由於歷史原因，Windows API 對字串使用一種可能格式不正確的 UTF-16 編碼。
//! 具體而言，Windows 字串中的 16 位元碼元可能包含[未成對的孤立代理碼位][ill-formed-utf-16]。
//! Unicode 標準要求代理碼位（U+D800 至 U+DFFF 範圍內的碼位）必須*成對出現*，
//! 因為在 UTF-16 編碼中，*代理碼元對*用於編碼單個字元。
//! 為了與不強制執行這些配對的程式碼相容，Windows 也不強制執行這些配對。
//!
//! 雖然並非總是可以將此類字串無損地轉換為有效的 UTF-16 字串（甚至是 UTF-8），
//! 但通常希望能夠在 Windows API 之間無損地來回傳遞此類字串。
//! 例如，某些 Rust 程式碼可能是在「橋接」一些 Windows API，
//! 只是在這些 API 之間傳遞 `WCHAR` 字串而無需真正查看字串內容。
//!
//! 若 Rust 程式碼*確實*需要查看這些字串，它可以將它們轉換為有效的 UTF-8，
//! 轉換過程中可能有損失，方法是將無效序列替換為
//! [`U+FFFD 替換字元`][U+FFFD]，這也是其他處理字串編碼的 Rust API 的慣例做法。
//!
//! # `OsStringExt` 和 `OsStrExt`
//!
//! [`OsString`] 是 Rust 對作業系統首選表示形式中擁有所有權字串的包裝器。
//! 在 Windows 上，此結構獲得了 [`OsStringExt`] trait 的實作，
//! 該 trait 有一個 [`OsStringExt::from_wide`] 方法。這讓您可以從 `&[u16]` 切片
//! 建立 [`OsString`]；推測您是從 `WCHAR` Windows API 獲得此類切片的。
//!
//! 類似地，[`OsStr`] 是 Rust 對作業系統首選表示形式中借用字串的包裝器。
//! 在 Windows 上，[`OsStrExt`] trait 提供了 [`OsStrExt::encode_wide`] 方法，
//! 該方法輸出一個 [`EncodeWide`] 迭代器。您可以[`collect`] 此迭代器，
//! 例如，獲取 `Vec<u16>`；您之後可以獲取此向量內容的指標並將其傳遞給 Windows API。
//!
//! 這些 trait 與 [`OsString`] 和 [`OsStr`] 協同工作，
//! 使得可以從 Windows **來回傳遞**字串而不丟失任何資料，
//! 即使字串是格式不正確的 UTF-16 也是如此。
//!
//! [ill-formed-utf-16]: https://simonsapin.github.io/wtf-8/#ill-formed-utf-16
//! [`collect`]: crate::iter::Iterator::collect
//! [U+FFFD]: crate::char::REPLACEMENT_CHARACTER
//! [`std::ffi`]: crate::ffi

#![stable(feature = "rust1", since = "1.0.0")]

use alloc::wtf8::Wtf8Buf;

use crate::ffi::{OsStr, OsString};
use crate::fmt;
use crate::iter::FusedIterator;
use crate::sealed::Sealed;
use crate::sys::os_str::Buf;
use crate::sys::{AsInner, FromInner};

/// [`OsString`] 的 Windows 特定擴充。
///
/// 此 trait 是封閉的：不能在標準函式庫之外實作。
/// 這樣做是為了確保未來新增的方法不會造成破壞性變更。
#[stable(feature = "rust1", since = "1.0.0")]
pub trait OsStringExt: Sealed {
    /// 從可能格式不正確的 UTF-16 的 16 位元碼元切片建立 `OsString`。
    ///
    /// 此操作是無損的：在結果字串上呼叫 [`OsStrExt::encode_wide`]
    /// 將始終回傳原始碼元。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    /// use std::os::windows::prelude::*;
    ///
    /// // UTF-16 encoding for "Unicode".
    /// let source = [0x0055, 0x006E, 0x0069, 0x0063, 0x006F, 0x0064, 0x0065];
    ///
    /// let string = OsString::from_wide(&source[..]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn from_wide(wide: &[u16]) -> Self;
}

#[stable(feature = "rust1", since = "1.0.0")]
impl OsStringExt for OsString {
    fn from_wide(wide: &[u16]) -> OsString {
        FromInner::from_inner(Buf { inner: Wtf8Buf::from_wide(wide) })
    }
}

/// [`OsStr`] 的 Windows 特定擴充。
///
/// 此 trait 是封閉的：不能在標準函式庫之外實作。
/// 這樣做是為了確保未來新增的方法不會造成破壞性變更。
#[stable(feature = "rust1", since = "1.0.0")]
pub trait OsStrExt: Sealed {
    /// 將 `OsStr` 重新編碼為寬字元序列，即可能格式不正確的 UTF-16。
    ///
    /// 此操作是無損的：先呼叫 [`OsStringExt::from_wide`] 再對結果呼叫
    /// `encode_wide` 將產生原始碼元。
    /// 請注意，編碼不會在末尾加上 null 終止符。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    /// use std::os::windows::prelude::*;
    ///
    /// // UTF-16 encoding for "Unicode".
    /// let source = [0x0055, 0x006E, 0x0069, 0x0063, 0x006F, 0x0064, 0x0065];
    ///
    /// let string = OsString::from_wide(&source[..]);
    ///
    /// let result: Vec<u16> = string.encode_wide().collect();
    /// assert_eq!(&source[..], &result[..]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn encode_wide(&self) -> EncodeWide<'_>;
}

#[stable(feature = "rust1", since = "1.0.0")]
impl OsStrExt for OsStr {
    #[inline]
    fn encode_wide(&self) -> EncodeWide<'_> {
        EncodeWide { inner: self.as_inner().inner.encode_wide() }
    }
}

/// 由 [`OsStrExt::encode_wide`] 回傳的迭代器。
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Clone)]
pub struct EncodeWide<'a> {
    inner: alloc::wtf8::EncodeWide<'a>,
}
#[stable(feature = "encode_wide_debug", since = "1.91.0")]
impl fmt::Debug for EncodeWide<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}
#[stable(feature = "rust1", since = "1.0.0")]
impl Iterator for EncodeWide<'_> {
    type Item = u16;

    #[inline]
    fn next(&mut self) -> Option<u16> {
        self.inner.next()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}
#[stable(feature = "encode_wide_fused_iterator", since = "1.62.0")]
impl FusedIterator for EncodeWide<'_> {}
