//! 多生產者、單消費者 FIFO 佇列通訊原語。
//!
//! 此模組提供基於訊息的通道通訊功能，具體定義了三種型別：
//!
//! * [`Sender`]
//! * [`SyncSender`]
//! * [`Receiver`]
//!
//! [`Sender`] 或 [`SyncSender`] 用於向 [`Receiver`] 傳送資料。兩種
//! 傳送者都可以複製（多生產者），使得多個執行緒可以同時傳送資料給
//! 一個接收者（單消費者）。
//!
//! 這些通道有兩種類型：
//!
//! 1. 非同步、無限緩衝的通道。[`channel`] 函式會回傳一個 `(Sender, Receiver)`
//!    元組，其中所有的傳送操作都是**非同步**的（永遠不會阻塞）。
//!    此通道在概念上擁有無限的緩衝區。
//!
//! 2. 同步、有界的通道。[`sync_channel`] 函式會回傳一個 `(SyncSender, Receiver)`
//!    元組，其中待處理訊息的儲存空間是一個預先分配的固定大小緩衝區。
//!    所有傳送操作都會**同步**阻塞，直到有可用的緩衝區空間為止。注意
//!    允許界限為 0，這會讓通道成為「會合」通道，其中每個傳送者原子地
//!    將訊息交給接收者。
//!
//! [`send`]: Sender::send
//!
//! ## 斷線
//!
//! 通道上的傳送和接收操作都會回傳一個 [`Result`]，
//! 表明操作是否成功。操作失敗通常表示通道的另一半已在其對應的執行緒中
//! 被丟棄而「掛斷」。
//!
//! 一旦通道的某一半被釋放，大多數操作就無法繼續進行，
//! 因此會回傳 [`Err`]。許多應用程式會繼續對此模組回傳的結果呼叫 [`unwrap`]，
//! 當某個執行緒意外終止時會引發錯誤傳播。
//!
//! [`unwrap`]: Result::unwrap
//!
//! # 範例
//!
//! 簡單用法：
//!
//! ```
//! use std::thread;
//! use std::sync::mpsc::channel;
//!
//! // Create a simple streaming channel
//! let (tx, rx) = channel();
//! thread::spawn(move || {
//!     tx.send(10).unwrap();
//! });
//! assert_eq!(rx.recv().unwrap(), 10);
//! ```
//!
//! 共享用法：
//!
//! ```
//! use std::thread;
//! use std::sync::mpsc::channel;
//!
//! // Create a shared channel that can be sent along from many threads
//! // where tx is the sending half (tx for transmission), and rx is the receiving
//! // half (rx for receiving).
//! let (tx, rx) = channel();
//! for i in 0..10 {
//!     let tx = tx.clone();
//!     thread::spawn(move || {
//!         tx.send(i).unwrap();
//!     });
//! }
//!
//! for _ in 0..10 {
//!     let j = rx.recv().unwrap();
//!     assert!(0 <= j && j < 10);
//! }
//! ```
//!
//! 傳播 panic：
//!
//! ```
//! use std::sync::mpsc::channel;
//!
//! // The call to recv() will return an error because the channel has already
//! // hung up (or been deallocated)
//! let (tx, rx) = channel::<i32>();
//! drop(tx);
//! assert!(rx.recv().is_err());
//! ```
//!
//! 同步通道：
//!
//! ```
//! use std::thread;
//! use std::sync::mpsc::sync_channel;
//!
//! let (tx, rx) = sync_channel::<i32>(0);
//! thread::spawn(move || {
//!     // This will wait for the parent thread to start receiving
//!     tx.send(53).unwrap();
//! });
//! rx.recv().unwrap();
//! ```
//!
//! 無界接收迴圈：
//!
//! ```
//! use std::sync::mpsc::sync_channel;
//! use std::thread;
//!
//! let (tx, rx) = sync_channel(3);
//!
//! for _ in 0..3 {
//!     // It would be the same without thread and clone here
//!     // since there will still be one `tx` left.
//!     let tx = tx.clone();
//!     // cloned tx dropped within thread
//!     thread::spawn(move || tx.send("ok").unwrap());
//! }
//!
//! // Drop the last sender to stop `rx` waiting for message.
//! // The program will not complete if we comment this out.
//! // **All** `tx` needs to be dropped for `rx` to have `Err`.
//! drop(tx);
//!
//! // Unbounded receiver waiting for all senders to complete.
//! while let Ok(msg) = rx.recv() {
//!     println!("{msg}");
//! }
//!
//! println!("completed");
//! ```

#![stable(feature = "rust1", since = "1.0.0")]

// MPSC channels are built as a wrapper around MPMC channels, which
// were ported from the `crossbeam-channel` crate. MPMC channels are
// not exposed publicly, but if you are curious about the implementation,
// that's where everything is.

