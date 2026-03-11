use crate::ffi::OsString;

/// 回傳系統主機名稱。
///
/// 在平台特定的錯誤情況下，此函式可能會回傳錯誤；
/// 例如，在不支援主機名稱的 uefi 和 wasm 上。
///
/// # 底層系統呼叫
///
/// | 平台     | 系統呼叫                                                                                                |
/// |----------|---------------------------------------------------------------------------------------------------------|
/// | UNIX     | [`gethostname`](https://www.man7.org/linux/man-pages/man2/gethostname.2.html)                           |
/// | Windows  | [`GetHostNameW`](https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-gethostnamew) |
///
/// 請注意，平台特定行為[未來可能會改變][changes]。
///
/// [changes]: crate::io#platform-specific-behavior
#[unstable(feature = "gethostname", issue = "135142")]
pub fn hostname() -> crate::io::Result<OsString> {
    crate::sys::net::hostname()
}
