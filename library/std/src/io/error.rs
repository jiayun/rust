#[cfg(test)]
mod tests;

// On 64-bit platforms, `io::Error` may use a bit-packed representation to
// reduce size. However, this representation assumes that error codes are
// always 32-bit wide.
//
// This assumption is invalid on 64-bit UEFI, where error codes are 64-bit.
// Therefore, the packed representation is explicitly disabled for UEFI
// targets, and the unpacked representation must be used instead.
#[cfg(all(target_pointer_width = "64", not(target_os = "uefi")))]
mod repr_bitpacked;
#[cfg(all(target_pointer_width = "64", not(target_os = "uefi")))]
use repr_bitpacked::Repr;

#[cfg(any(not(target_pointer_width = "64"), target_os = "uefi"))]
mod repr_unpacked;
#[cfg(any(not(target_pointer_width = "64"), target_os = "uefi"))]
use repr_unpacked::Repr;

use crate::{error, fmt, result, sys};

/// 專用於 I/O 操作的特化 [`Result`] 型別。
///
/// 此型別廣泛用於 [`std::io`] 中任何可能產生錯誤的操作。
///
/// 此型別別名通常用於避免直接書寫 [`io::Error`]，
/// 其他方面則直接對應至 [`Result`]。
///
/// 雖然一般 Rust 慣例是直接匯入型別，但 [`Result`] 的別名通常不這樣做，
/// 以便更容易區分它們。[`Result`] 一般被假設為 [`std::result::Result`][`Result`]，
/// 因此此別名的使用者通常會使用 `io::Result`，而非遮蔽 [prelude] 匯入的
/// [`std::result::Result`][`Result`]。
///
/// [`std::io`]: crate::io
/// [`io::Error`]: Error
/// [`Result`]: crate::result::Result
/// [prelude]: crate::prelude
///
/// # 範例
///
/// 一個將 `io::Result` 向上傳播給呼叫者的便利函式：
///
/// ```
/// use std::io;
///
/// fn get_string() -> io::Result<String> {
///     let mut buffer = String::new();
///
///     io::stdin().read_line(&mut buffer)?;
///
///     Ok(buffer)
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(search_unbox)]
pub type Result<T> = result::Result<T, Error>;

/// [`Read`]、[`Write`]、[`Seek`] 及相關 trait 的 I/O 操作錯誤型別。
///
/// 錯誤大多來自底層作業系統，但也可以透過自訂錯誤訊息和特定的
/// [`ErrorKind`] 值來建立 `Error` 的自訂實例。
///
/// [`Read`]: crate::io::Read
/// [`Write`]: crate::io::Write
/// [`Seek`]: crate::io::Seek
#[stable(feature = "rust1", since = "1.0.0")]
pub struct Error {
    repr: Repr,
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.repr, f)
    }
}

/// std 中使用的常見錯誤常數
#[allow(dead_code)]
impl Error {
    pub(crate) const INVALID_UTF8: Self =
        const_error!(ErrorKind::InvalidData, "stream did not contain valid UTF-8");

    pub(crate) const READ_EXACT_EOF: Self =
        const_error!(ErrorKind::UnexpectedEof, "failed to fill whole buffer");

    pub(crate) const UNKNOWN_THREAD_COUNT: Self = const_error!(
        ErrorKind::NotFound,
        "the number of hardware threads is not known for the target platform",
    );

    pub(crate) const UNSUPPORTED_PLATFORM: Self =
        const_error!(ErrorKind::Unsupported, "operation not supported on this platform");

    pub(crate) const WRITE_ALL_EOF: Self =
        const_error!(ErrorKind::WriteZero, "failed to write whole buffer");

    pub(crate) const ZERO_TIMEOUT: Self =
        const_error!(ErrorKind::InvalidInput, "cannot set a 0 duration timeout");

    pub(crate) const NO_ADDRESSES: Self =
        const_error!(ErrorKind::InvalidInput, "could not resolve to any addresses");
}

#[stable(feature = "rust1", since = "1.0.0")]
impl From<alloc::ffi::NulError> for Error {
    /// 將 [`alloc::ffi::NulError`] 轉換為 [`Error`]。
    fn from(_: alloc::ffi::NulError) -> Error {
        const_error!(ErrorKind::InvalidInput, "data provided contains a nul byte")
    }
}

#[stable(feature = "io_error_from_try_reserve", since = "1.78.0")]
impl From<alloc::collections::TryReserveError> for Error {
    /// 將 `TryReserveError` 轉換為帶有 [`ErrorKind::OutOfMemory`] 的錯誤。
    ///
    /// `TryReserveError` 不會作為錯誤的 `source()` 提供，
    /// 但這在未來可能會改變。
    fn from(_: alloc::collections::TryReserveError) -> Error {
        // ErrorData::Custom allocates, which isn't great for handling OOM errors.
        ErrorKind::OutOfMemory.into()
    }
}

