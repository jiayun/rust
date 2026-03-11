//! # 對 Windows API 函式的安全（更安全）封裝。
//!
//! 此模組包含對 Windows API 函式的相當薄的封裝，旨在集中安全性而非將 unsafe 區塊
//! 分散在高層級程式碼中。這使得審計 FFI 安全性更加容易。
//!
//! 並非所有函式都能在沒有更多上下文的情況下完全安全，但在這種情況下，我們仍應盡力
//! 減少呼叫者的安全性負擔。
//!
//! ## 封裝準則
//!
//! 此處的項目命名應與原始 Windows API 名稱相似，但遵循 Rust 的大小寫慣例。
//! 例如函式名稱為 lower_snake_case。這樣做的目的是讓 Windows C/C++ 程式設計師
//! 能夠輕鬆識別被封裝的底層函式，同時在 Rust 程式碼中看起來不會格格不入。
//!
//! 每個 `unsafe` 區塊都必須有相關的 SAFETY 註解，即使它是顯而易見的安全
//! （例如，參見 `get_last_error`）。公開的 unsafe 函式必須說明呼叫者需要做什麼
//! 才能安全地呼叫它們。
//!
//! 避免未經檢查的 `as` 型別轉換。對於整數，要麼斷言整數在範圍內，要麼改用
//! `try_into`。對於指標，盡可能使用 `ptr.cast::<Type>()`。
//!
//! 此模組只能依賴 core 而非 std 型別，因為最終目標是讓 std 依賴 sys 而非相反。
//! 然而，目前可能需要一些黏合程式碼，這類程式碼應放在 sys/pal/windows/mod.rs 中
//! 而非此處。參見 `IoResult` 作為範例。

use core::ffi::c_void;
use core::marker::PhantomData;

use super::c;

/// 從 str 建立以 null 結尾的 UTF-16 字串。
pub macro wide_str($str:literal) {{
    const _: () = {
        if core::slice::memchr::memchr(0, $str.as_bytes()).is_some() {
            panic!("null terminated strings cannot contain interior nulls");
        }
    };
    crate::sys::pal::windows::api::utf16!(concat!($str, '\0'))
}}

/// 從 str 建立不含 null 結尾的 UTF-16 字串。
pub macro utf16($str:expr) {{
    const UTF8: &str = $str;
    const UTF16_LEN: usize = crate::sys::pal::windows::api::utf16_len(UTF8);
    const UTF16: [u16; UTF16_LEN] = crate::sys::pal::windows::api::to_utf16(UTF8);
    &UTF16
}}

#[cfg(test)]
mod tests;

/// 取得 UTF-8 字串的 UTF-16 長度，供 wide_str 巨集使用。
pub const fn utf16_len(s: &str) -> usize {
    let s = s.as_bytes();
    let mut i = 0;
    let mut len = 0;
    while i < s.len() {
        // the length of a UTF-8 encoded code-point is given by the number of
        // leading ones, except in the case of ASCII.
        let utf8_len = match s[i].leading_ones() {
            0 => 1,
            n => n as usize,
        };
        i += utf8_len;
        // Note that UTF-16 surrogates (U+D800 to U+DFFF) are not encodable as UTF-8,
        // so (unlike with WTF-8) we don't have to worry about how they'll get re-encoded.
        len += if utf8_len < 4 { 1 } else { 2 };
    }
    len
}

