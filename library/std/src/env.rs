//! 行程環境的檢查與操作。
//!
//! 本模組包含用於檢查各種面向的函式，例如環境變數、行程引數、當前目錄以及其他各種重要目錄。
//!
//! 本模組中有幾個函式和結構體擁有以 `os` 結尾的對應版本。以 `os` 結尾的版本會回傳 [`OsString`]，
//! 而不以 `os` 結尾的版本則回傳 [`String`]。

#![stable(feature = "env", since = "1.0.0")]

use crate::error::Error;
use crate::ffi::{OsStr, OsString};
use crate::num::NonZero;
use crate::ops::Try;
use crate::path::{Path, PathBuf};
use crate::sys::{env as env_imp, os as os_imp};
use crate::{array, fmt, io, sys};

/// 以 [`PathBuf`] 形式回傳當前工作目錄。
///
/// # 平台特定行為
///
/// 此函式[目前][currently]在 Unix 上對應 `getcwd` 函式，
/// 在 Windows 上對應 `GetCurrentDirectoryW` 函式。
///
/// [currently]: crate::io#platform-specific-behavior
///
/// # 錯誤
///
/// 若當前工作目錄的值無效，則回傳 [`Err`]。可能的情形包括：
///
/// * 當前目錄不存在。
/// * 沒有足夠的權限存取當前目錄。
///
/// # 範例
///
/// ```
/// use std::env;
///
/// fn main() -> std::io::Result<()> {
///     let path = env::current_dir()?;
///     println!("The current directory is {}", path.display());
///     Ok(())
/// }
/// ```
#[doc(alias = "pwd")]
#[doc(alias = "getcwd")]
#[doc(alias = "GetCurrentDirectory")]
#[stable(feature = "env", since = "1.0.0")]
pub fn current_dir() -> io::Result<PathBuf> {
    os_imp::getcwd()
}

/// 將當前工作目錄更改為指定路徑。
///
/// # 平台特定行為
///
/// 此函式[目前][currently]在 Unix 上對應 `chdir` 函式，
/// 在 Windows 上對應 `SetCurrentDirectoryW` 函式。
///
/// 若操作失敗則回傳 [`Err`]。
///
/// [currently]: crate::io#platform-specific-behavior
///
/// # 範例
///
/// ```
/// use std::env;
/// use std::path::Path;
///
/// let root = Path::new("/");
/// assert!(env::set_current_dir(&root).is_ok());
/// println!("Successfully changed working directory to {}!", root.display());
/// ```
#[doc(alias = "chdir", alias = "SetCurrentDirectory", alias = "SetCurrentDirectoryW")]
#[stable(feature = "env", since = "1.0.0")]
pub fn set_current_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    os_imp::chdir(path.as_ref())
}

/// 此行程環境變數快照的疊代器。
///
/// 此結構體由 [`env::vars()`] 建立。詳情請參閱其說明文件。
///
/// [`env::vars()`]: vars
#[stable(feature = "env", since = "1.0.0")]
pub struct Vars {
    inner: VarsOs,
}

/// 此行程環境變數快照的疊代器。
///
/// 此結構體由 [`env::vars_os()`] 建立。詳情請參閱其說明文件。
///
/// [`env::vars_os()`]: vars_os
#[stable(feature = "env", since = "1.0.0")]
pub struct VarsOs {
    inner: env_imp::Env,
}

/// 回傳當前行程所有環境變數的 (變數, 值) 字串配對疊代器。
///
/// 回傳的疊代器包含呼叫當下行程環境變數的快照。
/// 之後對環境變數的修改不會反映在回傳的疊代器中。
///
/// # Panics
///
/// 在疊代過程中，若環境中任何鍵或值不是有效的 Unicode，回傳的疊代器將會 panic。
/// 若不希望如此，請考慮使用 [`env::vars_os()`]。
///
/// # 範例
///
/// ```
/// // Print all environment variables.
/// for (key, value) in std::env::vars() {
///     println!("{key}: {value}");
/// }
/// ```
///
/// [`env::vars_os()`]: vars_os
#[must_use]
#[stable(feature = "env", since = "1.0.0")]
pub fn vars() -> Vars {
    Vars { inner: vars_os() }
}

/// 回傳當前行程所有環境變數的 (變數, 值) OS 字串配對疊代器。
///
/// 回傳的疊代器包含呼叫當下行程環境變數的快照。
/// 之後對環境變數的修改不會反映在回傳的疊代器中。
///
/// 注意，回傳的疊代器不會檢查環境變數是否為有效的 Unicode。
/// 若希望在遇到無效的 UTF-8 時 panic，請改用 [`vars`] 函式。
///
/// # 範例
///
/// ```
/// // Print all environment variables.
/// for (key, value) in std::env::vars_os() {
///     println!("{key:?}: {value:?}");
/// }
/// ```
#[must_use]
#[stable(feature = "env", since = "1.0.0")]
pub fn vars_os() -> VarsOs {
    VarsOs { inner: env_imp::env() }
}

