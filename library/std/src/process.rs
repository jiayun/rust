//! 用於操作行程的模組。
//!
//! 此模組主要用於產生和與子行程互動，但也提供了 [`abort`] 和 [`exit`] 來終止
//! 目前的行程。
//!
//! # 產生行程
//!
//! [`Command`] 結構體用於配置和產生行程：
//!
//! ```no_run
//! use std::process::Command;
//!
//! let output = Command::new("echo")
//!     .arg("Hello world")
//!     .output()
//!     .expect("Failed to execute command");
//!
//! assert_eq!(b"Hello world\n", output.stdout.as_slice());
//! ```
//!
//! [`Command`] 上的幾個方法，例如 [`spawn`] 或 [`output`]，可用於產生一個行程。
//! 特別是，[`output`] 會產生子行程並等待行程終止，而 [`spawn`] 則會回傳一個
//! 代表已產生子行程的 [`Child`]。
//!
//! # 處理 I/O
//!
//! 子行程的 [`stdout`]、[`stdin`] 和 [`stderr`] 可以通過將 [`Stdio`] 傳遞給
//! [`Command`] 上對應的方法來配置。一旦產生，可以從 [`Child`] 中存取它們。
//! 例如，將一個指令的輸出透過管道傳遞到另一個指令可以這樣做：
//!
//! ```no_run
//! use std::process::{Command, Stdio};
//!
//! // stdout must be configured with `Stdio::piped` in order to use
//! // `echo_child.stdout`
//! let echo_child = Command::new("echo")
//!     .arg("Oh no, a tpyo!")
//!     .stdout(Stdio::piped())
//!     .spawn()
//!     .expect("Failed to start echo process");
//!
//! // Note that `echo_child` is moved here, but we won't be needing
//! // `echo_child` anymore
//! let echo_out = echo_child.stdout.expect("Failed to open echo stdout");
//!
//! let mut sed_child = Command::new("sed")
//!     .arg("s/tpyo/typo/")
//!     .stdin(Stdio::from(echo_out))
//!     .stdout(Stdio::piped())
//!     .spawn()
//!     .expect("Failed to start sed process");
//!
//! let output = sed_child.wait_with_output().expect("Failed to wait on sed");
//! assert_eq!(b"Oh no, a typo!\n", output.stdout.as_slice());
//! ```
//!
//! 注意 [`ChildStderr`] 和 [`ChildStdout`] 實作了 [`Read`]，而
//! [`ChildStdin`] 實作了 [`Write`]：
//!
//! ```no_run
//! use std::process::{Command, Stdio};
//! use std::io::Write;
//!
//! let mut child = Command::new("/bin/cat")
//!     .stdin(Stdio::piped())
//!     .stdout(Stdio::piped())
//!     .spawn()
//!     .expect("failed to execute child");
//!
//! // If the child process fills its stdout buffer, it may end up
//! // waiting until the parent reads the stdout, and not be able to
//! // read stdin in the meantime, causing a deadlock.
//! // Writing from another thread ensures that stdout is being read
//! // at the same time, avoiding the problem.
//! let mut stdin = child.stdin.take().expect("failed to get stdin");
//! std::thread::spawn(move || {
//!     stdin.write_all(b"test").expect("failed to write to stdin");
//! });
//!
//! let output = child
//!     .wait_with_output()
//!     .expect("failed to wait on child");
//!
//! assert_eq!(b"test", output.stdout.as_slice());
//! ```
//!
//! # Windows 引數分割
//!
//! 在 Unix 系統上，引數以字串陣列的形式傳遞給新行程，但在 Windows 上，引數作為
//! 單一命令列字串傳遞，由子行程負責將其解析為陣列。因此，父行程和子行程必須就
//! 命令列字串的編碼方式達成一致。
//!
//! 大多數程式使用標準 C 執行時期的 `argv`，在實踐中這會產生一致的引數處理方式。
//! 然而，某些程式有自己的命令列字串解析方式。在這些情況下，使用 [`arg`] 或
//! [`args`] 可能會導致子行程看到的引數陣列與父行程預期的不同。
//!
//! 兩種緩解方式：
//!
//! * 驗證不受信任的輸入，使其只允許安全的子集。
//! * 使用 [`raw_arg`] 建立自訂命令列。這會繞過 [`arg`] 所使用的轉義規則，
//!   因此應謹慎使用。
//!
//! `cmd.exe` 和 `.bat` 檔案使用非標準的引數解析，特別容易受到惡意輸入的攻擊，
//! 因為它們可能被用來執行任意 shell 指令。不受信任的引數應盡可能加以限制。
//! 有關處理此問題的範例，請參見 [`raw_arg`]。
//!
//! ### 批次檔案特殊處理
//!
//! 在 Windows 上，`Command` 使用 Windows API 函式 [`CreateProcessW`] 來產生新行程。
//! 此函式的一個未記錄的特性是，當給定 `.bat` 檔案作為要執行的應用程式時，它會自動
//! 將其轉換為以批次檔案作為下一個引數執行 `cmd.exe /c`。
//!
//! 由於歷史原因，Rust 目前在使用 [`Command::new`] 時保留此行為，並根據 `cmd.exe`
//! 規則轉義引數。由於 `cmd.exe` 引數處理的複雜性，可能無法安全地轉義某些特殊字元，
//! 使用它們將在行程產生時回傳錯誤。不可轉義的特殊字元集可能在版本之間有所變化。
//!
//! 另請注意，以這種方式執行批次腳本在未來可能會被移除，因此不應依賴此行為。
//!
//! [`spawn`]: Command::spawn
//! [`output`]: Command::output
//!
//! [`stdout`]: Command::stdout
//! [`stdin`]: Command::stdin
//! [`stderr`]: Command::stderr
//!
//! [`Write`]: io::Write
//! [`Read`]: io::Read
//!
//! [`arg`]: Command::arg
//! [`args`]: Command::args
//! [`raw_arg`]: crate::os::windows::process::CommandExt::raw_arg
//!
//! [`CreateProcessW`]: https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw

#![stable(feature = "process", since = "1.0.0")]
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

use crate::convert::Infallible;
use crate::ffi::OsStr;
use crate::io::prelude::*;
use crate::io::{self, BorrowedCursor, IoSlice, IoSliceMut};
use crate::num::NonZero;
use crate::path::Path;
use crate::sys::{AsInner, AsInnerMut, FromInner, IntoInner, process as imp};
use crate::{fmt, format_args_nl, fs, str};

/// 正在執行或已退出的子行程的表示。
///
/// 此結構體用於表示和管理子行程。子行程通過 [`Command`] 結構體建立，該結構體
/// 配置產生行程，並且可以使用建造者模式介面來構建。
///
/// 子行程沒有實作 [`Drop`]，因此如果你不確保 `Child` 已退出，它將繼續執行，
/// 即使 `Child` 對子行程的控制代碼已超出作用域。
///
/// 呼叫 [`wait`]（或其他封裝它的函式）將使父行程等待，直到子行程實際退出後
/// 才繼續。
///
/// # 警告
///
/// 在某些系統上，呼叫 [`wait`] 或類似函式對於作業系統釋放資源是必要的。已終止
/// 但尚未被等待的行程仍以「殭屍」形式存在。留下太多殭屍行程可能耗盡全域資源
/// （例如行程 ID）。
///
/// 標準函式庫*不會*自動等待子行程（即使 `Child` 被丟棄也不會），這取決於應用程式
/// 開發者來完成。因此，在長時間執行的應用程式中，不建議在不先等待的情況下丟棄
/// `Child` 控制代碼。
///
/// # 範例
///
/// ```should_panic
/// use std::process::Command;
///
/// let mut child = Command::new("/bin/cat")
///     .arg("file.txt")
///     .spawn()
///     .expect("failed to execute child");
///
/// let ecode = child.wait().expect("failed to wait on child");
///
/// assert!(ecode.success());
/// ```
///
/// [`wait`]: Child::wait
#[stable(feature = "process", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "Child")]
pub struct Child {
    pub(crate) handle: imp::Process,

    /// 用於寫入子行程標準輸入（stdin）的控制代碼（若已捕獲）。你可能會發現這樣做
    /// 很有幫助：
    ///
    /// ```ignore (incomplete)
    /// let stdin = child.stdin.take().expect("handle present");
    /// ```
    ///
    /// 以避免部分移動 `child`，從而在使用 `stdin` 時阻礙自己呼叫 `child` 上的函式。
    #[stable(feature = "process", since = "1.0.0")]
    pub stdin: Option<ChildStdin>,

    /// 用於從子行程標準輸出（stdout）讀取的控制代碼（若已捕獲）。你可能會發現這樣做
    /// 很有幫助：
    ///
    /// ```ignore (incomplete)
    /// let stdout = child.stdout.take().expect("handle present");
    /// ```
    ///
    /// 以避免部分移動 `child`，從而在使用 `stdout` 時阻礙自己呼叫 `child` 上的函式。
    #[stable(feature = "process", since = "1.0.0")]
    pub stdout: Option<ChildStdout>,

    /// 用於從子行程標準錯誤（stderr）讀取的控制代碼（若已捕獲）。你可能會發現這樣做
    /// 很有幫助：
    ///
    /// ```ignore (incomplete)
    /// let stderr = child.stderr.take().expect("handle present");
    /// ```
    ///
    /// 以避免部分移動 `child`，從而在使用 `stderr` 時阻礙自己呼叫 `child` 上的函式。
    #[stable(feature = "process", since = "1.0.0")]
    pub stderr: Option<ChildStderr>,
}

/// 允許 `std` 中的擴充特徵。
#[unstable(feature = "sealed", issue = "none")]
impl crate::sealed::Sealed for Child {}

impl AsInner<imp::Process> for Child {
    #[inline]
    fn as_inner(&self) -> &imp::Process {
        &self.handle
    }
}

impl FromInner<(imp::Process, StdioPipes)> for Child {
    fn from_inner((handle, io): (imp::Process, StdioPipes)) -> Child {
        Child {
            handle,
            stdin: io.stdin.map(ChildStdin::from_inner),
            stdout: io.stdout.map(ChildStdout::from_inner),
            stderr: io.stderr.map(ChildStderr::from_inner),
        }
    }
}

