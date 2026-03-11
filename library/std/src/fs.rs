//! 檔案系統操作。
//!
//! 此模組包含操作本地檔案系統內容的基本方法。此模組中的所有方法均代表跨平台的
//! 檔案系統操作。額外的平台特定功能可在 `std::os::$platform` 的擴充 trait 中找到。
//!
//! # 檢查時間到使用時間（TOCTOU）
//!
//! 許多檔案系統操作容易受到稱為「檢查時間到使用時間」（TOCTOU）的競爭條件影響。
//! 當程式檢查某個條件（例如檔案是否存在或權限），然後根據檢查結果做出決定，但條件
//! 可能已在檢查與使用之間發生改變時，就會出現這種情況。
//!
//! 例如，檢查檔案是否存在後再建立它的操作容易受到 TOCTOU 的影響——另一個行程可能
//! 在您的檢查與建立嘗試之間建立了該檔案。
//!
//! 另一個例子涉及符號連結：當刪除目錄時，如果另一個行程在檢查與刪除操作之間將目錄
//! 替換為符號連結，則刪除操作可能會影響錯誤的位置。這就是為什麼 [`remove_dir_all`]
//! 等操作需要使用原子操作來防止此類競爭條件。
//!
//! 為了避免 TOCTOU 問題：
//! - 請注意，元資料操作（例如 [`metadata`] 或 [`symlink_metadata`]）可能會受到其他
//! 行程所做更改的影響。
//! - 盡可能使用原子操作（例如用 [`File::create_new`] 代替先檢查存在再建立）。
//! - 在操作期間保持檔案開啟。

#![stable(feature = "rust1", since = "1.0.0")]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(all(
    test,
    not(any(
        target_os = "emscripten",
        target_os = "wasi",
        target_env = "sgx",
        target_os = "xous",
        target_os = "trusty",
    ))
))]
mod tests;

use crate::ffi::OsString;
use crate::io::{self, BorrowedCursor, IoSlice, IoSliceMut, Read, Seek, SeekFrom, Write};
use crate::path::{Path, PathBuf};
use crate::sealed::Sealed;
use crate::sync::Arc;
use crate::sys::{AsInner, AsInnerMut, FromInner, IntoInner, fs as fs_imp};
use crate::time::SystemTime;
use crate::{error, fmt};

/// 提供對檔案系統上已開啟檔案的存取物件。
///
/// `File` 的實例可依開啟時設定的選項進行讀取和/或寫入。`File` 也實作了 [`Seek`]，
/// 可用來改變檔案內部邏輯游標的位置。
///
/// 檔案在超出作用域時會自動關閉。關閉時偵測到的錯誤會被 `Drop` 的實作忽略。
/// 若必須手動處理這些錯誤，請使用 [`sync_all`] 方法。
///
/// `File` 不會對讀取和寫入進行緩衝。為了提升效能，在執行許多小型 [`read`]
/// 或 [`write`] 呼叫時，請考慮將檔案包裝在 [`BufReader`] 或 [`BufWriter`] 中，
/// 除非需要無緩衝的讀取和寫入。
///
/// # 範例
///
/// 建立一個新檔案並向其寫入位元組（也可以使用 [`write`]）：
///
/// ```no_run
/// use std::fs::File;
/// use std::io::prelude::*;
///
/// fn main() -> std::io::Result<()> {
///     let mut file = File::create("foo.txt")?;
///     file.write_all(b"Hello, world!")?;
///     Ok(())
/// }
/// ```
///
/// 將檔案內容讀取到 [`String`] 中（也可以使用 [`read`]）：
///
/// ```no_run
/// use std::fs::File;
/// use std::io::prelude::*;
///
/// fn main() -> std::io::Result<()> {
///     let mut file = File::open("foo.txt")?;
///     let mut contents = String::new();
///     file.read_to_string(&mut contents)?;
///     assert_eq!(contents, "Hello, world!");
///     Ok(())
/// }
/// ```
///
/// 使用緩衝的 [`Read`]er：
///
/// ```no_run
/// use std::fs::File;
/// use std::io::BufReader;
/// use std::io::prelude::*;
///
/// fn main() -> std::io::Result<()> {
///     let file = File::open("foo.txt")?;
///     let mut buf_reader = BufReader::new(file);
///     let mut contents = String::new();
///     buf_reader.read_to_string(&mut contents)?;
///     assert_eq!(contents, "Hello, world!");
///     Ok(())
/// }
/// ```
///
/// 請注意，雖然讀取和寫入方法需要 `&mut File`，但由於 [`Read`] 和 [`Write`] 的介面，
/// 持有 `&File` 的人仍然可以修改檔案，無論是透過接受 `&File` 的方法，還是透過取得
/// 底層作業系統物件並以此方式修改檔案。此外，許多作業系統允許不同行程同時修改檔案。
/// 請避免假設持有 `&File` 就意味著檔案不會改變。
///
/// # 平台特定行為
///
/// 在 Windows 上，`File` 的 [`Read`] 和 [`Write`] trait 實作執行同步 I/O 操作。
/// 因此，底層檔案必須不是為非同步 I/O 而開啟（例如使用 `FILE_FLAG_OVERLAPPED`）。
///
/// [`BufReader`]: io::BufReader
/// [`BufWriter`]: io::BufWriter
/// [`sync_all`]: File::sync_all
/// [`write`]: File::write
/// [`read`]: File::read
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "File")]
pub struct File {
    inner: fs_imp::File,
}

/// 嘗試從 [`File`] 的 [`try_lock`] 方法和 [`try_lock_shared`] 方法取得鎖定時
/// 可能發生的錯誤列舉。
///
/// [`try_lock`]: File::try_lock
/// [`try_lock_shared`]: File::try_lock_shared
#[stable(feature = "file_lock", since = "1.89.0")]
pub enum TryLockError {
    /// 由於檔案發生 I/O 錯誤而無法取得鎖定。標準函式庫不會在 [`TryLockError::Error`]
    /// 中回傳 [`ErrorKind::WouldBlock`] 錯誤。
    ///
    /// [`ErrorKind::WouldBlock`]: io::ErrorKind::WouldBlock
    Error(io::Error),
    /// 此時無法取得鎖定，因為鎖定已被另一個控制代碼/行程持有。
    WouldBlock,
}

/// 提供對檔案系統上目錄的存取物件。
///
/// 目錄在超出作用域時會自動關閉。關閉時偵測到的錯誤會被 `Drop` 的實作忽略。
///
/// # 平台特定行為
///
/// 在受支援的系統上（包括 Windows 和部分以 UNIX 為基礎的作業系統），此函式會為
/// 目錄取得控制代碼/檔案描述符。這允許 [`Dir::open_file`] 等函式在目錄本身被移動時
/// 避免 [TOCTOU] 錯誤。
///
/// 在其他系統上，它儲存一個絕對路徑（參見 [`canonicalize()`]）。在後者情況下，
/// 不提供任何 [TOCTOU] 保證。
///
/// # 範例
///
/// 開啟一個目錄，然後開啟其中的一個檔案。
///
/// ```no_run
/// #![feature(dirfd)]
/// use std::{fs::Dir, io};
///
/// fn main() -> std::io::Result<()> {
///     let dir = Dir::open("foo")?;
///     let mut file = dir.open_file("bar.txt")?;
///     let contents = io::read_to_string(file)?;
///     assert_eq!(contents, "Hello, world!");
///     Ok(())
/// }
/// ```
///
/// [TOCTOU]: self#time-of-check-to-time-of-use-toctou
#[unstable(feature = "dirfd", issue = "120426")]
pub struct Dir {
    inner: fs_imp::Dir,
}

/// 有關檔案的元資料資訊。
///
/// 此結構由 [`metadata`] 或 [`symlink_metadata`] 函式或方法回傳，
/// 代表已知的檔案元資料，例如其權限、大小、修改時間等。
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Clone)]
pub struct Metadata(fs_imp::FileAttr);

/// 目錄中項目的疊代器。
///
/// 此疊代器由此模組的 [`read_dir`] 函式回傳，並會產生 <code>[io::Result]<[DirEntry]></code>
/// 的實例。透過 [`DirEntry`] 可以獲取項目路徑及其他可能的元資料等資訊。
///
/// 此疊代器回傳項目的順序取決於平台和檔案系統。
///
/// # 錯誤
/// 如果從作業系統取得下一個項目時發生錯誤，此 [`io::Result`] 將是 [`Err`]。
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
pub struct ReadDir(fs_imp::ReadDir);

/// 由 [`ReadDir`] 疊代器回傳的項目。
///
/// `DirEntry` 的實例代表檔案系統上目錄內的一個項目。每個項目都可以透過方法進行
/// 檢查，以了解完整路徑或透過每平台的擴充 trait 了解其他可能的元資料。
///
/// # 平台特定行為
///
/// 在 Unix 上，`DirEntry` 結構包含對已開啟目錄的內部參照。即使在 `ReadDir` 疊代器
/// 被丟棄後，持有 `DirEntry` 物件仍會消耗一個檔案控制代碼。
///
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
#[stable(feature = "rust1", since = "1.0.0")]
pub struct DirEntry(fs_imp::DirEntry);

/// 可用於設定如何開啟檔案的選項和旗標。
///
/// 此建構器提供設定 [`File`] 開啟方式以及對開啟的檔案允許哪些操作的能力。
/// [`File::open`] 和 [`File::create`] 方法是使用此建構器的常用選項的別名。
///
/// 一般來說，使用 `OpenOptions` 時，您需要先呼叫 [`OpenOptions::new`]，
/// 然後鏈式呼叫方法以設定每個選項，最後呼叫 [`OpenOptions::open`] 並傳入
/// 要開啟的檔案路徑。這將為您提供一個含有 [`File`] 的 [`io::Result`]，
/// 您可以進一步對其進行操作。
///
/// # 範例
///
/// 開啟一個檔案進行讀取：
///
/// ```no_run
/// use std::fs::OpenOptions;
///
/// let file = OpenOptions::new().read(true).open("foo.txt");
/// ```
///
/// 開啟一個檔案進行讀寫，若不存在則建立它：
///
/// ```no_run
/// use std::fs::OpenOptions;
///
/// let file = OpenOptions::new()
///             .read(true)
///             .write(true)
///             .create(true)
///             .open("foo.txt");
/// ```
#[derive(Clone, Debug)]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "FsOpenOptions")]
pub struct OpenOptions(fs_imp::OpenOptions);

/// 檔案上各種時間戳記的表示。
#[derive(Copy, Clone, Debug, Default)]
#[stable(feature = "file_set_times", since = "1.75.0")]
pub struct FileTimes(fs_imp::FileTimes);

/// 檔案上各種權限的表示。
///
/// 此模組目前只提供一個資訊位元 [`Permissions::readonly`]，
/// 該位元在所有目前支援的平台上都有公開。Unix 特定的功能（例如模式位元）
/// 可透過 [`PermissionsExt`] trait 取得。
///
/// [`PermissionsExt`]: crate::os::unix::fs::PermissionsExt
#[derive(Clone, PartialEq, Eq, Debug)]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "FsPermissions")]
pub struct Permissions(fs_imp::FilePermissions);

/// 代表檔案型別的結構，具有每種檔案型別的存取器。
/// 由 [`Metadata::file_type`] 方法回傳。
#[stable(feature = "file_type", since = "1.1.0")]
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(not(test), rustc_diagnostic_item = "FileType")]
pub struct FileType(fs_imp::FileType);

/// 用於以各種方式建立目錄的建構器。
///
/// 此建構器也支援平台特定的選項。
#[stable(feature = "dir_builder", since = "1.6.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "DirBuilder")]
#[derive(Debug)]
pub struct DirBuilder {
    inner: fs_imp::DirBuilder,
    recursive: bool,
}

/// 將檔案的全部內容讀取到位元組向量中。
///
/// 這是一個便利函式，用於以較少的匯入和無需中間變數的方式使用 [`File::open`]
/// 和 [`read_to_end`]。
///
/// [`read_to_end`]: Read::read_to_end
///
/// # 錯誤
///
/// 如果 `path` 尚不存在，此函式將回傳錯誤。
/// 根據 [`OpenOptions::open`]，也可能回傳其他錯誤。
///
/// 從檔案讀取時，此函式會處理 [`io::ErrorKind::Interrupted`] 並自動重試。
/// 詳情請參閱 [io::Read] 文件。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
///     let data: Vec<u8> = fs::read("image.jpg")?;
///     assert_eq!(data[0..3], [0xFF, 0xD8, 0xFF]);
///     Ok(())
/// }
/// ```
#[stable(feature = "fs_read_write_bytes", since = "1.26.0")]
pub fn read<P: AsRef<Path>>(path: P) -> io::Result<Vec<u8>> {
    fn inner(path: &Path) -> io::Result<Vec<u8>> {
        let mut file = File::open(path)?;
        let size = file.metadata().map(|m| usize::try_from(m.len()).unwrap_or(usize::MAX)).ok();
        let mut bytes = Vec::try_with_capacity(size.unwrap_or(0))?;
        io::default_read_to_end(&mut file, &mut bytes, size)?;
        Ok(bytes)
    }
    inner(path.as_ref())
}

