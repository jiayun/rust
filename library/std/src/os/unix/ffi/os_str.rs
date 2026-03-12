use crate::ffi::{OsStr, OsString};
use crate::mem;
use crate::sealed::Sealed;
use crate::sys::os_str::Buf;
use crate::sys::{AsInner, FromInner, IntoInner};

// Note: this file is currently reused in other `std::os::{platform}::ffi` modules to reduce duplication.
// Keep this in mind when applying changes to this file that only apply to `unix`.

/// [`OsString`] 的平台特定擴充。
///
/// 此特徵是密封的：它不能在標準函式庫之外實作。
/// 這樣做是為了確保未來新增的方法不會造成破壞性變更。
#[stable(feature = "rust1", since = "1.0.0")]
pub trait OsStringExt: Sealed {
    /// 從位元組向量建立 [`OsString`]。
    ///
    /// 請參閱模組說明文件中的範例。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn from_vec(vec: Vec<u8>) -> Self;

    /// 產出此 [`OsString`] 的底層位元組向量。
    ///
    /// 請參閱模組說明文件中的範例。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn into_vec(self) -> Vec<u8>;
}

#[stable(feature = "rust1", since = "1.0.0")]
impl OsStringExt for OsString {
    #[inline]
    fn from_vec(vec: Vec<u8>) -> OsString {
        FromInner::from_inner(Buf { inner: vec })
    }
    #[inline]
    fn into_vec(self) -> Vec<u8> {
        self.into_inner().inner
    }
}

/// [`OsStr`] 的平台特定擴充。
///
/// 此特徵是密封的：它不能在標準函式庫之外實作。
/// 這樣做是為了確保未來新增的方法不會造成破壞性變更。
#[stable(feature = "rust1", since = "1.0.0")]
pub trait OsStrExt: Sealed {
    #[stable(feature = "rust1", since = "1.0.0")]
    /// 從位元組切片建立 [`OsStr`]。
    ///
    /// 請參閱模組說明文件中的範例。
    fn from_bytes(slice: &[u8]) -> &Self;

    /// 取得此 [`OsStr`] 切片的底層位元組檢視。
    ///
    /// 請參閱模組說明文件中的範例。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn as_bytes(&self) -> &[u8];
}

#[stable(feature = "rust1", since = "1.0.0")]
impl OsStrExt for OsStr {
    #[inline]
    fn from_bytes(slice: &[u8]) -> &OsStr {
        unsafe { mem::transmute(slice) }
    }
    #[inline]
    fn as_bytes(&self) -> &[u8] {
        &self.as_inner().inner
    }
}
