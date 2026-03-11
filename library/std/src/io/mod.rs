//! 核心 I/O 功能的 trait、輔助工具與型別定義。
//!
//! `std::io` 模組包含許多在進行輸入輸出時常用的項目。本模組最核心的部分是
//! [`Read`] 和 [`Write`] 這兩個 trait，它們提供了
//! 讀取和寫入輸入輸出的最通用介面。
//!
//! ## Read 和 Write
//!
//! 由於它們是 trait，[`Read`] 和 [`Write`] 被許多其他型別所實作，
//! 你也可以為自己的型別實作它們。因此，
//! 你會在本模組的文件中看到幾種不同型別的 I/O：[`File`]、[`TcpStream`]，
//! 有時甚至是 [`Vec<T>`]。例如，[`Read`] 加入了 [`read`][`Read::read`] 方法，
//! 我們可以在 [`File`] 上使用它：
//!
//! ```no_run
//! use std::io;
//! use std::io::prelude::*;
//! use std::fs::File;
//!
//! fn main() -> io::Result<()> {
//!     let mut f = File::open("foo.txt")?;
//!     let mut buffer = [0; 10];
//!
//!     // read up to 10 bytes
//!     let n = f.read(&mut buffer)?;
//!
//!     println!("The bytes: {:?}", &buffer[..n]);
//!     Ok(())
//! }
//! ```
//!
//! [`Read`] 和 [`Write`] 非常重要，實作這兩個 trait 的型別有個暱稱：
//! 讀取器（reader）和寫入器（writer）。因此你有時會看到「一個 reader」，
//! 而不是「一個實作了 [`Read`] trait 的型別」。簡單多了！
//!
//! ## Seek 和 BufRead
//!
//! 除此之外，還有兩個重要的 trait：[`Seek`]
//! 和 [`BufRead`]。這兩者都建立在讀取器之上，用來控制
//! 讀取的方式。[`Seek`] 讓你控制下一個位元組從哪裡讀取：
//!
//! ```no_run
//! use std::io;
//! use std::io::prelude::*;
//! use std::io::SeekFrom;
//! use std::fs::File;
//!
//! fn main() -> io::Result<()> {
//!     let mut f = File::open("foo.txt")?;
//!     let mut buffer = [0; 10];
//!
//!     // skip to the last 10 bytes of the file
//!     f.seek(SeekFrom::End(-10))?;
//!
//!     // read up to 10 bytes
//!     let n = f.read(&mut buffer)?;
//!
//!     println!("The bytes: {:?}", &buffer[..n]);
//!     Ok(())
//! }
//! ```
//!
//! [`BufRead`] 使用內部緩衝區來提供許多其他讀取方式，但
//! 在展示它之前，我們需要先討論緩衝區的概念。繼續閱讀！
//!
//! ## BufReader 和 BufWriter
//!
//! 以位元組為基礎的介面使用起來不便且可能效率低下，因為我們幾乎需要
//! 不斷地呼叫作業系統。為了解決這個問題，
//! `std::io` 提供了兩個結構體：[`BufReader`] 和 [`BufWriter`]，
//! 用來包裝讀取器和寫入器。這個包裝器使用緩衝區，減少了
//! 系統呼叫次數，並提供更好用的方法來精確存取你想要的資料。
//!
//! 例如，[`BufReader`] 與 [`BufRead`] trait 配合，為任何讀取器加入額外的方法：
//!
//! ```no_run
//! use std::io;
//! use std::io::prelude::*;
//! use std::io::BufReader;
//! use std::fs::File;
//!
//! fn main() -> io::Result<()> {
//!     let f = File::open("foo.txt")?;
//!     let mut reader = BufReader::new(f);
//!     let mut buffer = String::new();
//!
//!     // read a line into buffer
//!     reader.read_line(&mut buffer)?;
//!
//!     println!("{buffer}");
//!     Ok(())
//! }
//! ```
//!
//! [`BufWriter`] 不會加入任何新的寫入方式；它只是緩衝每一次對
//! [`write`][`Write::write`] 的呼叫：
//!
//! ```no_run
//! use std::io;
//! use std::io::prelude::*;
//! use std::io::BufWriter;
//! use std::fs::File;
//!
//! fn main() -> io::Result<()> {
//!     let f = File::create("foo.txt")?;
//!     {
//!         let mut writer = BufWriter::new(f);
//!
//!         // write a byte to the buffer
//!         writer.write(&[42])?;
//!
//!     } // the buffer is flushed once writer goes out of scope
//!
//!     Ok(())
//! }
//! ```
//!
//! ## 標準輸入和輸出
//!
//! 最常見的輸入來源是標準輸入：
//!
//! ```no_run
//! use std::io;
//!
//! fn main() -> io::Result<()> {
//!     let mut input = String::new();
//!
//!     io::stdin().read_line(&mut input)?;
//!
//!     println!("You typed: {}", input.trim());
//!     Ok(())
//! }
//! ```
//!
//! 注意，在不回傳 [`Result<T, E>`][`Result`] 的函式中無法使用 [`?` 運算子][`?` operator]。
//! 你可以改為對回傳值呼叫 [`.unwrap()`] 或使用 `match` 來處理可能的錯誤：
//!
//! ```no_run
//! use std::io;
//!
//! let mut input = String::new();
//!
//! io::stdin().read_line(&mut input).unwrap();
//! ```
//!
//! 最常見的輸出目標是標準輸出：
//!
//! ```no_run
//! use std::io;
//! use std::io::prelude::*;
//!
//! fn main() -> io::Result<()> {
//!     io::stdout().write(&[42])?;
//!     Ok(())
//! }
//! ```
//!
//! 當然，直接使用 [`io::stdout`] 沒有像 [`println!`] 那樣常見。
//!
//! ## 疊代器型別
//!
//! `std::io` 提供的大量結構體是用於各種
//! I/O 疊代方式的。例如，[`Lines`] 用於按行分割：
//!
//! ```no_run
//! use std::io;
//! use std::io::prelude::*;
//! use std::io::BufReader;
//! use std::fs::File;
//!
//! fn main() -> io::Result<()> {
//!     let f = File::open("foo.txt")?;
//!     let reader = BufReader::new(f);
//!
//!     for line in reader.lines() {
//!         println!("{}", line?);
//!     }
//!     Ok(())
//! }
//! ```
//!
//! ## 函式
//!
//! 有許多[函式][functions-list]提供對各種功能的存取。
//! 例如，我們可以使用其中三個函式將所有內容從標準輸入複製到標準輸出：
//!
//! ```no_run
//! use std::io;
//!
//! fn main() -> io::Result<()> {
//!     io::copy(&mut io::stdin(), &mut io::stdout())?;
//!     Ok(())
//! }
//! ```
//!
//! [functions-list]: #functions-1
//!
//! ## io::Result
//!
//! 最後但同樣重要的是 [`io::Result`]。這個型別被用作
//! 許多可能造成錯誤的 `std::io` 函式的回傳型別，
//! 你自己的函式也可以回傳它。本模組中的許多範例都使用 [`?` 運算子][`?` operator]：
//!
//! ```
//! use std::io;
//!
//! fn read_input() -> io::Result<()> {
//!     let mut input = String::new();
//!
//!     io::stdin().read_line(&mut input)?;
//!
//!     println!("You typed: {}", input.trim());
//!
//!     Ok(())
//! }
//! ```
//!
//! `read_input()` 的回傳型別 [`io::Result<()>`][`io::Result`] 是
//! 一種非常常見的型別，用於那些沒有「真正」回傳值但希望在發生錯誤時
//! 能夠回傳錯誤的函式。在這個情況下，這個函式的唯一目的
//! 是讀取一行並印出它，所以我們使用 `()`。
//!
//! ## 平台特定行為
//!
//! 標準函式庫中的許多 I/O 函式都有文件說明它們委派給哪些
//! 函式庫或系統呼叫。這樣做是為了幫助
//! 應用程式了解底層發生了什麼，以及調查
//! 任何可能不明確的語意。但請注意，這只是提供資訊，並非具有約束力的
//! 合約。這些函式中許多函式的實作可能會隨時間
//! 改變，可能會呼叫更少或更多的系統呼叫/函式庫函式。
//!
//! ## I/O 安全性
//!
//! Rust 遵循與記憶體安全性紀律相當的 I/O 安全性紀律。這
//! 意味著檔案描述符可以被*獨佔擁有*。（在此，「檔案描述符」是指
//! 在各種作業系統中存在的類似概念，即使它們可能
//! 使用不同的名稱，例如「handle」。）獨佔擁有的檔案描述符是指
//! 其他程式碼不允許以任何方式存取它，但擁有者可以隨時存取甚至關閉
//! 它。擁有自己的檔案描述符的型別通常應該在其 `drop`
//! 函式中關閉它。像 [`File`] 這樣的型別就擁有自己的檔案描述符。同樣地，
//! 檔案描述符可以被*借用*，授予對此檔案描述符執行操作的臨時權利。
//! 這表示在借用的生命週期內，該檔案描述符不會被關閉，但
//! 這*並不*意味著有任何關閉此檔案描述符的權利，因為它很可能被
//! 其他人所擁有。
//!
//! Rust 標準函式庫中平台特定的部分公開了反映這些
//! 概念的型別，請參閱 [`os::unix`] 和 [`os::windows`]。
//!
//! 為了維護 I/O 安全性，關鍵是沒有程式碼對其不擁有或
//! 未借用的檔案描述符進行操作，也沒有程式碼關閉其不擁有的檔案描述符。換句話說，
//! 一個接受普通整數、將其視為檔案描述符並對其進行操作的安全函式是*不健全的*。
//!
//! 不維護 I/O 安全性，在沒有擁有權證明的情況下對檔案描述符進行操作，可能導致
//! 依賴其檔案描述符擁有權的程式碼出現錯誤行為，甚至未定義行為：
//! 一個已關閉的檔案描述符可能被重新配置，因此該檔案
//! 描述符的原始擁有者現在正在操作錯誤的檔案。某些程式碼甚至可能依賴於
//! 完全封裝其檔案描述符，不允許程式的任何其他部分對其執行操作。
//!
//! 注意，對檔案描述符的獨佔擁有*並不*意味著對
//! 檔案描述符所參照的底層核心物件（在某些作業系統上也稱為「open file description」）
//! 的獨佔擁有。檔案描述符基本上像 [`Arc`] 一樣工作：當你收到一個擁有的
//! 檔案描述符時，你無法知道是否有其他檔案描述符參照了
//! 相同的核心物件。然而，當你建立一個新的核心物件時，你知道你持有
//! 對它的唯一參照。只需小心不要借給任何人，因為他們可以獲得一個
//! 複製品，然後你就無法再知道參照計數是多少！在這個意義上，[`OwnedFd`] 就
//! 像 `Arc`，而 [`BorrowedFd<'a>`] 就像 `&'a Arc`（Windows 型別也類似）。特別是，
//! 給定一個 `BorrowedFd<'a>`，你不允許關閉該檔案描述符——就像
//! 給定一個 `&'a Arc`，你不允許遞減參照計數並
//! 可能釋放底層物件一樣。標準函式庫中沒有相當於 `Box` 的檔案描述符
//! （那將是一種保證參照計數為 `1` 的型別），
//! 然而，一個 crate 有可能定義具有這些語意的型別。
//!
//! [`File`]: crate::fs::File
//! [`TcpStream`]: crate::net::TcpStream
//! [`io::stdout`]: stdout
//! [`io::Result`]: self::Result
//! [`?` operator]: ../../book/appendix-02-operators.html
//! [`Result`]: crate::result::Result
//! [`.unwrap()`]: crate::result::Result::unwrap
//! [`os::unix`]: ../os/unix/io/index.html
//! [`os::windows`]: ../os/windows/io/index.html
//! [`OwnedFd`]: ../os/fd/struct.OwnedFd.html
//! [`BorrowedFd<'a>`]: ../os/fd/struct.BorrowedFd.html
//! [`Arc`]: crate::sync::Arc

#![stable(feature = "rust1", since = "1.0.0")]

#[cfg(test)]
mod tests;

#[unstable(feature = "read_buf", issue = "78485")]
pub use core::io::{BorrowedBuf, BorrowedCursor};
use core::slice::memchr;

#[stable(feature = "bufwriter_into_parts", since = "1.56.0")]
pub use self::buffered::WriterPanicked;
#[unstable(feature = "raw_os_error_ty", issue = "107792")]
pub use self::error::RawOsError;
#[doc(hidden)]
#[unstable(feature = "io_const_error_internals", issue = "none")]
pub use self::error::SimpleMessage;
#[unstable(feature = "io_const_error", issue = "133448")]
pub use self::error::const_error;
#[stable(feature = "anonymous_pipe", since = "1.87.0")]
pub use self::pipe::{PipeReader, PipeWriter, pipe};
#[stable(feature = "is_terminal", since = "1.70.0")]
pub use self::stdio::IsTerminal;
pub(crate) use self::stdio::attempt_print_to_stderr;
#[unstable(feature = "print_internals", issue = "none")]
#[doc(hidden)]
pub use self::stdio::{_eprint, _print};
#[unstable(feature = "internal_output_capture", issue = "none")]
#[doc(no_inline, hidden)]
pub use self::stdio::{set_output_capture, try_set_output_capture};
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::{
    buffered::{BufReader, BufWriter, IntoInnerError, LineWriter},
    copy::copy,
    cursor::Cursor,
    error::{Error, ErrorKind, Result},
    stdio::{Stderr, StderrLock, Stdin, StdinLock, Stdout, StdoutLock, stderr, stdin, stdout},
    util::{Empty, Repeat, Sink, empty, repeat, sink},
};
use crate::mem::{MaybeUninit, take};
use crate::ops::{Deref, DerefMut};
use crate::{cmp, fmt, slice, str, sys};

mod buffered;
pub(crate) mod copy;
mod cursor;
mod error;
mod impls;
mod pipe;
pub mod prelude;
mod stdio;
mod util;