/// 常數轉換 UTF-8 為 UTF-16，供 wide_str 巨集使用。
///
/// 注意，這是為在常數上下文中使用而設計的，因此未做最佳化。
pub const fn to_utf16<const UTF16_LEN: usize>(s: &str) -> [u16; UTF16_LEN] {
    let mut output = [0_u16; UTF16_LEN];
    let mut pos = 0;
    let s = s.as_bytes();
    let mut i = 0;
    while i < s.len() {
        match s[i].leading_ones() {
            // Decode UTF-8 based on its length.
            // See https://en.wikipedia.org/wiki/UTF-8
            0 => {
                // ASCII is the same in both encodings
                output[pos] = s[i] as u16;
                i += 1;
                pos += 1;
            }
            2 => {
                // Bits: 110xxxxx 10xxxxxx
                output[pos] = ((s[i] as u16 & 0b11111) << 6) | (s[i + 1] as u16 & 0b111111);
                i += 2;
                pos += 1;
            }
            3 => {
                // Bits: 1110xxxx 10xxxxxx 10xxxxxx
                output[pos] = ((s[i] as u16 & 0b1111) << 12)
                    | ((s[i + 1] as u16 & 0b111111) << 6)
                    | (s[i + 2] as u16 & 0b111111);
                i += 3;
                pos += 1;
            }
            4 => {
                // Bits: 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx
                let mut c = ((s[i] as u32 & 0b111) << 18)
                    | ((s[i + 1] as u32 & 0b111111) << 12)
                    | ((s[i + 2] as u32 & 0b111111) << 6)
                    | (s[i + 3] as u32 & 0b111111);
                // re-encode as UTF-16 (see https://en.wikipedia.org/wiki/UTF-16)
                // - Subtract 0x10000 from the code point
                // - For the high surrogate, shift right by 10 then add 0xD800
                // - For the low surrogate, take the low 10 bits then add 0xDC00
                c -= 0x10000;
                output[pos] = ((c >> 10) + 0xD800) as u16;
                output[pos + 1] = ((c & 0b1111111111) + 0xDC00) as u16;
                i += 4;
                pos += 2;
            }
            // valid UTF-8 cannot have any other values
            _ => unreachable!(),
        }
    }
    output
}

/// 取得 `T` 的大小（以 u32 表示）的輔助方法。
/// 若大小溢出則在編譯時報錯。
///
/// 雖然大於 u32::MAX 的型別不太可能存在，但因為 bug 可能發生。
/// 此函式的一個主要動機是避免頻繁使用 `as` 型別轉換的誘惑。這有風險，因為它們太強大了。
/// 例如，以下程式碼今天會編譯通過：
///
/// `size_of::<u64> as u32`
///
/// 注意 `size_of` 從未被實際呼叫，而是將一個函式指標轉換為 `u32`。Clippy 會對此發出
/// 警告，但遺憾的是它不在標準函式庫上執行。
const fn win32_size_of<T: Sized>() -> u32 {
    // Const assert that the size does not exceed u32::MAX.
    // Uses a trait to workaround restriction on using generic types in inner items.
    trait Win32SizeOf: Sized {
        const WIN32_SIZE_OF: u32 = {
            let size = size_of::<Self>();
            assert!(size <= u32::MAX as usize);
            size as u32
        };
    }
    impl<T: Sized> Win32SizeOf for T {}

    T::WIN32_SIZE_OF
}

/// `SetFileInformationByHandle` 函式透過讓使用者指定型別（類別）、指向資料的指標及其大小
/// 來接受泛型參數。此 trait 允許將這些資訊附加到 Rust 型別上，以便能夠安全地呼叫
/// [`set_file_information_by_handle`]。
///
/// 此 trait 的設計支援可變大小的型別。但目前 Rust 的 std 只使用固定大小的結構。
///
/// # 安全性
///
/// * `as_ptr` 必須回傳指向可讀取至 `size` 位元組的記憶體的指標。
/// * `CLASS` 必須準確反映 `as_ptr` 所指向的型別。例如，
/// `FILE_BASIC_INFO` 結構具有類別 `FileBasicInfo`。
pub unsafe trait SetFileInformation {
    /// 要設定的資訊型別。
    const CLASS: i32;
    /// 指向要設定的檔案資訊的指標。
    fn as_ptr(&self) -> *const c_void;
    /// `as_ptr` 所指向的型別的大小。
    fn size(&self) -> u32;
}
/// 為靜態大小型別實作 `SetFileInformation` 的輔助 trait。
unsafe trait SizedSetFileInformation: Sized {
    const CLASS: i32;
}
unsafe impl<T: SizedSetFileInformation> SetFileInformation for T {
    const CLASS: i32 = T::CLASS;
    fn as_ptr(&self) -> *const c_void {
        (&raw const *self).cast::<c_void>()
    }
    fn size(&self) -> u32 {
        win32_size_of::<Self>()
    }
}