#[stable(feature = "env", since = "1.0.0")]
impl Iterator for Vars {
    type Item = (String, String);
    fn next(&mut self) -> Option<(String, String)> {
        self.inner.next().map(|(a, b)| (a.into_string().unwrap(), b.into_string().unwrap()))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Vars {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { inner: VarsOs { inner } } = self;
        f.debug_struct("Vars").field("inner", inner).finish()
    }
}

#[stable(feature = "env", since = "1.0.0")]
impl Iterator for VarsOs {
    type Item = (OsString, OsString);
    fn next(&mut self) -> Option<(OsString, OsString)> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for VarsOs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { inner } = self;
        f.debug_struct("VarsOs").field("inner", inner).finish()
    }
}

/// 從當前行程中取得環境變數 `key` 的值。
///
/// # 錯誤
///
/// 在以下情形時回傳 [`VarError::NotPresent`]：
/// - 該變數未設定。
/// - 該變數的名稱包含等號或 NUL 字元（`'='` 或 `'\0'`）。
///
/// 若該變數的值不是有效的 Unicode，則回傳 [`VarError::NotUnicode`]。
/// 若不希望如此，請考慮使用 [`var_os`]。
///
/// 若要在編譯期檢查環境變數，請改用 [`env!`] 或 [`option_env!`]。
///
/// # 範例
///
/// ```
/// use std::env;
///
/// let key = "HOME";
/// match env::var(key) {
///     Ok(val) => println!("{key}: {val:?}"),
///     Err(e) => println!("couldn't interpret {key}: {e}"),
/// }
/// ```
#[stable(feature = "env", since = "1.0.0")]
pub fn var<K: AsRef<OsStr>>(key: K) -> Result<String, VarError> {
    _var(key.as_ref())
}

fn _var(key: &OsStr) -> Result<String, VarError> {
    match var_os(key) {
        Some(s) => s.into_string().map_err(VarError::NotUnicode),
        None => Err(VarError::NotPresent),
    }
}

/// 從當前行程中取得環境變數 `key` 的值，若該變數未設定或發生其他錯誤則回傳 [`None`]。
///
/// 若環境變數的名稱包含等號字元（`=`）或 NUL 字元，可能會回傳 `None`。
///
/// 注意，此函式不會檢查環境變數是否為有效的 Unicode。
/// 若希望在遇到無效的 UTF-8 時回傳錯誤，請改用 [`var`] 函式。
///
/// # 範例
///
/// ```
/// use std::env;
///
/// let key = "HOME";
/// match env::var_os(key) {
///     Some(val) => println!("{key}: {val:?}"),
///     None => println!("{key} is not defined in the environment.")
/// }
/// ```
///
/// 若預期取得以分隔符分隔的變數（例如 `PATH`），可使用 [`split_paths`] 來分割各項目。
#[must_use]
#[stable(feature = "env", since = "1.0.0")]
pub fn var_os<K: AsRef<OsStr>>(key: K) -> Option<OsString> {
    _var_os(key.as_ref())
}

fn _var_os(key: &OsStr) -> Option<OsString> {
    env_imp::getenv(key)
}

/// 與環境變數互動的操作所使用的錯誤型別。可能由 [`env::var()`] 回傳。
///
/// [`env::var()`]: var
#[derive(Debug, PartialEq, Eq, Clone)]
#[stable(feature = "env", since = "1.0.0")]
pub enum VarError {
    /// 指定的環境變數不存在於當前行程的環境中。
    #[stable(feature = "env", since = "1.0.0")]
    NotPresent,

    /// 找到了指定的環境變數，但其內容不是有效的 Unicode 資料。
    /// 找到的資料會作為此變體的附載回傳。
    #[stable(feature = "env", since = "1.0.0")]
    NotUnicode(#[stable(feature = "env", since = "1.0.0")] OsString),
}

#[stable(feature = "env", since = "1.0.0")]
impl fmt::Display for VarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            VarError::NotPresent => write!(f, "environment variable not found"),
            VarError::NotUnicode(ref s) => {
                write!(f, "environment variable was not valid unicode: {:?}", s)
            }
        }
    }
}

#[stable(feature = "env", since = "1.0.0")]
impl Error for VarError {}

