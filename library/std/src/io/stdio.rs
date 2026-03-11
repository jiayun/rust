#![cfg_attr(test, allow(unused))]

#[cfg(test)]
mod tests;

use crate::cell::{Cell, RefCell};
use crate::fmt;
use crate::fs::File;
use crate::io::prelude::*;
use crate::io::{
    self, BorrowedCursor, BufReader, IoSlice, IoSliceMut, LineWriter, Lines, SpecReadByte,
};
use crate::panic::{RefUnwindSafe, UnwindSafe};
use crate::sync::atomic::{Atomic, AtomicBool, Ordering};
use crate::sync::{Arc, Mutex, MutexGuard, OnceLock, ReentrantLock, ReentrantLockGuard};
use crate::sys::stdio;
use crate::thread::AccessError;

type LocalStream = Arc<Mutex<Vec<u8>>>;

thread_local! {
    /// 由測試 crate 用於擷取 print 巨集和 panic 的輸出。
    static OUTPUT_CAPTURE: Cell<Option<LocalStream>> = const {
        Cell::new(None)
    }
}

/// 用於表示 OUTPUT_CAPTURE 是否被使用的旗標。
///
/// 若其為 None 且從未在任何執行緒中設定，則此旗標設為 false，
/// OUTPUT_CAPTURE 可在所有執行緒上安全地被忽略，節省了
/// 注冊未使用的執行緒區域變數的時間和記憶體。
///
/// 關於記憶體排序的注意事項：此旗標包含執行緒區域變數是否可能正在使用的資訊。
/// 雖然這是一個全域旗標，但執行緒之間的記憶體排序並不重要：
/// 我們只需要此旗標在 *同一執行緒內* 的 set_output_capture 和 print_to 之間有一致的順序。
/// 在同一執行緒中，事物總是具有完美一致的順序。因此 Ordering::Relaxed 是合適的。
static OUTPUT_CAPTURE_USED: Atomic<bool> = AtomicBool::new(false);

/// 此行程的標準輸入串流原始實例的控制代碼。
///
/// 此控制代碼不以任何方式同步或緩衝。透過
/// `std::io::stdio::stdin_raw` 函式建立。
struct StdinRaw(stdio::Stdin);

/// 此行程的標準輸出串流原始實例的控制代碼。
///
/// 此控制代碼不以任何方式同步或緩衝。透過
/// `std::io::stdio::stdout_raw` 函式建立。
struct StdoutRaw(stdio::Stdout);

/// 此行程的標準錯誤串流原始實例的控制代碼。
///
/// 此控制代碼不以任何方式同步或緩衝。透過
/// `std::io::stdio::stderr_raw` 函式建立。
struct StderrRaw(stdio::Stderr);

/// 建立此行程的標準輸入的新原始控制代碼。
///
/// 回傳的控制代碼不與任何其他已建立的控制代碼或
/// `std::io::stdin` 回傳的控制代碼互動。由 `std::io::stdin`
/// 控制代碼緩衝的資料**不**可供此函式回傳的原始控制代碼使用。
///
/// 回傳的控制代碼沒有外部同步或緩衝。
#[unstable(feature = "libstd_sys_internals", issue = "none")]
const fn stdin_raw() -> StdinRaw {
    StdinRaw(stdio::Stdin::new())
}

/// 建立此行程的標準輸出串流的新原始控制代碼。
///
/// 回傳的控制代碼不與任何其他已建立的控制代碼或
/// `std::io::stdout` 回傳的控制代碼互動。請注意，資料由
/// `std::io::stdout` 控制代碼緩衝，因此透過此原始控制代碼發生的寫入
/// 可能會出現在之前寫入的前面。
///
/// 回傳的控制代碼上沒有額外的外部同步或緩衝層。
#[unstable(feature = "libstd_sys_internals", issue = "none")]
const fn stdout_raw() -> StdoutRaw {
    StdoutRaw(stdio::Stdout::new())
}

/// 建立此行程的標準錯誤串流的新原始控制代碼。
///
/// 回傳的控制代碼不與任何其他已建立的控制代碼或
/// `std::io::stderr` 回傳的控制代碼互動。
///
/// 回傳的控制代碼上沒有額外的外部同步或緩衝層。
#[unstable(feature = "libstd_sys_internals", issue = "none")]
const fn stderr_raw() -> StderrRaw {
    StderrRaw(stdio::Stderr::new())
}