// SAFETY: FILE_BASIC_INFO, FILE_END_OF_FILE_INFO, FILE_ALLOCATION_INFO,
// FILE_DISPOSITION_INFO, FILE_DISPOSITION_INFO_EX and FILE_IO_PRIORITY_HINT_INFO
// are all plain `repr(C)` structs that only contain primitive types.
// The given information classes correctly match with the struct.
unsafe impl SizedSetFileInformation for c::FILE_BASIC_INFO {
    const CLASS: i32 = c::FileBasicInfo;
}
unsafe impl SizedSetFileInformation for c::FILE_END_OF_FILE_INFO {
    const CLASS: i32 = c::FileEndOfFileInfo;
}
unsafe impl SizedSetFileInformation for c::FILE_ALLOCATION_INFO {
    const CLASS: i32 = c::FileAllocationInfo;
}
unsafe impl SizedSetFileInformation for c::FILE_DISPOSITION_INFO {
    const CLASS: i32 = c::FileDispositionInfo;
}
unsafe impl SizedSetFileInformation for c::FILE_DISPOSITION_INFO_EX {
    const CLASS: i32 = c::FileDispositionInfoEx;
}
unsafe impl SizedSetFileInformation for c::FILE_IO_PRIORITY_HINT_INFO {
    const CLASS: i32 = c::FileIoPriorityHintInfo;
}

#[inline]
pub fn set_file_information_by_handle<T: SetFileInformation>(
    handle: c::HANDLE,
    info: &T,
) -> Result<(), WinError> {
    unsafe fn set_info(
        handle: c::HANDLE,
        class: i32,
        info: *const c_void,
        size: u32,
    ) -> Result<(), WinError> {
        unsafe {
            let result = c::SetFileInformationByHandle(handle, class, info, size);
            (result != 0).then_some(()).ok_or_else(get_last_error)
        }
    }
    // SAFETY: The `SetFileInformation` trait ensures that this is safe.
    unsafe { set_info(handle, T::CLASS, info.as_ptr(), info.size()) }
}

/// 取得最後一個函式的錯誤。
/// 必須在設定錯誤的函式之後立即呼叫此函式，以避免另一個函式覆蓋它的風險。
pub fn get_last_error() -> WinError {
    // SAFETY: This just returns a thread-local u32 and has no other effects.
    unsafe { WinError { code: c::GetLastError() } }
}

/// [`get_last_error`] 回傳的錯誤碼。
///
/// 這通常是 16 位元的 Win32 錯誤碼，但也可能是 32 位元的 HRESULT 或 NTSTATUS。
/// 請查看所呼叫的 Windows API 函式的文件以了解預期的錯誤。
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct WinError {
    pub code: u32,
}
impl WinError {
    pub const fn new(code: u32) -> Self {
        Self { code }
    }
}

// Error code constants.
// The constant names should be the same as the winapi constants except for the leading `ERROR_`.
// Due to the sheer number of codes, error codes should only be added here on an as-needed basis.
// However, they should never be removed as the assumption is they may be useful again in the future.
#[allow(unused)]
impl WinError {
    /// 成功不是錯誤。
    /// 某些 Windows API 確實使用此值來區分零回傳和錯誤回傳，
    /// 但我們永遠不應將此作為錯誤回傳給使用者。
    pub const SUCCESS: Self = Self::new(c::ERROR_SUCCESS);
    // tidy-alphabetical-start
    pub const ACCESS_DENIED: Self = Self::new(c::ERROR_ACCESS_DENIED);
    pub const ALREADY_EXISTS: Self = Self::new(c::ERROR_ALREADY_EXISTS);
    pub const BAD_NETPATH: Self = Self::new(c::ERROR_BAD_NETPATH);
    pub const BAD_NET_NAME: Self = Self::new(c::ERROR_BAD_NET_NAME);
    pub const CANT_ACCESS_FILE: Self = Self::new(c::ERROR_CANT_ACCESS_FILE);
    pub const DELETE_PENDING: Self = Self::new(c::ERROR_DELETE_PENDING);
    pub const DIRECTORY: Self = Self::new(c::ERROR_DIRECTORY);
    pub const DIR_NOT_EMPTY: Self = Self::new(c::ERROR_DIR_NOT_EMPTY);
    pub const FILE_NOT_FOUND: Self = Self::new(c::ERROR_FILE_NOT_FOUND);
    pub const INSUFFICIENT_BUFFER: Self = Self::new(c::ERROR_INSUFFICIENT_BUFFER);
    pub const INVALID_FUNCTION: Self = Self::new(c::ERROR_INVALID_FUNCTION);
    pub const INVALID_HANDLE: Self = Self::new(c::ERROR_INVALID_HANDLE);
    pub const INVALID_PARAMETER: Self = Self::new(c::ERROR_INVALID_PARAMETER);
    pub const NOT_FOUND: Self = Self::new(c::ERROR_NOT_FOUND);
    pub const NOT_SUPPORTED: Self = Self::new(c::ERROR_NOT_SUPPORTED);
    pub const NO_MORE_FILES: Self = Self::new(c::ERROR_NO_MORE_FILES);
    pub const OPERATION_ABORTED: Self = Self::new(c::ERROR_OPERATION_ABORTED);
    pub const PATH_NOT_FOUND: Self = Self::new(c::ERROR_PATH_NOT_FOUND);
    pub const SHARING_VIOLATION: Self = Self::new(c::ERROR_SHARING_VIOLATION);
    pub const TIMEOUT: Self = Self::new(c::ERROR_TIMEOUT);
    // tidy-alphabetical-end
}

