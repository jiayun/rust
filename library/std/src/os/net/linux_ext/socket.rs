//! Linux 和 Android 特定的 socket 功能。

use crate::io;
use crate::os::unix::net;
use crate::sealed::Sealed;
use crate::sys::AsInner;

/// `AF_UNIX` socket [`UnixDatagram`][net::UnixDatagram] 和 [`UnixStream`][net::UnixStream] 的 Linux 特定功能。
#[unstable(feature = "unix_socket_ancillary_data", issue = "76915")]
pub trait UnixSocketExt: Sealed {
    /// 查詢 socket 選項 `SO_PASSCRED` 的目前設定。
    #[unstable(feature = "unix_socket_ancillary_data", issue = "76915")]
    fn passcred(&self) -> io::Result<bool>;

    /// 啟用或停用 socket 選項 `SO_PASSCRED`。
    ///
    /// 此選項允許發送行程的憑證以控制訊息的形式在 [`AncillaryData`][net::AncillaryData] 中接收。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(unix_socket_ancillary_data)]
    /// #[cfg(target_os = "linux")]
    /// use std::os::linux::net::UnixSocketExt;
    /// #[cfg(target_os = "android")]
    /// use std::os::android::net::UnixSocketExt;
    /// use std::os::unix::net::UnixDatagram;
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let sock = UnixDatagram::unbound()?;
    ///     sock.set_passcred(true).expect("set_passcred failed");
    ///     Ok(())
    /// }
    /// ```
    #[unstable(feature = "unix_socket_ancillary_data", issue = "76915")]
    fn set_passcred(&self, passcred: bool) -> io::Result<()>;
}

#[unstable(feature = "unix_socket_ancillary_data", issue = "76915")]
impl UnixSocketExt for net::UnixDatagram {
    fn passcred(&self) -> io::Result<bool> {
        self.as_inner().passcred()
    }

    fn set_passcred(&self, passcred: bool) -> io::Result<()> {
        self.as_inner().set_passcred(passcred)
    }
}

#[unstable(feature = "unix_socket_ancillary_data", issue = "76915")]
impl UnixSocketExt for net::UnixStream {
    fn passcred(&self) -> io::Result<bool> {
        self.as_inner().passcred()
    }

    fn set_passcred(&self, passcred: bool) -> io::Result<()> {
        self.as_inner().set_passcred(passcred)
    }
}
