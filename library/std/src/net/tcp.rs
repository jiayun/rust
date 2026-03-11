#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(all(
    test,
    not(any(
        target_os = "emscripten",
        all(target_os = "wasi", target_env = "p1"),
        target_os = "xous",
        target_os = "trusty",
    ))
))]
mod tests;

use crate::fmt;
use crate::io::prelude::*;
use crate::io::{self, BorrowedCursor, IoSlice, IoSliceMut};
use crate::iter::FusedIterator;
use crate::net::{Shutdown, SocketAddr, ToSocketAddrs};
use crate::sys::{AsInner, FromInner, IntoInner, net as net_imp};
use crate::time::Duration;

/// 本地與遠端 socket 之間的 TCP 串流。
///
/// 透過 [`connect`] 連線到遠端主機或在 [`TcpListener`] 上 [`accept`] 連線來建立
/// `TcpStream` 後，可以透過[讀取][reading]和[寫入][writing]來傳輸資料。
///
/// 當值被丟棄時，連線將被關閉。連線的讀取和寫入部分也可以透過
/// [`shutdown`] 方法分別關閉。
///
/// 傳輸控制協議規範於 [IETF RFC 793]。
///
/// [`accept`]: TcpListener::accept
/// [`connect`]: TcpStream::connect
/// [IETF RFC 793]: https://tools.ietf.org/html/rfc793
/// [reading]: Read
/// [`shutdown`]: TcpStream::shutdown
/// [writing]: Write
///
/// # 範例
///
/// ```no_run
/// use std::io::prelude::*;
/// use std::net::TcpStream;
///
/// fn main() -> std::io::Result<()> {
///     let mut stream = TcpStream::connect("127.0.0.1:34254")?;
///
///     stream.write(&[1])?;
///     stream.read(&mut [0; 128])?;
///     Ok(())
/// } // the stream is closed here
/// ```
///
/// # 平台特定行為
///
/// 在 Unix 上，以 `SOCK_STREAM` 模式對底層 socket 進行寫入時，會使用 `MSG_NOSIGNAL` 旗標。
/// 這會抑制在寫入已斷開連線的 socket 時發送 `SIGPIPE` 訊號。
/// 在某些情況下，收到 `SIGPIPE` 可能會觸發行程終止。
#[stable(feature = "rust1", since = "1.0.0")]
pub struct TcpStream(net_imp::TcpStream);

/// 監聽連線的 TCP socket 伺服器。
///
/// 透過將 `TcpListener` [`bind`] 到 socket 位址來建立後，它會監聽傳入的 TCP 連線。
/// 這些連線可以透過呼叫 [`accept`] 或透過疊代 [`incoming`][`TcpListener::incoming`]
/// 回傳的 [`Incoming`] 疊代器來接受。
///
/// 當值被丟棄時，socket 將被關閉。
///
/// 傳輸控制協議規範於 [IETF RFC 793]。
///
/// [`accept`]: TcpListener::accept
/// [`bind`]: TcpListener::bind
/// [IETF RFC 793]: https://tools.ietf.org/html/rfc793
///
/// # 範例
///
/// ```no_run
/// use std::net::{TcpListener, TcpStream};
///
/// fn handle_client(stream: TcpStream) {
///     // ...
/// }
///
/// fn main() -> std::io::Result<()> {
///     let listener = TcpListener::bind("127.0.0.1:80")?;
///
///     // accept connections and process them serially
///     for stream in listener.incoming() {
///         handle_client(stream?);
///     }
///     Ok(())
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
pub struct TcpListener(net_imp::TcpListener);

/// 在 [`TcpListener`] 上無限地 [`accept`] 連線的疊代器。
///
/// 此 `struct` 由 [`TcpListener::incoming`] 方法建立。
/// 詳見其文件。
///
/// [`accept`]: TcpListener::accept
#[must_use = "iterators are lazy and do nothing unless consumed"]
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
pub struct Incoming<'a> {
    listener: &'a TcpListener,
}

/// 在 [`TcpListener`] 上無限地 [`accept`] 連線的疊代器。
///
/// 此 `struct` 由 [`TcpListener::into_incoming`] 方法建立。
/// 詳見其文件。
///
/// [`accept`]: TcpListener::accept
#[derive(Debug)]
#[unstable(feature = "tcplistener_into_incoming", issue = "88373")]
pub struct IntoIncoming {
    listener: TcpListener,
}

