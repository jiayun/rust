//! [`std::fs`] 模組中基礎型別的 Windows 特定擴充。
//!
//! [`std::fs`]: crate::fs

#![stable(feature = "rust1", since = "1.0.0")]

use crate::fs::{self, Metadata, OpenOptions};
use crate::io::BorrowedCursor;
use crate::path::Path;
use crate::sealed::Sealed;
use crate::sys::{AsInner, AsInnerMut, IntoInner};
use crate::time::SystemTime;
use crate::{io, sys};

/// [`fs::File`] 的 Windows 特定擴充。
#[stable(feature = "file_offset", since = "1.15.0")]
pub trait FileExt {
    /// 定位到指定位置並讀取若干位元組。
    ///
    /// 回傳實際讀取的位元組數。
    ///
    /// 偏移量是相對於檔案起始位置的，因此與目前游標無關。
    /// 目前游標**會**受到此函式影響，執行後會被設置到讀取結束的位置。
    ///
    /// 讀取超過檔案結尾時，永遠回傳長度 0。
    ///
    /// 請注意，與 `File::read` 類似，回傳短讀取並非錯誤。
    /// 發生短讀取時，檔案指標仍然會被更新。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::fs::File;
    /// use std::os::windows::prelude::*;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut file = File::open("foo.txt")?;
    ///     let mut buffer = [0; 10];
    ///
    ///     // Read 10 bytes, starting 72 bytes from the
    ///     // start of the file.
    ///     file.seek_read(&mut buffer[..], 72)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_offset", since = "1.15.0")]
    fn seek_read(&self, buf: &mut [u8], offset: u64) -> io::Result<usize>;

    /// 定位到指定位置並將若干位元組讀入緩衝區。
    ///
    /// 此方法等同於 [`seek_read`](FileExt::seek_read)，差別在於接受
    /// [`BorrowedCursor`] 而非 `&mut [u8]`，以便與未初始化的緩衝區一起使用。
    /// 新資料將附加到 `buf` 的現有內容之後。
    ///
    /// 讀取超過檔案結尾時，永遠成功且不讀取任何位元組。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(core_io_borrowed_buf)]
    /// #![feature(read_buf_at)]
    ///
    /// use std::io;
    /// use std::io::BorrowedBuf;
    /// use std::fs::File;
    /// use std::mem::MaybeUninit;
    /// use std::os::windows::prelude::*;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut file = File::open("pi.txt")?;
    ///
    ///     // Read some bytes starting from offset 2
    ///     let mut buf: [MaybeUninit<u8>; 10] = [MaybeUninit::uninit(); 10];
    ///     let mut buf = BorrowedBuf::from(buf.as_mut_slice());
    ///     file.seek_read_buf(buf.unfilled(), 2)?;
    ///
    ///     assert!(buf.filled().starts_with(b"1"));
    ///
    ///     Ok(())
    /// }
    /// ```
    #[unstable(feature = "read_buf_at", issue = "140771")]
    fn seek_read_buf(&self, buf: BorrowedCursor<'_>, offset: u64) -> io::Result<()> {
        io::default_read_buf(|b| self.seek_read(b, offset), buf)
    }

    /// 定位到指定位置並寫入若干位元組。
    ///
    /// 回傳實際寫入的位元組數。
    ///
    /// 偏移量是相對於檔案起始位置的，因此與目前游標無關。
    /// 目前游標**會**受到此函式影響，執行後會被設置到寫入結束的位置。
    ///
    /// 當寫入超過檔案結尾時，檔案會適當地延伸，且中間的位元組會被設為零。
    ///
    /// 請注意，與 `File::write` 類似，回傳短寫入並非錯誤。
    /// 發生短寫入時，檔案指標仍然會被更新。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::File;
    /// use std::os::windows::prelude::*;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut buffer = File::create("foo.txt")?;
    ///
    ///     // Write a byte string starting 72 bytes from
    ///     // the start of the file.
    ///     buffer.seek_write(b"some bytes", 72)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "file_offset", since = "1.15.0")]
    fn seek_write(&self, buf: &[u8], offset: u64) -> io::Result<usize>;
}

#[stable(feature = "file_offset", since = "1.15.0")]
impl FileExt for fs::File {
    fn seek_read(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        self.as_inner().read_at(buf, offset)
    }

