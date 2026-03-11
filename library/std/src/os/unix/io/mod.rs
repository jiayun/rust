//! 一般 I/O 基礎型別的 Unix 特定擴充。
//!
//! 與原始指標一樣，原始檔案描述子指向具有動態生命週期的資源，
//! 若它們的生命週期超過所指向的資源則可能懸空，
//! 或若從無效值建立則可能被偽造。
//!
//! 此模組提供三種型別用於表示檔案描述子，
//! 具有不同的所有權屬性：原始、借用和擁有，
//! 類似於用於表示指標的型別。這些型別反映了 Unix 上
//! [I/O 安全性][io-safety] 的概念。
//!
//! | 型別               | 類比於 |
//! | ------------------ | ------------ |
//! | [`RawFd`]          | `*const _`   |
//! | [`BorrowedFd<'a>`] | `&'a Arc<_>` |
//! | [`OwnedFd`]        | `Arc<_>`     |
//!
//! 與原始指標類似，`RawFd` 值是基礎型別值。在新程式碼中，
//! 應將對其執行 I/O 視為不安全（類比於對其解參照）。
//! Rust 並非始終提供此指引，因此 Rust 生態系統中的現有程式碼
//! 通常不會將 `RawFd` 的使用標記為 unsafe。
//! 建議函式庫進行遷移，
//! 可透過在解參照 `RawFd` 值的 API 中加入 `unsafe`，
//! 或改用 `BorrowedFd` 或 `OwnedFd`。
//!
//! 對借用/擁有檔案描述子使用 `Arc` 可能令人驚訝。Unix 檔案描述子
//! 僅是對稱為「開放檔案描述」的內部核心物件的參照，而同一個
//! 開放檔案描述可以被多個檔案描述子參照（例如使用 `dup` 時）。
//! 檔案中的偏移量等狀態在參照同一個開放檔案描述的所有檔案描述子間共享，
//! 核心內部進行參照計數，只有在所有參照它的檔案描述子都關閉後才關閉
//! 底層資源。這就是為什麼 `Arc`（而非 `Box`）是「擁有」檔案描述子
//! 最接近的 Rust 類比。
//!
//! 與參照類似，`BorrowedFd` 值與生命週期綁定，以確保
//! 它們不會超過所指向資源的生命週期。這些是安全可使用的。
//! `BorrowedFd` 值可以在 API 中使用，提供除以下系統呼叫之外的安全存取：
//!
//!  - `close`，因為這會在不結束檔案描述子生命週期的情況下
//!    結束資源的動態生命週期。（等同於：
//!    `&Arc<_>` 無法被 `drop`。）
//!
//!  - 第二個引數的 `dup2`/`dup3`，因為此引數
//!    會被關閉並分配新資源，這可能破壞
//!    使用該檔案描述子的其他程式碼的假設。
//!
//! `BorrowedFd` 值可以在提供安全存取 `dup` 系統呼叫的 API 中使用，因此
//! 使用 `OwnedFd` 的程式碼無法假設對底層開放檔案描述具有獨佔存取權。
//! （等同於：`&Arc` 可以在提供安全存取 `clone` 的 API 中使用，因此
//! 使用 `Arc` 的程式碼無法假設參照計數為 1。）
//!
//! `BorrowedFd` 值也可以與 `mmap` 一起使用，因為 `mmap` 使用
//! 提供的檔案描述子的方式類似於 `dup`，且不需要
//! 傳遞給它的 `BorrowedFd` 在結果映射的生命週期內存活。
//! 話雖如此，`mmap` 因其他原因而不安全：它操作原始
//! 指標，若底層儲存被修改則可能具有未定義行為。
//! 修改可能來自其他行程，或若 API 提供 `BorrowedFd` 存取則來自同一行程，
//! 因為如前所述，`BorrowedFd` 值可以在提供安全存取任何
//! 系統呼叫的 API 中使用。因此，使用 `mmap` 並呈現安全 API 的程式碼必須
//! 完全負責確保安全的 Rust 程式碼無法透過它引發未定義行為。
//!
//! 與 `Arc` 類似，`OwnedFd` 值在概念上擁有對所指向資源的一個參照，
//! 並在被 drop 時減少參照計數（透過呼叫 `close`）。
//! 當參照計數達到 0 時，底層開放檔案描述將被核心釋放。
//!
//! 關於 I/O 安全性的一般說明，請參見 [`io` 模組文件][io-safety]。
//!
//! ## `/proc/self/mem` 及類似 OS 功能
//!
//! 某些平台有特殊檔案，例如 `/proc/self/mem`，
//! 提供對行程記憶體的讀寫存取。這類讀寫發生在 Rust 編譯器的控制範圍之外，
//! 因此不符合 Rust 的記憶體安全保證。
//!
//! 這並不意味著所有可能允許開啟並讀寫 `/proc/self/mem` 的 API
//! 都必須是 `unsafe` 的。Rust 的安全保證
//! 只涵蓋程式本身能做的事，而不涵蓋程式外部實體對它所做的事。
//! `/proc/self/mem` 被視為此類外部實體，
//! 連同 `/proc/self/fd/*`、偵錯介面以及能實體存取硬體的人員。
//! 即使在程式控制外部實體的情況下也是如此。
//!
//! 若您希望全面防止程式向外聯繫並導致外部實體回頭違反記憶體安全，
//! 則需要使用*沙盒機制*，這超出了 `std` 的範疇。
//!
//! [`BorrowedFd<'a>`]: crate::os::unix::io::BorrowedFd
//! [io-safety]: crate::io#io-safety

#![stable(feature = "rust1", since = "1.0.0")]