impl Read for StdinRaw {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        handle_ebadf(self.0.read(buf), || Ok(0))
    }

    fn read_buf(&mut self, buf: BorrowedCursor<'_>) -> io::Result<()> {
        handle_ebadf(self.0.read_buf(buf), || Ok(()))
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        handle_ebadf(self.0.read_vectored(bufs), || Ok(0))
    }

    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.0.is_read_vectored()
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> {
        if buf.is_empty() {
            return Ok(());
        }
        handle_ebadf(self.0.read_exact(buf), || Err(io::Error::READ_EXACT_EOF))
    }

    fn read_buf_exact(&mut self, buf: BorrowedCursor<'_>) -> io::Result<()> {
        if buf.capacity() == 0 {
            return Ok(());
        }
        handle_ebadf(self.0.read_buf_exact(buf), || Err(io::Error::READ_EXACT_EOF))
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        handle_ebadf(self.0.read_to_end(buf), || Ok(0))
    }

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        handle_ebadf(self.0.read_to_string(buf), || Ok(0))
    }
}

impl Write for StdoutRaw {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        handle_ebadf(self.0.write(buf), || Ok(buf.len()))
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        let total = || Ok(bufs.iter().map(|b| b.len()).sum());
        handle_ebadf(self.0.write_vectored(bufs), total)
    }

    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.0.is_write_vectored()
    }

    fn flush(&mut self) -> io::Result<()> {
        handle_ebadf(self.0.flush(), || Ok(()))
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        handle_ebadf(self.0.write_all(buf), || Ok(()))
    }

    fn write_all_vectored(&mut self, bufs: &mut [IoSlice<'_>]) -> io::Result<()> {
        handle_ebadf(self.0.write_all_vectored(bufs), || Ok(()))
    }

    fn write_fmt(&mut self, fmt: fmt::Arguments<'_>) -> io::Result<()> {
        handle_ebadf(self.0.write_fmt(fmt), || Ok(()))
    }
}

impl Write for StderrRaw {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        handle_ebadf(self.0.write(buf), || Ok(buf.len()))
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        let total = || Ok(bufs.iter().map(|b| b.len()).sum());
        handle_ebadf(self.0.write_vectored(bufs), total)
    }

    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.0.is_write_vectored()
    }

    fn flush(&mut self) -> io::Result<()> {
        handle_ebadf(self.0.flush(), || Ok(()))
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        handle_ebadf(self.0.write_all(buf), || Ok(()))
    }

    fn write_all_vectored(&mut self, bufs: &mut [IoSlice<'_>]) -> io::Result<()> {
        handle_ebadf(self.0.write_all_vectored(bufs), || Ok(()))
    }

    fn write_fmt(&mut self, fmt: fmt::Arguments<'_>) -> io::Result<()> {
        handle_ebadf(self.0.write_fmt(fmt), || Ok(()))
    }
}

fn handle_ebadf<T>(r: io::Result<T>, default: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    match r {
        Err(ref e) if stdio::is_ebadf(e) => default(),
        r => r,
    }
}

/// 行程的標準輸入串流的控制代碼。
///
/// 每個控制代碼都是對此行程輸入資料全域緩衝區的共享參考。
/// 控制代碼可以被 `lock`'d 以獲得對 [`BufRead`] 方法的完整存取
/// （例如，`.lines()`）。對此控制代碼的讀取在其他方面相對於其他讀取是鎖定的。
///
/// 此控制代碼實作了 `Read` trait，但請注意對 `Stdin` 的並行讀取
/// 必須謹慎執行。
///
/// 由 [`io::stdin`] 方法建立。
///
/// [`io::stdin`]: stdin
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試讀取非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
///
/// # 範例
///
/// ```no_run
/// use std::io;
///
/// fn main() -> io::Result<()> {
///     let mut buffer = String::new();
///     let stdin = io::stdin(); // We get `Stdin` here.
///     stdin.read_line(&mut buffer)?;
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "Stdin")]
pub struct Stdin {
    inner: &'static Mutex<BufReader<StdinRaw>>,
}

/// [`Stdin`] 控制代碼的已鎖定參考。
///
/// 此控制代碼同時實作了 [`Read`] 和 [`BufRead`] trait，並
/// 透過 [`Stdin::lock`] 方法建立。
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試讀取非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
///
/// # 範例
///
/// ```no_run
/// use std::io::{self, BufRead};
///
/// fn main() -> io::Result<()> {
///     let mut buffer = String::new();
///     let stdin = io::stdin(); // We get `Stdin` here.
///     {
///         let mut handle = stdin.lock(); // We get `StdinLock` here.
///         handle.read_line(&mut buffer)?;
///     } // `StdinLock` is dropped here.
///     Ok(())
/// }
/// ```
#[must_use = "if unused stdin will immediately unlock"]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct StdinLock<'a> {
    inner: MutexGuard<'a, BufReader<StdinRaw>>,
}

