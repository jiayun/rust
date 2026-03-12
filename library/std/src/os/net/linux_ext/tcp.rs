//! [`std::net`] 模組中基本型別的 Linux 和 Android 特定 TCP 擴充。
//!
//! [`std::net`]: crate::net

use crate::sealed::Sealed;
use crate::sys::AsInner;
#[cfg(target_os = "linux")]
use crate::time::Duration;
use crate::{io, net};

/// [`TcpStream`][net::TcpStream] 的作業系統特定擴充
#[stable(feature = "tcp_quickack", since = "1.89.0")]
pub trait TcpStreamExt: Sealed {
    /// 啟用或停用 `TCP_QUICKACK`。
    ///
    /// 此旗標使 Linux 積極地發送 ACK，而不是延遲發送。
    /// Linux 可能在對 socket 進行進一步操作後重設此旗標。
    ///
    /// 如需更多資訊，請參閱 [`man 7 tcp`](https://man7.org/linux/man-pages/man7/tcp.7.html) 和
    /// [TCP 延遲確認](https://en.wikipedia.org/wiki/TCP_delayed_acknowledgment)。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    /// #[cfg(target_os = "linux")]
    /// use std::os::linux::net::TcpStreamExt;
    /// #[cfg(target_os = "android")]
    /// use std::os::android::net::TcpStreamExt;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///         .expect("Couldn't connect to the server...");
    /// stream.set_quickack(true).expect("set_quickack call failed");
    /// ```
    #[stable(feature = "tcp_quickack", since = "1.89.0")]
    fn set_quickack(&self, quickack: bool) -> io::Result<()>;

    /// 取得此 socket 上 `TCP_QUICKACK` 選項的值。
    ///
    /// 如需更多關於此選項的資訊，請參閱 [`TcpStreamExt::set_quickack`][TcpStreamExt::set_quickack]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    /// #[cfg(target_os = "linux")]
    /// use std::os::linux::net::TcpStreamExt;
    /// #[cfg(target_os = "android")]
    /// use std::os::android::net::TcpStreamExt;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///         .expect("Couldn't connect to the server...");
    /// stream.set_quickack(true).expect("set_quickack call failed");
    /// assert_eq!(stream.quickack().unwrap_or(false), true);
    /// ```
    #[stable(feature = "tcp_quickack", since = "1.89.0")]
    fn quickack(&self) -> io::Result<bool>;

    /// socket 監聽器僅在資料到達時才會被喚醒。
    ///
    /// `accept` 參數設定資料可讀取前的最大延遲，
    /// 以減少沒有資料需要處理的短暫連線數量。
    /// 與其他平台的 `SO_ACCEPTFILTER` 等效功能不同，
    /// 無需在 `listen` 呼叫之後設定它。
    /// 注意，延遲從使用者角度以 Duration 表示，
    /// 呼叫會將其向下捨入至可用 `c_int` 表達的最近秒數。
    ///
    /// 請參閱 [`man 7 tcp`](https://man7.org/linux/man-pages/man7/tcp.7.html)
    ///
    /// # 範例
    ///
    /// ```no run
    /// #![feature(tcp_deferaccept)]
    /// use std::net::TcpStream;
    /// use std::os::linux::net::TcpStreamExt;
    /// use std::time::Duration;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///         .expect("Couldn't connect to the server...");
    /// stream.set_deferaccept(Duration::from_secs(1u64)).expect("set_deferaccept call failed");
    /// ```
    #[unstable(feature = "tcp_deferaccept", issue = "119639")]
    #[cfg(target_os = "linux")]
    fn set_deferaccept(&self, accept: Duration) -> io::Result<()>;

    /// 取得 `TCP_DEFER_ACCEPT` 選項的接受延遲值。
    ///
    /// 如需更多關於此選項的資訊，請參閱 [`TcpStreamExt::set_deferaccept`][TcpStreamExt::set_deferaccept]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(tcp_deferaccept)]
    /// use std::net::TcpStream;
    /// use std::os::linux::net::TcpStreamExt;
    /// use std::time::Duration;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///         .expect("Couldn't connect to the server...");
    /// stream.set_deferaccept(Duration::from_secs(1u64)).expect("set_deferaccept call failed");
    /// assert_eq!(stream.deferaccept().unwrap(), Duration::from_secs(1u64));
    /// ```
    #[unstable(feature = "tcp_deferaccept", issue = "119639")]
    #[cfg(target_os = "linux")]
    fn deferaccept(&self) -> io::Result<Duration>;
}

#[stable(feature = "tcp_quickack", since = "1.89.0")]
impl Sealed for net::TcpStream {}

#[stable(feature = "tcp_quickack", since = "1.89.0")]
impl TcpStreamExt for net::TcpStream {
    fn set_quickack(&self, quickack: bool) -> io::Result<()> {
        self.as_inner().as_inner().set_quickack(quickack)
    }

    fn quickack(&self) -> io::Result<bool> {
        self.as_inner().as_inner().quickack()
    }

    #[cfg(target_os = "linux")]
    fn set_deferaccept(&self, accept: Duration) -> io::Result<()> {
        self.as_inner().as_inner().set_deferaccept(accept)
    }

    #[cfg(target_os = "linux")]
    fn deferaccept(&self) -> io::Result<Duration> {
        self.as_inner().as_inner().deferaccept()
    }
}
