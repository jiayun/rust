//! [`CString`] 及其相關型別。

use core::borrow::Borrow;
use core::ffi::{CStr, c_char};
use core::num::NonZero;
use core::slice::memchr;
use core::str::{self, FromStr, Utf8Error};
use core::{fmt, mem, ops, ptr, slice};

use crate::borrow::{Cow, ToOwned};
use crate::boxed::Box;
use crate::rc::Rc;
use crate::string::String;
#[cfg(target_has_atomic = "ptr")]
use crate::sync::Arc;
use crate::vec::Vec;

/// 代表一個擁有所有權、與 C 相容、以 nul 結尾且中間不含 nul 位元組的字串型別。
///
/// 此型別的目的是能夠從 Rust 的位元組切片或向量中安全地生成
/// 與 C 相容的字串。此型別的實例能靜態地保證底層位元組
/// 不含內部的 0 位元組（「nul 字元」），且最後一個位元組為 0（「nul 終止符」）。
///
/// `CString` 之於 <code>&[CStr]</code>，如同 [`String`] 之於 <code>&[str]</code>：
/// 每對中前者為擁有所有權的字串；後者為借用的參考。
///
/// # 建立 `CString`
///
/// `CString` 可從位元組切片或位元組向量建立，
/// 或任何實作了 <code>[Into]<[Vec]<[u8]>></code> 的型別（例如，
/// 你可以直接從 [`String`] 或 <code>&[str]</code> 建立 `CString`，
/// 因為兩者都實作了該特徵）。
/// 你可以使用 `CString::from(c"Text")` 從字面值建立 `CString`。
///
/// [`CString::new`] 方法實際上會檢查提供的 <code>&[[u8]]</code>
/// 中間是否含有 0 位元組，若找到則回傳錯誤。
///
/// # 提取整個 C 字串的原始指標
///
/// `CString` 透過 [`Deref`] 特徵實作了 [`as_ptr`][`CStr::as_ptr`] 方法。
/// 此方法會給你一個 `*const c_char`，你可以直接傳遞給
/// 期望接收 nul 結尾字串的外部函式，例如 C 的 `strdup()`。
/// 注意 [`as_ptr`][`CStr::as_ptr`] 回傳的是唯讀指標；如果 C 程式碼對其寫入，
/// 將導致未定義行為。
///
/// # 提取整個 C 字串的切片
///
/// 你也可以使用 [`CString::as_bytes`] 方法從
/// `CString` 取得 <code>&[[u8]]</code> 切片。以此方式產生的切片
/// 不包含尾端的 nul 終止符。當你要呼叫一個接受 `*const
/// u8` 引數（不一定 nul 結尾）加上字串長度引數的外部函式時，
/// 這很有用——例如 C 的 `strndup()`。
/// 你當然可以用切片的 [`len`][slice::len] 方法取得其長度。
///
/// 如果你需要包含 nul 終止符的 <code>&[[u8]]</code> 切片，
/// 可改用 [`CString::as_bytes_with_nul`]。
///
/// 一旦你取得了所需的切片（無論是否含 nul 終止符），
/// 你可以呼叫切片自身的 [`as_ptr`][slice::as_ptr] 方法，
/// 取得唯讀原始指標並傳遞給外部函式。
/// 請參閱該函式的文件，了解如何確保原始指標的生命週期。
///
/// [str]: prim@str "str"
/// [`Deref`]: ops::Deref
///
/// # 範例
///
/// ```ignore (extern-declaration)
/// # fn main() {
/// use std::ffi::CString;
/// use std::os::raw::c_char;
///
/// extern "C" {
///     fn my_printer(s: *const c_char);
/// }
///
/// // We are certain that our string doesn't have 0 bytes in the middle,
/// // so we can .expect()
/// let c_to_print = CString::new("Hello, world!").expect("CString::new failed");
/// unsafe {
///     my_printer(c_to_print.as_ptr());
/// }
/// # }
/// ```
///
/// # 安全性
///
/// `CString` 的設計目的是與傳統 C 風格字串（一段以單個 nul 位元組結尾的非 nul 位元組序列）一起使用；
/// 這類字串的主要使用情境是與類 C 程式碼互動。
/// 你通常需要在 Rust 和外部程式碼之間轉移所有權。
/// 強烈建議在使用前仔細閱讀 `CString` 的完整文件，
/// 因為不當的 `CString` 所有權管理可能導致無效記憶體存取、記憶體洩漏及其他記憶體錯誤。
#[derive(PartialEq, PartialOrd, Eq, Ord, Hash, Clone)]
#[rustc_diagnostic_item = "cstring_type"]
#[stable(feature = "alloc_c_string", since = "1.64.0")]
pub struct CString {
    // Invariant 1: the slice ends with a zero byte and has a length of at least one.
    // Invariant 2: the slice contains only one zero byte.
    // Improper usage of unsafe function can break Invariant 2, but not Invariant 1.
    inner: Box<[u8]>,
}

/// 表示發現了內部 nul 位元組的錯誤。
///
/// 雖然 Rust 字串中間可以含有 nul 位元組，但 C 字串不行，
/// 因為那個位元組會有效地截斷字串。
///
/// 此錯誤由 [`CString`] 的 [`new`][`CString::new`] 方法建立。
/// 詳情請見其文件。
///
/// # 範例
///
/// ```
/// use std::ffi::{CString, NulError};
///
/// let _: NulError = CString::new(b"f\0oo".to_vec()).unwrap_err();
/// ```
#[derive(Clone, PartialEq, Eq, Debug)]
#[stable(feature = "alloc_c_string", since = "1.64.0")]
pub struct NulError(usize, Vec<u8>);

