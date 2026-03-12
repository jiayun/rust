//! socket 位址的 Linux 和 Android 特定擴充。

use crate::os::unix::net::SocketAddr;
use crate::sealed::Sealed;

/// [`SocketAddr`] 的平台特定擴充。
#[stable(feature = "unix_socket_abstract", since = "1.70.0")]
pub trait SocketAddrExt: Sealed {
    /// 在抽象命名空間中建立 Unix socket 位址。
    ///
    /// 抽象命名空間是 Linux 特有的擴充，允許 Unix socket 在不於檔案系統中建立項目的情況下進行綁定。
    /// 抽象 socket 不受檔案系統佈局或權限的影響，
    /// 且 socket 關閉時無需任何清理工作。
    ///
    /// 抽象 socket 位址名稱可包含任何位元組，包括零位元組。
    ///
    /// # 錯誤
    ///
    /// 若名稱長度超過 `SUN_LEN - 1`，則回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::os::unix::net::{UnixListener, SocketAddr};
    /// #[cfg(target_os = "linux")]
    /// use std::os::linux::net::SocketAddrExt;
    /// #[cfg(target_os = "android")]
    /// use std::os::android::net::SocketAddrExt;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let addr = SocketAddr::from_abstract_name(b"hidden")?;
    ///     let listener = match UnixListener::bind_addr(&addr) {
    ///         Ok(sock) => sock,
    ///         Err(err) => {
    ///             println!("Couldn't bind: {err:?}");
    ///             return Err(err);
    ///         }
    ///     };
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "unix_socket_abstract", since = "1.70.0")]
    fn from_abstract_name<N>(name: N) -> crate::io::Result<SocketAddr>
    where
        N: AsRef<[u8]>;

    /// 若此位址位於抽象命名空間，則回傳其內容。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::os::unix::net::{UnixListener, SocketAddr};
    /// #[cfg(target_os = "linux")]
    /// use std::os::linux::net::SocketAddrExt;
    /// #[cfg(target_os = "android")]
    /// use std::os::android::net::SocketAddrExt;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let name = b"hidden";
    ///     let name_addr = SocketAddr::from_abstract_name(name)?;
    ///     let socket = UnixListener::bind_addr(&name_addr)?;
    ///     let local_addr = socket.local_addr().expect("Couldn't get local address");
    ///     assert_eq!(local_addr.as_abstract_name(), Some(&name[..]));
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "unix_socket_abstract", since = "1.70.0")]
    fn as_abstract_name(&self) -> Option<&[u8]>;
}