/// 建立目前行程的標準輸入的新控制代碼。
///
/// 每個回傳的控制代碼都是對共享全域緩衝區的參考，其存取
/// 透過互斥鎖同步。若您需要對鎖定有更明確的控制，
/// 請參閱 [`Stdin::lock`] 方法。
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試讀取非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
///
/// # 範例
///
/// 使用隱式同步：
///
/// ```no_run
/// use std::io;
///
/// fn main() -> io::Result<()> {
///     let mut buffer = String::new();
///     io::stdin().read_line(&mut buffer)?;
///     Ok(())
/// }
/// ```
///
/// 使用顯式同步：
///
/// ```no_run
/// use std::io::{self, BufRead};
///
/// fn main() -> io::Result<()> {
///     let mut buffer = String::new();
///     let stdin = io::stdin();
///     let mut handle = stdin.lock();
///
///     handle.read_line(&mut buffer)?;
///     Ok(())
/// }
/// ```
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn stdin() -> Stdin {
    static INSTANCE: OnceLock<Mutex<BufReader<StdinRaw>>> = OnceLock::new();
    Stdin {
        inner: INSTANCE.get_or_init(|| {
            Mutex::new(BufReader::with_capacity(stdio::STDIN_BUF_SIZE, stdin_raw()))
        }),
    }
}

impl Stdin {
    /// 鎖定此控制代碼到標準輸入串流，回傳一個可讀取的守衛。
    ///
    /// 當回傳的鎖定離開作用域時，鎖定將被釋放。
    /// 回傳的守衛也實作了 [`Read`] 和 [`BufRead`] trait，
    /// 用於存取底層資料。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::{self, BufRead};
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut buffer = String::new();
    ///     let stdin = io::stdin();
    ///     let mut handle = stdin.lock();
    ///
    ///     handle.read_line(&mut buffer)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn lock(&self) -> StdinLock<'static> {
        // Locks this handle with 'static lifetime. This depends on the
        // implementation detail that the underlying `Mutex` is static.
        StdinLock { inner: self.inner.lock().unwrap_or_else(|e| e.into_inner()) }
    }

    /// 鎖定此控制代碼並讀取一行輸入，將其附加到指定的緩衝區。
    ///
    /// 關於此方法的詳細語義，請參閱 [`BufRead::read_line`] 的文件說明。特別是：
    /// * 緩衝區的先前內容將被保留。若要避免附加到緩衝區，
    ///   需要先 [`clear`] 它。
    /// * 尾端的換行字元（若有）包含在緩衝區中。
    ///
    /// [`clear`]: String::clear
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    ///
    /// let mut input = String::new();
    /// match io::stdin().read_line(&mut input) {
    ///     Ok(n) => {
    ///         println!("{n} bytes read");
    ///         println!("{input}");
    ///     }
    ///     Err(error) => println!("error: {error}"),
    /// }
    /// ```
    ///
    /// 您可以用以下兩種方式執行範例：
    ///
    /// - 將一些文字透過管線傳入，例如 `printf foo | path/to/executable`
    /// - 直接執行可執行檔並以互動方式輸入文字，
    ///   在此情況下，它將等待 Enter 鍵被按下後再繼續
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_confusables("get_line")]
    pub fn read_line(&self, buf: &mut String) -> io::Result<usize> {
        self.lock().read_line(buf)
    }

    /// 消耗此控制代碼並回傳輸入行的迭代器。
    ///
    /// 關於此方法的詳細語義，請參閱 [`BufRead::lines`] 的文件說明。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    ///
    /// let lines = io::stdin().lines();
    /// for line in lines {
    ///     println!("got a line: {}", line.unwrap());
    /// }
    /// ```
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "stdin_forwarders", since = "1.62.0")]
    pub fn lines(self) -> Lines<StdinLock<'static>> {
        self.lock().lines()
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Stdin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stdin").finish_non_exhaustive()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Read for Stdin {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.lock().read(buf)
    }
    fn read_buf(&mut self, buf: BorrowedCursor<'_>) -> io::Result<()> {
        self.lock().read_buf(buf)
    }
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        self.lock().read_vectored(bufs)
    }
    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.lock().is_read_vectored()
    }
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.lock().read_to_end(buf)
    }
    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        self.lock().read_to_string(buf)
    }
    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> {
        self.lock().read_exact(buf)
    }
    fn read_buf_exact(&mut self, cursor: BorrowedCursor<'_>) -> io::Result<()> {
        self.lock().read_buf_exact(cursor)
    }
}

