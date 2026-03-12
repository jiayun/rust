//! [`std::fs`] 模組中基本型別的 WASIp1 特定擴充。
//!
//! [`std::fs`]: crate::fs

#![unstable(feature = "wasi_ext", issue = "71213")]

// Used for `File::read` on intra-doc links
#[allow(unused_imports)]
use io::{Read, Write};

#[cfg(target_env = "p1")]
use crate::ffi::OsStr;
use crate::fs::{self, File, OpenOptions};
use crate::io::{self, BorrowedCursor, IoSlice, IoSliceMut};
#[cfg(target_env = "p1")]
use crate::os::fd::AsRawFd;
use crate::path::Path;
#[cfg(target_env = "p1")]
use crate::sys::err2io;
use crate::sys::{AsInner, AsInnerMut};

/// [`File`] 的 WASI 特定擴充。
pub trait FileExt {
    /// 從指定偏移量開始讀取若干位元組。
    ///
    /// 回傳已讀取的位元組數。
    ///
    /// 偏移量相對於檔案開頭，因此與目前游標位置無關。
    ///
    /// 此函式不影響目前的檔案游標。
    ///
    /// 請注意，與 [`File::read`] 類似，回傳較少位元組不視為錯誤。
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize>;

    /// 從指定偏移量開始讀取若干位元組。
    ///
    /// 回傳已讀取的位元組數。
    ///
    /// 偏移量相對於檔案開頭，因此與目前游標位置無關。
    ///
    /// 此函式不影響目前的檔案游標。
    ///
    /// 請注意，與 [`File::read_vectored`] 類似，回傳較少位元組不視為錯誤。
    fn read_vectored_at(&self, bufs: &mut [IoSliceMut<'_>], offset: u64) -> io::Result<usize>;

    /// 從指定偏移量開始讀取部分位元組到緩衝區中。
    ///
    /// 此方法等同於 [`read_at`][FileExt::read_at]，但接受 [`BorrowedCursor`]
    /// 而非 `&mut [u8]`，以允許使用未初始化的緩衝區。新資料將附加到 `buf` 的現有內容之後。
    fn read_buf_at(&self, buf: BorrowedCursor<'_>, offset: u64) -> io::Result<()>;

    /// 從指定偏移量開始讀取恰好足以填滿 `buf` 的位元組數。
    ///
    /// 偏移量相對於檔案開頭，因此與目前游標位置無關。
    ///
    /// 此函式不影響目前的檔案游標。
    ///
    /// 類似於 [`Read::read_exact`]，但使用 [`read_at`] 而非 `read`。
    ///
    /// [`read_at`]: FileExt::read_at
    ///
    /// # 錯誤
    ///
    /// 若此函式遇到 [`io::ErrorKind::Interrupted`] 類型的錯誤，
    /// 該錯誤會被忽略，操作將繼續進行。
    ///
    /// 若此函式在完全填滿緩衝區之前遇到「檔案結尾」，
    /// 將回傳 [`io::ErrorKind::UnexpectedEof`] 類型的錯誤。
    /// 此時 `buf` 的內容是未定義的。
    ///
    /// 若遇到其他讀取錯誤，此函式將立即回傳。
    /// 此時 `buf` 的內容是未定義的。
    ///
    /// 若此函式回傳錯誤，已讀取的位元組數是未定義的，
    /// 但絕不會超過完全填滿緩衝區所需的位元組數。
    fn read_exact_at(&self, mut buf: &mut [u8], mut offset: u64) -> io::Result<()> {
        while !buf.is_empty() {
            match self.read_at(buf, offset) {
                Ok(0) => break,
                Ok(n) => {
                    let tmp = buf;
                    buf = &mut tmp[n..];
                    offset += n as u64;
                }
                Err(ref e) if e.is_interrupted() => {}
                Err(e) => return Err(e),
            }
        }
        if !buf.is_empty() { Err(io::Error::READ_EXACT_EOF) } else { Ok(()) }
    }

    /// 從指定偏移量開始寫入若干位元組。
    ///
    /// 回傳已寫入的位元組數。
    ///
    /// 偏移量相對於檔案開頭，因此與目前游標位置無關。
    ///
    /// 此函式不影響目前的檔案游標。
    ///
    /// 當寫入超過檔案末尾時，檔案會適當延伸，中間的位元組以 0 初始化。
    ///
    /// 請注意，與 [`File::write`] 類似，回傳較少位元組不視為錯誤。
    fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize>;

    /// 從指定偏移量開始寫入若干位元組。
    ///
    /// 回傳已寫入的位元組數。
    ///
    /// 偏移量相對於檔案開頭，因此與目前游標位置無關。
    ///
    /// 此函式不影響目前的檔案游標。
    ///
    /// 當寫入超過檔案末尾時，檔案會適當延伸，中間的位元組以 0 初始化。
    ///
    /// 請注意，與 [`File::write_vectored`] 類似，回傳較少位元組不視為錯誤。
    fn write_vectored_at(&self, bufs: &[IoSlice<'_>], offset: u64) -> io::Result<usize>;

    /// 嘗試從指定偏移量開始寫入整個緩衝區。
    ///
    /// 偏移量相對於檔案開頭，因此與目前游標位置無關。
    ///
    /// 此函式不影響目前的檔案游標。
    ///
    /// 此方法將持續呼叫 [`write_at`]，直到沒有更多資料需要寫入，
    /// 或回傳非 [`io::ErrorKind::Interrupted`] 類型的錯誤為止。
    /// 在整個緩衝區成功寫入或發生此類錯誤之前，此方法不會回傳。
    /// 此方法產生的第一個非 [`io::ErrorKind::Interrupted`] 類型的錯誤將被回傳。
    ///
    /// # 錯誤
    ///
    /// 此函式將回傳 [`write_at`] 回傳的第一個非 [`io::ErrorKind::Interrupted`] 類型的錯誤。
    ///
    /// [`write_at`]: FileExt::write_at
    fn write_all_at(&self, mut buf: &[u8], mut offset: u64) -> io::Result<()> {
        while !buf.is_empty() {
            match self.write_at(buf, offset) {
                Ok(0) => {
                    return Err(io::Error::WRITE_ALL_EOF);
                }
                Ok(n) => {
                    buf = &buf[n..];
                    offset += n as u64
                }
                Err(ref e) if e.is_interrupted() => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// 調整與此檔案關聯的旗標。
    ///
    /// 對應 `fd_fdstat_set_flags` 系統呼叫。
    #[doc(alias = "fd_fdstat_set_flags")]
    #[cfg(target_env = "p1")]
    fn fdstat_set_flags(&self, flags: u16) -> io::Result<()>;

    /// 調整與此檔案關聯的權限。
    ///
    /// 對應 `fd_fdstat_set_rights` 系統呼叫。
    #[doc(alias = "fd_fdstat_set_rights")]
    #[cfg(target_env = "p1")]
    fn fdstat_set_rights(&self, rights: u64, inheriting: u64) -> io::Result<()>;

    /// 對檔案描述符提供檔案建議資訊。
    ///
    /// 對應 `fd_advise` 系統呼叫。
    #[doc(alias = "fd_advise")]
    #[cfg(target_env = "p1")]
    fn advise(&self, offset: u64, len: u64, advice: u8) -> io::Result<()>;

    /// 強制在檔案中分配空間。
    ///
    /// 對應 `fd_allocate` 系統呼叫。
    #[doc(alias = "fd_allocate")]
    #[cfg(target_env = "p1")]
    fn allocate(&self, offset: u64, len: u64) -> io::Result<()>;

    /// 建立目錄。
    ///
    /// 對應 `path_create_directory` 系統呼叫。
    #[doc(alias = "path_create_directory")]
    #[cfg(target_env = "p1")]
    fn create_directory<P: AsRef<Path>>(&self, dir: P) -> io::Result<()>;

    /// 取消連結檔案。
    ///
    /// 對應 `path_unlink_file` 系統呼叫。
    #[doc(alias = "path_unlink_file")]
    #[cfg(target_env = "p1")]
    fn remove_file<P: AsRef<Path>>(&self, path: P) -> io::Result<()>;

    /// 移除目錄。
    ///
    /// 對應 `path_remove_directory` 系統呼叫。
    #[doc(alias = "path_remove_directory")]
    #[cfg(target_env = "p1")]
    fn remove_directory<P: AsRef<Path>>(&self, path: P) -> io::Result<()>;
}

// FIXME: bind fd_fdstat_get - need to define a custom return type
// FIXME: bind fd_readdir - can't return `ReadDir` since we only have entry name
// FIXME: bind fd_filestat_set_times maybe? - on crates.io for unix
// FIXME: bind path_filestat_set_times maybe? - on crates.io for unix
// FIXME: bind poll_oneoff maybe? - probably should wait for I/O to settle
// FIXME: bind random_get maybe? - on crates.io for unix

impl FileExt for File {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        self.as_inner().read_at(buf, offset)
    }

    fn read_buf_at(&self, buf: BorrowedCursor<'_>, offset: u64) -> io::Result<()> {
        self.as_inner().read_buf_at(buf, offset)
    }

    fn read_vectored_at(&self, bufs: &mut [IoSliceMut<'_>], offset: u64) -> io::Result<usize> {
        self.as_inner().read_vectored_at(bufs, offset)
    }

    fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
        self.as_inner().write_at(buf, offset)
    }

    fn write_vectored_at(&self, bufs: &[IoSlice<'_>], offset: u64) -> io::Result<usize> {
        self.as_inner().write_vectored_at(bufs, offset)
    }

    #[cfg(target_env = "p1")]
    fn fdstat_set_flags(&self, flags: u16) -> io::Result<()> {
        unsafe { wasi::fd_fdstat_set_flags(self.as_raw_fd() as wasi::Fd, flags).map_err(err2io) }
    }

    #[cfg(target_env = "p1")]
    fn fdstat_set_rights(&self, rights: u64, inheriting: u64) -> io::Result<()> {
        unsafe {
            wasi::fd_fdstat_set_rights(self.as_raw_fd() as wasi::Fd, rights, inheriting)
                .map_err(err2io)
        }
    }

    #[cfg(target_env = "p1")]
    fn advise(&self, offset: u64, len: u64, advice: u8) -> io::Result<()> {
        let advice = match advice {
            a if a == wasi::ADVICE_NORMAL.raw() => wasi::ADVICE_NORMAL,
            a if a == wasi::ADVICE_SEQUENTIAL.raw() => wasi::ADVICE_SEQUENTIAL,
            a if a == wasi::ADVICE_RANDOM.raw() => wasi::ADVICE_RANDOM,
            a if a == wasi::ADVICE_WILLNEED.raw() => wasi::ADVICE_WILLNEED,
            a if a == wasi::ADVICE_DONTNEED.raw() => wasi::ADVICE_DONTNEED,
            a if a == wasi::ADVICE_NOREUSE.raw() => wasi::ADVICE_NOREUSE,
            _ => {
                return Err(io::const_error!(
                    io::ErrorKind::InvalidInput,
                    "invalid parameter 'advice'",
                ));
            }
        };

        unsafe {
            wasi::fd_advise(self.as_raw_fd() as wasi::Fd, offset, len, advice).map_err(err2io)
        }
    }

    #[cfg(target_env = "p1")]
    fn allocate(&self, offset: u64, len: u64) -> io::Result<()> {
        unsafe { wasi::fd_allocate(self.as_raw_fd() as wasi::Fd, offset, len).map_err(err2io) }
    }

    #[cfg(target_env = "p1")]
    fn create_directory<P: AsRef<Path>>(&self, dir: P) -> io::Result<()> {
        let path = osstr2str(dir.as_ref().as_ref())?;
        unsafe { wasi::path_create_directory(self.as_raw_fd() as wasi::Fd, path).map_err(err2io) }
    }

    #[cfg(target_env = "p1")]
    fn remove_file<P: AsRef<Path>>(&self, path: P) -> io::Result<()> {
        let path = osstr2str(path.as_ref().as_ref())?;
        unsafe { wasi::path_unlink_file(self.as_raw_fd() as wasi::Fd, path).map_err(err2io) }
    }

    #[cfg(target_env = "p1")]
    fn remove_directory<P: AsRef<Path>>(&self, path: P) -> io::Result<()> {
        let path = osstr2str(path.as_ref().as_ref())?;
        unsafe { wasi::path_remove_directory(self.as_raw_fd() as wasi::Fd, path).map_err(err2io) }
    }
}

/// [`OpenOptions`] 的 WASI 特定擴充。
pub trait OpenOptionsExt {
    /// 傳遞自訂旗標給 `open` 的 `flags` 參數。
    fn custom_flags(&mut self, flags: i32) -> &mut Self;
}

impl OpenOptionsExt for OpenOptions {
    fn custom_flags(&mut self, flags: i32) -> &mut OpenOptions {
        self.as_inner_mut().custom_flags(flags);
        self
    }
}

/// [`fs::Metadata`] 的 WASI 特定擴充。
pub trait MetadataExt {
    /// 回傳內部 `filestat_t` 的 `st_dev` 欄位
    fn dev(&self) -> u64;
    /// 回傳內部 `filestat_t` 的 `st_ino` 欄位
    fn ino(&self) -> u64;
    /// 回傳內部 `filestat_t` 的 `st_nlink` 欄位
    fn nlink(&self) -> u64;
}

impl MetadataExt for fs::Metadata {
    fn dev(&self) -> u64 {
        self.as_inner().as_inner().st_dev
    }
    fn ino(&self) -> u64 {
        self.as_inner().as_inner().st_ino
    }
    fn nlink(&self) -> u64 {
        self.as_inner().as_inner().st_nlink
    }
}

/// [`fs::FileType`] 的 WASI 特定擴充。
///
/// 新增對特殊 WASI 檔案型別的支援，例如區塊/字元裝置、管道和套接字。
pub trait FileTypeExt {
    /// 若此檔案型別為區塊裝置則回傳 `true`。
    fn is_block_device(&self) -> bool;
    /// 若此檔案型別為字元裝置則回傳 `true`。
    fn is_char_device(&self) -> bool;
    /// 若此檔案型別為任何類型的套接字則回傳 `true`。
    fn is_socket(&self) -> bool;
}

impl FileTypeExt for fs::FileType {
    fn is_block_device(&self) -> bool {
        self.as_inner().is(libc::S_IFBLK)
    }
    fn is_char_device(&self) -> bool {
        self.as_inner().is(libc::S_IFCHR)
    }
    fn is_socket(&self) -> bool {
        self.as_inner().is(libc::S_IFSOCK)
    }
}

/// [`fs::DirEntry`] 的 WASI 特定擴充方法。
pub trait DirEntryExt {
    /// 回傳 `dirent_t` 的底層 `d_ino` 欄位
    fn ino(&self) -> u64;
}

impl DirEntryExt for fs::DirEntry {
    fn ino(&self) -> u64 {
        self.as_inner().ino()
    }
}

/// 建立硬連結。
///
/// 對應 `path_link` 系統呼叫。
#[doc(alias = "path_link")]
#[cfg(target_env = "p1")]
pub fn link<P: AsRef<Path>, U: AsRef<Path>>(
    old_fd: &File,
    old_flags: u32,
    old_path: P,
    new_fd: &File,
    new_path: U,
) -> io::Result<()> {
    unsafe {
        wasi::path_link(
            old_fd.as_raw_fd() as wasi::Fd,
            old_flags,
            osstr2str(old_path.as_ref().as_ref())?,
            new_fd.as_raw_fd() as wasi::Fd,
            osstr2str(new_path.as_ref().as_ref())?,
        )
        .map_err(err2io)
    }
}

/// 重新命名檔案或目錄。
///
/// 對應 `path_rename` 系統呼叫。
#[doc(alias = "path_rename")]
#[cfg(target_env = "p1")]
pub fn rename<P: AsRef<Path>, U: AsRef<Path>>(
    old_fd: &File,
    old_path: P,
    new_fd: &File,
    new_path: U,
) -> io::Result<()> {
    unsafe {
        wasi::path_rename(
            old_fd.as_raw_fd() as wasi::Fd,
            osstr2str(old_path.as_ref().as_ref())?,
            new_fd.as_raw_fd() as wasi::Fd,
            osstr2str(new_path.as_ref().as_ref())?,
        )
        .map_err(err2io)
    }
}

/// 建立符號連結。
///
/// 對應 `path_symlink` 系統呼叫。
#[doc(alias = "path_symlink")]
#[cfg(target_env = "p1")]
pub fn symlink<P: AsRef<Path>, U: AsRef<Path>>(
    old_path: P,
    fd: &File,
    new_path: U,
) -> io::Result<()> {
    unsafe {
        wasi::path_symlink(
            osstr2str(old_path.as_ref().as_ref())?,
            fd.as_raw_fd() as wasi::Fd,
            osstr2str(new_path.as_ref().as_ref())?,
        )
        .map_err(err2io)
    }
}

/// 建立符號連結。
///
/// 這是類似於 `std::os::unix::fs::symlink`、
/// `std::os::windows::fs::symlink_file` 和 `std::os::windows::fs::symlink_dir` 的便利 API。
pub fn symlink_path<P: AsRef<Path>, U: AsRef<Path>>(old_path: P, new_path: U) -> io::Result<()> {
    crate::sys::fs::symlink(old_path.as_ref(), new_path.as_ref())
}

#[cfg(target_env = "p1")]
fn osstr2str(f: &OsStr) -> io::Result<&str> {
    f.to_str().ok_or_else(|| io::const_error!(io::ErrorKind::Uncategorized, "input must be utf-8"))
}