/// 將檔案的全部內容讀取到字串中。
///
/// 這是一個便利函式，用於以較少的匯入和無需中間變數的方式使用 [`File::open`]
/// 和 [`read_to_string`]。
///
/// [`read_to_string`]: Read::read_to_string
///
/// # 錯誤
///
/// 如果 `path` 尚不存在，此函式將回傳錯誤。
/// 根據 [`OpenOptions::open`]，也可能回傳其他錯誤。
///
/// 如果檔案內容不是有效的 UTF-8，也會回傳錯誤。
///
/// 從檔案讀取時，此函式會處理 [`io::ErrorKind::Interrupted`] 並自動重試。
/// 詳情請參閱 [io::Read] 文件。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
/// use std::error::Error;
///
/// fn main() -> Result<(), Box<dyn Error>> {
///     let message: String = fs::read_to_string("message.txt")?;
///     println!("{}", message);
///     Ok(())
/// }
/// ```
#[stable(feature = "fs_read_write", since = "1.26.0")]
pub fn read_to_string<P: AsRef<Path>>(path: P) -> io::Result<String> {
    fn inner(path: &Path) -> io::Result<String> {
        let mut file = File::open(path)?;
        let size = file.metadata().map(|m| usize::try_from(m.len()).unwrap_or(usize::MAX)).ok();
        let mut string = String::new();
        string.try_reserve_exact(size.unwrap_or(0))?;
        io::default_read_to_string(&mut file, &mut string, size)?;
        Ok(string)
    }
    inner(path.as_ref())
}

/// 將一個切片作為檔案的全部內容寫入。
///
/// 若檔案不存在，此函式將建立該檔案；若檔案已存在，則會完全替換其內容。
///
/// 根據平台的不同，如果完整的目錄路徑不存在，此函式可能會失敗。
///
/// 這是一個便利函式，用於以較少的匯入使用 [`File::create`] 和 [`write_all`]。
///
/// [`write_all`]: Write::write_all
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::write("foo.txt", b"Lorem ipsum")?;
///     fs::write("bar.txt", "dolor sit")?;
///     Ok(())
/// }
/// ```
#[stable(feature = "fs_read_write_bytes", since = "1.26.0")]
pub fn write<P: AsRef<Path>, C: AsRef<[u8]>>(path: P, contents: C) -> io::Result<()> {
    fn inner(path: &Path, contents: &[u8]) -> io::Result<()> {
        File::create(path)?.write_all(contents)
    }
    inner(path.as_ref(), contents.as_ref())
}

/// 變更指定路徑上檔案或目錄的時間戳記。
///
/// 此函式將嘗試將存取和修改時間設定為指定的時間。如果路徑指向符號連結，
/// 此函式將追蹤連結並變更目標檔案的時間戳記。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 平台上的 `utimensat` 函式、Apple 平台上的
/// `setattrlist` 函式，以及 Windows 上的 `SetFileTime` 函式。
///
/// # 錯誤
///
/// 如果使用者沒有變更目標檔案或符號連結時間戳記的權限，此函式將回傳錯誤。
/// 如果作業系統不支援此操作，也可能回傳錯誤。
///
/// # 範例
///
/// ```no_run
/// #![feature(fs_set_times)]
/// use std::fs::{self, FileTimes};
/// use std::time::SystemTime;
///
/// fn main() -> std::io::Result<()> {
///     let now = SystemTime::now();
///     let times = FileTimes::new()
///         .set_accessed(now)
///         .set_modified(now);
///     fs::set_times("foo.txt", times)?;
///     Ok(())
/// }
/// ```
#[unstable(feature = "fs_set_times", issue = "147455")]
#[doc(alias = "utimens")]
#[doc(alias = "utimes")]
#[doc(alias = "utime")]
pub fn set_times<P: AsRef<Path>>(path: P, times: FileTimes) -> io::Result<()> {
    fs_imp::set_times(path.as_ref(), times.0)
}

/// 變更指定路徑上檔案或符號連結的時間戳記。
///
/// 此函式將嘗試將存取和修改時間設定為指定的時間。與 `set_times` 不同，
/// 如果路徑指向符號連結，此函式將變更符號連結本身的時間戳記，而非目標檔案。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 平台上帶有 `AT_SYMLINK_NOFOLLOW` 旗標的 `utimensat` 函式、
/// Apple 平台上帶有 `FSOPT_NOFOLLOW` 旗標的 `setattrlist` 函式，
/// 以及 Windows 上的 `SetFileTime` 函式。
///
/// # 錯誤
///
/// 如果使用者沒有變更目標檔案或符號連結時間戳記的權限，此函式將回傳錯誤。
/// 如果作業系統不支援此操作，也可能回傳錯誤。
///
/// # 範例
///
/// ```no_run
/// #![feature(fs_set_times)]
/// use std::fs::{self, FileTimes};
/// use std::time::SystemTime;
///
/// fn main() -> std::io::Result<()> {
///     let now = SystemTime::now();
///     let times = FileTimes::new()
///         .set_accessed(now)
///         .set_modified(now);
///     fs::set_times_nofollow("symlink.txt", times)?;
///     Ok(())
/// }
/// ```
#[unstable(feature = "fs_set_times", issue = "147455")]
#[doc(alias = "utimensat")]
#[doc(alias = "lutimens")]
#[doc(alias = "lutimes")]
pub fn set_times_nofollow<P: AsRef<Path>>(path: P, times: FileTimes) -> io::Result<()> {
    fs_imp::set_times_nofollow(path.as_ref(), times.0)
}

#[stable(feature = "file_lock", since = "1.89.0")]
impl error::Error for TryLockError {}

#[stable(feature = "file_lock", since = "1.89.0")]
impl fmt::Debug for TryLockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TryLockError::Error(err) => err.fmt(f),
            TryLockError::WouldBlock => "WouldBlock".fmt(f),
        }
    }
}

#[stable(feature = "file_lock", since = "1.89.0")]
impl fmt::Display for TryLockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TryLockError::Error(_) => "lock acquisition failed due to I/O error",
            TryLockError::WouldBlock => "lock acquisition failed because the operation would block",
        }
        .fmt(f)
    }
}

#[stable(feature = "file_lock", since = "1.89.0")]
impl From<TryLockError> for io::Error {
    fn from(err: TryLockError) -> io::Error {
        match err {
            TryLockError::Error(err) => err,
            TryLockError::WouldBlock => io::ErrorKind::WouldBlock.into(),
        }
    }
}

