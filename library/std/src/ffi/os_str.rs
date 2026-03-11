//! [`OsStr`] 和 [`OsString`] 型別及相關工具程式。

#[cfg(test)]
mod tests;

use core::clone::CloneToUninit;

use crate::borrow::{Borrow, Cow};
use crate::collections::TryReserveError;
use crate::hash::{Hash, Hasher};
use crate::ops::{self, Range};
use crate::rc::Rc;
use crate::str::FromStr;
use crate::sync::Arc;
use crate::sys::os_str::{Buf, Slice};
use crate::sys::{AsInner, FromInner, IntoInner};
use crate::{cmp, fmt, slice};

/// 一種可以表示擁有所有權、可變的平台原生字串的型別，
/// 但可以與 Rust 字串進行低成本的相互轉換。
///
/// 此型別存在的必要性源於以下事實：
///
/// * 在 Unix 系統上，字串通常是非零位元組的任意序列，
///   在許多情況下被解讀為 UTF-8。
///
/// * 在 Windows 上，字串通常是非零 16 位元值的任意序列，
///   在有效時被解讀為 UTF-16。
///
/// * 在 Rust 中，字串一律為有效的 UTF-8，其中可能包含零值位元組。
///
/// `OsString` 和 [`OsStr`] 透過同時表示 Rust 和平台原生字串值來
/// 橋接這一差距，尤其是允許在可能的情況下以零成本將 Rust 字串
/// 轉換為「OS」字串。由此帶來的結果是 `OsString` 的實例
/// *不*以 `NUL` 終止；若要傳遞給如 Unix 系統呼叫，
/// 你應該建立一個 [`CStr`]。
///
/// `OsString` 之於 <code>&[OsStr]</code>，就如同 [`String`] 之於 <code>&[str]</code>：
/// 每對中前者是擁有所有權的字串；後者是借用的
/// 參照。
///
/// 注意，`OsString` 和 [`OsStr`] 在內部不一定以平台原生的形式儲存字串；
/// 在 Unix 上，字串以 8 位元值序列儲存；在 Windows 上，
/// 如前所述字串以 16 位元值為基礎，但實際上也是以 8 位元值序列儲存，
/// 並以較不嚴格的 UTF-8 變體編碼。在處理容量和長度值時，
/// 了解這一點很有幫助。
///
/// # `OsString` 的容量
///
/// 對於由有效 Unicode 建立的 OS 字串，容量單位為 UTF-8 位元組；
/// 對於其他內容，則使用未指定編碼的位元組作為單位。在特定目標上，
/// 所有 `OsString` 和 `OsStr` 值使用相同的容量單位，因此下列程式碼可以正常運作：
/// ```
/// use std::ffi::{OsStr, OsString};
///
/// fn concat_os_strings(a: &OsStr, b: &OsStr) -> OsString {
///     let mut ret = OsString::with_capacity(a.len() + b.len()); // This will allocate
///     ret.push(a); // This will not allocate further
///     ret.push(b); // This will not allocate further
///     ret
/// }
/// ```
///
/// # 建立 `OsString`
///
/// **從 Rust 字串：** `OsString` 實作了
/// <code>[From]<[String]></code>，因此你可以使用 <code>my_string.[into]\()</code>
/// 從普通 Rust 字串建立 `OsString`。
///
/// **從切片：** 就像你可以從空的 Rust
/// [`String`] 開始，然後用 [`String::push_str`] 將 <code>&[str]</code>
/// 子字串切片推入其中，你也可以使用
/// [`OsString::new`] 方法建立空的 `OsString`，然後使用
/// [`OsString::push`] 方法將字串切片推入其中。
///
/// # 提取整個 OS 字串的借用參照
///
/// 你可以使用 [`OsString::as_os_str`] 方法從
/// `OsString` 取得 <code>&[OsStr]</code>；這實際上是對
/// 整個字串的借用參照。
///
/// # 轉換
///
/// 關於 `OsString` 為[轉換][conversions]（從/到原生表示形式）所實作的 trait 討論，
/// 請參閱[模組頂層關於轉換的說明文件][conversions]。
///
/// [`CStr`]: crate::ffi::CStr
/// [conversions]: super#conversions
/// [into]: Into::into
#[cfg_attr(not(test), rustc_diagnostic_item = "OsString")]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct OsString {
    inner: Buf,
}

/// 允許 `std` 內部的擴充 trait。
#[unstable(feature = "sealed", issue = "none")]
impl crate::sealed::Sealed for OsString {}

/// OS 字串的借用參照（詳見 [`OsString`]）。
///
/// 此型別表示以作業系統偏好的表示形式呈現的字串借用參照。
///
/// `&OsStr` 之於 [`OsString`]，就如同 <code>&[str]</code> 之於 [`String`]：
/// 每對中前者是借用參照；後者是擁有所有權的字串。
///
/// 關於 `OsStr` 為[轉換][conversions]（從/到原生表示形式）所實作的 trait 討論，
/// 請參閱[模組頂層關於轉換的說明文件][conversions]。
///
/// [conversions]: super#conversions
#[cfg_attr(not(test), rustc_diagnostic_item = "OsStr")]
#[stable(feature = "rust1", since = "1.0.0")]
// `OsStr::from_inner` and `impl CloneToUninit for OsStr` current implementation relies
// on `OsStr` being layout-compatible with `Slice`.
// However, `OsStr` layout is considered an implementation detail and must not be relied upon.
#[repr(transparent)]
pub struct OsStr {
    inner: Slice,
}

/// 允許 `std` 內部的擴充 trait。
#[unstable(feature = "sealed", issue = "none")]
impl crate::sealed::Sealed for OsStr {}

impl OsString {
    /// 建立一個新的空 `OsString`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let os_string = OsString::new();
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    #[inline]
    #[rustc_const_stable(feature = "const_pathbuf_osstring_new", since = "1.91.0")]
    pub const fn new() -> OsString {
        OsString { inner: Buf::from_string(String::new()) }
    }

    /// 將位元組轉換為 `OsString`，而不檢查位元組是否包含
    /// 有效的 [`OsStr`] 編碼資料。
    ///
    /// 位元組編碼是未指定的、平台相關的、自同步的 UTF-8 超集。
    /// 由於是 UTF-8 的自同步超集，此編碼同時也是 7 位元
    /// ASCII 的超集。
    ///
    /// 關於安全的跨平台[轉換][conversions]（從/到原生表示形式），
    /// 請參閱[模組頂層關於轉換的說明文件][conversions]。
    ///
    /// # 安全性
    ///
    /// 由於編碼未指定，呼叫者必須傳入源自以下混合內容的位元組：
    /// 經過驗證的 UTF-8，以及在相同 Rust 版本中針對相同目標平台建構時
    /// 來自 [`OsStr::as_encoded_bytes`] 的位元組。例如，從透過網路傳送
    /// 或儲存在檔案中的位元組重建 `OsString`，很可能會違反這些安全規則。
    ///
    /// 由於編碼是自同步的，來自 [`OsStr::as_encoded_bytes`] 的位元組可以
    /// 在任何有效的非空 UTF-8 子字串之前或之後立即分割。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    ///
    /// let os_str = OsStr::new("Mary had a little lamb");
    /// let bytes = os_str.as_encoded_bytes();
    /// let words = bytes.split(|b| *b == b' ');
    /// let words: Vec<&OsStr> = words.map(|word| {
    ///     // SAFETY:
    ///     // - Each `word` only contains content that originated from `OsStr::as_encoded_bytes`
    ///     // - Only split with ASCII whitespace which is a non-empty UTF-8 substring
    ///     unsafe { OsStr::from_encoded_bytes_unchecked(word) }
    /// }).collect();
    /// ```
    ///
    /// [conversions]: super#conversions
    #[inline]
    #[stable(feature = "os_str_bytes", since = "1.74.0")]
    pub unsafe fn from_encoded_bytes_unchecked(bytes: Vec<u8>) -> Self {
        OsString { inner: unsafe { Buf::from_encoded_bytes_unchecked(bytes) } }
    }