/// 為當前執行中的行程設定環境變數 `key` 的值為 `value`。
///
/// # Safety
///
/// 此函式在單執行緒程式中可安全呼叫。
///
/// 此函式在 Windows 上的單執行緒和多執行緒程式中也始終可安全呼叫。
///
/// 在其他作業系統的多執行緒程式中，唯一安全的做法是完全不使用 `set_var` 或 `remove_var`。
///
/// 確切的要求是：您必須確保沒有其他執行緒透過本模組以外的函式或全域變數並行地寫入或
/// *讀取*(!) 環境。問題在於這些作業系統沒有提供執行緒安全的方式來讀取環境，而大多數 C
/// 函式庫（包括 libc 本身）並不聲明哪些函式會讀取環境。即使是 Rust 標準函式庫中的函式
/// 也可能在不經過本模組的情況下讀取環境，例如透過 [`std::net::ToSocketAddrs`] 進行 DNS 查詢。
/// 目前沒有關於函式庫未來版本中哪些函式可能讀取環境的穩定保證。這一切使得您實際上無法
/// 保證沒有其他執行緒會讀取環境，因此唯一安全的做法是在多執行緒程式中完全不使用
/// `set_var` 或 `remove_var`。
///
/// 有關 Unix 上此不安全性的討論可參閱：
///
///  - [Austin Group Bugzilla (for POSIX)](https://austingroupbugs.net/view.php?id=188)
///  - [GNU C library Bugzilla](https://sourceware.org/bugzilla/show_bug.cgi?id=15607#c2)
///
/// 若要將環境變數傳遞給子行程，您可以改用 [`Command::env`]。
///
/// [`std::net::ToSocketAddrs`]: crate::net::ToSocketAddrs
/// [`Command::env`]: crate::process::Command::env
///
/// # Panics
///
/// 若 `key` 為空、包含 ASCII 等號 `'='` 或 NUL 字元 `'\0'`，或 `value` 包含 NUL 字元時，
/// 此函式可能會 panic。
///
/// # 範例
///
/// ```
/// use std::env;
///
/// let key = "KEY";
/// unsafe {
///     env::set_var(key, "VALUE");
/// }
/// assert_eq!(env::var(key), Ok("VALUE".to_string()));
/// ```
#[rustc_deprecated_safe_2024(
    audit_that = "the environment access only happens in single-threaded code"
)]
#[stable(feature = "env", since = "1.0.0")]
pub unsafe fn set_var<K: AsRef<OsStr>, V: AsRef<OsStr>>(key: K, value: V) {
    let (key, value) = (key.as_ref(), value.as_ref());
    unsafe { env_imp::setenv(key, value) }.unwrap_or_else(|e| {
        panic!("failed to set environment variable `{key:?}` to `{value:?}`: {e}")
    })
}

/// 從當前執行中行程的環境中移除一個環境變數。
///
/// # Safety
///
/// 此函式在單執行緒程式中可安全呼叫。
///
/// 此函式在 Windows 上的單執行緒和多執行緒程式中也始終可安全呼叫。
///
/// 在其他作業系統的多執行緒程式中，唯一安全的做法是完全不使用 `set_var` 或 `remove_var`。
///
/// 確切的要求是：您必須確保沒有其他執行緒透過本模組以外的函式或全域變數並行地寫入或
/// *讀取*(!) 環境。問題在於這些作業系統沒有提供執行緒安全的方式來讀取環境，而大多數 C
/// 函式庫（包括 libc 本身）並不聲明哪些函式會讀取環境。即使是 Rust 標準函式庫中的函式
/// 也可能在不經過本模組的情況下讀取環境，例如透過 [`std::net::ToSocketAddrs`] 進行 DNS 查詢。
/// 目前沒有關於函式庫未來版本中哪些函式可能讀取環境的穩定保證。這一切使得您實際上無法
/// 保證沒有其他執行緒會讀取環境，因此唯一安全的做法是在多執行緒程式中完全不使用
/// `set_var` 或 `remove_var`。
///
/// 有關 Unix 上此不安全性的討論可參閱：
///
///  - [Austin Group Bugzilla](https://austingroupbugs.net/view.php?id=188)
///  - [GNU C library Bugzilla](https://sourceware.org/bugzilla/show_bug.cgi?id=15607#c2)
///
/// 若要防止子行程繼承某個環境變數，您可以改用 [`Command::env_remove`] 或 [`Command::env_clear`]。
///
/// [`std::net::ToSocketAddrs`]: crate::net::ToSocketAddrs
/// [`Command::env_remove`]: crate::process::Command::env_remove
/// [`Command::env_clear`]: crate::process::Command::env_clear
///
/// # Panics
///
/// 若 `key` 為空、包含 ASCII 等號 `'='` 或 NUL 字元 `'\0'`，或值包含 NUL 字元時，
/// 此函式可能會 panic。
///
/// # 範例
///
/// ```no_run
/// use std::env;
///
/// let key = "KEY";
/// unsafe {
///     env::set_var(key, "VALUE");
/// }
/// assert_eq!(env::var(key), Ok("VALUE".to_string()));
///
/// unsafe {
///     env::remove_var(key);
/// }
/// assert!(env::var(key).is_err());
/// ```
#[rustc_deprecated_safe_2024(
    audit_that = "the environment access only happens in single-threaded code"
)]
#[stable(feature = "env", since = "1.0.0")]
pub unsafe fn remove_var<K: AsRef<OsStr>>(key: K) {
    let key = key.as_ref();
    unsafe { env_imp::unsetenv(key) }
        .unwrap_or_else(|e| panic!("failed to remove environment variable `{key:?}`: {e}"))
}