impl File {
    /// 嘗試以唯讀模式開啟檔案。
    ///
    /// 詳情請參閱 [`OpenOptions::open`] 方法。
    ///
    /// 如果只需要讀取整個檔案內容，請考慮改用
    /// [`std::fs::read()`][self::read] 或
    /// [`std::fs::read_to_string()`][self::read_to_string]。
    ///
    /// # 錯誤
    ///
    /// 如果 `path` 尚不存在，此函式將回傳錯誤。
    /// 根據 [`OpenOptions::open`]，也可能回傳其他錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    /// use std::io::Read;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///     let mut data = vec![];
    ///     f.read_to_end(&mut data)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<File> {
        OpenOptions::new().read(true).open(path.as_ref())
    }

    /// 嘗試以具有緩衝的唯讀模式開啟檔案。
    ///
    /// 詳情請參閱 [`OpenOptions::open`] 方法、[`BufReader`][io::BufReader] 型別
    /// 以及 [`BufRead`][io::BufRead] trait。
    ///
    /// 如果只需要讀取整個檔案內容，請考慮改用
    /// [`std::fs::read()`][self::read] 或
    /// [`std::fs::read_to_string()`][self::read_to_string]。
    ///
    /// # 錯誤
    ///
    /// 如果 `path` 尚不存在，或為新緩衝區配置記憶體失敗，此函式將回傳錯誤。
    /// 根據 [`OpenOptions::open`]，也可能回傳其他錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(file_buffered)]
    /// use std::fs::File;
    /// use std::io::BufRead;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::open_buffered("foo.txt")?;
    ///     assert!(f.capacity() > 0);
    ///     for (line, i) in f.lines().zip(1..) {
    ///         println!("{i:6}: {}", line?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[unstable(feature = "file_buffered", issue = "130804")]
    pub fn open_buffered<P: AsRef<Path>>(path: P) -> io::Result<io::BufReader<File>> {
        // Allocate the buffer *first* so we don't affect the filesystem otherwise.
        let buffer = io::BufReader::<Self>::try_new_buffer()?;
        let file = File::open(path)?;
        Ok(io::BufReader::with_buffer(file, buffer))
    }

    /// 以唯寫模式開啟檔案。
    ///
    /// 若檔案不存在，此函式將建立該檔案；若檔案已存在，則會截斷它。
    ///
    /// 根據平台的不同，如果完整的目錄路徑不存在，此函式可能會失敗。
    /// 詳情請參閱 [`OpenOptions::open`] 函式。
    ///
    /// 另請參閱 [`std::fs::write()`][self::write]，這是一個用於建立包含
    /// 指定資料的檔案的簡單函式。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    /// use std::io::Write;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::create("foo.txt")?;
    ///     f.write_all(&1234_u32.to_be_bytes())?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn create<P: AsRef<Path>>(path: P) -> io::Result<File> {
        OpenOptions::new().write(true).create(true).truncate(true).open(path.as_ref())
    }

    /// 以具有緩衝的唯寫模式開啟檔案。
    ///
    /// 若檔案不存在，此函式將建立該檔案；若檔案已存在，則會截斷它。
    ///
    /// 根據平台的不同，如果完整的目錄路徑不存在，此函式可能會失敗。
    ///
    /// 詳情請參閱 [`OpenOptions::open`] 方法和 [`BufWriter`][io::BufWriter] 型別。
    ///
    /// 另請參閱 [`std::fs::write()`][self::write]，這是一個用於建立包含
    /// 指定資料的檔案的簡單函式。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(file_buffered)]
    /// use std::fs::File;
    /// use std::io::Write;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::create_buffered("foo.txt")?;
    ///     assert!(f.capacity() > 0);
    ///     for i in 0..100 {
    ///         writeln!(&mut f, "{i}")?;
    ///     }
    ///     f.flush()?;
    ///     Ok(())
    /// }
    /// ```
    #[unstable(feature = "file_buffered", issue = "130804")]
    pub fn create_buffered<P: AsRef<Path>>(path: P) -> io::Result<io::BufWriter<File>> {
        // Allocate the buffer *first* so we don't affect the filesystem otherwise.
        let buffer = io::BufWriter::<Self>::try_new_buffer()?;
        let file = File::create(path)?;
        Ok(io::BufWriter::with_buffer(file, buffer))
    }

    /// 以讀寫模式建立新檔案；若檔案已存在則回傳錯誤。
    ///
    /// 若檔案不存在，此函式將建立該檔案；若檔案已存在，則回傳錯誤。這樣，
    /// 如果呼叫成功，回傳的檔案保證是新建立的。如果目標位置已存在檔案，
    /// 建立新檔案將以 [`AlreadyExists`] 或其他基於情況的錯誤失敗。
    /// 可能的錯誤的非完整列表請參閱 [`OpenOptions::open`]。
    ///
    /// 此選項很有用，因為它是原子的。否則在檢查檔案是否存在和建立新檔案之間，
    /// 該檔案可能已被另一個行程建立（[TOCTOU] 競爭條件/攻擊）。
    ///
    /// 也可以使用 `File::options().read(true).write(true).create_new(true).open(...)` 來實現。
    ///
    /// [`AlreadyExists`]: crate::io::ErrorKind::AlreadyExists
    /// [TOCTOU]: self#time-of-check-to-time-of-use-toctou
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    /// use std::io::Write;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::create_new("foo.txt")?;
    ///     f.write_all("Hello, world!".as_bytes())?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_create_new", since = "1.77.0")]
    pub fn create_new<P: AsRef<Path>>(path: P) -> io::Result<File> {
        OpenOptions::new().read(true).write(true).create_new(true).open(path.as_ref())
    }

    /// 回傳一個新的 OpenOptions 物件。
    ///
    /// 如果 `open()` 或 `create()` 不適合，此函式會回傳一個新的 OpenOptions 物件，
    /// 您可以使用它以特定選項開啟或建立檔案。
    ///
    /// 它等同於 `OpenOptions::new()`，但允許您撰寫更易讀的程式碼。
    /// 例如可以用 `File::options().append(true).open("example.log")` 代替
    /// `OpenOptions::new().append(true).open("example.log")`。
    /// 這也避免了匯入 `OpenOptions` 的需要。
    ///
    /// 詳情請參閱 [`OpenOptions::new`] 函式。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    /// use std::io::Write;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::options().append(true).open("example.log")?;
    ///     writeln!(&mut f, "new line")?;
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "with_options", since = "1.58.0")]
    #[cfg_attr(not(test), rustc_diagnostic_item = "file_options")]
    pub fn options() -> OpenOptions {
        OpenOptions::new()
    }

    /// 嘗試將所有作業系統內部的檔案內容和元資料同步到磁碟。
    ///
    /// 此函式將嘗試確保所有記憶體中的資料在回傳前到達檔案系統。
    ///
    /// 這可用於處理原本只會在 `File` 關閉時才被捕獲的錯誤，因為丟棄 `File`
    /// 會忽略所有錯誤。但請注意，`sync_all` 通常比透過丟棄來關閉檔案更耗費資源，
    /// 因為後者不需要阻塞直到資料寫入檔案系統。
    ///
    /// 如果不需要同步元資料，請改用 [`sync_data`]。
    ///
    /// [`sync_data`]: File::sync_data
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    /// use std::io::prelude::*;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::create("foo.txt")?;
    ///     f.write_all(b"Hello, world!")?;
    ///
    ///     f.sync_all()?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[doc(alias = "fsync")]
    pub fn sync_all(&self) -> io::Result<()> {
        self.inner.fsync()
    }

    /// 此函式類似於 [`sync_all`]，但可能不會將檔案元資料同步到檔案系統。
    ///
    /// 這適用於必須同步內容但不需要磁碟上元資料的使用情境。此方法的目標是
    /// 減少磁碟操作。
    ///
    /// 請注意，某些平台可能只是以 [`sync_all`] 的方式來實作此函式。
    ///
    /// [`sync_all`]: File::sync_all
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    /// use std::io::prelude::*;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::create("foo.txt")?;
    ///     f.write_all(b"Hello, world!")?;
    ///
    ///     f.sync_data()?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[doc(alias = "fdatasync")]
    pub fn sync_data(&self) -> io::Result<()> {
        self.inner.datasync()
    }

    /// 取得檔案的獨佔鎖定。阻塞直到可以取得鎖定為止。
    ///
    /// 這會取得獨佔鎖定；此檔案的其他檔案控制代碼不得取得另一個鎖定。
    ///
    /// 此鎖定可以是建議性的或強制性的。此鎖定用於與 [`lock`]、[`try_lock`]、
    /// [`lock_shared`]、[`try_lock_shared`] 和 [`unlock`] 互動。其與其他方法
    /// （例如 [`read`] 和 [`write`]）的互動是平台特定的，可能會也可能不會導致
    /// 非鎖定持有者阻塞。
    ///
    /// 如果此檔案控制代碼/描述符或其克隆已持有鎖定，則確切行為未指定且取決於平台，
    /// 包括可能發生死鎖。但是，如果此方法回傳，則持有獨佔鎖定。
    ///
    /// 如果檔案未開啟以進行寫入，此函式是否回傳錯誤未指定。
    ///
    /// 當此檔案（連同從其複製或繼承的任何其他檔案描述符/控制代碼）關閉時，
    /// 或呼叫 [`unlock`] 方法時，鎖定將被釋放。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上帶有 `LOCK_EX` 旗標的 `flock` 函式，
    /// 以及 Windows 上帶有 `LOCKFILE_EXCLUSIVE_LOCK` 旗標的 `LockFileEx` 函式。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// 在 Windows 上，如果檔案僅開啟用於附加，則鎖定檔案將失敗。要鎖定檔案，
    /// 請使用 `.read(true)`、`.read(true).append(true)` 或 `.write(true)` 之一開啟它。
    ///
    /// [changes]: io#platform-specific-behavior
    ///
    /// [`lock`]: File::lock
    /// [`lock_shared`]: File::lock_shared
    /// [`try_lock`]: File::try_lock
    /// [`try_lock_shared`]: File::try_lock_shared
    /// [`unlock`]: File::unlock
    /// [`read`]: Read::read
    /// [`write`]: Write::write
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let f = File::create("foo.txt")?;
    ///     f.lock()?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_lock", since = "1.89.0")]
    pub fn lock(&self) -> io::Result<()> {
        self.inner.lock()
    }

    /// 取得檔案的共享（非獨佔）鎖定。阻塞直到可以取得鎖定為止。
    ///
    /// 這會取得共享鎖定；多個檔案控制代碼可以持有共享鎖定，但任何時候都不能
    /// 同時持有獨佔鎖定。
    ///
    /// 此鎖定可以是建議性的或強制性的。此鎖定用於與 [`lock`]、[`try_lock`]、
    /// [`lock_shared`]、[`try_lock_shared`] 和 [`unlock`] 互動。其與其他方法
    /// （例如 [`read`] 和 [`write`]）的互動是平台特定的，可能會也可能不會導致
    /// 非鎖定持有者阻塞。
    ///
    /// 如果此檔案控制代碼/描述符或其克隆已持有鎖定，則確切行為未指定且取決於平台，
    /// 包括可能發生死鎖。但是，如果此方法回傳，則持有共享鎖定。
    ///
    /// 當此檔案（連同從其複製或繼承的任何其他檔案描述符/控制代碼）關閉時，
    /// 或呼叫 [`unlock`] 方法時，鎖定將被釋放。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上帶有 `LOCK_SH` 旗標的 `flock` 函式，
    /// 以及 Windows 上的 `LockFileEx` 函式。請注意，這[在未來可能會改變][changes]。
    ///
    /// 在 Windows 上，如果檔案僅開啟用於附加，則鎖定檔案將失敗。要鎖定檔案，
    /// 請使用 `.read(true)`、`.read(true).append(true)` 或 `.write(true)` 之一開啟它。
    ///
    /// [changes]: io#platform-specific-behavior
    ///
    /// [`lock`]: File::lock
    /// [`lock_shared`]: File::lock_shared
    /// [`try_lock`]: File::try_lock
    /// [`try_lock_shared`]: File::try_lock_shared
    /// [`unlock`]: File::unlock
    /// [`read`]: Read::read
    /// [`write`]: Write::write
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let f = File::open("foo.txt")?;
    ///     f.lock_shared()?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_lock", since = "1.89.0")]
    pub fn lock_shared(&self) -> io::Result<()> {
        self.inner.lock_shared()
    }

    /// 嘗試取得檔案的獨佔鎖定。
    ///
    /// 如果此檔案已透過另一個控制代碼/描述符持有不同的鎖定，則回傳
    /// `Err(TryLockError::WouldBlock)`。
    ///
    /// 這會取得獨佔鎖定；此檔案的其他檔案控制代碼不得取得另一個鎖定。
    ///
    /// 此鎖定可以是建議性的或強制性的。此鎖定用於與 [`lock`]、[`try_lock`]、
    /// [`lock_shared`]、[`try_lock_shared`] 和 [`unlock`] 互動。其與其他方法
    /// （例如 [`read`] 和 [`write`]）的互動是平台特定的，可能會也可能不會導致
    /// 非鎖定持有者阻塞。
    ///
    /// 如果此檔案控制代碼/描述符或其克隆已持有鎖定，則確切行為未指定且取決於平台，
    /// 包括可能發生死鎖。但是，如果此方法回傳 `Ok(())`，則已取得獨佔鎖定。
    ///
    /// 如果檔案未開啟以進行寫入，此函式是否回傳錯誤未指定。
    ///
    /// 當此檔案（連同從其複製或繼承的任何其他檔案描述符/控制代碼）關閉時，
    /// 或呼叫 [`unlock`] 方法時，鎖定將被釋放。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上帶有 `LOCK_EX` 和 `LOCK_NB` 旗標的 `flock` 函式，
    /// 以及 Windows 上帶有 `LOCKFILE_EXCLUSIVE_LOCK` 和 `LOCKFILE_FAIL_IMMEDIATELY`
    /// 旗標的 `LockFileEx` 函式。請注意，這[在未來可能會改變][changes]。
    ///
    /// 在 Windows 上，如果檔案僅開啟用於附加，則鎖定檔案將失敗。要鎖定檔案，
    /// 請使用 `.read(true)`、`.read(true).append(true)` 或 `.write(true)` 之一開啟它。
    ///
    /// [changes]: io#platform-specific-behavior
    ///
    /// [`lock`]: File::lock
    /// [`lock_shared`]: File::lock_shared
    /// [`try_lock`]: File::try_lock
    /// [`try_lock_shared`]: File::try_lock_shared
    /// [`unlock`]: File::unlock
    /// [`read`]: Read::read
    /// [`write`]: Write::write
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::{File, TryLockError};
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let f = File::create("foo.txt")?;
    ///     // Explicit handling of the WouldBlock error
    ///     match f.try_lock() {
    ///         Ok(_) => (),
    ///         Err(TryLockError::WouldBlock) => (), // Lock not acquired
    ///         Err(TryLockError::Error(err)) => return Err(err),
    ///     }
    ///     // Alternately, propagate the error as an io::Error
    ///     f.try_lock()?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_lock", since = "1.89.0")]
    pub fn try_lock(&self) -> Result<(), TryLockError> {
        self.inner.try_lock()
    }

    /// 嘗試取得檔案的共享（非獨佔）鎖定。
    ///
    /// 如果此檔案已透過另一個控制代碼/描述符持有不同的鎖定，則回傳
    /// `Err(TryLockError::WouldBlock)`。
    ///
    /// 這會取得共享鎖定；多個檔案控制代碼可以持有共享鎖定，但任何時候都不能
    /// 同時持有獨佔鎖定。
    ///
    /// 此鎖定可以是建議性的或強制性的。此鎖定用於與 [`lock`]、[`try_lock`]、
    /// [`lock_shared`]、[`try_lock_shared`] 和 [`unlock`] 互動。其與其他方法
    /// （例如 [`read`] 和 [`write`]）的互動是平台特定的，可能會也可能不會導致
    /// 非鎖定持有者阻塞。
    ///
    /// 如果此檔案控制代碼或其克隆已持有鎖定，則確切行為未指定且取決於平台，
    /// 包括可能發生死鎖。但是，如果此方法回傳 `Ok(())`，則已取得共享鎖定。
    ///
    /// 當此檔案（連同從其複製或繼承的任何其他檔案描述符/控制代碼）關閉時，
    /// 或呼叫 [`unlock`] 方法時，鎖定將被釋放。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上帶有 `LOCK_SH` 和 `LOCK_NB` 旗標的 `flock` 函式，
    /// 以及 Windows 上帶有 `LOCKFILE_FAIL_IMMEDIATELY` 旗標的 `LockFileEx` 函式。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// 在 Windows 上，如果檔案僅開啟用於附加，則鎖定檔案將失敗。要鎖定檔案，
    /// 請使用 `.read(true)`、`.read(true).append(true)` 或 `.write(true)` 之一開啟它。
    ///
    /// [changes]: io#platform-specific-behavior
    ///
    /// [`lock`]: File::lock
    /// [`lock_shared`]: File::lock_shared
    /// [`try_lock`]: File::try_lock
    /// [`try_lock_shared`]: File::try_lock_shared
    /// [`unlock`]: File::unlock
    /// [`read`]: Read::read
    /// [`write`]: Write::write
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::{File, TryLockError};
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let f = File::open("foo.txt")?;
    ///     // Explicit handling of the WouldBlock error
    ///     match f.try_lock_shared() {
    ///         Ok(_) => (),
    ///         Err(TryLockError::WouldBlock) => (), // Lock not acquired
    ///         Err(TryLockError::Error(err)) => return Err(err),
    ///     }
    ///     // Alternately, propagate the error as an io::Error
    ///     f.try_lock_shared()?;
    ///
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_lock", since = "1.89.0")]
    pub fn try_lock_shared(&self) -> Result<(), TryLockError> {
        self.inner.try_lock_shared()
    }

    /// 釋放檔案上的所有鎖定。
    ///
    /// 當檔案（連同從其複製或繼承的任何其他檔案描述符/控制代碼）關閉時，
    /// 所有鎖定都會被釋放。此方法允許在不關閉檔案的情況下釋放鎖定。
    ///
    /// 如果目前此檔案描述符/控制代碼未持有任何鎖定，此方法可能回傳錯誤，
    /// 或者可能在不採取任何動作的情況下成功回傳。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上帶有 `LOCK_UN` 旗標的 `flock` 函式，
    /// 以及 Windows 上的 `UnlockFile` 函式。請注意，這[在未來可能會改變][changes]。
    ///
    /// 在 Windows 上，如果檔案僅開啟用於附加，則鎖定檔案將失敗。要鎖定檔案，
    /// 請使用 `.read(true)`、`.read(true).append(true)` 或 `.write(true)` 之一開啟它。
    ///
    /// [changes]: io#platform-specific-behavior
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let f = File::open("foo.txt")?;
    ///     f.lock()?;
    ///     f.unlock()?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_lock", since = "1.89.0")]
    pub fn unlock(&self) -> io::Result<()> {
        self.inner.unlock()
    }

    /// 截斷或擴展底層檔案，將此檔案的大小更新為 `size`。
    ///
    /// 如果 `size` 小於目前檔案的大小，則檔案將被縮小。如果大於目前檔案的大小，
    /// 則檔案將擴展到 `size` 並以 0 填充所有中間資料。
    ///
    /// 檔案的游標不會改變。特別是，如果游標位於末尾且使用此操作縮小了檔案，
    /// 則游標現在將超過末尾。
    ///
    /// # 錯誤
    ///
    /// 如果檔案未開啟以進行寫入，此函式將回傳錯誤。
    /// 此外，如果所需的長度因實作細節而導致溢位，將回傳
    /// [`std::io::ErrorKind::InvalidInput`](crate::io::ErrorKind::InvalidInput)。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::create("foo.txt")?;
    ///     f.set_len(10)?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// 請注意，即使此方法接受 `&self` 而非 `&mut self`，它也會更改底層檔案的內容。
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn set_len(&self, size: u64) -> io::Result<()> {
        self.inner.truncate(size)
    }

    /// 查詢底層檔案的元資料。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///     let metadata = f.metadata()?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn metadata(&self) -> io::Result<Metadata> {
        self.inner.file_attr().map(Metadata)
    }

    /// 建立一個新的 `File` 實例，與現有的 `File` 實例共享相同的底層檔案控制代碼。
    /// 讀取、寫入和定位操作將同時影響兩個 `File` 實例。
    ///
    /// # 範例
    ///
    /// 為名為 `foo.txt` 的檔案建立兩個控制代碼：
    ///
    /// ```no_run
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut file = File::open("foo.txt")?;
    ///     let file_copy = file.try_clone()?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// 假設有一個名為 `foo.txt` 的檔案，內容為 `abcdef\n`，建立兩個控制代碼，
    /// 對其中一個進行定位，並從另一個控制代碼讀取剩餘的位元組：
    ///
    /// ```no_run
    /// use std::fs::File;
    /// use std::io::SeekFrom;
    /// use std::io::prelude::*;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut file = File::open("foo.txt")?;
    ///     let mut file_copy = file.try_clone()?;
    ///
    ///     file.seek(SeekFrom::Start(3))?;
    ///
    ///     let mut contents = vec![];
    ///     file_copy.read_to_end(&mut contents)?;
    ///     assert_eq!(contents, b"def\n");
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_try_clone", since = "1.9.0")]
    pub fn try_clone(&self) -> io::Result<File> {
        Ok(File { inner: self.inner.duplicate()? })
    }

    /// 變更底層檔案的權限。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上的 `fchmod` 函式和 Windows 上的
    /// `SetFileInformationByHandle` 函式。請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    ///
    /// # 錯誤
    ///
    /// 如果使用者沒有變更底層檔案屬性的權限，此函式將回傳錯誤。
    /// 在其他作業系統特定的未指定情況下也可能回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// fn main() -> std::io::Result<()> {
    ///     use std::fs::File;
    ///
    ///     let file = File::open("foo.txt")?;
    ///     let mut perms = file.metadata()?.permissions();
    ///     perms.set_readonly(true);
    ///     file.set_permissions(perms)?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// 請注意，即使此方法接受 `&self` 而非 `&mut self`，它也會更改底層檔案的權限。
    #[doc(alias = "fchmod", alias = "SetFileInformationByHandle")]
    #[stable(feature = "set_permissions_atomic", since = "1.16.0")]
    pub fn set_permissions(&self, perm: Permissions) -> io::Result<()> {
        self.inner.set_permissions(perm.0)
    }

    /// 變更底層檔案的時間戳記。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上的 `futimens` 函式（在 10.13 之前的 macOS 上回退到
    /// `futimes`）和 Windows 上的 `SetFileTime` 函式。請注意，這[在未來可能會改變][changes]。
    ///
    /// 在大多數平台（包括 UNIX 和 Windows 平台）上，此函式也可以變更目錄的時間戳記。
    /// 要取得代表目錄的 `File` 以便呼叫 `set_times`，請使用 `File::open` 開啟目錄，
    /// 而不要嘗試取得寫入權限。
    ///
    /// [changes]: io#platform-specific-behavior
    ///
    /// # 錯誤
    ///
    /// 如果使用者沒有變更底層檔案時間戳記的權限，此函式將回傳錯誤。
    /// 在其他作業系統特定的未指定情況下也可能回傳錯誤。
    ///
    /// 如果作業系統不支援變更 `FileTimes` 結構中設定的一個或多個時間戳記，
    /// 此函式可能回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// fn main() -> std::io::Result<()> {
    ///     use std::fs::{self, File, FileTimes};
    ///
    ///     let src = fs::metadata("src")?;
    ///     let dest = File::open("dest")?;
    ///     let times = FileTimes::new()
    ///         .set_accessed(src.accessed()?)
    ///         .set_modified(src.modified()?);
    ///     dest.set_times(times)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_set_times", since = "1.75.0")]
    #[doc(alias = "futimens")]
    #[doc(alias = "futimes")]
    #[doc(alias = "SetFileTime")]
    pub fn set_times(&self, times: FileTimes) -> io::Result<()> {
        self.inner.set_times(times.0)
    }

    /// 變更底層檔案的修改時間。
    ///
    /// 這是 `set_times(FileTimes::new().set_modified(time))` 的別名。
    #[stable(feature = "file_set_times", since = "1.75.0")]
    #[inline]
    pub fn set_modified(&self, time: SystemTime) -> io::Result<()> {
        self.set_times(FileTimes::new().set_modified(time))
    }
}

