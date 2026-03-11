//! [`std::process`] 模組中基礎型別的 Unix 特定擴充。
//!
//! [`std::process`]: crate::process

#![stable(feature = "rust1", since = "1.0.0")]

use crate::ffi::OsStr;
use crate::os::unix::io::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use crate::path::Path;
use crate::sealed::Sealed;
use crate::sys::process::ChildPipe;
use crate::sys::{AsInner, AsInnerMut, FromInner, IntoInner};
use crate::{io, process, sys};

cfg_select! {
    any(target_os = "vxworks", target_os = "espidf", target_os = "horizon", target_os = "vita") => {
        type UserId = u16;
        type GroupId = u16;
    }
    target_os = "nto" => {
        // Both IDs are signed, see `sys/target_nto.h` of the QNX Neutrino SDP.
        // Only positive values should be used, see e.g.
        // https://www.qnx.com/developers/docs/7.1/#com.qnx.doc.neutrino.lib_ref/topic/s/setuid.html
        type UserId = i32;
        type GroupId = i32;
    }
    _ => {
        type UserId = u32;
        type GroupId = u32;
    }
}

/// [`process::Command`] 建構器的 Unix 特定擴充。
///
/// 此 trait 是密封的：無法在標準函式庫之外實作。
/// 這樣做是為了確保未來新增的方法不會造成破壞性變更。
#[stable(feature = "rust1", since = "1.0.0")]
pub trait CommandExt: Sealed {
    /// 設定子行程的使用者 ID。這會在子行程中轉換為
    /// `setuid` 呼叫。若 `setuid` 呼叫失敗，spawn 操作也會失敗。
    ///
    /// # 注意
    ///
    /// 若未指定任何群組，這也會在子行程中觸發
    /// `setgroups(0, NULL)` 呼叫。
    /// 這會移除可能賦予子行程不必要權限的附加群組。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn uid(&mut self, id: UserId) -> &mut process::Command;

    /// 與 `uid` 類似，但設定子行程的群組 ID。
    /// 其語意與 `uid` 欄位相同。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn gid(&mut self, id: GroupId) -> &mut process::Command;

    /// 設定呼叫行程的附加群組 ID。在子行程中轉換為
    /// `setgroups` 呼叫。
    #[unstable(feature = "setgroups", issue = "90747")]
    fn groups(&mut self, groups: &[GroupId]) -> &mut process::Command;

    /// 排程一個閉包，在呼叫 `exec` 函式之前執行。
    ///
    /// 閉包可以回傳 I/O 錯誤，其 OS 錯誤碼將被回傳至父行程，
    /// 並作為 spawn 請求時的錯誤回傳。
    ///
    /// 可以註冊多個閉包，它們將按照註冊順序呼叫。
    /// 若閉包回傳 `Err`，則不再呼叫後續閉包，
    /// 且 spawn 操作將立即以失敗回傳。
    ///
    /// # 注意與安全性
    ///
    /// 此閉包將在 `fork` 之後的子行程上下文中執行。
    /// 這主要意味著此閉包對記憶體所做的任何修改對父行程都**不**可見。
    /// 這通常是一個非常受限制的環境，其中正常操作如 `malloc`、
    /// 透過 [`std::env`] 存取環境變數或取得互斥鎖並不保證能正常工作
    /// （因為執行 `fork` 時可能有其他執行緒仍在運行）。
    ///
    /// 請注意，分配函式的清單包括 [`Error::new`] 和
    /// [`Error::other`]。若要表示非平凡的錯誤，建議使用 [`panic!`]。
    ///
    /// 更多詳情請參見 [POSIX fork() 規格][POSIX fork() specification]
    /// 以及任何目標平台的對應說明文件，特別是關於*非同步信號安全性*的要求。
    ///
    /// 這也意味著所有資源（如檔案描述子和記憶體映射區域）都已被複製。
    /// 您有責任確保閉包不會透過無效使用這些複製品來違反函式庫不變量。
    ///
    /// 只有當 panic 訊息的所有格式化參數都能安全格式化時，在閉包中 panic 才是安全的；
    /// 這是因為雖然 `Command` 在呼叫 pre_exec 掛鉤之前會呼叫
    /// [`std::panic::always_abort`](crate::panic::always_abort)，
    /// 但 panic 仍然會嘗試格式化 panic 訊息。
    ///
    /// 執行此閉包時，stdio 檔案描述子和工作目錄等設定已成功變更，
    /// 因此向這些位置輸出的內容可能不會出現在預期的地方。
    ///
    /// [POSIX fork() specification]:
    ///     https://pubs.opengroup.org/onlinepubs/9699919799/functions/fork.html
    /// [`std::env`]: mod@crate::env
    /// [`Error::new`]: crate::io::Error::new
    /// [`Error::other`]: crate::io::Error::other
    #[stable(feature = "process_pre_exec", since = "1.34.0")]
    unsafe fn pre_exec<F>(&mut self, f: F) -> &mut process::Command
    where
        F: FnMut() -> io::Result<()> + Send + Sync + 'static;

