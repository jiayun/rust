//! TCP/UDP 通訊的網路原語。
//!
//! 此模組提供傳輸控制協議（TCP）和使用者資料報協議（UDP）的網路功能，
//! 以及 IP 位址和 socket 位址的型別，以及與網路屬性相關的函式。
//!
//! # 組織
//!
//! * [`TcpListener`] 和 [`TcpStream`] 提供透過 TCP 進行通訊的功能
//! * [`UdpSocket`] 提供透過 UDP 進行通訊的功能
//! * [`IpAddr`] 表示 IPv4 或 IPv6 的 IP 位址；[`Ipv4Addr`] 和
//!   [`Ipv6Addr`] 分別是 IPv4 和 IPv6 位址
//! * [`SocketAddr`] 表示 IPv4 或 IPv6 的 socket 位址；[`SocketAddrV4`]
//!   和 [`SocketAddrV6`] 分別是 IPv4 和 IPv6 的 socket 位址
//! * [`ToSocketAddrs`] 是一個 trait，用於在與 [`TcpListener`]、[`TcpStream`] 或 [`UdpSocket`]
//!   等網路物件互動時進行通用位址解析
//! * 其他型別是此模組中各種方法的回傳或參數型別
//!
//! Rust 在可能的情況下，預設會停用 socket 物件繼承至子行程。例如，
//! 在 UNIX 系統上使用 `CLOEXEC` 旗標，或在 Windows 上使用 `HANDLE_FLAG_INHERIT` 旗標。

#![stable(feature = "rust1", since = "1.0.0")]

#[stable(feature = "rust1", since = "1.0.0")]
pub use core::net::AddrParseError;

#[unstable(feature = "gethostname", issue = "135142")]
pub use self::hostname::hostname;
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::ip_addr::{IpAddr, Ipv4Addr, Ipv6Addr, Ipv6MulticastScope};
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::socket_addr::{SocketAddr, SocketAddrV4, SocketAddrV6, ToSocketAddrs};
#[unstable(feature = "tcplistener_into_incoming", issue = "88373")]
pub use self::tcp::IntoIncoming;
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::tcp::{Incoming, TcpListener, TcpStream};
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::udp::UdpSocket;

mod hostname;
mod ip_addr;
mod socket_addr;
mod tcp;
#[cfg(test)]
pub(crate) mod test;
mod udp;

/// 可傳遞給 [`TcpStream::shutdown`] 方法的可能值。
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[stable(feature = "rust1", since = "1.0.0")]
pub enum Shutdown {
    /// [`TcpStream`] 的讀取部分應被關閉。
    ///
    /// 所有目前被阻塞的和未來的[讀取][reads]將回傳 <code>[Ok]\(0)</code>。
    ///
    /// [reads]: crate::io::Read "io::Read"
    #[stable(feature = "rust1", since = "1.0.0")]
    Read,
    /// [`TcpStream`] 的寫入部分應被關閉。
    ///
    /// 所有目前被阻塞的和未來的[寫入][writes]將回傳錯誤。
    ///
    /// [writes]: crate::io::Write "io::Write"
    #[stable(feature = "rust1", since = "1.0.0")]
    Write,
    /// [`TcpStream`] 的讀取和寫入部分都應被關閉。
    ///
    /// 詳見 [`Shutdown::Read`] 和 [`Shutdown::Write`]。
    #[stable(feature = "rust1", since = "1.0.0")]
    Both,
}