use crate::sync::mpmc;
use crate::time::{Duration, Instant};
use crate::{error, fmt};

/// Rust 的 [`channel`]（或 [`sync_channel`]）型別的接收半端。
/// 此半端只能由一個執行緒擁有。
///
/// 傳送到通道的訊息可以使用 [`recv`] 來取得。
///
/// [`recv`]: Receiver::recv
///
/// # 範例
///
/// ```rust
/// use std::sync::mpsc::channel;
/// use std::thread;
/// use std::time::Duration;
///
/// let (send, recv) = channel();
///
/// thread::spawn(move || {
///     send.send("Hello world!").unwrap();
///     thread::sleep(Duration::from_secs(2)); // block for two seconds
///     send.send("Delayed for 2 seconds").unwrap();
/// });
///
/// println!("{}", recv.recv().unwrap()); // Received immediately
/// println!("Waiting...");
/// println!("{}", recv.recv().unwrap()); // Received after 2 seconds
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "Receiver")]
pub struct Receiver<T> {
    inner: mpmc::Receiver<T>,
}

// The receiver port can be sent from place to place, so long as it
// is not used to receive non-sendable things.
#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T: Send> Send for Receiver<T> {}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> !Sync for Receiver<T> {}

/// 在 [`Receiver`] 上遍歷訊息的疊代器，由 [`iter`] 建立。
///
/// 每次呼叫 [`next`] 時，此疊代器都會阻塞，
/// 等待新訊息，當對應的通道掛斷時會回傳 [`None`]。
///
/// [`iter`]: Receiver::iter
/// [`next`]: Iterator::next
///
/// # 範例
///
/// ```rust
/// use std::sync::mpsc::channel;
/// use std::thread;
///
/// let (send, recv) = channel();
///
/// thread::spawn(move || {
///     send.send(1u8).unwrap();
///     send.send(2u8).unwrap();
///     send.send(3u8).unwrap();
/// });
///
/// for x in recv.iter() {
///     println!("Got: {x}");
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
pub struct Iter<'a, T: 'a> {
    rx: &'a Receiver<T>,
}

/// 嘗試產出 [`Receiver`] 所有待處理值的疊代器，由 [`try_iter`] 建立。
///
/// 當沒有剩餘待處理的值或對應的通道已掛斷時，會回傳 [`None`]。
///
/// 此疊代器永遠不會阻塞呼叫者以等待資料可用。它會直接回傳 [`None`]。
///
/// [`try_iter`]: Receiver::try_iter
///
/// # 範例
///
/// ```rust
/// use std::sync::mpsc::channel;
/// use std::thread;
/// use std::time::Duration;
///
/// let (sender, receiver) = channel();
///
/// // Nothing is in the buffer yet
/// assert!(receiver.try_iter().next().is_none());
/// println!("Nothing in the buffer...");
///
/// thread::spawn(move || {
///     sender.send(1).unwrap();
///     sender.send(2).unwrap();
///     sender.send(3).unwrap();
/// });
///
/// println!("Going to sleep...");
/// thread::sleep(Duration::from_secs(2)); // block for two seconds
///
/// for x in receiver.try_iter() {
///     println!("Got: {x}");
/// }
/// ```
#[stable(feature = "receiver_try_iter", since = "1.15.0")]
#[derive(Debug)]
pub struct TryIter<'a, T: 'a> {
    rx: &'a Receiver<T>,
}

/// 在 [`Receiver`] 上擁有訊息所有權的疊代器，由 [`into_iter`] 建立。
///
/// 每次呼叫 [`next`] 時，此疊代器都會阻塞，等待新訊息，
/// 如果對應的通道已掛斷則會回傳 [`None`]。
///
/// [`into_iter`]: Receiver::into_iter
/// [`next`]: Iterator::next
///
/// # 範例
///
/// ```rust
/// use std::sync::mpsc::channel;
/// use std::thread;
///
/// let (send, recv) = channel();
///
/// thread::spawn(move || {
///     send.send(1u8).unwrap();
///     send.send(2u8).unwrap();
///     send.send(3u8).unwrap();
/// });
///
/// for x in recv.into_iter() {
///     println!("Got: {x}");
/// }
/// ```
#[stable(feature = "receiver_into_iter", since = "1.1.0")]
#[derive(Debug)]
pub struct IntoIter<T> {
    rx: Receiver<T>,
}