impl IntoInner<imp::Process> for Child {
    fn into_inner(self) -> imp::Process {
        self.handle
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Child {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Child")
            .field("stdin", &self.stdin)
            .field("stdout", &self.stdout)
            .field("stderr", &self.stderr)
            .finish_non_exhaustive()
    }
}

/// 連接到已產生行程的管道。
///
/// 用於在此模組和 [`imp`] 之間傳遞管道控制代碼。
pub(crate) struct StdioPipes {
    pub stdin: Option<imp::ChildPipe>,
    pub stdout: Option<imp::ChildPipe>,
    pub stderr: Option<imp::ChildPipe>,
}

/// 子行程標準輸入（stdin）的控制代碼。
///
/// 此結構體用於 [`Child`] 上的 [`stdin`] 欄位。
///
/// 當 `ChildStdin` 的實例被[丟棄][dropped]時，`ChildStdin` 的底層檔案控制代碼將被關閉。
/// 如果子行程在被丟棄之前因等待輸入而阻塞，它將在丟棄後解除阻塞。
///
/// [`stdin`]: Child::stdin
/// [dropped]: Drop
#[stable(feature = "process", since = "1.0.0")]
pub struct ChildStdin {
    inner: imp::ChildPipe,
}

// In addition to the `impl`s here, `ChildStdin` also has `impl`s for
// `AsFd`/`From<OwnedFd>`/`Into<OwnedFd>` and
// `AsRawFd`/`IntoRawFd`/`FromRawFd`, on Unix and WASI, and
// `AsHandle`/`From<OwnedHandle>`/`Into<OwnedHandle>` and
// `AsRawHandle`/`IntoRawHandle`/`FromRawHandle` on Windows.

#[stable(feature = "process", since = "1.0.0")]
impl Write for ChildStdin {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&*self).write(buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        (&*self).write_vectored(bufs)
    }

    fn is_write_vectored(&self) -> bool {
        io::Write::is_write_vectored(&&*self)
    }

    #[inline]
    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
}

#[stable(feature = "write_mt", since = "1.48.0")]
impl Write for &ChildStdin {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.write(buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.inner.write_vectored(bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.inner.is_write_vectored()
    }

    #[inline]
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl AsInner<imp::ChildPipe> for ChildStdin {
    #[inline]
    fn as_inner(&self) -> &imp::ChildPipe {
        &self.inner
    }
}

impl IntoInner<imp::ChildPipe> for ChildStdin {
    fn into_inner(self) -> imp::ChildPipe {
        self.inner
    }
}

impl FromInner<imp::ChildPipe> for ChildStdin {
    fn from_inner(pipe: imp::ChildPipe) -> ChildStdin {
        ChildStdin { inner: pipe }
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for ChildStdin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChildStdin").finish_non_exhaustive()
    }
}

/// 子行程標準輸出（stdout）的控制代碼。
///
/// 此結構體用於 [`Child`] 上的 [`stdout`] 欄位。
///
/// 當 `ChildStdout` 的實例被[丟棄][dropped]時，`ChildStdout` 的底層檔案控制代碼將被關閉。
///
/// [`stdout`]: Child::stdout
/// [dropped]: Drop
#[stable(feature = "process", since = "1.0.0")]
pub struct ChildStdout {
    inner: imp::ChildPipe,
}

// In addition to the `impl`s here, `ChildStdout` also has `impl`s for
// `AsFd`/`From<OwnedFd>`/`Into<OwnedFd>` and
// `AsRawFd`/`IntoRawFd`/`FromRawFd`, on Unix and WASI, and
// `AsHandle`/`From<OwnedHandle>`/`Into<OwnedHandle>` and
// `AsRawHandle`/`IntoRawHandle`/`FromRawHandle` on Windows.

#[stable(feature = "process", since = "1.0.0")]
impl Read for ChildStdout {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }

    fn read_buf(&mut self, buf: BorrowedCursor<'_>) -> io::Result<()> {
        self.inner.read_buf(buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        self.inner.read_vectored(bufs)
    }

    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.inner.is_read_vectored()
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.inner.read_to_end(buf)
    }
}

impl AsInner<imp::ChildPipe> for ChildStdout {
    #[inline]
    fn as_inner(&self) -> &imp::ChildPipe {
        &self.inner
    }
}

impl IntoInner<imp::ChildPipe> for ChildStdout {
    fn into_inner(self) -> imp::ChildPipe {
        self.inner
    }
}

impl FromInner<imp::ChildPipe> for ChildStdout {
    fn from_inner(pipe: imp::ChildPipe) -> ChildStdout {
        ChildStdout { inner: pipe }
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for ChildStdout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChildStdout").finish_non_exhaustive()
    }
}

/// 子行程標準錯誤（stderr）的控制代碼。
///
/// 此結構體用於 [`Child`] 上的 [`stderr`] 欄位。
///
/// 當 `ChildStderr` 的實例被[丟棄][dropped]時，`ChildStderr` 的底層檔案控制代碼將被關閉。
///
/// [`stderr`]: Child::stderr
/// [dropped]: Drop
#[stable(feature = "process", since = "1.0.0")]
pub struct ChildStderr {
    inner: imp::ChildPipe,
}

// In addition to the `impl`s here, `ChildStderr` also has `impl`s for
// `AsFd`/`From<OwnedFd>`/`Into<OwnedFd>` and
// `AsRawFd`/`IntoRawFd`/`FromRawFd`, on Unix and WASI, and
// `AsHandle`/`From<OwnedHandle>`/`Into<OwnedHandle>` and
// `AsRawHandle`/`IntoRawHandle`/`FromRawHandle` on Windows.

#[stable(feature = "process", since = "1.0.0")]
impl Read for ChildStderr {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }

    fn read_buf(&mut self, buf: BorrowedCursor<'_>) -> io::Result<()> {
        self.inner.read_buf(buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        self.inner.read_vectored(bufs)
    }

    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.inner.is_read_vectored()
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.inner.read_to_end(buf)
    }
}

impl AsInner<imp::ChildPipe> for ChildStderr {
    #[inline]
    fn as_inner(&self) -> &imp::ChildPipe {
        &self.inner
    }
}

impl IntoInner<imp::ChildPipe> for ChildStderr {
    fn into_inner(self) -> imp::ChildPipe {
        self.inner
    }
}

impl FromInner<imp::ChildPipe> for ChildStderr {
    fn from_inner(pipe: imp::ChildPipe) -> ChildStderr {
        ChildStderr { inner: pipe }
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for ChildStderr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChildStderr").finish_non_exhaustive()
    }
}

/// 一個行程建造者，提供對新行程產生方式的精細控制。
///
/// 可以使用 `Command::new(program)` 生成預設配置，其中 `program` 提供要執行程式的
/// 路徑。額外的建造者方法允許在產生之前更改配置（例如，添加引數）：
///
/// ```
/// # if cfg!(not(all(target_vendor = "apple", not(target_os = "macos")))) {
/// use std::process::Command;
///
/// let output = if cfg!(target_os = "windows") {
///     Command::new("cmd")
///         .args(["/C", "echo hello"])
///         .output()
///         .expect("failed to execute process")
/// } else {
///     Command::new("sh")
///         .arg("-c")
///         .arg("echo hello")
///         .output()
///         .expect("failed to execute process")
/// };
///
/// let hello = output.stdout;
/// # }
/// ```
///
/// `Command` 可以重複使用來產生多個行程。建造者方法可以在不需要立即產生行程的情況下
/// 更改指令。
///
/// ```no_run
/// use std::process::Command;
///
/// let mut echo_hello = Command::new("sh");
/// echo_hello.arg("-c").arg("echo hello");
/// let hello_1 = echo_hello.output().expect("failed to execute process");
/// let hello_2 = echo_hello.output().expect("failed to execute process");
/// ```
///
/// 同樣，你可以在產生行程後呼叫建造者方法，然後使用修改後的設定產生新行程。
///
/// ```no_run
/// use std::process::Command;
///
/// let mut list_dir = Command::new("ls");
///
/// // Execute `ls` in the current directory of the program.
/// list_dir.status().expect("process failed to execute");
///
/// println!();
///
/// // Change `ls` to execute in the root directory.
/// list_dir.current_dir("/");
///
/// // And then execute `ls` again but in the root directory.
/// list_dir.status().expect("process failed to execute");
/// ```
#[stable(feature = "process", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "Command")]
pub struct Command {
    inner: imp::Command,
}

/// 允許 `std` 中的擴充特徵。
#[unstable(feature = "sealed", issue = "none")]
impl crate::sealed::Sealed for Command {}

impl Command {
    /// 建構一個用於啟動路徑 `program` 處程式的新 `Command`，具有以下預設配置：
    ///
    /// * 不向程式傳遞任何引數
    /// * 繼承目前行程的環境
    /// * 繼承目前行程的工作目錄
    /// * 對於 [`spawn`] 或 [`status`] 繼承 stdin/stdout/stderr，但對於 [`output`] 建立管道
    ///
    /// [`spawn`]: Self::spawn
    /// [`status`]: Self::status
    /// [`output`]: Self::output
    ///
    /// 提供了建造者方法來更改這些預設值並對行程進行其他配置。
    ///
    /// 如果 `program` 不是絕對路徑，則將以作業系統定義的方式搜尋 `PATH`。
    ///
    /// 可以通過在 Command 上設定 `PATH` 環境變數來控制要使用的搜尋路徑，
    /// 但這在 Windows 上有一些實作限制（見 issue #37519）。
    ///
    /// # 平台特定行為
    ///
    /// Windows 注意事項：對於具有 .exe 副檔名的可執行檔案，在為此 Command 指定程式時
    /// 可以省略副檔名。但是，如果檔案具有不同的副檔名，則需要提供包含副檔名的檔案名，
    /// 否則將找不到該檔案。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("sh")
    ///     .spawn()
    ///     .expect("sh command failed to start");
    /// ```
    ///
    /// # 注意事項
    ///
    /// [`Command::new`] 只接受程式的路徑。如果你傳遞一個程式路徑加上引數，例如
    /// `Command::new("ls -l").spawn()`，它將嘗試字面地搜尋 `ls -l`。引數需要單獨傳遞，
    /// 例如通過 [`arg`] 或 [`args`]。
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("ls")
    ///     .arg("-l") // arg passed separately
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    ///
    /// [`arg`]: Self::arg
    /// [`args`]: Self::args
    #[stable(feature = "process", since = "1.0.0")]
    pub fn new<S: AsRef<OsStr>>(program: S) -> Command {
        Command { inner: imp::Command::new(program.as_ref()) }
    }