// Only derive debug in tests, to make sure it
// doesn't accidentally get printed.
#[cfg_attr(test, derive(Debug))]
enum ErrorData<C> {
    Os(RawOsError),
    Simple(ErrorKind),
    SimpleMessage(&'static SimpleMessage),
    Custom(C),
}

/// [`Error::raw_os_error`] 回傳的原始作業系統錯誤碼型別。
///
/// 在目前所有支援的平台上，此型別為 [`i32`]，但未來新增的平台
///（例如 UEFI）可能使用不同的基本型別，例如 [`usize`]。
/// 請在適用情況下使用 `as` 或 [`into`] 轉換以確保最大可攜性。
///
/// [`into`]: Into::into
#[unstable(feature = "raw_os_error_ty", issue = "107792")]
pub type RawOsError = sys::io::RawOsError;

// `#[repr(align(4))]` is probably redundant, it should have that value or
// higher already. We include it just because repr_bitpacked.rs's encoding
// requires an alignment >= 4 (note that `#[repr(align)]` will not reduce the
// alignment required by the struct, only increase it).
//
// If we add more variants to ErrorData, this can be increased to 8, but it
// should probably be behind `#[cfg_attr(target_pointer_width = "64", ...)]` or
// whatever cfg we're using to enable the `repr_bitpacked` code, since only the
// that version needs the alignment, and 8 is higher than the alignment we'll
// have on 32 bit platforms.
//
// (For the sake of being explicit: the alignment requirement here only matters
// if `error/repr_bitpacked.rs` is in use — for the unpacked repr it doesn't
// matter at all)
#[doc(hidden)]
#[unstable(feature = "io_const_error_internals", issue = "none")]
#[repr(align(4))]
#[derive(Debug)]
pub struct SimpleMessage {
    pub kind: ErrorKind,
    pub message: &'static str,
}

/// 從已知的錯誤類型和字串字面值建立新的 I/O 錯誤。
///
/// 與 [`Error::new`] 不同，此巨集不進行記憶體配置，可在 `const` 上下文中使用。
///
/// # 範例
/// ```
/// #![feature(io_const_error)]
/// use std::io::{const_error, Error, ErrorKind};
///
/// const FAIL: Error = const_error!(ErrorKind::Unsupported, "tried something that never works");
///
/// fn not_here() -> Result<(), Error> {
///     Err(FAIL)
/// }
/// ```
#[rustc_macro_transparency = "semiopaque"]
#[unstable(feature = "io_const_error", issue = "133448")]
#[allow_internal_unstable(hint_must_use, io_const_error_internals)]
pub macro const_error($kind:expr, $message:expr $(,)?) {
    $crate::hint::must_use($crate::io::Error::from_static_message(
        const { &$crate::io::SimpleMessage { kind: $kind, message: $message } },
    ))
}

// As with `SimpleMessage`: `#[repr(align(4))]` here is just because
// repr_bitpacked's encoding requires it. In practice it almost certainly be
// already be this high or higher.
#[derive(Debug)]
#[repr(align(4))]
struct Custom {
    kind: ErrorKind,
    error: Box<dyn error::Error + Send + Sync>,
}

/// 指定 I/O 錯誤一般分類的列表。
///
/// 此列表預計會隨時間增長，不建議對其進行窮舉匹配。
///
/// 它與 [`io::Error`] 型別一起使用。
///
/// [`io::Error`]: Error
///
/// # 處理錯誤與匹配 `ErrorKind`
///
/// 在應用程式程式碼中，對你預期的 `ErrorKind` 值使用 `match`；
/// 使用 `_` 匹配「所有其他錯誤」。
///
/// 在想要驗證測試不會回傳任何已知不正確錯誤類型的全面測試中，
/// 你可能需要將此處的當前完整錯誤列表複製貼上到你的測試程式碼中，
/// 然後將 `_` 作為正確的情況進行匹配。這看起來違反直覺，
/// 但它會讓你的測試更加健壯。特別是，如果你想要驗證你的程式碼
/// 確實產生了無法識別的錯誤類型，健壯的解決方案是檢查所有
/// 已識別的錯誤類型，並在那些情況下失敗。
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "io_errorkind")]
#[allow(deprecated)]
#[non_exhaustive]
pub enum ErrorKind {
    /// 找不到實體，通常是檔案。
    #[stable(feature = "rust1", since = "1.0.0")]
    NotFound,
    /// 操作缺乏完成所需的必要權限。
    #[stable(feature = "rust1", since = "1.0.0")]
    PermissionDenied,
    /// 連線被遠端伺服器拒絕。
    #[stable(feature = "rust1", since = "1.0.0")]
    ConnectionRefused,
    /// 連線被遠端伺服器重置。
    #[stable(feature = "rust1", since = "1.0.0")]
    ConnectionReset,
    /// 遠端主機無法連線。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    HostUnreachable,
    /// 包含遠端主機的網路無法連線。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    NetworkUnreachable,
    /// 連線被遠端伺服器中止（終止）。
    #[stable(feature = "rust1", since = "1.0.0")]
    ConnectionAborted,
    /// 網路操作因尚未連線而失敗。
    #[stable(feature = "rust1", since = "1.0.0")]
    NotConnected,
    /// 無法綁定 socket 位址，因為該位址已被其他地方使用。
    #[stable(feature = "rust1", since = "1.0.0")]
    AddrInUse,
    /// 請求了不存在的介面，或請求的位址不在本機上。
    #[stable(feature = "rust1", since = "1.0.0")]
    AddrNotAvailable,
    /// 系統的網路功能已關閉。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    NetworkDown,
    /// 操作因管道已關閉而失敗。
    #[stable(feature = "rust1", since = "1.0.0")]
    BrokenPipe,
    /// 實體已存在，通常是檔案。
    #[stable(feature = "rust1", since = "1.0.0")]
    AlreadyExists,
    /// 操作需要阻塞才能完成，但阻塞操作被要求不發生。
    #[stable(feature = "rust1", since = "1.0.0")]
    WouldBlock,
    /// 檔案系統物件出乎意料地不是目錄。
    ///
    /// 例如，指定了一個檔案系統路徑，但其中一個中間目錄
    /// 元件實際上是一個普通檔案。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    NotADirectory,
    /// 檔案系統物件出乎意料地是目錄。
    ///
    /// 在預期非目錄的地方指定了目錄。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    IsADirectory,
    /// 在預期空目錄的地方指定了非空目錄。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    DirectoryNotEmpty,
    /// 檔案系統或儲存媒體是唯讀的，但嘗試了寫入操作。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    ReadOnlyFilesystem,
    /// 檔案系統或 IO 子系統中的迴圈；通常是符號連結層級過多。
    ///
    /// 在解析檔案系統物件或檔案 IO 物件時出現迴圈（或過長的鏈）。
    ///
    /// 在 Unix 上，這通常是符號連結迴圈的結果；或超過了
    /// 系統特定的符號連結遍歷深度限制。
    #[unstable(feature = "io_error_more", issue = "86442")]
    FilesystemLoop,
    /// 過期的網路檔案控制代碼。
    ///
    /// 在某些網路檔案系統（尤其是 NFS）中，已開啟的檔案（或目錄）
    /// 可能因網路或伺服器問題而失效。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    StaleNetworkFileHandle,
    /// 參數不正確。
    #[stable(feature = "rust1", since = "1.0.0")]
    InvalidInput,
    /// 遇到了對操作無效的資料。
    ///
    /// 與 [`InvalidInput`] 不同，這通常意味著操作參數是有效的，
    /// 但錯誤是由格式錯誤的輸入資料造成的。
    ///
    /// 例如，將檔案讀取到字串的函式，如果檔案內容不是有效的 UTF-8，
    /// 將會以 `InvalidData` 錯誤回傳。
    ///
    /// [`InvalidInput`]: ErrorKind::InvalidInput
    #[stable(feature = "io_invalid_data", since = "1.2.0")]
    InvalidData,
    /// I/O 操作的逾時已到期，導致其被取消。
    #[stable(feature = "rust1", since = "1.0.0")]
    TimedOut,
    /// 當操作因對 [`write`][write] 的呼叫回傳 [`Ok(0)`][Ok] 而無法完成時回傳的錯誤。
    ///
    /// 這通常意味著操作只有在寫入特定數量的位元組時才能成功，
    /// 但只能寫入較少數量的位元組。
    ///
    /// [`write`]: crate::io::Write::write
    /// [`Ok(0)`]: Ok
    #[stable(feature = "rust1", since = "1.0.0")]
    WriteZero,
    /// 底層儲存（通常是檔案系統）已滿。
    ///
    /// 這不包括超出配額的錯誤。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    StorageFull,
    /// 對不可定址的檔案進行定址操作。
    ///
    /// 嘗試對不適合定址的已開啟檔案控制代碼進行定址 —— 例如，
    /// 在 Unix 上，以 `File::open` 開啟的具名管道。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    NotSeekable,
    /// 超過了檔案系統配額或其他類型的配額。
    #[stable(feature = "io_error_quota_exceeded", since = "1.85.0")]
    QuotaExceeded,
    /// 檔案大於允許或支援的大小。
    ///
    /// 這可能來自底層檔案系統或檔案存取 API 的硬性限制，或來自
    /// 管理員強制設定的資源限制。單純的磁碟已滿和超出配額有各自的錯誤。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    FileTooLarge,
    /// 資源忙碌中。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    ResourceBusy,
    /// 可執行檔忙碌中。
    ///
    /// 嘗試寫入一個同時作為執行中程式使用的檔案。（並非所有
    /// 作業系統都能偵測到此情況。）
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    ExecutableFileBusy,
    /// 死結（已避免）。
    ///
    /// 檔案鎖定操作將導致死結。此情況通常在偵測到時（如果有的話）
    /// 是以盡力而為的方式處理。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    Deadlock,
    /// 跨裝置或跨檔案系統的（硬）連結或重新命名。
    #[stable(feature = "io_error_crosses_devices", since = "1.85.0")]
    CrossesDevices,
    /// 對同一個檔案系統物件有太多（硬）連結。
    ///
    /// 檔案系統不支援對同一個檔案建立這麼多硬連結。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    TooManyLinks,
    /// 檔案名稱無效。
    ///
    /// 如果超過了名稱的長度限制，也可能發生此錯誤。
    #[stable(feature = "io_error_invalid_filename", since = "1.87.0")]
    InvalidFilename,
    /// 程式引數列表過長。
    ///
    /// 嘗試執行外部程式時，將會超過系統或行程對引數大小的限制。
    #[stable(feature = "io_error_a_bit_more", since = "1.83.0")]
    ArgumentListTooLong,
    /// 此操作被中斷。
    ///
    /// 被中斷的操作通常可以重試。
    #[stable(feature = "rust1", since = "1.0.0")]
    Interrupted,