/// Rust 非同步 [`channel`] 型別的傳送半端。
///
/// 可以透過 [`send`] 在此通道上傳送訊息。
///
/// 注意：所有的傳送者（原始的以及其複製品）都需要被丟棄，
/// 接收者才會停止阻塞以透過 [`Receiver::recv`] 接收訊息。
///
/// [`send`]: Sender::send
///
/// # 範例
///
/// ```rust
/// use std::sync::mpsc::channel;
/// use std::thread;
///
/// let (sender, receiver) = channel();
/// let sender2 = sender.clone();
///
/// // First thread owns sender
/// thread::spawn(move || {
///     sender.send(1).unwrap();
/// });
///
/// // Second thread owns sender2
/// thread::spawn(move || {
///     sender2.send(2).unwrap();
/// });
///
/// let msg = receiver.recv().unwrap();
/// let msg2 = receiver.recv().unwrap();
///
/// assert_eq!(3, msg + msg2);
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
pub struct Sender<T> {
    inner: mpmc::Sender<T>,
}

// The send port can be sent from place to place, so long as it
// is not used to send non-sendable things.
#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T: Send> Send for Sender<T> {}

#[stable(feature = "mpsc_sender_sync", since = "1.72.0")]
unsafe impl<T: Send> Sync for Sender<T> {}

/// Rust 同步 [`sync_channel`] 型別的傳送半端。
///
/// 可以透過 [`send`] 或 [`try_send`] 在此通道上傳送訊息。
///
/// 如果內部緩衝區沒有空間，[`send`] 會阻塞。
///
/// [`send`]: SyncSender::send
/// [`try_send`]: SyncSender::try_send
///
/// # 範例
///
/// ```rust
/// use std::sync::mpsc::sync_channel;
/// use std::thread;
///
/// // Create a sync_channel with buffer size 2
/// let (sync_sender, receiver) = sync_channel(2);
/// let sync_sender2 = sync_sender.clone();
///
/// // First thread owns sync_sender
/// thread::spawn(move || {
///     sync_sender.send(1).unwrap();
///     sync_sender.send(2).unwrap();
/// });
///
/// // Second thread owns sync_sender2
/// thread::spawn(move || {
///     sync_sender2.send(3).unwrap();
///     // thread will now block since the buffer is full
///     println!("Thread unblocked!");
/// });
///
/// let mut msg;
///
/// msg = receiver.recv().unwrap();
/// println!("message {msg} received");
///
/// // "Thread unblocked!" will be printed now
///
/// msg = receiver.recv().unwrap();
/// println!("message {msg} received");
///
/// msg = receiver.recv().unwrap();
///
/// println!("message {msg} received");
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
pub struct SyncSender<T> {
    inner: mpmc::Sender<T>,
}

#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T: Send> Send for SyncSender<T> {}