    /// 新增一個要傳遞給程式的引數。
    ///
    /// 每次使用只能傳遞一個引數。因此，不要這樣做：
    ///
    /// ```no_run
    /// # std::process::Command::new("sh")
    /// .arg("-C /path/to/repo")
    /// # ;
    /// ```
    ///
    /// 正確的用法是：
    ///
    /// ```no_run
    /// # std::process::Command::new("sh")
    /// .arg("-C")
    /// .arg("/path/to/repo")
    /// # ;
    /// ```
    ///
    /// 要傳遞多個引數，請參見 [`args`]。
    ///
    /// [`args`]: Command::args
    ///
    /// 請注意，引數不通過 shell 傳遞，而是直接字面傳遞給程式。這意味著 shell 語法
    /// 如引號、轉義字元、詞語分割、glob 模式、變數替換等均不起作用。
    ///
    /// <div class="warning">
    ///
    /// 在 Windows 上，對不受信任的輸入要謹慎。大多數應用程式使用標準慣例來解碼傳遞
    /// 給它們的引數。這些與 `arg` 一起使用是安全的。但是，某些應用程式（例如 `cmd.exe`
    /// 和 `.bat` 檔案）使用非標準方式解碼引數，因此容易受到惡意輸入的攻擊。
    ///
    /// 對於 `cmd.exe`，這尤其重要，因為惡意引數可能會執行任意 shell 指令。
    ///
    /// 有關更多詳細資訊，請參見 [Windows 引數分割][windows-args]，或使用 [`raw_arg`]
    /// 手動實作非標準引數編碼。
    ///
    /// [`raw_arg`]: crate::os::windows::process::CommandExt::raw_arg
    /// [windows-args]: crate::process#windows-argument-splitting
    ///
    /// </div>
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("ls")
    ///     .arg("-l")
    ///     .arg("-a")
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn arg<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command {
        self.inner.arg(arg.as_ref());
        self
    }