#[stable(feature = "read_shared_stdin", since = "1.78.0")]
impl Read for &Stdin {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.lock().read(buf)
    }
    fn read_buf(&mut self, buf: BorrowedCursor<'_>) -> io::Result<()> {
        self.lock().read_buf(buf)
    }
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        self.lock().read_vectored(bufs)
    }
    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.lock().is_read_vectored()
    }
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.lock().read_to_end(buf)
    }
    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        self.lock().read_to_string(buf)
    }
    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> {
        self.lock().read_exact(buf)
    }
    fn read_buf_exact(&mut self, cursor: BorrowedCursor<'_>) -> io::Result<()> {
        self.lock().read_buf_exact(cursor)
    }
}

// only used by platform-dependent io::copy specializations, i.e. unused on some platforms
#[cfg(any(target_os = "linux", target_os = "android"))]
impl StdinLock<'_> {
    pub(crate) fn as_mut_buf(&mut self) -> &mut BufReader<impl Read> {
        &mut self.inner
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Read for StdinLock<'_> {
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

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        self.inner.read_to_string(buf)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> {
        self.inner.read_exact(buf)
    }

    fn read_buf_exact(&mut self, cursor: BorrowedCursor<'_>) -> io::Result<()> {
        self.inner.read_buf_exact(cursor)
    }
}

impl SpecReadByte for StdinLock<'_> {
    #[inline]
    fn spec_read_byte(&mut self) -> Option<io::Result<u8>> {
        BufReader::spec_read_byte(&mut *self.inner)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl BufRead for StdinLock<'_> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.inner.fill_buf()
    }

    fn consume(&mut self, n: usize) {
        self.inner.consume(n)
    }

    fn read_until(&mut self, byte: u8, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.inner.read_until(byte, buf)
    }

    fn read_line(&mut self, buf: &mut String) -> io::Result<usize> {
        self.inner.read_line(buf)
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for StdinLock<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StdinLock").finish_non_exhaustive()
    }
}

/// 目前行程的全域標準輸出串流的控制代碼。
///
/// 每個控制代碼共享要寫入標準輸出串流的全域資料緩衝區。
/// 存取也透過鎖定進行同步，可透過 [`lock`] 方法對鎖定進行明確控制。
///
/// 預設情況下，當連接到終端機時，控制代碼採用行緩衝，意即
/// 當遇到換行符（`\n`）時自動刷新。若要立即輸出，可以手動呼叫 [`flush`] 方法。
/// 當控制代碼離開作用域時，緩衝區會自動刷新。
///
/// 由 [`io::stdout`] 方法建立。
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試寫入非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
///
/// [`lock`]: Stdout::lock
/// [`flush`]: Write::flush
/// [`io::stdout`]: stdout
#[stable(feature = "rust1", since = "1.0.0")]
pub struct Stdout {
    // FIXME: this should be LineWriter or BufWriter depending on the state of
    //        stdout (tty or not). Note that if this is not line buffered it
    //        should also flush-on-panic or some form of flush-on-abort.
    inner: &'static ReentrantLock<RefCell<LineWriter<StdoutRaw>>>,
}

/// [`Stdout`] 控制代碼的已鎖定參考。
///
/// 此控制代碼實作了 [`Write`] trait，並透過
/// [`Stdout::lock`] 方法建立。更多詳情請參閱其文件說明。
///
/// 預設情況下，當連接到終端機時，控制代碼採用行緩衝，意即
/// 當遇到換行符（`\n`）時自動刷新。若要立即輸出，可以手動呼叫 [`flush`] 方法。
/// 當控制代碼離開作用域時，緩衝區會自動刷新。
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試寫入非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
///
/// [`flush`]: Write::flush
#[must_use = "if unused stdout will immediately unlock"]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct StdoutLock<'a> {
    inner: ReentrantLockGuard<'a, RefCell<LineWriter<StdoutRaw>>>,
}

static STDOUT: OnceLock<ReentrantLock<RefCell<LineWriter<StdoutRaw>>>> = OnceLock::new();