/// 從**通道**的 [`Sender::send`] 或 [`SyncSender::send`]
/// 函式回傳的錯誤。
///
/// **傳送**操作只有在通道的接收端斷線時才會失敗，
/// 這意味著資料永遠無法被接收。錯誤包含正在傳送的資料作為載荷，
/// 以便可以取回它。
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(PartialEq, Eq, Clone, Copy)]
pub struct SendError<T>(#[stable(feature = "rust1", since = "1.0.0")] pub T);

/// 從 [`Receiver`] 的 [`recv`] 函式回傳的錯誤。
///
/// [`recv`] 操作只有在 [`channel`]（或 [`sync_channel`]）的傳送半端斷線時
/// 才會失敗，這意味著將不再接收任何訊息。
///
/// [`recv`]: Receiver::recv
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct RecvError;

/// 此列舉是 [`try_recv`] 被呼叫時無法回傳資料的可能原因列表。
/// 這可能發生在 [`channel`] 和 [`sync_channel`] 兩者上。
///
/// [`try_recv`]: Receiver::try_recv
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
#[stable(feature = "rust1", since = "1.0.0")]
pub enum TryRecvError {
    /// 此**通道**目前是空的，但**傳送者**尚未斷線，
    /// 因此資料可能稍後才會出現。
    #[stable(feature = "rust1", since = "1.0.0")]
    Empty,

    /// **通道**的傳送半端已斷線，此後將不再有任何資料被接收。
    #[stable(feature = "rust1", since = "1.0.0")]
    Disconnected,
}

/// 此列舉是 [`recv_timeout`] 被呼叫時無法回傳資料的可能錯誤列表。
/// 這可能發生在 [`channel`] 和 [`sync_channel`] 兩者上。
///
/// [`recv_timeout`]: Receiver::recv_timeout
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
#[stable(feature = "mpsc_recv_timeout", since = "1.12.0")]
pub enum RecvTimeoutError {
    /// 此**通道**目前是空的，但**傳送者**尚未斷線，
    /// 因此資料可能稍後才會出現。
    #[stable(feature = "mpsc_recv_timeout", since = "1.12.0")]
    Timeout,
    /// **通道**的傳送半端已斷線，此後將不再有任何資料被接收。
    #[stable(feature = "mpsc_recv_timeout", since = "1.12.0")]
    Disconnected,
}

/// 此列舉是 [`try_send`] 方法可能的錯誤結果列表。
///
/// [`try_send`]: SyncSender::try_send
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum TrySendError<T> {
    /// 資料無法在 [`sync_channel`] 上傳送，因為這樣做需要呼叫者阻塞以傳送資料。
    ///
    /// 如果這是一個有緩衝區的通道，則緩衝區此時已滿。如果
    /// 這不是一個有緩衝區的通道，則沒有可用的 [`Receiver`] 來接收資料。
    #[stable(feature = "rust1", since = "1.0.0")]
    Full(#[stable(feature = "rust1", since = "1.0.0")] T),

    /// 此 [`sync_channel`] 的接收半端已斷線，因此資料無法被傳送。
    /// 在此情況下，資料會被回傳給呼叫者。
    #[stable(feature = "rust1", since = "1.0.0")]
    Disconnected(#[stable(feature = "rust1", since = "1.0.0")] T),
}

/// 建立一個新的非同步通道，回傳傳送者/接收者兩端。
///
/// 所有在 [`Sender`] 上傳送的資料都會按照傳送順序出現在 [`Receiver`] 上，
/// 且不會有任何 [`send`] 阻塞呼叫執行緒（此通道有「無限緩衝區」，
/// 不像 [`sync_channel`] 在達到緩衝區限制後會阻塞）。
/// 當至少有一個 [`Sender`] 存活（包括複製品）時，
/// [`recv`] 會阻塞直到訊息可用。
///
/// [`Sender`] 可以被複製以多次 [`send`] 到同一個通道，但只支援一個 [`Receiver`]。
///
/// 如果在使用 [`Sender`] 嘗試 [`send`] 時 [`Receiver`] 斷線，
/// [`send`] 方法會回傳 [`SendError`]。同樣地，如果在嘗試 [`recv`] 時
/// [`Sender`] 斷線，[`recv`] 方法會回傳 [`RecvError`]。
///
/// [`send`]: Sender::send
/// [`recv`]: Receiver::recv
///
/// # 範例
///
/// ```
/// use std::sync::mpsc::channel;
/// use std::thread;
///
/// let (sender, receiver) = channel();
///
/// // Spawn off an expensive computation
/// thread::spawn(move || {
/// #   fn expensive_computation() {}
///     sender.send(expensive_computation()).unwrap();
/// });
///
/// // Do some useful work for a while
///
/// // Let's see what that answer was
/// println!("{:?}", receiver.recv().unwrap());
/// ```
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let (tx, rx) = mpmc::channel();
    (Sender { inner: tx }, Receiver { inner: rx })
}

/// 建立一個新的同步、有界通道。
///
/// 所有在 [`SyncSender`] 上傳送的資料都會按照傳送順序出現在 [`Receiver`] 上。
/// 和非同步 [`channel`] 一樣，[`Receiver`] 會阻塞直到訊息可用。
/// 然而，`sync_channel` 在傳送者的語義上有很大的不同。
///
/// 此通道有一個內部緩衝區，訊息將在其中排隊。
/// `bound` 指定緩衝區大小。當內部緩衝區滿時，
/// 後續的傳送操作將*阻塞*等待緩衝區空出來。注意緩衝區大小為 0 是有效的，
/// 此時這成為「會合通道」，每個 [`send`] 都不會回傳直到與其配對的 [`recv`]。
///
/// [`SyncSender`] 可以被複製以多次 [`send`] 到同一個通道，但只支援一個 [`Receiver`]。
///
/// 和非同步通道一樣，如果在使用 [`SyncSender`] 嘗試 [`send`] 時 [`Receiver`] 斷線，
/// [`send`] 方法會回傳 [`SendError`]。同樣地，如果在嘗試 [`recv`] 時 [`SyncSender`] 斷線，
/// [`recv`] 方法會回傳 [`RecvError`]。
///
/// [`send`]: SyncSender::send
/// [`recv`]: Receiver::recv
///
/// # 範例
///
/// ```
/// use std::sync::mpsc::sync_channel;
/// use std::thread;
///
/// let (sender, receiver) = sync_channel(1);
///
/// // this returns immediately
/// sender.send(1).unwrap();
///
/// thread::spawn(move || {
///     // this will block until the previous message has been received
///     sender.send(2).unwrap();
/// });
///
/// assert_eq!(receiver.recv().unwrap(), 1);
/// assert_eq!(receiver.recv().unwrap(), 2);
/// ```
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn sync_channel<T>(bound: usize) -> (SyncSender<T>, Receiver<T>) {
    let (tx, rx) = mpmc::sync_channel(bound);
    (SyncSender { inner: tx }, Receiver { inner: rx })
}

////////////////////////////////////////////////////////////////////////////////
// Sender
////////////////////////////////////////////////////////////////////////////////

impl<T> Sender<T> {
    /// 嘗試在此通道上傳送一個值，如果無法傳送則回傳該值。
    ///
    /// 當確定通道的另一端尚未掛斷時，傳送成功。傳送失敗則是
    /// 對應的接收者已被釋放的情況。注意回傳值為 [`Err`] 意味著
    /// 資料將永遠不會被接收，但回傳值為 [`Ok`] 並*不*意味著資料
    /// 一定會被接收。對應的接收者可能在此函式回傳 [`Ok`] 後立即掛斷。
    ///
    /// 此方法永遠不會阻塞當前執行緒。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::mpsc::channel;
    ///
    /// let (tx, rx) = channel();
    ///
    /// // This send is always successful
    /// tx.send(1).unwrap();
    ///
    /// // This send will fail because the receiver is gone
    /// drop(rx);
    /// assert_eq!(tx.send(1).unwrap_err().0, 1);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn send(&self, t: T) -> Result<(), SendError<T>> {
        self.inner.send(t)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> Clone for Sender<T> {
    /// 複製一個傳送者以傳送給其他執行緒。
    ///
    /// 注意，請注意傳送者的生命週期，因為所有傳送者
    ///（包括原始的）都需要被丟棄，才能讓 [`Receiver::recv`] 停止阻塞。
    fn clone(&self) -> Sender<T> {
        Sender { inner: self.inner.clone() }
    }
}

#[stable(feature = "mpsc_debug", since = "1.8.0")]
impl<T> fmt::Debug for Sender<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sender").finish_non_exhaustive()
    }
}

////////////////////////////////////////////////////////////////////////////////
// SyncSender
////////////////////////////////////////////////////////////////////////////////

impl<T> SyncSender<T> {
    /// 在此同步通道上傳送一個值。
    ///
    /// 此函式會*阻塞*直到內部緩衝區有空間可用，或有接收者可以接收訊息。
    ///
    /// 注意，如果此通道有緩衝區，傳送成功並*不*保證接收者一定會看到資料。
    /// 項目可能被放入內部緩衝區，等待接收者稍後接收。
    /// 但如果緩衝區大小為 0，通道會成為會合通道，如果此函式回傳成功，
    /// 則保證接收者確實已接收到資料。
    ///
    /// 此函式永遠不會 panic，但如果 [`Receiver`] 已斷線且不再能接收
    /// 資訊，它可能回傳 [`Err`]。
    ///
    /// # 範例
    ///
    /// ```rust
    /// use std::sync::mpsc::sync_channel;
    /// use std::thread;
    ///
    /// // Create a rendezvous sync_channel with buffer size 0
    /// let (sync_sender, receiver) = sync_channel(0);
    ///
    /// thread::spawn(move || {
    ///    println!("sending message...");
    ///    sync_sender.send(1).unwrap();
    ///    // Thread is now blocked until the message is received
    ///
    ///    println!("...message received!");
    /// });
    ///
    /// let msg = receiver.recv().unwrap();
    /// assert_eq!(1, msg);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn send(&self, t: T) -> Result<(), SendError<T>> {
        self.inner.send(t)
    }

    /// 嘗試在此通道上傳送一個值，不阻塞。
    ///
    /// 此方法與 [`send`] 的不同之處在於，如果通道的緩衝區已滿或沒有接收者
    /// 等待接收資料時，它會立即回傳。與 [`send`] 相比，此函式有兩種失敗情況
    /// 而不是一種（一種是斷線，一種是緩衝區已滿）。
    ///
    /// 有關此函式成功時接收者是否已接收到資料的保證說明，請參閱 [`send`]。
    ///
    /// [`send`]: Self::send
    ///
    /// # 範例
    ///
    /// ```rust
    /// use std::sync::mpsc::sync_channel;
    /// use std::thread;
    ///
    /// // Create a sync_channel with buffer size 1
    /// let (sync_sender, receiver) = sync_channel(1);
    /// let sync_sender2 = sync_sender.clone();
    ///
    /// // First thread owns sync_sender
    /// let handle1 = thread::spawn(move || {
    ///     sync_sender.send(1).unwrap();
    ///     sync_sender.send(2).unwrap();
    ///     // Thread blocked
    /// });
    ///
    /// // Second thread owns sync_sender2
    /// let handle2 = thread::spawn(move || {
    ///     // This will return an error and send
    ///     // no message if the buffer is full
    ///     let _ = sync_sender2.try_send(3);
    /// });
    ///
    /// let mut msg;
    /// msg = receiver.recv().unwrap();
    /// println!("message {msg} received");
    ///
    /// msg = receiver.recv().unwrap();
    /// println!("message {msg} received");
    ///
    /// // Third message may have never been sent
    /// match receiver.try_recv() {
    ///     Ok(msg) => println!("message {msg} received"),
    ///     Err(_) => println!("the third message was never sent"),
    /// }
    ///
    /// // Wait for threads to complete
    /// handle1.join().unwrap();
    /// handle2.join().unwrap();
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn try_send(&self, t: T) -> Result<(), TrySendError<T>> {
        self.inner.try_send(t)
    }

    // Attempts to send for a value on this receiver, returning an error if the
    // corresponding channel has hung up, or if it waits more than `timeout`.
    //
    // This method is currently only used for tests.
    #[unstable(issue = "none", feature = "std_internals")]
    #[doc(hidden)]
    pub fn send_timeout(&self, t: T, timeout: Duration) -> Result<(), mpmc::SendTimeoutError<T>> {
        self.inner.send_timeout(t, timeout)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> Clone for SyncSender<T> {
    fn clone(&self) -> SyncSender<T> {
        SyncSender { inner: self.inner.clone() }
    }
}

#[stable(feature = "mpsc_debug", since = "1.8.0")]
impl<T> fmt::Debug for SyncSender<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyncSender").finish_non_exhaustive()
    }
}

