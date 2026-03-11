//! 與 FFI 繫結相關的工具程式。
//!
//! 此模組提供工具程式，用於處理非 Rust 介面之間的資料，
//! 例如其他程式語言以及底層作業系統。主要用於 FFI（Foreign Function
//! Interface，外部函式介面）繫結，以及需要與其他語言交換 C 風格字串
//! 的程式碼。
//!
//! # 概覽
//!
//! Rust 以 [`String`] 型別表示擁有所有權的字串，
//! 以 [`str`] 基本型別表示字串的借用切片。兩者皆採用
//! UTF-8 編碼，且字串中間可能含有 nul 位元組，
//! 亦即若你查看構成字串的位元組，其中可能有 `\0`。
//! `String` 和 `str` 都明確儲存其長度；
//! 字串結尾不像 C 語言那樣有 nul 終止字元。
//!
//! C 字串與 Rust 字串有以下差異：
//!
//! * **編碼** - Rust 字串為 UTF-8，但 C 字串可能使用
//! 其他編碼。若你使用來自 C 的字串，應明確檢查其編碼，
//! 而不能像在 Rust 中那樣直接假設它是 UTF-8。
//!
//! * **字元大小** - C 字串可能使用 `char` 或 `wchar_t` 大小的
//! 字元；請**注意** C 的 `char` 與 Rust 的不同。
//! C 標準未嚴格規定這些型別的實際大小，
//! 但為每種字元型別的字串定義了不同的 API。
//! Rust 字串一律為 UTF-8，因此不同的
//! Unicode 字元會以可變數量的位元組編碼。
//! Rust 型別 [`char`] 代表「[Unicode 純量值][Unicode scalar
//! value]」，這與「[Unicode 碼位][Unicode
//! code point]」相似但不完全相同。
//!
//! * **Nul 終止字元與隱式字串長度** - 通常，C
//! 字串以 nul 終止，亦即結尾有 `\0` 字元。
//! 字串緩衝區的長度不會被儲存，而是需要計算；
//! 若要計算字串長度，C 程式碼必須
//! 手動呼叫如 `strlen()`（用於 `char` 型字串）
//! 或 `wcslen()`（用於 `wchar_t` 型字串）的函式。
//! 這些函式回傳字串中不含 nul
//! 終止字元的字元數，因此緩衝區長度實際上是 `len+1` 個字元。
//! Rust 字串沒有 nul 終止字元；其長度一律
//! 被儲存且無需計算。在 Rust 中，
//! 存取字串長度是 *O*(1) 操作（因為長度已被儲存）；
//! 而在 C 中則是 *O*(*n*) 操作，因為必須透過掃描字串
//! 找到 nul 終止字元來計算長度。
//!
//! * **內部 nul 字元** - 當 C 字串有 nul
//! 終止字元時，通常表示字串中間不能有 nul
//! 字元——nul 字元實際上會截斷字串。
//! Rust 字串*可以*在中間有 nul 字元，因為在 Rust 中
//! nul 不必標記字串的結尾。
//!
//! # 非 Rust 字串的表示方式
//!
//! 當你需要在具有 C ABI 的語言（如 Python）之間傳遞
//! UTF-8 字串時，[`CString`] 和 [`CStr`] 非常有用。
//!
//! * **從 Rust 到 C：** [`CString`] 代表一個擁有所有權且對 C 友好的
//! 字串：它以 nul 終止，且內部沒有 nul 字元。
//! Rust 程式碼可以從普通字串建立 [`CString`]（前提是
//! 字串中間沒有 nul 字元），
//! 然後使用多種方法取得原始的 <code>\*mut [u8]</code>，
//! 再將其作為引數傳遞給使用 C 字串慣例的函式。
//!
//! * **從 C 到 Rust：** [`CStr`] 代表一個借用的 C 字串；
//! 它用於包裝你從 C 函式取得的原始 <code>\*const [u8]</code>。
//! [`CStr`] 保證是一個以 nul 終止的位元組陣列。
//! 取得 [`CStr`] 後，若它是有效的 UTF-8，可以將其轉換為 Rust 的
//! <code>&[str]</code>，或透過新增替換字元進行有損轉換。
//!
//! 當你需要在作業系統之間傳遞字串，或捕獲
//! 外部命令的輸出時，[`OsString`] 和 [`OsStr`] 非常有用。
//! [`OsString`]、[`OsStr`] 與 Rust 字串之間的轉換
//! 與 [`CString`] 和 [`CStr`] 的轉換方式類似。
//!
//! * [`OsString`] 以無損方式表示一個擁有所有權的平台字串。但此
//! 表示方式不一定採用平台原生的形式。
//! 在 Rust 標準函式庫中，各種與作業系統傳遞字串的 API
//! 都使用 [`OsString`] 而非純字串。例如，
//! [`env::var_os()`] 用於查詢環境變數，它
//! 回傳 <code>[Option]<[OsString]></code>。若環境變數
//! 存在，你將取得 <code>[Some]\(os_string)</code>，
//! *然後*可以嘗試將其轉換為 Rust 字串。這會產生 [`Result`]，
//! 讓你的程式碼能在環境變數實際上不包含有效 Unicode 資料時偵測錯誤。
//!
//! * [`OsStr`] 以無損方式表示平台字串的借用參照。
//! 但此表示方式不一定採用平台原生的形式。
//! 它可以用與 [`OsString`] 類似的方式轉換為 UTF-8 的 Rust 字串切片。
//!
//! # 轉換
//!
//! ## 在 Unix 上
//!
//! 在 Unix 上，[`OsStr`] 實作了
//! <code>std::os::unix::ffi::[OsStrExt][unix.OsStrExt]</code> trait，
//! 為其增加了兩個方法：[`from_bytes`] 和 [`as_bytes`]。
//! 這些方法提供與位元組切片之間的低成本轉換。
//!
//! 此外，在 Unix 上，[`OsString`] 實作了
//! <code>std::os::unix::ffi::[OsStringExt][unix.OsStringExt]</code> trait，
//! 提供了 [`from_vec`] 和 [`into_vec`] 方法，這些方法
//! 消耗其引數，並接受或產生 [`u8`] 向量。
//!
//! ## 在 Windows 上
//!
//! [`OsStr`] 可以無損地轉換為原生 Windows 字串，
//! 原生 Windows 字串也可以無損地轉換為 [`OsString`]。
//!
//! 在 Windows 上，[`OsStr`] 實作了
//! <code>std::os::windows::ffi::[OsStrExt][windows.OsStrExt]</code> trait，
//! 提供了 [`encode_wide`] 方法。這提供一個
//! 可以被 [`collect`] 成 [`u16`] 向量的疊代器。在附加 nul
//! 字元之後，這與原生 Windows 字串相同。
//!
//! 此外，在 Windows 上，[`OsString`] 實作了
//! <code>std::os::windows:ffi::[OsStringExt][windows.OsStringExt]</code>
//! trait，提供了 [`from_wide`] 方法，可將原生 Windows
//! 字串（不含終止 nul 字元）轉換為 [`OsString`]。
//!
//! ## 其他平台
//!
//! 許多其他平台在 `std::os::*::ffi` 模組中提供了各自的擴充 trait。
//!
//! ## 所有平台通用
//!
//! 在所有平台上，[`OsStr`] 由一串位元組序列組成，編碼為 UTF-8 的超集；
//! 有關不同平台上的編碼詳情，請參閱 [`OsString`]。
//!
//! 關於與位元組之間的有限低成本轉換，請參閱 [`OsStr::as_encoded_bytes`] 和
//! [`OsStr::from_encoded_bytes_unchecked`]。
//!
//! 關於基本字串處理，請參閱 [`OsStr::slice_encoded_bytes`]。
//!
//! [Unicode scalar value]: https://www.unicode.org/glossary/#unicode_scalar_value
//! [Unicode code point]: https://www.unicode.org/glossary/#code_point
//! [`env::set_var()`]: crate::env::set_var "env::set_var"
//! [`env::var_os()`]: crate::env::var_os "env::var_os"
//! [unix.OsStringExt]: crate::os::unix::ffi::OsStringExt "os::unix::ffi::OsStringExt"
//! [`from_vec`]: crate::os::unix::ffi::OsStringExt::from_vec "os::unix::ffi::OsStringExt::from_vec"
//! [`into_vec`]: crate::os::unix::ffi::OsStringExt::into_vec "os::unix::ffi::OsStringExt::into_vec"
//! [unix.OsStrExt]: crate::os::unix::ffi::OsStrExt "os::unix::ffi::OsStrExt"
//! [`from_bytes`]: crate::os::unix::ffi::OsStrExt::from_bytes "os::unix::ffi::OsStrExt::from_bytes"
//! [`as_bytes`]: crate::os::unix::ffi::OsStrExt::as_bytes "os::unix::ffi::OsStrExt::as_bytes"
//! [`OsStrExt`]: crate::os::unix::ffi::OsStrExt "os::unix::ffi::OsStrExt"
//! [windows.OsStrExt]: crate::os::windows::ffi::OsStrExt "os::windows::ffi::OsStrExt"
//! [`encode_wide`]: crate::os::windows::ffi::OsStrExt::encode_wide "os::windows::ffi::OsStrExt::encode_wide"
//! [`collect`]: crate::iter::Iterator::collect "iter::Iterator::collect"
//! [windows.OsStringExt]: crate::os::windows::ffi::OsStringExt "os::windows::ffi::OsStringExt"
//! [`from_wide`]: crate::os::windows::ffi::OsStringExt::from_wide "os::windows::ffi::OsStringExt::from_wide"