    /// 新增多個要傳遞給程式的引數。
    ///
    /// 要傳遞單個引數，請參見 [`arg`]。
    ///
    /// [`arg`]: Command::arg
    ///
    /// 請注意，引數不通過 shell 傳遞，而是直接字面傳遞給程式。這意味著 shell 語法
    /// 如引號、轉義字元、詞語分割、glob 模式、變數替換等均不起作用。
    ///
    /// <div class="warning">
    ///
    /// 在 Windows 上，對不受信任的輸入要謹慎。大多數應用程式使用標準慣例來解碼傳遞
    /// 給它們的引數。這些與 `arg` 一起使用是安全的。但是，某些應用程式（例如 `cmd.exe`
    /// 和 `.bat` 檔案）使用非標準方式解碼引數，因此容易受到惡意輸入的攻擊。
    ///
    /// 對於 `cmd.exe`，這尤其重要，因為惡意引數可能會執行任意 shell 指令。
    ///
    /// 有關更多詳細資訊，請參見 [Windows 引數分割][windows-args]，或使用 [`raw_arg`]
    /// 手動實作非標準引數編碼。
    ///
    /// [`raw_arg`]: crate::os::windows::process::CommandExt::raw_arg
    /// [windows-args]: crate::process#windows-argument-splitting
    ///
    /// </div>
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("ls")
    ///     .args(["-l", "-a"])
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn args<I, S>(&mut self, args: I) -> &mut Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        for arg in args {
            self.arg(arg.as_ref());
        }
        self
    }

    /// 插入或更新一個明確的環境變數映射。
    ///
    /// 此方法允許你向已產生的行程新增環境變數映射，或覆蓋之前設定的值。你可以使用
    /// [`Command::envs`] 同時設定多個環境變數。
    ///
    /// 子行程預設會從父行程繼承環境變數。使用 [`Command::env`] 明確設定的環境變數
    /// 優先於繼承的變數。你可以使用 [`Command::env_clear`] 完全停用環境變數繼承，
    /// 或使用 [`Command::env_remove`] 停用單個鍵的繼承。
    ///
    /// 請注意，環境變數名稱在 Windows 上不區分大小寫（但保留大小寫），在所有其他
    /// 平台上區分大小寫。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("ls")
    ///     .env("PATH", "/bin")
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn env<K, V>(&mut self, key: K, val: V) -> &mut Command
    where
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    {
        self.inner.env_mut().set(key.as_ref(), val.as_ref());
        self
    }

    /// 插入或更新多個明確的環境變數映射。
    ///
    /// 此方法允許你向已產生的行程新增多個環境變數映射，或覆蓋之前設定的值。你可以使用
    /// [`Command::env`] 設定單個環境變數。
    ///
    /// 子行程預設會從父行程繼承環境變數。使用 [`Command::envs`] 明確設定的環境變數
    /// 優先於繼承的變數。你可以使用 [`Command::env_clear`] 完全停用環境變數繼承，
    /// 或使用 [`Command::env_remove`] 停用單個鍵的繼承。
    ///
    /// 請注意，環境變數名稱在 Windows 上不區分大小寫（但保留大小寫），在所有其他
    /// 平台上區分大小寫。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    /// use std::env;
    /// use std::collections::HashMap;
    ///
    /// let filtered_env : HashMap<String, String> =
    ///     env::vars().filter(|&(ref k, _)|
    ///         k == "TERM" || k == "TZ" || k == "LANG" || k == "PATH"
    ///     ).collect();
    ///
    /// Command::new("printenv")
    ///     .stdin(Stdio::null())
    ///     .stdout(Stdio::inherit())
    ///     .env_clear()
    ///     .envs(&filtered_env)
    ///     .spawn()
    ///     .expect("printenv failed to start");
    /// ```
    #[stable(feature = "command_envs", since = "1.19.0")]
    pub fn envs<I, K, V>(&mut self, vars: I) -> &mut Command
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    {
        for (ref key, ref val) in vars {
            self.inner.env_mut().set(key.as_ref(), val.as_ref());
        }
        self
    }

    /// 移除一個明確設定的環境變數，並防止從父行程繼承它。
    ///
    /// 此方法將移除通過 [`Command::env`] 或 [`Command::envs`] 設定的環境變數的明確值。
    /// 此外，它將防止已產生的子行程從其父行程繼承該環境變數。
    ///
    /// 呼叫 [`Command::env_remove`] 後，從 [`Command::get_envs`] 中與其鍵相關聯的值
    /// 將為 [`None`]。
    ///
    /// 要清除所有明確設定的環境變數並停用所有環境變數繼承，你可以使用
    /// [`Command::env_clear`]。
    ///
    /// # 範例
    ///
    /// 防止任何繼承的 `GIT_DIR` 變數更改 `git` 指令的目標，同時允許所有其他變數，
    /// 例如 `GIT_AUTHOR_NAME`。
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("git")
    ///     .arg("commit")
    ///     .env_remove("GIT_DIR")
    ///     .spawn()?;
    /// # std::io::Result::Ok(())
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn env_remove<K: AsRef<OsStr>>(&mut self, key: K) -> &mut Command {
        self.inner.env_mut().remove(key.as_ref());
        self
    }

    /// 清除所有明確設定的環境變數，並防止繼承任何父行程的環境變數。
    ///
    /// 此方法將移除通過 [`Command::env`] 或 [`Command::envs`] 設定的所有明確新增的
    /// 環境變數。此外，它將防止已產生的子行程從其父行程繼承任何環境變數。
    ///
    /// 呼叫 [`Command::env_clear`] 後，來自 [`Command::get_envs`] 的疊代器將為空。
    ///
    /// 你可以使用 [`Command::env_remove`] 清除單個映射。
    ///
    /// # 範例
    ///
    /// `sort` 的行為受 `LANG` 和 `LC_*` 環境變數的影響。清除環境使 `sort` 的行為
    /// 獨立於父行程的語言設定。
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("sort")
    ///     .arg("file.txt")
    ///     .env_clear()
    ///     .spawn()?;
    /// # std::io::Result::Ok(())
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn env_clear(&mut self) -> &mut Command {
        self.inner.env_mut().clear();
        self
    }

    /// 設定子行程的工作目錄。
    ///
    /// # 平台特定行為
    ///
    /// 如果程式路徑是相對路徑（例如 `"./script.sh"`），則該路徑應相對於父行程的
    /// 工作目錄還是相對於 `current_dir` 來解釋是不明確的。在這種情況下的行為是
    /// 平台特定且不穩定的，建議使用 [`canonicalize`] 來獲取絕對程式路徑。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("ls")
    ///     .current_dir("/bin")
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    ///
    /// [`canonicalize`]: crate::fs::canonicalize
    #[stable(feature = "process", since = "1.0.0")]
    pub fn current_dir<P: AsRef<Path>>(&mut self, dir: P) -> &mut Command {
        self.inner.cwd(dir.as_ref().as_ref());
        self
    }

    /// 子行程標準輸入（stdin）控制代碼的配置。
    ///
    /// 與 [`spawn`] 或 [`status`] 一起使用時預設為 [`inherit`]，與 [`output`] 一起使用時
    /// 預設為 [`piped`]。
    ///
    /// [`inherit`]: Stdio::inherit
    /// [`piped`]: Stdio::piped
    /// [`spawn`]: Self::spawn
    /// [`status`]: Self::status
    /// [`output`]: Self::output
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    ///
    /// Command::new("ls")
    ///     .stdin(Stdio::null())
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn stdin<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.inner.stdin(cfg.into().0);
        self
    }

    /// 子行程標準輸出（stdout）控制代碼的配置。
    ///
    /// 與 [`spawn`] 或 [`status`] 一起使用時預設為 [`inherit`]，與 [`output`] 一起使用時
    /// 預設為 [`piped`]。
    ///
    /// [`inherit`]: Stdio::inherit
    /// [`piped`]: Stdio::piped
    /// [`spawn`]: Self::spawn
    /// [`status`]: Self::status
    /// [`output`]: Self::output
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    ///
    /// Command::new("ls")
    ///     .stdout(Stdio::null())
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn stdout<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.inner.stdout(cfg.into().0);
        self
    }

    /// 子行程標準錯誤（stderr）控制代碼的配置。
    ///
    /// 與 [`spawn`] 或 [`status`] 一起使用時預設為 [`inherit`]，與 [`output`] 一起使用時
    /// 預設為 [`piped`]。
    ///
    /// [`inherit`]: Stdio::inherit
    /// [`piped`]: Stdio::piped
    /// [`spawn`]: Self::spawn
    /// [`status`]: Self::status
    /// [`output`]: Self::output
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    ///
    /// Command::new("ls")
    ///     .stderr(Stdio::null())
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn stderr<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.inner.stderr(cfg.into().0);
        self
    }

    /// 將指令作為子行程執行，並回傳其控制代碼。
    ///
    /// 預設情況下，stdin、stdout 和 stderr 從父行程繼承。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// Command::new("ls")
    ///     .spawn()
    ///     .expect("ls command failed to start");
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn spawn(&mut self) -> io::Result<Child> {
        self.inner.spawn(imp::Stdio::Inherit, true).map(Child::from_inner)
    }

    /// 將指令作為子行程執行，等待其完成並收集所有輸出。
    ///
    /// 預設情況下，stdout 和 stderr 被捕獲（並用於提供結果輸出）。stdin 不從父行程繼承，
    /// 子行程嘗試從 stdin 串流讀取的任何操作都將導致串流立即關閉。
    ///
    /// # 範例
    ///
    /// ```should_panic
    /// use std::process::Command;
    /// use std::io::{self, Write};
    /// let output = Command::new("/bin/cat")
    ///     .arg("file.txt")
    ///     .output()?;
    ///
    /// println!("status: {}", output.status);
    /// io::stdout().write_all(&output.stdout)?;
    /// io::stderr().write_all(&output.stderr)?;
    ///
    /// assert!(output.status.success());
    /// # io::Result::Ok(())
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn output(&mut self) -> io::Result<Output> {
        let (status, stdout, stderr) = imp::output(&mut self.inner)?;
        Ok(Output { status: ExitStatus(status), stdout, stderr })
    }

    /// 將指令作為子行程執行，等待其完成並收集其狀態。
    ///
    /// 預設情況下，stdin、stdout 和 stderr 從父行程繼承。
    ///
    /// # 範例
    ///
    /// ```should_panic
    /// use std::process::Command;
    ///
    /// let status = Command::new("/bin/cat")
    ///     .arg("file.txt")
    ///     .status()
    ///     .expect("failed to execute process");
    ///
    /// println!("process finished with: {status}");
    ///
    /// assert!(status.success());
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn status(&mut self) -> io::Result<ExitStatus> {
        self.inner
            .spawn(imp::Stdio::Inherit, true)
            .map(Child::from_inner)
            .and_then(|mut p| p.wait())
    }

    /// 回傳傳遞給 [`Command::new`] 的程式路徑。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::process::Command;
    ///
    /// let cmd = Command::new("echo");
    /// assert_eq!(cmd.get_program(), "echo");
    /// ```
    #[must_use]
    #[stable(feature = "command_access", since = "1.57.0")]
    pub fn get_program(&self) -> &OsStr {
        self.inner.get_program()
    }

    /// 回傳將傳遞給程式的引數疊代器。
    ///
    /// 這不包括作為第一個引數的程式路徑；它只包括通過 [`Command::arg`] 和
    /// [`Command::args`] 指定的引數。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    /// use std::process::Command;
    ///
    /// let mut cmd = Command::new("echo");
    /// cmd.arg("first").arg("second");
    /// let args: Vec<&OsStr> = cmd.get_args().collect();
    /// assert_eq!(args, &["first", "second"]);
    /// ```
    #[stable(feature = "command_access", since = "1.57.0")]
    pub fn get_args(&self) -> CommandArgs<'_> {
        CommandArgs { inner: self.inner.get_args() }
    }

    /// 回傳為子行程明確設定的環境變數疊代器。
    ///
    /// 使用 [`Command::env`]、[`Command::envs`] 和 [`Command::env_remove`] 明確設定的
    /// 環境變數可以通過此方法檢索。
    ///
    /// 請注意，此輸出不包括從父行程繼承的環境變數。
    ///
    /// 每個元素是鍵/值對的元組 `(&OsStr, Option<&OsStr>)`。[`None`] 值表示其鍵已通過
    /// [`Command::env_remove`] 明確移除。與 [`None`] 值相關聯的鍵將不再從其父行程繼承。
    ///
    /// 空疊代器可以表示沒有新增明確映射，或者呼叫了 [`Command::env_clear`]。呼叫
    /// [`Command::env_clear`] 後，子行程將不會從其父行程繼承任何環境變數。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ffi::OsStr;
    /// use std::process::Command;
    ///
    /// let mut cmd = Command::new("ls");
    /// cmd.env("TERM", "dumb").env_remove("TZ");
    /// let envs: Vec<(&OsStr, Option<&OsStr>)> = cmd.get_envs().collect();
    /// assert_eq!(envs, &[
    ///     (OsStr::new("TERM"), Some(OsStr::new("dumb"))),
    ///     (OsStr::new("TZ"), None)
    /// ]);
    /// ```
    #[stable(feature = "command_access", since = "1.57.0")]
    pub fn get_envs(&self) -> CommandEnvs<'_> {
        CommandEnvs { iter: self.inner.get_envs() }
    }

    /// 回傳子行程的工作目錄。
    ///
    /// 如果工作目錄不會被更改，則回傳 [`None`]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::path::Path;
    /// use std::process::Command;
    ///
    /// let mut cmd = Command::new("ls");
    /// assert_eq!(cmd.get_current_dir(), None);
    /// cmd.current_dir("/bin");
    /// assert_eq!(cmd.get_current_dir(), Some(Path::new("/bin")));
    /// ```
    #[must_use]
    #[stable(feature = "command_access", since = "1.57.0")]
    pub fn get_current_dir(&self) -> Option<&Path> {
        self.inner.get_current_dir()
    }

    /// 回傳子行程的環境是否將被清除。
    ///
    /// 如果呼叫了 [`Command::env_clear`] 則回傳 `true`，否則回傳 `false`。
    /// 當為 `true` 時，子行程將不會從其父行程繼承任何環境變數。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(command_resolved_envs)]
    /// use std::process::Command;
    ///
    /// let mut cmd = Command::new("ls");
    /// assert_eq!(cmd.get_env_clear(), false);
    ///
    /// cmd.env_clear();
    /// assert_eq!(cmd.get_env_clear(), true);
    /// ```
    #[must_use]
    #[unstable(feature = "command_resolved_envs", issue = "149070")]
    pub fn get_env_clear(&self) -> bool {
        self.inner.get_env_clear()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for Command {
    /// 格式化 Command 的程式和引數以供顯示。任何非 UTF-8 資料都會使用 UTF-8
    /// 替換字元進行有損轉換。
    ///
    /// 預設格式近似於程式及其引數的 shell 呼叫。它不包括大多數其他指令屬性。
    /// 輸出不保證能正常工作（例如，由於缺少 shell 轉義或路徑解析差異）。
    /// 在某些平台上，你可以使用[替換語法][the alternate syntax]來顯示更多欄位。
    ///
    /// 請注意，除錯實作是平台特定的。
    ///
    /// [the alternate syntax]: fmt#sign0
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl AsInner<imp::Command> for Command {
    #[inline]
    fn as_inner(&self) -> &imp::Command {
        &self.inner
    }
}

impl AsInnerMut<imp::Command> for Command {
    #[inline]
    fn as_inner_mut(&mut self) -> &mut imp::Command {
        &mut self.inner
    }
}

/// 指令引數的疊代器。
///
/// 此結構體由 [`Command::get_args`] 建立。請參見其文件了解更多。
#[must_use = "iterators are lazy and do nothing unless consumed"]
#[stable(feature = "command_access", since = "1.57.0")]
#[derive(Debug)]
pub struct CommandArgs<'a> {
    inner: imp::CommandArgs<'a>,
}

#[stable(feature = "command_access", since = "1.57.0")]
impl<'a> Iterator for CommandArgs<'a> {
    type Item = &'a OsStr;
    fn next(&mut self) -> Option<&'a OsStr> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

#[stable(feature = "command_access", since = "1.57.0")]
impl<'a> ExactSizeIterator for CommandArgs<'a> {
    fn len(&self) -> usize {
        self.inner.len()
    }
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

/// 指令環境變數的疊代器。
///
/// 此結構體由
/// [`Command::get_envs`][crate::process::Command::get_envs] 建立。請參見其
/// 文件了解更多。
#[must_use = "iterators are lazy and do nothing unless consumed"]
#[stable(feature = "command_access", since = "1.57.0")]
pub struct CommandEnvs<'a> {
    iter: imp::CommandEnvs<'a>,
}

#[stable(feature = "command_access", since = "1.57.0")]
impl<'a> Iterator for CommandEnvs<'a> {
    type Item = (&'a OsStr, Option<&'a OsStr>);

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

#[stable(feature = "command_access", since = "1.57.0")]
impl<'a> ExactSizeIterator for CommandEnvs<'a> {
    fn len(&self) -> usize {
        self.iter.len()
    }

    fn is_empty(&self) -> bool {
        self.iter.is_empty()
    }
}

#[stable(feature = "command_access", since = "1.57.0")]
impl<'a> fmt::Debug for CommandEnvs<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.iter.fmt(f)
    }
}

/// 已完成行程的輸出。
///
/// 這由 [`Command`] 的 [`output`] 方法或 [`Child`] 行程的
/// [`wait_with_output`] 方法在 Result 中回傳。
///
/// [`output`]: Command::output
/// [`wait_with_output`]: Child::wait_with_output
#[derive(PartialEq, Eq, Clone)]
#[stable(feature = "process", since = "1.0.0")]
pub struct Output {
    /// 行程的狀態（退出碼）。
    #[stable(feature = "process", since = "1.0.0")]
    pub status: ExitStatus,
    /// 行程寫入 stdout 的資料。
    #[stable(feature = "process", since = "1.0.0")]
    pub stdout: Vec<u8>,
    /// 行程寫入 stderr 的資料。
    #[stable(feature = "process", since = "1.0.0")]
    pub stderr: Vec<u8>,
}

impl Output {
    /// 如果收到非零退出狀態，則回傳錯誤。
    ///
    /// 如果 [`Command`] 成功退出，則回傳 `self`。
    ///
    /// 這等同於在 [`Output.status`](Output::status) 上呼叫
    /// [`exit_ok`](ExitStatus::exit_ok)。
    ///
    /// 請注意，在錯誤情況下，這將丟棄 [`Output::stderr`] 欄位。如果子行程向 stderr
    /// 輸出有用的資訊，你可以：
    /// * 使用 `cmd.stderr(Stdio::inherit())` 將子行程的 stderr 轉發到父行程的 stderr，
    ///   通常將其列印到使用者可以看到的控制台。這通常適用於命令列應用程式。
    /// * 使用自訂錯誤型別捕獲 `stderr`。這通常適用於函式庫。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(exit_status_error)]
    /// # #[cfg(all(unix, not(target_os = "android"), not(all(target_vendor = "apple", not(target_os = "macos")))))] {
    /// use std::process::Command;
    /// assert!(Command::new("false").output().unwrap().exit_ok().is_err());
    /// # }
    /// ```
    #[unstable(feature = "exit_status_error", issue = "84908")]
    pub fn exit_ok(self) -> Result<Self, ExitStatusError> {
        self.status.exit_ok()?;
        Ok(self)
    }
}

// If either stderr or stdout are valid utf8 strings it prints the valid
// strings, otherwise it prints the byte sequence instead
#[stable(feature = "process_output_debug", since = "1.7.0")]
impl fmt::Debug for Output {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        let stdout_utf8 = str::from_utf8(&self.stdout);
        let stdout_debug: &dyn fmt::Debug = match stdout_utf8 {
            Ok(ref s) => s,
            Err(_) => &self.stdout,
        };

        let stderr_utf8 = str::from_utf8(&self.stderr);
        let stderr_debug: &dyn fmt::Debug = match stderr_utf8 {
            Ok(ref s) => s,
            Err(_) => &self.stderr,
        };

        fmt.debug_struct("Output")
            .field("status", &self.status)
            .field("stdout", stdout_debug)
            .field("stderr", stderr_debug)
            .finish()
    }
}