impl TcpStream {
    /// 開啟到遠端主機的 TCP 連線。
    ///
    /// `addr` 是遠端主機的位址。任何實作了 [`ToSocketAddrs`] trait 的型別都可以作為位址；
    /// 詳見此 trait 文件的具體範例。
    ///
    /// 如果 `addr` 產生多個位址，`connect` 將依次嘗試每個位址，直到連線成功。
    /// 如果所有位址都無法成功建立連線，則回傳最後一次連線嘗試（最後一個位址）的錯誤。
    ///
    /// # 範例
    ///
    /// 開啟到 `127.0.0.1:8080` 的 TCP 連線：
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// if let Ok(stream) = TcpStream::connect("127.0.0.1:8080") {
    ///     println!("Connected to the server!");
    /// } else {
    ///     println!("Couldn't connect to server...");
    /// }
    /// ```
    ///
    /// 開啟到 `127.0.0.1:8080` 的 TCP 連線。如果連線失敗，開啟到 `127.0.0.1:8081` 的 TCP 連線：
    ///
    /// ```no_run
    /// use std::net::{SocketAddr, TcpStream};
    ///
    /// let addrs = [
    ///     SocketAddr::from(([127, 0, 0, 1], 8080)),
    ///     SocketAddr::from(([127, 0, 0, 1], 8081)),
    /// ];
    /// if let Ok(stream) = TcpStream::connect(&addrs[..]) {
    ///     println!("Connected to the server!");
    /// } else {
    ///     println!("Couldn't connect to server...");
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn connect<A: ToSocketAddrs>(addr: A) -> io::Result<TcpStream> {
        net_imp::TcpStream::connect(addr).map(TcpStream)
    }

    /// 開啟到遠端主機的帶有超時的 TCP 連線。
    ///
    /// 與 `connect` 不同，`connect_timeout` 接受單個 [`SocketAddr`]，
    /// 因為超時必須應用於單個位址。
    ///
    /// 將零 `Duration` 傳遞給此函式是錯誤的。
    ///
    /// 與 `TcpStream` 上的其他方法不同，這不對應於單個系統呼叫。
    /// 它會以非阻塞模式呼叫 `connect`，然後使用作業系統特定的機制等待連線請求完成。
    #[stable(feature = "tcpstream_connect_timeout", since = "1.21.0")]
    pub fn connect_timeout(addr: &SocketAddr, timeout: Duration) -> io::Result<TcpStream> {
        net_imp::TcpStream::connect_timeout(addr, timeout).map(TcpStream)
    }