    /// 此操作在此平台上不受支援。
    ///
    /// 這意味著該操作永遠無法成功。
    #[stable(feature = "unsupported_error", since = "1.53.0")]
    Unsupported,

    // ErrorKinds which are primarily categorisations for OS error
    // codes should be added above.
    //
    /// 當操作因提前到達「檔案結尾」而無法完成時回傳的錯誤。
    ///
    /// 這通常意味著操作只有在讀取特定數量的位元組時才能成功，
    /// 但只能讀取較少數量的位元組。
    #[stable(feature = "read_exact", since = "1.6.0")]
    UnexpectedEof,

    /// 操作因無法配置足夠的記憶體而無法完成。
    #[stable(feature = "out_of_memory_error", since = "1.54.0")]
    OutOfMemory,

    /// 操作已部分成功，因為沒有阻塞，需要稍後再檢查。
    #[unstable(feature = "io_error_inprogress", issue = "130840")]
    InProgress,

    // "Unusual" error kinds which do not correspond simply to (sets
    // of) OS error codes, should be added just above this comment.
    // `Other` and `Uncategorized` should remain at the end:
    //
    /// 不屬於任何其他 I/O 錯誤類型的自訂錯誤。
    ///
    /// 這可用於建立不匹配任何 [`ErrorKind`] 的自訂 [`Error`]。
    ///
    /// 此 [`ErrorKind`] 不被標準函式庫使用。
    ///
    /// 來自標準函式庫且不屬於任何 I/O 錯誤類型的錯誤無法被 `match`，
    /// 只會匹配萬用字元（`_`）模式。
    /// 未來可能會為其中一些錯誤新增新的 [`ErrorKind`]。
    #[stable(feature = "rust1", since = "1.0.0")]
    Other,