use crate::io::{self, Stderr, StderrLock, Stdin, StdinLock, Stdout, StdoutLock, Write};
#[stable(feature = "rust1", since = "1.0.0")]
pub use crate::os::fd::*;
#[allow(unused_imports)] // not used on all targets
use crate::sys::cvt;

// Tests for this module
#[cfg(test)]
mod tests;

#[unstable(feature = "stdio_swap", issue = "150667")]
pub trait StdioExt: crate::sealed::Sealed {
    /// 將 stdio 檔案描述子重定向以指向 `fd` 底層的檔案描述。
    ///
    /// Rust std::io 寫入緩衝區（若有的話）將被刷新，但其他執行環境
    /// （例如 C stdio）或取得檔案描述子複製的函式庫
    /// 不會感知到此變更。
    ///
    /// # 平台特定行為
    ///
    /// 目前此功能使用以下實作：
    ///
    /// - wasip1 上使用 `fd_renumber`
    /// - 大多數 Unix 上使用 `dup2`
    ///
    /// [currently]: crate::io#platform-specific-behavior
    ///
    /// ```
    /// #![feature(stdio_swap)]
    /// use std::io::{self, Read, Write};
    /// use std::os::unix::io::StdioExt;
    ///
    /// fn main() -> io::Result<()> {
    ///    let (reader, mut writer) = io::pipe()?;
    ///    let mut stdin = io::stdin();
    ///    stdin.set_fd(reader)?;
    ///    writer.write_all(b"Hello, world!")?;
    ///    let mut buffer = vec![0; 13];
    ///    assert_eq!(stdin.read(&mut buffer)?, 13);
    ///    assert_eq!(&buffer, b"Hello, world!");
    ///    Ok(())
    /// }
    /// ```
    fn set_fd<T: Into<OwnedFd>>(&mut self, fd: T) -> io::Result<()>;

    /// 重定向 stdio 檔案描述子，並回傳一個
    /// 由先前檔案描述支援的新 `OwnedFd`。
    ///
    /// 詳情請參見 [`set_fd()`]。
    ///
    /// [`set_fd()`]: StdioExt::set_fd
    fn replace_fd<T: Into<OwnedFd>>(&mut self, replace_with: T) -> io::Result<OwnedFd>;

    /// 將 stdio 檔案描述子重定向到空裝置（`/dev/null`），
    /// 並回傳一個由先前檔案描述支援的新 `OwnedFd`。
    ///
    /// 透過 stdio 傳遞結構化資料的程式可以在 `main()` 的早期使用此函式
    /// 提取 fd，將其視為其他 I/O 型別（`File`、`UnixStream` 等），
    /// 應用自訂緩衝或避免程式後續 stdio 使用的干擾。
    ///
    /// 其他詳情請參見 [`set_fd()`]。
    ///
    /// [`set_fd()`]: StdioExt::set_fd
    fn take_fd(&mut self) -> io::Result<OwnedFd>;
}

macro io_ext_impl($stdio_ty:ty, $stdio_lock_ty:ty, $writer:literal) {
    #[unstable(feature = "stdio_swap", issue = "150667")]
    impl StdioExt for $stdio_ty {
        fn set_fd<T: Into<OwnedFd>>(&mut self, fd: T) -> io::Result<()> {
            self.lock().set_fd(fd)
        }

        fn take_fd(&mut self) -> io::Result<OwnedFd> {
            self.lock().take_fd()
        }

        fn replace_fd<T: Into<OwnedFd>>(&mut self, replace_with: T) -> io::Result<OwnedFd> {
            self.lock().replace_fd(replace_with)
        }
    }

    #[unstable(feature = "stdio_swap", issue = "150667")]
    impl StdioExt for $stdio_lock_ty {
        fn set_fd<T: Into<OwnedFd>>(&mut self, fd: T) -> io::Result<()> {
            #[cfg($writer)]
            self.flush()?;
            replace_stdio_fd(self.as_fd(), fd.into())
        }

        fn take_fd(&mut self) -> io::Result<OwnedFd> {
            let null = null_fd()?;
            let cloned = self.as_fd().try_clone_to_owned()?;
            self.set_fd(null)?;
            Ok(cloned)
        }

        fn replace_fd<T: Into<OwnedFd>>(&mut self, replace_with: T) -> io::Result<OwnedFd> {
            let cloned = self.as_fd().try_clone_to_owned()?;
            self.set_fd(replace_with)?;
            Ok(cloned)
        }
    }
}

io_ext_impl!(Stdout, StdoutLock<'_>, true);
io_ext_impl!(Stdin, StdinLock<'_>, false);
io_ext_impl!(Stderr, StderrLock<'_>, true);

fn null_fd() -> io::Result<OwnedFd> {
    let null_dev = crate::fs::OpenOptions::new().read(true).write(true).open("/dev/null")?;
    Ok(null_dev.into())
}

/// 以 `other` 的檔案描述子取代底層檔案描述子。
/// 不設定 CLOEXEC。
fn replace_stdio_fd(this: BorrowedFd<'_>, other: OwnedFd) -> io::Result<()> {
    cfg_select! {
        all(target_os = "wasi", target_env = "p1") => {
            cvt(unsafe { libc::__wasilibc_fd_renumber(other.as_raw_fd(), this.as_raw_fd()) }).map(|_| ())
        }
        not(any(
            target_arch = "wasm32",
            target_os = "hermit",
            target_os = "trusty",
            target_os = "motor"
        )) => {
            cvt(unsafe {libc::dup2(other.as_raw_fd(), this.as_raw_fd())}).map(|_| ())
        }
        _ => {
            let _ = (this, other);
            Err(io::Error::UNSUPPORTED_PLATFORM)
        }
    }
}