#![stable(feature = "rust1", since = "1.0.0")]

#[stable(feature = "c_str_module", since = "1.88.0")]
pub mod c_str;

#[stable(feature = "core_c_void", since = "1.30.0")]
pub use core::ffi::c_void;
#[unstable(
    feature = "c_variadic",
    reason = "the `c_variadic` feature has not been properly tested on \
              all supported platforms",
    issue = "44930"
)]
pub use core::ffi::{VaArgSafe, VaList};
#[stable(feature = "core_ffi_c", since = "1.64.0")]
pub use core::ffi::{
    c_char, c_double, c_float, c_int, c_long, c_longlong, c_schar, c_short, c_uchar, c_uint,
    c_ulong, c_ulonglong, c_ushort,
};
#[unstable(feature = "c_size_t", issue = "88345")]
pub use core::ffi::{c_ptrdiff_t, c_size_t, c_ssize_t};

#[doc(inline)]
#[stable(feature = "cstr_from_bytes_until_nul", since = "1.69.0")]
pub use self::c_str::FromBytesUntilNulError;
#[doc(inline)]
#[stable(feature = "cstr_from_bytes", since = "1.10.0")]
pub use self::c_str::FromBytesWithNulError;
#[doc(inline)]
#[stable(feature = "cstring_from_vec_with_nul", since = "1.58.0")]
pub use self::c_str::FromVecWithNulError;
#[doc(inline)]
#[stable(feature = "cstring_into", since = "1.7.0")]
pub use self::c_str::IntoStringError;
#[doc(inline)]
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::c_str::NulError;
#[doc(inline)]
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::c_str::{CStr, CString};
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(inline)]
pub use self::os_str::{OsStr, OsString};

#[stable(feature = "os_str_display", since = "1.87.0")]
pub mod os_str;