// In addition to the `impl`s here, `File` also has `impl`s for
// `AsFd`/`From<OwnedFd>`/`Into<OwnedFd>` and
// `AsRawFd`/`IntoRawFd`/`FromRawFd`, on Unix and WASI, and
// `AsHandle`/`From<OwnedHandle>`/`Into<OwnedHandle>` and
// `AsRawHandle`/`IntoRawHandle`/`FromRawHandle` on Windows.

impl AsInner<fs_imp::File> for File {
    #[inline]
    fn as_inner(&self) -> &fs_imp::File {
        &self.inner
    }
}
impl FromInner<fs_imp::File> for File {
    fn from_inner(f: fs_imp::File) -> File {
        File { inner: f }
    }
}
impl IntoInner<fs_imp::File> for File {
    fn into_inner(self) -> fs_imp::File {
        self.inner
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

/// 指示讀取檔案其餘部分所需的額外容量。
fn buffer_capacity_required(mut file: &File) -> Option<usize> {
    let size = file.metadata().map(|m| m.len()).ok()?;
    let pos = file.stream_position().ok()?;
    // Don't worry about `usize` overflow because reading will fail regardless
    // in that case.
    Some(size.saturating_sub(pos) as usize)
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Read for &File {
    /// 從檔案讀取一些位元組。
    ///
    /// 詳情請參閱 [`Read::read`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上的 `read` 函式和 Windows 上的 `NtReadFile` 函式。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    #[inline]
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }

    /// 類似於 `read`，但讀取到緩衝區切片中。
    ///
    /// 詳情請參閱 [`Read::read_vectored`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上的 `readv` 函式，在 Windows 上回退到 `read` 實作。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    #[inline]
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        self.inner.read_vectored(bufs)
    }

    #[inline]
    fn read_buf(&mut self, cursor: BorrowedCursor<'_>) -> io::Result<()> {
        self.inner.read_buf(cursor)
    }

    /// 判斷 `File` 是否具有高效的 `read_vectored` 實作。
    ///
    /// 詳情請參閱 [`Read::is_read_vectored`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前在 Unix 上回傳 `true`，在 Windows 上回傳 `false`。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.inner.is_read_vectored()
    }

    // Reserves space in the buffer based on the file size when available.
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        let size = buffer_capacity_required(self);
        buf.try_reserve(size.unwrap_or(0))?;
        io::default_read_to_end(self, buf, size)
    }

    // Reserves space in the buffer based on the file size when available.
    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        let size = buffer_capacity_required(self);
        buf.try_reserve(size.unwrap_or(0))?;
        io::default_read_to_string(self, buf, size)
    }
}
#[stable(feature = "rust1", since = "1.0.0")]
impl Write for &File {
    /// 向檔案寫入一些位元組。
    ///
    /// 詳情請參閱 [`Write::write`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上的 `write` 函式和 Windows 上的 `NtWriteFile` 函式。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.write(buf)
    }

    /// 類似於 `write`，但寫入到緩衝區切片中。
    ///
    /// 詳情請參閱 [`Write::write_vectored`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上的 `writev` 函式，在 Windows 上回退到 `write` 實作。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.inner.write_vectored(bufs)
    }

    /// 判斷 `File` 是否具有高效的 `write_vectored` 實作。
    ///
    /// 詳情請參閱 [`Write::is_write_vectored`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前在 Unix 上回傳 `true`，在 Windows 上回傳 `false`。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.inner.is_write_vectored()
    }

    /// 刷新檔案，確保所有中間緩衝的內容到達其目的地。
    ///
    /// 詳情請參閱 [`Write::flush`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 由於 `File` 結構不包含任何緩衝區，此函式目前在 Unix 和 Windows 上是無操作的。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    #[inline]
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
#[stable(feature = "rust1", since = "1.0.0")]
impl Seek for &File {
    /// 在檔案中以位元組為單位定位到偏移量。
    ///
    /// 詳情請參閱 [`Seek::seek`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Unix 上的 `lseek64` 函式和 Windows 上的 `SetFilePointerEx` 函式。
    /// 請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }

    /// 回傳此檔案的長度（以位元組為單位）。
    ///
    /// 詳情請參閱 [`Seek::stream_len`] 文件。
    ///
    /// # 平台特定行為
    ///
    /// 此函式目前對應 Linux 上的 `statx` 函式（帶有回退）和 Windows 上的
    /// `GetFileSizeEx` 函式。請注意，這[在未來可能會改變][changes]。
    ///
    /// [changes]: io#platform-specific-behavior
    fn stream_len(&mut self) -> io::Result<u64> {
        if let Some(result) = self.inner.size() {
            return result;
        }
        io::stream_len_default(self)
    }

    fn stream_position(&mut self) -> io::Result<u64> {
        self.inner.tell()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&*self).read(buf)
    }
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        (&*self).read_vectored(bufs)
    }
    fn read_buf(&mut self, cursor: BorrowedCursor<'_>) -> io::Result<()> {
        (&*self).read_buf(cursor)
    }
    #[inline]
    fn is_read_vectored(&self) -> bool {
        (&&*self).is_read_vectored()
    }
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        (&*self).read_to_end(buf)
    }
    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        (&*self).read_to_string(buf)
    }
}
#[stable(feature = "rust1", since = "1.0.0")]
impl Write for File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&*self).write(buf)
    }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        (&*self).write_vectored(bufs)
    }
    #[inline]
    fn is_write_vectored(&self) -> bool {
        (&&*self).is_write_vectored()
    }
    #[inline]
    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
}
#[stable(feature = "rust1", since = "1.0.0")]
impl Seek for File {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        (&*self).seek(pos)
    }
    fn stream_len(&mut self) -> io::Result<u64> {
        (&*self).stream_len()
    }
    fn stream_position(&mut self) -> io::Result<u64> {
        (&*self).stream_position()
    }
}

#[stable(feature = "io_traits_arc", since = "1.73.0")]
impl Read for Arc<File> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&**self).read(buf)
    }
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        (&**self).read_vectored(bufs)
    }
    fn read_buf(&mut self, cursor: BorrowedCursor<'_>) -> io::Result<()> {
        (&**self).read_buf(cursor)
    }
    #[inline]
    fn is_read_vectored(&self) -> bool {
        (&**self).is_read_vectored()
    }
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        (&**self).read_to_end(buf)
    }
    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        (&**self).read_to_string(buf)
    }
}
#[stable(feature = "io_traits_arc", since = "1.73.0")]
impl Write for Arc<File> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&**self).write(buf)
    }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        (&**self).write_vectored(bufs)
    }
    #[inline]
    fn is_write_vectored(&self) -> bool {
        (&**self).is_write_vectored()
    }
    #[inline]
    fn flush(&mut self) -> io::Result<()> {
        (&**self).flush()
    }
}
#[stable(feature = "io_traits_arc", since = "1.73.0")]
impl Seek for Arc<File> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        (&**self).seek(pos)
    }
    fn stream_len(&mut self) -> io::Result<u64> {
        (&**self).stream_len()
    }
    fn stream_position(&mut self) -> io::Result<u64> {
        (&**self).stream_position()
    }
}

impl Dir {
    /// 嘗試以唯讀模式開啟 `path` 處的目錄。
    ///
    /// # 錯誤
    ///
    /// 如果 `path` 未指向現有目錄，此函式將回傳錯誤。
    /// 根據 [`OpenOptions::open`]，也可能回傳其他錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(dirfd)]
    /// use std::{fs::Dir, io};
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let dir = Dir::open("foo")?;
    ///     let mut f = dir.open_file("bar.txt")?;
    ///     let contents = io::read_to_string(f)?;
    ///     assert_eq!(contents, "Hello, world!");
    ///     Ok(())
    /// }
    /// ```
    #[unstable(feature = "dirfd", issue = "120426")]
    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        fs_imp::Dir::open(path.as_ref(), &OpenOptions::new().read(true).0)
            .map(|inner| Self { inner })
    }

    /// 嘗試以唯讀模式開啟相對於此目錄的檔案。
    ///
    /// # 錯誤
    ///
    /// 如果 `path` 未指向現有檔案，此函式將回傳錯誤。
    /// 根據 [`OpenOptions::open`]，也可能回傳其他錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(dirfd)]
    /// use std::{fs::Dir, io};
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let dir = Dir::open("foo")?;
    ///     let mut f = dir.open_file("bar.txt")?;
    ///     let contents = io::read_to_string(f)?;
    ///     assert_eq!(contents, "Hello, world!");
    ///     Ok(())
    /// }
    /// ```
    #[unstable(feature = "dirfd", issue = "120426")]
    pub fn open_file<P: AsRef<Path>>(&self, path: P) -> io::Result<File> {
        self.inner
            .open_file(path.as_ref(), &OpenOptions::new().read(true).0)
            .map(|f| File { inner: f })
    }
}

impl AsInner<fs_imp::Dir> for Dir {
    #[inline]
    fn as_inner(&self) -> &fs_imp::Dir {
        &self.inner
    }
}
impl FromInner<fs_imp::Dir> for Dir {
    fn from_inner(f: fs_imp::Dir) -> Dir {
        Dir { inner: f }
    }
}
impl IntoInner<fs_imp::Dir> for Dir {
    fn into_inner(self) -> fs_imp::Dir {
        self.inner
    }
}