/// 描述傳遞給 [`Command`] 的 [`stdin`]、[`stdout`] 和 [`stderr`] 方法時，
/// 應如何處理子行程的標準 I/O 串流。
///
/// [`stdin`]: Command::stdin
/// [`stdout`]: Command::stdout
/// [`stderr`]: Command::stderr
#[stable(feature = "process", since = "1.0.0")]
pub struct Stdio(imp::Stdio);

impl Stdio {
    /// 應建立一個新管道來連接父行程和子行程。
    ///
    /// # 範例
    ///
    /// 使用 stdout：
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    ///
    /// let output = Command::new("echo")
    ///     .arg("Hello, world!")
    ///     .stdout(Stdio::piped())
    ///     .output()
    ///     .expect("Failed to execute command");
    ///
    /// assert_eq!(String::from_utf8_lossy(&output.stdout), "Hello, world!\n");
    /// // Nothing echoed to console
    /// ```
    ///
    /// 使用 stdin：
    ///
    /// ```no_run
    /// use std::io::Write;
    /// use std::process::{Command, Stdio};
    ///
    /// let mut child = Command::new("rev")
    ///     .stdin(Stdio::piped())
    ///     .stdout(Stdio::piped())
    ///     .spawn()
    ///     .expect("Failed to spawn child process");
    ///
    /// let mut stdin = child.stdin.take().expect("Failed to open stdin");
    /// std::thread::spawn(move || {
    ///     stdin.write_all("Hello, world!".as_bytes()).expect("Failed to write to stdin");
    /// });
    ///
    /// let output = child.wait_with_output().expect("Failed to read stdout");
    /// assert_eq!(String::from_utf8_lossy(&output.stdout), "!dlrow ,olleH");
    /// ```
    ///
    /// 在不同時讀取 stdout 和 stderr 的情況下，向 stdin 寫入超過管道緩衝區容量的輸入
    /// 可能會導致死結。當執行任何不保證在寫入超過管道緩衝區容量的輸出之前讀取其完整
    /// stdin 的程式時，這都是一個問題。管道緩衝區的大小在不同目標上有所不同。
    ///
    #[must_use]
    #[stable(feature = "process", since = "1.0.0")]
    pub fn piped() -> Stdio {
        Stdio(imp::Stdio::MakePipe)
    }

    /// 子行程從對應的父行程描述符繼承。
    ///
    /// # 範例
    ///
    /// 使用 stdout：
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    ///
    /// let output = Command::new("echo")
    ///     .arg("Hello, world!")
    ///     .stdout(Stdio::inherit())
    ///     .output()
    ///     .expect("Failed to execute command");
    ///
    /// assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    /// // "Hello, world!" echoed to console
    /// ```
    ///
    /// 使用 stdin：
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    /// use std::io::{self, Write};
    ///
    /// let output = Command::new("rev")
    ///     .stdin(Stdio::inherit())
    ///     .stdout(Stdio::piped())
    ///     .output()?;
    ///
    /// print!("You piped in the reverse of: ");
    /// io::stdout().write_all(&output.stdout)?;
    /// # io::Result::Ok(())
    /// ```
    #[must_use]
    #[stable(feature = "process", since = "1.0.0")]
    pub fn inherit() -> Stdio {
        Stdio(imp::Stdio::Inherit)
    }

    /// 此串流將被忽略。這等同於將串流附加到 `/dev/null`。
    ///
    /// # 範例
    ///
    /// 使用 stdout：
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    ///
    /// let output = Command::new("echo")
    ///     .arg("Hello, world!")
    ///     .stdout(Stdio::null())
    ///     .output()
    ///     .expect("Failed to execute command");
    ///
    /// assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    /// // Nothing echoed to console
    /// ```
    ///
    /// 使用 stdin：
    ///
    /// ```no_run
    /// use std::process::{Command, Stdio};
    ///
    /// let output = Command::new("rev")
    ///     .stdin(Stdio::null())
    ///     .stdout(Stdio::piped())
    ///     .output()
    ///     .expect("Failed to execute command");
    ///
    /// assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    /// // Ignores any piped-in input
    /// ```
    #[must_use]
    #[stable(feature = "process", since = "1.0.0")]
    pub fn null() -> Stdio {
        Stdio(imp::Stdio::Null)
    }

    /// 如果這需要 [`Command`] 建立新管道，則回傳 `true`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(stdio_makes_pipe)]
    /// use std::process::Stdio;
    ///
    /// let io = Stdio::piped();
    /// assert_eq!(io.makes_pipe(), true);
    /// ```
    #[unstable(feature = "stdio_makes_pipe", issue = "98288")]
    pub fn makes_pipe(&self) -> bool {
        matches!(self.0, imp::Stdio::MakePipe)
    }
}

impl FromInner<imp::Stdio> for Stdio {
    fn from_inner(inner: imp::Stdio) -> Stdio {
        Stdio(inner)
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Stdio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stdio").finish_non_exhaustive()
    }
}

#[stable(feature = "stdio_from", since = "1.20.0")]
impl From<ChildStdin> for Stdio {
    /// 將 [`ChildStdin`] 轉換為 [`Stdio`]。
    ///
    /// # 範例
    ///
    /// `ChildStdin` 將在底層使用 `Stdio::from` 轉換為 `Stdio`。
    ///
    /// ```rust,no_run
    /// use std::process::{Command, Stdio};
    ///
    /// let reverse = Command::new("rev")
    ///     .stdin(Stdio::piped())
    ///     .spawn()
    ///     .expect("failed reverse command");
    ///
    /// let _echo = Command::new("echo")
    ///     .arg("Hello, world!")
    ///     .stdout(reverse.stdin.unwrap()) // Converted into a Stdio here
    ///     .output()
    ///     .expect("failed echo command");
    ///
    /// // "!dlrow ,olleH" echoed to console
    /// ```
    fn from(child: ChildStdin) -> Stdio {
        Stdio::from_inner(child.into_inner().into())
    }
}

#[stable(feature = "stdio_from", since = "1.20.0")]
impl From<ChildStdout> for Stdio {
    /// 將 [`ChildStdout`] 轉換為 [`Stdio`]。
    ///
    /// # 範例
    ///
    /// `ChildStdout` 將在底層使用 `Stdio::from` 轉換為 `Stdio`。
    ///
    /// ```rust,no_run
    /// use std::process::{Command, Stdio};
    ///
    /// let hello = Command::new("echo")
    ///     .arg("Hello, world!")
    ///     .stdout(Stdio::piped())
    ///     .spawn()
    ///     .expect("failed echo command");
    ///
    /// let reverse = Command::new("rev")
    ///     .stdin(hello.stdout.unwrap())  // Converted into a Stdio here
    ///     .output()
    ///     .expect("failed reverse command");
    ///
    /// assert_eq!(reverse.stdout, b"!dlrow ,olleH\n");
    /// ```
    fn from(child: ChildStdout) -> Stdio {
        Stdio::from_inner(child.into_inner().into())
    }
}

#[stable(feature = "stdio_from", since = "1.20.0")]
impl From<ChildStderr> for Stdio {
    /// 將 [`ChildStderr`] 轉換為 [`Stdio`]。
    ///
    /// # 範例
    ///
    /// ```rust,no_run
    /// use std::process::{Command, Stdio};
    ///
    /// let reverse = Command::new("rev")
    ///     .arg("non_existing_file.txt")
    ///     .stderr(Stdio::piped())
    ///     .spawn()
    ///     .expect("failed reverse command");
    ///
    /// let cat = Command::new("cat")
    ///     .arg("-")
    ///     .stdin(reverse.stderr.unwrap()) // Converted into a Stdio here
    ///     .output()
    ///     .expect("failed echo command");
    ///
    /// assert_eq!(
    ///     String::from_utf8_lossy(&cat.stdout),
    ///     "rev: cannot open non_existing_file.txt: No such file or directory\n"
    /// );
    /// ```
    fn from(child: ChildStderr) -> Stdio {
        Stdio::from_inner(child.into_inner().into())
    }
}

#[stable(feature = "stdio_from", since = "1.20.0")]
impl From<fs::File> for Stdio {
    /// 將 [`File`](fs::File) 轉換為 [`Stdio`]。
    ///
    /// # 範例
    ///
    /// `File` 將在底層使用 `Stdio::from` 轉換為 `Stdio`。
    ///
    /// ```rust,no_run
    /// use std::fs::File;
    /// use std::process::Command;
    ///
    /// // With the `foo.txt` file containing "Hello, world!"
    /// let file = File::open("foo.txt")?;
    ///
    /// let reverse = Command::new("rev")
    ///     .stdin(file)  // Implicit File conversion into a Stdio
    ///     .output()?;
    ///
    /// assert_eq!(reverse.stdout, b"!dlrow ,olleH");
    /// # std::io::Result::Ok(())
    /// ```
    fn from(file: fs::File) -> Stdio {
        Stdio::from_inner(file.into_inner().into())
    }
}

#[stable(feature = "stdio_from_stdio", since = "1.74.0")]
impl From<io::Stdout> for Stdio {
    /// 將指令的 stdout/stderr 重定向到我們的 stdout
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(exit_status_error)]
    /// use std::io;
    /// use std::process::Command;
    ///
    /// # fn test() -> Result<(), Box<dyn std::error::Error>> {
    /// let output = Command::new("whoami")
    // "whoami" is a command which exists on both Unix and Windows,
    // and which succeeds, producing some stdout output but no stderr.
    ///     .stdout(io::stdout())
    ///     .output()?;
    /// output.status.exit_ok()?;
    /// assert!(output.stdout.is_empty());
    /// # Ok(())
    /// # }
    /// #
    /// # if cfg!(all(unix, not(target_os = "android"), not(all(target_vendor = "apple", not(target_os = "macos"))))) {
    /// #     test().unwrap();
    /// # }
    /// ```
    fn from(inherit: io::Stdout) -> Stdio {
        Stdio::from_inner(inherit.into())
    }
}