    /// 任何不在此列表中的標準函式庫 I/O 錯誤。
    ///
    /// 目前為 `Uncategorized` 的錯誤將來可能會移至不同或新的
    /// [`ErrorKind`] 變體。不建議將錯誤與 `Uncategorized` 進行匹配；
    /// 請改用萬用字元匹配（`_`）。
    #[unstable(feature = "io_error_uncategorized", issue = "none")]
    #[doc(hidden)]
    Uncategorized,
}

impl ErrorKind {
    pub(crate) fn as_str(&self) -> &'static str {
        use ErrorKind::*;
        match *self {
            // tidy-alphabetical-start
            AddrInUse => "address in use",
            AddrNotAvailable => "address not available",
            AlreadyExists => "entity already exists",
            ArgumentListTooLong => "argument list too long",
            BrokenPipe => "broken pipe",
            ConnectionAborted => "connection aborted",
            ConnectionRefused => "connection refused",
            ConnectionReset => "connection reset",
            CrossesDevices => "cross-device link or rename",
            Deadlock => "deadlock",
            DirectoryNotEmpty => "directory not empty",
            ExecutableFileBusy => "executable file busy",
            FileTooLarge => "file too large",
            FilesystemLoop => "filesystem loop or indirection limit (e.g. symlink loop)",
            HostUnreachable => "host unreachable",
            InProgress => "in progress",
            Interrupted => "operation interrupted",
            InvalidData => "invalid data",
            InvalidFilename => "invalid filename",
            InvalidInput => "invalid input parameter",
            IsADirectory => "is a directory",
            NetworkDown => "network down",
            NetworkUnreachable => "network unreachable",
            NotADirectory => "not a directory",
            NotConnected => "not connected",
            NotFound => "entity not found",
            NotSeekable => "seek on unseekable file",
            Other => "other error",
            OutOfMemory => "out of memory",
            PermissionDenied => "permission denied",
            QuotaExceeded => "quota exceeded",
            ReadOnlyFilesystem => "read-only filesystem or storage medium",
            ResourceBusy => "resource busy",
            StaleNetworkFileHandle => "stale network file handle",
            StorageFull => "no storage space",
            TimedOut => "timed out",
            TooManyLinks => "too many links",
            Uncategorized => "uncategorized error",
            UnexpectedEof => "unexpected end of file",
            Unsupported => "unsupported",
            WouldBlock => "operation would block",
            WriteZero => "write zero",
            // tidy-alphabetical-end
        }
    }
}