#[unstable(feature = "dirfd", issue = "120426")]
impl fmt::Debug for Dir {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl OpenOptions {
    /// 建立一組空白的新選項，準備好進行設定。
    ///
    /// 所有選項最初都設定為 `false`。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    ///
    /// let mut options = OpenOptions::new();
    /// let file = options.read(true).open("foo.txt");
    /// ```
    #[cfg_attr(not(test), rustc_diagnostic_item = "open_options_new")]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    pub fn new() -> Self {
        OpenOptions(fs_imp::OpenOptions::new())
    }

    /// 設定讀取存取的選項。
    ///
    /// 此選項為 true 時，表示開啟後的檔案應該可以被 `read`（讀取）。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    ///
    /// let file = OpenOptions::new().read(true).open("foo.txt");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn read(&mut self, read: bool) -> &mut Self {
        self.0.read(read);
        self
    }

    /// 設定寫入存取的選項。
    ///
    /// 此選項為 true 時，表示開啟後的檔案應該可以被 `write`（寫入）。
    ///
    /// 如果檔案已存在，對其進行的任何寫入呼叫都將覆蓋其內容，而不會截斷它。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    ///
    /// let file = OpenOptions::new().write(true).open("foo.txt");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn write(&mut self, write: bool) -> &mut Self {
        self.0.write(write);
        self
    }

    /// 設定附加模式的選項。
    ///
    /// 此選項為 true 時，表示寫入將附加到檔案末尾，而非覆蓋先前的內容。
    /// 請注意，設定 `.write(true).append(true)` 與僅設定 `.append(true)` 具有相同的效果。
    ///
    /// 附加模式保證寫入將定位在目前的檔案末尾，即使有其他行程或執行緒也在向同一個
    /// 檔案附加。這與先執行 <code>[seek]\([SeekFrom]::[End]\(0))</code> 再執行 `write()`
    /// 不同，後者在定位和寫入之間存在競爭，另一個寫入者可以在此期間寫入，而我們的
    /// `write()` 會覆蓋他們的資料。
    ///
    /// 請記住，這並不一定保證不同行程或執行緒附加的資料不會交錯。單次 `write()` 呼叫
    /// 接受的資料量取決於作業系統和檔案系統。一次成功的 `write()` 只被允許寫入給定資料
    /// 的一部分，因此即使您小心地在單次 `write()` 呼叫中提供整個訊息，也無法保證它會被
    /// 完整寫出。如果您依賴檔案系統在單次寫入中接受訊息，請確保所有相關聯的資料都在
    /// 一次操作中寫入。這可以透過在將字串傳遞給 [`write()`] 之前連接它們來完成。
    ///
    /// 如果以讀取和附加存取模式開啟檔案，請注意，在開啟後以及每次寫入後，讀取位置
    /// 可能被設定在檔案末尾。因此，在寫入之前，請儲存目前位置（使用
    /// <code>[Seek]::[stream_position]</code>），並在下次讀取之前還原它。
    ///
    /// ## 注意
    ///
    /// 如果檔案不存在，此函式不會建立它。請使用 [`OpenOptions::create`] 方法來建立。
    ///
    /// [`write()`]: Write::write "io::Write::write"
    /// [`flush()`]: Write::flush "io::Write::flush"
    /// [stream_position]: Seek::stream_position "io::Seek::stream_position"
    /// [seek]: Seek::seek "io::Seek::seek"
    /// [Current]: SeekFrom::Current "io::SeekFrom::Current"
    /// [End]: SeekFrom::End "io::SeekFrom::End"
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    ///
    /// let file = OpenOptions::new().append(true).open("foo.txt");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn append(&mut self, append: bool) -> &mut Self {
        self.0.append(append);
        self
    }

    /// 設定截斷先前檔案的選項。
    ///
    /// 如果以此選項設定為 true 成功開啟檔案，若檔案已存在則會將其截斷為長度 0。
    ///
    /// 截斷操作必須以寫入存取模式開啟檔案才能生效。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    ///
    /// let file = OpenOptions::new().write(true).truncate(true).open("foo.txt");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn truncate(&mut self, truncate: bool) -> &mut Self {
        self.0.truncate(truncate);
        self
    }

    /// 設定建立新檔案的選項，若檔案已存在則開啟它。
    ///
    /// 為了建立檔案，必須使用 [`OpenOptions::write`] 或 [`OpenOptions::append`] 存取模式。
    ///
    /// 另請參閱 [`std::fs::write()`][self::write]，這是一個用於建立包含指定資料的
    /// 檔案的簡單函式。
    ///
    /// # 錯誤
    ///
    /// 如果設定了 `.create(true)` 但未設定 `.write(true)` 或 `.append(true)`，
    /// 呼叫 [`open`](Self::open) 將以 [`InvalidInput`](io::ErrorKind::InvalidInput) 錯誤失敗。
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    ///
    /// let file = OpenOptions::new().write(true).create(true).open("foo.txt");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn create(&mut self, create: bool) -> &mut Self {
        self.0.create(create);
        self
    }

    /// 設定建立新檔案的選項，若檔案已存在則失敗。
    ///
    /// 目標位置不允許存在任何檔案，也不允許存在（懸空的）符號連結。這樣，
    /// 如果呼叫成功，回傳的檔案保證是新建立的。如果目標位置已存在檔案，
    /// 建立新檔案將以 [`AlreadyExists`] 或其他基於情況的錯誤失敗。
    /// 可能的錯誤的非完整列表請參閱 [`OpenOptions::open`]。
    ///
    /// 此選項很有用，因為它是原子的。否則在檢查檔案是否存在和建立新檔案之間，
    /// 該檔案可能已被另一個行程建立（[TOCTOU] 競爭條件/攻擊）。
    ///
    /// 如果設定了 `.create_new(true)`，則 [`.create()`] 和 [`.truncate()`] 將被忽略。
    ///
    /// 為了建立新檔案，必須以寫入或附加存取模式開啟檔案。
    ///
    /// [`.create()`]: OpenOptions::create
    /// [`.truncate()`]: OpenOptions::truncate
    /// [`AlreadyExists`]: io::ErrorKind::AlreadyExists
    /// [TOCTOU]: self#time-of-check-to-time-of-use-toctou
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    ///
    /// let file = OpenOptions::new().write(true)
    ///                              .create_new(true)
    ///                              .open("foo.txt");
    /// ```
    #[stable(feature = "expand_open_options2", since = "1.9.0")]
    pub fn create_new(&mut self, create_new: bool) -> &mut Self {
        self.0.create_new(create_new);
        self
    }

    /// 使用 `self` 指定的選項在 `path` 處開啟檔案。
    ///
    /// # 錯誤
    ///
    /// 此函式將在多種不同情況下回傳錯誤。以下列出了部分錯誤條件及其對應的
    /// [`io::ErrorKind`]。與 [`io::ErrorKind`] 的對應關係不是此函式相容性契約的一部分。
    ///
    /// * [`NotFound`]：指定的檔案不存在且未設定 `create` 或 `create_new`。
    /// * [`NotFound`]：檔案路徑的其中一個目錄元件不存在。
    /// * [`PermissionDenied`]：使用者沒有取得檔案指定存取權限的權限。
    /// * [`PermissionDenied`]：使用者沒有開啟指定路徑中某個目錄元件的權限。
    /// * [`AlreadyExists`]：指定了 `create_new` 但檔案已存在。
    /// * [`InvalidInput`]：無效的開啟選項組合（無寫入存取的截斷、無寫入或附加存取的建立、
    ///   未設定存取模式等）。
    ///
    /// 目前以下錯誤不符合任何現有的 [`io::ErrorKind`]：
    /// * 指定檔案路徑的某個目錄元件實際上不是目錄。
    /// * 檔案系統層級的錯誤：磁碟已滿、在唯讀檔案系統上請求寫入權限、超出磁碟配額、
    ///   開啟的檔案太多、檔案名稱太長、指定路徑中的符號連結太多（僅限類 Unix 系統）等。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    ///
    /// let file = OpenOptions::new().read(true).open("foo.txt");
    /// ```
    ///
    /// [`AlreadyExists`]: io::ErrorKind::AlreadyExists
    /// [`InvalidInput`]: io::ErrorKind::InvalidInput
    /// [`NotFound`]: io::ErrorKind::NotFound
    /// [`PermissionDenied`]: io::ErrorKind::PermissionDenied
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn open<P: AsRef<Path>>(&self, path: P) -> io::Result<File> {
        self._open(path.as_ref())
    }

    fn _open(&self, path: &Path) -> io::Result<File> {
        fs_imp::File::open(path, &self.0).map(|inner| File { inner })
    }
}

impl AsInner<fs_imp::OpenOptions> for OpenOptions {
    #[inline]
    fn as_inner(&self) -> &fs_imp::OpenOptions {
        &self.0
    }
}

impl AsInnerMut<fs_imp::OpenOptions> for OpenOptions {
    #[inline]
    fn as_inner_mut(&mut self) -> &mut fs_imp::OpenOptions {
        &mut self.0
    }
}

impl Metadata {
    /// 回傳此元資料的檔案型別。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// fn main() -> std::io::Result<()> {
    ///     use std::fs;
    ///
    ///     let metadata = fs::metadata("foo.txt")?;
    ///
    ///     println!("{:?}", metadata.file_type());
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "file_type", since = "1.1.0")]
    pub fn file_type(&self) -> FileType {
        FileType(self.0.file_type())
    }

    /// 若此元資料表示的是目錄則回傳 `true`。
    /// 結果與 [`Metadata::is_file`] 的結果互斥，且對於從 [`symlink_metadata`]
    /// 取得的符號連結元資料，此值為 false。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// fn main() -> std::io::Result<()> {
    ///     use std::fs;
    ///
    ///     let metadata = fs::metadata("foo.txt")?;
    ///
    ///     assert!(!metadata.is_dir());
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn is_dir(&self) -> bool {
        self.file_type().is_dir()
    }

    /// 若此元資料表示的是一般檔案則回傳 `true`。
    /// 結果與 [`Metadata::is_dir`] 的結果互斥，且對於從 [`symlink_metadata`]
    /// 取得的符號連結元資料，此值為 false。
    ///
    /// 當目標只是從來源讀取（或寫入到來源）時，測試來源是否可讀（或可寫）最可靠
    /// 的方法是嘗試開啟它。只使用 `is_file` 可能會破壞工作流程，例如在類 Unix 系統
    /// 上的 `diff <( prog_a )`。詳情請參閱 [`File::open`] 或 [`OpenOptions::open`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///
    ///     assert!(metadata.is_file());
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn is_file(&self) -> bool {
        self.file_type().is_file()
    }

    /// 若此元資料表示的是符號連結則回傳 `true`。
    ///
    /// # 範例
    ///
    #[cfg_attr(unix, doc = "```no_run")]
    #[cfg_attr(not(unix), doc = "```ignore")]
    /// use std::fs;
    /// use std::path::Path;
    /// use std::os::unix::fs::symlink;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let link_path = Path::new("link");
    ///     symlink("/origin_does_not_exist/", link_path)?;
    ///
    ///     let metadata = fs::symlink_metadata(link_path)?;
    ///
    ///     assert!(metadata.is_symlink());
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "is_symlink", since = "1.58.0")]
    pub fn is_symlink(&self) -> bool {
        self.file_type().is_symlink()
    }

    /// 回傳此元資料對應的檔案大小（以位元組為單位）。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///
    ///     assert_eq!(0, metadata.len());
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn len(&self) -> u64 {
        self.0.size()
    }

    /// 回傳此元資料對應的檔案權限。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///
    ///     assert!(!metadata.permissions().readonly());
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn permissions(&self) -> Permissions {
        Permissions(self.0.perm())
    }

    /// 回傳此元資料中列出的最後修改時間。
    ///
    /// 回傳值對應 Unix 平台上 `stat` 的 `mtime` 欄位和 Windows 平台上的
    /// `ftLastWriteTime` 欄位。
    ///
    /// # 錯誤
    ///
    /// 此欄位可能並非在所有平台上都可用，在不可用的平台上將回傳 `Err`。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///
    ///     if let Ok(time) = metadata.modified() {
    ///         println!("{time:?}");
    ///     } else {
    ///         println!("Not supported on this platform");
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[doc(alias = "mtime", alias = "ftLastWriteTime")]
    #[stable(feature = "fs_time", since = "1.10.0")]
    pub fn modified(&self) -> io::Result<SystemTime> {
        self.0.modified().map(FromInner::from_inner)
    }

    /// 回傳此元資料的最後存取時間。
    ///
    /// 回傳值對應 Unix 平台上 `stat` 的 `atime` 欄位和 Windows 平台上的
    /// `ftLastAccessTime` 欄位。
    ///
    /// 請注意，並非所有平台都會在存取檔案時更新此欄位。例如，Windows 有一個選項
    /// 可以停用在存取檔案時更新此時間，Linux 類似地有 `noatime`。
    ///
    /// # 錯誤
    ///
    /// 此欄位可能並非在所有平台上都可用，在不可用的平台上將回傳 `Err`。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///
    ///     if let Ok(time) = metadata.accessed() {
    ///         println!("{time:?}");
    ///     } else {
    ///         println!("Not supported on this platform");
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[doc(alias = "atime", alias = "ftLastAccessTime")]
    #[stable(feature = "fs_time", since = "1.10.0")]
    pub fn accessed(&self) -> io::Result<SystemTime> {
        self.0.accessed().map(FromInner::from_inner)
    }

    /// 回傳此元資料中列出的建立時間。
    ///
    /// 回傳值對應 Linux 核心 4.11 及以上版本中 `statx` 的 `btime` 欄位、
    /// 其他 Unix 平台上 `stat` 的 `birthtime` 欄位，
    /// 以及 Windows 平台上的 `ftCreationTime` 欄位。
    ///
    /// # 錯誤
    ///
    /// 此欄位可能並非在所有平台或檔案系統上都可用，在不可用的地方將回傳 `Err`。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///
    ///     if let Ok(time) = metadata.created() {
    ///         println!("{time:?}");
    ///     } else {
    ///         println!("Not supported on this platform or filesystem");
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[doc(alias = "btime", alias = "birthtime", alias = "ftCreationTime")]
    #[stable(feature = "fs_time", since = "1.10.0")]
    pub fn created(&self) -> io::Result<SystemTime> {
        self.0.created().map(FromInner::from_inner)
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Metadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("Metadata");
        debug.field("file_type", &self.file_type());
        debug.field("permissions", &self.permissions());
        debug.field("len", &self.len());
        if let Ok(modified) = self.modified() {
            debug.field("modified", &modified);
        }
        if let Ok(accessed) = self.accessed() {
            debug.field("accessed", &accessed);
        }
        if let Ok(created) = self.created() {
            debug.field("created", &created);
        }
        debug.finish_non_exhaustive()
    }
}