    fn seek_read_buf(&self, buf: BorrowedCursor<'_>, offset: u64) -> io::Result<()> {
        self.as_inner().read_buf_at(buf, offset)
    }

    fn seek_write(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
        self.as_inner().write_at(buf, offset)
    }
}

/// [`fs::OpenOptions`] 的 Windows 特定擴充。
#[stable(feature = "open_options_ext", since = "1.10.0")]
pub trait OpenOptionsExt {
    /// 以指定值覆寫呼叫 [`CreateFile`] 時的 `dwDesiredAccess` 參數。
    ///
    /// 這將覆寫 `OpenOptions` 結構上的 `read`、`write` 和 `append` 旗標。
    /// 此方法提供對讀取、寫入及附加資料之權限，以及屬性（如隱藏和系統）
    /// 和延伸屬性的細粒度控制。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    /// use std::os::windows::prelude::*;
    ///
    /// // Open without read and write permission, for example if you only need
    /// // to call `stat` on the file
    /// let file = OpenOptions::new().access_mode(0).open("foo.txt");
    /// ```
    ///
    /// [`CreateFile`]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea
    #[stable(feature = "open_options_ext", since = "1.10.0")]
    fn access_mode(&mut self, access: u32) -> &mut Self;

    /// 以指定值覆寫呼叫 [`CreateFile`] 時的 `dwShareMode` 參數。
    ///
    /// 預設情況下，`share_mode` 設定為
    /// `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`。
    /// 這允許其他行程在檔案開啟時對其進行讀取、寫入和刪除/重新命名。
    /// 移除任何旗標將阻止其他行程在檔案控制代碼關閉之前執行對應操作。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs::OpenOptions;
    /// use std::os::windows::prelude::*;
    ///
    /// // Do not allow others to read or modify this file while we have it open
    /// // for writing.
    /// let file = OpenOptions::new()
    ///     .write(true)
    ///     .share_mode(0)
    ///     .open("foo.txt");
    /// ```
    ///
    /// [`CreateFile`]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea
    #[stable(feature = "open_options_ext", since = "1.10.0")]
    fn share_mode(&mut self, val: u32) -> &mut Self;

    /// 為呼叫 [`CreateFile2`] 時的 `dwFileFlags` 參數設定額外旗標為指定值
    /// （或將其與 `attributes` 和 `security_qos_flags` 組合，以設定
    /// [`CreateFile`] 的 `dwFlagsAndAttributes`）。
    ///
    /// 自訂旗標只能設定旗標，不能移除 Rust 選項所設定的旗標。
    /// 此選項會覆寫任何先前設定的自訂旗標。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// # #![allow(unexpected_cfgs)]
    /// # #[cfg(for_demonstration_only)]
    /// extern crate winapi;
    /// # mod winapi { pub const FILE_FLAG_DELETE_ON_CLOSE: u32 = 0x04000000; }
    ///
    /// use std::fs::OpenOptions;
    /// use std::os::windows::prelude::*;
    ///
    /// let file = OpenOptions::new()
    ///     .create(true)
    ///     .write(true)
    ///     .custom_flags(winapi::FILE_FLAG_DELETE_ON_CLOSE)
    ///     .open("foo.txt");
    /// ```
    ///
    /// [`CreateFile`]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea
    /// [`CreateFile2`]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfile2
    #[stable(feature = "open_options_ext", since = "1.10.0")]
    fn custom_flags(&mut self, flags: u32) -> &mut Self;

    /// 將呼叫 [`CreateFile2`] 時的 `dwFileAttributes` 參數設定為指定值
    /// （或將其與 `custom_flags` 和 `security_qos_flags` 組合，以設定
    /// [`CreateFile`] 的 `dwFlagsAndAttributes`）。
    ///
    /// 若因為檔案尚不存在而建立了_新_檔案，且指定了 `.create(true)` 或
    /// `.create_new(true)`，則新檔案將帶有 `.attributes()` 所宣告的屬性。
    ///
    /// 若使用 `.create(true).truncate(true)` 開啟_現有_檔案，則現有屬性
    /// 將被保留並與 `.attributes()` 所宣告的屬性合併。
    ///
    /// 在所有其他情況下，屬性將被忽略。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// # #![allow(unexpected_cfgs)]
    /// # #[cfg(for_demonstration_only)]
    /// extern crate winapi;
    /// # mod winapi { pub const FILE_ATTRIBUTE_HIDDEN: u32 = 2; }
    ///
    /// use std::fs::OpenOptions;
    /// use std::os::windows::prelude::*;
    ///
    /// let file = OpenOptions::new()
    ///     .write(true)
    ///     .create(true)
    ///     .attributes(winapi::FILE_ATTRIBUTE_HIDDEN)
    ///     .open("foo.txt");
    /// ```
    ///
    /// [`CreateFile`]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea
    /// [`CreateFile2`]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfile2
    #[stable(feature = "open_options_ext", since = "1.10.0")]
    fn attributes(&mut self, val: u32) -> &mut Self;