#[stable(feature = "io_errorkind_display", since = "1.60.0")]
impl fmt::Display for ErrorKind {
    /// 顯示 `ErrorKind` 的人類可讀描述。
    ///
    /// 這類似於 `impl Display for Error`，但不需要先轉換為 Error。
    ///
    /// # 範例
    /// ```
    /// use std::io::ErrorKind;
    /// assert_eq!("entity not found", ErrorKind::NotFound.to_string());
    /// ```
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt.write_str(self.as_str())
    }
}

/// 用於不向使用者公開的錯誤，在這些情況下在堆積上配置記憶體
///（透過 Error::new 的一般建構方式）成本過高。
#[stable(feature = "io_error_from_errorkind", since = "1.14.0")]
impl From<ErrorKind> for Error {
    /// 將 [`ErrorKind`] 轉換為 [`Error`]。
    ///
    /// 此轉換建立一個具有錯誤類型簡單表示的新錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{Error, ErrorKind};
    ///
    /// let not_found = ErrorKind::NotFound;
    /// let error = Error::from(not_found);
    /// assert_eq!("entity not found", format!("{error}"));
    /// ```
    #[inline]
    fn from(kind: ErrorKind) -> Error {
        Error { repr: Repr::new_simple(kind) }
    }
}

impl Error {
    /// 從已知的錯誤類型和任意錯誤酬載建立新的 I/O 錯誤。
    ///
    /// 此函式用於通用地建立不源自作業系統本身的 I/O 錯誤。
    /// `error` 引數是任意酬載，將被包含在此 [`Error`] 中。
    ///
    /// 請注意，此函式會在堆積上配置記憶體。
    /// 如果不需要額外的酬載，請使用來自 `ErrorKind` 的 `From` 轉換。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{Error, ErrorKind};
    ///
    /// // errors can be created from strings
    /// let custom_error = Error::new(ErrorKind::Other, "oh no!");
    ///
    /// // errors can also be created from other errors
    /// let custom_error2 = Error::new(ErrorKind::Interrupted, custom_error);
    ///
    /// // creating an error without payload (and without memory allocation)
    /// let eof_error = Error::from(ErrorKind::UnexpectedEof);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg_attr(not(test), rustc_diagnostic_item = "io_error_new")]
    #[inline(never)]
    pub fn new<E>(kind: ErrorKind, error: E) -> Error
    where
        E: Into<Box<dyn error::Error + Send + Sync>>,
    {
        Self::_new(kind, error.into())
    }

    /// 從任意錯誤酬載建立新的 I/O 錯誤。
    ///
    /// 此函式用於通用地建立不源自作業系統本身的 I/O 錯誤。
    /// 它是使用 [`ErrorKind::Other`] 呼叫 [`Error::new`] 的快捷方式。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::Error;
    ///
    /// // errors can be created from strings
    /// let custom_error = Error::other("oh no!");
    ///
    /// // errors can also be created from other errors
    /// let custom_error2 = Error::other(custom_error);
    /// ```
    #[stable(feature = "io_error_other", since = "1.74.0")]
    pub fn other<E>(error: E) -> Error
    where
        E: Into<Box<dyn error::Error + Send + Sync>>,
    {
        Self::_new(ErrorKind::Other, error.into())
    }

    fn _new(kind: ErrorKind, error: Box<dyn error::Error + Send + Sync>) -> Error {
        Error { repr: Repr::new_custom(Box::new(Custom { kind, error })) }
    }

    /// 從已知的錯誤類型和常數訊息建立新的 I/O 錯誤。
    ///
    /// 此函式不進行記憶體配置。
    ///
    /// 你不應該直接使用此函式，而應使用 `const_error!` 巨集：
    /// `io::const_error!(ErrorKind::Something, "some_message")`。
    ///
    /// 未來當 const 泛型允許時，此函式可能會改為
    /// `from_static_message<const MSG: &'static str>(kind: ErrorKind)`。
    #[inline]
    #[doc(hidden)]
    #[unstable(feature = "io_const_error_internals", issue = "none")]
    pub const fn from_static_message(msg: &'static SimpleMessage) -> Error {
        Self { repr: Repr::new_simple_message(msg) }
    }