#[derive(Clone, PartialEq, Eq, Debug)]
enum FromBytesWithNulErrorKind {
    InteriorNul(usize),
    NotNulTerminated,
}

/// 表示 nul 位元組不在預期位置的錯誤。
///
/// 用於建立 [`CString`] 的向量必須有且僅有一個 nul 位元組，
/// 且該位元組必須位於末尾。
///
/// 此錯誤由 [`CString::from_vec_with_nul`] 方法建立。
/// 詳情請見其文件。
///
/// # 範例
///
/// ```
/// use std::ffi::{CString, FromVecWithNulError};
///
/// let _: FromVecWithNulError = CString::from_vec_with_nul(b"f\0oo".to_vec()).unwrap_err();
/// ```
#[derive(Clone, PartialEq, Eq, Debug)]
#[stable(feature = "alloc_c_string", since = "1.64.0")]
pub struct FromVecWithNulError {
    error_kind: FromBytesWithNulErrorKind,
    bytes: Vec<u8>,
}

#[stable(feature = "cstring_from_vec_with_nul", since = "1.58.0")]
impl FromVecWithNulError {
    /// 回傳嘗試轉換為 [`CString`] 的 [`u8`] 位元組切片。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// // Some invalid bytes in a vector
    /// let bytes = b"f\0oo".to_vec();
    ///
    /// let value = CString::from_vec_with_nul(bytes.clone());
    ///
    /// assert_eq!(&bytes[..], value.unwrap_err().as_bytes());
    /// ```
    #[must_use]
    #[stable(feature = "cstring_from_vec_with_nul", since = "1.58.0")]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..]
    }

    /// 回傳嘗試轉換為 [`CString`] 的位元組。
    ///
    /// 此方法經過精心設計以避免配置記憶體。它會消耗此錯誤，
    /// 移出其中的位元組，因此不需要複製位元組。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// // Some invalid bytes in a vector
    /// let bytes = b"f\0oo".to_vec();
    ///
    /// let value = CString::from_vec_with_nul(bytes.clone());
    ///
    /// assert_eq!(bytes, value.unwrap_err().into_bytes());
    /// ```
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "cstring_from_vec_with_nul", since = "1.58.0")]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// 表示將 [`CString`] 轉換為 [`String`] 時遭遇無效 UTF-8 的錯誤。
///
/// `CString` 只是一個帶有 nul 終止符的位元組緩衝區包裝；
/// [`CString::into_string`] 會對這些位元組進行 UTF-8 驗證，
/// 並可能回傳此錯誤。
///
/// 此 `struct` 由 [`CString::into_string()`] 建立。
/// 詳情請見其文件。
#[derive(Clone, PartialEq, Eq, Debug)]
#[stable(feature = "alloc_c_string", since = "1.64.0")]
pub struct IntoStringError {
    inner: CString,
    error: Utf8Error,
}

impl CString {
    /// 從位元組容器建立新的 C 相容字串。
    ///
    /// 此函式會消耗提供的資料，並使用底層位元組
    /// 建構新字串，確保末尾有一個 0 位元組。
    /// 此尾端的 0 位元組將由此函式附加；提供的資料
    /// 本身不應包含任何 0 位元組。
    ///
    /// # 範例
    ///
    /// ```ignore (extern-declaration)
    /// use std::ffi::CString;
    /// use std::os::raw::c_char;
    ///
    /// extern "C" { fn puts(s: *const c_char); }
    ///
    /// let to_print = CString::new("Hello!").expect("CString::new failed");
    /// unsafe {
    ///     puts(to_print.as_ptr());
    /// }
    /// ```
    ///
    /// # 錯誤
    ///
    /// 若提供的位元組包含內部的 0 位元組，此函式將回傳錯誤。
    /// 回傳的 [`NulError`] 將包含這些位元組以及 nul 位元組的位置。
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn new<T: Into<Vec<u8>>>(t: T) -> Result<CString, NulError> {
        trait SpecNewImpl {
            fn spec_new_impl(self) -> Result<CString, NulError>;
        }

        impl<T: Into<Vec<u8>>> SpecNewImpl for T {
            default fn spec_new_impl(self) -> Result<CString, NulError> {
                let bytes: Vec<u8> = self.into();
                match memchr::memchr(0, &bytes) {
                    Some(i) => Err(NulError(i, bytes)),
                    None => Ok(unsafe { CString::_from_vec_unchecked(bytes) }),
                }
            }
        }

        // Specialization for avoiding reallocation
        #[inline(always)] // Without that it is not inlined into specializations
        fn spec_new_impl_bytes(bytes: &[u8]) -> Result<CString, NulError> {
            // We cannot have such large slice that we would overflow here
            // but using `checked_add` allows LLVM to assume that capacity never overflows
            // and generate twice shorter code.
            // `saturating_add` doesn't help for some reason.
            let capacity = bytes.len().checked_add(1).unwrap();

            // Allocate before validation to avoid duplication of allocation code.
            // We still need to allocate and copy memory even if we get an error.
            let mut buffer = Vec::with_capacity(capacity);
            buffer.extend(bytes);

            // Check memory of self instead of new buffer.
            // This allows better optimizations if lto enabled.
            match memchr::memchr(0, bytes) {
                Some(i) => Err(NulError(i, buffer)),
                None => Ok(unsafe { CString::_from_vec_unchecked(buffer) }),
            }
        }

        impl SpecNewImpl for &'_ [u8] {
            fn spec_new_impl(self) -> Result<CString, NulError> {
                spec_new_impl_bytes(self)
            }
        }