/// 建立目前行程的標準輸出的新控制代碼。
///
/// 每個回傳的控制代碼都是對共享全域緩衝區的參考，其存取
/// 透過互斥鎖同步。若您需要對鎖定有更明確的控制，
/// 請參閱 [`Stdout::lock`] 方法。
///
/// 預設情況下，當連接到終端機時，控制代碼採用行緩衝，意即
/// 當遇到換行符（`\n`）時自動刷新。若要立即輸出，可以手動呼叫 [`flush`] 方法。
/// 當控制代碼離開作用域時，緩衝區會自動刷新。
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試寫入非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
///
/// # 範例
///
/// 使用隱式同步：
///
/// ```no_run
/// use std::io::{self, Write};
///
/// fn main() -> io::Result<()> {
///     io::stdout().write_all(b"hello world")?;
///
///     Ok(())
/// }
/// ```
///
/// 使用顯式同步：
///
/// ```no_run
/// use std::io::{self, Write};
///
/// fn main() -> io::Result<()> {
///     let stdout = io::stdout();
///     let mut handle = stdout.lock();
///
///     handle.write_all(b"hello world")?;
///
///     Ok(())
/// }
/// ```
///
/// 確保輸出立即刷新：
///
/// ```no_run
/// use std::io::{self, Write};
///
/// fn main() -> io::Result<()> {
///     let mut stdout = io::stdout();
///     stdout.write_all(b"hello, ")?;
///     stdout.flush()?;                // Manual flush
///     stdout.write_all(b"world!\n")?; // Automatically flushed
///     Ok(())
/// }
/// ```
///
/// [`flush`]: Write::flush
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "io_stdout")]
pub fn stdout() -> Stdout {
    Stdout {
        inner: STDOUT
            .get_or_init(|| ReentrantLock::new(RefCell::new(LineWriter::new(stdout_raw())))),
    }
}

// Flush the data and disable buffering during shutdown
// by replacing the line writer by one with zero
// buffering capacity.
pub fn cleanup() {
    let mut initialized = false;
    let stdout = STDOUT.get_or_init(|| {
        initialized = true;
        ReentrantLock::new(RefCell::new(LineWriter::with_capacity(0, stdout_raw())))
    });

    if !initialized {
        // The buffer was previously initialized, overwrite it here.
        // We use try_lock() instead of lock(), because someone
        // might have leaked a StdoutLock, which would
        // otherwise cause a deadlock here.
        if let Some(lock) = stdout.try_lock() {
            *lock.borrow_mut() = LineWriter::with_capacity(0, stdout_raw());
        }
    }
}

impl Stdout {
    /// 鎖定此控制代碼到標準輸出串流，回傳一個可寫入的守衛。
    ///
    /// 當回傳的鎖定離開作用域時，鎖定將被釋放。
    /// 回傳的守衛也實作了 `Write` trait，用於寫入資料。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::{self, Write};
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut stdout = io::stdout().lock();
    ///
    ///     stdout.write_all(b"hello world")?;
    ///
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn lock(&self) -> StdoutLock<'static> {
        // Locks this handle with 'static lifetime. This depends on the
        // implementation detail that the underlying `ReentrantMutex` is
        // static.
        StdoutLock { inner: self.inner.lock() }
    }
}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl UnwindSafe for Stdout {}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl RefUnwindSafe for Stdout {}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Stdout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stdout").finish_non_exhaustive()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Write for Stdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&*self).write(buf)
    }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        (&*self).write_vectored(bufs)
    }
    #[inline]
    fn is_write_vectored(&self) -> bool {
        io::Write::is_write_vectored(&&*self)
    }
    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        (&*self).write_all(buf)
    }
    fn write_all_vectored(&mut self, bufs: &mut [IoSlice<'_>]) -> io::Result<()> {
        (&*self).write_all_vectored(bufs)
    }
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        (&*self).write_fmt(args)
    }
}

#[stable(feature = "write_mt", since = "1.48.0")]
impl Write for &Stdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.lock().write(buf)
    }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.lock().write_vectored(bufs)
    }
    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.lock().is_write_vectored()
    }
    fn flush(&mut self) -> io::Result<()> {
        self.lock().flush()
    }
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.lock().write_all(buf)
    }
    fn write_all_vectored(&mut self, bufs: &mut [IoSlice<'_>]) -> io::Result<()> {
        self.lock().write_all_vectored(bufs)
    }
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        self.lock().write_fmt(args)
    }
}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl UnwindSafe for StdoutLock<'_> {}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl RefUnwindSafe for StdoutLock<'_> {}