    /// 回傳此 TCP 連線的遠端對等方的 socket 位址。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream};
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// assert_eq!(stream.peer_addr().unwrap(),
    ///            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 8080)));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.0.peer_addr()
    }

    /// 回傳此 TCP 連線的本地端的 socket 位址。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::{IpAddr, Ipv4Addr, TcpStream};
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// assert_eq!(stream.local_addr().unwrap().ip(),
    ///            IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.0.socket_addr()
    }

    /// 關閉此連線的讀取、寫入或兩者。
    ///
    /// 此函式將使指定部分上所有待處理的和未來的 I/O 立即回傳適當的值
    /// （詳見 [`Shutdown`] 的文件）。
    ///
    /// # 平台特定行為
    ///
    /// 多次呼叫此函式可能會導致不同的行為，具體取決於作業系統。
    /// 在 Linux 上，第二次呼叫將回傳 `Ok(())`，但在 macOS 上，將回傳 `ErrorKind::NotConnected`。
    /// 這在未來可能會改變。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::{Shutdown, TcpStream};
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.shutdown(Shutdown::Both).expect("shutdown call failed");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        self.0.shutdown(how)
    }

    /// 建立底層 socket 的新的獨立擁有的句柄。
    ///
    /// 回傳的 `TcpStream` 是此物件所參照的同一串流的參照。
    /// 兩個句柄都會讀取和寫入相同的資料串流，在一個串流上設定的選項將傳播到另一個串流。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// let stream_clone = stream.try_clone().expect("clone failed...");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn try_clone(&self) -> io::Result<TcpStream> {
        self.0.duplicate().map(TcpStream)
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
    /// [`read`]: Read::read
    /// [`WouldBlock`]: io::ErrorKind::WouldBlock
    /// [`TimedOut`]: io::ErrorKind::TimedOut
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_read_timeout(None).expect("set_read_timeout call failed");
    /// ```
    ///
    /// 如果將零 [`Duration`] 傳遞給此方法，則回傳 [`Err`]：
    ///
    /// ```no_run
    /// use std::io;
    /// use std::net::TcpStream;
    /// use std::time::Duration;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080").unwrap();
    /// let result = stream.set_read_timeout(Some(Duration::new(0, 0)));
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
    /// [`write`]: Write::write
    /// [`WouldBlock`]: io::ErrorKind::WouldBlock
    /// [`TimedOut`]: io::ErrorKind::TimedOut
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_write_timeout(None).expect("set_write_timeout call failed");
    /// ```
    ///
    /// 如果將零 [`Duration`] 傳遞給此方法，則回傳 [`Err`]：
    ///
    /// ```no_run
    /// use std::io;
    /// use std::net::TcpStream;
    /// use std::time::Duration;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080").unwrap();
    /// let result = stream.set_write_timeout(Some(Duration::new(0, 0)));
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
    /// # 平台特定行為
    ///
    /// 某些平台不提供對當前超時的存取。
    ///
    /// [`read`]: Read::read
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_read_timeout(None).expect("set_read_timeout call failed");
    /// assert_eq!(stream.read_timeout().unwrap(), None);
    /// ```
    #[stable(feature = "socket_timeout", since = "1.4.0")]
    pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
        self.0.read_timeout()
    }

    /// 回傳此 socket 的寫入超時。
    ///
    /// 如果超時為 [`None`]，則 [`write`] 呼叫將無限期地阻塞。
    ///
    /// # 平台特定行為
    ///
    /// 某些平台不提供對當前超時的存取。
    ///
    /// [`write`]: Write::write
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_write_timeout(None).expect("set_write_timeout call failed");
    /// assert_eq!(stream.write_timeout().unwrap(), None);
    /// ```
    #[stable(feature = "socket_timeout", since = "1.4.0")]
    pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
        self.0.write_timeout()
    }

    /// 從 socket 上已連線的遠端位址接收資料，但不從佇列中移除該資料。
    /// 成功時，回傳窺視的位元組數。
    ///
    /// 連續呼叫回傳相同的資料。這是透過將 `MSG_PEEK` 作為旗標傳遞給底層 `recv` 系統呼叫來實現的。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8000")
    ///                        .expect("Couldn't connect to the server...");
    /// let mut buf = [0; 10];
    /// let len = stream.peek(&mut buf).expect("peek failed");
    /// ```
    #[stable(feature = "peek", since = "1.18.0")]
    pub fn peek(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.peek(buf)
    }

    /// 設定此 socket 上 `SO_LINGER` 選項的值。
    ///
    /// 此值控制當還有資料待傳送時如何關閉 socket。如果設定了 `SO_LINGER`，
    /// 在系統嘗試傳送待處理資料時，socket 將保持開啟指定的時間。
    /// 否則，系統可能會立即關閉 socket，或等待預設超時。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(tcp_linger)]
    ///
    /// use std::net::TcpStream;
    /// use std::time::Duration;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_linger(Some(Duration::from_secs(0))).expect("set_linger call failed");
    /// ```
    #[unstable(feature = "tcp_linger", issue = "88494")]
    pub fn set_linger(&self, linger: Option<Duration>) -> io::Result<()> {
        self.0.set_linger(linger)
    }

    /// 取得此 socket 上 `SO_LINGER` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`TcpStream::set_linger`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(tcp_linger)]
    ///
    /// use std::net::TcpStream;
    /// use std::time::Duration;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_linger(Some(Duration::from_secs(0))).expect("set_linger call failed");
    /// assert_eq!(stream.linger().unwrap(), Some(Duration::from_secs(0)));
    /// ```
    #[unstable(feature = "tcp_linger", issue = "88494")]
    pub fn linger(&self) -> io::Result<Option<Duration>> {
        self.0.linger()
    }

    /// 設定此 socket 上 `TCP_NODELAY` 選項的值。
    ///
    /// 如果設定，此選項會停用 Nagle 演算法。這意味著資料段總是盡快傳送，
    /// 即使只有少量資料。如果未設定，資料會被緩衝直到有足夠的量可以傳送，
    /// 從而避免頻繁傳送小封包。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_nodelay(true).expect("set_nodelay call failed");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_nodelay(&self, nodelay: bool) -> io::Result<()> {
        self.0.set_nodelay(nodelay)
    }

    /// 取得此 socket 上 `TCP_NODELAY` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`TcpStream::set_nodelay`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_nodelay(true).expect("set_nodelay call failed");
    /// assert_eq!(stream.nodelay().unwrap_or(false), true);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn nodelay(&self) -> io::Result<bool> {
        self.0.nodelay()
    }

    /// 設定此 socket 上 `IP_TTL` 選項的值。
    ///
    /// 此值設定從此 socket 傳送的每個封包中使用的存活時間欄位。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_ttl(100).expect("set_ttl call failed");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_ttl(&self, ttl: u32) -> io::Result<()> {
        self.0.set_ttl(ttl)
    }

    /// 取得此 socket 的 `IP_TTL` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`TcpStream::set_ttl`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.set_ttl(100).expect("set_ttl call failed");
    /// assert_eq!(stream.ttl().unwrap_or(0), 100);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn ttl(&self) -> io::Result<u32> {
        self.0.ttl()
    }

    /// 取得此 socket 上 `SO_ERROR` 選項的值。
    ///
    /// 這將取得底層 socket 中儲存的錯誤，同時在過程中清除該欄位。
    /// 這對於在呼叫之間檢查錯誤很有用。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpStream;
    ///
    /// let stream = TcpStream::connect("127.0.0.1:8080")
    ///                        .expect("Couldn't connect to the server...");
    /// stream.take_error().expect("No error was expected...");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        self.0.take_error()
    }

    /// 將此 TCP 串流切換進入或退出非阻塞模式。
    ///
    /// 這將使 `read`、`write`、`recv` 和 `send` 系統操作變為非阻塞，即從呼叫中立即回傳。
    /// 如果 IO 操作成功，則回傳 `Ok`，無需進一步操作。
    /// 如果 IO 操作無法完成且需要重試，則回傳類型為 [`io::ErrorKind::WouldBlock`] 的錯誤。
    ///
    /// 在 Unix 平台上，呼叫此方法對應於呼叫 `fcntl` `FIONBIO`。
    /// 在 Windows 上，呼叫此方法對應於呼叫 `ioctlsocket` `FIONBIO`。
    ///
    /// # 範例
    ///
    /// 以非阻塞模式從 TCP 串流讀取位元組：
    ///
    /// ```no_run
    /// use std::io::{self, Read};
    /// use std::net::TcpStream;
    ///
    /// let mut stream = TcpStream::connect("127.0.0.1:7878")
    ///     .expect("Couldn't connect to the server...");
    /// stream.set_nonblocking(true).expect("set_nonblocking call failed");
    ///
    /// # fn wait_for_fd() { unimplemented!() }
    /// let mut buf = vec![];
    /// loop {
    ///     match stream.read_to_end(&mut buf) {
    ///         Ok(_) => break,
    ///         Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
    ///             // wait until network socket is ready, typically implemented
    ///             // via platform-specific APIs such as epoll or IOCP
    ///             wait_for_fd();
    ///         }
    ///         Err(e) => panic!("encountered IO error: {e}"),
    ///     };
    /// };
    /// println!("bytes: {buf:?}");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        self.0.set_nonblocking(nonblocking)
    }
}