    /// 將呼叫 [`CreateFile2`] 時的 `dwSecurityQosFlags` 參數設定為指定值
    /// （或將其與 `custom_flags` 和 `attributes` 組合，以設定
    /// [`CreateFile`] 的 `dwFlagsAndAttributes`）。
    ///
    /// 預設情況下，`security_qos_flags` 未設定。開啟具名管道時應指定此值，
    /// 以控制伺服器行程代表用戶端行程行動的程度（安全模擬等級）。
    ///
    /// 若未設定 `security_qos_flags`，當 Rust 程式允許開啟使用者指定的路徑時，
    /// 惡意程式可能透過誘騙其開啟具名管道，獲取特權 Rust 行程的提升權限。
    /// 因此，開啟任意路徑時也應設定 `security_qos_flags`。
    /// 不過，這些位元可能與其他旗標衝突，特別是 `FILE_FLAG_OPEN_NO_RECALL`。
    ///
    /// 關於可能的值，請參閱 Windows 開發人員中心的[模擬等級][Impersonation Levels]。
    /// 使用此方法時，`SECURITY_SQOS_PRESENT` 旗標會自動設定。

    /// # 範例
    ///
    /// ```no_run
    /// # #![allow(unexpected_cfgs)]
    /// # #[cfg(for_demonstration_only)]
    /// extern crate winapi;
    /// # mod winapi { pub const SECURITY_IDENTIFICATION: u32 = 0; }
    /// use std::fs::OpenOptions;
    /// use std::os::windows::prelude::*;
    ///
    /// let file = OpenOptions::new()
    ///     .write(true)
    ///     .create(true)
    ///
    ///     // Sets the flag value to `SecurityIdentification`.
    ///     .security_qos_flags(winapi::SECURITY_IDENTIFICATION)
    ///
    ///     .open(r"\\.\pipe\MyPipe");
    /// ```
    ///
    /// [`CreateFile`]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea
    /// [`CreateFile2`]: https://docs.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfile2
    /// [Impersonation Levels]:
    ///     https://docs.microsoft.com/en-us/windows/win32/api/winnt/ne-winnt-security_impersonation_level
    #[stable(feature = "open_options_ext", since = "1.10.0")]
    fn security_qos_flags(&mut self, flags: u32) -> &mut Self;

    /// 若設定為 `true`，則防止檔案的「最後存取時間」被更改。
    ///
    /// 預設為 `false`。
    #[unstable(feature = "windows_freeze_file_times", issue = "149715")]
    fn freeze_last_access_time(&mut self, freeze: bool) -> &mut Self;

    /// 若設定為 `true`，則防止檔案的「最後寫入時間」被更改。
    ///
    /// 預設為 `false`。
    #[unstable(feature = "windows_freeze_file_times", issue = "149715")]
    fn freeze_last_write_time(&mut self, freeze: bool) -> &mut Self;
}

#[stable(feature = "open_options_ext", since = "1.10.0")]
impl OpenOptionsExt for OpenOptions {
    fn access_mode(&mut self, access: u32) -> &mut OpenOptions {
        self.as_inner_mut().access_mode(access);
        self
    }

    fn share_mode(&mut self, share: u32) -> &mut OpenOptions {
        self.as_inner_mut().share_mode(share);
        self
    }

    fn custom_flags(&mut self, flags: u32) -> &mut OpenOptions {
        self.as_inner_mut().custom_flags(flags);
        self
    }

    fn attributes(&mut self, attributes: u32) -> &mut OpenOptions {
        self.as_inner_mut().attributes(attributes);
        self
    }

    fn security_qos_flags(&mut self, flags: u32) -> &mut OpenOptions {
        self.as_inner_mut().security_qos_flags(flags);
        self
    }