    /// 回傳代表最後發生的作業系統錯誤的錯誤。
    ///
    /// 此函式讀取目標平台的 `errno` 值（例如 Windows 上的 `GetLastError`），
    /// 並回傳對應錯誤碼的 [`Error`] 實例。
    ///
    /// 應在呼叫平台函式後立即呼叫此函式，否則錯誤值的狀態是不確定的。
    /// 特別是，其他標準函式庫函式可能會呼叫平台函式，
    /// 即使它們成功也可能（或可能不）重置錯誤值。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::Error;
    ///
    /// let os_error = Error::last_os_error();
    /// println!("last OS error: {os_error:?}");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[doc(alias = "GetLastError")]
    #[doc(alias = "errno")]
    #[must_use]
    #[inline]
    pub fn last_os_error() -> Error {
        Error::from_raw_os_error(sys::io::errno())
    }

    /// 從特定的作業系統錯誤碼建立 [`Error`] 的新實例。
    ///
    /// # 範例
    ///
    /// 在 Linux 上：
    ///
    /// ```
    /// # if cfg!(target_os = "linux") {
    /// use std::io;
    ///
    /// let error = io::Error::from_raw_os_error(22);
    /// assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    /// # }
    /// ```
    ///
    /// 在 Windows 上：
    ///
    /// ```
    /// # if cfg!(windows) {
    /// use std::io;
    ///
    /// let error = io::Error::from_raw_os_error(10022);
    /// assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    /// # }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    #[inline]
    pub fn from_raw_os_error(code: RawOsError) -> Error {
        Error { repr: Repr::new_os(code) }
    }

    /// 回傳此錯誤所表示的作業系統錯誤（如果有的話）。
    ///
    /// 如果此 [`Error`] 是透過 [`last_os_error`] 或 [`from_raw_os_error`] 建構的，
    /// 則此函式將回傳 [`Some`]，否則回傳 [`None`]。
    ///
    /// [`last_os_error`]: Error::last_os_error
    /// [`from_raw_os_error`]: Error::from_raw_os_error
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{Error, ErrorKind};
    ///
    /// fn print_os_error(err: &Error) {
    ///     if let Some(raw_os_err) = err.raw_os_error() {
    ///         println!("raw OS error: {raw_os_err:?}");
    ///     } else {
    ///         println!("Not an OS error");
    ///     }
    /// }
    ///
    /// fn main() {
    ///     // Will print "raw OS error: ...".
    ///     print_os_error(&Error::last_os_error());
    ///     // Will print "Not an OS error".
    ///     print_os_error(&Error::new(ErrorKind::Other, "oh no!"));
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    #[inline]
    pub fn raw_os_error(&self) -> Option<RawOsError> {
        match self.repr.data() {
            ErrorData::Os(i) => Some(i),
            ErrorData::Custom(..) => None,
            ErrorData::Simple(..) => None,
            ErrorData::SimpleMessage(..) => None,
        }
    }

    /// 回傳此錯誤所包裝的內部錯誤的參考（如果有的話）。
    ///
    /// 如果此 [`Error`] 是透過 [`new`] 建構的，則此函式將回傳 [`Some`]，
    /// 否則回傳 [`None`]。
    ///
    /// [`new`]: Error::new
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{Error, ErrorKind};
    ///
    /// fn print_error(err: &Error) {
    ///     if let Some(inner_err) = err.get_ref() {
    ///         println!("Inner error: {inner_err:?}");
    ///     } else {
    ///         println!("No inner error");
    ///     }
    /// }
    ///
    /// fn main() {
    ///     // Will print "No inner error".
    ///     print_error(&Error::last_os_error());
    ///     // Will print "Inner error: ...".
    ///     print_error(&Error::new(ErrorKind::Other, "oh no!"));
    /// }
    /// ```
    #[stable(feature = "io_error_inner", since = "1.3.0")]
    #[must_use]
    #[inline]
    pub fn get_ref(&self) -> Option<&(dyn error::Error + Send + Sync + 'static)> {
        match self.repr.data() {
            ErrorData::Os(..) => None,
            ErrorData::Simple(..) => None,
            ErrorData::SimpleMessage(..) => None,
            ErrorData::Custom(c) => Some(&*c.error),
        }
    }