const DEFAULT_BUF_SIZE: usize = crate::sys::io::DEFAULT_BUF_SIZE;

pub(crate) use stdio::cleanup;

struct Guard<'a> {
    buf: &'a mut Vec<u8>,
    len: usize,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        unsafe {
            self.buf.set_len(self.len);
        }
    }
}

// Several `read_to_string` and `read_line` methods in the standard library will
// append data into a `String` buffer, but we need to be pretty careful when
// doing this. The implementation will just call `.as_mut_vec()` and then
// delegate to a byte-oriented reading method, but we must ensure that when
// returning we never leave `buf` in a state such that it contains invalid UTF-8
// in its bounds.
//
// To this end, we use an RAII guard (to protect against panics) which updates
// the length of the string when it is dropped. This guard initially truncates
// the string to the prior length and only after we've validated that the
// new contents are valid UTF-8 do we allow it to set a longer length.
//
// The unsafety in this function is twofold:
//
// 1. We're looking at the raw bytes of `buf`, so we take on the burden of UTF-8
//    checks.
// 2. We're passing a raw buffer to the function `f`, and it is expected that
//    the function only *appends* bytes to the buffer. We'll get undefined
//    behavior if existing bytes are overwritten to have non-UTF-8 data.
pub(crate) unsafe fn append_to_string<F>(buf: &mut String, f: F) -> Result<usize>
where
    F: FnOnce(&mut Vec<u8>) -> Result<usize>,
{
    let mut g = Guard { len: buf.len(), buf: unsafe { buf.as_mut_vec() } };
    let ret = f(g.buf);

    // SAFETY: the caller promises to only append data to `buf`
    let appended = unsafe { g.buf.get_unchecked(g.len..) };
    if str::from_utf8(appended).is_err() {
        ret.and_then(|_| Err(Error::INVALID_UTF8))
    } else {
        g.len = g.buf.len();
        ret
    }
}

// Here we must serve many masters with conflicting goals:
//
// - avoid allocating unless necessary
// - avoid overallocating if we know the exact size (#89165)
// - avoid passing large buffers to readers that always initialize the free capacity if they perform short reads (#23815, #23820)
// - pass large buffers to readers that do not initialize the spare capacity. this can amortize per-call overheads
// - and finally pass not-too-small and not-too-large buffers to Windows read APIs because they manage to suffer from both problems
//   at the same time, i.e. small reads suffer from syscall overhead, all reads incur costs proportional to buffer size (#110650)
//
pub(crate) fn default_read_to_end<R: Read + ?Sized>(
    r: &mut R,
    buf: &mut Vec<u8>,
    size_hint: Option<usize>,
) -> Result<usize> {
    let start_len = buf.len();
    let start_cap = buf.capacity();
    // Optionally limit the maximum bytes read on each iteration.
    // This adds an arbitrary fiddle factor to allow for more data than we expect.
    let mut max_read_size = size_hint
        .and_then(|s| s.checked_add(1024)?.checked_next_multiple_of(DEFAULT_BUF_SIZE))
        .unwrap_or(DEFAULT_BUF_SIZE);

    let mut initialized = 0; // Extra initialized bytes from previous loop iteration

    const PROBE_SIZE: usize = 32;

    fn small_probe_read<R: Read + ?Sized>(r: &mut R, buf: &mut Vec<u8>) -> Result<usize> {
        let mut probe = [0u8; PROBE_SIZE];

        loop {
            match r.read(&mut probe) {
                Ok(n) => {
                    // there is no way to recover from allocation failure here
                    // because the data has already been read.
                    buf.extend_from_slice(&probe[..n]);
                    return Ok(n);
                }
                Err(ref e) if e.is_interrupted() => continue,
                Err(e) => return Err(e),
            }
        }
    }

    // avoid inflating empty/small vecs before we have determined that there's anything to read
    if (size_hint.is_none() || size_hint == Some(0)) && buf.capacity() - buf.len() < PROBE_SIZE {
        let read = small_probe_read(r, buf)?;

        if read == 0 {
            return Ok(0);
        }
    }

    let mut consecutive_short_reads = 0;

    loop {
        if buf.len() == buf.capacity() && buf.capacity() == start_cap {
            // The buffer might be an exact fit. Let's read into a probe buffer
            // and see if it returns `Ok(0)`. If so, we've avoided an
            // unnecessary doubling of the capacity. But if not, append the
            // probe buffer to the primary buffer and let its capacity grow.
            let read = small_probe_read(r, buf)?;

            if read == 0 {
                return Ok(buf.len() - start_len);
            }
        }

        if buf.len() == buf.capacity() {
            // buf is full, need more space
            buf.try_reserve(PROBE_SIZE)?;
        }

        let mut spare = buf.spare_capacity_mut();
        let buf_len = cmp::min(spare.len(), max_read_size);
        spare = &mut spare[..buf_len];
        let mut read_buf: BorrowedBuf<'_> = spare.into();

        // SAFETY: These bytes were initialized but not filled in the previous loop
        unsafe {
            read_buf.set_init(initialized);
        }

        let mut cursor = read_buf.unfilled();
        let result = loop {
            match r.read_buf(cursor.reborrow()) {
                Err(e) if e.is_interrupted() => continue,
                // Do not stop now in case of error: we might have received both data
                // and an error
                res => break res,
            }
        };

        let unfilled_but_initialized = cursor.init_mut().len();
        let bytes_read = cursor.written();
        let was_fully_initialized = read_buf.init_len() == buf_len;

        // SAFETY: BorrowedBuf's invariants mean this much memory is initialized.
        unsafe {
            let new_len = bytes_read + buf.len();
            buf.set_len(new_len);
        }

        // Now that all data is pushed to the vector, we can fail without data loss
        result?;

        if bytes_read == 0 {
            return Ok(buf.len() - start_len);
        }

        if bytes_read < buf_len {
            consecutive_short_reads += 1;
        } else {
            consecutive_short_reads = 0;
        }

        // store how much was initialized but not filled
        initialized = unfilled_but_initialized;

        // Use heuristics to determine the max read size if no initial size hint was provided
        if size_hint.is_none() {
            // The reader is returning short reads but it doesn't call ensure_init().
            // In that case we no longer need to restrict read sizes to avoid
            // initialization costs.
            // When reading from disk we usually don't get any short reads except at EOF.
            // So we wait for at least 2 short reads before uncapping the read buffer;
            // this helps with the Windows issue.
            if !was_fully_initialized && consecutive_short_reads > 1 {
                max_read_size = usize::MAX;
            }

            // we have passed a larger buffer than previously and the
            // reader still hasn't returned a short read
            if buf_len >= max_read_size && bytes_read == buf_len {
                max_read_size = max_read_size.saturating_mul(2);
            }
        }
    }
}

pub(crate) fn default_read_to_string<R: Read + ?Sized>(
    r: &mut R,
    buf: &mut String,
    size_hint: Option<usize>,
) -> Result<usize> {
    // Note that we do *not* call `r.read_to_end()` here. We are passing
    // `&mut Vec<u8>` (the raw contents of `buf`) into the `read_to_end`
    // method to fill it up. An arbitrary implementation could overwrite the
    // entire contents of the vector, not just append to it (which is what
    // we are expecting).
    //
    // To prevent extraneously checking the UTF-8-ness of the entire buffer
    // we pass it to our hardcoded `default_read_to_end` implementation which
    // we know is guaranteed to only read data into the end of the buffer.
    unsafe { append_to_string(buf, |b| default_read_to_end(r, b, size_hint)) }
}

