//! [`std::process`] 模組中基本型別的 Linux 特定擴充。
//!
//! [`std::process`]: crate::process

#![unstable(feature = "linux_pidfd", issue = "82971")]

use crate::io::Result;
use crate::os::unix::io::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use crate::process::{self, ExitStatus};
use crate::sealed::Sealed;
use crate::sys::{AsInner, AsInnerMut, FromInner, IntoInner};
#[cfg(not(doc))]
use crate::sys::{fd::FileDesc, linux::pidfd::PidFd as InnerPidFd};

#[cfg(doc)]
struct InnerPidFd;

/// 此型別表示指向某個行程的檔案描述符。
///
/// 可透過在 [`Command`][process::Command] 上使用 [`create_pidfd`][CommandExt::create_pidfd] 設定對應選項來取得 `PidFd`。
/// 之後，可透過呼叫 [`pidfd`][fn@ChildExt::pidfd] 或 [`into_pidfd`][ChildExt::into_pidfd] 從 [`Child`][process::Child] 中取回建立的 pidfd。
///
/// 範例：
/// ```no_run
/// #![feature(linux_pidfd)]
/// use std::os::linux::process::{CommandExt, ChildExt};
/// use std::process::Command;
///
/// let mut child = Command::new("echo")
///     .create_pidfd(true)
///     .spawn()
///     .expect("Failed to spawn child");
///
/// let pidfd = child
///     .into_pidfd()
///     .expect("Failed to retrieve pidfd");
///
/// // The file descriptor will be closed when `pidfd` is dropped.
/// ```
/// 如需更多詳細資訊，請參閱 [`pidfd_open(2)`] 的 man 頁面。
///
/// [`pidfd_open(2)`]: https://man7.org/linux/man-pages/man2/pidfd_open.2.html
#[derive(Debug)]
#[repr(transparent)]
pub struct PidFd {
    inner: InnerPidFd,
}

impl PidFd {
    /// 強制子行程退出。
    ///
    /// 與 [`Child::kill`][process::Child::kill] 不同，由於 PidFd 不受 pid 重用競爭問題影響，
    /// 可以嘗試終止已被回收的子行程。但這樣做將回傳錯誤。
    pub fn kill(&self) -> Result<()> {
        self.inner.kill()
    }

    /// 等待子行程完全退出，回傳其退出狀態。
    ///
    /// 與 [`Child::wait`][process::Child::wait] 不同，此方法不確保 stdin 句柄已關閉。
    ///
    /// 另外，在 6.15 之前的核心上，只有第一次嘗試回收子行程才會回傳 ExitStatus，
    /// 後續嘗試將回傳錯誤。
    pub fn wait(&self) -> Result<ExitStatus> {
        self.inner.wait().map(FromInner::from_inner)
    }

    /// 嘗試收集子行程的退出狀態（若其已退出）。
    ///
    /// 在 6.15 之前的核心上，與 [`Child::try_wait`][process::Child::try_wait] 不同，
    /// 只有第一次嘗試回收子行程才會回傳 ExitStatus，後續嘗試將回傳錯誤。
    pub fn try_wait(&self) -> Result<Option<ExitStatus>> {
        Ok(self.inner.try_wait()?.map(FromInner::from_inner))
    }
}

impl AsInner<InnerPidFd> for PidFd {
    #[inline]
    fn as_inner(&self) -> &InnerPidFd {
        &self.inner
    }
}

impl FromInner<InnerPidFd> for PidFd {
    fn from_inner(inner: InnerPidFd) -> PidFd {
        PidFd { inner }
    }
}

impl IntoInner<InnerPidFd> for PidFd {
    fn into_inner(self) -> InnerPidFd {
        self.inner
    }
}

impl AsRawFd for PidFd {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        self.as_inner().as_inner().as_raw_fd()
    }
}

impl FromRawFd for PidFd {
    unsafe fn from_raw_fd(fd: RawFd) -> Self {
        Self::from_inner(InnerPidFd::from_raw_fd(fd))
    }
}

impl IntoRawFd for PidFd {
    fn into_raw_fd(self) -> RawFd {
        self.into_inner().into_inner().into_raw_fd()
    }
}

impl AsFd for PidFd {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.as_inner().as_inner().as_fd()
    }
}

impl From<OwnedFd> for PidFd {
    fn from(fd: OwnedFd) -> Self {
        Self::from_inner(InnerPidFd::from_inner(FileDesc::from_inner(fd)))
    }
}

impl From<PidFd> for OwnedFd {
    fn from(pid_fd: PidFd) -> Self {
        pid_fd.into_inner().into_inner().into_inner()
    }
}

/// [`Child`][process::Child] 的作業系統特定擴充
pub trait ChildExt: Sealed {
    /// 取得為此 [`Child`][process::Child] 建立的 [`PidFd`] 的參考（若可用）。
    ///
    /// 只有在建立對應的 [`Command`][process::Command] 時
    /// 使用 [`create_pidfd`][CommandExt::create_pidfd] 請求建立才會有 pidfd。
    ///
    /// 即使有請求，由於使用的 Linux 版本較舊或發生了其他錯誤，pidfd 也可能不可用。
    fn pidfd(&self) -> Result<&PidFd>;

    /// 回傳為此 [`Child`][process::Child] 建立的 [`PidFd`]（若可用），
    /// 否則回傳 self。
    ///
    /// 只有在建立對應的 [`Command`][process::Command] 時
    /// 使用 [`create_pidfd`][CommandExt::create_pidfd] 請求建立才會有 pidfd。
    ///
    /// 取得 PidFd 的所有權會消耗 Child，以避免 pid 重用競爭。
    /// 若尚不想拆解 Child，請使用 [`pidfd`][ChildExt::pidfd] 和 [`BorrowedFd::try_clone_to_owned`][BorrowedFd::try_clone_to_owned]。
    ///
    /// 即使有請求，由於使用的 Linux 版本較舊或發生了其他錯誤，pidfd 也可能不可用。
    fn into_pidfd(self) -> crate::result::Result<PidFd, Self>
    where
        Self: Sized;
}

/// [`Command`][process::Command] 的作業系統特定擴充
pub trait CommandExt: Sealed {
    /// 設定是否應為此 [`Command`][process::Command] 生成的 [`Child`][process::Child]
    /// 建立 [`PidFd`](struct@PidFd)。
    /// 預設情況下不會建立 pidfd。
    ///
    /// 可透過 [`pidfd`][fn@ChildExt::pidfd] 或 [`into_pidfd`][ChildExt::into_pidfd] 從子行程取回 pidfd。
    ///
    /// 只有在能夠以保證無競爭的方式建立時，才會建立 pidfd。
    /// 否則，[`pidfd`][fn@ChildExt::pidfd] 將回傳錯誤。
    ///
    /// 若 pidfd 已成功建立且尚未從 `Child` 中取出，
    /// 則對 `kill()`、`wait()` 和 `try_wait()` 的呼叫將使用 pidfd 而非 pid。
    /// 這可以防止 pid 重用競爭，例如那些由同一行程中的惡意程式庫
    /// 透過 `waitpid(-1, ...)` 呼叫過早回收殭屍子行程所造成的競爭。
    fn create_pidfd(&mut self, val: bool) -> &mut process::Command;
}

impl CommandExt for process::Command {
    fn create_pidfd(&mut self, val: bool) -> &mut process::Command {
        self.as_inner_mut().create_pidfd(val);
        self
    }
}