    /// 回傳此錯誤所包裝的內部錯誤的可變參考（如果有的話）。
    ///
    /// 如果此 [`Error`] 是透過 [`new`] 建構的，則此函式將回傳 [`Some`]，
    /// 否則回傳 [`None`]。
    ///
    /// [`new`]: Error::new
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{Error, ErrorKind};
    /// use std::{error, fmt};
    /// use std::fmt::Display;
    ///
    /// #[derive(Debug)]
    /// struct MyError {
    ///     v: String,
    /// }
    ///
    /// impl MyError {
    ///     fn new() -> MyError {
    ///         MyError {
    ///             v: "oh no!".to_string()
    ///         }
    ///     }
    ///
    ///     fn change_message(&mut self, new_message: &str) {
    ///         self.v = new_message.to_string();
    ///     }
    /// }
    ///
    /// impl error::Error for MyError {}
    ///
    /// impl Display for MyError {
    ///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         write!(f, "MyError: {}", self.v)
    ///     }
    /// }
    ///
    /// fn change_error(mut err: Error) -> Error {
    ///     if let Some(inner_err) = err.get_mut() {
    ///         inner_err.downcast_mut::<MyError>().unwrap().change_message("I've been changed!");
    ///     }
    ///     err
    /// }
    ///
    /// fn print_error(err: &Error) {
    ///     if let Some(inner_err) = err.get_ref() {
    ///         println!("Inner error: {inner_err}");
    ///     } else {
    ///         println!("No inner error");
    ///     }
    /// }
    ///
    /// fn main() {
    ///     // Will print "No inner error".
    ///     print_error(&change_error(Error::last_os_error()));
    ///     // Will print "Inner error: ...".
    ///     print_error(&change_error(Error::new(ErrorKind::Other, MyError::new())));
    /// }
    /// ```
    #[stable(feature = "io_error_inner", since = "1.3.0")]
    #[must_use]
    #[inline]
    pub fn get_mut(&mut self) -> Option<&mut (dyn error::Error + Send + Sync + 'static)> {
        match self.repr.data_mut() {
            ErrorData::Os(..) => None,
            ErrorData::Simple(..) => None,
            ErrorData::SimpleMessage(..) => None,
            ErrorData::Custom(c) => Some(&mut *c.error),
        }
    }

    /// 消耗 `Error`，回傳其內部錯誤（如果有的話）。
    ///
    /// 如果此 [`Error`] 是透過 [`new`] 或 [`other`] 建構的，
    /// 則此函式將回傳 [`Some`]，否則回傳 [`None`]。
    ///
    /// [`new`]: Error::new
    /// [`other`]: Error::other
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{Error, ErrorKind};
    ///
    /// fn print_error(err: Error) {
    ///     if let Some(inner_err) = err.into_inner() {
    ///         println!("Inner error: {inner_err}");
    ///     } else {
    ///         println!("No inner error");
    ///     }
    /// }
    ///
    /// fn main() {
    ///     // Will print "No inner error".
    ///     print_error(Error::last_os_error());
    ///     // Will print "Inner error: ...".
    ///     print_error(Error::new(ErrorKind::Other, "oh no!"));
    /// }
    /// ```
    #[stable(feature = "io_error_inner", since = "1.3.0")]
    #[must_use = "`self` will be dropped if the result is not used"]
    #[inline]
    pub fn into_inner(self) -> Option<Box<dyn error::Error + Send + Sync>> {
        match self.repr.into_data() {
            ErrorData::Os(..) => None,
            ErrorData::Simple(..) => None,
            ErrorData::SimpleMessage(..) => None,
            ErrorData::Custom(c) => Some(c.error),
        }
    }

    /// 嘗試將自訂的 boxed 錯誤向下轉型為 `E`。
    ///
    /// 如果此 [`Error`] 包含自訂的 boxed 錯誤，
    /// 則會嘗試對 boxed 錯誤進行向下轉型，否則回傳 [`Err`]。
    ///
    /// 如果自訂的 boxed 錯誤與 `E` 具有相同的型別，則回傳 [`Ok`]，
    /// 否則也回傳 [`Err`]。
    ///
    /// 此方法旨在作為對 [`Error::into_inner`] 回傳的自訂 boxed 錯誤
    /// 呼叫 `Box<dyn Error + Sync + Send>::downcast` 的便利常式。
    ///
    ///
    /// # 範例
    ///
    /// ```
    /// use std::fmt;
    /// use std::io;
    /// use std::error::Error;
    ///
    /// #[derive(Debug)]
    /// enum E {
    ///     Io(io::Error),
    ///     SomeOtherVariant,
    /// }
    ///
    /// impl fmt::Display for E {
    ///    // ...
    /// #    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    /// #        todo!()
    /// #    }
    /// }
    /// impl Error for E {}
    ///
    /// impl From<io::Error> for E {
    ///     fn from(err: io::Error) -> E {
    ///         err.downcast::<E>()
    ///             .unwrap_or_else(E::Io)
    ///     }
    /// }
    ///
    /// impl From<E> for io::Error {
    ///     fn from(err: E) -> io::Error {
    ///         match err {
    ///             E::Io(io_error) => io_error,
    ///             e => io::Error::new(io::ErrorKind::Other, e),
    ///         }
    ///     }
    /// }
    ///
    /// # fn main() {
    /// let e = E::SomeOtherVariant;
    /// // Convert it to an io::Error
    /// let io_error = io::Error::from(e);
    /// // Cast it back to the original variant
    /// let e = E::from(io_error);
    /// assert!(matches!(e, E::SomeOtherVariant));
    ///
    /// let io_error = io::Error::from(io::ErrorKind::AlreadyExists);
    /// // Convert it to E
    /// let e = E::from(io_error);
    /// // Cast it back to the original variant
    /// let io_error = io::Error::from(e);
    /// assert_eq!(io_error.kind(), io::ErrorKind::AlreadyExists);
    /// assert!(io_error.get_ref().is_none());
    /// assert!(io_error.raw_os_error().is_none());
    /// # }
    /// ```
    #[stable(feature = "io_error_downcast", since = "1.79.0")]
    pub fn downcast<E>(self) -> result::Result<E, Self>
    where
        E: error::Error + Send + Sync + 'static,
    {
        if let ErrorData::Custom(c) = self.repr.data()
            && c.error.is::<E>()
        {
            if let ErrorData::Custom(b) = self.repr.into_data()
                && let Ok(err) = b.error.downcast::<E>()
            {
                Ok(*err)
            } else {
                // Safety: We have just checked that the condition is true
                unsafe { crate::hint::unreachable_unchecked() }
            }
        } else {
            Err(self)
        }
    }