#[stable(feature = "stdio_from_stdio", since = "1.74.0")]
impl From<io::Stderr> for Stdio {
    /// 將指令的 stdout/stderr 重定向到我們的 stderr
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(exit_status_error)]
    /// use std::io;
    /// use std::process::Command;
    ///
    /// # fn test() -> Result<(), Box<dyn std::error::Error>> {
    /// let output = Command::new("whoami")
    ///     .stdout(io::stderr())
    ///     .output()?;
    /// output.status.exit_ok()?;
    /// assert!(output.stdout.is_empty());
    /// # Ok(())
    /// # }
    /// #
    /// # if cfg!(all(unix, not(target_os = "android"), not(all(target_vendor = "apple", not(target_os = "macos"))))) {
    /// #     test().unwrap();
    /// # }
    /// ```
    fn from(inherit: io::Stderr) -> Stdio {
        Stdio::from_inner(inherit.into())
    }
}

#[stable(feature = "anonymous_pipe", since = "1.87.0")]
impl From<io::PipeWriter> for Stdio {
    fn from(pipe: io::PipeWriter) -> Self {
        Stdio::from_inner(pipe.into_inner().into())
    }
}

#[stable(feature = "anonymous_pipe", since = "1.87.0")]
impl From<io::PipeReader> for Stdio {
    fn from(pipe: io::PipeReader) -> Self {
        Stdio::from_inner(pipe.into_inner().into())
    }
}

/// 描述行程終止後的結果。
///
/// 此 `struct` 用於表示子行程的退出狀態或其他終止情況。子行程通過 [`Command`] 結構體
/// 建立，其退出狀態通過 [`status`] 方法或 [`Child`] 行程的 [`wait`] 方法公開。
///
/// `ExitStatus` 代表行程的每一種可能處置。在 Unix 上這是**等待狀態**。它*不*僅僅是
/// 一個*退出狀態*（傳遞給 `exit` 的值）。
///
/// 為了正確報告失敗行程的錯誤，請使用 [`Display`](crate::fmt::Display) 的實作列印
/// `ExitStatus` 或 `ExitStatusError` 的值。
///
/// # 與 `ExitCode` 的區別
///
/// [`ExitCode`] 旨在通過 `Termination` 特徵終止目前執行的行程，而 `ExitStatus` 則
/// 表示子行程的終止。這些 API 由於平台相容性差異和預期用途而分開；通常不可能在事後
/// 為目前行程精確地重現來自子行程的 `ExitStatus`。
///
/// [`status`]: Command::status
/// [`wait`]: Child::wait
//
// We speak slightly loosely (here and in various other places in the stdlib docs) about `exit`
// vs `_exit`.  Naming of Unix system calls is not standardised across Unices, so terminology is a
// matter of convention and tradition.  For clarity we usually speak of `exit`, even when we might
// mean an underlying system call such as `_exit`.
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
#[stable(feature = "process", since = "1.0.0")]
pub struct ExitStatus(imp::ExitStatus);

/// 預設值是表示成功完成的值。
#[stable(feature = "process_exitstatus_default", since = "1.73.0")]
impl Default for ExitStatus {
    fn default() -> Self {
        // Ideally this would be done by ExitCode::default().into() but that is complicated.
        ExitStatus::from_inner(imp::ExitStatus::default())
    }
}

/// 允許 `std` 中的擴充特徵。
#[unstable(feature = "sealed", issue = "none")]
impl crate::sealed::Sealed for ExitStatus {}

impl ExitStatus {
    /// 終止是否成功？回傳一個 `Result`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(exit_status_error)]
    /// # if cfg!(all(unix, not(all(target_vendor = "apple", not(target_os = "macos"))))) {
    /// use std::process::Command;
    ///
    /// let status = Command::new("ls")
    ///     .arg("/dev/nonexistent")
    ///     .status()
    ///     .expect("ls could not be executed");
    ///
    /// println!("ls: {status}");
    /// status.exit_ok().expect_err("/dev/nonexistent could be listed!");
    /// # } // cfg!(unix)
    /// ```
    #[unstable(feature = "exit_status_error", issue = "84908")]
    pub fn exit_ok(&self) -> Result<(), ExitStatusError> {
        self.0.exit_ok().map_err(ExitStatusError)
    }

    /// 終止是否成功？訊號終止不被視為成功，成功定義為退出狀態為零。
    ///
    /// # 範例
    ///
    /// ```rust,no_run
    /// use std::process::Command;
    ///
    /// let status = Command::new("mkdir")
    ///     .arg("projects")
    ///     .status()
    ///     .expect("failed to execute mkdir");
    ///
    /// if status.success() {
    ///     println!("'projects/' directory created");
    /// } else {
    ///     println!("failed to create 'projects/' directory: {status}");
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "process", since = "1.0.0")]
    pub fn success(&self) -> bool {
        self.0.exit_ok().is_ok()
    }

    /// 回傳行程的退出碼（若有）。
    ///
    /// 在 Unix 術語中，回傳值是**退出狀態**：如果行程通過呼叫 `exit` 完成，則為傳遞給
    /// `exit` 的值。請注意，在 Unix 上退出狀態被截斷為 8 位元，而不來自程式呼叫 `exit`
    /// 的值可能由執行時期系統產生（通常例如 255、254、127 或 126）。
    ///
    /// 在 Unix 上，如果行程被訊號終止，這將回傳 `None`。
    /// [`ExitStatusExt`](crate::os::unix::process::ExitStatusExt) 是一個擴充特徵，
    /// 用於從 `ExitStatus` 中提取此類訊號和其他詳細資訊。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// let status = Command::new("mkdir")
    ///     .arg("projects")
    ///     .status()
    ///     .expect("failed to execute mkdir");
    ///
    /// match status.code() {
    ///     Some(code) => println!("Exited with status code: {code}"),
    ///     None => println!("Process terminated by signal")
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "process", since = "1.0.0")]
    pub fn code(&self) -> Option<i32> {
        self.0.code()
    }
}

impl AsInner<imp::ExitStatus> for ExitStatus {
    #[inline]
    fn as_inner(&self) -> &imp::ExitStatus {
        &self.0
    }
}

impl FromInner<imp::ExitStatus> for ExitStatus {
    fn from_inner(s: imp::ExitStatus) -> ExitStatus {
        ExitStatus(s)
    }
}

#[stable(feature = "process", since = "1.0.0")]
impl fmt::Display for ExitStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// 允許 `std` 中的擴充特徵。
#[unstable(feature = "sealed", issue = "none")]
impl crate::sealed::Sealed for ExitStatusError {}

/// 描述行程失敗後的結果
///
/// 由 [`ExitStatus`] 上的 [`.exit_ok`](ExitStatus::exit_ok) 方法產生。
///
/// # 範例
///
/// ```
/// #![feature(exit_status_error)]
/// # if cfg!(all(unix, not(target_os = "android"), not(all(target_vendor = "apple", not(target_os = "macos"))))) {
/// use std::process::{Command, ExitStatusError};
///
/// fn run(cmd: &str) -> Result<(), ExitStatusError> {
///     Command::new(cmd).status().unwrap().exit_ok()?;
///     Ok(())
/// }
///
/// run("true").unwrap();
/// run("false").unwrap_err();
/// # } // cfg!(unix)
/// ```
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
#[unstable(feature = "exit_status_error", issue = "84908")]
// The definition of imp::ExitStatusError should ideally be such that
// Result<(), imp::ExitStatusError> has an identical representation to imp::ExitStatus.
pub struct ExitStatusError(imp::ExitStatusError);

#[unstable(feature = "exit_status_error", issue = "84908")]
impl ExitStatusError {
    /// 如果適用，從 `ExitStatusError` 中報告退出碼。
    ///
    /// 在 Unix 術語中，回傳值是**退出狀態**：如果行程通過呼叫 `exit` 完成，則為傳遞給
    /// `exit` 的值。請注意，在 Unix 上退出狀態被截斷為 8 位元，而不來自程式呼叫 `exit`
    /// 的值可能由執行時期系統產生（通常例如 255、254、127 或 126）。
    ///
    /// 在 Unix 上，如果行程被訊號終止，這將回傳 `None`。如果你想特別處理這種情況，
    /// 請考慮使用 [`ExitStatusExt`](crate::os::unix::process::ExitStatusExt) 中的方法。
    ///
    /// 如果行程通過以非零值呼叫 `exit` 完成，這將回傳該退出狀態。
    ///
    /// 如果錯誤是其他原因，它將回傳 `None`。
    ///
    /// 如果行程成功退出（即，通過呼叫 `exit(0)`），則不存在 `ExitStatusError`。
    /// 因此，`ExitStatusError::code()` 的回傳值始終為非零。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(exit_status_error)]
    /// # #[cfg(all(unix, not(target_os = "android"), not(all(target_vendor = "apple", not(target_os = "macos")))))] {
    /// use std::process::Command;
    ///
    /// let bad = Command::new("false").status().unwrap().exit_ok().unwrap_err();
    /// assert_eq!(bad.code(), Some(1));
    /// # } // #[cfg(unix)]
    /// ```
    #[must_use]
    pub fn code(&self) -> Option<i32> {
        self.code_nonzero().map(Into::into)
    }

    /// 如果適用，從 `ExitStatusError` 中報告退出碼，以 [`NonZero`] 形式回傳。
    ///
    /// 這與 [`code()`](Self::code) 完全相同，只是它回傳 <code>[NonZero]<[i32]></code>。
    ///
    /// 提供普通的 `code`（回傳普通整數）是因為它通常更方便。`code()` 的回傳值實際上也是
    /// 非零的；當你需要型別層面的非零保證時，請使用 `code_nonzero()`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(exit_status_error)]
    ///
    /// # if cfg!(all(unix, not(target_os = "android"), not(all(target_vendor = "apple", not(target_os = "macos"))))) {
    /// use std::num::NonZero;
    /// use std::process::Command;
    ///
    /// let bad = Command::new("false").status().unwrap().exit_ok().unwrap_err();
    /// assert_eq!(bad.code_nonzero().unwrap(), NonZero::new(1).unwrap());
    /// # } // cfg!(unix)
    /// ```
    #[must_use]
    pub fn code_nonzero(&self) -> Option<NonZero<i32>> {
        self.0.code()
    }

    /// 將 `ExitStatusError` 轉換（回）為 `ExitStatus`。
    #[must_use]
    pub fn into_status(&self) -> ExitStatus {
        ExitStatus(self.0.into())
    }
}