        impl SpecNewImpl for &'_ str {
            fn spec_new_impl(self) -> Result<CString, NulError> {
                spec_new_impl_bytes(self.as_bytes())
            }
        }

        impl SpecNewImpl for &'_ mut [u8] {
            fn spec_new_impl(self) -> Result<CString, NulError> {
                spec_new_impl_bytes(self)
            }
        }

        t.spec_new_impl()
    }

    /// 消耗一個位元組向量來建立 C 相容字串，
    /// 不檢查內部是否有 0 位元組。
    ///
    /// 尾端的 0 位元組將由此函式附加。
    ///
    /// 此方法等同於 [`CString::new`]，差別在於不做執行時期斷言
    /// `v` 不含 0 位元組，且需要實際的位元組向量，
    /// 而非任何可透過 Into 轉換的型別。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let raw = b"foo".to_vec();
    /// unsafe {
    ///     let c_string = CString::from_vec_unchecked(raw);
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub unsafe fn from_vec_unchecked(v: Vec<u8>) -> Self {
        debug_assert!(memchr::memchr(0, &v).is_none());
        unsafe { Self::_from_vec_unchecked(v) }
    }

    unsafe fn _from_vec_unchecked(mut v: Vec<u8>) -> Self {
        v.reserve_exact(1);
        v.push(0);
        Self { inner: v.into_boxed_slice() }
    }

    /// 重新取得透過 [`CString::into_raw`] 轉移給 C 的 `CString` 的所有權。
    ///
    /// 此外，字串的長度將從指標重新計算。
    ///
    /// # 安全性
    ///
    /// 此函式只應以先前透過呼叫 [`CString::into_raw`] 取得的指標來呼叫，
    /// 且在重建的 `CString` 生命週期內，其指向的記憶體不得透過任何其他指標存取。
    /// 其他用法（例如，嘗試取得由外部程式碼配置的字串的所有權）
    /// 可能導致未定義行為或配置器損壞。
    ///
    /// 此函式不會驗證原始指標的記憶體所有權。
    /// 若對同一個原始指標呼叫此函式兩次，可能發生 double-free。
    /// 此外，呼叫者必須確保指標不是懸空指標。
    ///
    /// 值得注意的是，長度不只是「重新計算」，
    /// 重新計算的長度必須與 [`CString::into_raw`] 呼叫時的原始長度相符。
    /// 這意味著當將字串傳遞給可能修改字串長度的 C 函式時，
    /// 不應使用 [`CString::into_raw`]/`from_raw` 這對方法。
    ///
    /// > **注意：** 若你需要借用由外部程式碼配置的字串，請使用 [`CStr`]。
    /// > 若你需要取得由外部程式碼配置的字串的所有權，你需要自行安排
    /// > 適當的釋放方式，可能需要使用外部程式碼的 API 來完成。
    ///
    /// # 範例
    ///
    /// 建立 `CString`，透過原始指標將所有權轉移給 `extern` 函式，然後用 `from_raw` 取回所有權：
    ///
    /// ```ignore (extern-declaration)
    /// use std::ffi::CString;
    /// use std::os::raw::c_char;
    ///
    /// extern "C" {
    ///     fn some_extern_function(s: *mut c_char);
    /// }
    ///
    /// let c_string = CString::from(c"Hello!");
    /// let raw = c_string.into_raw();
    /// unsafe {
    ///     some_extern_function(raw);
    ///     let c_string = CString::from_raw(raw);
    /// }
    /// ```
    #[must_use = "call `drop(from_raw(ptr))` if you intend to drop the `CString`"]
    #[stable(feature = "cstr_memory", since = "1.4.0")]
    pub unsafe fn from_raw(ptr: *mut c_char) -> CString {
        // SAFETY: This is called with a pointer that was obtained from a call
        // to `CString::into_raw` and the length has not been modified. As such,
        // we know there is a NUL byte (and only one) at the end and that the
        // information about the size of the allocation is correct on Rust's
        // side.
        unsafe {
            unsafe extern "C" {
                /// Provided by libc or compiler_builtins.
                fn strlen(s: *const c_char) -> usize;
            }
            let len = strlen(ptr) + 1; // Including the NUL byte
            let slice = slice::from_raw_parts_mut(ptr, len);
            CString { inner: Box::from_raw(slice as *mut [c_char] as *mut [u8]) }
        }
    }

    /// 消耗 `CString` 並將字串的所有權轉移給 C 的呼叫者。
    ///
    /// 此函式回傳的指標必須歸還給 Rust 並透過
    /// [`CString::from_raw`] 重建，以便正確地釋放記憶體。
    /// 特別是，不應使用標準 C 的 `free()` 函式來釋放此字串。
    ///
    /// 未呼叫 [`CString::from_raw`] 將導致記憶體洩漏。
    ///
    /// 在字串透過 [`CString::from_raw`] 歸還給 Rust 之前，
    /// C 端**不得**修改字串的長度（例如在字串內部寫入 nul 位元組或移除末尾的 nul）。
    /// 請參閱 [`CString::from_raw`] 的安全性說明。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let c_string = CString::from(c"foo");
    ///
    /// let ptr = c_string.into_raw();
    ///
    /// unsafe {
    ///     assert_eq!(b'f', *ptr as u8);
    ///     assert_eq!(b'o', *ptr.add(1) as u8);
    ///     assert_eq!(b'o', *ptr.add(2) as u8);
    ///     assert_eq!(b'\0', *ptr.add(3) as u8);
    ///
    ///     // retake pointer to free memory
    ///     let _ = CString::from_raw(ptr);
    /// }
    /// ```
    #[inline]
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "cstr_memory", since = "1.4.0")]
    pub fn into_raw(self) -> *mut c_char {
        Box::into_raw(self.into_inner()) as *mut c_char
    }

    /// 若 `CString` 包含有效的 UTF-8 資料，則將其轉換為 [`String`]。
    ///
    /// 失敗時，會歸還原始 `CString` 的所有權。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let valid_utf8 = vec![b'f', b'o', b'o'];
    /// let cstring = CString::new(valid_utf8).expect("CString::new failed");
    /// assert_eq!(cstring.into_string().expect("into_string() call failed"), "foo");
    ///
    /// let invalid_utf8 = vec![b'f', 0xff, b'o', b'o'];
    /// let cstring = CString::new(invalid_utf8).expect("CString::new failed");
    /// let err = cstring.into_string().err().expect("into_string().err() failed");
    /// assert_eq!(err.utf8_error().valid_up_to(), 1);
    /// ```
    #[stable(feature = "cstring_into", since = "1.7.0")]
    pub fn into_string(self) -> Result<String, IntoStringError> {
        String::from_utf8(self.into_bytes()).map_err(|e| IntoStringError {
            error: e.utf8_error(),
            inner: unsafe { Self::_from_vec_unchecked(e.into_bytes()) },
        })
    }

    /// 消耗 `CString` 並回傳底層位元組緩衝區。
    ///
    /// 回傳的緩衝區**不**包含尾端的 nul 終止符，
    /// 且保證不含任何內部 nul 位元組。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let c_string = CString::from(c"foo");
    /// let bytes = c_string.into_bytes();
    /// assert_eq!(bytes, vec![b'f', b'o', b'o']);
    /// ```
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "cstring_into", since = "1.7.0")]
    pub fn into_bytes(self) -> Vec<u8> {
        let mut vec = self.into_inner().into_vec();
        let _nul = vec.pop();
        debug_assert_eq!(_nul, Some(0u8));
        vec
    }

    /// 等同於 [`CString::into_bytes()`]，但回傳的向量包含尾端的 nul 終止符。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let c_string = CString::from(c"foo");
    /// let bytes = c_string.into_bytes_with_nul();
    /// assert_eq!(bytes, vec![b'f', b'o', b'o', b'\0']);
    /// ```
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "cstring_into", since = "1.7.0")]
    pub fn into_bytes_with_nul(self) -> Vec<u8> {
        self.into_inner().into_vec()
    }

    /// 以位元組切片的形式回傳此 `CString` 的內容。
    ///
    /// 回傳的切片**不**包含尾端的 nul 終止符，
    /// 且保證不含任何內部 nul 位元組。
    /// 若需要 nul 終止符，請改用 [`CString::as_bytes_with_nul`]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let c_string = CString::from(c"foo");
    /// let bytes = c_string.as_bytes();
    /// assert_eq!(bytes, &[b'f', b'o', b'o']);
    /// ```
    #[inline]
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn as_bytes(&self) -> &[u8] {
        // SAFETY: CString has a length at least 1
        unsafe { self.inner.get_unchecked(..self.inner.len() - 1) }
    }

    /// 等同於 [`CString::as_bytes()`]，但回傳的切片包含尾端的 nul 終止符。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let c_string = CString::from(c"foo");
    /// let bytes = c_string.as_bytes_with_nul();
    /// assert_eq!(bytes, &[b'f', b'o', b'o', b'\0']);
    /// ```
    #[inline]
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn as_bytes_with_nul(&self) -> &[u8] {
        &self.inner
    }

    /// 提取包含整個字串的 [`CStr`] 切片。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::{CString, CStr};
    ///
    /// let c_string = CString::from(c"foo");
    /// let cstr = c_string.as_c_str();
    /// assert_eq!(cstr,
    ///            CStr::from_bytes_with_nul(b"foo\0").expect("CStr::from_bytes_with_nul failed"));
    /// ```
    #[inline]
    #[must_use]
    #[stable(feature = "as_c_str", since = "1.20.0")]
    #[rustc_diagnostic_item = "cstring_as_c_str"]
    pub fn as_c_str(&self) -> &CStr {
        unsafe { CStr::from_bytes_with_nul_unchecked(self.as_bytes_with_nul()) }
    }

    /// 將此 `CString` 轉換為 boxed [`CStr`]。
    ///
    /// # 範例
    ///
    /// ```
    /// let c_string = c"foo".to_owned();
    /// let boxed = c_string.into_boxed_c_str();
    /// assert_eq!(boxed.to_bytes_with_nul(), b"foo\0");
    /// ```
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "into_boxed_c_str", since = "1.20.0")]
    pub fn into_boxed_c_str(self) -> Box<CStr> {
        unsafe { Box::from_raw(Box::into_raw(self.into_inner()) as *mut CStr) }
    }

    /// 繞過「無法移出實作了 [`Drop`] 特徵的結構體」的限制。
    #[inline]
    fn into_inner(self) -> Box<[u8]> {
        // Rationale: `mem::forget(self)` invalidates the previous call to `ptr::read(&self.inner)`
        // so we use `ManuallyDrop` to ensure `self` is not dropped.
        // Then we can return the box directly without invalidating it.
        // See https://github.com/rust-lang/rust/issues/62553.
        let this = mem::ManuallyDrop::new(self);
        unsafe { ptr::read(&this.inner) }
    }

    /// 將 <code>[Vec]<[u8]></code> 轉換為 [`CString`]，不檢查給定 [`Vec`] 的不變式。
    ///
    /// # 安全性
    ///
    /// 給定的 [`Vec`] **必須**以 nul 位元組作為最後一個元素。
    /// 這意味著它不能為空，也不能在其他地方有任何 nul 位元組。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    /// assert_eq!(
    ///     unsafe { CString::from_vec_with_nul_unchecked(b"abc\0".to_vec()) },
    ///     unsafe { CString::from_vec_unchecked(b"abc".to_vec()) }
    /// );
    /// ```
    #[must_use]
    #[stable(feature = "cstring_from_vec_with_nul", since = "1.58.0")]
    pub unsafe fn from_vec_with_nul_unchecked(v: Vec<u8>) -> Self {
        debug_assert!(memchr::memchr(0, &v).unwrap() + 1 == v.len());
        unsafe { Self::_from_vec_with_nul_unchecked(v) }
    }

    unsafe fn _from_vec_with_nul_unchecked(v: Vec<u8>) -> Self {
        Self { inner: v.into_boxed_slice() }
    }

    /// 嘗試將 <code>[Vec]<[u8]></code> 轉換為 [`CString`]。
    ///
    /// 執行時期檢查確保 [`Vec`] 中只有一個 nul 位元組，且位於末尾。
    ///
    /// # 錯誤
    ///
    /// 若 nul 位元組存在但不是最後一個元素，或完全不存在 nul 位元組，
    /// 則回傳錯誤。
    ///
    /// # 範例
    ///
    /// 成功的轉換將產生與不帶尾端 nul 位元組呼叫 [`CString::new`] 相同的結果。
    ///
    /// ```
    /// use std::ffi::CString;
    /// assert_eq!(
    ///     CString::from_vec_with_nul(b"abc\0".to_vec())
    ///         .expect("CString::from_vec_with_nul failed"),
    ///     c"abc".to_owned()
    /// );
    /// ```
    ///
    /// 格式不正確的 [`Vec`] 將產生錯誤。
    ///
    /// ```
    /// use std::ffi::{CString, FromVecWithNulError};
    /// // Interior nul byte
    /// let _: FromVecWithNulError = CString::from_vec_with_nul(b"a\0bc".to_vec()).unwrap_err();
    /// // No nul byte
    /// let _: FromVecWithNulError = CString::from_vec_with_nul(b"abc".to_vec()).unwrap_err();
    /// ```
    #[stable(feature = "cstring_from_vec_with_nul", since = "1.58.0")]
    pub fn from_vec_with_nul(v: Vec<u8>) -> Result<Self, FromVecWithNulError> {
        let nul_pos = memchr::memchr(0, &v);
        match nul_pos {
            Some(nul_pos) if nul_pos + 1 == v.len() => {
                // SAFETY: We know there is only one nul byte, at the end
                // of the vec.
                Ok(unsafe { Self::_from_vec_with_nul_unchecked(v) })
            }
            Some(nul_pos) => Err(FromVecWithNulError {
                error_kind: FromBytesWithNulErrorKind::InteriorNul(nul_pos),
                bytes: v,
            }),
            None => Err(FromVecWithNulError {
                error_kind: FromBytesWithNulErrorKind::NotNulTerminated,
                bytes: v,
            }),
        }
    }
}

