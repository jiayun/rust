//! WASI 特定的網路功能

#![unstable(feature = "wasi_ext", issue = "71213")]

use crate::os::fd::AsRawFd;
use crate::sys::err2io;
use crate::{io, net};

/// [`std::net::TcpListener`][crate::net::TcpListener] 的 WASI 特定擴充。
pub trait TcpListenerExt {
    /// 接受一個 socket 連線。
    ///
    /// 此對應至 `sock_accept` 系統呼叫。
    fn sock_accept(&self, flags: u16) -> io::Result<u32>;
}

impl TcpListenerExt for net::TcpListener {
    fn sock_accept(&self, flags: u16) -> io::Result<u32> {
        unsafe { wasi::sock_accept(self.as_raw_fd() as wasi::Fd, flags).map_err(err2io) }
    }
}