////////////////////////////////////////////////////////////////////////////////
// Receiver
////////////////////////////////////////////////////////////////////////////////

impl<T> Receiver<T> {
    /// 嘗試在不阻塞的情況下回傳此接收者的待處理值。
    ///
    /// 此方法永遠不會阻塞呼叫者以等待資料可用。它總是立即回傳，
    /// 並帶有通道上可能的待處理資料選項。
    ///
    /// 這對於在決定阻塞接收者之前進行「樂觀檢查」非常有用。
    ///
    /// 與 [`recv`] 相比，此函式有兩種失敗情況而不是一種
    ///（一種是斷線，一種是緩衝區為空）。
    ///
    /// [`recv`]: Self::recv
    ///
    /// # 範例
    ///
    /// ```rust
    /// use std::sync::mpsc::{Receiver, channel};
    ///
    /// let (_, receiver): (_, Receiver<i32>) = channel();
    ///
    /// assert!(receiver.try_recv().is_err());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn try_recv(&self) -> Result<T, TryRecvError> {
        self.inner.try_recv()
    }

    /// 嘗試等待此接收者的值，如果對應的通道已掛斷則回傳錯誤。
    ///
    /// 如果沒有可用資料且可能有更多資料被傳送（至少有一個傳送者仍然存在），
    /// 此函式將始終阻塞當前執行緒。一旦訊息被傳送到對應的 [`Sender`]
    ///（或 [`SyncSender`]），此接收者將喚醒並回傳該訊息。
    ///
    /// 如果對應的 [`Sender`] 已斷線，或在此呼叫阻塞時斷線，
    /// 此呼叫將喚醒並回傳 [`Err`]，表示此通道上不再能接收任何訊息。
    /// 但是，由於通道是有緩衝的，斷線之前傳送的訊息仍然可以正常接收。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::mpsc;
    /// use std::thread;
    ///
    /// let (send, recv) = mpsc::channel();
    /// let handle = thread::spawn(move || {
    ///     send.send(1u8).unwrap();
    /// });
    ///
    /// handle.join().unwrap();
    ///
    /// assert_eq!(Ok(1), recv.recv());
    /// ```
    ///
    /// 緩衝行為：
    ///
    /// ```
    /// use std::sync::mpsc;
    /// use std::thread;
    /// use std::sync::mpsc::RecvError;
    ///
    /// let (send, recv) = mpsc::channel();
    /// let handle = thread::spawn(move || {
    ///     send.send(1u8).unwrap();
    ///     send.send(2).unwrap();
    ///     send.send(3).unwrap();
    ///     drop(send);
    /// });
    ///
    /// // wait for the thread to join so we ensure the sender is dropped
    /// handle.join().unwrap();
    ///
    /// assert_eq!(Ok(1), recv.recv());
    /// assert_eq!(Ok(2), recv.recv());
    /// assert_eq!(Ok(3), recv.recv());
    /// assert_eq!(Err(RecvError), recv.recv());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn recv(&self) -> Result<T, RecvError> {
        self.inner.recv()
    }

    /// 嘗試等待此接收者的值，如果對應的通道已掛斷或等待超過 `timeout` 則回傳錯誤。
    ///
    /// 如果沒有可用資料且可能有更多資料被傳送（至少有一個傳送者仍然存在），
    /// 此函式將始終阻塞當前執行緒。一旦訊息被傳送到對應的 [`Sender`]
    ///（或 [`SyncSender`]），此接收者將喚醒並回傳該訊息。
    ///
    /// 如果對應的 [`Sender`] 已斷線，或在此呼叫阻塞時斷線，
    /// 此呼叫將喚醒並回傳 [`Err`]，表示此通道上不再能接收任何訊息。
    /// 但是，由於通道是有緩衝的，斷線之前傳送的訊息仍然可以正常接收。
    ///
    /// # 範例
    ///
    /// 在超時之前成功接收值：
    ///
    /// ```no_run
    /// use std::thread;
    /// use std::time::Duration;
    /// use std::sync::mpsc;
    ///
    /// let (send, recv) = mpsc::channel();
    ///
    /// thread::spawn(move || {
    ///     send.send('a').unwrap();
    /// });
    ///
    /// assert_eq!(
    ///     recv.recv_timeout(Duration::from_millis(400)),
    ///     Ok('a')
    /// );
    /// ```
    ///
    /// 達到超時時接收到錯誤：
    ///
    /// ```no_run
    /// use std::thread;
    /// use std::time::Duration;
    /// use std::sync::mpsc;
    ///
    /// let (send, recv) = mpsc::channel();
    ///
    /// thread::spawn(move || {
    ///     thread::sleep(Duration::from_millis(800));
    ///     send.send('a').unwrap();
    /// });
    ///
    /// assert_eq!(
    ///     recv.recv_timeout(Duration::from_millis(400)),
    ///     Err(mpsc::RecvTimeoutError::Timeout)
    /// );
    /// ```
    #[stable(feature = "mpsc_recv_timeout", since = "1.12.0")]
    pub fn recv_timeout(&self, timeout: Duration) -> Result<T, RecvTimeoutError> {
        self.inner.recv_timeout(timeout)
    }

    /// 嘗試等待此接收者的值，如果對應的通道已掛斷或到達 `deadline` 則回傳錯誤。
    ///
    /// 如果沒有可用資料且可能有更多資料被傳送，此函式將始終阻塞當前執行緒。
    /// 一旦訊息被傳送到對應的 [`Sender`]（或 [`SyncSender`]），
    /// 此接收者將喚醒並回傳該訊息。
    ///
    /// 如果對應的 [`Sender`] 已斷線，或在此呼叫阻塞時斷線，
    /// 此呼叫將喚醒並回傳 [`Err`]，表示此通道上不再能接收任何訊息。
    /// 但是，由於通道是有緩衝的，斷線之前傳送的訊息仍然可以正常接收。
    ///
    /// # 範例
    ///
    /// 在到達截止時間之前成功接收值：
    ///
    /// ```no_run
    /// #![feature(deadline_api)]
    /// use std::thread;
    /// use std::time::{Duration, Instant};
    /// use std::sync::mpsc;
    ///
    /// let (send, recv) = mpsc::channel();
    ///
    /// thread::spawn(move || {
    ///     send.send('a').unwrap();
    /// });
    ///
    /// assert_eq!(
    ///     recv.recv_deadline(Instant::now() + Duration::from_millis(400)),
    ///     Ok('a')
    /// );
    /// ```
    ///
    /// 到達截止時間時接收到錯誤：
    ///
    /// ```no_run
    /// #![feature(deadline_api)]
    /// use std::thread;
    /// use std::time::{Duration, Instant};
    /// use std::sync::mpsc;
    ///
    /// let (send, recv) = mpsc::channel();
    ///
    /// thread::spawn(move || {
    ///     thread::sleep(Duration::from_millis(800));
    ///     send.send('a').unwrap();
    /// });
    ///
    /// assert_eq!(
    ///     recv.recv_deadline(Instant::now() + Duration::from_millis(400)),
    ///     Err(mpsc::RecvTimeoutError::Timeout)
    /// );
    /// ```
    #[unstable(feature = "deadline_api", issue = "46316")]
    pub fn recv_deadline(&self, deadline: Instant) -> Result<T, RecvTimeoutError> {
        self.inner.recv_deadline(deadline)
    }

    /// 回傳一個會阻塞等待訊息的疊代器，但永遠不會 [`panic!`]。
    /// 當通道掛斷時它會回傳 [`None`]。
    ///
    /// # 範例
    ///
    /// ```rust
    /// use std::sync::mpsc::channel;
    /// use std::thread;
    ///
    /// let (send, recv) = channel();
    ///
    /// thread::spawn(move || {
    ///     send.send(1).unwrap();
    ///     send.send(2).unwrap();
    ///     send.send(3).unwrap();
    /// });
    ///
    /// let mut iter = recv.iter();
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), Some(3));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn iter(&self) -> Iter<'_, T> {
        Iter { rx: self }
    }

    /// 回傳一個嘗試產出所有待處理值的疊代器。
    /// 如果沒有更多待處理的值或通道已掛斷，它會回傳 `None`。
    /// 此疊代器永遠不會 [`panic!`] 或透過等待值來阻塞使用者。
    ///
    /// # 範例
    ///
    /// ```no_run
    /// use std::sync::mpsc::channel;
    /// use std::thread;
    /// use std::time::Duration;
    ///
    /// let (sender, receiver) = channel();
    ///
    /// // nothing is in the buffer yet
    /// assert!(receiver.try_iter().next().is_none());
    ///
    /// thread::spawn(move || {
    ///     thread::sleep(Duration::from_secs(1));
    ///     sender.send(1).unwrap();
    ///     sender.send(2).unwrap();
    ///     sender.send(3).unwrap();
    /// });
    ///
    /// // nothing is in the buffer yet
    /// assert!(receiver.try_iter().next().is_none());
    ///
    /// // block for two seconds
    /// thread::sleep(Duration::from_secs(2));
    ///
    /// let mut iter = receiver.try_iter();
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), Some(3));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[stable(feature = "receiver_try_iter", since = "1.15.0")]
    pub fn try_iter(&self) -> TryIter<'_, T> {
        TryIter { rx: self }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.rx.recv().ok()
    }
}