// Turns this `CString` into an empty string to prevent
// memory-unsafe code from working by accident. Inline
// to prevent LLVM from optimizing it away in debug builds.
#[stable(feature = "cstring_drop", since = "1.13.0")]
#[rustc_insignificant_dtor]
impl Drop for CString {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            *self.inner.get_unchecked_mut(0) = 0;
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl ops::Deref for CString {
    type Target = CStr;

    #[inline]
    fn deref(&self) -> &CStr {
        self.as_c_str()
    }
}

/// 委派給 [`CStr`] 的 [`fmt::Debug`] 實作，
/// 將無效 UTF-8 顯示為十六進位跳脫序列。
#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for CString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_c_str(), f)
    }
}

#[stable(feature = "cstring_into", since = "1.7.0")]
impl From<CString> for Vec<u8> {
    /// 將 [`CString`] 轉換為 <code>[Vec]<[u8]></code>。
    ///
    /// 此轉換會消耗 [`CString`]，並移除尾端的 NUL 位元組。
    #[inline]
    fn from(s: CString) -> Vec<u8> {
        s.into_bytes()
    }
}

#[stable(feature = "cstr_default", since = "1.10.0")]
impl Default for CString {
    /// 建立一個空的 `CString`。
    fn default() -> CString {
        let a: &CStr = Default::default();
        a.to_owned()
    }
}