pub(crate) fn default_read_vectored<F>(read: F, bufs: &mut [IoSliceMut<'_>]) -> Result<usize>
where
    F: FnOnce(&mut [u8]) -> Result<usize>,
{
    let buf = bufs.iter_mut().find(|b| !b.is_empty()).map_or(&mut [][..], |b| &mut **b);
    read(buf)
}

pub(crate) fn default_write_vectored<F>(write: F, bufs: &[IoSlice<'_>]) -> Result<usize>
where
    F: FnOnce(&[u8]) -> Result<usize>,
{
    let buf = bufs.iter().find(|b| !b.is_empty()).map_or(&[][..], |b| &**b);
    write(buf)
}

pub(crate) fn default_read_exact<R: Read + ?Sized>(this: &mut R, mut buf: &mut [u8]) -> Result<()> {
    while !buf.is_empty() {
        match this.read(buf) {
            Ok(0) => break,
            Ok(n) => {
                buf = &mut buf[n..];
            }
            Err(ref e) if e.is_interrupted() => {}
            Err(e) => return Err(e),
        }
    }
    if !buf.is_empty() { Err(Error::READ_EXACT_EOF) } else { Ok(()) }
}

pub(crate) fn default_read_buf<F>(read: F, mut cursor: BorrowedCursor<'_>) -> Result<()>
where
    F: FnOnce(&mut [u8]) -> Result<usize>,
{
    let n = read(cursor.ensure_init().init_mut())?;
    cursor.advance(n);
    Ok(())
}

pub(crate) fn default_read_buf_exact<R: Read + ?Sized>(
    this: &mut R,
    mut cursor: BorrowedCursor<'_>,
) -> Result<()> {
    while cursor.capacity() > 0 {
        let prev_written = cursor.written();
        match this.read_buf(cursor.reborrow()) {
            Ok(()) => {}
            Err(e) if e.is_interrupted() => continue,
            Err(e) => return Err(e),
        }

        if cursor.written() == prev_written {
            return Err(Error::READ_EXACT_EOF);
        }
    }

    Ok(())
}

pub(crate) fn default_write_fmt<W: Write + ?Sized>(
    this: &mut W,
    args: fmt::Arguments<'_>,
) -> Result<()> {
    // Create a shim which translates a `Write` to a `fmt::Write` and saves off
    // I/O errors, instead of discarding them.
    struct Adapter<'a, T: ?Sized + 'a> {
        inner: &'a mut T,
        error: Result<()>,
    }

    impl<T: Write + ?Sized> fmt::Write for Adapter<'_, T> {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            match self.inner.write_all(s.as_bytes()) {
                Ok(()) => Ok(()),
                Err(e) => {
                    self.error = Err(e);
                    Err(fmt::Error)
                }
            }
        }
    }

    let mut output = Adapter { inner: this, error: Ok(()) };
    match fmt::write(&mut output, args) {
        Ok(()) => Ok(()),
        Err(..) => {
            // Check whether the error came from the underlying `Write`.
            if output.error.is_err() {
                output.error
            } else {
                // This shouldn't happen: the underlying stream did not error,
                // but somehow the formatter still errored?
                panic!(
                    "a formatting trait implementation returned an error when the underlying stream did not"
                );
            }
        }
    }
}

/// `Read` trait 允許從來源讀取位元組。
///
/// 實作 `Read` trait 的型別稱為「讀取器（reader）」。
///
/// 讀取器由一個必要方法 [`read()`] 定義。每次呼叫 [`read()`]
/// 都會嘗試從此來源將位元組拉取到提供的緩衝區中。
/// 許多其他方法都是根據 [`read()`] 來實作的，使
/// 實作者只需實作單一方法就能有多種讀取位元組的方式。
///
/// 讀取器被設計為可以彼此組合。[`std::io`] 中的許多實作者
/// 都接受並提供實作了 `Read` trait 的型別。
///
/// 請注意，每次呼叫 [`read()`] 都可能涉及系統呼叫，因此
/// 使用實作了 [`BufRead`] 的型別，例如 [`BufReader`]，將更有效率。
///
/// 對讀取器的重複呼叫使用相同的游標，例如
/// 對 [`File`] 呼叫兩次 `read_to_end` 只會回傳一次檔案
/// 內容。在這種情況下，建議先呼叫 `rewind()`。
///
/// # 範例
///
/// [`File`] 實作了 `Read`：
///
/// ```no_run
/// use std::io;
/// use std::io::prelude::*;
/// use std::fs::File;
///
/// fn main() -> io::Result<()> {
///     let mut f = File::open("foo.txt")?;
///     let mut buffer = [0; 10];
///
///     // read up to 10 bytes
///     f.read(&mut buffer)?;
///
///     let mut buffer = Vec::new();
///     // read the whole file
///     f.read_to_end(&mut buffer)?;
///
///     // read into a String, so that you don't need to do the conversion.
///     let mut buffer = String::new();
///     f.read_to_string(&mut buffer)?;
///
///     // and more! See the other methods for more details.
///     Ok(())
/// }
/// ```
///
/// 從 [`&str`] 讀取，因為 [`&[u8]`][prim@slice] 實作了 `Read`：
///
/// ```no_run
/// # use std::io;
/// use std::io::prelude::*;
///
/// fn main() -> io::Result<()> {
///     let mut b = "This string will be read".as_bytes();
///     let mut buffer = [0; 10];
///
///     // read up to 10 bytes
///     b.read(&mut buffer)?;
///
///     // etc... it works exactly as a File does!
///     Ok(())
/// }
/// ```
///
/// [`read()`]: Read::read
/// [`&str`]: prim@str
/// [`std::io`]: self
/// [`File`]: crate::fs::File
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(notable_trait)]
#[cfg_attr(not(test), rustc_diagnostic_item = "IoRead")]
pub trait Read {
    /// 從此來源將一些位元組拉取到指定的緩衝區中，回傳
    /// 讀取了多少位元組。
    ///
    /// 此函式不保證是否會阻塞等待資料，但如果一個物件需要阻塞以進行讀取而無法阻塞，
    /// 它通常會透過 [`Err`] 回傳值來表示這一點。
    ///
    /// 如果此方法的回傳值是 [`Ok(n)`]，那麼實作必須
    /// 保證 `0 <= n <= buf.len()`。非零的 `n` 值表示
    /// 緩衝區 `buf` 已被填入此來源的 `n` 位元組資料。如果 `n` 為 `0`，
    /// 則可能表示以下兩種情況之一：
    ///
    /// 1. 此讀取器已到達「檔案結尾」，很可能不再
    ///    能夠產生位元組。請注意，這並不意味著該
    ///    讀取器*永遠*不能再產生位元組。舉個例子，
    ///    在 Linux 上，此方法對 [`TcpStream`] 會呼叫 `recv` 系統呼叫，
    ///    回傳零表示連接已正常關閉。而
    ///    對於 [`File`]，雖然可能到達檔案結尾並得到零作為結果，
    ///    但如果更多資料被附加到檔案，未來對 `read` 的呼叫將回傳
    ///    更多資料。
    /// 2. 指定的緩衝區長度為 0 位元組。
    ///
    /// 如果回傳值 `n` 小於緩衝區大小，這不是錯誤，
    /// 即使讀取器尚未到達串流末尾。
    /// 這可能發生，例如因為目前實際可用的位元組較少
    ///（例如接近檔案結尾），或者因為 read() 被訊號中斷。
    ///
    /// 由於這個 trait 是安全可實作的，在 unsafe 程式碼中的呼叫者不能依賴
    /// `n <= buf.len()` 來保證安全性。
    /// 在使用 `unsafe` 函式存取讀取到的位元組時需要格外小心。
    /// 呼叫者必須確保即使 `n > buf.len()`，也不會發生未經檢查的越界存取。
    ///
    /// 此方法的*實作*在呼叫此函式時，不能對 `buf` 的內容做任何假設。
    /// 建議實作只向 `buf` 寫入資料，而不是讀取其內容。
    ///
    /// 然而，相應地，unsafe 程式碼中此方法的*呼叫者*不能假設
    /// 實作如何使用 `buf` 的任何保證。這個 trait 是安全可實作的，
    /// 因此應該向緩衝區寫入的程式碼也可能從中讀取。
    /// 你有責任確保在呼叫 `read` 之前 `buf` 已被初始化。
    /// 使用未初始化的 `buf`（例如透過 [`MaybeUninit<T>`] 獲得的）呼叫 `read` 是不安全的，
    /// 並可能導致未定義行為。
    ///
    /// [`MaybeUninit<T>`]: crate::mem::MaybeUninit
    ///
    /// # 錯誤
    ///
    /// 如果此函式遭遇任何形式的 I/O 或其他錯誤，將會回傳一個錯誤
    /// 變體。如果回傳了錯誤，則必須保證沒有位元組被讀取。
    ///
    /// [`ErrorKind::Interrupted`] 種類的錯誤是非致命的，如果沒有其他事情要做，
    /// 應該重試讀取操作。
    ///
    /// # 範例
    ///
    /// [`File`] 實作了 `Read`：
    ///
    /// [`Ok(n)`]: Ok
    /// [`File`]: crate::fs::File
    /// [`TcpStream`]: crate::net::TcpStream
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///     let mut buffer = [0; 10];
    ///
    ///     // read up to 10 bytes
    ///     let n = f.read(&mut buffer[..])?;
    ///
    ///     println!("The bytes: {:?}", &buffer[..n]);
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn read(&mut self, buf: &mut [u8]) -> Result<usize>;

    /// 與 `read` 類似，但它讀取到一個緩衝區切片中。
    ///
    /// 資料依序複製以填滿每個緩衝區，最後一個被寫入的緩衝區
    /// 可能只被部分填滿。此方法的行為必須等同於
    /// 以串接後的緩衝區單次呼叫 `read`。
    ///
    /// 預設實作使用提供的第一個非空緩衝區呼叫 `read`，
    /// 如果沒有非空緩衝區則使用空緩衝區。
    #[stable(feature = "iovec", since = "1.36.0")]
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        default_read_vectored(|b| self.read(b), bufs)
    }

    /// 判斷此 `Read`er 是否有高效的 `read_vectored` 實作。
    ///
    /// 如果一個 `Read`er 沒有覆寫預設的 `read_vectored`
    /// 實作，使用它的程式碼可能希望完全避免使用該方法，
    /// 並將寫入合併到單一緩衝區以獲得更高效能。
    ///
    /// 預設實作回傳 `false`。
    #[unstable(feature = "can_vector", issue = "69941")]
    fn is_read_vectored(&self) -> bool {
        false
    }

    /// 讀取此來源中直到 EOF 的所有位元組，並將它們放入 `buf`。
    ///
    /// 從此來源讀取的所有位元組都將附加到指定的緩衝區
    /// `buf`。此函式將持續呼叫 [`read()`] 以將更多資料附加到
    /// `buf`，直到 [`read()`] 回傳 [`Ok(0)`] 或非
    /// [`ErrorKind::Interrupted`] 種類的錯誤為止。
    ///
    /// 如果成功，此函式將回傳讀取的位元組總數。
    ///
    /// # 錯誤
    ///
    /// 如果此函式遭遇 [`ErrorKind::Interrupted`] 種類的錯誤，
    /// 則忽略該錯誤並繼續操作。
    ///
    /// 如果遭遇任何其他讀取錯誤，此函式立即回傳。
    /// 任何已讀取的位元組都將附加到 `buf`。
    ///
    /// # 範例
    ///
    /// [`File`] 實作了 `Read`：
    ///
    /// [`read()`]: Read::read
    /// [`Ok(0)`]: Ok
    /// [`File`]: crate::fs::File
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///     let mut buffer = Vec::new();
    ///
    ///     // read the whole file
    ///     f.read_to_end(&mut buffer)?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// （另請參閱 [`std::fs::read`] 便利函式，用於從檔案讀取。）
    ///
    /// [`std::fs::read`]: crate::fs::read
    ///
    /// ## 實作 `read_to_end`
    ///
    /// 在實作 `io::Read` trait 時，建議使用 [`Vec::try_reserve`] 來配置
    /// 記憶體。然而，並非所有實作都保證這種行為，`read_to_end` 可能無法
    /// 優雅地處理記憶體不足的情況。
    ///
    /// ```no_run
    /// # use std::io::{self, BufRead};
    /// # struct Example { example_datasource: io::Empty } impl Example {
    /// # fn get_some_data_for_the_example(&self) -> &'static [u8] { &[] }
    /// fn read_to_end(&mut self, dest_vec: &mut Vec<u8>) -> io::Result<usize> {
    ///     let initial_vec_len = dest_vec.len();
    ///     loop {
    ///         let src_buf = self.example_datasource.fill_buf()?;
    ///         if src_buf.is_empty() {
    ///             break;
    ///         }
    ///         dest_vec.try_reserve(src_buf.len())?;
    ///         dest_vec.extend_from_slice(src_buf);
    ///
    ///         // Any irreversible side effects should happen after `try_reserve` succeeds,
    ///         // to avoid losing data on allocation error.
    ///         let read = src_buf.len();
    ///         self.example_datasource.consume(read);
    ///     }
    ///     Ok(dest_vec.len() - initial_vec_len)
    /// }
    /// # }
    /// ```
    ///
    /// # 使用說明
    ///
    /// `read_to_end` 嘗試讀取來源直到 EOF，但許多來源是不會發送 EOF 的連續串流。
    /// 在這些情況下，`read_to_end` 會無限期阻塞。標準輸入
    /// 就是這樣一個串流，如果是管道傳輸則可能是有限的，但通常是連續的。例如，
    /// `cat file | my-rust-program` 在 cat 關閉時會正確以 `EOF` 終止。
    /// 讀取使用者輸入或執行無限期保持開啟的程式永遠不會以
    /// `EOF` 終止串流（例如 `yes | my-rust-program`）。
    ///
    /// 使用 [`BufReader`] 的 `.lines()` 或使用 [`read`] 可以提供更好的解決方案
    ///
    ///[`read`]: Read::read
    ///
    /// [`Vec::try_reserve`]: crate::vec::Vec::try_reserve
    #[stable(feature = "rust1", since = "1.0.0")]
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        default_read_to_end(self, buf, None)
    }

    /// 讀取此來源中直到 EOF 的所有位元組，並將它們附加到 `buf`。
    ///
    /// 如果成功，此函式回傳讀取並附加到 `buf` 的位元組數。
    ///
    /// # 錯誤
    ///
    /// 如果此串流中的資料*不是*有效的 UTF-8，則回傳錯誤且 `buf` 保持不變。
    ///
    /// 其他錯誤語意請參閱 [`read_to_end`]。
    ///
    /// [`read_to_end`]: Read::read_to_end
    ///
    /// # 範例
    ///
    /// [`File`] 實作了 `Read`：
    ///
    /// [`File`]: crate::fs::File
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///     let mut buffer = String::new();
    ///
    ///     f.read_to_string(&mut buffer)?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// （另請參閱 [`std::fs::read_to_string`] 便利函式，用於從檔案讀取。）
    ///
    /// # 使用說明
    ///
    /// `read_to_string` 嘗試讀取來源直到 EOF，但許多來源是不會發送 EOF 的連續串流。
    /// 在這些情況下，`read_to_string` 會無限期阻塞。標準輸入
    /// 就是這樣一個串流，如果是管道傳輸則可能是有限的，但通常是連續的。例如，
    /// `cat file | my-rust-program` 在 cat 關閉時會正確以 `EOF` 終止。
    /// 讀取使用者輸入或執行無限期保持開啟的程式永遠不會以
    /// `EOF` 終止串流（例如 `yes | my-rust-program`）。
    ///
    /// 使用 [`BufReader`] 的 `.lines()` 或使用 [`read`] 可以提供更好的解決方案
    ///
    ///[`read`]: Read::read
    ///
    /// [`std::fs::read_to_string`]: crate::fs::read_to_string
    #[stable(feature = "rust1", since = "1.0.0")]
    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        default_read_to_string(self, buf, None)
    }

    /// 讀取填滿 `buf` 所需的確切位元組數。
    ///
    /// 此函式讀取盡可能多的位元組以完全填滿
    /// 指定的緩衝區 `buf`。
    ///
    /// 此方法的*實作*在呼叫此函式時，不能對 `buf` 的內容做任何假設。
    /// 建議實作只向 `buf` 寫入資料，而不是讀取其內容。
    /// [`read`] 的文件對此主題有更詳細的說明。
    ///
    /// # 錯誤
    ///
    /// 如果此函式遭遇 [`ErrorKind::Interrupted`] 種類的錯誤，
    /// 則忽略該錯誤並繼續操作。
    ///
    /// 如果此函式在完全填滿緩衝區之前遭遇「檔案結尾」，
    /// 它回傳 [`ErrorKind::UnexpectedEof`] 種類的錯誤。
    /// 在這種情況下，`buf` 的內容是未指定的。
    ///
    /// 如果遭遇任何其他讀取錯誤，此函式立即回傳。
    /// 在這種情況下，`buf` 的內容是未指定的。
    ///
    /// 如果此函式回傳錯誤，其已讀取了多少位元組是未指定的，
    /// 但它永遠不會讀取超過完全填滿緩衝區所需的位元組數。
    ///
    /// # 範例
    ///
    /// [`File`] 實作了 `Read`：
    ///
    /// [`read`]: Read::read
    /// [`File`]: crate::fs::File
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///     let mut buffer = [0; 10];
    ///
    ///     // read exactly 10 bytes
    ///     f.read_exact(&mut buffer)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "read_exact", since = "1.6.0")]
    fn read_exact(&mut self, buf: &mut [u8]) -> Result<()> {
        default_read_exact(self, buf)
    }

    /// 從此來源將一些位元組拉取到指定的緩衝區中。
    ///
    /// 這等同於 [`read`](Read::read) 方法，但傳入的是 [`BorrowedCursor`] 而不是 `[u8]`，
    /// 以允許與未初始化的緩衝區一起使用。新資料將附加到 `buf` 的任何現有內容之後。
    ///
    /// 預設實作委派給 `read`。
    ///
    /// 此方法讓同時回傳資料和錯誤成為可能，但不建議這樣做。
    #[unstable(feature = "read_buf", issue = "78485")]
    fn read_buf(&mut self, buf: BorrowedCursor<'_>) -> Result<()> {
        default_read_buf(|b| self.read(b), buf)
    }

    /// 讀取填滿 `cursor` 所需的確切位元組數。
    ///
    /// 這與 [`read_exact`](Read::read_exact) 方法類似，但傳入的是 [`BorrowedCursor`]
    /// 而不是 `[u8]`，以允許與未初始化的緩衝區一起使用。
    ///
    /// # 錯誤
    ///
    /// 如果此函式遭遇 [`ErrorKind::Interrupted`] 種類的錯誤，
    /// 則忽略該錯誤並繼續操作。
    ///
    /// 如果此函式在完全填滿緩衝區之前遭遇「檔案結尾」，
    /// 它回傳 [`ErrorKind::UnexpectedEof`] 種類的錯誤。
    ///
    /// 如果遭遇任何其他讀取錯誤，此函式立即回傳。
    ///
    /// 如果此函式回傳錯誤，所有已讀取的位元組都將附加到 `cursor`。
    #[unstable(feature = "read_buf", issue = "78485")]
    fn read_buf_exact(&mut self, cursor: BorrowedCursor<'_>) -> Result<()> {
        default_read_buf_exact(self, cursor)
    }

    /// 為此 `Read` 實體建立一個「按參照」的介面卡。
    ///
    /// 回傳的介面卡也實作了 `Read`，並且只是借用這個
    /// 當前的讀取器。
    ///
    /// # 範例
    ///
    /// [`File`] 實作了 `Read`：
    ///
    /// [`File`]: crate::fs::File
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::Read;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///     let mut buffer = Vec::new();
    ///     let mut other_buffer = Vec::new();
    ///
    ///     {
    ///         let reference = f.by_ref();
    ///
    ///         // read at most 5 bytes
    ///         reference.take(5).read_to_end(&mut buffer)?;
    ///
    ///     } // drop our &mut reference so we can use f again
    ///
    ///     // original file still usable, read the rest
    ///     f.read_to_end(&mut other_buffer)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn by_ref(&mut self) -> &mut Self
    where
        Self: Sized,
    {
        self
    }

    /// 將此 `Read` 實體轉換為一個遍歷其位元組的 [`Iterator`]。
    ///
    /// 回傳的型別實作了 [`Iterator`]，其中 [`Item`] 是
    /// <code>[Result]<[u8], [io::Error]></code>。
    /// 如果成功讀取了一個位元組，則產生的項目是 [`Ok`]，否則是 [`Err`]。
    /// EOF 對應到此疊代器回傳 [`None`]。
    ///
    /// 預設實作對每個位元組呼叫 `read`，
    /// 對於不在記憶體中的資料（例如 [`File`]）可能非常低效。
    /// 在這種情況下，考慮使用 [`BufReader`]。
    ///
    /// # 範例
    ///
    /// [`File`] 實作了 `Read`：
    ///
    /// [`Item`]: Iterator::Item
    /// [`File`]: crate::fs::File "fs::File"
    /// [Result]: crate::result::Result "Result"
    /// [io::Error]: self::Error "io::Error"
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::io::BufReader;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let f = BufReader::new(File::open("foo.txt")?);
    ///
    ///     for byte in f.bytes() {
    ///         println!("{}", byte?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn bytes(self) -> Bytes<Self>
    where
        Self: Sized,
    {
        Bytes { inner: self }
    }

    /// 建立一個介面卡，將此串流與另一個串流串接。
    ///
    /// 回傳的 `Read` 實體將首先讀取此物件的所有位元組，
    /// 直到遭遇 EOF。之後輸出等同於
    /// `next` 的輸出。
    ///
    /// # 範例
    ///
    /// [`File`] 實作了 `Read`：
    ///
    /// [`File`]: crate::fs::File
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let f1 = File::open("foo.txt")?;
    ///     let f2 = File::open("bar.txt")?;
    ///
    ///     let mut handle = f1.chain(f2);
    ///     let mut buffer = String::new();
    ///
    ///     // read the value into a String. We could use any Read method here,
    ///     // this is just one example.
    ///     handle.read_to_string(&mut buffer)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn chain<R: Read>(self, next: R) -> Chain<Self, R>
    where
        Self: Sized,
    {
        Chain { first: self, second: next, done_first: false }
    }

    /// 建立一個介面卡，最多從中讀取 `limit` 個位元組。
    ///
    /// 此函式回傳一個新的 `Read` 實體，最多讀取
    /// `limit` 個位元組，之後它將始終回傳 EOF（[`Ok(0)`]）。任何
    /// 讀取錯誤不會計入已讀取的位元組數，未來對 [`read()`] 的
    /// 呼叫可能會成功。
    ///
    /// # 範例
    ///
    /// [`File`] 實作了 `Read`：
    ///
    /// [`File`]: crate::fs::File
    /// [`Ok(0)`]: Ok
    /// [`read()`]: Read::read
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let f = File::open("foo.txt")?;
    ///     let mut buffer = [0; 5];
    ///
    ///     // read at most five bytes
    ///     let mut handle = f.take(5);
    ///
    ///     handle.read(&mut buffer)?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn take(self, limit: u64) -> Take<Self>
    where
        Self: Sized,
    {
        Take { inner: self, len: limit, limit }
    }

    /// 從此來源讀取並回傳一個固定大小的位元組陣列。
    ///
    /// 此函式使用在編譯期已知的常數泛型大小來確定陣列大小。你
    /// 可以用 turbofish 語法指定大小（`reader.read_array::<8>()`），或讓型別推斷
    /// 根據回傳值的使用方式確定所需的位元組數。例如，
    /// 此函式與 [`u64::from_le_bytes`] 等函式配合使用效果很好，可以將位元組陣列
    /// 轉換為相同大小的整數。
    ///
    /// 與 `read_exact` 類似，如果此函式在讀取到期望的
    /// 位元組數之前遭遇「檔案結尾」，它回傳 [`ErrorKind::UnexpectedEof`] 種類的錯誤。
    ///
    /// ```
    /// #![feature(read_array)]
    /// use std::io::Cursor;
    /// use std::io::prelude::*;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut buf = Cursor::new([1, 2, 3, 4, 5, 6, 7, 8, 9, 8, 7, 6, 5, 4, 3, 2]);
    ///     let x = u64::from_le_bytes(buf.read_array()?);
    ///     let y = u32::from_be_bytes(buf.read_array()?);
    ///     let z = u16::from_be_bytes(buf.read_array()?);
    ///     assert_eq!(x, 0x807060504030201);
    ///     assert_eq!(y, 0x9080706);
    ///     assert_eq!(z, 0x504);
    ///     Ok(())
    /// }
    /// ```
    #[unstable(feature = "read_array", issue = "148848")]
    fn read_array<const N: usize>(&mut self) -> Result<[u8; N]>
    where
        Self: Sized,
    {
        let mut buf = [MaybeUninit::uninit(); N];
        let mut borrowed_buf = BorrowedBuf::from(buf.as_mut_slice());
        self.read_buf_exact(borrowed_buf.unfilled())?;
        // Guard against incorrect `read_buf_exact` implementations.
        assert_eq!(borrowed_buf.len(), N);
        Ok(unsafe { MaybeUninit::array_assume_init(buf) })
    }
}