/// 依照平台特定慣例將環境變數分割為路徑的疊代器。
///
/// 疊代器的元素型別為 [`PathBuf`]。
///
/// 此結構體由 [`env::split_paths()`] 建立。詳情請參閱其說明文件。
///
/// [`env::split_paths()`]: split_paths
#[must_use = "iterators are lazy and do nothing unless consumed"]
#[stable(feature = "env", since = "1.0.0")]
pub struct SplitPaths<'a> {
    inner: os_imp::SplitPaths<'a>,
}

/// 依照 `PATH` 環境變數的平台慣例解析輸入。
///
/// 回傳 `unparsed` 中所含路徑的疊代器。疊代器的元素型別為 [`PathBuf`]。
///
/// 在大多數 Unix 平台上，分隔符為 `:`，在 Windows 上為 `;`。
/// 此函式在 Windows 上也會執行取消引號的操作。
///
/// 可使用 [`join_paths`] 重新組合各元素。
///
/// # Panics
///
/// 在沒有以分隔符分隔的 `PATH` 變數的系統（例如 UEFI）上，此函式將會 panic。
///
/// # 範例
///
/// ```
/// use std::env;
///
/// let key = "PATH";
/// match env::var_os(key) {
///     Some(paths) => {
///         for path in env::split_paths(&paths) {
///             println!("'{}'", path.display());
///         }
///     }
///     None => println!("{key} is not defined in the environment.")
/// }
/// ```
#[stable(feature = "env", since = "1.0.0")]
pub fn split_paths<T: AsRef<OsStr> + ?Sized>(unparsed: &T) -> SplitPaths<'_> {
    SplitPaths { inner: os_imp::split_paths(unparsed.as_ref()) }
}

#[stable(feature = "env", since = "1.0.0")]
impl<'a> Iterator for SplitPaths<'a> {
    type Item = PathBuf;
    fn next(&mut self) -> Option<PathBuf> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for SplitPaths<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SplitPaths").finish_non_exhaustive()
    }
}

/// 操作 `PATH` 變數時所使用的錯誤型別。可能由 [`env::join_paths()`] 回傳。
///
/// [`env::join_paths()`]: join_paths
#[derive(Debug)]
#[stable(feature = "env", since = "1.0.0")]
pub struct JoinPathsError {
    inner: os_imp::JoinPathsError,
}

/// 將一組 [`Path`] 以適合 `PATH` 環境變數的方式合併。
///
/// # 錯誤
///
/// 若其中一個輸入的 [`Path`] 包含建構 `PATH` 變數時不允許的字元
///（Windows 上的雙引號或 Unix 上的冒號），或系統沒有類似 `PATH` 的變數
///（例如 UEFI 或 WASI），則回傳 [`Err`]（包含錯誤訊息）。
///
/// # 範例
///
/// 在類 Unix 平台上合併路徑：
///
/// ```
/// use std::env;
/// use std::ffi::OsString;
/// use std::path::Path;
///
/// fn main() -> Result<(), env::JoinPathsError> {
/// # if cfg!(unix) {
///     let paths = [Path::new("/bin"), Path::new("/usr/bin")];
///     let path_os_string = env::join_paths(paths.iter())?;
///     assert_eq!(path_os_string, OsString::from("/bin:/usr/bin"));
/// # }
///     Ok(())
/// }
/// ```
///
/// 在類 Unix 平台上合併含有冒號的路徑時會導致錯誤：
///
/// ```
/// # if cfg!(unix) {
/// use std::env;
/// use std::path::Path;
///
/// let paths = [Path::new("/bin"), Path::new("/usr/bi:n")];
/// assert!(env::join_paths(paths.iter()).is_err());
/// # }
/// ```
///
/// 搭配 [`env::split_paths()`] 使用 `env::join_paths()` 來向 `PATH` 環境變數附加一個項目：
///
/// ```
/// use std::env;
/// use std::path::PathBuf;
///
/// fn main() -> Result<(), env::JoinPathsError> {
///     if let Some(path) = env::var_os("PATH") {
///         let mut paths = env::split_paths(&path).collect::<Vec<_>>();
///         paths.push(PathBuf::from("/home/xyz/bin"));
///         let new_path = env::join_paths(paths)?;
///         unsafe { env::set_var("PATH", &new_path); }
///     }
///
///     Ok(())
/// }
/// ```
///
/// [`env::split_paths()`]: split_paths
#[stable(feature = "env", since = "1.0.0")]
pub fn join_paths<I, T>(paths: I) -> Result<OsString, JoinPathsError>
where
    I: IntoIterator<Item = T>,
    T: AsRef<OsStr>,
{
    os_imp::join_paths(paths.into_iter()).map_err(|e| JoinPathsError { inner: e })
}