#[stable(feature = "cstr_borrow", since = "1.3.0")]
impl Borrow<CStr> for CString {
    #[inline]
    fn borrow(&self) -> &CStr {
        self
    }
}

#[stable(feature = "cstring_from_cow_cstr", since = "1.28.0")]
impl<'a> From<Cow<'a, CStr>> for CString {
    /// 將 `Cow<'a, CStr>` 轉換為 `CString`，若內容為借用則複製之。
    #[inline]
    fn from(s: Cow<'a, CStr>) -> Self {
        s.into_owned()
    }
}

#[stable(feature = "box_from_c_str", since = "1.17.0")]
impl From<&CStr> for Box<CStr> {
    /// 將 `&CStr` 轉換為 `Box<CStr>`，
    /// 透過複製內容到新配置的 [`Box`] 中。
    fn from(s: &CStr) -> Box<CStr> {
        Box::clone_from_ref(s)
    }
}

#[stable(feature = "box_from_mut_slice", since = "1.84.0")]
impl From<&mut CStr> for Box<CStr> {
    /// 將 `&mut CStr` 轉換為 `Box<CStr>`，
    /// 透過複製內容到新配置的 [`Box`] 中。
    fn from(s: &mut CStr) -> Box<CStr> {
        Self::from(&*s)
    }
}