/// 從一個[讀取器][Read]讀取所有位元組到一個新的 [`String`] 中。
///
/// 這是 [`Read::read_to_string`] 的便利函式。使用此
/// 函式避免了先建立變數的需要，並提供了更好的型別
/// 安全性，因為只有在沒有錯誤的情況下才能獲得緩衝區。（如果你
/// 使用 [`Read::read_to_string`]，你必須記得檢查讀取是否
/// 成功，否則你的緩衝區將是空的或只是部分填滿的。）
///
/// # 效能
///
/// 此函式提高了易用性和型別安全性的代價是
/// 對效能的控制減少了。例如，你無法像使用 [`String::with_capacity`] 和
/// [`Read::read_to_string`] 那樣預先配置記憶體。另外，如果在讀取時發生錯誤，
/// 你也無法重複使用緩衝區。
///
/// 在許多情況下，此函式的效能是足夠的，易用性和型別安全性的
/// 權衡是值得的。然而，在某些需要對效能有更多控制的情況下，
/// 你絕對應該直接使用 [`Read::read_to_string`]。
///
/// 請注意，在某些特殊情況下，例如讀取檔案時，此函式將
/// 根據正在讀取的輸入大小預先配置記憶體。在這些
/// 情況下，效能應該與使用手動預先配置緩衝區的
/// [`Read::read_to_string`] 一樣好。
///
/// # 錯誤
///
/// 此函式強制你處理錯誤，因為輸出（`String`）
/// 被包裝在 [`Result`] 中。可能發生的錯誤請參閱 [`Read::read_to_string`]。
/// 如果發生任何錯誤，你將得到 [`Err`]，所以你
/// 不必擔心你的緩衝區是空的或部分填滿的。
///
/// # 範例
///
/// ```no_run
/// # use std::io;
/// fn main() -> io::Result<()> {
///     let stdin = io::read_to_string(io::stdin())?;
///     println!("Stdin was:");
///     println!("{stdin}");
///     Ok(())
/// }
/// ```
///
/// # 使用說明
///
/// `read_to_string` 嘗試讀取來源直到 EOF，但許多來源是不會發送 EOF 的連續串流。
/// 在這些情況下，`read_to_string` 會無限期阻塞。標準輸入
/// 就是這樣一個串流，如果是管道傳輸則可能是有限的，但通常是連續的。例如，
/// `cat file | my-rust-program` 在 cat 關閉時會正確以 `EOF` 終止。
/// 讀取使用者輸入或執行無限期保持開啟的程式永遠不會以
/// `EOF` 終止串流（例如 `yes | my-rust-program`）。
///
/// 使用 [`BufReader`] 的 `.lines()` 或使用 [`read`] 可以提供更好的解決方案
///
///[`read`]: Read::read
///
#[stable(feature = "io_read_to_string", since = "1.65.0")]
pub fn read_to_string<R: Read>(mut reader: R) -> Result<String> {
    let mut buf = String::new();
    reader.read_to_string(&mut buf)?;
    Ok(buf)
}

/// 與 `Read::read_vectored` 一起使用的緩衝區型別。
///
/// 它在語意上是 `&mut [u8]` 的包裝器，但保證與
/// Unix 平台上的 `iovec` 型別以及 Windows 上的 `WSABUF` ABI 相容。
#[stable(feature = "iovec", since = "1.36.0")]
#[repr(transparent)]
pub struct IoSliceMut<'a>(sys::io::IoSliceMut<'a>);

#[stable(feature = "iovec_send_sync", since = "1.44.0")]
unsafe impl<'a> Send for IoSliceMut<'a> {}

#[stable(feature = "iovec_send_sync", since = "1.44.0")]
unsafe impl<'a> Sync for IoSliceMut<'a> {}

#[stable(feature = "iovec", since = "1.36.0")]
impl<'a> fmt::Debug for IoSliceMut<'a> {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0.as_slice(), fmt)
    }
}

impl<'a> IoSliceMut<'a> {
    /// 建立一個包裝位元組切片的新 `IoSliceMut`。
    ///
    /// # Panics
    ///
    /// 在 Windows 上，如果切片大於 4GB，則 panic。
    #[stable(feature = "iovec", since = "1.36.0")]
    #[inline]
    pub fn new(buf: &'a mut [u8]) -> IoSliceMut<'a> {
        IoSliceMut(sys::io::IoSliceMut::new(buf))
    }

    /// 推進切片的內部游標。
    ///
    /// 另請參閱 [`IoSliceMut::advance_slices`] 以推進
    /// 多個緩衝區的游標。
    ///
    /// # Panics
    ///
    /// 嘗試推進超過切片末尾時 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::IoSliceMut;
    /// use std::ops::Deref;
    ///
    /// let mut data = [1; 8];
    /// let mut buf = IoSliceMut::new(&mut data);
    ///
    /// // Mark 3 bytes as read.
    /// buf.advance(3);
    /// assert_eq!(buf.deref(), [1; 5].as_ref());
    /// ```
    #[stable(feature = "io_slice_advance", since = "1.81.0")]
    #[inline]
    pub fn advance(&mut self, n: usize) {
        self.0.advance(n)
    }

    /// 推進一個切片的切片。
    ///
    /// 縮減切片以移除任何已被完全推進過的 `IoSliceMut`。
    /// 如果游標最終位於某個 `IoSliceMut` 的中間，則將其修改
    /// 為從該游標位置開始。
    ///
    /// 例如，如果我們有一個由兩個 8 位元組 `IoSliceMut` 組成的切片，且我們推進 10 個位元組，
    /// 結果將只包含第二個 `IoSliceMut`，推進了 2 個位元組。
    ///
    /// # Panics
    ///
    /// 嘗試推進超過切片末尾時 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::IoSliceMut;
    /// use std::ops::Deref;
    ///
    /// let mut buf1 = [1; 8];
    /// let mut buf2 = [2; 16];
    /// let mut buf3 = [3; 8];
    /// let mut bufs = &mut [
    ///     IoSliceMut::new(&mut buf1),
    ///     IoSliceMut::new(&mut buf2),
    ///     IoSliceMut::new(&mut buf3),
    /// ][..];
    ///
    /// // Mark 10 bytes as read.
    /// IoSliceMut::advance_slices(&mut bufs, 10);
    /// assert_eq!(bufs[0].deref(), [2; 14].as_ref());
    /// assert_eq!(bufs[1].deref(), [3; 8].as_ref());
    /// ```
    #[stable(feature = "io_slice_advance", since = "1.81.0")]
    #[inline]
    pub fn advance_slices(bufs: &mut &mut [IoSliceMut<'a>], n: usize) {
        // Number of buffers to remove.
        let mut remove = 0;
        // Remaining length before reaching n.
        let mut left = n;
        for buf in bufs.iter() {
            if let Some(remainder) = left.checked_sub(buf.len()) {
                left = remainder;
                remove += 1;
            } else {
                break;
            }
        }

        *bufs = &mut take(bufs)[remove..];
        if bufs.is_empty() {
            assert!(left == 0, "advancing io slices beyond their length");
        } else {
            bufs[0].advance(left);
        }
    }

    /// 以原始生命週期取得底層位元組作為可變切片。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(io_slice_as_bytes)]
    /// use std::io::IoSliceMut;
    ///
    /// let mut data = *b"abcdef";
    /// let io_slice = IoSliceMut::new(&mut data);
    /// io_slice.into_slice()[0] = b'A';
    ///
    /// assert_eq!(&data, b"Abcdef");
    /// ```
    #[unstable(feature = "io_slice_as_bytes", issue = "132818")]
    pub const fn into_slice(self) -> &'a mut [u8] {
        self.0.into_slice()
    }
}

#[stable(feature = "iovec", since = "1.36.0")]
impl<'a> Deref for IoSliceMut<'a> {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &[u8] {
        self.0.as_slice()
    }
}

#[stable(feature = "iovec", since = "1.36.0")]
impl<'a> DerefMut for IoSliceMut<'a> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [u8] {
        self.0.as_mut_slice()
    }
}

/// 與 `Write::write_vectored` 一起使用的緩衝區型別。
///
/// 它在語意上是 `&[u8]` 的包裝器，但保證與
/// Unix 平台上的 `iovec` 型別以及 Windows 上的 `WSABUF` ABI 相容。
#[stable(feature = "iovec", since = "1.36.0")]
#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct IoSlice<'a>(sys::io::IoSlice<'a>);

#[stable(feature = "iovec_send_sync", since = "1.44.0")]
unsafe impl<'a> Send for IoSlice<'a> {}

#[stable(feature = "iovec_send_sync", since = "1.44.0")]
unsafe impl<'a> Sync for IoSlice<'a> {}