#[stable(feature = "env", since = "1.0.0")]
impl fmt::Display for JoinPathsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

#[stable(feature = "env", since = "1.0.0")]
impl Error for JoinPathsError {
    #[allow(deprecated, deprecated_in_future)]
    fn description(&self) -> &str {
        self.inner.description()
    }
}

/// 若已知當前使用者的主目錄路徑，則回傳該路徑。
///
/// 若取得目錄失敗或平台沒有使用者主目錄，則可能回傳 `None`。
///
/// 對於儲存使用者資料和設定，通常更建議使用更具體的目錄。
/// 例如，Unix 上的 [XDG Base Directories] 或 Windows 上的 `LOCALAPPDATA` 和 `APPDATA` 環境變數。
///
/// [XDG Base Directories]: https://specifications.freedesktop.org/basedir-spec/latest/
///
/// # Unix
///
/// - 若 'HOME' 環境變數已設定（且不為空字串），則回傳其值。
/// - 否則，嘗試以當前使用者的 UID 呼叫 `getpwuid_r` 函式來確定主目錄。
///   由 `getpwuid_r` 函式回傳的空主目錄欄位被視為有效值。
/// - 若當前使用者在 /etc/passwd 檔案中沒有條目，則回傳 `None`。
///
/// # Windows
///
/// - 若 'USERPROFILE' 環境變數已設定且不為空字串，則回傳其值。
/// - 否則，使用 [`GetUserProfileDirectory`][msdn] 來回傳路徑。此行為未來可能會變更。
///
/// [msdn]: https://docs.microsoft.com/en-us/windows/win32/api/userenv/nf-userenv-getuserprofiledirectorya
///
/// 在 UWP（通用 Windows 平台）目標上，此函式未實作，且始終回傳 `None`。
///
/// 在 Rust 1.85.0 之前，此函式在 Windows 上曾回傳 'HOME' 環境變數的值，
/// 這在 Cygwin 或 Mingw 環境中可能會回傳非標準路徑，例如 `/home/you` 而非 `C:\Users\you`。
///
/// # 範例
///
/// ```
/// use std::env;
///
/// match env::home_dir() {
///     Some(path) => println!("Your home directory, probably: {}", path.display()),
///     None => println!("Impossible to get your home dir!"),
/// }
/// ```
#[must_use]
#[stable(feature = "env", since = "1.0.0")]
pub fn home_dir() -> Option<PathBuf> {
    os_imp::home_dir()
}

/// 回傳臨時目錄的路徑。
///
/// 臨時目錄可能由多個使用者共用，或在具有不同權限的行程之間共用；
/// 因此，在臨時目錄中建立任何檔案或目錄時，必須使用安全的方式建立唯一命名的檔案。
/// 使用固定或可預測的名稱建立檔案或目錄可能導致「不安全的臨時檔案」安全漏洞。
/// 建議考慮使用能夠安全建立臨時檔案或目錄的 crate。
///
/// 注意，回傳值可能是符號連結，而非目錄。
///
/// # 平台特定行為
///
/// 在 Unix 上，若設定了 `TMPDIR` 環境變數則回傳其值，否則依作業系統而定：
/// - 在 Android 上，沒有全域臨時資料夾（通常為每個應用程式分配），若程式在應用程式命名空間中
///   執行且系統版本為 Android 13 或更高，則回傳應用程式的快取目錄，否則回傳 `/data/local/tmp`。
/// - 在基於 Darwin 的作業系統（macOS、iOS 等）上，依照 [Apple 的安全指南][appledoc]的建議，
///   回傳由 `confstr(_CS_DARWIN_USER_TEMP_DIR, ...)` 提供的目錄。
/// - 在所有其他基於 Unix 的作業系統上，回傳 `/tmp`。
///
/// 在 Windows 上，行為等同於此函式內部所使用的 [`GetTempPath2`][GetTempPath2] /
/// [`GetTempPath`][GetTempPath]。
///
/// 注意，此行為[未來可能會變更][changes]。
///
/// [changes]: io#platform-specific-behavior
/// [GetTempPath2]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-gettemppath2a
/// [GetTempPath]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-gettemppatha
/// [appledoc]: https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html#//apple_ref/doc/uid/TP40002585-SW10
///
/// ```no_run
/// use std::env;
///
/// fn main() {
///     let dir = env::temp_dir();
///     println!("Temporary directory: {}", dir.display());
/// }
/// ```
#[must_use]
#[doc(alias = "GetTempPath", alias = "GetTempPath2")]
#[stable(feature = "env", since = "1.0.0")]
pub fn temp_dir() -> PathBuf {
    os_imp::temp_dir()
}