// In addition to the `impl`s here, `TcpStream` also has `impl`s for
// `AsFd`/`From<OwnedFd>`/`Into<OwnedFd>` and
// `AsRawFd`/`IntoRawFd`/`FromRawFd`, on Unix and WASI, and
// `AsSocket`/`From<OwnedSocket>`/`Into<OwnedSocket>` and
// `AsRawSocket`/`IntoRawSocket`/`FromRawSocket` on Windows.

#[stable(feature = "rust1", since = "1.0.0")]
impl Read for TcpStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }

    fn read_buf(&mut self, buf: BorrowedCursor<'_>) -> io::Result<()> {
        self.0.read_buf(buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        self.0.read_vectored(bufs)
    }

    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.0.is_read_vectored()
    }
}
#[stable(feature = "rust1", since = "1.0.0")]
impl Write for TcpStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.0.write_vectored(bufs)
    }

    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.0.is_write_vectored()
    }

    #[inline]
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
#[stable(feature = "rust1", since = "1.0.0")]
impl Read for &TcpStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }

    fn read_buf(&mut self, buf: BorrowedCursor<'_>) -> io::Result<()> {
        self.0.read_buf(buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        self.0.read_vectored(bufs)
    }

    #[inline]
    fn is_read_vectored(&self) -> bool {
        self.0.is_read_vectored()
    }
}
#[stable(feature = "rust1", since = "1.0.0")]
impl Write for &TcpStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.0.write_vectored(bufs)
    }

    #[inline]
    fn is_write_vectored(&self) -> bool {
        self.0.is_write_vectored()
    }

    #[inline]
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl AsInner<net_imp::TcpStream> for TcpStream {
    #[inline]
    fn as_inner(&self) -> &net_imp::TcpStream {
        &self.0
    }
}