#[stable(feature = "iovec", since = "1.36.0")]
impl<'a> fmt::Debug for IoSlice<'a> {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0.as_slice(), fmt)
    }
}

impl<'a> IoSlice<'a> {
    /// 建立一個包裝位元組切片的新 `IoSlice`。
    ///
    /// # Panics
    ///
    /// 在 Windows 上，如果切片大於 4GB，則 panic。
    #[stable(feature = "iovec", since = "1.36.0")]
    #[must_use]
    #[inline]
    pub fn new(buf: &'a [u8]) -> IoSlice<'a> {
        IoSlice(sys::io::IoSlice::new(buf))
    }

    /// 推進切片的內部游標。
    ///
    /// 另請參閱 [`IoSlice::advance_slices`] 以推進多個
    /// 緩衝區的游標。
    ///
    /// # Panics
    ///
    /// 嘗試推進超過切片末尾時 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::IoSlice;
    /// use std::ops::Deref;
    ///
    /// let data = [1; 8];
    /// let mut buf = IoSlice::new(&data);
    ///
    /// // Mark 3 bytes as read.
    /// buf.advance(3);
    /// assert_eq!(buf.deref(), [1; 5].as_ref());
    /// ```
    #[stable(feature = "io_slice_advance", since = "1.81.0")]
    #[inline]
    pub fn advance(&mut self, n: usize) {
        self.0.advance(n)
    }

    /// 推進一個切片的切片。
    ///
    /// 縮減切片以移除任何已被完全推進過的 `IoSlice`。
    /// 如果游標最終位於某個 `IoSlice` 的中間，則將其修改
    /// 為從該游標位置開始。
    ///
    /// 例如，如果我們有一個由兩個 8 位元組 `IoSlice` 組成的切片，且我們推進 10 個位元組，
    /// 結果將只包含第二個 `IoSlice`，推進了 2 個位元組。
    ///
    /// # Panics
    ///
    /// 嘗試推進超過切片末尾時 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::IoSlice;
    /// use std::ops::Deref;
    ///
    /// let buf1 = [1; 8];
    /// let buf2 = [2; 16];
    /// let buf3 = [3; 8];
    /// let mut bufs = &mut [
    ///     IoSlice::new(&buf1),
    ///     IoSlice::new(&buf2),
    ///     IoSlice::new(&buf3),
    /// ][..];
    ///
    /// // Mark 10 bytes as written.
    /// IoSlice::advance_slices(&mut bufs, 10);
    /// assert_eq!(bufs[0].deref(), [2; 14].as_ref());
    /// assert_eq!(bufs[1].deref(), [3; 8].as_ref());
    #[stable(feature = "io_slice_advance", since = "1.81.0")]
    #[inline]
    pub fn advance_slices(bufs: &mut &mut [IoSlice<'a>], n: usize) {
        // Number of buffers to remove.
        let mut remove = 0;
        // Remaining length before reaching n. This prevents overflow
        // that could happen if the length of slices in `bufs` were instead
        // accumulated. Those slice may be aliased and, if they are large
        // enough, their added length may overflow a `usize`.
        let mut left = n;
        for buf in bufs.iter() {
            if let Some(remainder) = left.checked_sub(buf.len()) {
                left = remainder;
                remove += 1;
            } else {
                break;
            }
        }

        *bufs = &mut take(bufs)[remove..];
        if bufs.is_empty() {
            assert!(left == 0, "advancing io slices beyond their length");
        } else {
            bufs[0].advance(left);
        }
    }

    /// 以原始生命週期取得底層位元組作為切片。
    ///
    /// 這不從 `self` 借用，因此比呼叫 `.deref()` 的限制更少，
    /// 而後者確實借用了。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(io_slice_as_bytes)]
    /// use std::io::IoSlice;
    ///
    /// let data = b"abcdef";
    ///
    /// let mut io_slice = IoSlice::new(data);
    /// let tail = &io_slice.as_slice()[3..];
    ///
    /// // This works because `tail` doesn't borrow `io_slice`
    /// io_slice = IoSlice::new(tail);
    ///
    /// assert_eq!(io_slice.as_slice(), b"def");
    /// ```
    #[unstable(feature = "io_slice_as_bytes", issue = "132818")]
    pub const fn as_slice(self) -> &'a [u8] {
        self.0.as_slice()
    }
}

#[stable(feature = "iovec", since = "1.36.0")]
impl<'a> Deref for IoSlice<'a> {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &[u8] {
        self.0.as_slice()
    }
}

/// 以位元組為導向的接收端物件的 trait。
///
/// 實作 `Write` trait 的型別有時被稱為「寫入器（writer）」。
///
/// 寫入器由兩個必要方法定義：[`write`] 和 [`flush`]：
///
/// * [`write`] 方法將嘗試將一些資料寫入物件，
///   回傳成功寫入了多少位元組。
///
/// * [`flush`] 方法對於介面卡和顯式緩衝區本身很有用，
///   用於確保所有緩衝的資料都已推送到「真正的接收端」。
///
/// 寫入器被設計為可以彼此組合。[`std::io`] 中的許多實作者
/// 都接受並提供實作了 `Write` trait 的型別。
///
/// [`write`]: Write::write
/// [`flush`]: Write::flush
/// [`std::io`]: self
///
/// # 範例
///
/// ```no_run
/// use std::io::prelude::*;
/// use std::fs::File;
///
/// fn main() -> std::io::Result<()> {
///     let data = b"some bytes";
///
///     let mut pos = 0;
///     let mut buffer = File::create("foo.txt")?;
///
///     while pos < data.len() {
///         let bytes_written = buffer.write(&data[pos..])?;
///         pos += bytes_written;
///     }
///     Ok(())
/// }
/// ```
///
/// 這個 trait 還提供了像 [`write_all`] 這樣的便利方法，它會
/// 在迴圈中呼叫 `write`，直到整個輸入都被寫入。
///
/// [`write_all`]: Write::write_all
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(notable_trait)]
#[cfg_attr(not(test), rustc_diagnostic_item = "IoWrite")]
pub trait Write {
    /// 將一個緩衝區寫入此寫入器，回傳寫入了多少位元組。
    ///
    /// 此函式將嘗試寫入 `buf` 的全部內容，但
    /// 整個寫入可能不會成功，或者寫入也可能產生
    /// 錯誤。通常，一次 `write` 呼叫代表對任何被包裝物件的一次寫入嘗試。
    ///
    /// 對 `write` 的呼叫不保證會阻塞等待資料被寫入，
    /// 而原本應該阻塞的寫入可以透過 [`Err`] 變體來表示。
    ///
    /// 如果此方法消耗了 `buf` 的 `n > 0` 個位元組，它必須回傳 [`Ok(n)`]。
    /// 如果回傳值是 `Ok(n)`，則 `n` 必須滿足 `n <= buf.len()`。
    /// 回傳值 `Ok(0)` 通常意味著底層物件不再
    /// 能夠接受位元組，且將來很可能也無法接受，
    /// 或者提供的緩衝區是空的。
    ///
    /// # 錯誤
    ///
    /// 每次對 `write` 的呼叫都可能產生一個 I/O 錯誤，表示
    /// 操作無法完成。如果回傳了錯誤，則緩衝區中沒有位元組
    /// 被寫入此寫入器。
    ///
    /// 如果整個緩衝區無法寫入此寫入器，這**不**被視為錯誤。
    ///
    /// [`ErrorKind::Interrupted`] 種類的錯誤是非致命的，如果沒有其他事情要做，
    /// 應該重試寫入操作。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut buffer = File::create("foo.txt")?;
    ///
    ///     // Writes some prefix of the byte string, not necessarily all of it.
    ///     buffer.write(b"some bytes")?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`Ok(n)`]: Ok
    #[stable(feature = "rust1", since = "1.0.0")]
    fn write(&mut self, buf: &[u8]) -> Result<usize>;

    /// 與 [`write`] 類似，但從一個緩衝區切片中寫入。
    ///
    /// 資料依序從每個緩衝區複製，最後讀取的緩衝區
    /// 可能只被部分消費。此方法的行為必須等同於
    /// 以串接後的緩衝區呼叫 [`write`]。
    ///
    /// 預設實作使用提供的第一個非空緩衝區呼叫 [`write`]，
    /// 如果沒有非空緩衝區則使用空緩衝區。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::IoSlice;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let data1 = [1; 8];
    ///     let data2 = [15; 8];
    ///     let io_slice1 = IoSlice::new(&data1);
    ///     let io_slice2 = IoSlice::new(&data2);
    ///
    ///     let mut buffer = File::create("foo.txt")?;
    ///
    ///     // Writes some prefix of the byte string, not necessarily all of it.
    ///     buffer.write_vectored(&[io_slice1, io_slice2])?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`write`]: Write::write
    #[stable(feature = "iovec", since = "1.36.0")]
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        default_write_vectored(|b| self.write(b), bufs)
    }

    /// 判斷此 `Write`r 是否有高效的 [`write_vectored`] 實作。
    ///
    /// 如果一個 `Write`r 沒有覆寫預設的 [`write_vectored`]
    /// 實作，使用它的程式碼可能希望完全避免使用該方法，
    /// 並將寫入合併到單一緩衝區以獲得更高效能。
    ///
    /// 預設實作回傳 `false`。
    ///
    /// [`write_vectored`]: Write::write_vectored
    #[unstable(feature = "can_vector", issue = "69941")]
    fn is_write_vectored(&self) -> bool {
        false
    }

    /// 排清此輸出串流，確保所有中間緩衝的
    /// 內容到達其目的地。
    ///
    /// # 錯誤
    ///
    /// 如果由於 I/O 錯誤或到達 EOF 而無法寫入所有位元組，
    /// 則視為錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::prelude::*;
    /// use std::io::BufWriter;
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut buffer = BufWriter::new(File::create("foo.txt")?);
    ///
    ///     buffer.write_all(b"some bytes")?;
    ///     buffer.flush()?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn flush(&mut self) -> Result<()>;

    /// 嘗試將整個緩衝區寫入此寫入器。
    ///
    /// 此方法將持續呼叫 [`write`]，直到沒有更多資料需要寫入，
    /// 或者回傳非 [`ErrorKind::Interrupted`] 種類的錯誤。
    /// 此方法在整個緩衝區成功寫入或發生此類錯誤之前不會回傳。
    /// 此方法產生的第一個非 [`ErrorKind::Interrupted`] 種類的錯誤將被
    /// 回傳。
    ///
    /// 如果緩衝區不包含任何資料，這將永遠不會呼叫 [`write`]。
    ///
    /// # 錯誤
    ///
    /// 此函式將回傳 [`write`] 回傳的第一個非
    /// [`ErrorKind::Interrupted`] 種類的錯誤。
    ///
    /// [`write`]: Write::write
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut buffer = File::create("foo.txt")?;
    ///
    ///     buffer.write_all(b"some bytes")?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn write_all(&mut self, mut buf: &[u8]) -> Result<()> {
        while !buf.is_empty() {
            match self.write(buf) {
                Ok(0) => {
                    return Err(Error::WRITE_ALL_EOF);
                }
                Ok(n) => buf = &buf[n..],
                Err(ref e) if e.is_interrupted() => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// 嘗試將多個緩衝區寫入此寫入器。
    ///
    /// 此方法將持續呼叫 [`write_vectored`]，直到沒有更多資料需要寫入，
    /// 或者回傳非 [`ErrorKind::Interrupted`]
    /// 種類的錯誤。此方法在所有緩衝區成功寫入或發生此類錯誤之前不會回傳。
    /// 此方法產生的第一個非 [`ErrorKind::Interrupted`] 種類的錯誤
    /// 將被回傳。
    ///
    /// 如果緩衝區不包含任何資料，這將永遠不會呼叫 [`write_vectored`]。
    ///
    /// # 注意
    ///
    /// 與 [`write_vectored`] 不同，此方法接受 [`IoSlice`] 切片的*可變*參照，
    /// 而不是不可變參照。這是因為我們需要
    /// 修改切片以追蹤已寫入的位元組。
    ///
    /// 此函式回傳後，`bufs` 的內容是未指定的，因為
    /// 這取決於需要多少次 [`write_vectored`] 呼叫。最好將此函式理解為
    /// 取得 `bufs` 的所有權，之後不要使用 `bufs`。
    /// [`IoSlice`] 所指向的底層緩衝區（但不是 [`IoSlice`] 本身）保持不變，
    /// 可以重複使用。
    ///
    /// [`write_vectored`]: Write::write_vectored
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(write_all_vectored)]
    /// # fn main() -> std::io::Result<()> {
    ///
    /// use std::io::{Write, IoSlice};
    ///
    /// let mut writer = Vec::new();
    /// let bufs = &mut [
    ///     IoSlice::new(&[1]),
    ///     IoSlice::new(&[2, 3]),
    ///     IoSlice::new(&[4, 5, 6]),
    /// ];
    ///
    /// writer.write_all_vectored(bufs)?;
    /// // Note: the contents of `bufs` is now undefined, see the Notes section.
    ///
    /// assert_eq!(writer, &[1, 2, 3, 4, 5, 6]);
    /// # Ok(()) }
    /// ```
    #[unstable(feature = "write_all_vectored", issue = "70436")]
    fn write_all_vectored(&mut self, mut bufs: &mut [IoSlice<'_>]) -> Result<()> {
        // Guarantee that bufs is empty if it contains no data,
        // to avoid calling write_vectored if there is no data to be written.
        IoSlice::advance_slices(&mut bufs, 0);
        while !bufs.is_empty() {
            match self.write_vectored(bufs) {
                Ok(0) => {
                    return Err(Error::WRITE_ALL_EOF);
                }
                Ok(n) => IoSlice::advance_slices(&mut bufs, n),
                Err(ref e) if e.is_interrupted() => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// 將格式化的字串寫入此寫入器，回傳遭遇的任何錯誤。
    ///
    /// 此方法主要用於與 [`format_args!()`] 巨集介接，
    /// 很少需要明確呼叫它。應優先使用 [`write!()`] 巨集
    /// 來呼叫此方法。
    ///
    /// 此函式內部使用此 trait 上的 [`write_all`] 方法，
    /// 因此只要沒有收到錯誤就會持續寫入資料。這也意味著
    /// 部分寫入不會在此簽名中表示。
    ///
    /// [`write_all`]: Write::write_all
    ///
    /// # 錯誤
    ///
    /// 此函式將回傳格式化時報告的任何 I/O 錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut buffer = File::create("foo.txt")?;
    ///
    ///     // this call
    ///     write!(buffer, "{:.*}", 2, 1.234567)?;
    ///     // turns into this:
    ///     buffer.write_fmt(format_args!("{:.*}", 2, 1.234567))?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        if let Some(s) = args.as_statically_known_str() {
            self.write_all(s.as_bytes())
        } else {
            default_write_fmt(self, args)
        }
    }

    /// 為此 `Write` 實體建立一個「按參照」的介面卡。
    ///
    /// 回傳的介面卡也實作了 `Write`，並且只是借用這個
    /// 當前的寫入器。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::Write;
    /// use std::fs::File;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let mut buffer = File::create("foo.txt")?;
    ///
    ///     let reference = buffer.by_ref();
    ///
    ///     // we can use reference just like our original buffer
    ///     reference.write_all(b"some bytes")?;
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn by_ref(&mut self) -> &mut Self
    where
        Self: Sized,
    {
        self
    }
}

/// `Seek` trait 提供了一個可以在位元組串流中移動的游標。
///
/// 串流通常具有固定大小，允許相對於任一端點或當前偏移量進行定位。
///
/// # 範例
///
/// [`File`] 實作了 `Seek`：
///
/// [`File`]: crate::fs::File
///
/// ```no_run
/// use std::io;
/// use std::io::prelude::*;
/// use std::fs::File;
/// use std::io::SeekFrom;
///
/// fn main() -> io::Result<()> {
///     let mut f = File::open("foo.txt")?;
///
///     // move the cursor 42 bytes from the start of the file
///     f.seek(SeekFrom::Start(42))?;
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "IoSeek")]
pub trait Seek {
    /// 定位到串流中以位元組為單位的偏移量。
    ///
    /// 允許定位超過串流末尾，但行為由實作定義。
    ///
    /// 如果定位操作成功完成，
    /// 此方法回傳從串流開頭算起的新位置。
    /// 該位置之後可以用 [`SeekFrom::Start`] 使用。
    ///
    /// # 錯誤
    ///
    /// 定位可能失敗，例如因為它可能涉及排清緩衝區。
    ///
    /// 定位到負偏移量被視為錯誤。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn seek(&mut self, pos: SeekFrom) -> Result<u64>;