/// 回傳當前執行中可執行檔的完整檔案系統路徑。
///
/// # 平台特定行為
///
/// 若可執行檔是透過符號連結呼叫的，某些平台會回傳符號連結的路徑，
/// 而其他平台則會回傳符號連結目標的路徑。
///
/// 若可執行檔在執行期間被重新命名，平台可能回傳其載入時的路徑，而非新路徑。
///
/// # 錯誤
///
/// 取得當前可執行檔的路徑是一項平台特定的操作，可能因多種原因而失敗。
/// 可能的錯誤包括但不限於：檔案系統操作失敗或一般性的系統呼叫失敗。
///
/// # Security
///
/// 此函式的輸出不應在任何可能涉及安全問題的情境中被信任。
/// 基本上，如果使用者能夠執行該可執行檔，他們就可以任意改變輸出結果。
///
/// 舉例來說，您很容易引入競爭條件，情況如下：
///
/// 1. 您使用 `current_exe()` 取得當前可執行檔的路徑，並將其儲存在一個變數中。
/// 2. 時間流逝。惡意行為者移除當前的可執行檔，並以惡意的檔案替換它。
/// 3. 您然後使用儲存的路徑重新執行當前的可執行檔。
///
/// 您原本預期安全地執行當前的可執行檔，但實際上卻執行了完全不同的東西。
/// 您剛執行的程式碼以您的權限運行。
///
/// 這類行為在使用不當時，已知[會導致權限提升][lead to privilege escalation]。
///
/// [lead to privilege escalation]: https://securityvulns.com/Wdocument183.html
///
/// # 範例
///
/// ```
/// use std::env;
///
/// match env::current_exe() {
///     Ok(exe_path) => println!("Path of this executable is: {}",
///                              exe_path.display()),
///     Err(e) => println!("failed to get current exe path: {e}"),
/// };
/// ```
#[stable(feature = "env", since = "1.0.0")]
pub fn current_exe() -> io::Result<PathBuf> {
    os_imp::current_exe()
}

/// 行程引數的疊代器，為每個引數產生一個 [`String`] 值。
///
/// 此結構體由 [`env::args()`] 建立。詳情請參閱其說明文件。
///
/// 第一個元素傳統上是可執行檔的路徑，但它可以被設定為任意文字，甚至可能不存在。
/// 這意味著此屬性不應在安全性相關的用途上被依賴。
///
/// [`env::args()`]: args
#[must_use = "iterators are lazy and do nothing unless consumed"]
#[stable(feature = "env", since = "1.0.0")]
pub struct Args {
    inner: ArgsOs,
}

/// 行程引數的疊代器，為每個引數產生一個 [`OsString`] 值。
///
/// 此結構體由 [`env::args_os()`] 建立。詳情請參閱其說明文件。
///
/// 第一個元素傳統上是可執行檔的路徑，但它可以被設定為任意文字，甚至可能不存在。
/// 這意味著此屬性不應在安全性相關的用途上被依賴。
///
/// [`env::args_os()`]: args_os
#[must_use = "iterators are lazy and do nothing unless consumed"]
#[stable(feature = "env", since = "1.0.0")]
pub struct ArgsOs {
    inner: sys::args::Args,
}

/// 回傳此程式啟動時傳入的引數（通常透過命令列傳遞）。
///
/// 第一個元素傳統上是可執行檔的路徑，但它可以被設定為任意文字，甚至可能不存在。
/// 這意味著此屬性不應在安全性相關的用途上被依賴。
///
/// 在 Unix 系統上，shell 通常會展開帶有萬用字元模式的未引號引數（例如 `*` 和 `?`）。
/// 在 Windows 上不會這樣做，此類引數會原樣傳遞。
///
/// 在 glibc Linux 系統上，引數是透過在 `.init_array` 中放置函式來取得的。
/// glibc 將 `argc`、`argv` 和 `envp` 作為非標準擴充傳遞給 `.init_array` 中的函式。
/// 這允許 `std::env::args` 即使在 `cdylib` 或 `staticlib` 中也能運作，就像在 macOS 和 Windows 上一樣。
///
/// # Panics
///
/// 若行程的任何引數不是有效的 Unicode，回傳的疊代器在疊代過程中將會 panic。
/// 若不希望如此，請改用 [`args_os`] 函式。
///
/// # 範例
///
/// ```
/// use std::env;
///
/// // Prints each argument on a separate line
/// for argument in env::args() {
///     println!("{argument}");
/// }
/// ```
#[stable(feature = "env", since = "1.0.0")]
pub fn args() -> Args {
    Args { inner: args_os() }
}

