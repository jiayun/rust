//! SGX 特定的通用 I/O 原語擴充功能
//!
//! SGX 檔案描述符的行為與 Unix 檔案描述符不同。詳情請參閱
//! [`TryIntoRawFd`][TryIntoRawFd] 的說明。
#![unstable(feature = "sgx_platform", issue = "56975")]

use crate::net;
pub use crate::sys::abi::usercalls::raw::Fd as RawFd;
use crate::sys::{self, AsInner, FromInner, IntoInner, TryIntoInner};

/// 從底層物件提取原始 SGX 檔案描述符的特徵。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub trait AsRawFd {
    /// 提取原始檔案描述符。
    ///
    /// 此方法**不會**將原始檔案描述符的所有權傳遞給呼叫者。
    /// 描述符僅在原始物件尚未被銷毀時才保證有效。
    #[unstable(feature = "sgx_platform", issue = "56975")]
    fn as_raw_fd(&self) -> RawFd;
}

/// 表達從原始檔案描述符建構物件能力的特徵。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub trait FromRawFd {
    /// 包含 `Self` 相關元資料的關聯型別。
    type Metadata: Default;

    /// 從給定的原始檔案描述符和元資料建構 `Self` 的新實例。
    ///
    /// 此函式通常用於**消耗**指定檔案描述符的所有權。以這種方式使用時，
    /// 回傳的物件將負責在其超出作用域時關閉它。
    ///
    /// 然而，消耗所有權並非嚴格要求。若需要嚴格消耗所有權的 API，
    /// 請使用 [`From<OwnedFd>::from`] 的實作。
    ///
    /// # Safety
    ///
    /// 傳入的 `fd` 必須是[擁有的檔案描述符][io-safety]；
    /// 特別是，它必須是開啟的。
    // FIXME: say something about `metadata`.
    ///
    /// [io-safety]: io#io-safety
    #[unstable(feature = "sgx_platform", issue = "56975")]
    unsafe fn from_raw_fd(fd: RawFd, metadata: Self::Metadata) -> Self;
}

/// 表達消耗物件並取得其原始檔案描述符所有權能力的特徵。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub trait TryIntoRawFd: Sized {
    /// 消耗此物件，若該物件未被複製，則回傳底層的原始檔案描述符。
    ///
    /// 此函式將底層檔案描述符的**所有權轉移**給呼叫者。呼叫者隨後成為
    /// 該檔案描述符的唯一擁有者，必須在不再需要時關閉該描述符。
    ///
    /// 與其他平台不同，在 SGX 上，檔案描述符由物件的所有複製品共享。
    /// 為避免競態條件，此函式僅在對最後一個複製品呼叫時才回傳 `Ok`。
    #[unstable(feature = "sgx_platform", issue = "56975")]
    fn try_into_raw_fd(self) -> Result<RawFd, Self>;
}

impl AsRawFd for net::TcpStream {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        *self.as_inner().as_inner().as_inner().as_inner()
    }
}

impl AsRawFd for net::TcpListener {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        *self.as_inner().as_inner().as_inner().as_inner()
    }
}

/// `TcpStream` 的元資料。
#[derive(Debug, Clone, Default)]
#[unstable(feature = "sgx_platform", issue = "56975")]
pub struct TcpStreamMetadata {
    /// TCP 串流的本地位址
    pub local_addr: Option<String>,
    /// TCP 串流的遠端位址
    pub peer_addr: Option<String>,
}

impl FromRawFd for net::TcpStream {
    type Metadata = TcpStreamMetadata;

    #[inline]
    unsafe fn from_raw_fd(fd: RawFd, metadata: Self::Metadata) -> net::TcpStream {
        let fd = sys::fd::FileDesc::from_inner(fd);
        let socket = sys::net::Socket::from_inner((fd, metadata.local_addr));
        net::TcpStream::from_inner(sys::net::TcpStream::from_inner((socket, metadata.peer_addr)))
    }
}

/// `TcpListener` 的元資料。
#[derive(Debug, Clone, Default)]
#[unstable(feature = "sgx_platform", issue = "56975")]
pub struct TcpListenerMetadata {
    /// TCP 監聽器的本地位址
    pub local_addr: Option<String>,
}

impl FromRawFd for net::TcpListener {
    type Metadata = TcpListenerMetadata;

    #[inline]
    unsafe fn from_raw_fd(fd: RawFd, metadata: Self::Metadata) -> net::TcpListener {
        let fd = sys::fd::FileDesc::from_inner(fd);
        let socket = sys::net::Socket::from_inner((fd, metadata.local_addr));
        net::TcpListener::from_inner(sys::net::TcpListener::from_inner(socket))
    }
}

impl TryIntoRawFd for net::TcpStream {
    #[inline]
    fn try_into_raw_fd(self) -> Result<RawFd, Self> {
        let (socket, peer_addr) = self.into_inner().into_inner();
        match socket.try_into_inner() {
            Ok(fd) => Ok(fd.into_inner()),
            Err(socket) => {
                let sys = sys::net::TcpStream::from_inner((socket, peer_addr));
                Err(net::TcpStream::from_inner(sys))
            }
        }
    }
}

impl TryIntoRawFd for net::TcpListener {
    #[inline]
    fn try_into_raw_fd(self) -> Result<RawFd, Self> {
        match self.into_inner().into_inner().try_into_inner() {
            Ok(fd) => Ok(fd.into_inner()),
            Err(socket) => {
                let sys = sys::net::TcpListener::from_inner(socket);
                Err(net::TcpListener::from_inner(sys))
            }
        }
    }
}