    /// 倒帶到串流的開頭。
    ///
    /// 這是一個便利方法，等同於 `seek(SeekFrom::Start(0))`。
    ///
    /// # 錯誤
    ///
    /// 倒帶可能失敗，例如因為它可能涉及排清緩衝區。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io::{Read, Seek, Write};
    /// use std::fs::OpenOptions;
    ///
    /// let mut f = OpenOptions::new()
    ///     .write(true)
    ///     .read(true)
    ///     .create(true)
    ///     .open("foo.txt")?;
    ///
    /// let hello = "Hello!\n";
    /// write!(f, "{hello}")?;
    /// f.rewind()?;
    ///
    /// let mut buf = String::new();
    /// f.read_to_string(&mut buf)?;
    /// assert_eq!(&buf, hello);
    /// # std::io::Result::Ok(())
    /// ```
    #[stable(feature = "seek_rewind", since = "1.55.0")]
    fn rewind(&mut self) -> Result<()> {
        self.seek(SeekFrom::Start(0))?;
        Ok(())
    }

    /// 回傳此串流的長度（以位元組為單位）。
    ///
    /// 預設實作最多使用三次定位操作。如果此
    /// 方法成功回傳，定位位置不變（即呼叫此方法前後的位置相同）。
    /// 然而，如果此方法回傳錯誤，定位位置
    /// 是未指定的。
    ///
    /// 如果你需要獲取*許多*串流的長度，且不在乎之後的定位位置，
    /// 你可以透過簡單地呼叫 `seek(SeekFrom::End(0))` 並使用其
    /// 回傳值來減少定位操作次數（它也是串流長度）。
    ///
    /// 注意，串流的長度可能隨時間變化（例如，當
    /// 資料被附加到檔案時）。因此，多次呼叫此方法不一定每次
    /// 都回傳相同的長度。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(seek_stream_len)]
    /// use std::{
    ///     io::{self, Seek},
    ///     fs::File,
    /// };
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///
    ///     let len = f.stream_len()?;
    ///     println!("The file is currently {len} bytes long");
    ///     Ok(())
    /// }
    /// ```
    #[unstable(feature = "seek_stream_len", issue = "59359")]
    fn stream_len(&mut self) -> Result<u64> {
        stream_len_default(self)
    }

    /// 回傳從串流開頭算起的當前定位位置。
    ///
    /// 這等同於 `self.seek(SeekFrom::Current(0))`。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::{
    ///     io::{self, BufRead, BufReader, Seek},
    ///     fs::File,
    /// };
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = BufReader::new(File::open("foo.txt")?);
    ///
    ///     let before = f.stream_position()?;
    ///     f.read_line(&mut String::new())?;
    ///     let after = f.stream_position()?;
    ///
    ///     println!("The first line was {} bytes long", after - before);
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "seek_convenience", since = "1.51.0")]
    fn stream_position(&mut self) -> Result<u64> {
        self.seek(SeekFrom::Current(0))
    }

    /// 相對於當前位置進行定位。
    ///
    /// 這等同於 `self.seek(SeekFrom::Current(offset))`，但
    /// 不回傳新位置，這可以讓某些實作（例如 [`BufReader`]）
    /// 執行更有效率的定位。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::{
    ///     io::{self, Seek},
    ///     fs::File,
    /// };
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut f = File::open("foo.txt")?;
    ///     f.seek_relative(10)?;
    ///     assert_eq!(f.stream_position()?, 10);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`BufReader`]: crate::io::BufReader
    #[stable(feature = "seek_seek_relative", since = "1.80.0")]
    fn seek_relative(&mut self, offset: i64) -> Result<()> {
        self.seek(SeekFrom::Current(offset))?;
        Ok(())
    }
}

pub(crate) fn stream_len_default<T: Seek + ?Sized>(self_: &mut T) -> Result<u64> {
    let old_pos = self_.stream_position()?;
    let len = self_.seek(SeekFrom::End(0))?;

    // Avoid seeking a third time when we were already at the end of the
    // stream. The branch is usually way cheaper than a seek operation.
    if old_pos != len {
        self_.seek(SeekFrom::Start(old_pos))?;
    }

    Ok(len)
}