#[stable(feature = "box_from_cow", since = "1.45.0")]
impl From<Cow<'_, CStr>> for Box<CStr> {
    /// 將 `Cow<'a, CStr>` 轉換為 `Box<CStr>`，
    /// 若內容為借用則複製之。
    #[inline]
    fn from(cow: Cow<'_, CStr>) -> Box<CStr> {
        match cow {
            Cow::Borrowed(s) => Box::from(s),
            Cow::Owned(s) => Box::from(s),
        }
    }
}

#[stable(feature = "c_string_from_box", since = "1.18.0")]
impl From<Box<CStr>> for CString {
    /// 將 <code>[Box]<[CStr]></code> 轉換為 [`CString`]，不複製也不配置記憶體。
    #[inline]
    fn from(s: Box<CStr>) -> CString {
        let raw = Box::into_raw(s) as *mut [u8];
        CString { inner: unsafe { Box::from_raw(raw) } }
    }
}

#[stable(feature = "cstring_from_vec_of_nonzerou8", since = "1.43.0")]
impl From<Vec<NonZero<u8>>> for CString {
    /// 將 <code>[Vec]<[NonZero]<[u8]>></code> 轉換為 [`CString`]，
    /// 不複製也不檢查內部 nul 位元組。
    #[inline]
    fn from(v: Vec<NonZero<u8>>) -> CString {
        unsafe {
            // Transmute `Vec<NonZero<u8>>` to `Vec<u8>`.
            let v: Vec<u8> = {
                // SAFETY:
                //   - transmuting between `NonZero<u8>` and `u8` is sound;
                //   - `alloc::Layout<NonZero<u8>> == alloc::Layout<u8>`.
                let (ptr, len, cap): (*mut NonZero<u8>, _, _) = Vec::into_raw_parts(v);
                Vec::from_raw_parts(ptr.cast::<u8>(), len, cap)
            };
            // SAFETY: `v` cannot contain nul bytes, given the type-level
            // invariant of `NonZero<u8>`.
            Self::_from_vec_unchecked(v)
        }
    }
}

#[stable(feature = "c_string_from_str", since = "1.85.0")]
impl FromStr for CString {
    type Err = NulError;

    /// 將字串 `s` 轉換為 [`CString`]。
    ///
    /// 此方法等同於 [`CString::new`]。
    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[stable(feature = "c_string_from_str", since = "1.85.0")]
impl TryFrom<CString> for String {
    type Error = IntoStringError;

    /// 若 [`CString`] 包含有效的 UTF-8 資料，則將其轉換為 [`String`]。
    ///
    /// 此方法等同於 [`CString::into_string`]。
    #[inline]
    fn try_from(value: CString) -> Result<Self, Self::Error> {
        value.into_string()
    }
}

#[stable(feature = "more_box_slice_clone", since = "1.29.0")]
impl Clone for Box<CStr> {
    #[inline]
    fn clone(&self) -> Self {
        (**self).into()
    }
}

#[stable(feature = "box_from_c_string", since = "1.20.0")]
impl From<CString> for Box<CStr> {
    /// 將 [`CString`] 轉換為 <code>[Box]<[CStr]></code>，不複製也不配置記憶體。
    #[inline]
    fn from(s: CString) -> Box<CStr> {
        s.into_boxed_c_str()
    }
}

#[stable(feature = "cow_from_cstr", since = "1.28.0")]
impl<'a> From<CString> for Cow<'a, CStr> {
    /// 將 [`CString`] 轉換為擁有所有權的 [`Cow`]，不複製也不配置記憶體。
    #[inline]
    fn from(s: CString) -> Cow<'a, CStr> {
        Cow::Owned(s)
    }
}

#[stable(feature = "cow_from_cstr", since = "1.28.0")]
impl<'a> From<&'a CStr> for Cow<'a, CStr> {
    /// 將 [`CStr`] 轉換為借用的 [`Cow`]，不複製也不配置記憶體。
    #[inline]
    fn from(s: &'a CStr) -> Cow<'a, CStr> {
        Cow::Borrowed(s)
    }
}

#[stable(feature = "cow_from_cstr", since = "1.28.0")]
impl<'a> From<&'a CString> for Cow<'a, CStr> {
    /// 將 `&`[`CString`] 轉換為借用的 [`Cow`]，不複製也不配置記憶體。
    #[inline]
    fn from(s: &'a CString) -> Cow<'a, CStr> {
        Cow::Borrowed(s.as_c_str())
    }
}

#[cfg(target_has_atomic = "ptr")]
#[stable(feature = "shared_from_slice2", since = "1.24.0")]
impl From<CString> for Arc<CStr> {
    /// 透過將 [`CString`] 資料移入新的 [`Arc`] 緩衝區，將其轉換為 <code>[Arc]<[CStr]></code>。
    #[inline]
    fn from(s: CString) -> Arc<CStr> {
        let arc: Arc<[u8]> = Arc::from(s.into_inner());
        unsafe { Arc::from_raw(Arc::into_raw(arc) as *const CStr) }
    }
}

