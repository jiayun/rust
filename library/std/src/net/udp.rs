#[cfg(all(
    test,
    not(any(
        target_os = "emscripten",
        all(target_os = "wasi", target_env = "p1"),
        target_env = "sgx",
        target_os = "xous",
        target_os = "trusty",
    ))
))]
mod tests;

use crate::fmt;
use crate::io::{self, ErrorKind};
use crate::net::{Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use crate::sys::{AsInner, FromInner, IntoInner, net as net_imp};
use crate::time::Duration;

/// UDP socket。
///
/// 透過將 `UdpSocket` [`bind`] 到 socket 位址來建立後，
/// 資料可以[傳送到][sent to]和[從][received from]任何其他 socket 位址接收。
///
/// 雖然 UDP 是無連線協議，但此實作提供了一個介面來設定應傳送和接收資料的位址。
/// 使用 [`connect`] 設定遠端位址後，可以使用 [`send`] 和 [`recv`] 向該位址傳送和接收資料。
///
/// 如 [IETF RFC 768] 中的使用者資料報協議規範所述，UDP 是無序、不可靠的協議；
/// TCP 原語請參考 [`TcpListener`] 和 [`TcpStream`]。
///
/// [`bind`]: UdpSocket::bind
/// [`connect`]: UdpSocket::connect
/// [IETF RFC 768]: https://tools.ietf.org/html/rfc768
/// [`recv`]: UdpSocket::recv
/// [received from]: UdpSocket::recv_from
/// [`send`]: UdpSocket::send
/// [sent to]: UdpSocket::send_to
/// [`TcpListener`]: crate::net::TcpListener
/// [`TcpStream`]: crate::net::TcpStream
///
/// # 範例
///
/// ```no_run
/// use std::net::UdpSocket;
///
/// fn main() -> std::io::Result<()> {
///     {
///         let socket = UdpSocket::bind("127.0.0.1:34254")?;
///
///         // Receives a single datagram message on the socket. If `buf` is too small to hold
///         // the message, it will be cut off.
///         let mut buf = [0; 10];
///         let (amt, src) = socket.recv_from(&mut buf)?;
///
///         // Redeclare `buf` as slice of the received data and send reverse data back to origin.
///         let buf = &mut buf[..amt];
///         buf.reverse();
///         socket.send_to(buf, &src)?;
///     } // the socket is closed here
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
pub struct UdpSocket(net_imp::UdpSocket);

impl UdpSocket {
    /// 從給定位址建立 UDP socket。
    ///
    /// 位址型別可以是 [`ToSocketAddrs`] trait 的任何實作者。詳見其文件的具體範例。
    ///
    /// 如果 `addr` 產生多個位址，`bind` 將依次嘗試每個位址，直到一個成功並回傳 socket。
    /// 如果所有位址都無法成功建立 socket，則回傳最後一次嘗試（最後一個位址）的錯誤。
    ///
    /// # 範例
    ///
    /// 建立綁定到 `127.0.0.1:3400` 的 UDP socket：
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:3400").expect("couldn't bind to address");
    /// ```
    ///
    /// 建立綁定到 `127.0.0.1:3400` 的 UDP socket。如果 socket 無法綁定到該位址，
    /// 建立綁定到 `127.0.0.1:3401` 的 UDP socket：
    ///
    /// ```no_run
    /// use std::net::{SocketAddr, UdpSocket};
    ///
    /// let addrs = [
    ///     SocketAddr::from(([127, 0, 0, 1], 3400)),
    ///     SocketAddr::from(([127, 0, 0, 1], 3401)),
    /// ];
    /// let socket = UdpSocket::bind(&addrs[..]).expect("couldn't bind to address");
    /// ```
    ///
    /// 建立在 `127.0.0.1` 上綁定到由作業系統分配的埠的 UDP socket。
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    /// ```
    ///
    /// 請注意，`bind` 宣告了您的網路連線範圍。
    /// 您只能從該網路視圖中的參與者接收和傳送資料報。
    /// 例如，如上例中綁定到迴路位址將阻止您向本地網路中的另一個裝置傳送資料報。
    ///
    /// 為了盡量減少對網路的視圖限制，請綁定到
    /// [`Ipv4Addr::UNSPECIFIED`] 或 [`Ipv6Addr::UNSPECIFIED`]。
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn bind<A: ToSocketAddrs>(addr: A) -> io::Result<UdpSocket> {
        net_imp::UdpSocket::bind(addr).map(UdpSocket)
    }

    /// 在 socket 上接收單個資料報訊息。成功時，回傳讀取的位元組數和來源位址。
    ///
    /// 必須使用足夠大小的有效位元組陣列 `buf` 呼叫此函式，以容納訊息位元組。
    /// 如果訊息太長無法放入提供的緩衝區，多餘的位元組可能會被捨棄。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// let mut buf = [0; 10];
    /// let (number_of_bytes, src_addr) = socket.recv_from(&mut buf)
    ///                                         .expect("Didn't receive data");
    /// let filled_buf = &mut buf[..number_of_bytes];
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        self.0.recv_from(buf)
    }

    /// 在 socket 上接收單個資料報訊息，但不從佇列中移除它。
    /// 成功時，回傳讀取的位元組數和來源位址。
    ///
    /// 必須使用足夠大小的有效位元組陣列 `buf` 呼叫此函式，以容納訊息位元組。
    /// 如果訊息太長無法放入提供的緩衝區，多餘的位元組可能會被捨棄。
    ///
    /// 連續呼叫回傳相同的資料。這是透過將 `MSG_PEEK` 作為旗標傳遞給底層 `recvfrom`
    /// 系統呼叫來實現的。
    ///
    /// 不要使用此函式來實作忙等待，而應使用 `libc::poll` 來同步一或多個 socket 上的 IO 事件。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// let mut buf = [0; 10];
    /// let (number_of_bytes, src_addr) = socket.peek_from(&mut buf)
    ///                                         .expect("Didn't receive data");
    /// let filled_buf = &mut buf[..number_of_bytes];
    /// ```
    #[stable(feature = "peek", since = "1.18.0")]
    pub fn peek_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        self.0.peek_from(buf)
    }

    /// 在 socket 上傳送資料到指定位址。成功時，回傳寫入的位元組數。
    /// 請注意，作業系統可能會拒絕大於 65507 的緩衝區。
    /// 然而，在緩衝區大小超過 `i32::MAX` 之前，無法進行部分寫入。
    ///
    /// 位址型別可以是 [`ToSocketAddrs`] trait 的任何實作者。詳見其文件的具體範例。
    ///
    /// `addr` 可能產生多個位址，但 `send_to` 只會向 `addr` 產生的第一個位址傳送資料。
    ///
    /// 當本地 socket 的 IP 版本與 [`ToSocketAddrs`] 回傳的不符時，將回傳錯誤。
    ///
    /// 詳見 [Issue #34202]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.send_to(&[0; 10], "127.0.0.1:4242").expect("couldn't send data");
    /// ```
    ///
    /// [Issue #34202]: https://github.com/rust-lang/rust/issues/34202
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn send_to<A: ToSocketAddrs>(&self, buf: &[u8], addr: A) -> io::Result<usize> {
        match addr.to_socket_addrs()?.next() {
            Some(addr) => self.0.send_to(buf, &addr),
            None => Err(io::const_error!(ErrorKind::InvalidInput, "no addresses to send data to")),
        }
    }

    /// 回傳此 socket 所連線的遠端對等方的 socket 位址。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.connect("192.168.0.1:41203").expect("couldn't connect to address");
    /// assert_eq!(socket.peer_addr().unwrap(),
    ///            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(192, 168, 0, 1), 41203)));
    /// ```
    ///
    /// 如果 socket 未連線，將回傳 [`NotConnected`] 錯誤。
    ///
    /// [`NotConnected`]: io::ErrorKind::NotConnected
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// assert_eq!(socket.peer_addr().unwrap_err().kind(),
    ///            std::io::ErrorKind::NotConnected);
    /// ```
    #[stable(feature = "udp_peer_addr", since = "1.40.0")]
    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.0.peer_addr()
    }

    /// 回傳此 socket 建立時的 socket 位址。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// assert_eq!(socket.local_addr().unwrap(),
    ///            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 34254)));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.0.socket_addr()
    }

    /// 建立底層 socket 的新的獨立擁有的句柄。
    ///
    /// 回傳的 `UdpSocket` 是此物件所參照的同一 socket 的參照。
    /// 兩個句柄都會讀取和寫入相同的埠，在一個 socket 上設定的選項將傳播到另一個。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// let socket_clone = socket.try_clone().expect("couldn't clone the socket");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn try_clone(&self) -> io::Result<UdpSocket> {
        self.0.duplicate().map(UdpSocket)
    }

    /// 將讀取超時設定為指定的超時值。
    ///
    /// 如果指定的值為 [`None`]，則 [`read`] 呼叫將無限期地阻塞。
    /// 如果將零 [`Duration`] 傳遞給此方法，則回傳 [`Err`]。
    ///
    /// # 平台特定行為
    ///
    /// 由於設定此選項，當讀取超時時，平台可能會回傳不同的錯誤代碼。
    /// 例如，Unix 通常回傳 [`WouldBlock`] 類型的錯誤，但 Windows 可能回傳 [`TimedOut`]。
    ///
    /// [`read`]: io::Read::read
    /// [`WouldBlock`]: io::ErrorKind::WouldBlock
    /// [`TimedOut`]: io::ErrorKind::TimedOut
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_read_timeout(None).expect("set_read_timeout call failed");
    /// ```
    ///
    /// 如果將零 [`Duration`] 傳遞給此方法，則回傳 [`Err`]：
    ///
    /// ```no_run
    /// use std::io;
    /// use std::net::UdpSocket;
    /// use std::time::Duration;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").unwrap();
    /// let result = socket.set_read_timeout(Some(Duration::new(0, 0)));
    /// let err = result.unwrap_err();
    /// assert_eq!(err.kind(), io::ErrorKind::InvalidInput)
    /// ```
    #[stable(feature = "socket_timeout", since = "1.4.0")]
    pub fn set_read_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        self.0.set_read_timeout(dur)
    }

    /// 將寫入超時設定為指定的超時值。
    ///
    /// 如果指定的值為 [`None`]，則 [`write`] 呼叫將無限期地阻塞。
    /// 如果將零 [`Duration`] 傳遞給此方法，則回傳 [`Err`]。
    ///
    /// # 平台特定行為
    ///
    /// 由於設定此選項，當寫入超時時，平台可能會回傳不同的錯誤代碼。
    /// 例如，Unix 通常回傳 [`WouldBlock`] 類型的錯誤，但 Windows 可能回傳 [`TimedOut`]。
    ///
    /// [`write`]: io::Write::write
    /// [`WouldBlock`]: io::ErrorKind::WouldBlock
    /// [`TimedOut`]: io::ErrorKind::TimedOut
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_write_timeout(None).expect("set_write_timeout call failed");
    /// ```
    ///
    /// 如果將零 [`Duration`] 傳遞給此方法，則回傳 [`Err`]：
    ///
    /// ```no_run
    /// use std::io;
    /// use std::net::UdpSocket;
    /// use std::time::Duration;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").unwrap();
    /// let result = socket.set_write_timeout(Some(Duration::new(0, 0)));
    /// let err = result.unwrap_err();
    /// assert_eq!(err.kind(), io::ErrorKind::InvalidInput)
    /// ```
    #[stable(feature = "socket_timeout", since = "1.4.0")]
    pub fn set_write_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        self.0.set_write_timeout(dur)
    }

    /// 回傳此 socket 的讀取超時。
    ///
    /// 如果超時為 [`None`]，則 [`read`] 呼叫將無限期地阻塞。
    ///
    /// [`read`]: io::Read::read
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_read_timeout(None).expect("set_read_timeout call failed");
    /// assert_eq!(socket.read_timeout().unwrap(), None);
    /// ```
    #[stable(feature = "socket_timeout", since = "1.4.0")]
    pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
        self.0.read_timeout()
    }

    /// 回傳此 socket 的寫入超時。
    ///
    /// 如果超時為 [`None`]，則 [`write`] 呼叫將無限期地阻塞。
    ///
    /// [`write`]: io::Write::write
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_write_timeout(None).expect("set_write_timeout call failed");
    /// assert_eq!(socket.write_timeout().unwrap(), None);
    /// ```
    #[stable(feature = "socket_timeout", since = "1.4.0")]
    pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
        self.0.write_timeout()
    }

    /// 設定此 socket 的 `SO_BROADCAST` 選項的值。
    ///
    /// 啟用時，此 socket 可以向廣播位址傳送封包。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_broadcast(false).expect("set_broadcast call failed");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_broadcast(&self, broadcast: bool) -> io::Result<()> {
        self.0.set_broadcast(broadcast)
    }

    /// 取得此 socket 的 `SO_BROADCAST` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`UdpSocket::set_broadcast`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_broadcast(false).expect("set_broadcast call failed");
    /// assert_eq!(socket.broadcast().unwrap(), false);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn broadcast(&self) -> io::Result<bool> {
        self.0.broadcast()
    }

    /// 設定此 socket 的 `IP_MULTICAST_LOOP` 選項的值。
    ///
    /// 如果啟用，多播封包將被迴路回本地 socket。
    /// 請注意，這對 IPv6 socket 可能沒有任何效果。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_multicast_loop_v4(false).expect("set_multicast_loop_v4 call failed");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_multicast_loop_v4(&self, multicast_loop_v4: bool) -> io::Result<()> {
        self.0.set_multicast_loop_v4(multicast_loop_v4)
    }

    /// 取得此 socket 的 `IP_MULTICAST_LOOP` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`UdpSocket::set_multicast_loop_v4`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_multicast_loop_v4(false).expect("set_multicast_loop_v4 call failed");
    /// assert_eq!(socket.multicast_loop_v4().unwrap(), false);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn multicast_loop_v4(&self) -> io::Result<bool> {
        self.0.multicast_loop_v4()
    }

    /// 設定此 socket 的 `IP_MULTICAST_TTL` 選項的值。
    ///
    /// 表示此 socket 傳出多播封包的存活時間值。預設值為 1，
    /// 這意味著多播封包不會離開本地網路，除非明確請求。
    ///
    /// 請注意，這對 IPv6 socket 可能沒有任何效果。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_multicast_ttl_v4(42).expect("set_multicast_ttl_v4 call failed");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_multicast_ttl_v4(&self, multicast_ttl_v4: u32) -> io::Result<()> {
        self.0.set_multicast_ttl_v4(multicast_ttl_v4)
    }

    /// 取得此 socket 的 `IP_MULTICAST_TTL` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`UdpSocket::set_multicast_ttl_v4`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_multicast_ttl_v4(42).expect("set_multicast_ttl_v4 call failed");
    /// assert_eq!(socket.multicast_ttl_v4().unwrap(), 42);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn multicast_ttl_v4(&self) -> io::Result<u32> {
        self.0.multicast_ttl_v4()
    }

    /// 設定此 socket 的 `IPV6_MULTICAST_LOOP` 選項的值。
    ///
    /// 控制此 socket 是否能看到自己傳送的多播封包。
    /// 請注意，這對 IPv4 socket 可能沒有任何影響。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_multicast_loop_v6(false).expect("set_multicast_loop_v6 call failed");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_multicast_loop_v6(&self, multicast_loop_v6: bool) -> io::Result<()> {
        self.0.set_multicast_loop_v6(multicast_loop_v6)
    }

    /// 取得此 socket 的 `IPV6_MULTICAST_LOOP` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`UdpSocket::set_multicast_loop_v6`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_multicast_loop_v6(false).expect("set_multicast_loop_v6 call failed");
    /// assert_eq!(socket.multicast_loop_v6().unwrap(), false);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn multicast_loop_v6(&self) -> io::Result<bool> {
        self.0.multicast_loop_v6()
    }

    /// 設定此 socket 上 `IP_TTL` 選項的值。
    ///
    /// 此值設定從此 socket 傳送的每個封包中使用的存活時間欄位。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_ttl(42).expect("set_ttl call failed");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_ttl(&self, ttl: u32) -> io::Result<()> {
        self.0.set_ttl(ttl)
    }

    /// 取得此 socket 的 `IP_TTL` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`UdpSocket::set_ttl`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.set_ttl(42).expect("set_ttl call failed");
    /// assert_eq!(socket.ttl().unwrap(), 42);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn ttl(&self) -> io::Result<u32> {
        self.0.ttl()
    }

    /// 執行 `IP_ADD_MEMBERSHIP` 型別的操作。
    ///
    /// 此函式指定此 socket 要加入的新多播群組。
    /// 位址必須是有效的多播位址，`interface` 是系統應該用來加入多播群組的本地介面的位址。
    /// 如果它等於 [`UNSPECIFIED`](Ipv4Addr::UNSPECIFIED)，則由系統選擇適當的介面。
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn join_multicast_v4(&self, multiaddr: &Ipv4Addr, interface: &Ipv4Addr) -> io::Result<()> {
        self.0.join_multicast_v4(multiaddr, interface)
    }

    /// 執行 `IPV6_ADD_MEMBERSHIP` 型別的操作。
    ///
    /// 此函式指定此 socket 要加入的新多播群組。
    /// 位址必須是有效的多播位址，`interface` 是要加入/離開的介面索引（或 0 表示任何介面）。
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn join_multicast_v6(&self, multiaddr: &Ipv6Addr, interface: u32) -> io::Result<()> {
        self.0.join_multicast_v6(multiaddr, interface)
    }

    /// 執行 `IP_DROP_MEMBERSHIP` 型別的操作。
    ///
    /// 有關此選項的更多資訊，詳見 [`UdpSocket::join_multicast_v4`]。
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn leave_multicast_v4(&self, multiaddr: &Ipv4Addr, interface: &Ipv4Addr) -> io::Result<()> {
        self.0.leave_multicast_v4(multiaddr, interface)
    }

    /// 執行 `IPV6_DROP_MEMBERSHIP` 型別的操作。
    ///
    /// 有關此選項的更多資訊，詳見 [`UdpSocket::join_multicast_v6`]。
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn leave_multicast_v6(&self, multiaddr: &Ipv6Addr, interface: u32) -> io::Result<()> {
        self.0.leave_multicast_v6(multiaddr, interface)
    }

    /// 取得此 socket 上 `SO_ERROR` 選項的值。
    ///
    /// 這將取得底層 socket 中儲存的錯誤，同時在過程中清除該欄位。
    /// 這對於在呼叫之間檢查錯誤很有用。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// match socket.take_error() {
    ///     Ok(Some(error)) => println!("UdpSocket error: {error:?}"),
    ///     Ok(None) => println!("No error"),
    ///     Err(error) => println!("UdpSocket.take_error failed: {error:?}"),
    /// }
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        self.0.take_error()
    }

    /// 將此 UDP socket 連線到遠端位址，允許使用 `send` 和 `recv` 系統呼叫來傳送資料，
    /// 並套用過濾器以僅接收來自指定位址的資料。
    ///
    /// 如果 `addr` 產生多個位址，`connect` 將依次嘗試每個位址，
    /// 直到底層作業系統函式不回傳錯誤。請注意，通常成功的 `connect` 呼叫並不表示
    /// 遠端伺服器正在監聽該埠，這樣的錯誤只會在第一次傳送後才被檢測到。
    /// 如果作業系統對每個指定位址都回傳錯誤，則回傳最後一次連線嘗試（最後一個位址）的錯誤。
    ///
    /// # 範例
    ///
    /// 建立綁定到 `127.0.0.1:3400` 的 UDP socket 並將 socket 連線到 `127.0.0.1:8080`：
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:3400").expect("couldn't bind to address");
    /// socket.connect("127.0.0.1:8080").expect("connect function failed");
    /// ```
    ///
    /// 與 TCP 情況不同，將位址陣列傳遞給 UDP socket 的 `connect` 函式並沒有實際意義：
    /// 作業系統無法在應用程式傳送資料之前確定遠端位址是否有東西在監聽。
    ///
    /// 如果您的第一個 `connect` 是連到迴路位址，後續連線到非迴路位址可能會失敗，
    /// 這取決於平台。
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn connect<A: ToSocketAddrs>(&self, addr: A) -> io::Result<()> {
        self.0.connect(addr)
    }

    /// 在 socket 上傳送資料到已連線的遠端位址。成功時，回傳寫入的位元組數。
    /// 請注意，作業系統可能會拒絕大於 65507 的緩衝區。
    /// 然而，在緩衝區大小超過 `i32::MAX` 之前，無法進行部分寫入。
    ///
    /// [`UdpSocket::connect`] 將此 socket 連線到遠端位址。如果 socket 未連線，此方法將失敗。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.connect("127.0.0.1:8080").expect("connect function failed");
    /// socket.send(&[0, 1, 2]).expect("couldn't send message");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        self.0.send(buf)
    }

    /// 在 socket 上從已連線的遠端位址接收單個資料報訊息。成功時，回傳讀取的位元組數。
    ///
    /// 必須使用足夠大小的有效位元組陣列 `buf` 呼叫此函式，以容納訊息位元組。
    /// 如果訊息太長無法放入提供的緩衝區，多餘的位元組可能會被捨棄。
    ///
    /// [`UdpSocket::connect`] 將此 socket 連線到遠端位址。如果 socket 未連線，此方法將失敗。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.connect("127.0.0.1:8080").expect("connect function failed");
    /// let mut buf = [0; 10];
    /// match socket.recv(&mut buf) {
    ///     Ok(received) => println!("received {received} bytes {:?}", &buf[..received]),
    ///     Err(e) => println!("recv function failed: {e:?}"),
    /// }
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn recv(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.recv(buf)
    }

    /// 在 socket 上從已連線的遠端位址接收單個資料報，但不從輸入佇列移除訊息。
    /// 成功時，回傳窺視的位元組數。
    ///
    /// 必須使用足夠大小的有效位元組陣列 `buf` 呼叫此函式，以容納訊息位元組。
    /// 如果訊息太長無法放入提供的緩衝區，多餘的位元組可能會被捨棄。
    ///
    /// 連續呼叫回傳相同的資料。這是透過將 `MSG_PEEK` 作為旗標傳遞給底層 `recv`
    /// 系統呼叫來實現的。
    ///
    /// 不要使用此函式來實作忙等待，而應使用 `libc::poll` 來同步一或多個 socket 上的 IO 事件。
    ///
    /// [`UdpSocket::connect`] 將此 socket 連線到遠端位址。如果 socket 未連線，此方法將失敗。
    ///
    /// # 錯誤
    ///
    /// 如果 socket 未連線，此方法將失敗。`connect` 方法將此 socket 連線到遠端位址。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    /// socket.connect("127.0.0.1:8080").expect("connect function failed");
    /// let mut buf = [0; 10];
    /// match socket.peek(&mut buf) {
    ///     Ok(received) => println!("received {received} bytes"),
    ///     Err(e) => println!("peek function failed: {e:?}"),
    /// }
    /// ```
    #[stable(feature = "peek", since = "1.18.0")]
    pub fn peek(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.peek(buf)
    }

    /// 將此 UDP socket 切換進入或退出非阻塞模式。
    ///
    /// 這將使 `recv`、`recv_from`、`send` 和 `send_to` 系統操作變為非阻塞，
    /// 即從呼叫中立即回傳。如果 IO 操作成功，則回傳 `Ok`，無需進一步操作。
    /// 如果 IO 操作無法完成且需要重試，則回傳類型為
    /// [`io::ErrorKind::WouldBlock`] 的錯誤。
    ///
    /// 在 Unix 平台上，呼叫此方法對應於呼叫 `fcntl` `FIONBIO`。
    /// 在 Windows 上，呼叫此方法對應於呼叫 `ioctlsocket` `FIONBIO`。
    ///
    /// # 範例
    ///
    /// 建立綁定到 `127.0.0.1:7878` 的 UDP socket 並以非阻塞模式讀取位元組：
    ///
    /// ```no_run
    /// use std::io;
    /// use std::net::UdpSocket;
    ///
    /// let socket = UdpSocket::bind("127.0.0.1:7878").unwrap();
    /// socket.set_nonblocking(true).unwrap();
    ///
    /// # fn wait_for_fd() { unimplemented!() }
    /// let mut buf = [0; 10];
    /// let (num_bytes_read, _) = loop {
    ///     match socket.recv_from(&mut buf) {
    ///         Ok(n) => break n,
    ///         Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
    ///             // wait until network socket is ready, typically implemented
    ///             // via platform-specific APIs such as epoll or IOCP
    ///             wait_for_fd();
    ///         }
    ///         Err(e) => panic!("encountered IO error: {e}"),
    ///     }
    /// };
    /// println!("bytes: {:?}", &buf[..num_bytes_read]);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        self.0.set_nonblocking(nonblocking)
    }
}

// In addition to the `impl`s here, `UdpSocket` also has `impl`s for
// `AsFd`/`From<OwnedFd>`/`Into<OwnedFd>` and
// `AsRawFd`/`IntoRawFd`/`FromRawFd`, on Unix and WASI, and
// `AsSocket`/`From<OwnedSocket>`/`Into<OwnedSocket>` and
// `AsRawSocket`/`IntoRawSocket`/`FromRawSocket` on Windows.

impl AsInner<net_imp::UdpSocket> for UdpSocket {
    #[inline]
    fn as_inner(&self) -> &net_imp::UdpSocket {
        &self.0
    }
}

impl FromInner<net_imp::UdpSocket> for UdpSocket {
    fn from_inner(inner: net_imp::UdpSocket) -> UdpSocket {
        UdpSocket(inner)
    }
}

impl IntoInner<net_imp::UdpSocket> for UdpSocket {
    fn into_inner(self) -> net_imp::UdpSocket {
        self.0
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for UdpSocket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