impl FromInner<net_imp::TcpStream> for TcpStream {
    fn from_inner(inner: net_imp::TcpStream) -> TcpStream {
        TcpStream(inner)
    }
}

impl IntoInner<net_imp::TcpStream> for TcpStream {
    fn into_inner(self) -> net_imp::TcpStream {
        self.0
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for TcpStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl TcpListener {
    /// 建立一個將綁定到指定位址的新 `TcpListener`。
    ///
    /// 回傳的監聽器已準備好接受連線。
    ///
    /// 使用埠號 0 進行綁定將請求作業系統為此監聽器分配一個埠。
    /// 分配的埠可以透過 [`TcpListener::local_addr`] 方法查詢。
    ///
    /// 位址型別可以是 [`ToSocketAddrs`] trait 的任何實作者。詳見其文件的具體範例。
    ///
    /// 如果 `addr` 產生多個位址，`bind` 將依次嘗試每個位址，直到一個成功並回傳監聽器。
    /// 如果所有位址都無法成功建立監聽器，則回傳最後一次嘗試（最後一個位址）的錯誤。
    ///
    /// # 範例
    ///
    /// 建立綁定到 `127.0.0.1:80` 的 TCP 監聽器：
    ///
    /// ```no_run
    /// use std::net::TcpListener;
    ///
    /// let listener = TcpListener::bind("127.0.0.1:80").unwrap();
    /// ```
    ///
    /// 建立綁定到 `127.0.0.1:80` 的 TCP 監聽器。如果失敗，建立綁定到 `127.0.0.1:443` 的 TCP 監聽器：
    ///
    /// ```no_run
    /// use std::net::{SocketAddr, TcpListener};
    ///
    /// let addrs = [
    ///     SocketAddr::from(([127, 0, 0, 1], 80)),
    ///     SocketAddr::from(([127, 0, 0, 1], 443)),
    /// ];
    /// let listener = TcpListener::bind(&addrs[..]).unwrap();
    /// ```
    ///
    /// 建立在 `127.0.0.1` 上綁定到由作業系統分配的埠的 TCP 監聽器。
    ///
    /// ```no_run
    /// use std::net::TcpListener;
    ///
    /// let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn bind<A: ToSocketAddrs>(addr: A) -> io::Result<TcpListener> {
        net_imp::TcpListener::bind(addr).map(TcpListener)
    }

    /// 回傳此監聽器的本地 socket 位址。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener};
    ///
    /// let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    /// assert_eq!(listener.local_addr().unwrap(),
    ///            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 8080)));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.0.socket_addr()
    }

    /// 建立底層 socket 的新的獨立擁有的句柄。
    ///
    /// 回傳的 [`TcpListener`] 是此物件所參照的同一 socket 的參照。
    /// 兩個句柄都可以用於接受傳入連線，在一個監聽器上設定的選項將影響另一個。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpListener;
    ///
    /// let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    /// let listener_clone = listener.try_clone().unwrap();
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn try_clone(&self) -> io::Result<TcpListener> {
        self.0.duplicate().map(TcpListener)
    }