/// 回傳此程式啟動時傳入的引數（通常透過命令列傳遞）。
///
/// 第一個元素傳統上是可執行檔的路徑，但它可以被設定為任意文字，甚至可能不存在。
/// 這意味著此屬性不應在安全性相關的用途上被依賴。
///
/// 在 Unix 系統上，shell 通常會展開帶有萬用字元模式的未引號引數（例如 `*` 和 `?`）。
/// 在 Windows 上不會這樣做，此類引數會原樣傳遞。
///
/// 在 glibc Linux 系統上，引數是透過在 `.init_array` 中放置函式來取得的。
/// glibc 將 `argc`、`argv` 和 `envp` 作為非標準擴充傳遞給 `.init_array` 中的函式。
/// 這允許 `std::env::args_os` 即使在 `cdylib` 或 `staticlib` 中也能運作，就像在 macOS 和 Windows 上一樣。
///
/// 注意，回傳的疊代器不會檢查行程的引數是否為有效的 Unicode。
/// 若希望在遇到無效的 UTF-8 時 panic，請改用 [`args`] 函式。
///
/// # 範例
///
/// ```
/// use std::env;
///
/// // Prints each argument on a separate line
/// for argument in env::args_os() {
///     println!("{argument:?}");
/// }
/// ```
#[stable(feature = "env", since = "1.0.0")]
pub fn args_os() -> ArgsOs {
    ArgsOs { inner: sys::args::args() }
}

#[stable(feature = "env_unimpl_send_sync", since = "1.26.0")]
impl !Send for Args {}

#[stable(feature = "env_unimpl_send_sync", since = "1.26.0")]
impl !Sync for Args {}

#[stable(feature = "env", since = "1.0.0")]
impl Iterator for Args {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        self.inner.next().map(|s| s.into_string().unwrap())
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }

    // Methods which skip args cannot simply delegate to the inner iterator,
    // because `env::args` states that we will "panic during iteration if any
    // argument to the process is not valid Unicode".
    //
    // This offers two possible interpretations:
    // - a skipped argument is never encountered "during iteration"
    // - even a skipped argument is encountered "during iteration"
    //
    // As a panic can be observed, we err towards validating even skipped
    // arguments for now, though this is not explicitly promised by the API.
}