#[unstable(feature = "exit_status_error", issue = "84908")]
impl From<ExitStatusError> for ExitStatus {
    fn from(error: ExitStatusError) -> Self {
        Self(error.0.into())
    }
}

#[unstable(feature = "exit_status_error", issue = "84908")]
impl fmt::Display for ExitStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "process exited unsuccessfully: {}", self.into_status())
    }
}

#[unstable(feature = "exit_status_error", issue = "84908")]
impl crate::error::Error for ExitStatusError {}

/// 此型別代表目前行程在正常終止時可以回傳給父行程的狀態碼。
///
/// `ExitCode` 旨在僅由標準函式庫（通過 [`Termination::report()`]）使用。為了與
/// 可能不尋常的目標保持向前相容性，此型別目前不提供 `Eq`、`Hash` 或對原始值的存取。
/// 此型別確實提供 `PartialEq` 用於比較，但請注意，可能存在多個失敗碼，其中一些將
/// _不會_與 `ExitCode::FAILURE` 比較相等。標準函式庫提供了規範的 `SUCCESS` 和
/// `FAILURE` 退出碼，以及 `From<u8> for ExitCode` 用於建構其他任意退出碼。
///
/// # 可攜性
///
/// 此型別中使用的數值沒有可攜式含義，不同平台可能會遮蔽不同數量的位元。
///
/// 有關平台的規範成功和失敗碼，請參見 [`SUCCESS`] 和 [`FAILURE`] 關聯項目。
///
/// [`SUCCESS`]: ExitCode::SUCCESS
/// [`FAILURE`]: ExitCode::FAILURE
///
/// # 與 `ExitStatus` 的區別
///
/// `ExitCode` 旨在通過 `Termination` 特徵終止目前執行的行程，而 [`ExitStatus`] 則
/// 表示子行程的終止。這些 API 由於平台相容性差異和預期用途而分開；通常不可能在事後
/// 為目前行程精確地重現來自子行程的 `ExitStatus`。
///
/// # 範例
///
/// `ExitCode` 可以從 crate 的 `main` 函式回傳，因為它實作了 [`Termination`]：
///
/// ```
/// use std::process::ExitCode;
/// # fn check_foo() -> bool { true }
///
/// fn main() -> ExitCode {
///     if !check_foo() {
///         return ExitCode::from(42);
///     }
///
///     ExitCode::SUCCESS
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[stable(feature = "process_exitcode", since = "1.61.0")]
pub struct ExitCode(imp::ExitCode);

/// 允許 `std` 中的擴充特徵。
#[unstable(feature = "sealed", issue = "none")]
impl crate::sealed::Sealed for ExitCode {}

#[stable(feature = "process_exitcode", since = "1.61.0")]
impl ExitCode {
    /// 此平台上成功終止的規範 `ExitCode`。
    ///
    /// 請注意，回傳 `()` 的 `main` 隱式地產生成功終止，因此除非你也要回傳其他可能的碼，
    /// 否則不需要從 `main` 回傳這個值。
    #[stable(feature = "process_exitcode", since = "1.61.0")]
    pub const SUCCESS: ExitCode = ExitCode(imp::ExitCode::SUCCESS);

    /// 此平台上不成功終止的規範 `ExitCode`。
    ///
    /// 如果你只從 `main` 回傳此值和 `SUCCESS`，請考慮改為分別回傳 `Err(_)` 和 `Ok(())`，
    /// 這將回傳相同的碼（但也會 `eprintln!` 錯誤）。
    #[stable(feature = "process_exitcode", since = "1.61.0")]
    pub const FAILURE: ExitCode = ExitCode(imp::ExitCode::FAILURE);

    /// 以給定的 `ExitCode` 退出目前行程。
    ///
    /// 請注意，這與 [`process::exit()`][exit] 有相同的注意事項，即此函式立即終止行程，
    /// 因此目前堆疊或任何其他執行緒堆疊上的解構函式都不會執行。另請參見這些文件中關於
    /// 與 C 程式碼互通的一些重要說明。如果需要乾淨關閉，建議只需從 `main` 函式回傳此
    /// ExitCode，如[型別文件](#examples)中所示。
    ///
    /// # 與 `process::exit()` 的區別
    ///
    /// `process::exit()` 接受任何 `i32` 值作為行程的退出碼；然而，有些平台只使用該值的
    /// 子集（見 [`process::exit` 平台特定行為][exit#platform-specific-behavior]）。
    /// `ExitCode` 正是因此而存在；只有大多數平台支援的 `ExitCode` 才能被建立，因此
    /// 這些問題在此方法中（大部分）不存在。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(exitcode_exit_method)]
    /// # use std::process::ExitCode;
    /// # use std::fmt;
    /// # enum UhOhError { GenericProblem, Specific, WithCode { exit_code: ExitCode, _x: () } }
    /// # impl fmt::Display for UhOhError {
    /// #     fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result { unimplemented!() }
    /// # }
    /// // there's no way to gracefully recover from an UhOhError, so we just
    /// // print a message and exit
    /// fn handle_unrecoverable_error(err: UhOhError) -> ! {
    ///     eprintln!("UH OH! {err}");
    ///     let code = match err {
    ///         UhOhError::GenericProblem => ExitCode::FAILURE,
    ///         UhOhError::Specific => ExitCode::from(3),
    ///         UhOhError::WithCode { exit_code, .. } => exit_code,
    ///     };
    ///     code.exit_process()
    /// }
    /// ```
    #[unstable(feature = "exitcode_exit_method", issue = "97100")]
    pub fn exit_process(self) -> ! {
        exit(self.to_i32())
    }
}

impl ExitCode {
    // This is private/perma-unstable because ExitCode is opaque; we don't know that i32 will serve
    // all usecases, for example windows seems to use u32, unix uses the 8-15th bits of an i32, we
    // likely want to isolate users anything that could restrict the platform specific
    // representation of an ExitCode
    //
    // More info: https://internals.rust-lang.org/t/mini-pre-rfc-redesigning-process-exitstatus/5426
    /// 將 `ExitCode` 轉換為 i32
    #[unstable(
        feature = "process_exitcode_internals",
        reason = "exposed only for libstd",
        issue = "none"
    )]
    #[inline]
    #[doc(hidden)]
    pub fn to_i32(self) -> i32 {
        self.0.as_i32()
    }
}

/// 預設值為 [`ExitCode::SUCCESS`]
#[stable(feature = "process_exitcode_default", since = "1.75.0")]
impl Default for ExitCode {
    fn default() -> Self {
        ExitCode::SUCCESS
    }
}

#[stable(feature = "process_exitcode", since = "1.61.0")]
impl From<u8> for ExitCode {
    /// 從任意 u8 值建構一個 `ExitCode`。
    fn from(code: u8) -> Self {
        ExitCode(imp::ExitCode::from(code))
    }
}

impl AsInner<imp::ExitCode> for ExitCode {
    #[inline]
    fn as_inner(&self) -> &imp::ExitCode {
        &self.0
    }
}

impl FromInner<imp::ExitCode> for ExitCode {
    fn from_inner(s: imp::ExitCode) -> ExitCode {
        ExitCode(s)
    }
}

impl Child {
    /// 強制子行程退出。如果子行程已經退出，則回傳 `Ok(())`。
    ///
    /// 到 [`ErrorKind`] 的映射不是函式相容性合約的一部分。
    ///
    /// 這等同於在 Unix 平台上發送 SIGKILL。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// let mut command = Command::new("yes");
    /// if let Ok(mut child) = command.spawn() {
    ///     child.kill().expect("command couldn't be killed");
    /// } else {
    ///     println!("yes command didn't start");
    /// }
    /// ```
    ///
    /// [`ErrorKind`]: io::ErrorKind
    /// [`InvalidInput`]: io::ErrorKind::InvalidInput
    #[stable(feature = "process", since = "1.0.0")]
    #[cfg_attr(not(test), rustc_diagnostic_item = "child_kill")]
    pub fn kill(&mut self) -> io::Result<()> {
        self.handle.kill()
    }

    /// 回傳與此子行程相關聯的作業系統分配的行程識別符。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// let mut command = Command::new("ls");
    /// if let Ok(child) = command.spawn() {
    ///     println!("Child's ID is {}", child.id());
    /// } else {
    ///     println!("ls command didn't start");
    /// }
    /// ```
    #[must_use]
    #[stable(feature = "process_id", since = "1.3.0")]
    #[cfg_attr(not(test), rustc_diagnostic_item = "child_id")]
    pub fn id(&self) -> u32 {
        self.handle.id()
    }