#[stable(feature = "rust1", since = "1.0.0")]
impl Write for StdoutLock<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.borrow_mut().write(buf)
    }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.inner.borrow_mut().write_vectored(bufs)
    }
    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.inner.borrow_mut().is_write_vectored()
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.borrow_mut().flush()
    }
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.inner.borrow_mut().write_all(buf)
    }
    fn write_all_vectored(&mut self, bufs: &mut [IoSlice<'_>]) -> io::Result<()> {
        self.inner.borrow_mut().write_all_vectored(bufs)
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for StdoutLock<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StdoutLock").finish_non_exhaustive()
    }
}

/// 行程的標準錯誤串流的控制代碼。
///
/// 更多資訊請參閱 [`io::stderr`] 方法。
///
/// [`io::stderr`]: stderr
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試寫入非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
#[stable(feature = "rust1", since = "1.0.0")]
pub struct Stderr {
    inner: &'static ReentrantLock<RefCell<StderrRaw>>,
}

/// [`Stderr`] 控制代碼的已鎖定參考。
///
/// 此控制代碼實作了 [`Write`] trait，並透過
/// [`Stderr::lock`] 方法建立。更多詳情請參閱其文件說明。
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試寫入非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
#[must_use = "if unused stderr will immediately unlock"]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct StderrLock<'a> {
    inner: ReentrantLockGuard<'a, RefCell<StderrRaw>>,
}

/// 建立目前行程的標準錯誤的新控制代碼。
///
/// 此控制代碼未被緩衝。
///
/// ### 注意：Windows 可移植性考量
///
/// 在主控台中操作時，此串流的 Windows 實作不支援
/// 非 UTF-8 位元組序列。嘗試寫入非有效 UTF-8 的位元組將回傳
/// 錯誤。
///
/// 在具有分離主控台的行程中，例如使用
/// `#![windows_subsystem = "windows"]` 的行程，或從此類行程衍生的子行程中，
/// 所含的控制代碼將為 null。在此類情況下，標準程式庫的 `Read` 和
/// `Write` 將不執行任何操作且靜默成功。所有其他 I/O 操作，透過
/// 標準程式庫或透過原始 Windows API 呼叫，將會失敗。
///
/// # 範例
///
/// 使用隱式同步：
///
/// ```no_run
/// use std::io::{self, Write};
///
/// fn main() -> io::Result<()> {
///     io::stderr().write_all(b"hello world")?;
///
///     Ok(())
/// }
/// ```
///
/// 使用顯式同步：
///
/// ```no_run
/// use std::io::{self, Write};
///
/// fn main() -> io::Result<()> {
///     let stderr = io::stderr();
///     let mut handle = stderr.lock();
///
///     handle.write_all(b"hello world")?;
///
///     Ok(())
/// }
/// ```
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "io_stderr")]
pub fn stderr() -> Stderr {
    // Note that unlike `stdout()` we don't use `at_exit` here to register a
    // destructor. Stderr is not buffered, so there's no need to run a
    // destructor for flushing the buffer
    static INSTANCE: ReentrantLock<RefCell<StderrRaw>> =
        ReentrantLock::new(RefCell::new(stderr_raw()));

    Stderr { inner: &INSTANCE }
}

impl Stderr {
    /// 鎖定此控制代碼到標準錯誤串流，回傳一個可寫入的守衛。
    ///
    /// 當回傳的鎖定離開作用域時，鎖定將被釋放。
    /// 回傳的守衛也實作了 [`Write`] trait，用於寫入資料。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{self, Write};
    ///
    /// fn foo() -> io::Result<()> {
    ///     let stderr = io::stderr();
    ///     let mut handle = stderr.lock();
    ///
    ///     handle.write_all(b"hello world")?;
    ///
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn lock(&self) -> StderrLock<'static> {
        // Locks this handle with 'static lifetime. This depends on the
        // implementation detail that the underlying `ReentrantMutex` is
        // static.
        StderrLock { inner: self.inner.lock() }
    }
}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl UnwindSafe for Stderr {}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl RefUnwindSafe for Stderr {}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for Stderr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stderr").finish_non_exhaustive()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Write for Stderr {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&*self).write(buf)
    }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        (&*self).write_vectored(bufs)
    }
    #[inline]
    fn is_write_vectored(&self) -> bool {
        io::Write::is_write_vectored(&&*self)
    }
    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        (&*self).write_all(buf)
    }
    fn write_all_vectored(&mut self, bufs: &mut [IoSlice<'_>]) -> io::Result<()> {
        (&*self).write_all_vectored(bufs)
    }
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        (&*self).write_fmt(args)
    }
}