    fn freeze_last_access_time(&mut self, freeze: bool) -> &mut Self {
        self.as_inner_mut().freeze_last_access_time(freeze);
        self
    }

    fn freeze_last_write_time(&mut self, freeze: bool) -> &mut Self {
        self.as_inner_mut().freeze_last_write_time(freeze);
        self
    }
}

/// [`fs::Metadata`] 的 Windows 特定擴充。
///
/// 此 trait 所公開的資料成員對應於 [`BY_HANDLE_FILE_INFORMATION`] 結構的成員。
///
/// [`BY_HANDLE_FILE_INFORMATION`]:
///     https://docs.microsoft.com/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information
#[stable(feature = "metadata_ext", since = "1.1.0")]
pub trait MetadataExt {
    /// 回傳此中繼資料的 `dwFileAttributes` 欄位的值。
    ///
    /// 此欄位包含檔案或目錄的檔案系統屬性資訊。
    /// 關於可能的值及其描述，請參閱 Windows 開發人員中心的
    /// [檔案屬性常數][File Attribute Constants]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::fs;
    /// use std::os::windows::prelude::*;
    ///
    /// fn main() -> io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///     let attributes = metadata.file_attributes();
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [File Attribute Constants]:
    ///     https://docs.microsoft.com/windows/win32/fileio/file-attribute-constants
    #[stable(feature = "metadata_ext", since = "1.1.0")]
    fn file_attributes(&self) -> u32;

    /// 回傳此中繼資料的 `ftCreationTime` 欄位的值。
    ///
    /// 回傳的 64 位元值等同於 [`FILETIME`] 結構，
    /// 表示自 1601 年 1 月 1 日（UTC）以來的 100 奈秒間隔數。
    /// 該結構會自動轉換為 `u64` 值，這也是推薦的使用方式。
    ///
    /// 若底層檔案系統不支援建立時間，則回傳值為 0。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::fs;
    /// use std::os::windows::prelude::*;
    ///
    /// fn main() -> io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///     let creation_time = metadata.creation_time();
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`FILETIME`]: https://docs.microsoft.com/windows/win32/api/minwinbase/ns-minwinbase-filetime
    #[stable(feature = "metadata_ext", since = "1.1.0")]
    fn creation_time(&self) -> u64;

    /// 回傳此中繼資料的 `ftLastAccessTime` 欄位的值。
    ///
    /// 回傳的 64 位元值等同於 [`FILETIME`] 結構，
    /// 表示自 1601 年 1 月 1 日（UTC）以來的 100 奈秒間隔數。
    /// 該結構會自動轉換為 `u64` 值，這也是推薦的使用方式。
    ///
    /// 對於檔案，此值指定上次對檔案進行讀取或寫入的時間。
    /// 對於目錄，此值指定目錄建立的時間。
    /// 對於檔案和目錄，指定的日期是正確的，但時間一律設為午夜。
    ///
    /// 若底層檔案系統不支援最後存取時間，則回傳值為 0。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::fs;
    /// use std::os::windows::prelude::*;
    ///
    /// fn main() -> io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///     let last_access_time = metadata.last_access_time();
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`FILETIME`]: https://docs.microsoft.com/windows/win32/api/minwinbase/ns-minwinbase-filetime
    #[stable(feature = "metadata_ext", since = "1.1.0")]
    fn last_access_time(&self) -> u64;

    /// 回傳此中繼資料的 `ftLastWriteTime` 欄位的值。
    ///
    /// 回傳的 64 位元值等同於 [`FILETIME`] 結構，
    /// 表示自 1601 年 1 月 1 日（UTC）以來的 100 奈秒間隔數。
    /// 該結構會自動轉換為 `u64` 值，這也是推薦的使用方式。
    ///
    /// 對於檔案，此值指定上次寫入檔案的時間。
    /// 對於目錄，此結構指定目錄建立的時間。
    ///
    /// 若底層檔案系統不支援最後寫入時間，則回傳值為 0。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::fs;
    /// use std::os::windows::prelude::*;
    ///
    /// fn main() -> io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///     let last_write_time = metadata.last_write_time();
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`FILETIME`]: https://docs.microsoft.com/windows/win32/api/minwinbase/ns-minwinbase-filetime
    #[stable(feature = "metadata_ext", since = "1.1.0")]
    fn last_write_time(&self) -> u64;

    /// 回傳此中繼資料的 `nFileSize` 欄位的值。
    ///
    /// 回傳值對目錄沒有意義。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::fs;
    /// use std::os::windows::prelude::*;
    ///
    /// fn main() -> io::Result<()> {
    ///     let metadata = fs::metadata("foo.txt")?;
    ///     let file_size = metadata.file_size();
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext", since = "1.1.0")]
    fn file_size(&self) -> u64;

    /// 回傳此中繼資料的 `dwVolumeSerialNumber` 欄位的值。
    ///
    /// 若 `Metadata` 實例是由呼叫 `DirEntry::metadata` 建立的，
    /// 則回傳 `None`。若此 `Metadata` 是使用 `fs::metadata` 或
    /// `File::metadata` 建立的，則回傳 `Some`。
    #[unstable(feature = "windows_by_handle", issue = "63010")]
    fn volume_serial_number(&self) -> Option<u32>;

    /// 回傳此中繼資料的 `nNumberOfLinks` 欄位的值。
    ///
    /// 若 `Metadata` 實例是由呼叫 `DirEntry::metadata` 建立的，
    /// 則回傳 `None`。若此 `Metadata` 是使用 `fs::metadata` 或
    /// `File::metadata` 建立的，則回傳 `Some`。
    #[unstable(feature = "windows_by_handle", issue = "63010")]
    fn number_of_links(&self) -> Option<u32>;

    /// 回傳此中繼資料的 `nFileIndex` 欄位的值。
    ///
    /// 若 `Metadata` 實例是由呼叫 `DirEntry::metadata` 建立的，
    /// 則回傳 `None`。若此 `Metadata` 是使用 `fs::metadata` 或
    /// `File::metadata` 建立的，則回傳 `Some`。
    #[unstable(feature = "windows_by_handle", issue = "63010")]
    fn file_index(&self) -> Option<u64>;

    /// 回傳此中繼資料的 `ChangeTime` 欄位的值。
    ///
    /// `ChangeTime` 是檔案中繼資料最後被更改的時間，例如重新命名、屬性變更等。
    ///
    /// 若 `Metadata` 實例是由呼叫 `DirEntry::metadata` 建立的，或
    /// `target_vendor` 超出目前平台對此 API 的支援範圍，則回傳 `None`。
    #[unstable(feature = "windows_change_time", issue = "121478")]
    fn change_time(&self) -> Option<u64>;
}