impl AsInner<fs_imp::FileAttr> for Metadata {
    #[inline]
    fn as_inner(&self) -> &fs_imp::FileAttr {
        &self.0
    }
}

impl FromInner<fs_imp::FileAttr> for Metadata {
    fn from_inner(attr: fs_imp::FileAttr) -> Metadata {
        Metadata(attr)
    }
}

impl FileTimes {
    /// 建立一個未設定任何時間的新 `FileTimes`。
    ///
    /// 在 [`File::set_times`] 中使用結果 `FileTimes` 不會修改任何時間戳記。
    #[stable(feature = "file_set_times", since = "1.75.0")]
    pub fn new() -> Self {
        Self::default()
    }

    /// 設定檔案的最後存取時間。
    #[stable(feature = "file_set_times", since = "1.75.0")]
    pub fn set_accessed(mut self, t: SystemTime) -> Self {
        self.0.set_accessed(t.into_inner());
        self
    }

    /// 設定檔案的最後修改時間。
    #[stable(feature = "file_set_times", since = "1.75.0")]
    pub fn set_modified(mut self, t: SystemTime) -> Self {
        self.0.set_modified(t.into_inner());
        self
    }
}

impl AsInnerMut<fs_imp::FileTimes> for FileTimes {
    fn as_inner_mut(&mut self) -> &mut fs_imp::FileTimes {
        &mut self.0
    }
}

// For implementing OS extension traits in `std::os`
#[stable(feature = "file_set_times", since = "1.75.0")]
impl Sealed for FileTimes {}

impl Permissions {
    /// 若這些權限描述的是唯讀（不可寫入）檔案則回傳 `true`。
    ///
    /// # 注意
    ///
    /// 此函式不考慮存取控制清單（ACL）、Unix 群組成員資格和其他細微差別。
    /// 因此，此函式的回傳值不能用來預測讀取或寫入檔案的嘗試是否真的會成功。
    ///
    /// # Windows
    ///
    /// 在 Windows 上，這會回傳 [`FILE_ATTRIBUTE_READONLY`](https://docs.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants)。
    /// 如果設定了 `FILE_ATTRIBUTE_READONLY`，則寫入檔案將失敗，但使用者仍可能有
    /// 權限變更此旗標。如果 *未* 設定 `FILE_ATTRIBUTE_READONLY`，則寫入仍可能因
    /// 缺少寫入權限而失敗。此屬性對目錄的行為取決於 Windows 版本。
    ///
    /// # Unix（包括 macOS）
    ///
    /// 在以 Unix 為基礎的平台上，這會檢查擁有者、群組或其他人的寫入權限位元
    /// 中是否有任何一個被設定。它不考慮其他任何事項，包括：
    ///
    /// * 目前使用者是否在檔案的指定群組中。
    /// * ACL 授予的權限。
    /// * `root` 使用者可以寫入沒有設定任何寫入位元的檔案。
    /// * 以唯讀模式掛載的檔案系統上的可寫入檔案。
    ///
    /// [`PermissionsExt`] trait 提供對權限位元的直接存取，但也不讀取 ACL。
    ///
    /// [`PermissionsExt`]: crate::os::unix::fs::PermissionsExt
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut f = File::create("foo.txt")?;
    ///     let metadata = f.metadata()?;
    ///
    ///     assert_eq!(false, metadata.permissions().readonly());
    ///     Ok(())
    /// }
    /// ```
    #[must_use = "call `set_readonly` to modify the readonly flag"]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn readonly(&self) -> bool {
        self.0.readonly()
    }

    /// 修改此權限集的唯讀旗標。如果 `readonly` 引數為 `true`，使用結果 `Permission`
    /// 將更新檔案權限以禁止寫入。反之，如果為 `false`，使用結果 `Permission` 將
    /// 更新檔案權限以允許寫入。
    ///
    /// 此操作**不會**修改檔案屬性。這只會變更此 `Permissions` 實例中這些屬性的
    /// 記憶體中的值。要修改檔案屬性，請使用 [`set_permissions`] 函式，它會將這些
    /// 屬性變更提交到檔案。
    ///
    /// # 注意
    ///
    /// `set_readonly(false)` 在 Unix 上會使檔案可被*所有使用者寫入*。
    /// 您可以在 Unix 上使用 [`PermissionsExt`] trait 來避免此問題。
    ///
    /// 它也不考慮存取控制清單（ACL）或 Unix 群組成員資格。
    ///
    /// # Windows
    ///
    /// 在 Windows 上，這會設定或清除 [`FILE_ATTRIBUTE_READONLY`](https://docs.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants)。
    /// 如果設定了 `FILE_ATTRIBUTE_READONLY`，則寫入檔案將失敗，但使用者仍可能有
    /// 權限變更此旗標。如果 *未* 設定 `FILE_ATTRIBUTE_READONLY`，如果使用者沒有
    /// 寫入檔案的權限，寫入仍可能失敗。
    ///
    /// 在 Windows 7 及更早版本中，此屬性可防止刪除空目錄，但不能防止修改目錄內容。
    /// 在較新版本的 Windows 中，目錄會忽略此屬性。
    ///
    /// # Unix（包括 macOS）
    ///
    /// 在以 Unix 為基礎的平台上，這會為擁有者、群組*和*其他人設定或清除寫入存取
    /// 位元，分別等同於 `chmod a+w <file>` 或 `chmod a-w <file>`。後者將為所有
    /// 使用者授予寫入存取權限！您可以在 Unix 上使用 [`PermissionsExt`] trait
    /// 來避免此問題。
    ///
    /// [`PermissionsExt`]: crate::os::unix::fs::PermissionsExt
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let f = File::create("foo.txt")?;
    ///     let metadata = f.metadata()?;
    ///     let mut permissions = metadata.permissions();
    ///
    ///     permissions.set_readonly(true);
    ///
    ///     // filesystem doesn't change, only the in memory state of the
    ///     // readonly permission
    ///     assert_eq!(false, metadata.permissions().readonly());
    ///
    ///     // just this particular `permissions`.
    ///     assert_eq!(true, permissions.readonly());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn set_readonly(&mut self, readonly: bool) {
        self.0.set_readonly(readonly)
    }
}

impl FileType {
    /// 測試此檔案型別是否代表目錄。
    /// 結果與 [`is_file`] 和 [`is_symlink`] 的結果互斥；
    /// 這些測試中最多只有零個或一個可以通過。
    ///
    /// [`is_file`]: FileType::is_file
    /// [`is_symlink`]: FileType::is_symlink
    ///
    /// # 範例
    ///
    /// ```no_run
    /// fn main() -> std::io::Result<()> {
    ///     use std::fs;
    ///
    ///     let metadata = fs::metadata("foo.txt")?;
    ///     let file_type = metadata.file_type();
    ///
    ///     assert_eq!(file_type.is_dir(), false);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "file_type", since = "1.1.0")]
    pub fn is_dir(&self) -> bool {
        self.0.is_dir()
    }

    /// 測試此檔案型別是否代表一般檔案。
    /// 結果與 [`is_dir`] 和 [`is_symlink`] 的結果互斥；
    /// 這些測試中最多只有零個或一個可以通過。
    ///
    /// 當目標只是從來源讀取（或寫入到來源）時，測試來源是否可讀（或可寫）最可靠
    /// 的方法是嘗試開啟它。只使用 `is_file` 可能會破壞工作流程，例如在類 Unix 系統
    /// 上的 `diff <( prog_a )`。詳情請參閱 [`File::open`] 或 [`OpenOptions::open`]。
    ///
    /// [`is_dir`]: FileType::is_dir
    /// [`is_symlink`]: FileType::is_symlink
    ///
    /// # 範例
    ///
    /// ```no_run
    /// fn main() -> std::io::Result<()> {
    ///     use std::fs;
    ///
    ///     let metadata = fs::metadata("foo.txt")?;
    ///     let file_type = metadata.file_type();
    ///
    ///     assert_eq!(file_type.is_file(), true);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "file_type", since = "1.1.0")]
    pub fn is_file(&self) -> bool {
        self.0.is_file()
    }

    /// 測試此檔案型別是否代表符號連結。
    /// 結果與 [`is_dir`] 和 [`is_file`] 的結果互斥；
    /// 這些測試中最多只有零個或一個可以通過。
    ///
    /// 底層的 [`Metadata`] 結構需要使用 [`fs::symlink_metadata`] 函式而不是
    /// [`fs::metadata`] 函式來取得。[`fs::metadata`] 函式會追蹤符號連結，
    /// 因此 [`is_symlink`] 對目標檔案總是回傳 `false`。
    ///
    /// [`fs::metadata`]: metadata
    /// [`fs::symlink_metadata`]: symlink_metadata
    /// [`is_dir`]: FileType::is_dir
    /// [`is_file`]: FileType::is_file
    /// [`is_symlink`]: FileType::is_symlink
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let metadata = fs::symlink_metadata("foo.txt")?;
    ///     let file_type = metadata.file_type();
    ///
    ///     assert_eq!(file_type.is_symlink(), false);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "file_type", since = "1.1.0")]
    pub fn is_symlink(&self) -> bool {
        self.0.is_symlink()
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for FileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileType")
            .field("is_file", &self.is_file())
            .field("is_dir", &self.is_dir())
            .field("is_symlink", &self.is_symlink())
            .finish_non_exhaustive()
    }
}

impl AsInner<fs_imp::FileType> for FileType {
    #[inline]
    fn as_inner(&self) -> &fs_imp::FileType {
        &self.0
    }
}

impl FromInner<fs_imp::FilePermissions> for Permissions {
    fn from_inner(f: fs_imp::FilePermissions) -> Permissions {
        Permissions(f)
    }
}

impl AsInner<fs_imp::FilePermissions> for Permissions {
    #[inline]
    fn as_inner(&self) -> &fs_imp::FilePermissions {
        &self.0
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Iterator for ReadDir {
    type Item = io::Result<DirEntry>;

    fn next(&mut self) -> Option<io::Result<DirEntry>> {
        self.0.next().map(|entry| entry.map(DirEntry))
    }
}

impl DirEntry {
    /// 回傳此項目代表的檔案的完整路徑。
    ///
    /// 完整路徑是透過將 `read_dir` 的原始路徑與此項目的檔案名稱連接而建立的。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     for entry in fs::read_dir(".")? {
    ///         let dir = entry?;
    ///         println!("{:?}", dir.path());
    ///     }
    ///     Ok(())
    /// }
    /// ```
    ///
    /// 這會印出如下輸出：
    ///
    /// ```text
    /// "./whatever.txt"
    /// "./foo.html"
    /// "./hello_world.rs"
    /// ```
    ///
    /// 確切的文字當然取決於您在 `.` 中有哪些檔案。
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn path(&self) -> PathBuf {
        self.0.path()
    }

    /// 回傳此項目指向的檔案的元資料。
    ///
    /// 如果此項目指向符號連結，此函式不會追蹤符號連結。
    /// 要追蹤符號連結，請使用 [`fs::metadata`] 或 [`fs::File::metadata`]。
    ///
    /// [`fs::metadata`]: metadata
    /// [`fs::File::metadata`]: File::metadata
    ///
    /// # 平台特定行為
    ///
    /// 在 Windows 上，此函式呼叫成本低（不需要額外的系統呼叫），但在 Unix 平台上，
    /// 此函式等同於在路徑上呼叫 `symlink_metadata`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::fs;
    ///
    /// if let Ok(entries) = fs::read_dir(".") {
    ///     for entry in entries {
    ///         if let Ok(entry) = entry {
    ///             // Here, `entry` is a `DirEntry`.
    ///             if let Ok(metadata) = entry.metadata() {
    ///                 // Now let's show our entry's permissions!
    ///                 println!("{:?}: {:?}", entry.path(), metadata.permissions());
    ///             } else {
    ///                 println!("Couldn't get metadata for {:?}", entry.path());
    ///             }
    ///         }
    ///     }
    /// }
    /// ```
    #[stable(feature = "dir_entry_ext", since = "1.1.0")]
    pub fn metadata(&self) -> io::Result<Metadata> {
        self.0.metadata().map(Metadata)
    }

    /// 回傳此項目指向的檔案的檔案型別。
    ///
    /// 如果此項目指向符號連結，此函式不會追蹤符號連結。
    ///
    /// # 平台特定行為
    ///
    /// 在 Windows 和大多數 Unix 平台上，此函式呼叫是免費的（不需要額外的系統呼叫），
    /// 但某些 Unix 平台可能需要等同於呼叫 `symlink_metadata` 才能了解目標檔案型別。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::fs;
    ///
    /// if let Ok(entries) = fs::read_dir(".") {
    ///     for entry in entries {
    ///         if let Ok(entry) = entry {
    ///             // Here, `entry` is a `DirEntry`.
    ///             if let Ok(file_type) = entry.file_type() {
    ///                 // Now let's show our entry's file type!
    ///                 println!("{:?}: {:?}", entry.path(), file_type);
    ///             } else {
    ///                 println!("Couldn't get file type for {:?}", entry.path());
    ///             }
    ///         }
    ///     }
    /// }
    /// ```
    #[stable(feature = "dir_entry_ext", since = "1.1.0")]
    pub fn file_type(&self) -> io::Result<FileType> {
        self.0.file_type().map(FileType)
    }

    /// 回傳此目錄項目的檔案名稱，不包含任何前置路徑元件。
    ///
    /// 例如，對於以下所有路徑，此函式的輸出都將是 "foo"：
    /// - "./foo"
    /// - "/the/foo"
    /// - "../../foo"
    ///
    /// # 範例
    ///
    /// ```
    /// use std::fs;
    ///
    /// if let Ok(entries) = fs::read_dir(".") {
    ///     for entry in entries {
    ///         if let Ok(entry) = entry {
    ///             // Here, `entry` is a `DirEntry`.
    ///             println!("{:?}", entry.file_name());
    ///         }
    ///     }
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "dir_entry_ext", since = "1.1.0")]
    pub fn file_name(&self) -> OsString {
        self.0.file_name()
    }
}