#[stable(feature = "write_mt", since = "1.48.0")]
impl Write for &Stderr {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.lock().write(buf)
    }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.lock().write_vectored(bufs)
    }
    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.lock().is_write_vectored()
    }
    fn flush(&mut self) -> io::Result<()> {
        self.lock().flush()
    }
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.lock().write_all(buf)
    }
    fn write_all_vectored(&mut self, bufs: &mut [IoSlice<'_>]) -> io::Result<()> {
        self.lock().write_all_vectored(bufs)
    }
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        self.lock().write_fmt(args)
    }
}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl UnwindSafe for StderrLock<'_> {}

#[stable(feature = "catch_unwind", since = "1.9.0")]
impl RefUnwindSafe for StderrLock<'_> {}

#[stable(feature = "rust1", since = "1.0.0")]
impl Write for StderrLock<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.borrow_mut().write(buf)
    }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.inner.borrow_mut().write_vectored(bufs)
    }
    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.inner.borrow_mut().is_write_vectored()
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.borrow_mut().flush()
    }
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.inner.borrow_mut().write_all(buf)
    }
    fn write_all_vectored(&mut self, bufs: &mut [IoSlice<'_>]) -> io::Result<()> {
        self.inner.borrow_mut().write_all_vectored(bufs)
    }
}

#[stable(feature = "std_debug", since = "1.16.0")]
impl fmt::Debug for StderrLock<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StderrLock").finish_non_exhaustive()
    }
}

/// 設定執行緒區域輸出擷取緩衝區並回傳舊的緩衝區。
#[unstable(
    feature = "internal_output_capture",
    reason = "this function is meant for use in the test crate \
        and may disappear in the future",
    issue = "none"
)]
#[doc(hidden)]
pub fn set_output_capture(sink: Option<LocalStream>) -> Option<LocalStream> {
    try_set_output_capture(sink).expect(
        "cannot access a Thread Local Storage value \
         during or after destruction",
    )
}

/// 嘗試設定執行緒區域輸出擷取緩衝區並回傳舊的緩衝區。
/// 一旦執行緒區域解構函式被呼叫，此操作可能會失敗。它在 panic
/// 處理中代替 `set_output_capture` 使用。
#[unstable(
    feature = "internal_output_capture",
    reason = "this function is meant for use in the test crate \
    and may disappear in the future",
    issue = "none"
)]
#[doc(hidden)]
pub fn try_set_output_capture(
    sink: Option<LocalStream>,
) -> Result<Option<LocalStream>, AccessError> {
    if sink.is_none() && !OUTPUT_CAPTURE_USED.load(Ordering::Relaxed) {
        // OUTPUT_CAPTURE is definitely None since OUTPUT_CAPTURE_USED is false.
        return Ok(None);
    }
    OUTPUT_CAPTURE_USED.store(true, Ordering::Relaxed);
    OUTPUT_CAPTURE.try_with(move |slot| slot.replace(sink))
}