    /// 排程一個閉包，在呼叫 `exec` 函式之前執行。
    ///
    /// `before_exec` 曾經是一個安全的方法，但由於閉包只能執行*非同步信號安全*的操作，
    /// 因此需要標記為 unsafe。因此已棄用，改用 unsafe 的 [`pre_exec`]。
    /// 同時，Rust 在新版本中獲得了將現有安全方法改為完全 unsafe 的能力，
    /// 這就是 `before_exec` 變為 `unsafe` 的原因。它仍然被棄用；
    /// 應使用 `pre_exec`。
    ///
    /// [`pre_exec`]: CommandExt::pre_exec
    #[stable(feature = "process_exec", since = "1.15.0")]
    #[deprecated(since = "1.37.0", note = "should be unsafe, use `pre_exec` instead")]
    #[rustc_deprecated_safe_2024(audit_that = "the closure is async-signal-safe")]
    unsafe fn before_exec<F>(&mut self, f: F) -> &mut process::Command
    where
        F: FnMut() -> io::Result<()> + Send + Sync + 'static,
    {
        unsafe { self.pre_exec(f) }
    }

    /// 執行此 `Command` 所需的所有設定，然後呼叫
    /// `execvp` 系統呼叫。
    ///
    /// 成功時此函式不會回傳，否則將回傳
    /// 說明 exec（或 `Command` 設定的其他部分）失敗原因的錯誤。
    ///
    /// `exec` 不回傳的含義與呼叫
    /// [`process::exit`] 相同——目前堆疊或任何其他
    /// 執行緒的堆疊上的解構子都不會執行。因此，建議只在
    /// 可以不執行任何解構子的地方呼叫 `exec`。請注意，
    /// `execvp` 系統呼叫本身保證釋放所有記憶體並關閉所有
    /// 具有 `CLOEXEC` 選項（標準函式庫開啟的所有檔案描述子預設設定）的檔案描述子。
    ///
    /// 此函式與 `spawn` 不同，**不會** `fork` 行程以建立
    /// 新的子行程。然而，與 spawn 類似，stdio 描述子的預設行為
    /// 是從目前行程繼承。
    ///
    /// # 注意
    ///
    /// 若此函式回傳錯誤，行程可能處於「損壞狀態」。
    /// 例如工作目錄、環境變數、信號處理設定、
    /// 各種使用者/群組資訊或 stdio 檔案描述子的各方面可能已變更。
    /// 若需要「交易式 spawn」來優雅處理錯誤，建議使用
    /// 跨平台的 `spawn`。
    #[stable(feature = "process_exec2", since = "1.9.0")]
    #[must_use]
    fn exec(&mut self) -> io::Error;

    /// 設定可執行檔引數
    ///
    /// 將第一個行程引數 `argv[0]` 設定為預設可執行檔路徑以外的值。
    #[stable(feature = "process_set_argv0", since = "1.45.0")]
    fn arg0<S>(&mut self, arg: S) -> &mut process::Command
    where
        S: AsRef<OsStr>;

    /// 設定子行程的行程群組 ID（PGID）。相當於在子行程中呼叫
    /// `setpgid`，但可能更有效率。
    ///
    /// 行程群組決定哪些行程接收信號。
    ///
    /// # 範例
    ///
    /// 在終端機中按下 Ctrl-C 會向目前前景行程群組中的所有行程發送 SIGINT。
    /// 透過在新的行程群組中 spawn `sleep` 子行程，
    /// 它不會從終端機接收 SIGINT。
    ///
    /// 父行程可以安裝信號處理器並按照自己的方式管理子行程。
    ///
    /// 行程群組 ID 為 0 將使用行程 ID 作為 PGID。
    ///
    /// ```no_run
    /// use std::process::Command;
    /// use std::os::unix::process::CommandExt;
    ///
    /// Command::new("sleep")
    ///     .arg("10")
    ///     .process_group(0)
    ///     .spawn()?
    ///     .wait()?;
    /// #
    /// # Ok::<_, Box<dyn std::error::Error>>(())
    /// ```
    #[stable(feature = "process_set_process_group", since = "1.64.0")]
    fn process_group(&mut self, pgroup: i32) -> &mut process::Command;