#[stable(feature = "metadata_ext", since = "1.1.0")]
impl MetadataExt for Metadata {
    fn file_attributes(&self) -> u32 {
        self.as_inner().attrs()
    }
    fn creation_time(&self) -> u64 {
        self.as_inner().created_u64()
    }
    fn last_access_time(&self) -> u64 {
        self.as_inner().accessed_u64()
    }
    fn last_write_time(&self) -> u64 {
        self.as_inner().modified_u64()
    }
    fn file_size(&self) -> u64 {
        self.as_inner().size()
    }
    fn volume_serial_number(&self) -> Option<u32> {
        self.as_inner().volume_serial_number()
    }
    fn number_of_links(&self) -> Option<u32> {
        self.as_inner().number_of_links()
    }
    fn file_index(&self) -> Option<u64> {
        self.as_inner().file_index()
    }
    fn change_time(&self) -> Option<u64> {
        self.as_inner().changed_u64()
    }
}

/// [`fs::FileType`] 的 Windows 特定擴充。
///
/// 在 Windows 上，符號連結知道自己是檔案還是目錄。
#[stable(feature = "windows_file_type_ext", since = "1.64.0")]
pub trait FileTypeExt: Sealed {
    /// 若此檔案型別是同時也是目錄的符號連結，則回傳 `true`。
    #[stable(feature = "windows_file_type_ext", since = "1.64.0")]
    fn is_symlink_dir(&self) -> bool;
    /// 若此檔案型別是同時也是檔案的符號連結，則回傳 `true`。
    #[stable(feature = "windows_file_type_ext", since = "1.64.0")]
    fn is_symlink_file(&self) -> bool;
}

#[stable(feature = "windows_file_type_ext", since = "1.64.0")]
impl Sealed for fs::FileType {}