    /// 轉換為 [`OsStr`] 切片。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::{OsString, OsStr};
    ///
    /// let os_string = OsString::from("foo");
    /// let os_str = OsStr::new("foo");
    /// assert_eq!(os_string.as_os_str(), os_str);
    /// ```
    #[cfg_attr(not(test), rustc_diagnostic_item = "os_string_as_os_str")]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    #[inline]
    pub fn as_os_str(&self) -> &OsStr {
        self
    }

    /// 將 `OsString` 轉換為位元組向量。若要將位元組向量轉換回
    /// `OsString`，請使用 [`OsString::from_encoded_bytes_unchecked`] 函式。
    ///
    /// 位元組編碼是未指定的、平台相關的、自同步的 UTF-8 超集。
    /// 由於是 UTF-8 的自同步超集，此編碼同時也是 7 位元
    /// ASCII 的超集。
    ///
    /// 注意：由於編碼未指定，任何不是有效 UTF-8 的位元組子切片都應
    /// 視為不透明的，且只能在相同 Rust 版本針對相同目標平台建構時進行比較。
    /// 例如，透過網路傳送這些位元組或將其儲存到檔案中，
    /// 很可能導致不相容的資料。更多編碼細節請參閱 [`OsString`]，
    /// 平台相關的指定轉換請參閱 [`std::ffi`]。
    ///
    /// [`std::ffi`]: crate::ffi
    #[inline]
    #[stable(feature = "os_str_bytes", since = "1.74.0")]
    pub fn into_encoded_bytes(self) -> Vec<u8> {
        self.inner.into_encoded_bytes()
    }