    /// 設定子行程的根目錄。這會在執行命令之前於子行程中呼叫 `chroot`。
    ///
    /// 這發生在使用 [`process::Command::current_dir`] 變更到指定目錄之前，
    /// 且該目錄將相對於新根目錄。
    ///
    /// 若未使用 [`process::Command::current_dir`] 指定目錄，
    /// 這將把目錄設定為 `/`，以避免目前目錄留在 chroot 之外。
    /// （這是與底層 `chroot` 系統呼叫的有意差異。）
    #[unstable(feature = "process_chroot", issue = "141298")]
    fn chroot<P: AsRef<Path>>(&mut self, dir: P) -> &mut process::Command;

    #[unstable(feature = "process_setsid", issue = "105376")]
    fn setsid(&mut self, setsid: bool) -> &mut process::Command;
}

#[stable(feature = "rust1", since = "1.0.0")]
impl CommandExt for process::Command {
    fn uid(&mut self, id: UserId) -> &mut process::Command {
        self.as_inner_mut().uid(id);
        self
    }

    fn gid(&mut self, id: GroupId) -> &mut process::Command {
        self.as_inner_mut().gid(id);
        self
    }

    fn groups(&mut self, groups: &[GroupId]) -> &mut process::Command {
        self.as_inner_mut().groups(groups);
        self
    }

    unsafe fn pre_exec<F>(&mut self, f: F) -> &mut process::Command
    where
        F: FnMut() -> io::Result<()> + Send + Sync + 'static,
    {
        self.as_inner_mut().pre_exec(Box::new(f));
        self
    }

    fn exec(&mut self) -> io::Error {
        // NOTE: This may *not* be safe to call after `libc::fork`, because it
        // may allocate. That may be worth fixing at some point in the future.
        self.as_inner_mut().exec(sys::process::Stdio::Inherit)
    }

    fn arg0<S>(&mut self, arg: S) -> &mut process::Command
    where
        S: AsRef<OsStr>,
    {
        self.as_inner_mut().set_arg_0(arg.as_ref());
        self
    }

    fn process_group(&mut self, pgroup: i32) -> &mut process::Command {
        self.as_inner_mut().pgroup(pgroup);
        self
    }

    fn chroot<P: AsRef<Path>>(&mut self, dir: P) -> &mut process::Command {
        self.as_inner_mut().chroot(dir.as_ref());
        self
    }

    fn setsid(&mut self, setsid: bool) -> &mut process::Command {
        self.as_inner_mut().setsid(setsid);
        self
    }
}

/// [`process::ExitStatus`] 和
/// [`ExitStatusError`](process::ExitStatusError) 的 Unix 特定擴充。
///
/// 在 Unix 上，`ExitStatus` **不一定代表結束狀態**，
/// 如傳遞給 `_exit` 系統呼叫或由
/// [`ExitStatus::code()`](crate::process::ExitStatus::code) 回傳的值。
/// 它代表由 `wait` 系列系統呼叫之一回傳的**任何等待狀態**。
///
/// Unix 等待狀態（Rust 的 `ExitStatus`）可以代表 Unix 結束狀態，
/// 但也可以代表其他類型的行程事件。
///
/// 此 trait 是密封的：無法在標準函式庫之外實作。
/// 這樣做是為了確保未來新增的方法不會造成破壞性變更。
#[stable(feature = "rust1", since = "1.0.0")]
pub trait ExitStatusExt: Sealed {
    /// 從 `wait` 回傳的底層原始整數狀態值建立新的
    /// `ExitStatus` 或 `ExitStatusError`
    ///
    /// 該值應為**等待狀態，而非結束狀態**。
    ///
    /// # Panics
    ///
    /// 嘗試從等待狀態 `0` 建立 `ExitStatusError` 時會 panic。
    ///
    /// 建立 `ExitStatus` 總是成功且不會 panic。
    #[stable(feature = "exit_status_from", since = "1.12.0")]
    fn from_raw(raw: i32) -> Self;

    /// 若行程被信號終止，回傳該信號。
    ///
    /// 換言之，若 `WIFSIGNALED`，則回傳 `WTERMSIG`。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn signal(&self) -> Option<i32>;

    /// 若行程被信號終止，回傳是否產生了核心轉儲。
    #[stable(feature = "unix_process_wait_more", since = "1.58.0")]
    fn core_dumped(&self) -> bool;