#[cfg(target_has_atomic = "ptr")]
#[stable(feature = "shared_from_slice2", since = "1.24.0")]
impl From<&CStr> for Arc<CStr> {
    /// 將 `&CStr` 轉換為 `Arc<CStr>`，
    /// 透過複製內容到新配置的 [`Arc`] 中。
    #[inline]
    fn from(s: &CStr) -> Arc<CStr> {
        let arc: Arc<[u8]> = Arc::from(s.to_bytes_with_nul());
        unsafe { Arc::from_raw(Arc::into_raw(arc) as *const CStr) }
    }
}

#[cfg(target_has_atomic = "ptr")]
#[stable(feature = "shared_from_mut_slice", since = "1.84.0")]
impl From<&mut CStr> for Arc<CStr> {
    /// 將 `&mut CStr` 轉換為 `Arc<CStr>`，
    /// 透過複製內容到新配置的 [`Arc`] 中。
    #[inline]
    fn from(s: &mut CStr) -> Arc<CStr> {
        Arc::from(&*s)
    }
}

#[stable(feature = "shared_from_slice2", since = "1.24.0")]
impl From<CString> for Rc<CStr> {
    /// 透過將 [`CString`] 資料移入新的 [`Rc`] 緩衝區，將其轉換為 <code>[Rc]<[CStr]></code>。
    #[inline]
    fn from(s: CString) -> Rc<CStr> {
        let rc: Rc<[u8]> = Rc::from(s.into_inner());
        unsafe { Rc::from_raw(Rc::into_raw(rc) as *const CStr) }
    }
}

#[stable(feature = "shared_from_slice2", since = "1.24.0")]
impl From<&CStr> for Rc<CStr> {
    /// 將 `&CStr` 轉換為 `Rc<CStr>`，
    /// 透過複製內容到新配置的 [`Rc`] 中。
    #[inline]
    fn from(s: &CStr) -> Rc<CStr> {
        let rc: Rc<[u8]> = Rc::from(s.to_bytes_with_nul());
        unsafe { Rc::from_raw(Rc::into_raw(rc) as *const CStr) }
    }
}

#[stable(feature = "shared_from_mut_slice", since = "1.84.0")]
impl From<&mut CStr> for Rc<CStr> {
    /// 將 `&mut CStr` 轉換為 `Rc<CStr>`，
    /// 透過複製內容到新配置的 [`Rc`] 中。
    #[inline]
    fn from(s: &mut CStr) -> Rc<CStr> {
        Rc::from(&*s)
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "more_rc_default_impls", since = "1.80.0")]
impl Default for Rc<CStr> {
    /// 在 Rc 中建立一個空的 CStr
    ///
    /// 這可能與同一執行緒上的其他 Rc 共享配置，也可能不共享。
    #[inline]
    fn default() -> Self {
        Rc::from(c"")
    }
}

#[stable(feature = "default_box_extra", since = "1.17.0")]
impl Default for Box<CStr> {
    fn default() -> Box<CStr> {
        Box::from(c"")
    }
}

impl NulError {
    /// 回傳導致 [`CString::new`] 失敗的切片中 nul 位元組的位置。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let nul_error = CString::new("foo\0bar").unwrap_err();
    /// assert_eq!(nul_error.nul_position(), 3);
    ///
    /// let nul_error = CString::new("foo bar\0").unwrap_err();
    /// assert_eq!(nul_error.nul_position(), 7);
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn nul_position(&self) -> usize {
        self.0
    }

    /// 消耗此錯誤，回傳最初產生此錯誤的底層位元組向量。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::CString;
    ///
    /// let nul_error = CString::new("foo\0bar").unwrap_err();
    /// assert_eq!(nul_error.into_vec(), b"foo\0bar");
    /// ```
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn into_vec(self) -> Vec<u8> {
        self.1
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Display for NulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "nul byte found in provided data at position: {}", self.0)
    }
}

#[stable(feature = "cstring_from_vec_with_nul", since = "1.58.0")]
impl fmt::Display for FromVecWithNulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.error_kind {
            FromBytesWithNulErrorKind::InteriorNul(pos) => {
                write!(f, "data provided contains an interior nul byte at pos {pos}")
            }
            FromBytesWithNulErrorKind::NotNulTerminated => {
                write!(f, "data provided is not nul terminated")
            }
        }
    }
}

impl IntoStringError {
    /// 消耗此錯誤，回傳產生此錯誤的原始 [`CString`]。
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "cstring_into", since = "1.7.0")]
    pub fn into_cstring(self) -> CString {
        self.inner
    }

    /// 存取造成此錯誤的底層 UTF-8 錯誤。
    #[must_use]
    #[stable(feature = "cstring_into", since = "1.7.0")]
    pub fn utf8_error(&self) -> Utf8Error {
        self.error
    }
}

#[stable(feature = "cstring_into", since = "1.7.0")]
impl fmt::Display for IntoStringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        "C string contained non-utf8 bytes".fmt(f)
    }
}

#[stable(feature = "cstr_borrow", since = "1.3.0")]
impl ToOwned for CStr {
    type Owned = CString;

    fn to_owned(&self) -> CString {
        CString { inner: self.to_bytes_with_nul().into() }
    }

    fn clone_into(&self, target: &mut CString) {
        let mut b = mem::take(&mut target.inner).into_vec();
        self.to_bytes_with_nul().clone_into(&mut b);
        target.inner = b.into_boxed_slice();
    }
}

#[stable(feature = "cstring_asref", since = "1.7.0")]
impl From<&CStr> for CString {
    /// 將 <code>&[CStr]</code> 轉換為 [`CString`]，
    /// 透過複製內容到新配置的記憶體中。
    fn from(s: &CStr) -> CString {
        s.to_owned()
    }
}