    /// 回傳此錯誤對應的 [`ErrorKind`]。
    ///
    /// 這可能是由建構自訂 `io::Error` 的 Rust 程式碼設定的值，
    /// 或者如果此 `io::Error` 來源於作業系統，
    /// 則是從系統的錯誤編碼推斷出的值。
    /// 詳情請參閱 [`last_os_error`]。
    ///
    /// [`last_os_error`]: Error::last_os_error
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{Error, ErrorKind};
    ///
    /// fn print_error(err: Error) {
    ///     println!("{:?}", err.kind());
    /// }
    ///
    /// fn main() {
    ///     // As no error has (visibly) occurred, this may print anything!
    ///     // It likely prints a placeholder for unidentified (non-)errors.
    ///     print_error(Error::last_os_error());
    ///     // Will print "AddrInUse".
    ///     print_error(Error::new(ErrorKind::AddrInUse, "oh no!"));
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self.repr.data() {
            ErrorData::Os(code) => sys::io::decode_error_kind(code),
            ErrorData::Custom(c) => c.kind,
            ErrorData::Simple(kind) => kind,
            ErrorData::SimpleMessage(m) => m.kind,
        }
    }

    #[inline]
    pub(crate) fn is_interrupted(&self) -> bool {
        match self.repr.data() {
            ErrorData::Os(code) => sys::io::is_interrupted(code),
            ErrorData::Custom(c) => c.kind == ErrorKind::Interrupted,
            ErrorData::Simple(kind) => kind == ErrorKind::Interrupted,
            ErrorData::SimpleMessage(m) => m.kind == ErrorKind::Interrupted,
        }
    }
}

impl fmt::Debug for Repr {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.data() {
            ErrorData::Os(code) => fmt
                .debug_struct("Os")
                .field("code", &code)
                .field("kind", &sys::io::decode_error_kind(code))
                .field("message", &sys::io::error_string(code))
                .finish(),
            ErrorData::Custom(c) => fmt::Debug::fmt(&c, fmt),
            ErrorData::Simple(kind) => fmt.debug_tuple("Kind").field(&kind).finish(),
            ErrorData::SimpleMessage(msg) => fmt
                .debug_struct("Error")
                .field("kind", &msg.kind)
                .field("message", &msg.message)
                .finish(),
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Display for Error {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.repr.data() {
            ErrorData::Os(code) => {
                let detail = sys::io::error_string(code);
                write!(fmt, "{detail} (os error {code})")
            }
            ErrorData::Custom(ref c) => c.error.fmt(fmt),
            ErrorData::Simple(kind) => write!(fmt, "{}", kind.as_str()),
            ErrorData::SimpleMessage(msg) => msg.message.fmt(fmt),
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl error::Error for Error {
    #[allow(deprecated)]
    fn cause(&self) -> Option<&dyn error::Error> {
        match self.repr.data() {
            ErrorData::Os(..) => None,
            ErrorData::Simple(..) => None,
            ErrorData::SimpleMessage(..) => None,
            ErrorData::Custom(c) => c.error.cause(),
        }
    }

    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self.repr.data() {
            ErrorData::Os(..) => None,
            ErrorData::Simple(..) => None,
            ErrorData::SimpleMessage(..) => None,
            ErrorData::Custom(c) => c.error.source(),
        }
    }
}

fn _assert_error_is_sync_send() {
    fn _is_sync_send<T: Sync + Send>() {}
    _is_sync_send::<Error>();
}