/// 對 UNICODE_STRING 的封裝，等同於 `&[u16]`。
///
/// 建議使用 `unicode_str!` 巨集，因為它包含對 #143078 的緩解措施。
///
/// 如果底層 UNICODE_STRING 的 MaximumLength 欄位大於 Length 欄位，
/// 則可以透過直接檢查字串後的 u16 來測試字串是否以 null 結尾。
/// 否則不能依賴 null 結尾。
#[derive(Copy, Clone)]
pub struct UnicodeStrRef<'a> {
    s: c::UNICODE_STRING,
    lifetime: PhantomData<&'a [u16]>,
}

static EMPTY_STRING_NULL_TERMINATED: &[u16] = &[0];

impl UnicodeStrRef<'_> {
    const fn new(slice: &[u16], is_null_terminated: bool) -> Self {
        let (len, max_len, ptr) = if slice.is_empty() {
            (0, 2, EMPTY_STRING_NULL_TERMINATED.as_ptr().cast_mut())
        } else {
            let len = slice.len() - (is_null_terminated as usize);
            (len * 2, size_of_val(slice), slice.as_ptr().cast_mut())
        };
        Self {
            s: c::UNICODE_STRING { Length: len as _, MaximumLength: max_len as _, Buffer: ptr },
            lifetime: PhantomData,
        }
    }

    pub const fn from_slice_with_nul(slice: &[u16]) -> Self {
        if !slice.is_empty() {
            debug_assert!(slice[slice.len() - 1] == 0);
        }
        Self::new(slice, true)
    }

    pub const fn from_slice(slice: &[u16]) -> Self {
        Self::new(slice, false)
    }

    /// 回傳指向底層 UNICODE_STRING 的指標
    pub const fn as_ptr(&self) -> *const c::UNICODE_STRING {
        &self.s
    }
}

/// 從字串字面值或 u16 陣列建立 UnicodeStringRef。
///
/// 為了緩解 #143078，使用字串字面值時，建立的 UNICODE_STRING 將以 null 結尾。
/// UNICODE_STRING 的 MaximumLength 欄位將設定為大於 Length 欄位，以表示可能存在 null。
///
/// 若使用 u16 陣列，陣列將按原樣使用，無法保證字串以 null 結尾。
/// 這通常應用於來自作業系統的字串。
///
/// **注意：** 我們缺少 UNICODE_STRING 建構器型別，因為目前沒有使用它的需求。
/// 如果需要動態建立 UNICODE_STRING，建構器應嘗試確保字串末尾後有一個 null。
pub macro unicode_str {
    ($str:literal) => {const {
        crate::sys::pal::windows::api::UnicodeStrRef::from_slice_with_nul(
            crate::sys::pal::windows::api::wide_str!($str),
        )
    }},
    ($array:expr) => {
        crate::sys::pal::windows::api::UnicodeStrRef::from_slice(
            $array,
        )
    }
}