#[stable(feature = "receiver_try_iter", since = "1.15.0")]
impl<'a, T> Iterator for TryIter<'a, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.rx.try_recv().ok()
    }
}

#[stable(feature = "receiver_into_iter", since = "1.1.0")]
impl<'a, T> IntoIterator for &'a Receiver<T> {
    type Item = T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

#[stable(feature = "receiver_into_iter", since = "1.1.0")]
impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.rx.recv().ok()
    }
}

#[stable(feature = "receiver_into_iter", since = "1.1.0")]
impl<T> IntoIterator for Receiver<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> IntoIter<T> {
        IntoIter { rx: self }
    }
}

#[stable(feature = "mpsc_debug", since = "1.8.0")]
impl<T> fmt::Debug for Receiver<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Receiver").finish_non_exhaustive()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> fmt::Debug for SendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SendError").finish_non_exhaustive()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> fmt::Display for SendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        "sending on a closed channel".fmt(f)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> error::Error for SendError<T> {}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> fmt::Debug for TrySendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            TrySendError::Full(..) => f.debug_tuple("TrySendError::Full").finish_non_exhaustive(),
            TrySendError::Disconnected(..) => {
                f.debug_tuple("TrySendError::Disconnected").finish_non_exhaustive()
            }
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> fmt::Display for TrySendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            TrySendError::Full(..) => "sending on a full channel".fmt(f),
            TrySendError::Disconnected(..) => "sending on a closed channel".fmt(f),
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T> error::Error for TrySendError<T> {}