/// 在 I/O 物件中定位的可能方法的列舉。
///
/// 由 [`Seek`] trait 使用。
#[derive(Copy, PartialEq, Eq, Clone, Debug)]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "SeekFrom")]
pub enum SeekFrom {
    /// 將偏移量設定為提供的位元組數。
    #[stable(feature = "rust1", since = "1.0.0")]
    Start(#[stable(feature = "rust1", since = "1.0.0")] u64),

    /// 將偏移量設定為此物件的大小加上指定的位元組數。
    ///
    /// 可以定位超過物件末尾，但定位到位元組 0 之前是錯誤的。
    #[stable(feature = "rust1", since = "1.0.0")]
    End(#[stable(feature = "rust1", since = "1.0.0")] i64),

    /// 將偏移量設定為當前位置加上指定的位元組數。
    ///
    /// 可以定位超過物件末尾，但定位到位元組 0 之前是錯誤的。
    #[stable(feature = "rust1", since = "1.0.0")]
    Current(#[stable(feature = "rust1", since = "1.0.0")] i64),
}

fn read_until<R: BufRead + ?Sized>(r: &mut R, delim: u8, buf: &mut Vec<u8>) -> Result<usize> {
    let mut read = 0;
    loop {
        let (done, used) = {
            let available = match r.fill_buf() {
                Ok(n) => n,
                Err(ref e) if e.is_interrupted() => continue,
                Err(e) => return Err(e),
            };
            match memchr::memchr(delim, available) {
                Some(i) => {
                    buf.extend_from_slice(&available[..=i]);
                    (true, i + 1)
                }
                None => {
                    buf.extend_from_slice(available);
                    (false, available.len())
                }
            }
        };
        r.consume(used);
        read += used;
        if done || used == 0 {
            return Ok(read);
        }
    }
}

fn skip_until<R: BufRead + ?Sized>(r: &mut R, delim: u8) -> Result<usize> {
    let mut read = 0;
    loop {
        let (done, used) = {
            let available = match r.fill_buf() {
                Ok(n) => n,
                Err(ref e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            };
            match memchr::memchr(delim, available) {
                Some(i) => (true, i + 1),
                None => (false, available.len()),
            }
        };
        r.consume(used);
        read += used;
        if done || used == 0 {
            return Ok(read);
        }
    }
}

/// `BufRead` 是一種具有內部緩衝區的 `Read`er 型別，允許它
/// 執行額外的讀取方式。
///
/// 例如，不使用緩衝區逐行讀取是低效的，因此
/// 如果你想按行讀取，你需要 `BufRead`，它包含一個
/// [`read_line`] 方法以及一個 [`lines`] 疊代器。
///
/// # 範例
///
/// 鎖定的標準輸入實作了 `BufRead`：
///
/// ```no_run
/// use std::io;
/// use std::io::prelude::*;
///
/// let stdin = io::stdin();
/// for line in stdin.lock().lines() {
///     println!("{}", line?);
/// }
/// # std::io::Result::Ok(())
/// ```
///
/// 如果你有實作了 [`Read`] 的東西，你可以使用 [`BufReader`
/// 型別][`BufReader`] 將其轉換為 `BufRead`。
///
/// 例如，[`File`] 實作了 [`Read`]，但沒有實作 `BufRead`。
/// 這就是 [`BufReader`] 大顯身手的時候！
///
/// [`File`]: crate::fs::File
/// [`read_line`]: BufRead::read_line
/// [`lines`]: BufRead::lines
///
/// ```no_run
/// use std::io::{self, BufReader};
/// use std::io::prelude::*;
/// use std::fs::File;
///
/// fn main() -> io::Result<()> {
///     let f = File::open("foo.txt")?;
///     let f = BufReader::new(f);
///
///     for line in f.lines() {
///         let line = line?;
///         println!("{line}");
///     }
///
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "IoBufRead")]
pub trait BufRead: Read {
    /// 回傳內部緩衝區的內容，如果為空，則透過 `Read` 方法填充更多資料。
    ///
    /// 這是一個較低階的方法，旨在與 [`consume`] 一起使用，
    /// [`consume`] 可用於標記後續 `read` 呼叫不應回傳的位元組。
    ///
    /// [`consume`]: BufRead::consume
    ///
    /// 當串流到達 EOF 時回傳空緩衝區。
    ///
    /// # 錯誤
    ///
    /// 如果呼叫了 `Read` 方法但回傳了錯誤，此函式將回傳 I/O 錯誤。
    ///
    /// # 範例
    ///
    /// 鎖定的標準輸入實作了 `BufRead`：
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    ///
    /// let stdin = io::stdin();
    /// let mut stdin = stdin.lock();
    ///
    /// let buffer = stdin.fill_buf()?;
    ///
    /// // work with buffer
    /// println!("{buffer:?}");
    ///
    /// // mark the bytes we worked with as read
    /// let length = buffer.len();
    /// stdin.consume(length);
    /// # std::io::Result::Ok(())
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn fill_buf(&mut self) -> Result<&[u8]>;

    /// 將內部緩衝區中指定 `amount` 個額外位元組標記為已讀取。
    /// 後續對 `read` 的呼叫只回傳未被標記為已讀取的位元組。
    ///
    /// 這是一個較低階的方法，旨在與 [`fill_buf`] 一起使用，
    /// [`fill_buf`] 可用於透過 `Read` 方法填充內部緩衝區。
    ///
    /// 如果 `amount` 超過內部緩衝區中未讀取的位元組數（由 [`fill_buf`] 回傳），
    /// 這是一個邏輯錯誤。
    ///
    /// # 範例
    ///
    /// 由於 `consume()` 旨在與 [`fill_buf`] 一起使用，
    /// 該方法的範例中包含了 `consume()` 的範例。
    ///
    /// [`fill_buf`]: BufRead::fill_buf
    #[stable(feature = "rust1", since = "1.0.0")]
    fn consume(&mut self, amount: usize);

    /// 檢查是否還有任何資料可以被 `read`。
    ///
    /// 此函式可能會填充緩衝區以檢查資料，
    /// 因此此函式回傳 `Result<bool>`，而不是 `bool`。
    ///
    /// 預設實作呼叫 `fill_buf` 並檢查回傳的切片是否為空
    ///（這意味著沒有剩餘資料，因為已到達 EOF）。
    ///
    /// # 錯誤
    ///
    /// 如果呼叫了 `Read` 方法但回傳了錯誤，此函式將回傳 I/O 錯誤。
    ///
    /// 範例
    ///
    /// ```
    /// #![feature(buf_read_has_data_left)]
    /// use std::io;
    /// use std::io::prelude::*;
    ///
    /// let stdin = io::stdin();
    /// let mut stdin = stdin.lock();
    ///
    /// while stdin.has_data_left()? {
    ///     let mut line = String::new();
    ///     stdin.read_line(&mut line)?;
    ///     // work with line
    ///     println!("{line:?}");
    /// }
    /// # std::io::Result::Ok(())
    /// ```
    #[unstable(feature = "buf_read_has_data_left", issue = "86423")]
    fn has_data_left(&mut self) -> Result<bool> {
        self.fill_buf().map(|b| !b.is_empty())
    }

    /// 讀取所有位元組到 `buf`，直到到達分隔符 `byte` 或 EOF。
    ///
    /// 此函式將從底層串流讀取位元組，直到找到
    /// 分隔符或 EOF。找到後，所有位元組（包括
    /// 分隔符（如果找到））都將附加到 `buf`。
    ///
    /// 如果成功，此函式將回傳讀取的位元組總數。
    ///
    /// 此函式是阻塞的，應謹慎使用：攻擊者可能會
    /// 持續發送位元組而從不發送分隔符或 EOF。
    ///
    /// # 錯誤
    ///
    /// 此函式將忽略所有 [`ErrorKind::Interrupted`] 實例，
    /// 否則將回傳 [`fill_buf`] 回傳的任何錯誤。
    ///
    /// 如果遭遇 I/O 錯誤，到目前為止讀取的所有位元組都將
    /// 出現在 `buf` 中，其長度將被適當調整。
    ///
    /// [`fill_buf`]: BufRead::fill_buf
    ///
    /// # 範例
    ///
    /// [`std::io::Cursor`][`Cursor`] 是一個實作了 `BufRead` 的型別。在
    /// 此範例中，我們使用 [`Cursor`] 以連字符分隔的段落讀取
    /// 位元組切片中的所有位元組：
    ///
    /// ```
    /// use std::io::{self, BufRead};
    ///
    /// let mut cursor = io::Cursor::new(b"lorem-ipsum");
    /// let mut buf = vec![];
    ///
    /// // cursor is at 'l'
    /// let num_bytes = cursor.read_until(b'-', &mut buf)
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 6);
    /// assert_eq!(buf, b"lorem-");
    /// buf.clear();
    ///
    /// // cursor is at 'i'
    /// let num_bytes = cursor.read_until(b'-', &mut buf)
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 5);
    /// assert_eq!(buf, b"ipsum");
    /// buf.clear();
    ///
    /// // cursor is at EOF
    /// let num_bytes = cursor.read_until(b'-', &mut buf)
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 0);
    /// assert_eq!(buf, b"");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn read_until(&mut self, byte: u8, buf: &mut Vec<u8>) -> Result<usize> {
        read_until(self, byte, buf)
    }

    /// 跳過所有位元組，直到到達分隔符 `byte` 或 EOF。
    ///
    /// 此函式將從底層串流讀取（並丟棄）位元組，直到找到
    /// 分隔符或 EOF。
    ///
    /// 如果成功，此函式將回傳讀取的位元組總數，
    /// 包括找到的分隔符位元組（如果有的話）。
    ///
    /// 這對於有效率地跳過資料（例如二進位檔案格式中以 NUL 結尾的字串）
    /// 而不需要緩衝非常有用。
    ///
    /// 此函式是阻塞的，應謹慎使用：攻擊者可能會
    /// 持續發送位元組而從不發送分隔符或 EOF。
    ///
    /// # 錯誤
    ///
    /// 此函式將忽略所有 [`ErrorKind::Interrupted`] 實例，
    /// 否則將回傳 [`fill_buf`] 回傳的任何錯誤。
    ///
    /// 如果遭遇 I/O 錯誤，到目前為止讀取的所有位元組都將
    /// 出現在 `buf` 中，其長度將被適當調整。
    ///
    /// [`fill_buf`]: BufRead::fill_buf
    ///
    /// # 範例
    ///
    /// [`std::io::Cursor`][`Cursor`] 是一個實作了 `BufRead` 的型別。在
    /// 此範例中，我們使用 [`Cursor`] 從二進位字串中讀取一些關於 Ferris 的
    /// NUL 結尾資訊，跳過趣聞部分：
    ///
    /// ```
    /// use std::io::{self, BufRead};
    ///
    /// let mut cursor = io::Cursor::new(b"Ferris\0Likes long walks on the beach\0Crustacean\0!");
    ///
    /// // read name
    /// let mut name = Vec::new();
    /// let num_bytes = cursor.read_until(b'\0', &mut name)
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 7);
    /// assert_eq!(name, b"Ferris\0");
    ///
    /// // skip fun fact
    /// let num_bytes = cursor.skip_until(b'\0')
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 30);
    ///
    /// // read animal type
    /// let mut animal = Vec::new();
    /// let num_bytes = cursor.read_until(b'\0', &mut animal)
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 11);
    /// assert_eq!(animal, b"Crustacean\0");
    ///
    /// // reach EOF
    /// let num_bytes = cursor.skip_until(b'\0')
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 1);
    /// ```
    #[stable(feature = "bufread_skip_until", since = "1.83.0")]
    fn skip_until(&mut self, byte: u8) -> Result<usize> {
        skip_until(self, byte)
    }

    /// 讀取所有位元組直到到達換行符（`0xA` 位元組），並將
    /// 它們附加到提供的 `String` 緩衝區。
    ///
    /// 緩衝區的先前內容將被保留。為了避免附加到
    /// 緩衝區，你需要先 [`clear`] 它。
    ///
    /// 此函式將從底層串流讀取位元組，直到找到換行符分隔符
    ///（`0xA` 位元組）或 EOF。找到後，所有位元組（包括
    /// 分隔符（如果找到））都將附加到 `buf`。
    ///
    /// 如果成功，此函式將回傳讀取的位元組總數。
    ///
    /// 如果此函式回傳 [`Ok(0)`]，則串流已到達 EOF。
    ///
    /// 此函式是阻塞的，應謹慎使用：攻擊者可能會
    /// 持續發送位元組而從不發送換行符或 EOF。
    /// 你可以使用 [`take`] 來限制最大讀取位元組數。
    ///
    /// [`Ok(0)`]: Ok
    /// [`clear`]: String::clear
    /// [`take`]: crate::io::Read::take
    ///
    /// # 錯誤
    ///
    /// 此函式與 [`read_until`] 具有相同的錯誤語意，如果讀取的位元組
    /// 不是有效的 UTF-8，也會回傳錯誤。如果遭遇 I/O 錯誤，
    /// 在到目前為止讀取的所有資料都是有效 UTF-8 的情況下，`buf` 可能包含一些已讀取的位元組。
    ///
    /// [`read_until`]: BufRead::read_until
    ///
    /// # 範例
    ///
    /// [`std::io::Cursor`][`Cursor`] 是一個實作了 `BufRead` 的型別。在
    /// 此範例中，我們使用 [`Cursor`] 讀取位元組切片中的所有行：
    ///
    /// ```
    /// use std::io::{self, BufRead};
    ///
    /// let mut cursor = io::Cursor::new(b"foo\nbar");
    /// let mut buf = String::new();
    ///
    /// // cursor is at 'f'
    /// let num_bytes = cursor.read_line(&mut buf)
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 4);
    /// assert_eq!(buf, "foo\n");
    /// buf.clear();
    ///
    /// // cursor is at 'b'
    /// let num_bytes = cursor.read_line(&mut buf)
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 3);
    /// assert_eq!(buf, "bar");
    /// buf.clear();
    ///
    /// // cursor is at EOF
    /// let num_bytes = cursor.read_line(&mut buf)
    ///     .expect("reading from cursor won't fail");
    /// assert_eq!(num_bytes, 0);
    /// assert_eq!(buf, "");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn read_line(&mut self, buf: &mut String) -> Result<usize> {
        // Note that we are not calling the `.read_until` method here, but
        // rather our hardcoded implementation. For more details as to why, see
        // the comments in `default_read_to_string`.
        unsafe { append_to_string(buf, |b| read_until(self, b'\n', b)) }
    }

    /// 回傳一個以位元組 `byte` 分割此讀取器內容的疊代器。
    ///
    /// 此函式回傳的疊代器將回傳
    /// <code>[io::Result]<[Vec]\<u8>></code> 的實體。每個回傳的向量末尾
    /// *不*包含分隔符位元組。
    ///
    /// 每當 [`read_until`] 也會產生錯誤時，此函式也會產生錯誤。
    ///
    /// [io::Result]: self::Result "io::Result"
    /// [`read_until`]: BufRead::read_until
    ///
    /// # 範例
    ///
    /// [`std::io::Cursor`][`Cursor`] 是一個實作了 `BufRead` 的型別。在
    /// 此範例中，我們使用 [`Cursor`] 疊代位元組切片中所有
    /// 以連字符分隔的段落
    ///
    /// ```
    /// use std::io::{self, BufRead};
    ///
    /// let cursor = io::Cursor::new(b"lorem-ipsum-dolor");
    ///
    /// let mut split_iter = cursor.split(b'-').map(|l| l.unwrap());
    /// assert_eq!(split_iter.next(), Some(b"lorem".to_vec()));
    /// assert_eq!(split_iter.next(), Some(b"ipsum".to_vec()));
    /// assert_eq!(split_iter.next(), Some(b"dolor".to_vec()));
    /// assert_eq!(split_iter.next(), None);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn split(self, byte: u8) -> Split<Self>
    where
        Self: Sized,
    {
        Split { buf: self, delim: byte }
    }

    /// 回傳此讀取器各行的疊代器。
    ///
    /// 此函式回傳的疊代器將產生
    /// <code>[io::Result]<[String]></code> 的實體。每個回傳的字串末尾
    /// *不*包含換行位元組（`0xA` 位元組）或 `CRLF`（`0xD`、`0xA` 位元組）。
    ///
    /// [io::Result]: self::Result "io::Result"
    ///
    /// # 範例
    ///
    /// [`std::io::Cursor`][`Cursor`] 是一個實作了 `BufRead` 的型別。在
    /// 此範例中，我們使用 [`Cursor`] 疊代位元組切片中的所有行。
    ///
    /// ```
    /// use std::io::{self, BufRead};
    ///
    /// let cursor = io::Cursor::new(b"lorem\nipsum\r\ndolor");
    ///
    /// let mut lines_iter = cursor.lines().map(|l| l.unwrap());
    /// assert_eq!(lines_iter.next(), Some(String::from("lorem")));
    /// assert_eq!(lines_iter.next(), Some(String::from("ipsum")));
    /// assert_eq!(lines_iter.next(), Some(String::from("dolor")));
    /// assert_eq!(lines_iter.next(), None);
    /// ```
    ///
    /// # 錯誤
    ///
    /// 疊代器的每一行都與 [`BufRead::read_line`] 具有相同的錯誤語意。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn lines(self) -> Lines<Self>
    where
        Self: Sized,
    {
        Lines { buf: self }
    }
}

/// 將兩個讀取器串接在一起的介面卡。
///
/// 此結構體通常透過在讀取器上呼叫 [`chain`] 來建立。
/// 更多詳細資訊請參閱 [`chain`] 的文件。
///
/// [`chain`]: Read::chain
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
pub struct Chain<T, U> {
    first: T,
    second: U,
    done_first: bool,
}

impl<T, U> Chain<T, U> {
    /// 消耗 `Chain`，回傳被包裝的讀取器。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut foo_file = File::open("foo.txt")?;
    ///     let mut bar_file = File::open("bar.txt")?;
    ///
    ///     let chain = foo_file.chain(bar_file);
    ///     let (foo_file, bar_file) = chain.into_inner();
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "more_io_inner_methods", since = "1.20.0")]
    pub fn into_inner(self) -> (T, U) {
        (self.first, self.second)
    }

    /// 取得此 `Chain` 中底層讀取器的參照。
    ///
    /// 應注意避免修改底層讀取器的內部 I/O 狀態，
    /// 因為這樣做可能會破壞此 `Chain` 的內部狀態。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut foo_file = File::open("foo.txt")?;
    ///     let mut bar_file = File::open("bar.txt")?;
    ///
    ///     let chain = foo_file.chain(bar_file);
    ///     let (foo_file, bar_file) = chain.get_ref();
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "more_io_inner_methods", since = "1.20.0")]
    pub fn get_ref(&self) -> (&T, &U) {
        (&self.first, &self.second)
    }

    /// 取得此 `Chain` 中底層讀取器的可變參照。
    ///
    /// 應注意避免修改底層讀取器的內部 I/O 狀態，
    /// 因為這樣做可能會破壞此 `Chain` 的內部狀態。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut foo_file = File::open("foo.txt")?;
    ///     let mut bar_file = File::open("bar.txt")?;
    ///
    ///     let mut chain = foo_file.chain(bar_file);
    ///     let (foo_file, bar_file) = chain.get_mut();
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "more_io_inner_methods", since = "1.20.0")]
    pub fn get_mut(&mut self) -> (&mut T, &mut U) {
        (&mut self.first, &mut self.second)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: Read, U: Read> Read for Chain<T, U> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        if !self.done_first {
            match self.first.read(buf)? {
                0 if !buf.is_empty() => self.done_first = true,
                n => return Ok(n),
            }
        }
        self.second.read(buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        if !self.done_first {
            match self.first.read_vectored(bufs)? {
                0 if bufs.iter().any(|b| !b.is_empty()) => self.done_first = true,
                n => return Ok(n),
            }
        }
        self.second.read_vectored(bufs)
    }

    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.first.is_read_vectored() || self.second.is_read_vectored()
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        let mut read = 0;
        if !self.done_first {
            read += self.first.read_to_end(buf)?;
            self.done_first = true;
        }
        read += self.second.read_to_end(buf)?;
        Ok(read)
    }

    // We don't override `read_to_string` here because an UTF-8 sequence could
    // be split between the two parts of the chain

    fn read_buf(&mut self, mut buf: BorrowedCursor<'_>) -> Result<()> {
        if buf.capacity() == 0 {
            return Ok(());
        }

        if !self.done_first {
            let old_len = buf.written();
            self.first.read_buf(buf.reborrow())?;

            if buf.written() != old_len {
                return Ok(());
            } else {
                self.done_first = true;
            }
        }
        self.second.read_buf(buf)
    }
}