    /// 從此監聽器接受新的傳入連線。
    ///
    /// 此函式將阻塞呼叫執行緒，直到建立新的 TCP 連線。
    /// 建立後，將回傳對應的 [`TcpStream`] 和遠端對等方的位址。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpListener;
    ///
    /// let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    /// match listener.accept() {
    ///     Ok((_socket, addr)) => println!("new client: {addr:?}"),
    ///     Err(e) => println!("couldn't get client: {e:?}"),
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        // On WASM, `TcpStream` is uninhabited (as it's unsupported) and so
        // the `a` variable here is technically unused.
        #[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
        self.0.accept().map(|(a, b)| (TcpStream(a), b))
    }

    /// 回傳此監聽器上正在接收的連線的疊代器。
    ///
    /// 回傳的疊代器永遠不會回傳 [`None`]，也不會產生對等方的 [`SocketAddr`] 結構。
    /// 疊代它等同於在迴圈中呼叫 [`TcpListener::accept`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::{TcpListener, TcpStream};
    ///
    /// fn handle_connection(stream: TcpStream) {
    ///    //...
    /// }
    ///
    /// fn main() -> std::io::Result<()> {
    ///     let listener = TcpListener::bind("127.0.0.1:80")?;
    ///
    ///     for stream in listener.incoming() {
    ///         match stream {
    ///             Ok(stream) => {
    ///                 handle_connection(stream);
    ///             }
    ///             Err(e) => { /* connection failed */ }
    ///         }
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn incoming(&self) -> Incoming<'_> {
        Incoming { listener: self }
    }

    /// 將此監聽器轉換為此監聽器上正在接收的連線的疊代器。
    ///
    /// 回傳的疊代器永遠不會回傳 [`None`]，也不會產生對等方的 [`SocketAddr`] 結構。
    /// 疊代它等同於在迴圈中呼叫 [`TcpListener::accept`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// #![feature(tcplistener_into_incoming)]
    /// use std::net::{TcpListener, TcpStream};
    ///
    /// fn listen_on(port: u16) -> impl Iterator<Item = TcpStream> {
    ///     let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    ///     listener.into_incoming()
    ///         .filter_map(Result::ok) /* Ignore failed connections */
    /// }
    ///
    /// fn main() -> std::io::Result<()> {
    ///     for stream in listen_on(80) {
    ///         /* handle the connection here */
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use = "`self` will be dropped if the result is not used"]
    #[unstable(feature = "tcplistener_into_incoming", issue = "88373")]
    pub fn into_incoming(self) -> IntoIncoming {
        IntoIncoming { listener: self }
    }

    /// 設定此 socket 上 `IP_TTL` 選項的值。
    ///
    /// 此值設定從此 socket 傳送的每個封包中使用的存活時間欄位。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpListener;
    ///
    /// let listener = TcpListener::bind("127.0.0.1:80").unwrap();
    /// listener.set_ttl(100).expect("could not set TTL");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_ttl(&self, ttl: u32) -> io::Result<()> {
        self.0.set_ttl(ttl)
    }

    /// 取得此 socket 的 `IP_TTL` 選項的值。
    ///
    /// 有關此選項的更多資訊，詳見 [`TcpListener::set_ttl`]。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpListener;
    ///
    /// let listener = TcpListener::bind("127.0.0.1:80").unwrap();
    /// listener.set_ttl(100).expect("could not set TTL");
    /// assert_eq!(listener.ttl().unwrap_or(0), 100);
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn ttl(&self) -> io::Result<u32> {
        self.0.ttl()
    }

    #[stable(feature = "net2_mutators", since = "1.9.0")]
    #[deprecated(since = "1.16.0", note = "this option can only be set before the socket is bound")]
    #[allow(missing_docs)]
    pub fn set_only_v6(&self, only_v6: bool) -> io::Result<()> {
        self.0.set_only_v6(only_v6)
    }

    #[stable(feature = "net2_mutators", since = "1.9.0")]
    #[deprecated(since = "1.16.0", note = "this option can only be set before the socket is bound")]
    #[allow(missing_docs)]
    pub fn only_v6(&self) -> io::Result<bool> {
        self.0.only_v6()
    }

    /// 取得此 socket 上 `SO_ERROR` 選項的值。
    ///
    /// 這將取得底層 socket 中儲存的錯誤，同時在過程中清除該欄位。
    /// 這對於在呼叫之間檢查錯誤很有用。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::net::TcpListener;
    ///
    /// let listener = TcpListener::bind("127.0.0.1:80").unwrap();
    /// listener.take_error().expect("No error was expected");
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        self.0.take_error()
    }

    /// 將此 TCP 串流切換進入或退出非阻塞模式。
    ///
    /// 這將使 `accept` 操作變為非阻塞，即從呼叫中立即回傳。
    /// 如果 IO 操作成功，則回傳 `Ok`，無需進一步操作。
    /// 如果 IO 操作無法完成且需要重試，則回傳類型為 [`io::ErrorKind::WouldBlock`] 的錯誤。
    ///
    /// 在 Unix 平台上，呼叫此方法對應於呼叫 `fcntl` `FIONBIO`。
    /// 在 Windows 上，呼叫此方法對應於呼叫 `ioctlsocket` `FIONBIO`。
    ///
    /// # 範例
    ///
    /// 將 TCP 監聽器綁定到位址，監聽連線，並以非阻塞模式讀取位元組：
    ///
    /// ```no_run
    /// use std::io;
    /// use std::net::TcpListener;
    ///
    /// let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    /// listener.set_nonblocking(true).expect("Cannot set non-blocking");
    ///
    /// # fn wait_for_fd() { unimplemented!() }
    /// # fn handle_connection(stream: std::net::TcpStream) { unimplemented!() }
    /// for stream in listener.incoming() {
    ///     match stream {
    ///         Ok(s) => {
    ///             // do something with the TcpStream
    ///             handle_connection(s);
    ///         }
    ///         Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
    ///             // wait until network socket is ready, typically implemented
    ///             // via platform-specific APIs such as epoll or IOCP
    ///             wait_for_fd();
    ///             continue;
    ///         }
    ///         Err(e) => panic!("encountered IO error: {e}"),
    ///     }
    /// }
    /// ```
    #[stable(feature = "net2_mutators", since = "1.9.0")]
    pub fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        self.0.set_nonblocking(nonblocking)
    }
}