#[stable(feature = "mpsc_error_conversions", since = "1.24.0")]
impl<T> From<SendError<T>> for TrySendError<T> {
    /// 將 `SendError<T>` 轉換為 `TrySendError<T>`。
    ///
    /// 此轉換始終回傳包含 `SendError<T>` 中資料的 `TrySendError::Disconnected`。
    ///
    /// 不會在堆積上分配任何資料。
    fn from(err: SendError<T>) -> TrySendError<T> {
        match err {
            SendError(t) => TrySendError::Disconnected(t),
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Display for RecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        "receiving on a closed channel".fmt(f)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl error::Error for RecvError {}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Display for TryRecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            TryRecvError::Empty => "receiving on an empty channel".fmt(f),
            TryRecvError::Disconnected => "receiving on a closed channel".fmt(f),
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl error::Error for TryRecvError {}

#[stable(feature = "mpsc_error_conversions", since = "1.24.0")]
impl From<RecvError> for TryRecvError {
    /// 將 `RecvError` 轉換為 `TryRecvError`。
    ///
    /// 此轉換始終回傳 `TryRecvError::Disconnected`。
    ///
    /// 不會在堆積上分配任何資料。
    fn from(err: RecvError) -> TryRecvError {
        match err {
            RecvError => TryRecvError::Disconnected,
        }
    }
}

#[stable(feature = "mpsc_recv_timeout_error", since = "1.15.0")]
impl fmt::Display for RecvTimeoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            RecvTimeoutError::Timeout => "timed out waiting on channel".fmt(f),
            RecvTimeoutError::Disconnected => "channel is empty and sending half is closed".fmt(f),
        }
    }
}

#[stable(feature = "mpsc_recv_timeout_error", since = "1.15.0")]
impl error::Error for RecvTimeoutError {}

#[stable(feature = "mpsc_error_conversions", since = "1.24.0")]
impl From<RecvError> for RecvTimeoutError {
    /// 將 `RecvError` 轉換為 `RecvTimeoutError`。
    ///
    /// 此轉換始終回傳 `RecvTimeoutError::Disconnected`。
    ///
    /// 不會在堆積上分配任何資料。
    fn from(err: RecvError) -> RecvTimeoutError {
        match err {
            RecvError => RecvTimeoutError::Disconnected,
        }
    }
}