#[stable(feature = "chain_bufread", since = "1.9.0")]
impl<T: BufRead, U: BufRead> BufRead for Chain<T, U> {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        if !self.done_first {
            match self.first.fill_buf()? {
                buf if buf.is_empty() => self.done_first = true,
                buf => return Ok(buf),
            }
        }
        self.second.fill_buf()
    }

    fn consume(&mut self, amt: usize) {
        if !self.done_first { self.first.consume(amt) } else { self.second.consume(amt) }
    }

    fn read_until(&mut self, byte: u8, buf: &mut Vec<u8>) -> Result<usize> {
        let mut read = 0;
        if !self.done_first {
            let n = self.first.read_until(byte, buf)?;
            read += n;

            match buf.last() {
                Some(b) if *b == byte && n != 0 => return Ok(read),
                _ => self.done_first = true,
            }
        }
        read += self.second.read_until(byte, buf)?;
        Ok(read)
    }

    // We don't override `read_line` here because an UTF-8 sequence could be
    // split between the two parts of the chain
}

impl<T, U> SizeHint for Chain<T, U> {
    #[inline]
    fn lower_bound(&self) -> usize {
        SizeHint::lower_bound(&self.first) + SizeHint::lower_bound(&self.second)
    }

    #[inline]
    fn upper_bound(&self) -> Option<usize> {
        match (SizeHint::upper_bound(&self.first), SizeHint::upper_bound(&self.second)) {
            (Some(first), Some(second)) => first.checked_add(second),
            _ => None,
        }
    }
}

/// 限制從底層讀取器讀取位元組的讀取器介面卡。
///
/// 此結構體通常透過在讀取器上呼叫 [`take`] 來建立。
/// 更多詳細資訊請參閱 [`take`] 的文件。
///
/// [`take`]: Read::take
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
pub struct Take<T> {
    inner: T,
    len: u64,
    limit: u64,
}

impl<T> Take<T> {
    /// 回傳此實體在回傳 EOF 之前可以讀取的位元組數。
    ///
    /// # 注意
    ///
    /// 如果底層 [`Read`] 實體到達 EOF，此實體可能在讀取的位元組數
    /// 少於此方法所示的情況下到達 `EOF`。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let f = File::open("foo.txt")?;
    ///
    ///     // read at most five bytes
    ///     let handle = f.take(5);
    ///
    ///     println!("limit: {}", handle.limit());
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn limit(&self) -> u64 {
        self.limit
    }

    /// 回傳到目前為止已讀取的位元組數。
    #[unstable(feature = "seek_io_take_position", issue = "97227")]
    pub fn position(&self) -> u64 {
        self.len - self.limit
    }

    /// 設定此實體在回傳 EOF 之前可以讀取的位元組數。這與建立一個新的 `Take` 實體相同，
    /// 因此呼叫此方法時，已讀取的位元組數和先前的限制值都不重要。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let f = File::open("foo.txt")?;
    ///
    ///     // read at most five bytes
    ///     let mut handle = f.take(5);
    ///     handle.set_limit(10);
    ///
    ///     assert_eq!(handle.limit(), 10);
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "take_set_limit", since = "1.27.0")]
    pub fn set_limit(&mut self, limit: u64) {
        self.len = limit;
        self.limit = limit;
    }

    /// 消耗 `Take`，回傳被包裝的讀取器。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut file = File::open("foo.txt")?;
    ///
    ///     let mut buffer = [0; 5];
    ///     let mut handle = file.take(5);
    ///     handle.read(&mut buffer)?;
    ///
    ///     let file = handle.into_inner();
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "io_take_into_inner", since = "1.15.0")]
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// 取得底層讀取器的參照。
    ///
    /// 應注意避免修改底層讀取器的內部 I/O 狀態，
    /// 因為這樣做可能會破壞此 `Take` 的內部限制。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut file = File::open("foo.txt")?;
    ///
    ///     let mut buffer = [0; 5];
    ///     let mut handle = file.take(5);
    ///     handle.read(&mut buffer)?;
    ///
    ///     let file = handle.get_ref();
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "more_io_inner_methods", since = "1.20.0")]
    pub fn get_ref(&self) -> &T {
        &self.inner
    }

    /// 取得底層讀取器的可變參照。
    ///
    /// 應注意避免修改底層讀取器的內部 I/O 狀態，
    /// 因為這樣做可能會破壞此 `Take` 的內部限制。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::io;
    /// use std::io::prelude::*;
    /// use std::fs::File;
    ///
    /// fn main() -> io::Result<()> {
    ///     let mut file = File::open("foo.txt")?;
    ///
    ///     let mut buffer = [0; 5];
    ///     let mut handle = file.take(5);
    ///     handle.read(&mut buffer)?;
    ///
    ///     let file = handle.get_mut();
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "more_io_inner_methods", since = "1.20.0")]
    pub fn get_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: Read> Read for Take<T> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        // Don't call into inner reader at all at EOF because it may still block
        if self.limit == 0 {
            return Ok(0);
        }

        let max = cmp::min(buf.len() as u64, self.limit) as usize;
        let n = self.inner.read(&mut buf[..max])?;
        assert!(n as u64 <= self.limit, "number of read bytes exceeds limit");
        self.limit -= n as u64;
        Ok(n)
    }

    fn read_buf(&mut self, mut buf: BorrowedCursor<'_>) -> Result<()> {
        // Don't call into inner reader at all at EOF because it may still block
        if self.limit == 0 {
            return Ok(());
        }

        if self.limit < buf.capacity() as u64 {
            // The condition above guarantees that `self.limit` fits in `usize`.
            let limit = self.limit as usize;

            let extra_init = cmp::min(limit, buf.init_mut().len());

            // SAFETY: no uninit data is written to ibuf
            let ibuf = unsafe { &mut buf.as_mut()[..limit] };

            let mut sliced_buf: BorrowedBuf<'_> = ibuf.into();

            // SAFETY: extra_init bytes of ibuf are known to be initialized
            unsafe {
                sliced_buf.set_init(extra_init);
            }

            let mut cursor = sliced_buf.unfilled();
            let result = self.inner.read_buf(cursor.reborrow());

            let new_init = cursor.init_mut().len();
            let filled = sliced_buf.len();

            // cursor / sliced_buf / ibuf must drop here

            unsafe {
                // SAFETY: filled bytes have been filled and therefore initialized
                buf.advance_unchecked(filled);
                // SAFETY: new_init bytes of buf's unfilled buffer have been initialized
                buf.set_init(new_init);
            }

            self.limit -= filled as u64;

            result
        } else {
            let written = buf.written();
            let result = self.inner.read_buf(buf.reborrow());
            self.limit -= (buf.written() - written) as u64;
            result
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: BufRead> BufRead for Take<T> {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        // Don't call into inner reader at all at EOF because it may still block
        if self.limit == 0 {
            return Ok(&[]);
        }

        let buf = self.inner.fill_buf()?;
        let cap = cmp::min(buf.len() as u64, self.limit) as usize;
        Ok(&buf[..cap])
    }

    fn consume(&mut self, amt: usize) {
        // Don't let callers reset the limit by passing an overlarge value
        let amt = cmp::min(amt as u64, self.limit) as usize;
        self.limit -= amt as u64;
        self.inner.consume(amt);
    }
}

impl<T> SizeHint for Take<T> {
    #[inline]
    fn lower_bound(&self) -> usize {
        cmp::min(SizeHint::lower_bound(&self.inner) as u64, self.limit) as usize
    }

    #[inline]
    fn upper_bound(&self) -> Option<usize> {
        match SizeHint::upper_bound(&self.inner) {
            Some(upper_bound) => Some(cmp::min(upper_bound as u64, self.limit) as usize),
            None => self.limit.try_into().ok(),
        }
    }
}

#[stable(feature = "seek_io_take", since = "1.89.0")]
impl<T: Seek> Seek for Take<T> {
    fn seek(&mut self, pos: SeekFrom) -> Result<u64> {
        let new_position = match pos {
            SeekFrom::Start(v) => Some(v),
            SeekFrom::Current(v) => self.position().checked_add_signed(v),
            SeekFrom::End(v) => self.len.checked_add_signed(v),
        };
        let new_position = match new_position {
            Some(v) if v <= self.len => v,
            _ => return Err(ErrorKind::InvalidInput.into()),
        };
        while new_position != self.position() {
            if let Some(offset) = new_position.checked_signed_diff(self.position()) {
                self.inner.seek_relative(offset)?;
                self.limit = self.limit.wrapping_sub(offset as u64);
                break;
            }
            let offset = if new_position > self.position() { i64::MAX } else { i64::MIN };
            self.inner.seek_relative(offset)?;
            self.limit = self.limit.wrapping_sub(offset as u64);
        }
        Ok(new_position)
    }

    fn stream_len(&mut self) -> Result<u64> {
        Ok(self.len)
    }

    fn stream_position(&mut self) -> Result<u64> {
        Ok(self.position())
    }

    fn seek_relative(&mut self, offset: i64) -> Result<()> {
        if !self.position().checked_add_signed(offset).is_some_and(|p| p <= self.len) {
            return Err(ErrorKind::InvalidInput.into());
        }
        self.inner.seek_relative(offset)?;
        self.limit = self.limit.wrapping_sub(offset as u64);
        Ok(())
    }
}

/// 讀取器的 `u8` 值的疊代器。
///
/// 此結構體通常透過在讀取器上呼叫 [`bytes`] 來建立。
/// 更多詳細資訊請參閱 [`bytes`] 的文件。
///
/// [`bytes`]: Read::bytes
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
pub struct Bytes<R> {
    inner: R,
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<R: Read> Iterator for Bytes<R> {
    type Item = Result<u8>;

    // Not `#[inline]`. This function gets inlined even without it, but having
    // the inline annotation can result in worse code generation. See #116785.
    fn next(&mut self) -> Option<Result<u8>> {
        SpecReadByte::spec_read_byte(&mut self.inner)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        SizeHint::size_hint(&self.inner)
    }
}

/// For the specialization of `Bytes::next`.
trait SpecReadByte {
    fn spec_read_byte(&mut self) -> Option<Result<u8>>;
}

impl<R> SpecReadByte for R
where
    Self: Read,
{
    #[inline]
    default fn spec_read_byte(&mut self) -> Option<Result<u8>> {
        inlined_slow_read_byte(self)
    }
}

/// Reads a single byte in a slow, generic way. This is used by the default
/// `spec_read_byte`.
#[inline]
fn inlined_slow_read_byte<R: Read>(reader: &mut R) -> Option<Result<u8>> {
    let mut byte = 0;
    loop {
        return match reader.read(slice::from_mut(&mut byte)) {
            Ok(0) => None,
            Ok(..) => Some(Ok(byte)),
            Err(ref e) if e.is_interrupted() => continue,
            Err(e) => Some(Err(e)),
        };
    }
}

// Used by `BufReader::spec_read_byte`, for which the `inline(never)` is
// important.
#[inline(never)]
fn uninlined_slow_read_byte<R: Read>(reader: &mut R) -> Option<Result<u8>> {
    inlined_slow_read_byte(reader)
}

trait SizeHint {
    fn lower_bound(&self) -> usize;

    fn upper_bound(&self) -> Option<usize>;

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.lower_bound(), self.upper_bound())
    }
}

impl<T: ?Sized> SizeHint for T {
    #[inline]
    default fn lower_bound(&self) -> usize {
        0
    }

    #[inline]
    default fn upper_bound(&self) -> Option<usize> {
        None
    }
}

impl<T> SizeHint for &mut T {
    #[inline]
    fn lower_bound(&self) -> usize {
        SizeHint::lower_bound(*self)
    }

    #[inline]
    fn upper_bound(&self) -> Option<usize> {
        SizeHint::upper_bound(*self)
    }
}

impl<T> SizeHint for Box<T> {
    #[inline]
    fn lower_bound(&self) -> usize {
        SizeHint::lower_bound(&**self)
    }

    #[inline]
    fn upper_bound(&self) -> Option<usize> {
        SizeHint::upper_bound(&**self)
    }
}

impl SizeHint for &[u8] {
    #[inline]
    fn lower_bound(&self) -> usize {
        self.len()
    }

    #[inline]
    fn upper_bound(&self) -> Option<usize> {
        Some(self.len())
    }
}

/// 在特定位元組上分割 `BufRead` 實體內容的疊代器。
///
/// 此結構體通常透過在 `BufRead` 上呼叫 [`split`] 來建立。
/// 更多詳細資訊請參閱 [`split`] 的文件。
///
/// [`split`]: BufRead::split
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
pub struct Split<B> {
    buf: B,
    delim: u8,
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<B: BufRead> Iterator for Split<B> {
    type Item = Result<Vec<u8>>;

    fn next(&mut self) -> Option<Result<Vec<u8>>> {
        let mut buf = Vec::new();
        match self.buf.read_until(self.delim, &mut buf) {
            Ok(0) => None,
            Ok(_n) => {
                if buf[buf.len() - 1] == self.delim {
                    buf.pop();
                }
                Some(Ok(buf))
            }
            Err(e) => Some(Err(e)),
        }
    }
}

/// `BufRead` 實體各行的疊代器。
///
/// 此結構體通常透過在 `BufRead` 上呼叫 [`lines`] 來建立。
/// 更多詳細資訊請參閱 [`lines`] 的文件。
///
/// [`lines`]: BufRead::lines
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
#[cfg_attr(not(test), rustc_diagnostic_item = "IoLines")]
pub struct Lines<B> {
    buf: B,
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<B: BufRead> Iterator for Lines<B> {
    type Item = Result<String>;

    fn next(&mut self) -> Option<Result<String>> {
        let mut buf = String::new();
        match self.buf.read_line(&mut buf) {
            Ok(0) => None,
            Ok(_n) => {
                if buf.ends_with('\n') {
                    buf.pop();
                    if buf.ends_with('\r') {
                        buf.pop();
                    }
                }
                Some(Ok(buf))
            }
            Err(e) => Some(Err(e)),
        }
    }
}