    /// 若 `OsString` 包含有效的 Unicode 資料，則將其轉換為 [`String`]。
    ///
    /// 若失敗，原始 `OsString` 的所有權將被回傳。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let os_string = OsString::from("foo");
    /// let string = os_string.into_string();
    /// assert_eq!(string, Ok(String::from("foo")));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn into_string(self) -> Result<String, OsString> {
        self.inner.into_string().map_err(|buf| OsString { inner: buf })
    }

    /// 以給定的 <code>&[OsStr]</code> 切片擴充字串。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut os_string = OsString::from("foo");
    /// os_string.push("bar");
    /// assert_eq!(&os_string, "foobar");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    #[rustc_confusables("append", "put")]
    pub fn push<T: AsRef<OsStr>>(&mut self, s: T) {
        trait SpecPushTo {
            fn spec_push_to(&self, buf: &mut OsString);
        }

        impl<T: AsRef<OsStr>> SpecPushTo for T {
            #[inline]
            default fn spec_push_to(&self, buf: &mut OsString) {
                buf.inner.push_slice(&self.as_ref().inner);
            }
        }

        // Use a more efficient implementation when the string is UTF-8.
        macro spec_str($T:ty) {
            impl SpecPushTo for $T {
                #[inline]
                fn spec_push_to(&self, buf: &mut OsString) {
                    buf.inner.push_str(self);
                }
            }
        }
        spec_str!(str);
        spec_str!(String);

        s.spec_push_to(self)
    }

    /// 建立一個至少具有給定容量的新 `OsString`。
    ///
    /// 字串將能夠容納至少 `capacity` 個長度單位的其他
    /// OS 字串而不需要重新配置記憶體。此方法允許配置超過 `capacity` 的
    /// 單位數。若 `capacity` 為 0，字串將不會配置記憶體。
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut os_string = OsString::with_capacity(10);
    /// let capacity = os_string.capacity();
    ///
    /// // This push is done without reallocating
    /// os_string.push("foo");
    ///
    /// assert_eq!(capacity, os_string.capacity());
    /// ```
    #[stable(feature = "osstring_simple_functions", since = "1.9.0")]
    #[must_use]
    #[inline]
    pub fn with_capacity(capacity: usize) -> OsString {
        OsString { inner: Buf::with_capacity(capacity) }
    }

    /// 將 `OsString` 截斷為零長度。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut os_string = OsString::from("foo");
    /// assert_eq!(&os_string, "foo");
    ///
    /// os_string.clear();
    /// assert_eq!(&os_string, "");
    /// ```
    #[stable(feature = "osstring_simple_functions", since = "1.9.0")]
    #[inline]
    pub fn clear(&mut self) {
        self.inner.clear()
    }

    /// 回傳此 `OsString` 不需重新配置記憶體所能容納的容量。
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let os_string = OsString::with_capacity(10);
    /// assert!(os_string.capacity() >= 10);
    /// ```
    #[stable(feature = "osstring_simple_functions", since = "1.9.0")]
    #[must_use]
    #[inline]
    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }

    /// 為給定的 `OsString` 預留至少 `additional` 個額外容量。
    /// 若容量已足夠則不執行任何操作。
    ///
    /// 集合可能會預留更多空間以推測性地避免頻繁的重新配置。
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut s = OsString::new();
    /// s.reserve(10);
    /// assert!(s.capacity() >= 10);
    /// ```
    #[stable(feature = "osstring_simple_functions", since = "1.9.0")]
    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        self.inner.reserve(additional)
    }

    /// 嘗試為給定的 `OsString` 預留至少 `additional` 個額外的長度單位。
    /// 字串可能會預留更多空間以推測性地避免頻繁的重新配置。
    /// 呼叫 `try_reserve` 後，若回傳 `Ok(())`，容量將
    /// 大於或等於 `self.len() + additional`。
    /// 若容量已足夠則不執行任何操作。即使發生錯誤，此方法也會保留內容。
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 錯誤
    ///
    /// 若容量溢位或配置器回報失敗，則回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::{OsStr, OsString};
    /// use std::collections::TryReserveError;
    ///
    /// fn process_data(data: &str) -> Result<OsString, TryReserveError> {
    ///     let mut s = OsString::new();
    ///
    ///     // Pre-reserve the memory, exiting if we can't
    ///     s.try_reserve(OsStr::new(data).len())?;
    ///
    ///     // Now we know this can't OOM in the middle of our complex work
    ///     s.push(data);
    ///
    ///     Ok(s)
    /// }
    /// # process_data("123").expect("why is the test harness OOMing on 3 bytes?");
    /// ```
    #[stable(feature = "try_reserve_2", since = "1.63.0")]
    #[inline]
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.inner.try_reserve(additional)
    }

    /// 為給定的 `OsString` 預留至少 `additional` 個額外容量所需的最小容量。
    /// 若容量已足夠則不執行任何操作。
    ///
    /// 注意，配置器可能給予集合比所要求更多的空間。因此，
    /// 容量不一定是精確的最小值。若預期有後續的插入操作，
    /// 請優先使用 [`reserve`]。
    ///
    /// [`reserve`]: OsString::reserve
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut s = OsString::new();
    /// s.reserve_exact(10);
    /// assert!(s.capacity() >= 10);
    /// ```
    #[stable(feature = "osstring_simple_functions", since = "1.9.0")]
    #[inline]
    pub fn reserve_exact(&mut self, additional: usize) {
        self.inner.reserve_exact(additional)
    }

    /// 嘗試為給定的 `OsString` 預留至少 `additional` 個額外長度單位所需的最小容量。
    /// 呼叫 `try_reserve_exact` 後，若回傳 `Ok(())`，容量將
    /// 大於或等於 `self.len() + additional`。
    /// 若容量已足夠則不執行任何操作。
    ///
    /// 注意，配置器可能給予 `OsString` 比所要求更多的空間，
    /// 因此容量不一定是精確的最小值。若預期有後續的插入操作，
    /// 請優先使用 [`try_reserve`]。
    ///
    /// [`try_reserve`]: OsString::try_reserve
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 錯誤
    ///
    /// 若容量溢位或配置器回報失敗，則回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::{OsStr, OsString};
    /// use std::collections::TryReserveError;
    ///
    /// fn process_data(data: &str) -> Result<OsString, TryReserveError> {
    ///     let mut s = OsString::new();
    ///
    ///     // Pre-reserve the memory, exiting if we can't
    ///     s.try_reserve_exact(OsStr::new(data).len())?;
    ///
    ///     // Now we know this can't OOM in the middle of our complex work
    ///     s.push(data);
    ///
    ///     Ok(s)
    /// }
    /// # process_data("123").expect("why is the test harness OOMing on 3 bytes?");
    /// ```
    #[stable(feature = "try_reserve_2", since = "1.63.0")]
    #[inline]
    pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.inner.try_reserve_exact(additional)
    }

    /// 將 `OsString` 的容量縮減至與其長度相符。
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut s = OsString::from("foo");
    ///
    /// s.reserve(100);
    /// assert!(s.capacity() >= 100);
    ///
    /// s.shrink_to_fit();
    /// assert_eq!(3, s.capacity());
    /// ```
    #[stable(feature = "osstring_shrink_to_fit", since = "1.19.0")]
    #[inline]
    pub fn shrink_to_fit(&mut self) {
        self.inner.shrink_to_fit()
    }

    /// 以下限值縮減 `OsString` 的容量。
    ///
    /// 容量將至少與長度和所提供的值一樣大。
    ///
    /// 若目前的容量小於下限值，此操作為無效操作（no-op）。
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut s = OsString::from("foo");
    ///
    /// s.reserve(100);
    /// assert!(s.capacity() >= 100);
    ///
    /// s.shrink_to(10);
    /// assert!(s.capacity() >= 10);
    /// s.shrink_to(0);
    /// assert!(s.capacity() >= 3);
    /// ```
    #[inline]
    #[stable(feature = "shrink_to", since = "1.56.0")]
    pub fn shrink_to(&mut self, min_capacity: usize) {
        self.inner.shrink_to(min_capacity)
    }

    /// 將此 `OsString` 轉換為 boxed [`OsStr`]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::{OsString, OsStr};
    ///
    /// let s = OsString::from("hello");
    ///
    /// let b: Box<OsStr> = s.into_boxed_os_str();
    /// ```
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "into_boxed_os_str", since = "1.20.0")]
    pub fn into_boxed_os_str(self) -> Box<OsStr> {
        let rw = Box::into_raw(self.inner.into_box()) as *mut OsStr;
        unsafe { Box::from_raw(rw) }
    }

    /// 消耗並洩漏 `OsString`，回傳對其內容的可變參照
    /// `&’a mut OsStr`。
    ///
    /// 呼叫者可以自由選擇回傳的生命週期，包括 `’static`。
    /// 實際上，此函式最適合用於程式剩餘生命週期中存活的資料，
    /// 因為 drop 回傳的參照將造成記憶體洩漏。
    ///
    /// 它不會重新配置或縮減 `OsString`，因此洩漏的配置可能包含
    /// 不屬於回傳切片的未使用容量。若你想捨棄多餘的容量，
    /// 請改為呼叫 [`into_boxed_os_str`]，然後再呼叫 [`Box::leak`]。
    /// 但請注意，縮減容量可能導致重新配置和複製。
    ///
    /// [`into_boxed_os_str`]: Self::into_boxed_os_str
    #[stable(feature = "os_string_pathbuf_leak", since = "1.89.0")]
    #[inline]
    pub fn leak<'a>(self) -> &'a mut OsStr {
        OsStr::from_inner_mut(self.inner.leak())
    }

    /// 將 `OsString` 截斷至指定長度。
    ///
    /// # Panics
    /// 若 `len` 不落在有效的 `OsStr` 邊界上
    /// （如 [`OsStr::slice_encoded_bytes`] 所述）則 panic。
    #[inline]
    #[unstable(feature = "os_string_truncate", issue = "133262")]
    pub fn truncate(&mut self, len: usize) {
        self.as_os_str().inner.check_public_boundary(len);
        // SAFETY: The length was just checked to be at a valid boundary.
        unsafe { self.inner.truncate_unchecked(len) };
    }

    /// 為 `Vec::extend_from_slice` 提供基礎支援，而不提供對 `Vec` 的完整
    /// 可變存取。
    ///
    /// # 安全性
    ///
    /// 切片必須對平台編碼有效（如
    /// [`OsStr::from_encoded_bytes_unchecked`] 所述）。
    ///
    /// 這會繞過依賴編碼的代理對接合，因此
    /// `self` 不得以前導代理半值結尾，或 `other` 不得
    /// 以後尾代理半值開頭。
    #[inline]
    pub(crate) unsafe fn extend_from_slice_unchecked(&mut self, other: &[u8]) {
        // SAFETY: Guaranteed by caller.
        unsafe { self.inner.extend_from_slice_unchecked(other) };
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl From<String> for OsString {
    /// 將 [`String`] 轉換為 [`OsString`]。
    ///
    /// 此轉換不會配置或複製記憶體。
    #[inline]
    fn from(s: String) -> OsString {
        OsString { inner: Buf::from_string(s) }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: ?Sized + AsRef<OsStr>> From<&T> for OsString {
    /// 將任何實作 <code>[AsRef]&lt;[OsStr]&gt;</code> 的值
    /// 複製到新配置的 [`OsString`] 中。
    fn from(s: &T) -> OsString {
        trait SpecToOsString {
            fn spec_to_os_string(&self) -> OsString;
        }

        impl<T: AsRef<OsStr>> SpecToOsString for T {
            #[inline]
            default fn spec_to_os_string(&self) -> OsString {
                self.as_ref().to_os_string()
            }
        }

        // Preserve the known-UTF-8 property for strings.
        macro spec_str($T:ty) {
            impl SpecToOsString for $T {
                #[inline]
                fn spec_to_os_string(&self) -> OsString {
                    OsString::from(String::from(self))
                }
            }
        }
        spec_str!(str);
        spec_str!(String);

        s.spec_to_os_string()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl ops::Index<ops::RangeFull> for OsString {
    type Output = OsStr;

    #[inline]
    fn index(&self, _index: ops::RangeFull) -> &OsStr {
        OsStr::from_inner(self.inner.as_slice())
    }
}

#[stable(feature = "mut_osstr", since = "1.44.0")]
impl ops::IndexMut<ops::RangeFull> for OsString {
    #[inline]
    fn index_mut(&mut self, _index: ops::RangeFull) -> &mut OsStr {
        OsStr::from_inner_mut(self.inner.as_mut_slice())
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl ops::Deref for OsString {
    type Target = OsStr;

    #[inline]
    fn deref(&self) -> &OsStr {
        &self[..]
    }
}

#[stable(feature = "mut_osstr", since = "1.44.0")]
impl ops::DerefMut for OsString {
    #[inline]
    fn deref_mut(&mut self) -> &mut OsStr {
        &mut self[..]
    }
}

#[stable(feature = "osstring_default", since = "1.9.0")]
impl Default for OsString {
    /// 建立一個空的 `OsString`。
    #[inline]
    fn default() -> OsString {
        OsString::new()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Clone for OsString {
    #[inline]
    fn clone(&self) -> Self {
        OsString { inner: self.inner.clone() }
    }

    /// 將 `source` 的內容複製到 `self` 中。
    ///
    /// 此方法優先於直接將 `source.clone()` 賦值給 `self`，
    /// 因為它在可能的情況下可避免重新配置記憶體。
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.inner.clone_from(&source.inner)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for OsString {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, formatter)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialEq for OsString {
    #[inline]
    fn eq(&self, other: &OsString) -> bool {
        &**self == &**other
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialEq<str> for OsString {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        &**self == other
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialEq<OsString> for str {
    #[inline]
    fn eq(&self, other: &OsString) -> bool {
        &**other == self
    }
}

#[stable(feature = "os_str_str_ref_eq", since = "1.29.0")]
impl PartialEq<&str> for OsString {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        **self == **other
    }
}

#[stable(feature = "os_str_str_ref_eq", since = "1.29.0")]
impl<'a> PartialEq<OsString> for &'a str {
    #[inline]
    fn eq(&self, other: &OsString) -> bool {
        **other == **self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Eq for OsString {}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialOrd for OsString {
    #[inline]
    fn partial_cmp(&self, other: &OsString) -> Option<cmp::Ordering> {
        (&**self).partial_cmp(&**other)
    }
    #[inline]
    fn lt(&self, other: &OsString) -> bool {
        &**self < &**other
    }
    #[inline]
    fn le(&self, other: &OsString) -> bool {
        &**self <= &**other
    }
    #[inline]
    fn gt(&self, other: &OsString) -> bool {
        &**self > &**other
    }
    #[inline]
    fn ge(&self, other: &OsString) -> bool {
        &**self >= &**other
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialOrd<str> for OsString {
    #[inline]
    fn partial_cmp(&self, other: &str) -> Option<cmp::Ordering> {
        (&**self).partial_cmp(other)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Ord for OsString {
    #[inline]
    fn cmp(&self, other: &OsString) -> cmp::Ordering {
        (&**self).cmp(&**other)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Hash for OsString {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        (&**self).hash(state)
    }
}

#[stable(feature = "os_string_fmt_write", since = "1.64.0")]
impl fmt::Write for OsString {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push(s);
        Ok(())
    }
}

impl OsStr {
    /// 強制轉換為 `OsStr` 切片。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    ///
    /// let os_str = OsStr::new("foo");
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
    pub const fn new<S: [const] AsRef<OsStr> + ?Sized>(s: &S) -> &OsStr {
        s.as_ref()
    }

    /// 將位元組切片轉換為 OS 字串切片，而不檢查字串是否包含
    /// 有效的 `OsStr` 編碼資料。
    ///
    /// 位元組編碼是未指定的、平台相關的、自同步的 UTF-8 超集。
    /// 由於是 UTF-8 的自同步超集，此編碼同時也是 7 位元
    /// ASCII 的超集。
    ///
    /// 關於安全的跨平台[轉換][conversions]（從/到原生表示形式），
    /// 請參閱[模組頂層關於轉換的說明文件][conversions]。
    ///
    /// # 安全性
    ///
    /// 由於編碼未指定，呼叫者必須傳入源自以下混合內容的位元組：
    /// 經過驗證的 UTF-8，以及在相同 Rust 版本中針對相同目標平台建構時
    /// 來自 [`OsStr::as_encoded_bytes`] 的位元組。例如，從透過網路傳送
    /// 或儲存在檔案中的位元組重建 `OsStr`，很可能會違反這些安全規則。
    ///
    /// 由於編碼是自同步的，來自 [`OsStr::as_encoded_bytes`] 的位元組可以
    /// 在任何有效的非空 UTF-8 子字串之前或之後立即分割。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    ///
    /// let os_str = OsStr::new("Mary had a little lamb");
    /// let bytes = os_str.as_encoded_bytes();
    /// let words = bytes.split(|b| *b == b' ');
    /// let words: Vec<&OsStr> = words.map(|word| {
    ///     // SAFETY:
    ///     // - Each `word` only contains content that originated from `OsStr::as_encoded_bytes`
    ///     // - Only split with ASCII whitespace which is a non-empty UTF-8 substring
    ///     unsafe { OsStr::from_encoded_bytes_unchecked(word) }
    /// }).collect();
    /// ```
    ///
    /// [conversions]: super#conversions
    #[inline]
    #[stable(feature = "os_str_bytes", since = "1.74.0")]
    pub unsafe fn from_encoded_bytes_unchecked(bytes: &[u8]) -> &Self {
        Self::from_inner(unsafe { Slice::from_encoded_bytes_unchecked(bytes) })
    }

    #[inline]
    #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
    const fn from_inner(inner: &Slice) -> &OsStr {
        // SAFETY: OsStr is just a wrapper of Slice,
        // therefore converting &Slice to &OsStr is safe.
        unsafe { &*(inner as *const Slice as *const OsStr) }
    }

    #[inline]
    #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
    const fn from_inner_mut(inner: &mut Slice) -> &mut OsStr {
        // SAFETY: OsStr is just a wrapper of Slice,
        // therefore converting &mut Slice to &mut OsStr is safe.
        // Any method that mutates OsStr must be careful not to
        // break platform-specific encoding, in particular Wtf8 on Windows.
        unsafe { &mut *(inner as *mut Slice as *mut OsStr) }
    }

    /// 若 `OsStr` 是有效的 Unicode，則產生 <code>&[str]</code> 切片。
    ///
    /// 此轉換可能需要進行 UTF-8 有效性檢查。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    ///
    /// let os_str = OsStr::new("foo");
    /// assert_eq!(os_str.to_str(), Some("foo"));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    pub fn to_str(&self) -> Option<&str> {
        self.inner.to_str().ok()
    }

    /// 將 `OsStr` 轉換為 <code>[Cow]<[str]></code>。
    ///
    /// 任何非 UTF-8 序列都會被替換為
    /// [`U+FFFD 替換字元`][U+FFFD]。
    ///
    /// [U+FFFD]: crate::char::REPLACEMENT_CHARACTER
    ///
    /// # 範例
    ///
    /// 在含有無效 Unicode 的 `OsStr` 上呼叫 `to_string_lossy`：
    ///
    /// ```
    /// // Note, due to differences in how Unix and Windows represent strings,
    /// // we are forced to complicate this example, setting up example `OsStr`s
    /// // with different source data and via different platform extensions.
    /// // Understand that in reality you could end up with such example invalid
    /// // sequences simply through collecting user command line arguments, for
    /// // example.
    ///
    /// #[cfg(unix)] {
    ///     use std::ffi::OsStr;
    ///     use std::os::unix::ffi::OsStrExt;
    ///
    ///     // Here, the values 0x66 and 0x6f correspond to 'f' and 'o'
    ///     // respectively. The value 0x80 is a lone continuation byte, invalid
    ///     // in a UTF-8 sequence.
    ///     let source = [0x66, 0x6f, 0x80, 0x6f];
    ///     let os_str = OsStr::from_bytes(&source[..]);
    ///
    ///     assert_eq!(os_str.to_string_lossy(), "fo�o");
    /// }
    /// #[cfg(windows)] {
    ///     use std::ffi::OsString;
    ///     use std::os::windows::prelude::*;
    ///
    ///     // Here the values 0x0066 and 0x006f correspond to 'f' and 'o'
    ///     // respectively. The value 0xD800 is a lone surrogate half, invalid
    ///     // in a UTF-16 sequence.
    ///     let source = [0x0066, 0x006f, 0xD800, 0x006f];
    ///     let os_string = OsString::from_wide(&source[..]);
    ///     let os_str = os_string.as_os_str();
    ///
    ///     assert_eq!(os_str.to_string_lossy(), "fo�o");
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    pub fn to_string_lossy(&self) -> Cow<'_, str> {
        self.inner.to_string_lossy()
    }

    /// 將切片複製到擁有所有權的 [`OsString`] 中。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::{OsStr, OsString};
    ///
    /// let os_str = OsStr::new("foo");
    /// let os_string = os_str.to_os_string();
    /// assert_eq!(os_string, OsString::from("foo"));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    #[cfg_attr(not(test), rustc_diagnostic_item = "os_str_to_os_string")]
    pub fn to_os_string(&self) -> OsString {
        OsString { inner: self.inner.to_owned() }
    }

    /// 檢查 `OsStr` 是否為空。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    ///
    /// let os_str = OsStr::new("");
    /// assert!(os_str.is_empty());
    ///
    /// let os_str = OsStr::new("foo");
    /// assert!(!os_str.is_empty());
    /// ```
    #[stable(feature = "osstring_simple_functions", since = "1.9.0")]
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.inner.inner.is_empty()
    }

    /// 回傳此 `OsStr` 的長度。
    ///
    /// 注意，這**不**回傳 OS 字串形式中字串的位元組數。
    ///
    /// 回傳的長度是 `OsStr` 底層儲存的長度。
    /// 如 [`OsString`] 簡介中所述，[`OsString`] 和 `OsStr`
    /// 以最適合在平台原生與 Rust 字串形式之間進行低成本相互轉換的形式
    /// 儲存字串，這可能與兩者都有顯著差異，包括儲存大小和編碼。
    ///
    /// 這個數值主要用於傳遞給其他方法，例如
    /// [`OsString::with_capacity`]，以避免重新配置記憶體。
    ///
    /// 關於編碼和容量單位的資訊，請參閱主要的 `OsString` 說明文件。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    ///
    /// let os_str = OsStr::new("");
    /// assert_eq!(os_str.len(), 0);
    ///
    /// let os_str = OsStr::new("foo");
    /// assert_eq!(os_str.len(), 3);
    /// ```
    #[stable(feature = "osstring_simple_functions", since = "1.9.0")]
    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        self.inner.inner.len()
    }

    /// 將 <code>[Box]<[OsStr]></code> 轉換為 [`OsString`]，不進行複製或配置記憶體。
    #[stable(feature = "into_boxed_os_str", since = "1.20.0")]
    #[must_use = "`self` will be dropped if the result is not used"]
    pub fn into_os_string(self: Box<Self>) -> OsString {
        let boxed = unsafe { Box::from_raw(Box::into_raw(self) as *mut Slice) };
        OsString { inner: Buf::from_box(boxed) }
    }

    /// 將 OS 字串切片轉換為位元組切片。若要將位元組切片轉換回 OS
    /// 字串切片，請使用 [`OsStr::from_encoded_bytes_unchecked`] 函式。
    ///
    /// 位元組編碼是未指定的、平台相關的、自同步的 UTF-8 超集。
    /// 由於是 UTF-8 的自同步超集，此編碼同時也是 7 位元
    /// ASCII 的超集。
    ///
    /// 注意：由於編碼未指定，任何不是有效 UTF-8 的位元組子切片都應
    /// 視為不透明的，且只能在相同 Rust 版本針對相同目標平台建構時進行比較。
    /// 例如，透過網路傳送切片或將其儲存到檔案中，
    /// 很可能導致不相容的位元組切片。更多編碼細節請參閱 [`OsString`]，
    /// 平台相關的指定轉換請參閱 [`std::ffi`]。
    ///
    /// [`std::ffi`]: crate::ffi
    #[inline]
    #[stable(feature = "os_str_bytes", since = "1.74.0")]
    pub fn as_encoded_bytes(&self) -> &[u8] {
        self.inner.as_encoded_bytes()
    }

    /// 根據對應於 [`OsStr::as_encoded_bytes`] 回傳值的範圍取得子字串。
    ///
    /// 範圍的起始和結束必須落在有效的 `OsStr` 邊界上。
    /// 有效的 `OsStr` 邊界為下列之一：
    /// - 字串的起始處
    /// - 字串的結尾處
    /// - 緊接在有效的非空 UTF-8 子字串之前
    /// - 緊接在有效的非空 UTF-8 子字串之後
    ///
    /// # Panics
    ///
    /// 若 `range` 不落在有效的 `OsStr` 邊界上或超出字串結尾，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(os_str_slice)]
    ///
    /// use std::ffi::OsStr;
    ///
    /// let os_str = OsStr::new("foo=bar");
    /// let bytes = os_str.as_encoded_bytes();
    /// if let Some(index) = bytes.iter().position(|b| *b == b'=') {
    ///     let key = os_str.slice_encoded_bytes(..index);
    ///     let value = os_str.slice_encoded_bytes(index + 1..);
    ///     assert_eq!(key, "foo");
    ///     assert_eq!(value, "bar");
    /// }
    /// ```
    #[unstable(feature = "os_str_slice", issue = "118485")]
    pub fn slice_encoded_bytes<R: ops::RangeBounds<usize>>(&self, range: R) -> &Self {
        let encoded_bytes = self.as_encoded_bytes();
        let Range { start, end } = slice::range(range, ..encoded_bytes.len());

        // `check_public_boundary` should panic if the index does not lie on an
        // `OsStr` boundary as described above. It's possible to do this in an
        // encoding-agnostic way, but details of the internal encoding might
        // permit a more efficient implementation.
        self.inner.check_public_boundary(start);
        self.inner.check_public_boundary(end);

        // SAFETY: `slice::range` ensures that `start` and `end` are valid
        let slice = unsafe { encoded_bytes.get_unchecked(start..end) };

        // SAFETY: `slice` comes from `self` and we validated the boundaries
        unsafe { Self::from_encoded_bytes_unchecked(slice) }
    }

    /// 就地將此字串轉換為等效的 ASCII 小寫形式。
    ///
    /// ASCII 字母 'A' 到 'Z' 映射為 'a' 到 'z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要回傳新的小寫值而不修改現有值，請使用
    /// [`OsStr::to_ascii_lowercase`]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut s = OsString::from("GRÜßE, JÜRGEN ❤");
    ///
    /// s.make_ascii_lowercase();
    ///
    /// assert_eq!("grÜße, jÜrgen ❤", s);
    /// ```
    #[stable(feature = "osstring_ascii", since = "1.53.0")]
    #[inline]
    pub fn make_ascii_lowercase(&mut self) {
        self.inner.make_ascii_lowercase()
    }

    /// 就地將此字串轉換為等效的 ASCII 大寫形式。
    ///
    /// ASCII 字母 'a' 到 'z' 映射為 'A' 到 'Z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要回傳新的大寫值而不修改現有值，請使用
    /// [`OsStr::to_ascii_uppercase`]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let mut s = OsString::from("Grüße, Jürgen ❤");
    ///
    /// s.make_ascii_uppercase();
    ///
    /// assert_eq!("GRüßE, JüRGEN ❤", s);
    /// ```
    #[stable(feature = "osstring_ascii", since = "1.53.0")]
    #[inline]
    pub fn make_ascii_uppercase(&mut self) {
        self.inner.make_ascii_uppercase()
    }

    /// 回傳此字串的副本，其中每個字元都映射至等效的 ASCII 小寫形式。
    ///
    /// ASCII 字母 'A' 到 'Z' 映射為 'a' 到 'z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要就地轉換為小寫，請使用 [`OsStr::make_ascii_lowercase`]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    /// let s = OsString::from("Grüße, Jürgen ❤");
    ///
    /// assert_eq!("grüße, jürgen ❤", s.to_ascii_lowercase());
    /// ```
    #[must_use = "to lowercase the value in-place, use `make_ascii_lowercase`"]
    #[stable(feature = "osstring_ascii", since = "1.53.0")]
    pub fn to_ascii_lowercase(&self) -> OsString {
        OsString::from_inner(self.inner.to_ascii_lowercase())
    }

    /// 回傳此字串的副本，其中每個字元都映射至等效的 ASCII 大寫形式。
    ///
    /// ASCII 字母 'a' 到 'z' 映射為 'A' 到 'Z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要就地轉換為大寫，請使用 [`OsStr::make_ascii_uppercase`]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    /// let s = OsString::from("Grüße, Jürgen ❤");
    ///
    /// assert_eq!("GRüßE, JüRGEN ❤", s.to_ascii_uppercase());
    /// ```
    #[must_use = "to uppercase the value in-place, use `make_ascii_uppercase`"]
    #[stable(feature = "osstring_ascii", since = "1.53.0")]
    pub fn to_ascii_uppercase(&self) -> OsString {
        OsString::from_inner(self.inner.to_ascii_uppercase())
    }

    /// 檢查此字串中所有字元是否都在 ASCII 範圍內。
    ///
    /// 空字串回傳 `true`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// let ascii = OsString::from("hello!\n");
    /// let non_ascii = OsString::from("Grüße, Jürgen ❤");
    ///
    /// assert!(ascii.is_ascii());
    /// assert!(!non_ascii.is_ascii());
    /// ```
    #[stable(feature = "osstring_ascii", since = "1.53.0")]
    #[must_use]
    #[inline]
    pub fn is_ascii(&self) -> bool {
        self.inner.is_ascii()
    }

    /// 檢查兩個字串是否為 ASCII 大小寫不敏感的匹配。
    ///
    /// 等同於 `to_ascii_lowercase(a) == to_ascii_lowercase(b)`，
    /// 但不需要配置和複製暫時值。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsString;
    ///
    /// assert!(OsString::from("Ferris").eq_ignore_ascii_case("FERRIS"));
    /// assert!(OsString::from("Ferrös").eq_ignore_ascii_case("FERRöS"));
    /// assert!(!OsString::from("Ferrös").eq_ignore_ascii_case("FERRÖS"));
    /// ```
    #[stable(feature = "osstring_ascii", since = "1.53.0")]
    pub fn eq_ignore_ascii_case<S: AsRef<OsStr>>(&self, other: S) -> bool {
        self.inner.eq_ignore_ascii_case(&other.as_ref().inner)
    }

    /// 回傳一個實作 [`Display`] 的物件，用於安全列印可能包含
    /// 非 Unicode 資料的 [`OsStr`]。根據平台的不同，這可能會執行有損
    /// 轉換。如果你想要一個能跳脫 [`OsStr`] 的實作，請改用 [`Debug`]。
    ///
    /// [`Display`]: fmt::Display
    /// [`Debug`]: fmt::Debug
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    ///
    /// let s = OsStr::new("Hello, world!");
    /// println!("{}", s.display());
    /// ```
    #[stable(feature = "os_str_display", since = "1.87.0")]
    #[must_use = "this does not display the `OsStr`; \
                  it returns an object that can be displayed"]
    #[inline]
    pub fn display(&self) -> Display<'_> {
        Display { os_str: self }
    }

    /// 以字串切片 `&OsStr` 的形式回傳相同的字串。
    ///
    /// 直接在 `&OsStr` 上使用此方法是多餘的，但它有助於將其他
    /// 字串類型解參照為字串切片，例如 `Box<OsStr>` 或 `Arc<OsStr>` 的參照。
    #[inline]
    #[unstable(feature = "str_as_str", issue = "130366")]
    pub const fn as_os_str(&self) -> &OsStr {
        self
    }
}

#[stable(feature = "box_from_os_str", since = "1.17.0")]
impl From<&OsStr> for Box<OsStr> {
    /// 將字串複製到新配置的 <code>[Box]&lt;[OsStr]&gt;</code> 中。
    #[inline]
    fn from(s: &OsStr) -> Box<OsStr> {
        Box::clone_from_ref(s)
    }
}

#[stable(feature = "box_from_mut_slice", since = "1.84.0")]
impl From<&mut OsStr> for Box<OsStr> {
    /// 將字串複製到新配置的 <code>[Box]&lt;[OsStr]&gt;</code> 中。
    #[inline]
    fn from(s: &mut OsStr) -> Box<OsStr> {
        Self::from(&*s)
    }
}

#[stable(feature = "box_from_cow", since = "1.45.0")]
impl From<Cow<'_, OsStr>> for Box<OsStr> {
    /// 將 `Cow<'a, OsStr>` 轉換為 <code>[Box]&lt;[OsStr]&gt;</code>，
    /// 若內容為借用則複製之。
    #[inline]
    fn from(cow: Cow<'_, OsStr>) -> Box<OsStr> {
        match cow {
            Cow::Borrowed(s) => Box::from(s),
            Cow::Owned(s) => Box::from(s),
        }
    }
}

#[stable(feature = "os_string_from_box", since = "1.18.0")]
impl From<Box<OsStr>> for OsString {
    /// 將 <code>[Box]<[OsStr]></code> 轉換為 [`OsString`]，不進行複製或
    /// 配置記憶體。
    #[inline]
    fn from(boxed: Box<OsStr>) -> OsString {
        boxed.into_os_string()
    }
}

#[stable(feature = "box_from_os_string", since = "1.20.0")]
impl From<OsString> for Box<OsStr> {
    /// 將 [`OsString`] 轉換為 <code>[Box]<[OsStr]></code>，不進行複製或配置記憶體。
    #[inline]
    fn from(s: OsString) -> Box<OsStr> {
        s.into_boxed_os_str()
    }
}

#[stable(feature = "more_box_slice_clone", since = "1.29.0")]
impl Clone for Box<OsStr> {
    #[inline]
    fn clone(&self) -> Self {
        self.to_os_string().into_boxed_os_str()
    }
}

#[unstable(feature = "clone_to_uninit", issue = "126799")]
unsafe impl CloneToUninit for OsStr {
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    unsafe fn clone_to_uninit(&self, dst: *mut u8) {
        // SAFETY: we're just a transparent wrapper around a platform-specific Slice
        unsafe { self.inner.clone_to_uninit(dst) }
    }
}

#[stable(feature = "shared_from_slice2", since = "1.24.0")]
impl From<OsString> for Arc<OsStr> {
    /// 將 [`OsString`] 轉換為 <code>[Arc]<[OsStr]></code>，透過將 [`OsString`]
    /// 資料移入新的 [`Arc`] 緩衝區。
    #[inline]
    fn from(s: OsString) -> Arc<OsStr> {
        let arc = s.inner.into_arc();
        unsafe { Arc::from_raw(Arc::into_raw(arc) as *const OsStr) }
    }
}

#[stable(feature = "shared_from_slice2", since = "1.24.0")]
impl From<&OsStr> for Arc<OsStr> {
    /// 將字串複製到新配置的 <code>[Arc]&lt;[OsStr]&gt;</code> 中。
    #[inline]
    fn from(s: &OsStr) -> Arc<OsStr> {
        let arc = s.inner.into_arc();
        unsafe { Arc::from_raw(Arc::into_raw(arc) as *const OsStr) }
    }
}

#[stable(feature = "shared_from_mut_slice", since = "1.84.0")]
impl From<&mut OsStr> for Arc<OsStr> {
    /// 將字串複製到新配置的 <code>[Arc]&lt;[OsStr]&gt;</code> 中。
    #[inline]
    fn from(s: &mut OsStr) -> Arc<OsStr> {
        Arc::from(&*s)
    }
}

#[stable(feature = "shared_from_slice2", since = "1.24.0")]
impl From<OsString> for Rc<OsStr> {
    /// 將 [`OsString`] 轉換為 <code>[Rc]<[OsStr]></code>，透過將 [`OsString`]
    /// 資料移入新的 [`Rc`] 緩衝區。
    #[inline]
    fn from(s: OsString) -> Rc<OsStr> {
        let rc = s.inner.into_rc();
        unsafe { Rc::from_raw(Rc::into_raw(rc) as *const OsStr) }
    }
}

#[stable(feature = "shared_from_slice2", since = "1.24.0")]
impl From<&OsStr> for Rc<OsStr> {
    /// 將字串複製到新配置的 <code>[Rc]&lt;[OsStr]&gt;</code> 中。
    #[inline]
    fn from(s: &OsStr) -> Rc<OsStr> {
        let rc = s.inner.into_rc();
        unsafe { Rc::from_raw(Rc::into_raw(rc) as *const OsStr) }
    }
}

#[stable(feature = "shared_from_mut_slice", since = "1.84.0")]
impl From<&mut OsStr> for Rc<OsStr> {
    /// 將字串複製到新配置的 <code>[Rc]&lt;[OsStr]&gt;</code> 中。
    #[inline]
    fn from(s: &mut OsStr) -> Rc<OsStr> {
        Rc::from(&*s)
    }
}

#[stable(feature = "cow_from_osstr", since = "1.28.0")]
impl<'a> From<OsString> for Cow<'a, OsStr> {
    /// 將字串移入 [`Cow::Owned`]。
    #[inline]
    fn from(s: OsString) -> Cow<'a, OsStr> {
        Cow::Owned(s)
    }
}

#[stable(feature = "cow_from_osstr", since = "1.28.0")]
impl<'a> From<&'a OsStr> for Cow<'a, OsStr> {
    /// 將字串參照轉換為 [`Cow::Borrowed`]。
    #[inline]
    fn from(s: &'a OsStr) -> Cow<'a, OsStr> {
        Cow::Borrowed(s)
    }
}

#[stable(feature = "cow_from_osstr", since = "1.28.0")]
impl<'a> From<&'a OsString> for Cow<'a, OsStr> {
    /// 將字串參照轉換為 [`Cow::Borrowed`]。
    #[inline]
    fn from(s: &'a OsString) -> Cow<'a, OsStr> {
        Cow::Borrowed(s.as_os_str())
    }
}

#[stable(feature = "osstring_from_cow_osstr", since = "1.28.0")]
impl<'a> From<Cow<'a, OsStr>> for OsString {
    /// 將 `Cow<'a, OsStr>` 轉換為 [`OsString`]，
    /// 若內容為借用則複製之。
    #[inline]
    fn from(s: Cow<'a, OsStr>) -> Self {
        s.into_owned()
    }
}

#[stable(feature = "str_tryfrom_osstr_impl", since = "1.72.0")]
impl<'a> TryFrom<&'a OsStr> for &'a str {
    type Error = crate::str::Utf8Error;

    /// 嘗試將 `&OsStr` 轉換為 `&str`。
    ///
    /// ```
    /// use std::ffi::OsStr;
    ///
    /// let os_str = OsStr::new("foo");
    /// let as_str = <&str>::try_from(os_str).unwrap();
    /// assert_eq!(as_str, "foo");
    /// ```
    fn try_from(value: &'a OsStr) -> Result<Self, Self::Error> {
        value.inner.to_str()
    }
}

#[stable(feature = "box_default_extra", since = "1.17.0")]
impl Default for Box<OsStr> {
    #[inline]
    fn default() -> Box<OsStr> {
        let rw = Box::into_raw(Slice::empty_box()) as *mut OsStr;
        unsafe { Box::from_raw(rw) }
    }
}

#[stable(feature = "osstring_default", since = "1.9.0")]
impl Default for &OsStr {
    /// 建立一個空的 `OsStr`。
    #[inline]
    fn default() -> Self {
        OsStr::new("")
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialEq for OsStr {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        self.as_encoded_bytes().eq(other.as_encoded_bytes())
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialEq<str> for OsStr {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        *self == *OsStr::new(other)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialEq<OsStr> for str {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        *other == *OsStr::new(self)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Eq for OsStr {}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialOrd for OsStr {
    #[inline]
    fn partial_cmp(&self, other: &OsStr) -> Option<cmp::Ordering> {
        self.as_encoded_bytes().partial_cmp(other.as_encoded_bytes())
    }
    #[inline]
    fn lt(&self, other: &OsStr) -> bool {
        self.as_encoded_bytes().lt(other.as_encoded_bytes())
    }
    #[inline]
    fn le(&self, other: &OsStr) -> bool {
        self.as_encoded_bytes().le(other.as_encoded_bytes())
    }
    #[inline]
    fn gt(&self, other: &OsStr) -> bool {
        self.as_encoded_bytes().gt(other.as_encoded_bytes())
    }
    #[inline]
    fn ge(&self, other: &OsStr) -> bool {
        self.as_encoded_bytes().ge(other.as_encoded_bytes())
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl PartialOrd<str> for OsStr {
    #[inline]
    fn partial_cmp(&self, other: &str) -> Option<cmp::Ordering> {
        self.partial_cmp(OsStr::new(other))
    }
}

// FIXME (#19470): cannot provide PartialOrd<OsStr> for str until we
// have more flexible coherence rules.

#[stable(feature = "rust1", since = "1.0.0")]
impl Ord for OsStr {
    #[inline]
    fn cmp(&self, other: &OsStr) -> cmp::Ordering {
        self.as_encoded_bytes().cmp(other.as_encoded_bytes())
    }
}

macro_rules! impl_cmp {
    ($lhs:ty, $rhs: ty) => {
        #[stable(feature = "cmp_os_str", since = "1.8.0")]
        impl<'a, 'b> PartialEq<$rhs> for $lhs {
            #[inline]
            fn eq(&self, other: &$rhs) -> bool {
                <OsStr as PartialEq>::eq(self, other)
            }
        }

        #[stable(feature = "cmp_os_str", since = "1.8.0")]
        impl<'a, 'b> PartialEq<$lhs> for $rhs {
            #[inline]
            fn eq(&self, other: &$lhs) -> bool {
                <OsStr as PartialEq>::eq(self, other)
            }
        }

        #[stable(feature = "cmp_os_str", since = "1.8.0")]
        impl<'a, 'b> PartialOrd<$rhs> for $lhs {
            #[inline]
            fn partial_cmp(&self, other: &$rhs) -> Option<cmp::Ordering> {
                <OsStr as PartialOrd>::partial_cmp(self, other)
            }
        }

        #[stable(feature = "cmp_os_str", since = "1.8.0")]
        impl<'a, 'b> PartialOrd<$lhs> for $rhs {
            #[inline]
            fn partial_cmp(&self, other: &$lhs) -> Option<cmp::Ordering> {
                <OsStr as PartialOrd>::partial_cmp(self, other)
            }
        }
    };
}

impl_cmp!(OsString, OsStr);
impl_cmp!(OsString, &'a OsStr);
impl_cmp!(Cow<'a, OsStr>, OsStr);
impl_cmp!(Cow<'a, OsStr>, &'b OsStr);
impl_cmp!(Cow<'a, OsStr>, OsString);

#[stable(feature = "rust1", since = "1.0.0")]
impl Hash for OsStr {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_encoded_bytes().hash(state)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for OsStr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, formatter)
    }
}

/// 用於以 [`format!`] 和 `{}` 安全列印 [`OsStr`] 的輔助結構體。
///
/// [`OsStr`] 可能包含非 Unicode 資料。此 `struct` 以緩解此問題的方式
/// 實作 [`Display`] trait。它由 [`OsStr`] 上的 [`display`](OsStr::display) 方法建立。
/// 根據平台的不同，這可能會執行有損轉換。如果你想要一個能跳脫
/// [`OsStr`] 的實作，請改用 [`Debug`]。
///
/// # 範例
///
/// ```
/// use std::ffi::OsStr;
///
/// let s = OsStr::new("Hello, world!");
/// println!("{}", s.display());
/// ```
///
/// [`Display`]: fmt::Display
/// [`format!`]: crate::format
#[stable(feature = "os_str_display", since = "1.87.0")]
pub struct Display<'a> {
    os_str: &'a OsStr,
}

#[stable(feature = "os_str_display", since = "1.87.0")]
impl fmt::Debug for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.os_str, f)
    }
}

#[stable(feature = "os_str_display", since = "1.87.0")]
impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.os_str.inner, f)
    }
}

#[unstable(feature = "slice_concat_ext", issue = "27747")]
impl<S: Borrow<OsStr>> alloc::slice::Join<&OsStr> for [S] {
    type Output = OsString;

    fn join(slice: &Self, sep: &OsStr) -> OsString {
        let Some((first, suffix)) = slice.split_first() else {
            return OsString::new();
        };
        let first_owned = first.borrow().to_owned();
        suffix.iter().fold(first_owned, |mut a, b| {
            a.push(sep);
            a.push(b.borrow());
            a
        })
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Borrow<OsStr> for OsString {
    #[inline]
    fn borrow(&self) -> &OsStr {
        &self[..]
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl ToOwned for OsStr {
    type Owned = OsString;
    #[inline]
    fn to_owned(&self) -> OsString {
        self.to_os_string()
    }
    #[inline]
    fn clone_into(&self, target: &mut OsString) {
        self.inner.clone_into(&mut target.inner)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl const AsRef<OsStr> for OsStr {
    #[inline]
    fn as_ref(&self) -> &OsStr {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl AsRef<OsStr> for OsString {
    #[inline]
    fn as_ref(&self) -> &OsStr {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl AsRef<OsStr> for str {
    #[inline]
    fn as_ref(&self) -> &OsStr {
        OsStr::from_inner(Slice::from_str(self))
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl AsRef<OsStr> for String {
    #[inline]
    fn as_ref(&self) -> &OsStr {
        (&**self).as_ref()
    }
}

impl FromInner<Buf> for OsString {
    #[inline]
    fn from_inner(buf: Buf) -> OsString {
        OsString { inner: buf }
    }
}

impl IntoInner<Buf> for OsString {
    #[inline]
    fn into_inner(self) -> Buf {
        self.inner
    }
}

impl AsInner<Slice> for OsStr {
    #[inline]
    fn as_inner(&self) -> &Slice {
        &self.inner
    }
}

#[stable(feature = "osstring_from_str", since = "1.45.0")]
impl FromStr for OsString {
    type Err = core::convert::Infallible;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(OsString::from(s))
    }
}

#[stable(feature = "osstring_extend", since = "1.52.0")]
impl Extend<OsString> for OsString {
    #[inline]
    fn extend<T: IntoIterator<Item = OsString>>(&mut self, iter: T) {
        for s in iter {
            self.push(&s);
        }
    }
}

#[stable(feature = "osstring_extend", since = "1.52.0")]
impl<'a> Extend<&'a OsStr> for OsString {
    #[inline]
    fn extend<T: IntoIterator<Item = &'a OsStr>>(&mut self, iter: T) {
        for s in iter {
            self.push(s);
        }
    }
}

#[stable(feature = "osstring_extend", since = "1.52.0")]
impl<'a> Extend<Cow<'a, OsStr>> for OsString {
    #[inline]
    fn extend<T: IntoIterator<Item = Cow<'a, OsStr>>>(&mut self, iter: T) {
        for s in iter {
            self.push(&s);
        }
    }
}

#[stable(feature = "osstring_extend", since = "1.52.0")]
impl FromIterator<OsString> for OsString {
    #[inline]
    fn from_iter<I: IntoIterator<Item = OsString>>(iter: I) -> Self {
        let mut iterator = iter.into_iter();

        // Because we're iterating over `OsString`s, we can avoid at least
        // one allocation by getting the first string from the iterator
        // and appending to it all the subsequent strings.
        match iterator.next() {
            None => OsString::new(),
            Some(mut buf) => {
                buf.extend(iterator);
                buf
            }
        }
    }
}

#[stable(feature = "osstring_extend", since = "1.52.0")]
impl<'a> FromIterator<&'a OsStr> for OsString {
    #[inline]
    fn from_iter<I: IntoIterator<Item = &'a OsStr>>(iter: I) -> Self {
        let mut buf = Self::new();
        for s in iter {
            buf.push(s);
        }
        buf
    }
}

#[stable(feature = "osstring_extend", since = "1.52.0")]
impl<'a> FromIterator<Cow<'a, OsStr>> for OsString {
    #[inline]
    fn from_iter<I: IntoIterator<Item = Cow<'a, OsStr>>>(iter: I) -> Self {
        let mut iterator = iter.into_iter();

        // Because we're iterating over `OsString`s, we can avoid at least
        // one allocation by getting the first owned string from the iterator
        // and appending to it all the subsequent strings.
        match iterator.next() {
            None => OsString::new(),
            Some(Cow::Owned(mut buf)) => {
                buf.extend(iterator);
                buf
            }
            Some(Cow::Borrowed(buf)) => {
                let mut buf = OsString::from(buf);
                buf.extend(iterator);
                buf
            }
        }
    }
}