#[stable(feature = "env", since = "1.0.0")]
impl ExactSizeIterator for Args {
    #[inline]
    fn len(&self) -> usize {
        self.inner.len()
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

#[stable(feature = "env_iterators", since = "1.12.0")]
impl DoubleEndedIterator for Args {
    fn next_back(&mut self) -> Option<String> {
        self.inner.next_back().map(|s| s.into_string().unwrap())
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Args {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { inner: ArgsOs { inner } } = self;
        f.debug_struct("Args").field("inner", inner).finish()
    }
}

#[stable(feature = "env_unimpl_send_sync", since = "1.26.0")]
impl !Send for ArgsOs {}

#[stable(feature = "env_unimpl_send_sync", since = "1.26.0")]
impl !Sync for ArgsOs {}

#[stable(feature = "env", since = "1.0.0")]
impl Iterator for ArgsOs {
    type Item = OsString;

    #[inline]
    fn next(&mut self) -> Option<OsString> {
        self.inner.next()
    }

    #[inline]
    fn next_chunk<const N: usize>(
        &mut self,
    ) -> Result<[OsString; N], array::IntoIter<OsString, N>> {
        self.inner.next_chunk()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }

    #[inline]
    fn count(self) -> usize {
        self.inner.len()
    }

    #[inline]
    fn last(self) -> Option<OsString> {
        self.inner.last()
    }

    #[inline]
    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        self.inner.advance_by(n)
    }

    #[inline]
    fn try_fold<B, F, R>(&mut self, init: B, f: F) -> R
    where
        F: FnMut(B, Self::Item) -> R,
        R: Try<Output = B>,
    {
        self.inner.try_fold(init, f)
    }

    #[inline]
    fn fold<B, F>(self, init: B, f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B,
    {
        self.inner.fold(init, f)
    }
}

#[stable(feature = "env", since = "1.0.0")]
impl ExactSizeIterator for ArgsOs {
    #[inline]
    fn len(&self) -> usize {
        self.inner.len()
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

#[stable(feature = "env_iterators", since = "1.12.0")]
impl DoubleEndedIterator for ArgsOs {
    #[inline]
    fn next_back(&mut self) -> Option<OsString> {
        self.inner.next_back()
    }

    #[inline]
    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        self.inner.advance_back_by(n)
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for ArgsOs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { inner } = self;
        f.debug_struct("ArgsOs").field("inner", inner).finish()
    }
}

/// 與當前目標平台相關的常數
#[stable(feature = "env", since = "1.0.0")]
pub mod consts {
    use crate::sys::env_consts::os;

    /// 描述當前使用的 CPU 架構的字串。例如值可能為：`"x86"`、`"arm"` 或 `"riscv64"`。
    ///
    /// <details><summary>所有可能值的完整清單</summary>
    ///
    /// * `"x86"`
    /// * `"x86_64"`
    /// * `"arm"`
    /// * `"aarch64"`
    /// * `"m68k"`
    /// * `"mips"`
    /// * `"mips32r6"`
    /// * `"mips64"`
    /// * `"mips64r6"`
    /// * `"csky"`
    /// * `"powerpc"`
    /// * `"powerpc64"`
    /// * `"riscv32"`
    /// * `"riscv64"`
    /// * `"s390x"`
    /// * `"sparc"`
    /// * `"sparc64"`
    /// * `"hexagon"`
    /// * `"loongarch32"`
    /// * `"loongarch64"`
    ///
    /// </details>
    #[stable(feature = "env", since = "1.0.0")]
    pub const ARCH: &str = env!("STD_ENV_ARCH");

    /// 描述作業系統系列的字串。例如值可能為：`"unix"` 或 `"windows"`。
    ///
    /// 若系列未知，此值可能為空字串。
    ///
    /// <details><summary>所有可能值的完整清單</summary>
    ///
    /// * `"unix"`
    /// * `"windows"`
    /// * `"itron"`
    /// * `"wasm"`
    /// * `""`
    ///
    /// </details>
    #[stable(feature = "env", since = "1.0.0")]
    pub const FAMILY: &str = os::FAMILY;

    /// 描述當前使用的特定作業系統的字串。例如值可能為：`"linux"` 或 `"freebsd"`。
    ///
    /// <details><summary>所有可能值的完整清單</summary>
    ///
    /// * `"linux"`
    /// * `"windows"`
    /// * `"macos"`
    /// * `"android"`
    /// * `"ios"`
    /// * `"openbsd"`
    /// * `"freebsd"`
    /// * `"netbsd"`
    /// * `"wasi"`
    /// * `"hermit"`
    /// * `"aix"`
    /// * `"apple"`
    /// * `"dragonfly"`
    /// * `"emscripten"`
    /// * `"espidf"`
    /// * `"fortanix"`
    /// * `"uefi"`
    /// * `"fuchsia"`
    /// * `"haiku"`
    /// * `"hermit"`
    /// * `"watchos"`
    /// * `"visionos"`
    /// * `"tvos"`
    /// * `"horizon"`
    /// * `"hurd"`
    /// * `"illumos"`
    /// * `"l4re"`
    /// * `"nto"`
    /// * `"redox"`
    /// * `"solaris"`
    /// * `"solid_asp3"`
    /// * `"vexos"`
    /// * `"vita"`
    /// * `"vxworks"`
    /// * `"xous"`
    ///
    /// </details>
    #[stable(feature = "env", since = "1.0.0")]
    pub const OS: &str = os::OS;

    /// 指定此平台上共享函式庫所使用的檔名前綴（若有的話）。
    /// 其值為 `"lib"` 或空字串（`""`）。
    #[stable(feature = "env", since = "1.0.0")]
    pub const DLL_PREFIX: &str = os::DLL_PREFIX;

    /// 指定此平台上共享函式庫所使用的檔名後綴（若有的話）。
    /// 例如值可能為：`".so"`、`".elf"` 或 `".dll"`。
    ///
    /// 可能的值與 [`DLL_EXTENSION`] 相同，但包含前導句點。
    #[stable(feature = "env", since = "1.0.0")]
    pub const DLL_SUFFIX: &str = os::DLL_SUFFIX;

    /// 指定此平台上共享函式庫所使用的副檔名（句點後的部分，若有的話）。
    /// 例如值可能為：`"so"`、`"elf"` 或 `"dll"`。
    ///
    /// <details><summary>所有可能值的完整清單</summary>
    ///
    /// * `"so"`
    /// * `"dylib"`
    /// * `"dll"`
    /// * `"sgxs"`
    /// * `"a"`
    /// * `"elf"`
    /// * `"wasm"`
    /// * `""` （空字串）
    ///
    /// </details>
    #[stable(feature = "env", since = "1.0.0")]
    pub const DLL_EXTENSION: &str = os::DLL_EXTENSION;

    /// 指定此平台上可執行二進位檔所使用的檔名後綴（若有的話）。
    /// 例如值可能為：`".exe"` 或 `".efi"`。
    ///
    /// 可能的值與 [`EXE_EXTENSION`] 相同，但包含前導句點。
    #[stable(feature = "env", since = "1.0.0")]
    pub const EXE_SUFFIX: &str = os::EXE_SUFFIX;

    /// 指定此平台上可執行二進位檔所使用的副檔名（若有的話）。
    /// 例如值可能為：`"exe"` 或空字串（`""`）。
    ///
    /// <details><summary>所有可能值的完整清單</summary>
    ///
    /// * `"bin"`
    /// * `"exe"`
    /// * `"efi"`
    /// * `"js"`
    /// * `"sgxs"`
    /// * `"elf"`
    /// * `"wasm"`
    /// * `""` （空字串）
    ///
    /// </details>
    #[stable(feature = "env", since = "1.0.0")]
    pub const EXE_EXTENSION: &str = os::EXE_EXTENSION;
}