    /// 若行程被信號停止，回傳該信號。
    ///
    /// 換言之，若 `WIFSTOPPED`，則回傳 `WSTOPSIG`。只有在狀態來自
    /// 傳入了 `WUNTRACED` 的 `wait` 系統呼叫並轉換為 `ExitStatus` 時才可能發生。
    #[stable(feature = "unix_process_wait_more", since = "1.58.0")]
    fn stopped_signal(&self) -> Option<i32>;

    /// 行程是否從停止狀態繼續執行。
    ///
    /// 即 `WIFCONTINUED`。只有在狀態來自傳入了 `WCONTINUED` 的
    /// `wait` 系統呼叫並轉換為 `ExitStatus` 時才可能發生。
    #[stable(feature = "unix_process_wait_more", since = "1.58.0")]
    fn continued(&self) -> bool;

    /// 回傳底層原始 `wait` 狀態。
    ///
    /// 回傳的整數是**等待狀態，而非結束狀態**。
    #[stable(feature = "unix_process_wait_more", since = "1.58.0")]
    fn into_raw(self) -> i32;
}

#[stable(feature = "rust1", since = "1.0.0")]
impl ExitStatusExt for process::ExitStatus {
    fn from_raw(raw: i32) -> Self {
        process::ExitStatus::from_inner(From::from(raw))
    }

    fn signal(&self) -> Option<i32> {
        self.as_inner().signal()
    }

    fn core_dumped(&self) -> bool {
        self.as_inner().core_dumped()
    }

    fn stopped_signal(&self) -> Option<i32> {
        self.as_inner().stopped_signal()
    }

    fn continued(&self) -> bool {
        self.as_inner().continued()
    }

    fn into_raw(self) -> i32 {
        self.as_inner().into_raw().into()
    }
}

#[unstable(feature = "exit_status_error", issue = "84908")]
impl ExitStatusExt for process::ExitStatusError {
    fn from_raw(raw: i32) -> Self {
        process::ExitStatus::from_raw(raw)
            .exit_ok()
            .expect_err("<ExitStatusError as ExitStatusExt>::from_raw(0) but zero is not an error")
    }

    fn signal(&self) -> Option<i32> {
        self.into_status().signal()
    }

    fn core_dumped(&self) -> bool {
        self.into_status().core_dumped()
    }

    fn stopped_signal(&self) -> Option<i32> {
        self.into_status().stopped_signal()
    }

    fn continued(&self) -> bool {
        self.into_status().continued()
    }

    fn into_raw(self) -> i32 {
        self.into_status().into_raw()
    }
}

#[unstable(feature = "unix_send_signal", issue = "141975")]
pub trait ChildExt: Sealed {
    /// 向子行程發送信號。
    ///
    /// # 錯誤
    ///
    /// 若信號無效，此函式將回傳錯誤。與信號相關聯的整數值是
    /// 實作特定的，因此建議使用提供 posix 綁定的 crate。
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(unix_send_signal)]
    ///
    /// use std::{io, os::unix::process::ChildExt, process::{Command, Stdio}};
    ///
    /// use libc::SIGTERM;
    ///
    /// fn main() -> io::Result<()> {
    ///     # if cfg!(not(all(target_vendor = "apple", not(target_os = "macos")))) {
    ///     let child = Command::new("cat").stdin(Stdio::piped()).spawn()?;
    ///     child.send_signal(SIGTERM)?;
    ///     # }
    ///     Ok(())
    /// }
    /// ```
    fn send_signal(&self, signal: i32) -> io::Result<()>;
}

#[unstable(feature = "unix_send_signal", issue = "141975")]
impl ChildExt for process::Child {
    fn send_signal(&self, signal: i32) -> io::Result<()> {
        self.handle.send_signal(signal)
    }
}

#[stable(feature = "process_extensions", since = "1.2.0")]
impl FromRawFd for process::Stdio {
    #[inline]
    unsafe fn from_raw_fd(fd: RawFd) -> process::Stdio {
        let fd = sys::fd::FileDesc::from_raw_fd(fd);
        let io = sys::process::Stdio::Fd(fd);
        process::Stdio::from_inner(io)
    }
}

#[stable(feature = "io_safety", since = "1.63.0")]
impl From<OwnedFd> for process::Stdio {
    /// 取得檔案描述子的所有權並回傳可將串流附加到其上的
    /// [`Stdio`](process::Stdio)。
    #[inline]
    fn from(fd: OwnedFd) -> process::Stdio {
        let fd = sys::fd::FileDesc::from_inner(fd);
        let io = sys::process::Stdio::Fd(fd);
        process::Stdio::from_inner(io)
    }
}

#[stable(feature = "process_extensions", since = "1.2.0")]
impl AsRawFd for process::ChildStdin {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        self.as_inner().as_raw_fd()
    }
}