// In addition to the `impl`s here, `TcpListener` also has `impl`s for
// `AsFd`/`From<OwnedFd>`/`Into<OwnedFd>` and
// `AsRawFd`/`IntoRawFd`/`FromRawFd`, on Unix and WASI, and
// `AsSocket`/`From<OwnedSocket>`/`Into<OwnedSocket>` and
// `AsRawSocket`/`IntoRawSocket`/`FromRawSocket` on Windows.

#[stable(feature = "rust1", since = "1.0.0")]
impl<'a> Iterator for Incoming<'a> {
    type Item = io::Result<TcpStream>;
    fn next(&mut self) -> Option<io::Result<TcpStream>> {
        Some(self.listener.accept().map(|p| p.0))
    }
}

#[stable(feature = "tcp_listener_incoming_fused_iterator", since = "1.64.0")]
impl FusedIterator for Incoming<'_> {}

#[unstable(feature = "tcplistener_into_incoming", issue = "88373")]
impl Iterator for IntoIncoming {
    type Item = io::Result<TcpStream>;
    fn next(&mut self) -> Option<io::Result<TcpStream>> {
        Some(self.listener.accept().map(|p| p.0))
    }
}

#[unstable(feature = "tcplistener_into_incoming", issue = "88373")]
impl FusedIterator for IntoIncoming {}

impl AsInner<net_imp::TcpListener> for TcpListener {
    #[inline]
    fn as_inner(&self) -> &net_imp::TcpListener {
        &self.0
    }
}

impl FromInner<net_imp::TcpListener> for TcpListener {
    fn from_inner(inner: net_imp::TcpListener) -> TcpListener {
        TcpListener(inner)
    }
}

impl IntoInner<net_imp::TcpListener> for TcpListener {
    fn into_inner(self) -> net_imp::TcpListener {
        self.0
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Debug for TcpListener {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