#[stable(feature = "c_string_eq_c_str", since = "1.90.0")]
impl PartialEq<CStr> for CString {
    #[inline]
    fn eq(&self, other: &CStr) -> bool {
        **self == *other
    }

    #[inline]
    fn ne(&self, other: &CStr) -> bool {
        **self != *other
    }
}

#[stable(feature = "c_string_eq_c_str", since = "1.90.0")]
impl PartialEq<&CStr> for CString {
    #[inline]
    fn eq(&self, other: &&CStr) -> bool {
        **self == **other
    }

    #[inline]
    fn ne(&self, other: &&CStr) -> bool {
        **self != **other
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "c_string_eq_c_str", since = "1.90.0")]
impl PartialEq<Cow<'_, CStr>> for CString {
    #[inline]
    fn eq(&self, other: &Cow<'_, CStr>) -> bool {
        **self == **other
    }

    #[inline]
    fn ne(&self, other: &Cow<'_, CStr>) -> bool {
        **self != **other
    }
}

#[stable(feature = "cstring_asref", since = "1.7.0")]
impl ops::Index<ops::RangeFull> for CString {
    type Output = CStr;

    #[inline]
    fn index(&self, _index: ops::RangeFull) -> &CStr {
        self
    }
}

#[stable(feature = "cstring_asref", since = "1.7.0")]
impl AsRef<CStr> for CString {
    #[inline]
    fn as_ref(&self) -> &CStr {
        self
    }
}

impl CStr {
    /// 將 `CStr` 轉換為 <code>[Cow]<[str]></code>。
    ///
    /// 若 `CStr` 的內容為有效的 UTF-8 資料，此函式將回傳
    /// <code>[Cow]::[Borrowed]\(&[str])</code>，包含對應的 <code>&[str]</code> 切片。
    /// 否則，它將把所有無效的 UTF-8 序列替換為
    /// [`U+FFFD REPLACEMENT CHARACTER`][U+FFFD]，並回傳
    /// 包含結果的 <code>[Cow]::[Owned]\([String])</code>。
    ///
    /// [str]: prim@str "str"
    /// [Borrowed]: Cow::Borrowed
    /// [Owned]: Cow::Owned
    /// [U+FFFD]: core::char::REPLACEMENT_CHARACTER "std::char::REPLACEMENT_CHARACTER"
    ///
    /// # 範例
    ///
    /// 在包含有效 UTF-8 的 `CStr` 上呼叫 `to_string_lossy`。字串字面值前的
    /// `c` 表示這是一個 `CStr`。
    ///
    /// ```
    /// use std::borrow::Cow;
    ///
    /// assert_eq!(c"Hello World".to_string_lossy(), Cow::Borrowed("Hello World"));
    /// ```
    ///
    /// 在包含無效 UTF-8 的 `CStr` 上呼叫 `to_string_lossy`：
    ///
    /// ```
    /// use std::borrow::Cow;
    ///
    /// assert_eq!(
    ///     c"Hello \xF0\x90\x80World".to_string_lossy(),
    ///     Cow::Owned(String::from("Hello \u{FFFD}World")) as Cow<'_, str>
    /// );
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[stable(feature = "cstr_to_str", since = "1.4.0")]
    pub fn to_string_lossy(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(self.to_bytes())
    }

    /// 將 <code>[Box]<[CStr]></code> 轉換為 [`CString`]，不複製也不配置記憶體。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::{CStr, CString};
    ///
    /// let boxed: Box<CStr> = Box::from(c"foo");
    /// let c_string: CString = c"foo".to_owned();
    ///
    /// assert_eq!(boxed.into_c_string(), c_string);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "into_boxed_c_str", since = "1.20.0")]
    pub fn into_c_string(self: Box<Self>) -> CString {
        CString::from(self)
    }
}

#[stable(feature = "c_string_eq_c_str", since = "1.90.0")]
impl PartialEq<CString> for CStr {
    #[inline]
    fn eq(&self, other: &CString) -> bool {
        *self == **other
    }

    #[inline]
    fn ne(&self, other: &CString) -> bool {
        *self != **other
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "c_string_eq_c_str", since = "1.90.0")]
impl PartialEq<Cow<'_, Self>> for CStr {
    #[inline]
    fn eq(&self, other: &Cow<'_, Self>) -> bool {
        *self == **other
    }

    #[inline]
    fn ne(&self, other: &Cow<'_, Self>) -> bool {
        *self != **other
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "c_string_eq_c_str", since = "1.90.0")]
impl PartialEq<CStr> for Cow<'_, CStr> {
    #[inline]
    fn eq(&self, other: &CStr) -> bool {
        **self == *other
    }

    #[inline]
    fn ne(&self, other: &CStr) -> bool {
        **self != *other
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "c_string_eq_c_str", since = "1.90.0")]
impl PartialEq<&CStr> for Cow<'_, CStr> {
    #[inline]
    fn eq(&self, other: &&CStr) -> bool {
        **self == **other
    }

    #[inline]
    fn ne(&self, other: &&CStr) -> bool {
        **self != **other
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "c_string_eq_c_str", since = "1.90.0")]
impl PartialEq<CString> for Cow<'_, CStr> {
    #[inline]
    fn eq(&self, other: &CString) -> bool {
        **self == **other
    }

    #[inline]
    fn ne(&self, other: &CString) -> bool {
        **self != **other
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl core::error::Error for NulError {}

#[stable(feature = "cstring_from_vec_with_nul", since = "1.58.0")]
impl core::error::Error for FromVecWithNulError {}

#[stable(feature = "cstring_into", since = "1.7.0")]
impl core::error::Error for IntoStringError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.error)
    }
}