    /// 等待子行程完全退出，回傳其退出時的狀態。此函式在至少被呼叫一次後，將繼續
    /// 有相同的回傳值。
    ///
    /// 子行程的 stdin 控制代碼（若有）將在等待之前關閉。這有助於避免死結：它確保子行程
    /// 不會在等待父行程輸入時阻塞，而父行程則等待子行程退出。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// let mut command = Command::new("ls");
    /// if let Ok(mut child) = command.spawn() {
    ///     child.wait().expect("command wasn't running");
    ///     println!("Child has finished its execution!");
    /// } else {
    ///     println!("ls command didn't start");
    /// }
    /// ```
    #[stable(feature = "process", since = "1.0.0")]
    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        drop(self.stdin.take());
        self.handle.wait().map(ExitStatus)
    }

    /// 嘗試收集子行程的退出狀態（若它已退出）。
    ///
    /// 此函式不會阻塞呼叫執行緒，只會檢查子行程是否已退出。如果子行程已退出，
    /// 則在 Unix 上會回收行程 ID。只要子行程已退出，此函式保證重複回傳成功的退出狀態。
    ///
    /// 如果子行程已退出，則回傳 `Ok(Some(status))`。如果此時退出狀態不可用，
    /// 則回傳 `Ok(None)`。如果發生錯誤，則回傳該錯誤。
    ///
    /// 請注意，與 `wait` 不同，此函式不會嘗試丟棄 stdin。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::process::Command;
    ///
    /// let mut child = Command::new("ls").spawn()?;
    ///
    /// match child.try_wait() {
    ///     Ok(Some(status)) => println!("exited with: {status}"),
    ///     Ok(None) => {
    ///         println!("status not ready yet, let's really wait");
    ///         let res = child.wait();
    ///         println!("result: {res:?}");
    ///     }
    ///     Err(e) => println!("error attempting to wait: {e}"),
    /// }
    /// # std::io::Result::Ok(())
    /// ```
    #[stable(feature = "process_try_wait", since = "1.18.0")]
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        Ok(self.handle.try_wait()?.map(ExitStatus))
    }

    /// 同時等待子行程退出，並收集 stdout/stderr 控制代碼上的所有剩餘輸出，
    /// 回傳一個 `Output` 實例。
    ///
    /// 子行程的 stdin 控制代碼（若有）將在等待之前關閉。這有助於避免死結：它確保子行程
    /// 不會在等待父行程輸入時阻塞，而父行程則等待子行程退出。
    ///
    /// 預設情況下，stdin、stdout 和 stderr 從父行程繼承。為了將輸出捕獲到此
    /// `Result<Output>` 中，有必要在父行程和子行程之間建立新的管道。分別使用
    /// `stdout(Stdio::piped())` 或 `stderr(Stdio::piped())`。
    ///
    /// # 範例
    ///
    /// ```should_panic
    /// use std::process::{Command, Stdio};
    ///
    /// let child = Command::new("/bin/cat")
    ///     .arg("file.txt")
    ///     .stdout(Stdio::piped())
    ///     .spawn()
    ///     .expect("failed to execute child");
    ///
    /// let output = child
    ///     .wait_with_output()
    ///     .expect("failed to wait on child");
    ///
    /// assert!(output.status.success());
    /// ```
    ///
    #[stable(feature = "process", since = "1.0.0")]
    pub fn wait_with_output(mut self) -> io::Result<Output> {
        drop(self.stdin.take());

        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        match (self.stdout.take(), self.stderr.take()) {
            (None, None) => {}
            (Some(mut out), None) => {
                let res = out.read_to_end(&mut stdout);
                res.unwrap();
            }
            (None, Some(mut err)) => {
                let res = err.read_to_end(&mut stderr);
                res.unwrap();
            }
            (Some(out), Some(err)) => {
                let res = imp::read_output(out.inner, &mut stdout, err.inner, &mut stderr);
                res.unwrap();
            }
        }

        let status = self.wait()?;
        Ok(Output { status, stdout, stderr })
    }
}

/// 以指定的退出碼終止目前行程。
///
/// 此函式永遠不會回傳，並將立即終止目前行程。退出碼被傳遞給底層作業系統，
/// 並可供其他行程使用。
///
/// 請注意，由於此函式永遠不會回傳，且它會終止行程，因此目前堆疊或任何其他執行緒
/// 堆疊上的解構函式都不會執行。如果需要乾淨關閉，建議只在已知沒有更多解構函式需要
/// 執行的位置呼叫此函式；或者，最好是從 `main` 函式回傳一個實作 [`Termination`]
/// 的型別（例如 [`ExitCode`] 或 `Result`），完全避免使用此函式：
///
/// ```
/// # use std::io::Error as MyError;
/// fn main() -> Result<(), MyError> {
///     // ...
///     Ok(())
/// }
/// ```
///
/// 在其目前的實作中，此函式將執行通過 `atexit` 註冊的退出處理程式以及其他平台特定的
/// 退出處理程式（例如 ELF 共享物件的 `fini` 區段）。這意味著 Rust 要求所有退出處理
/// 程式在任何時候都可以安全執行。特別是，如果退出處理程式清理了可能被其他執行緒並行
/// 存取的某些狀態，則退出處理程式需要與這些執行緒執行適當的同步。（此要求的替代方案
/// 是完全不執行退出處理程式，但這被認為是不可取的。請注意，從 `main` 回傳也會呼叫
/// `exit`，因此將 `exit` 設為 unsafe 操作不是一個選項。）
///
/// ## 平台特定行為
///
/// **Unix**：在類 Unix 平台上，父行程檢查退出碼時不太可能看到 `exit` 的全部 32 位元。
/// 在大多數類 Unix 平台上，只考慮八個最低有效位元。
///
/// 例如，此範例的退出碼在 Linux 上將為 `0`，但在 Windows 上為 `256`：
///
/// ```no_run
/// use std::process;
///
/// process::exit(0x0100);
/// ```
///
/// ### 與 C 程式碼的安全互通
///
/// 在 Unix 上，此函式目前使用 `exit` C 函式 [`exit`][C-exit] 來實作。從 C23 開始，
/// C 標準不允許多個執行緒並行呼叫 `exit`。Rust 使用鎖來緩解這個問題，但如果 C 程式碼
/// 呼叫 `exit`，這仍然可能導致未定義行為。請注意，從 `main` 回傳等同於呼叫 `exit`。
///
/// 因此，如果兩個並行執行緒在沒有同步的情況下執行以下操作，則為未定義行為：
/// - 一個執行緒呼叫 Rust 的 `exit` 函式或從 Rust 的 `main` 函式回傳
/// - 另一個執行緒呼叫 C 函式 `exit` 或 `quick_exit`，或從 C 的 `main` 函式回傳
///
/// 請注意，如果二進位檔包含多個 Rust 執行時期副本（例如，組合多個 `cdylib` 或
/// `staticlib` 時），它們各自有獨立的鎖，因此從在其中一個 Rust 執行時期中執行的程式碼
/// 的角度來看，「外部」Rust 程式碼基本上是 C 程式碼，並行的 `exit` 再次導致未定義行為。
///
/// 個別 C 實作可能提供比標準更多的保證，並允許並行呼叫 `exit`；請查閱你的 C 實作
/// 文件以了解詳情。
///
/// 關於使 C 中的 `exit` 執行緒安全的一些持續討論，請參見：
/// - [Rust issue #126600](https://github.com/rust-lang/rust/issues/126600)
/// - [Austin Group Bugzilla (for POSIX)](https://austingroupbugs.net/view.php?id=1845)
/// - [GNU C library Bugzilla](https://sourceware.org/bugzilla/show_bug.cgi?id=31997)
///
/// [C-exit]: https://en.cppreference.com/w/c/program/exit
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "process_exit")]
pub fn exit(code: i32) -> ! {
    crate::rt::cleanup();
    crate::sys::os::exit(code)
}

/// 以異常方式終止行程。
///
/// 此函式永遠不會回傳，並將以平台特定的「異常」方式立即終止目前行程。因此，
/// 目前堆疊或任何其他執行緒堆疊上的解構函式都不會執行，Rust IO 緩衝區（例如，
/// 來自 `BufWriter`）不會被刷新，C stdio 緩衝區（在大多數平台上）也不會被刷新。
///
/// 這與 [`panic!`] 的預設行為相反，後者展開目前執行緒的堆疊並呼叫所有解構函式。
/// 當 `panic="abort"` 被設定（無論是作為 `rustc` 的引數還是在 crate 的 Cargo.toml 中），
/// [`panic!`] 和 `abort` 是相似的。但是，[`panic!`] 仍然會呼叫[恐慌鉤子][panic hook]，
/// 而 `abort` 不會。
///
/// 如果需要乾淨關閉，建議只在已知沒有更多解構函式需要執行的已知位置呼叫此函式。
///
/// 行程的終止將類似於 C 的 `abort()` 函式。在 Unix 上，行程將以訊號 `SIGABRT` 終止，
/// 這通常意味著 shell 列印「Aborted」。
///
/// # 範例
///
/// ```no_run
/// use std::process;
///
/// fn main() {
///     println!("aborting");
///
///     process::abort();
///
///     // execution never gets here
/// }
/// ```
///
/// `abort` 函式終止行程，因此以下範例中的解構函式不會被執行：
///
/// ```no_run
/// use std::process;
///
/// struct HasDrop;
///
/// impl Drop for HasDrop {
///     fn drop(&mut self) {
///         println!("This will never be printed!");
///     }
/// }
///
/// fn main() {
///     let _x = HasDrop;
///     process::abort();
///     // the destructor implemented for HasDrop will never get run
/// }
/// ```
///
/// [panic hook]: crate::panic::set_hook
#[stable(feature = "process_abort", since = "1.17.0")]
#[cold]
#[cfg_attr(not(test), rustc_diagnostic_item = "process_abort")]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
pub fn abort() -> ! {
    crate::sys::abort_internal();
}

/// 回傳與此行程相關聯的作業系統分配的行程識別符。
///
/// # 範例
///
/// ```no_run
/// use std::process;
///
/// println!("My pid is {}", process::id());
/// ```
#[must_use]
#[stable(feature = "getpid", since = "1.26.0")]
pub fn id() -> u32 {
    crate::sys::os::getpid()
}

/// 用於在 `main` 函式中實作任意回傳型別的特徵。
///
/// C 的 main 函式只支援回傳整數。因此，每個實作 `Termination` 特徵的型別都必須被
/// 轉換為整數。
///
/// 預設實作回傳 `libc::EXIT_SUCCESS` 以表示成功執行。在失敗的情況下，
/// 回傳 `libc::EXIT_FAILURE`。
///
/// 由於不同的執行時期對 `main` 函式的回傳值有不同的規格，此特徵為了方便起見，
/// 可能只在標準函式庫的執行時期上可用。其他執行時期不需要提供類似的功能。
#[cfg_attr(not(any(test, doctest)), lang = "termination")]
#[stable(feature = "termination_trait_lib", since = "1.61.0")]
#[rustc_on_unimplemented(on(
    cause = "MainFunctionType",
    message = "`main` has invalid return type `{Self}`",
    label = "`main` can only return types that implement `{This}`"
))]
pub trait Termination {
    /// 被呼叫以獲取值作為狀態碼的表示。此狀態碼被回傳給作業系統。
    #[stable(feature = "termination_trait_lib", since = "1.61.0")]
    fn report(self) -> ExitCode;
}

#[stable(feature = "termination_trait_lib", since = "1.61.0")]
impl Termination for () {
    #[inline]
    fn report(self) -> ExitCode {
        ExitCode::SUCCESS
    }
}

#[stable(feature = "termination_trait_lib", since = "1.61.0")]
impl Termination for ! {
    fn report(self) -> ExitCode {
        self
    }
}

#[stable(feature = "termination_trait_lib", since = "1.61.0")]
impl Termination for Infallible {
    fn report(self) -> ExitCode {
        match self {}
    }
}

#[stable(feature = "termination_trait_lib", since = "1.61.0")]
impl Termination for ExitCode {
    #[inline]
    fn report(self) -> ExitCode {
        self
    }
}

#[stable(feature = "termination_trait_lib", since = "1.61.0")]
impl<T: Termination, E: fmt::Debug> Termination for Result<T, E> {
    fn report(self) -> ExitCode {
        match self {
            Ok(val) => val.report(),
            Err(err) => {
                io::attempt_print_to_stderr(format_args_nl!("Error: {err:?}"));
                ExitCode::FAILURE
            }
        }
    }
}