#[stable(feature = "dir_entry_debug", since = "1.13.0")]
impl fmt::Debug for DirEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("DirEntry").field(&self.path()).finish()
    }
}

impl AsInner<fs_imp::DirEntry> for DirEntry {
    #[inline]
    fn as_inner(&self) -> &fs_imp::DirEntry {
        &self.0
    }
}

/// 從檔案系統中移除一個檔案。
///
/// 請注意，不保證檔案會立即被刪除（例如，根據平台不同，其他開啟的檔案描述符
/// 可能會阻止立即移除）。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `unlink` 函式。在 Windows 上，使用 `DeleteFile`，
/// 或對唯讀檔案使用 `CreateFileW` 和 `SetInformationByHandle`。
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * `path` 指向一個目錄。
/// * 檔案不存在。
/// * 使用者沒有移除檔案的權限。
///
/// 只有在給定的路徑不存在時，此函式才會回傳 `NotFound` 類型的錯誤。請注意，
/// 反過來並不成立，即如果路徑不存在，其移除可能因多種原因而失敗，例如權限不足。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::remove_file("a.txt")?;
///     Ok(())
/// }
/// ```
#[doc(alias = "rm", alias = "unlink", alias = "DeleteFile")]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn remove_file<P: AsRef<Path>>(path: P) -> io::Result<()> {
    fs_imp::remove_file(path.as_ref())
}

/// 給定一個路徑，查詢檔案系統以取得有關檔案、目錄等的資訊。
///
/// 此函式將追蹤符號連結以查詢目標檔案的資訊。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `stat` 函式和 Windows 上的
/// `GetFileInformationByHandle` 函式。請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * 使用者沒有對 `path` 執行 `metadata` 呼叫的權限。
/// * `path` 不存在。
///
/// # 範例
///
/// ```rust,no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     let attr = fs::metadata("/some/file/path.txt")?;
///     // inspect attr ...
///     Ok(())
/// }
/// ```
#[doc(alias = "stat")]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn metadata<P: AsRef<Path>>(path: P) -> io::Result<Metadata> {
    fs_imp::metadata(path.as_ref()).map(Metadata)
}

/// 在不追蹤符號連結的情況下查詢有關檔案的元資料。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `lstat` 函式和 Windows 上的
/// `GetFileInformationByHandle` 函式。請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * 使用者沒有對 `path` 執行 `metadata` 呼叫的權限。
/// * `path` 不存在。
///
/// # 範例
///
/// ```rust,no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     let attr = fs::symlink_metadata("/some/file/path.txt")?;
///     // inspect attr ...
///     Ok(())
/// }
/// ```
#[doc(alias = "lstat")]
#[stable(feature = "symlink_metadata", since = "1.1.0")]
pub fn symlink_metadata<P: AsRef<Path>>(path: P) -> io::Result<Metadata> {
    fs_imp::symlink_metadata(path.as_ref()).map(Metadata)
}

/// 將檔案或目錄重新命名為新名稱，若 `to` 已存在則替換原始檔案。
///
/// 如果新名稱在不同的掛載點上，則此操作不起作用。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `rename` 函式和 Windows 上的 `MoveFileExW`
/// 或 `SetFileInformationByHandle` 函式。
///
/// 因此，當 `from` 和 `to` 都存在時的行為有所不同。在 Unix 上，如果 `from` 是
/// 目錄，`to` 也必須是（空的）目錄。如果 `from` 不是目錄，`to` 也必須不是目錄。
/// 在 Windows 10 1607 及更高版本上，如果檔案系統支援 `FileRenameInfoEx`，
/// 則行為相同；否則，`from` 可以是任何東西，但 `to` *不得*是目錄。
///
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * `from` 不存在。
/// * 使用者沒有查看內容的權限。
/// * `from` 和 `to` 在不同的檔案系統上。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::rename("a.txt", "b.txt")?; // Rename a.txt to b.txt
///     Ok(())
/// }
/// ```
#[doc(alias = "mv", alias = "MoveFile", alias = "MoveFileEx")]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn rename<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> io::Result<()> {
    fs_imp::rename(from.as_ref(), to.as_ref())
}

/// 將一個檔案的內容複製到另一個檔案。此函式也會將原始檔案的權限位元複製到
/// 目標檔案。
///
/// 此函式將**覆蓋** `to` 的內容。
///
/// 請注意，如果 `from` 和 `to` 都指向同一個檔案，則此操作可能會截斷該檔案。
///
/// 成功時，回傳已複製的總位元組數，它等於 `metadata` 回報的 `to` 檔案的長度。
///
/// 如果您想將一個檔案的內容複製到另一個檔案且您正在使用 [`File`]，
/// 請參閱 [`io::copy`](io::copy()) 函式。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `open` 函式，`from` 使用 `O_RDONLY`，
/// `to` 使用 `O_WRONLY`、`O_CREAT` 和 `O_TRUNC`。
/// 回傳的檔案描述符設定了 `O_CLOEXEC`。
///
/// 在 Linux（包括 Android）上，此函式嘗試使用 `copy_file_range(2)`，
/// 如果不可能則回退到讀取和寫入。
///
/// 在 Windows 上，此函式目前對應 `CopyFileEx`。會複製備用 NTFS 串流，
/// 但此函式只回傳主串流的大小。
///
/// 在 MacOS 上，此函式對應 `fclonefileat` 和 `fcopyfile`。
///
/// 請注意，平台特定行為[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * `from` 既不是一般檔案也不是指向一般檔案的符號連結。
/// * `from` 不存在。
/// * 目前行程沒有讀取 `from` 或寫入 `to` 的權限。
/// * `to` 的父目錄不存在。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::copy("foo.txt", "bar.txt")?;  // Copy foo.txt to bar.txt
///     Ok(())
/// }
/// ```
#[doc(alias = "cp")]
#[doc(alias = "CopyFile", alias = "CopyFileEx")]
#[doc(alias = "fclonefileat", alias = "fcopyfile")]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn copy<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> io::Result<u64> {
    fs_imp::copy(from.as_ref(), to.as_ref())
}

/// 在檔案系統上建立一個新的硬連結。
///
/// `link` 路徑將是指向 `original` 路徑的連結。請注意，系統通常要求這兩個路徑
/// 都位於同一個檔案系統上。
///
/// 如果 `original` 命名了一個符號連結，是否追蹤符號連結是平台特定的。在可以
/// 不追蹤的平台上，它不會被追蹤，且建立的硬連結指向符號連結本身。
///
/// # 平台特定行為
///
/// 此函式目前對應 Windows 上的 `CreateHardLink` 函式。在大多數 Unix 系統上，
/// 它對應不帶旗標的 `linkat` 函式。在 Android、VxWorks 和 Redox 上，它對應
/// `link` 函式。在 MacOS 上，如果 `linkat` 可用則使用它，但在非常舊的系統上
/// 如果 `linkat` 不可用，則在執行期改用 `link`。
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * `original` 路徑不是檔案或不存在。
/// * `link` 路徑已存在。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::hard_link("a.txt", "b.txt")?; // Hard link a.txt to b.txt
///     Ok(())
/// }
/// ```
#[doc(alias = "CreateHardLink", alias = "linkat")]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn hard_link<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
    fs_imp::hard_link(original.as_ref(), link.as_ref())
}

/// 在檔案系統上建立一個新的符號連結。
///
/// `link` 路徑將是指向 `original` 路徑的符號連結。在 Windows 上，這將是檔案符號連結，
/// 而非目錄符號連結；因此，應該改用平台特定的 [`std::os::unix::fs::symlink`]
/// 和 [`std::os::windows::fs::symlink_file`] 或 [`symlink_dir`] 以明確表達意圖。
///
/// [`std::os::unix::fs::symlink`]: crate::os::unix::fs::symlink
/// [`std::os::windows::fs::symlink_file`]: crate::os::windows::fs::symlink_file
/// [`symlink_dir`]: crate::os::windows::fs::symlink_dir
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::soft_link("a.txt", "b.txt")?;
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(
    since = "1.1.0",
    note = "replaced with std::os::unix::fs::symlink and \
            std::os::windows::fs::{symlink_file, symlink_dir}"
)]
pub fn soft_link<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
    fs_imp::symlink(original.as_ref(), link.as_ref())
}

/// 讀取符號連結，回傳連結指向的檔案。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `readlink` 函式和 Windows 上帶有
/// `FILE_FLAG_OPEN_REPARSE_POINT` 和 `FILE_FLAG_BACKUP_SEMANTICS` 旗標的
/// `CreateFile` 函式。請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * `path` 不是符號連結。
/// * `path` 不存在。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     let path = fs::read_link("a.txt")?;
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
pub fn read_link<P: AsRef<Path>>(path: P) -> io::Result<PathBuf> {
    fs_imp::read_link(path.as_ref())
}

/// 回傳路徑的規範化絕對形式，所有中間元件都已正規化且符號連結已解析。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `realpath` 函式和 Windows 上的 `CreateFile`
/// 和 `GetFinalPathNameByHandle` 函式。請注意，這[在未來可能會改變][changes]。
///
/// 在 Windows 上，這會將路徑轉換為使用[擴充長度路徑][path]語法，這允許您的程式
/// 使用較長的路徑名稱，但這意味著您只能將以反斜線分隔的路徑連接到它，並且它可能
/// 與其他應用程式不相容（如果在命令列上傳遞給應用程式，或寫入另一個應用程式可能
/// 讀取的檔案）。
///
/// [changes]: io#platform-specific-behavior
/// [path]: https://docs.microsoft.com/en-us/windows/win32/fileio/naming-a-file
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * `path` 不存在。
/// * 路徑中的非最終元件不是目錄。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     let path = fs::canonicalize("../a/../foo.txt")?;
///     Ok(())
/// }
/// ```
#[doc(alias = "realpath")]
#[doc(alias = "GetFinalPathNameByHandle")]
#[stable(feature = "fs_canonicalize", since = "1.5.0")]
pub fn canonicalize<P: AsRef<Path>>(path: P) -> io::Result<PathBuf> {
    fs_imp::canonicalize(path.as_ref())
}

/// 在提供的路徑處建立一個新的空目錄。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `mkdir` 函式和 Windows 上的 `CreateDirectoryW` 函式。
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// **注意**：如果給定路徑的父路徑不存在，此函式將回傳錯誤。要同時建立目錄及其
/// 所有缺失的父路徑，請使用 [`create_dir_all`] 函式。
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * 使用者沒有在 `path` 處建立目錄的權限。
/// * 給定路徑的父路徑不存在。（要同時建立目錄及其所有缺失的父路徑，
///   請使用 [`create_dir_all`] 函式。）
/// * `path` 已存在。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::create_dir("/some/dir")?;
///     Ok(())
/// }
/// ```
#[doc(alias = "mkdir", alias = "CreateDirectory")]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "fs_create_dir")]
pub fn create_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    DirBuilder::new().create(path.as_ref())
}

/// 遞迴地建立目錄及其所有缺失的父元件。
///
/// 此函式不是原子的。如果它回傳錯誤，它已能建立的任何父元件將保留。
///
/// 如果傳遞空路徑給此函式，它總是成功而不建立任何目錄。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上對 `mkdir` 函式的多次呼叫和 Windows 上的
/// `CreateDirectoryW` 函式。
///
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 如果路徑中指定的任何目錄不存在且無法建立，此函式將回傳錯誤。
/// 可能存在其他錯誤條件；詳情請參閱 [`fs::create_dir`]。
///
/// 對於在 `path` 中指定的任何目錄因被同時建立而無法建立的情況，
/// 有一個值得注意的例外。此類情況被視為成功。也就是說，從多個執行緒或行程
/// 同時呼叫 `create_dir_all` 保證不會因為與自身的競爭條件而失敗。
///
/// [`fs::create_dir`]: create_dir
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::create_dir_all("/some/dir")?;
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
pub fn create_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> {
    DirBuilder::new().recursive(true).create(path.as_ref())
}