/// 若已啟用且可行，將 `args` 寫入擷取緩衝區，否則寫入 `global_s`。
/// `label` 在 panic 訊息中識別該串流。
///
/// 此函式用於列印錯誤訊息，因此在 `OUTPUT_CAPTURE` 無法使用時，
/// 會特別注意避免引發 panic。
/// 例如，若用於輸出擷取的 TLS 金鑰已被銷毀，或
/// 若本地串流正被另一個執行緒使用，它將回退到全域串流。
///
/// 但是，若實際的 I/O 造成錯誤，此函式確實會 panic。
///
/// 寫入非阻塞的 stdout/stderr 可能導致錯誤，這將使
/// 此函式 panic。
fn print_to<T>(args: fmt::Arguments<'_>, global_s: fn() -> T, label: &str)
where
    T: Write,
{
    if print_to_buffer_if_capture_used(args) {
        // Successfully wrote to capture buffer.
        return;
    }

    if let Err(e) = global_s().write_fmt(args) {
        panic!("failed printing to {label}: {e}");
    }
}

fn print_to_buffer_if_capture_used(args: fmt::Arguments<'_>) -> bool {
    OUTPUT_CAPTURE_USED.load(Ordering::Relaxed)
        && OUTPUT_CAPTURE.try_with(|s| {
            // Note that we completely remove a local sink to write to in case
            // our printing recursively panics/prints, so the recursive
            // panic/print goes to the global sink instead of our local sink.
            s.take().map(|w| {
                let _ = w.lock().unwrap_or_else(|e| e.into_inner()).write_fmt(args);
                s.set(Some(w));
            })
        }) == Ok(Some(()))
}

/// 由 Result 的 Termination impl 使用，在 `main` 或測試回傳後列印錯誤。
/// 應避免 panic，儘管如果 args 內的某個 Display impl 決定這樣做，我們也無能為力。
pub(crate) fn attempt_print_to_stderr(args: fmt::Arguments<'_>) {
    if print_to_buffer_if_capture_used(args) {
        return;
    }

    // Ignore error if the write fails, for example because stderr is already
    // closed. There is not much point panicking at this point.
    let _ = stderr().write_fmt(args);
}

/// 用於判斷描述符/控制代碼是否指向終端機/tty 的 trait。
#[stable(feature = "is_terminal", since = "1.70.0")]
pub trait IsTerminal: crate::sealed::Sealed {
    /// 若描述符/控制代碼指向終端機/tty，則回傳 `true`。
    ///
    /// 在 Rust 尚不知道如何偵測終端機的平台上，這將回傳
    /// `false`。若發生意外錯誤（例如傳入了無效的檔案描述符），也將回傳 `false`。
    ///
    /// # 平台特定行為
    ///
    /// 在 Windows 上，除了偵測主控台外，目前還使用一些啟發式方法
    /// 根據裝置名稱偵測較舊的 msys/cygwin/mingw 偽終端機：名稱以
    /// `msys-` 或 `cygwin-` 開頭且以 `-pty` 結尾的裝置將被視為終端機。
    /// 請注意，這[可能在未來發生變化][changes]。
    ///
    /// # 範例
    ///
    /// 以下是一個實作了 `IsTerminal` 的型別範例，即 [`Stdin`]：
    ///
    /// ```no_run
    /// use std::io::{self, IsTerminal, Write};
    ///
    /// fn main() -> io::Result<()> {
    ///     let stdin = io::stdin();
    ///
    ///     // Indicate that the user is prompted for input, if this is a terminal.
    ///     if stdin.is_terminal() {
    ///         print!("> ");
    ///         io::stdout().flush()?;
    ///     }
    ///
    ///     let mut name = String::new();
    ///     let _ = stdin.read_line(&mut name)?;
    ///
    ///     println!("Hello {}", name.trim_end());
    ///
    ///     Ok(())
    /// }
    /// ```
    ///
    /// 此範例可以用兩種方式執行：
    ///
    /// - 若您透過管線將一些文字傳入，例如 `echo "foo" | path/to/executable`，
    ///   它將列印：`Hello foo`。
    /// - 若您改為直接執行 `path/to/executable` 以互動方式執行範例，它將
    ///   提示輸入。
    ///
    /// [changes]: io#platform-specific-behavior
    /// [`Stdin`]: crate::io::Stdin
    #[doc(alias = "isatty")]
    #[stable(feature = "is_terminal", since = "1.70.0")]
    fn is_terminal(&self) -> bool;
}

macro_rules! impl_is_terminal {
    ($($t:ty),*$(,)?) => {$(
        #[unstable(feature = "sealed", issue = "none")]
        impl crate::sealed::Sealed for $t {}

        #[stable(feature = "is_terminal", since = "1.70.0")]
        impl IsTerminal for $t {
            #[inline]
            fn is_terminal(&self) -> bool {
                crate::sys::io::is_terminal(self)
            }
        }
    )*}
}

impl_is_terminal!(File, Stdin, StdinLock<'_>, Stdout, StdoutLock<'_>, Stderr, StderrLock<'_>);

#[unstable(
    feature = "print_internals",
    reason = "implementation detail which may disappear or be replaced at any time",
    issue = "none"
)]
#[doc(hidden)]
#[cfg(not(test))]
pub fn _print(args: fmt::Arguments<'_>) {
    print_to(args, stdout, "stdout");
}

#[unstable(
    feature = "print_internals",
    reason = "implementation detail which may disappear or be replaced at any time",
    issue = "none"
)]
#[doc(hidden)]
#[cfg(not(test))]
pub fn _eprint(args: fmt::Arguments<'_>) {
    print_to(args, stderr, "stderr");
}

#[cfg(test)]
pub use realstd::io::{_eprint, _print};
