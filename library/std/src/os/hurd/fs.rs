//! [`std::fs`] 模組中基本型別的 Hurd 特定擴充。
//!
//! [`std::fs`]: crate::fs

#![stable(feature = "metadata_ext", since = "1.1.0")]

use crate::fs::Metadata;
use crate::sys::AsInner;

/// [`fs::Metadata`] 的 OS 特定擴充。
///
/// [`fs::Metadata`]: crate::fs::Metadata
#[stable(feature = "metadata_ext", since = "1.1.0")]
pub trait MetadataExt {
    /// 回傳此檔案所在的裝置 ID。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_dev());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_dev(&self) -> u64;
    /// 回傳 inode 編號。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_ino());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_ino(&self) -> u64;
    /// 回傳檔案型別與模式。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_mode());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_mode(&self) -> u32;
    /// 回傳指向此檔案的硬連結數量。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_nlink());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_nlink(&self) -> u64;
    /// 回傳檔案擁有者的使用者 ID。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_uid());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_uid(&self) -> u32;
    /// 回傳檔案擁有者的群組 ID。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_gid());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_gid(&self) -> u32;
    /// 回傳此檔案所代表的裝置 ID。僅對特殊檔案有意義。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_rdev());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_rdev(&self) -> u64;
    /// 回傳檔案大小（若為一般檔案或符號連結）以位元組為單位。
    ///
    /// 符號連結的大小為其所包含路徑名稱的長度，不含結尾的 null 位元組。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_size());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_size(&self) -> u64;
    /// 回傳檔案的最後存取時間，以 Unix Epoch 起算的秒數表示。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_atime());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_atime(&self) -> i64;
    /// 回傳檔案的最後存取時間，以自 [`st_atime`] 起算的奈秒數表示。
    ///
    /// [`st_atime`]: Self::st_atime
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_atime_nsec());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_atime_nsec(&self) -> i64;
    /// 回傳檔案的最後修改時間，以 Unix Epoch 起算的秒數表示。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_mtime());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_mtime(&self) -> i64;
    /// 回傳檔案的最後修改時間，以自 [`st_mtime`] 起算的奈秒數表示。
    ///
    /// [`st_mtime`]: Self::st_mtime
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_mtime_nsec());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_mtime_nsec(&self) -> i64;
    /// 回傳檔案的最後狀態變更時間，以 Unix Epoch 起算的秒數表示。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_ctime());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_ctime(&self) -> i64;
    /// 回傳檔案的最後狀態變更時間，以自 [`st_ctime`] 起算的奈秒數表示。
    ///
    /// [`st_ctime`]: Self::st_ctime
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_ctime_nsec());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_ctime_nsec(&self) -> i64;
    /// 回傳有效率的檔案系統 I/O 所偏好的區塊大小。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_blksize());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_blksize(&self) -> u64;
    /// 回傳分配給此檔案的區塊數量，以 512 位元組為單位。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::fs;
    /// use std::io;
    /// use std::os::hurd::fs::MetadataExt;
    ///
    /// fn main() -> io::Result<()> {
    ///     let meta = fs::metadata("some_file")?;
    ///     println!("{}", meta.st_blocks());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "metadata_ext2", since = "1.8.0")]
    fn st_blocks(&self) -> u64;
}

#[stable(feature = "metadata_ext", since = "1.1.0")]
impl MetadataExt for Metadata {
    fn st_dev(&self) -> u64 {
        self.as_inner().as_inner().st_dev as u64
    }
    fn st_ino(&self) -> u64 {
        self.as_inner().as_inner().st_ino as u64
    }
    fn st_mode(&self) -> u32 {
        self.as_inner().as_inner().st_mode as u32
    }
    fn st_nlink(&self) -> u64 {
        self.as_inner().as_inner().st_nlink as u64
    }
    fn st_uid(&self) -> u32 {
        self.as_inner().as_inner().st_uid as u32
    }
    fn st_gid(&self) -> u32 {
        self.as_inner().as_inner().st_gid as u32
    }
    fn st_rdev(&self) -> u64 {
        self.as_inner().as_inner().st_rdev as u64
    }
    fn st_size(&self) -> u64 {
        self.as_inner().as_inner().st_size as u64
    }
    fn st_atime(&self) -> i64 {
        self.as_inner().as_inner().st_atim.tv_sec as i64
    }
    fn st_atime_nsec(&self) -> i64 {
        self.as_inner().as_inner().st_atim.tv_nsec as i64
    }
    fn st_mtime(&self) -> i64 {
        self.as_inner().as_inner().st_mtim.tv_sec as i64
    }
    fn st_mtime_nsec(&self) -> i64 {
        self.as_inner().as_inner().st_mtim.tv_nsec as i64
    }
    fn st_ctime(&self) -> i64 {
        self.as_inner().as_inner().st_ctim.tv_sec as i64
    }
    fn st_ctime_nsec(&self) -> i64 {
        self.as_inner().as_inner().st_ctim.tv_nsec as i64
    }
    fn st_blksize(&self) -> u64 {
        self.as_inner().as_inner().st_blksize as u64
    }
    fn st_blocks(&self) -> u64 {
        self.as_inner().as_inner().st_blocks as u64
    }
}