/// 移除一個空目錄。
///
/// 如果您想移除非空目錄及其所有內容（遞迴地），請考慮改用 [`remove_dir_all`]。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `rmdir` 函式和 Windows 上的 `RemoveDirectory` 函式。
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * `path` 不存在。
/// * `path` 不是目錄。
/// * 使用者沒有移除所提供 `path` 處的目錄的權限。
/// * 目錄不為空。
///
/// 只有在給定的路徑不存在時，此函式才會回傳 `NotFound` 類型的錯誤。請注意，
/// 反過來並不成立，即如果路徑不存在，其移除可能因多種原因而失敗，例如權限不足。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::remove_dir("/some/dir")?;
///     Ok(())
/// }
/// ```
#[doc(alias = "rmdir", alias = "RemoveDirectory")]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn remove_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    fs_imp::remove_dir(path.as_ref())
}

/// 在移除所有內容後，移除此路徑處的目錄。請謹慎使用！
///
/// 此函式**不會**追蹤符號連結，只會移除符號連結本身。
///
/// # 平台特定行為
///
/// 這些實作細節[在未來可能會改變][changes]。
///
/// - "類 Unix"：預設情況下，此函式目前對應 Unix 系列平台上的
/// `openat`、`fdopendir`、`unlinkat` 和 `lstat`，除非另有說明。
/// - "Windows"：此函式目前對應 `CreateFileW`、`GetFileInformationByHandleEx`、
/// `SetFileInformationByHandle` 和 `NtCreateFile`。
///
/// ## 檢查時間到使用時間（TOCTOU）競爭條件
/// 請參閱[模組層級的 TOCTOU 說明](self#time-of-check-to-time-of-use-toctou)。
///
/// 在大多數平台上，`fs::remove_dir_all` 預設情況下會防止符號連結 TOCTOU 競爭。
/// 但在以下平台上，不提供此保護，不應在安全敏感的上下文中使用此函式：
/// - **Miri**：即使在模擬底層實作會防止 TOCTOU 競爭的目標時，Miri 也不會這樣做。
/// - **Redox OS**：此函式不能防止 TOCTOU 競爭，因為 Redox 未實作所需的平台支援。
///
/// [TOCTOU]: self#time-of-check-to-time-of-use-toctou
/// [changes]: io#platform-specific-behavior
///
/// # 錯誤
///
/// 請參閱 [`fs::remove_file`] 和 [`fs::remove_dir`]。
///
/// 如果 [`remove_dir`] 或 [`remove_file`] 對*任何*組成路徑（*包括*根 `path`）失敗，
/// [`remove_dir_all`] 將失敗。因此：
///
/// - 您要刪除的目錄*必須*存在，這意味著此函式*不是冪等的*。
/// - 如果 `path` *不是*目錄，[`remove_dir_all`] 將失敗。
///
/// 如果您的使用情境不需要驗證移除操作，請考慮忽略錯誤。
///
/// 如果目錄被同時寫入，此函式可能回傳 [`io::ErrorKind::DirectoryNotEmpty`]，
/// 這通常表示部分但不是全部內容已被移除。
/// 只有在沒有發生任何移除操作時，才回傳 [`io::ErrorKind::NotFound`]。
///
/// [`fs::remove_file`]: remove_file
/// [`fs::remove_dir`]: remove_dir
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::remove_dir_all("/some/dir")?;
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
pub fn remove_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> {
    fs_imp::remove_dir_all(path.as_ref())
}

/// 回傳目錄中項目的疊代器。
///
/// 疊代器將產生 <code>[io::Result]<[DirEntry]></code> 的實例。
/// 疊代器最初建立後可能會遇到新的錯誤。
/// 當前目錄和父目錄的項目（通常是 `.` 和 `..`）會被跳過。
///
/// `read_dir` 在各次呼叫之間回傳項目的順序可能會改變。如果需要可重現的順序，
/// 應該明確地對項目進行排序。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `opendir` 函式和 Windows 上的 `FindFirstFileEx` 函式。
/// 推進疊代器目前對應 Unix 上的 `readdir` 和 Windows 上的 `FindNextFile`。
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// 此疊代器回傳項目的順序取決於平台和檔案系統。
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * 提供的 `path` 不存在。
/// * 行程沒有查看內容的權限。
/// * `path` 指向非目錄檔案。
///
/// # 範例
///
/// ```
/// use std::io;
/// use std::fs::{self, DirEntry};
/// use std::path::Path;
///
/// // one possible implementation of walking a directory only visiting files
/// fn visit_dirs(dir: &Path, cb: &dyn Fn(&DirEntry)) -> io::Result<()> {
///     if dir.is_dir() {
///         for entry in fs::read_dir(dir)? {
///             let entry = entry?;
///             let path = entry.path();
///             if path.is_dir() {
///                 visit_dirs(&path, cb)?;
///             } else {
///                 cb(&entry);
///             }
///         }
///     }
///     Ok(())
/// }
/// ```
///
/// ```rust,no_run
/// use std::{fs, io};
///
/// fn main() -> io::Result<()> {
///     let mut entries = fs::read_dir(".")?
///         .map(|res| res.map(|e| e.path()))
///         .collect::<Result<Vec<_>, io::Error>>()?;
///
///     // The order in which `read_dir` returns entries is not guaranteed. If reproducible
///     // ordering is required the entries should be explicitly sorted.
///
///     entries.sort();
///
///     // The entries have now been sorted by their path.
///
///     Ok(())
/// }
/// ```
#[doc(alias = "ls", alias = "opendir", alias = "FindFirstFile", alias = "FindNextFile")]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn read_dir<P: AsRef<Path>>(path: P) -> io::Result<ReadDir> {
    fs_imp::read_dir(path.as_ref()).map(ReadDir)
}

/// 變更在檔案或目錄上找到的權限。
///
/// # 平台特定行為
///
/// 此函式目前對應 Unix 上的 `chmod` 函式和 Windows 上的 `SetFileAttributes` 函式。
/// 請注意，這[在未來可能會改變][changes]。
///
/// [changes]: io#platform-specific-behavior
///
/// ## 符號連結
/// 在類 UNIX 系統上，此函式將更新符號連結指向的檔案的權限位元。
///
/// 請注意，此行為可能導致權限提升漏洞，其中在一個目錄中建立符號連結的能力
/// 允許您導致另一個檔案或目錄的權限被修改。
///
/// 因此，應避免將此函式與符號連結一起使用。
/// 在可能的情況下，應在建立時設定權限。
///
/// # 原理
/// POSIX 未指定 `lchmod` 函式，
/// 且無論設定了什麼權限位元，都可以追蹤符號連結。
///
/// # 錯誤
///
/// 此函式將在以下情況下回傳錯誤，但不限於這些情況：
///
/// * `path` 不存在。
/// * 使用者沒有變更檔案屬性的權限。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// fn main() -> std::io::Result<()> {
///     let mut perms = fs::metadata("foo.txt")?.permissions();
///     perms.set_readonly(true);
///     fs::set_permissions("foo.txt", perms)?;
///     Ok(())
/// }
/// ```
#[doc(alias = "chmod", alias = "SetFileAttributes")]
#[stable(feature = "set_permissions", since = "1.1.0")]
pub fn set_permissions<P: AsRef<Path>>(path: P, perm: Permissions) -> io::Result<()> {
    fs_imp::set_permissions(path.as_ref(), perm.0)
}

/// 設定檔案的權限，除非它是符號連結。
///
/// 請注意，非最終路徑元素允許是符號連結。
///
/// # 平台特定行為
///
/// 目前在 Windows 上未實作。
///
/// 在 Unix 平台上，如果最後一個元素是符號連結，則會導致 [`FilesystemLoop`] 錯誤。
///
/// 此行為在未來可能會改變。
///
/// [`FilesystemLoop`]: crate::io::ErrorKind::FilesystemLoop
#[doc(alias = "chmod", alias = "SetFileAttributes")]
#[unstable(feature = "set_permissions_nofollow", issue = "141607")]
pub fn set_permissions_nofollow<P: AsRef<Path>>(path: P, perm: Permissions) -> io::Result<()> {
    fs_imp::set_permissions_nofollow(path.as_ref(), perm)
}

impl DirBuilder {
    /// 建立一組新的選項，所有平台使用預設的模式/安全設定，且為非遞迴模式。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::fs::DirBuilder;
    ///
    /// let builder = DirBuilder::new();
    /// ```
    #[stable(feature = "dir_builder", since = "1.6.0")]
    #[must_use]
    pub fn new() -> DirBuilder {
        DirBuilder { inner: fs_imp::DirBuilder::new(), recursive: false }
    }

    /// 指示應遞迴地建立目錄，建立所有父目錄。不存在的父目錄將以相同的
    /// 安全性和權限設定建立。
    ///
    /// 此選項預設為 `false`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::fs::DirBuilder;
    ///
    /// let mut builder = DirBuilder::new();
    /// builder.recursive(true);
    /// ```
    #[stable(feature = "dir_builder", since = "1.6.0")]
    pub fn recursive(&mut self, recursive: bool) -> &mut Self {
        self.recursive = recursive;
        self
    }

    /// 使用此建構器中設定的選項建立指定的目錄。
    ///
    /// 如果目錄已存在，除非啟用了遞迴模式，否則視為錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::{self, DirBuilder};
    ///
    /// let path = "/tmp/foo/bar/baz";
    /// DirBuilder::new()
    ///     .recursive(true)
    ///     .create(path).unwrap();
    ///
    /// assert!(fs::metadata(path).unwrap().is_dir());
    /// ```
    #[stable(feature = "dir_builder", since = "1.6.0")]
    pub fn create<P: AsRef<Path>>(&self, path: P) -> io::Result<()> {
        self._create(path.as_ref())
    }

    fn _create(&self, path: &Path) -> io::Result<()> {
        if self.recursive { self.create_dir_all(path) } else { self.inner.mkdir(path) }
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        // if path's parent is None, it is "/" path, which should
        // return Ok immediately
        if path == Path::new("") || path.parent() == None {
            return Ok(());
        }

        let ancestors = path.ancestors();
        let mut uncreated_dirs = 0;

        for ancestor in ancestors {
            // for relative paths like "foo/bar", the parent of
            // "foo" will be "" which there's no need to invoke
            // a mkdir syscall on
            if ancestor == Path::new("") || ancestor.parent() == None {
                break;
            }

            match self.inner.mkdir(ancestor) {
                Ok(()) => break,
                Err(e) if e.kind() == io::ErrorKind::NotFound => uncreated_dirs += 1,
                // we check if the err is AlreadyExists for two reasons
                //    - in case the path exists as a *file*
                //    - and to avoid calls to .is_dir() in case of other errs
                //      (i.e. PermissionDenied)
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && ancestor.is_dir() => break,
                Err(e) => return Err(e),
            }
        }

        // collect only the uncreated directories w/o letting the vec resize
        let mut uncreated_dirs_vec = Vec::with_capacity(uncreated_dirs);
        uncreated_dirs_vec.extend(ancestors.take(uncreated_dirs));

        for uncreated_dir in uncreated_dirs_vec.iter().rev() {
            if let Err(e) = self.inner.mkdir(uncreated_dir) {
                if e.kind() != io::ErrorKind::AlreadyExists || !uncreated_dir.is_dir() {
                    return Err(e);
                }
            }
        }

        Ok(())
    }
}

impl AsInnerMut<fs_imp::DirBuilder> for DirBuilder {
    #[inline]
    fn as_inner_mut(&mut self) -> &mut fs_imp::DirBuilder {
        &mut self.inner
    }
}

/// 如果路徑指向現有的實體，則回傳 `Ok(true)`。
///
/// 此函式將追蹤符號連結以查詢目標檔案的資訊。如果是損壞的符號連結，
/// 則回傳 `Ok(false)`。
///
/// 與 [`Path::exists`] 方法不同，只有在路徑被_驗證_為存在或不存在時，
/// 此函式才會回傳 `Ok(true)` 或 `Ok(false)`。如果其存在性既無法確認也無法
/// 否認，則會改為傳播 `Err(_)`。例如，如果某個父目錄的列出權限被拒絕，
/// 就可能出現這種情況。
///
/// 請注意，雖然這避免了 `exists()` 方法的一些陷阱，但它仍然無法防止
/// 檢查時間到使用時間（[TOCTOU]）的錯誤。您應該只在這些錯誤不成問題的
/// 場景中使用它。
///
/// # 範例
///
/// ```no_run
/// use std::fs;
///
/// assert!(!fs::exists("does_not_exist.txt").expect("Can't check existence of file does_not_exist.txt"));
/// assert!(fs::exists("/root/secret_file.txt").is_err());
/// ```
///
/// [`Path::exists`]: crate::path::Path::exists
/// [TOCTOU]: self#time-of-check-to-time-of-use-toctou
#[stable(feature = "fs_try_exists", since = "1.81.0")]
#[inline]
pub fn exists<P: AsRef<Path>>(path: P) -> io::Result<bool> {
    fs_imp::exists(path.as_ref())
}