#[stable(feature = "windows_file_type_ext", since = "1.64.0")]
impl FileTypeExt for fs::FileType {
    fn is_symlink_dir(&self) -> bool {
        self.as_inner().is_symlink_dir()
    }
    fn is_symlink_file(&self) -> bool {
        self.as_inner().is_symlink_file()
    }
}

/// [`fs::FileTimes`] 的 Windows 特定擴充。
#[stable(feature = "file_set_times", since = "1.75.0")]
pub trait FileTimesExt: Sealed {
    /// 設定檔案的建立時間。
    #[stable(feature = "file_set_times", since = "1.75.0")]
    fn set_created(self, t: SystemTime) -> Self;
}

#[stable(feature = "file_set_times", since = "1.75.0")]
impl FileTimesExt for fs::FileTimes {
    fn set_created(mut self, t: SystemTime) -> Self {
        self.as_inner_mut().set_created(t.into_inner());
        self
    }
}

/// 在檔案系統上建立指向非目錄檔案的新符號連結。
///
/// `link` 路徑將是指向 `original` 路徑的檔案符號連結。
///
/// `original` 路徑不應是目錄或指向目錄的符號連結，
/// 否則符號連結將損壞。目錄請使用 [`symlink_dir`]。
///
/// 此函式目前對應於 [`CreateSymbolicLinkW`][CreateSymbolicLinkW]。
/// 請注意，[未來可能會有所變更][changes]。
///
/// [CreateSymbolicLinkW]: https://docs.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createsymboliclinkw
/// [changes]: io#platform-specific-behavior
///
/// # 範例
///
/// ```no_run
/// use std::os::windows::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::symlink_file("a.txt", "b.txt")?;
///     Ok(())
/// }
/// ```
///
/// # 限制
///
/// Windows 將建立符號連結視為[特權操作][symlink-security]，
/// 因此除非使用者對系統進行更改以允許建立符號連結，否則此函式很可能失敗。
/// 使用者可以嘗試啟用開發人員模式、授予 `SeCreateSymbolicLinkPrivilege` 權限，
/// 或以管理員身份執行行程。
///
/// [symlink-security]: https://docs.microsoft.com/en-us/windows/security/threat-protection/security-policy-settings/create-symbolic-links
#[stable(feature = "symlink", since = "1.1.0")]
pub fn symlink_file<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
    sys::fs::symlink_inner(original.as_ref(), link.as_ref(), false)
}

/// 在檔案系統上建立指向目錄的新符號連結。
///
/// `link` 路徑將是指向 `original` 路徑的目錄符號連結。
///
/// `original` 路徑必須是目錄或指向目錄的符號連結，
/// 否則符號連結將損壞。其他檔案請使用 [`symlink_file`]。
///
/// 此函式目前對應於 [`CreateSymbolicLinkW`][CreateSymbolicLinkW]。
/// 請注意，[未來可能會有所變更][changes]。
///
/// [CreateSymbolicLinkW]: https://docs.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createsymboliclinkw
/// [changes]: io#platform-specific-behavior
///
/// # 範例
///
/// ```no_run
/// use std::os::windows::fs;
///
/// fn main() -> std::io::Result<()> {
///     fs::symlink_dir("a", "b")?;
///     Ok(())
/// }
/// ```
///
/// # 限制
///
/// Windows 將建立符號連結視為[特權操作][symlink-security]，
/// 因此除非使用者對系統進行更改以允許建立符號連結，否則此函式很可能失敗。
/// 使用者可以嘗試啟用開發人員模式、授予 `SeCreateSymbolicLinkPrivilege` 權限，
/// 或以管理員身份執行行程。
///
/// [symlink-security]: https://docs.microsoft.com/en-us/windows/security/threat-protection/security-policy-settings/create-symbolic-links
#[stable(feature = "symlink", since = "1.1.0")]
pub fn symlink_dir<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
    sys::fs::symlink_inner(original.as_ref(), link.as_ref(), true)
}

/// 建立一個交界點（junction point）。
///
/// `link` 路徑將是指向原始路徑的目錄交界點。
/// 若 `link` 是相對路徑，則在建立交界點之前會將其轉換為絕對路徑。
/// `original` 路徑必須是目錄或指向目錄的連結，否則交界點將損壞。
///
/// 若任一路徑不是本地檔案路徑，此函式將失敗。
#[unstable(feature = "junction_point", issue = "121709")]
pub fn junction_point<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
    sys::fs::junction_point(original.as_ref(), link.as_ref())
}