#[stable(feature = "process_extensions", since = "1.2.0")]
impl AsRawFd for process::ChildStdout {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        self.as_inner().as_raw_fd()
    }
}

#[stable(feature = "process_extensions", since = "1.2.0")]
impl AsRawFd for process::ChildStderr {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        self.as_inner().as_raw_fd()
    }
}

#[stable(feature = "into_raw_os", since = "1.4.0")]
impl IntoRawFd for process::ChildStdin {
    #[inline]
    fn into_raw_fd(self) -> RawFd {
        self.into_inner().into_inner().into_raw_fd()
    }
}

#[stable(feature = "into_raw_os", since = "1.4.0")]
impl IntoRawFd for process::ChildStdout {
    #[inline]
    fn into_raw_fd(self) -> RawFd {
        self.into_inner().into_inner().into_raw_fd()
    }
}

#[stable(feature = "into_raw_os", since = "1.4.0")]
impl IntoRawFd for process::ChildStderr {
    #[inline]
    fn into_raw_fd(self) -> RawFd {
        self.into_inner().into_inner().into_raw_fd()
    }
}

#[stable(feature = "io_safety", since = "1.63.0")]
impl AsFd for crate::process::ChildStdin {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.as_inner().as_fd()
    }
}

#[stable(feature = "io_safety", since = "1.63.0")]
impl From<crate::process::ChildStdin> for OwnedFd {
    /// 取得 [`ChildStdin`](crate::process::ChildStdin) 檔案描述子的所有權。
    #[inline]
    fn from(child_stdin: crate::process::ChildStdin) -> OwnedFd {
        child_stdin.into_inner().into_inner()
    }
}

/// 從提供的 `OwnedFd` 建立 `ChildStdin`。
///
/// 提供的檔案描述子必須指向一個設定了 `CLOEXEC` 旗標的管道。
#[stable(feature = "child_stream_from_fd", since = "1.74.0")]
impl From<OwnedFd> for process::ChildStdin {
    #[inline]
    fn from(fd: OwnedFd) -> process::ChildStdin {
        let pipe = ChildPipe::from_inner(fd);
        process::ChildStdin::from_inner(pipe)
    }
}

#[stable(feature = "io_safety", since = "1.63.0")]
impl AsFd for crate::process::ChildStdout {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.as_inner().as_fd()
    }
}

#[stable(feature = "io_safety", since = "1.63.0")]
impl From<crate::process::ChildStdout> for OwnedFd {
    /// 取得 [`ChildStdout`](crate::process::ChildStdout) 檔案描述子的所有權。
    #[inline]
    fn from(child_stdout: crate::process::ChildStdout) -> OwnedFd {
        child_stdout.into_inner().into_inner()
    }
}

/// 從提供的 `OwnedFd` 建立 `ChildStdout`。
///
/// 提供的檔案描述子必須指向一個設定了 `CLOEXEC` 旗標的管道。
#[stable(feature = "child_stream_from_fd", since = "1.74.0")]
impl From<OwnedFd> for process::ChildStdout {
    #[inline]
    fn from(fd: OwnedFd) -> process::ChildStdout {
        let pipe = ChildPipe::from_inner(fd);
        process::ChildStdout::from_inner(pipe)
    }
}

#[stable(feature = "io_safety", since = "1.63.0")]
impl AsFd for crate::process::ChildStderr {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.as_inner().as_fd()
    }
}

#[stable(feature = "io_safety", since = "1.63.0")]
impl From<crate::process::ChildStderr> for OwnedFd {
    /// 取得 [`ChildStderr`](crate::process::ChildStderr) 檔案描述子的所有權。
    #[inline]
    fn from(child_stderr: crate::process::ChildStderr) -> OwnedFd {
        child_stderr.into_inner().into_inner()
    }
}

/// 從提供的 `OwnedFd` 建立 `ChildStderr`。
///
/// 提供的檔案描述子必須指向一個設定了 `CLOEXEC` 旗標的管道。
#[stable(feature = "child_stream_from_fd", since = "1.74.0")]
impl From<OwnedFd> for process::ChildStderr {
    #[inline]
    fn from(fd: OwnedFd) -> process::ChildStderr {
        let pipe = ChildPipe::from_inner(fd);
        process::ChildStderr::from_inner(pipe)
    }
}

/// 回傳與此行程之父行程關聯的作業系統指派行程識別碼。
#[must_use]
#[stable(feature = "unix_ppid", since = "1.27.0")]
pub fn parent_id() -> u32 {
    crate::sys::os::getppid()
}
