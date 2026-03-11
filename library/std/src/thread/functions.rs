//! 自由函式。

use super::builder::Builder;
use super::current::current;
use super::join_handle::JoinHandle;
use crate::mem::forget;
use crate::num::NonZero;
use crate::sys::thread as imp;
use crate::time::{Duration, Instant};
use crate::{io, panicking};

/// 建立一個新的執行緒，並回傳其 [`JoinHandle`]。
///
/// join handle 提供了一個 [`join`] 方法，可用於等待所建立的執行緒完成。
/// 如果所建立的執行緒 panic，[`join`] 將回傳一個包含
/// 傳遞給 [`panic!`] 的引數的 [`Err`]。
///
/// 如果 join handle 被丟棄，所建立的執行緒將隱式地被*分離*。
/// 在這種情況下，所建立的執行緒將無法再被 join。
/// （程式有責任最終對其建立的執行緒執行 join 或將其分離；
/// 否則將導致資源洩漏。）
///
/// 這個函式使用 [`Builder`] 的預設參數建立執行緒。
/// 若要指定新執行緒的堆疊大小或名稱，請使用 [`Builder::spawn`]。
///
/// 如你在 `spawn` 的簽名中所見，對閉包和其回傳值都有
/// 兩個約束，讓我們來解釋它們：
///
/// - `'static` 約束表示閉包及其回傳值
///   必須具有整個程式執行期間的生命週期。這樣做的原因是
///   執行緒可能比它們被建立的生命週期存活更久。
///
///   確實，如果執行緒及其回傳值能夠比其
///   呼叫者存活更久，我們需要確保它們之後仍然有效，由於
///   我們*無法*知道它何時會回傳，我們需要讓它們盡可能長時間有效，
///   也就是說直到程式結束，因此有了 `'static`
///   生命週期。
/// - [`Send`] 約束是因為閉包需要*按值*從建立它的執行緒
///   傳遞到新執行緒。其
///   回傳值也需要從新執行緒傳遞到執行 `join` 的執行緒。
///   提醒一下，[`Send`] 標記 trait 表示在執行緒之間傳遞是安全的。
///   [`Sync`] 表示在執行緒之間傳遞參照是安全的。
///
/// # Panics
///
/// 如果作業系統建立執行緒失敗則 panic；使用 [`Builder::spawn`]
/// 可以從此類錯誤中恢復。
///
/// # 範例
///
/// 建立一個執行緒。
///
/// ```
/// use std::thread;
///
/// let handler = thread::spawn(|| {
///     // thread code
/// });
///
/// handler.join().unwrap();
/// ```
///
/// 如模組文件中所述，執行緒通常使用 [`channels`] 進行通訊，
/// 以下是通常的用法。
///
/// 這個範例也展示了如何使用 `move`，以便將值的所有權
/// 傳遞給執行緒。
///
/// ```
/// use std::thread;
/// use std::sync::mpsc::channel;
///
/// let (tx, rx) = channel();
///
/// let sender = thread::spawn(move || {
///     tx.send("Hello, thread".to_owned())
///         .expect("Unable to send on channel");
/// });
///
/// let receiver = thread::spawn(move || {
///     let value = rx.recv().expect("Unable to receive from channel");
///     println!("{value}");
/// });
///
/// sender.join().expect("The sender thread has panicked");
/// receiver.join().expect("The receiver thread has panicked");
/// ```
///
/// 執行緒也可以透過其 [`JoinHandle`] 回傳值，你可以使用
/// 這個來進行非同步計算（不過 futures 可能更為合適）。
///
/// ```
/// use std::thread;
///
/// let computation = thread::spawn(|| {
///     // Some expensive computation.
///     42
/// });
///
/// let result = computation.join().unwrap();
/// println!("{result}");
/// ```
///
/// # 備註
///
/// 這個函式對「外部」展開操作（例如從 C++ 程式碼拋出的例外，或在以
/// 不同執行環境編譯或連結的 Rust 程式碼中的 `panic!`）具有與 [`catch_unwind`] 相同的最低保證；
/// 也就是說，如果使用 `thread::spawn` 建立的執行緒因此類例外而展開到根部，
/// 可能發生以下兩種行為之一，並且不保證哪種會發生：
///
/// * 行程中止。
/// * 行程不中止，且 [`join`] 將回傳包含不透明型別的 `Result::Err`。
///
/// [`catch_unwind`]: ../../std/panic/fn.catch_unwind.html
/// [`channels`]: crate::sync::mpsc
/// [`join`]: JoinHandle::join
/// [`Err`]: crate::result::Result::Err
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T,
    F: Send + 'static,
    T: Send + 'static,
{
    Builder::new().spawn(f).expect("failed to spawn thread")
}

/// 協作地讓出時間片給作業系統排程器。
///
/// 這會呼叫底層作業系統排程器的讓出原語，表示
/// 呼叫執行緒願意放棄其剩餘的時間片，
/// 以便作業系統可以在 CPU 上排程其他執行緒。
///
/// 在迴圈中讓出的缺點是，如果作業系統在當前 CPU 上沒有
/// 其他準備好的執行緒可執行，執行緒將有效地忙碌等待，
/// 這會浪費 CPU 時間和電能。
///
/// 因此，在等待感興趣的事件時，程式設計師的首選應該是使用
/// 同步裝置，例如 [`channel`]、[`Condvar`]、[`Mutex`] 或 [`join`]，
/// 因為這些原語是以阻塞方式實作的，在感興趣的事件發生之前
/// 放棄 CPU，避免反覆讓出。
///
/// 因此，`yield_now` 應該很少使用，主要用於需要重複輪詢的情況，
/// 因為沒有其他合適的方式來了解感興趣的事件何時發生。
///
/// # 範例
///
/// ```
/// use std::thread;
///
/// thread::yield_now();
/// ```
///
/// [`channel`]: crate::sync::mpsc
/// [`join`]: JoinHandle::join
/// [`Condvar`]: crate::sync::Condvar
/// [`Mutex`]: crate::sync::Mutex
#[stable(feature = "rust1", since = "1.0.0")]
pub fn yield_now() {
    imp::yield_now()
}

/// 判斷當前執行緒是否因 panic 而正在展開堆疊。
///
/// 這個功能的常見用途是在編寫不安全程式碼時，透過在呼叫 `drop` 時
/// 檢查 `panicking` 來毒化共享資源。
///
/// 在編寫安全程式碼時通常不需要這樣做，因為 [`Mutex`es][Mutex]
/// 在執行緒持有鎖定時 panic 會自動毒化自身。
///
/// 這也可以在多執行緒應用程式中使用，以便向其他執行緒發送
/// 某執行緒已 panic 的訊息（例如，用於監控目的）。
///
/// # 範例
///
/// ```should_panic
/// use std::thread;
///
/// struct SomeStruct;
///
/// impl Drop for SomeStruct {
///     fn drop(&mut self) {
///         if thread::panicking() {
///             println!("dropped while unwinding");
///         } else {
///             println!("dropped while not unwinding");
///         }
///     }
/// }
///
/// {
///     print!("a: ");
///     let a = SomeStruct;
/// }
///
/// {
///     print!("b: ");
///     let b = SomeStruct;
///     panic!()
/// }
/// ```
///
/// [Mutex]: crate::sync::Mutex
#[inline]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
pub fn panicking() -> bool {
    panicking::panicking()
}

/// 使用 [`sleep`]。
///
/// 讓當前執行緒休眠至少指定的時間。
///
/// 執行緒可能由於排程細節或平台相關功能而比指定時間休眠更久。
/// 它永遠不會休眠更短的時間。
///
/// 這個函式是阻塞的，不應在 `async` 函式中使用。
///
/// # 平台特定行為
///
/// 在 Unix 平台上，底層的系統呼叫可能被
/// 虛假喚醒或訊號處理器中斷。為確保休眠至少持續
/// 指定的時間，這個函式可能多次呼叫該系統呼叫。
///
/// # 範例
///
/// ```no_run
/// use std::thread;
///
/// // Let's sleep for 2 seconds:
/// thread::sleep_ms(2000);
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "1.6.0", note = "replaced by `std::thread::sleep`")]
pub fn sleep_ms(ms: u32) {
    sleep(Duration::from_millis(ms as u64))
}

/// 讓當前執行緒休眠至少指定的時間。
///
/// 執行緒可能由於排程細節或平台相關功能而比指定時間休眠更久。
/// 它永遠不會休眠更短的時間。
///
/// 這個函式是阻塞的，不應在 `async` 函式中使用。
///
/// # 平台特定行為
///
/// 在 Unix 平台上，底層的系統呼叫可能被
/// 虛假喚醒或訊號處理器中斷。為確保休眠至少持續
/// 指定的時間，這個函式可能多次呼叫該系統呼叫。
/// 不支援奈秒精度休眠的平台將會將
/// `dur` 向上捨入到它們能夠休眠的最近時間粒度。
///
/// 目前，在 Unix 平台上指定零持續時間會立即回傳
/// 而不呼叫底層的 [`nanosleep`] 系統呼叫，而在 Windows
/// 平台上，底層的 [`Sleep`] 系統呼叫則總是會被呼叫。
/// 如果意圖是讓出當前時間片，你可能需要改用
/// [`yield_now`]。
///
/// [`nanosleep`]: https://linux.die.net/man/2/nanosleep
/// [`Sleep`]: https://docs.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-sleep
///
/// # 範例
///
/// ```no_run
/// use std::{thread, time};
///
/// let ten_millis = time::Duration::from_millis(10);
/// let now = time::Instant::now();
///
/// thread::sleep(ten_millis);
///
/// assert!(now.elapsed() >= ten_millis);
/// ```
#[stable(feature = "thread_sleep", since = "1.4.0")]
pub fn sleep(dur: Duration) {
    imp::sleep(dur)
}

/// 讓當前執行緒休眠，直到指定的截止時間過去。
///
/// 由於排程細節或平台相關功能，執行緒在截止時間過後仍可能繼續休眠。
/// 它永遠不會在截止時間之前喚醒。
///
/// 這個函式是阻塞的，不應在 `async` 函式中使用。
///
/// # 平台特定行為
///
/// 在大多數情況下，這個函式會呼叫作業系統特定的函式。如果不支援，
/// 則使用 [`sleep`]。這些平台在下表中稱為「其他」。
///
/// # 底層系統呼叫
///
/// 目前使用以下系統呼叫：
///
/// |  平台 |               系統呼叫                                            |
/// |-----------|----------------------------------------------------------------------|
/// | Linux     | [clock_nanosleep]（單調時鐘）                                  |
/// | BSD（OpenBSD 除外）| [clock_nanosleep]（單調時鐘）                        |
/// | Android   | [clock_nanosleep]（單調時鐘）                                 |
/// | Solaris   | [clock_nanosleep]（單調時鐘）                                 |
/// | Illumos   | [clock_nanosleep]（單調時鐘）                                 |
/// | Dragonfly | [clock_nanosleep]（單調時鐘）                                 |
/// | Hurd      | [clock_nanosleep]（單調時鐘）                                 |
/// | Fuchsia   | [clock_nanosleep]（單調時鐘）                                 |
/// | Vxworks   | [clock_nanosleep]（單調時鐘）                                 |
/// | 其他     | `sleep_until` 使用 [`sleep`] 且本身不發出系統呼叫     |
///
/// [currently]: crate::io#platform-specific-behavior
/// [clock_nanosleep]: https://linux.die.net/man/3/clock_nanosleep
///
/// **免責聲明：** 這些系統呼叫可能會隨時間變化。
///
/// # 範例
///
/// 一個限制遊戲每秒 60 幀的簡單遊戲迴圈。
///
/// ```no_run
/// #![feature(thread_sleep_until)]
/// # use std::time::{Duration, Instant};
/// # use std::thread;
/// #
/// # fn update() {}
/// # fn render() {}
/// #
/// let max_fps = 60.0;
/// let frame_time = Duration::from_secs_f32(1.0/max_fps);
/// let mut next_frame = Instant::now();
/// loop {
///     thread::sleep_until(next_frame);
///     next_frame += frame_time;
///     update();
///     render();
/// }
/// ```
///
/// 一個呼叫頻率不能太快且需要多次嘗試才能成功的緩慢 API。
/// 透過使用 `sleep_until`，API 呼叫所花費的時間不會影響
/// 重試時間或放棄時間。
///
/// ```no_run
/// #![feature(thread_sleep_until)]
/// # use std::time::{Duration, Instant};
/// # use std::thread;
/// #
/// # enum Status {
/// #     Ready(usize),
/// #     Waiting,
/// # }
/// # fn slow_web_api_call() -> Status { Status::Ready(42) }
/// #
/// # const MAX_DURATION: Duration = Duration::from_secs(10);
/// #
/// # fn try_api_call() -> Result<usize, ()> {
/// let deadline = Instant::now() + MAX_DURATION;
/// let delay = Duration::from_millis(250);
/// let mut next_attempt = Instant::now();
/// loop {
///     if Instant::now() > deadline {
///         break Err(());
///     }
///     if let Status::Ready(data) = slow_web_api_call() {
///         break Ok(data);
///     }
///
///     next_attempt = deadline.min(next_attempt + delay);
///     thread::sleep_until(next_attempt);
/// }
/// # }
/// # let _data = try_api_call();
/// ```
#[unstable(feature = "thread_sleep_until", issue = "113752")]
pub fn sleep_until(deadline: Instant) {
    imp::sleep_until(deadline)
}

/// 用於確保 `park` 和 `park_timeout` 不會展開堆疊，因為如果處理不當
/// 可能導致未定義行為（詳見 #102398）。
struct PanicGuard;

impl Drop for PanicGuard {
    fn drop(&mut self) {
        rtabort!("an irrecoverable error occurred while synchronizing threads")
    }
}

/// 阻塞，除非或直到當前執行緒的令牌可用。
///
/// 呼叫 `park` 並不保證執行緒將永久保持停放狀態，
/// 呼叫者應為這種可能性做好準備。但是，
/// 保證這個函式不會 panic（如果實作遇到一些罕見錯誤，它可能會中止
/// 行程）。
///
/// # `park` 與 `unpark`
///
/// 每個執行緒都配備了一些基本的低階阻塞支援，透過
/// [`thread::park`][`park`] 函式和 [`thread::Thread::unpark`][`unpark`]
/// 方法。[`park`] 阻塞當前執行緒，然後可以從另一個執行緒透過呼叫
/// 被阻塞執行緒 handle 上的 [`unpark`] 方法來恢復。
///
/// 從概念上講，每個 [`Thread`] handle 都有一個相關的令牌，
/// 最初不存在：
///
/// * [`thread::park`][`park`] 函式阻塞當前執行緒，除非或直到其執行緒 handle 的令牌可用，
///   此時它以原子方式消耗該令牌。它也可能*虛假地*回傳，而不消耗令牌。
///   [`thread::park_timeout`] 執行相同的操作，但允許
///   指定阻塞執行緒的最長時間。
///
/// * [`Thread`] 上的 [`unpark`] 方法以原子方式使令牌可用（如果還不可用）。
///   因為令牌可以被執行緒持有，即使它當前未停放，[`unpark`] 後面跟著 [`park`]
///   將導致第二個呼叫立即回傳。
///   但是，請注意，要依賴這個保證，你需要確保你的 `unpark` 發生在
///   其他資料結構可能完成的所有 `park` 之後！
///
/// 這個 API 通常透過以下方式使用：獲取當前執行緒的 handle，將該 handle 放入
/// 共享資料結構，以便其他執行緒可以找到它，然後在迴圈中 `park`。當某個
/// 期望的條件滿足時，另一個執行緒在 handle 上呼叫 [`unpark`]。上面最後一點
/// 保證即使 `unpark` 發生在執行緒完成 `park` 之前，它也
/// 會被正確喚醒。
///
/// 請注意，透過共享資料結構進行協調至關重要：如果你 `unpark` 一個執行緒
/// 而沒有先確定它即將在你的程式碼中 `park`，該 `unpark` 可能
/// 被同一執行緒中*不同的* `park` 消耗，導致死鎖。這也意味著
/// 你不能在設置停放和呼叫 `park` 之間呼叫未知的程式碼；例如，
/// 如果你呼叫 `println!`，那可能本身就會呼叫 `park`，從而消耗你的 `unpark` 並導致
/// 死鎖。
///
/// 這個設計的動機有兩點：
///
/// * 它避免了在建立新的同步原語時分配互斥鎖和條件變數的需要；
///   執行緒已經提供了基本的阻塞/訊號傳送功能。
///
/// * 它可以在許多平台上非常高效地實作。
///
/// # 記憶體排序
///
/// 對 `unpark` 的呼叫與對 `park` 的呼叫*同步*，這意味著在呼叫 `unpark` 之前執行的記憶體
/// 操作對消耗令牌並從 `park` 回傳的執行緒可見。請注意，給定執行緒的所有 `park` 和 `unpark`
/// 操作形成一個完整順序，且*所有*先前的 `unpark` 操作
/// 都與 `park` 同步。
///
/// 以原子排序術語來說，`unpark` 執行 `Release` 操作，`park`
/// 執行對應的 `Acquire` 操作。對同一執行緒的 `unpark` 呼叫形成一個[釋放序列]。
///
/// 請注意，被解除阻塞並不意味著對 `unpark` 進行了呼叫，因為
/// 喚醒也可以是虛假的。例如，一個有效但低效的
/// 實作可以讓 `park` 和 `unpark` 立即回傳而不執行任何操作，
/// 使*所有*喚醒都是虛假的。
///
/// # 範例
///
/// ```
/// use std::thread;
/// use std::sync::atomic::{Ordering, AtomicBool};
/// use std::time::Duration;
///
/// static QUEUED: AtomicBool = AtomicBool::new(false);
/// static FLAG: AtomicBool = AtomicBool::new(false);
///
/// let parked_thread = thread::spawn(move || {
///     println!("Thread spawned");
///     // Signal that we are going to `park`. Between this store and our `park`, there may
///     // be no other `park`, or else that `park` could consume our `unpark` token!
///     QUEUED.store(true, Ordering::Release);
///     // We want to wait until the flag is set. We *could* just spin, but using
///     // park/unpark is more efficient.
///     while !FLAG.load(Ordering::Acquire) {
///         // We can *not* use `println!` here since that could use thread parking internally.
///         thread::park();
///         // We *could* get here spuriously, i.e., way before the 10ms below are over!
///         // But that is no problem, we are in a loop until the flag is set anyway.
///     }
///     println!("Flag received");
/// });
///
/// // Let some time pass for the thread to be spawned.
/// thread::sleep(Duration::from_millis(10));
///
/// // Ensure the thread is about to park.
/// // This is crucial! It guarantees that the `unpark` below is not consumed
/// // by some other code in the parked thread (e.g. inside `println!`).
/// while !QUEUED.load(Ordering::Acquire) {
///     // Spinning is of course inefficient; in practice, this would more likely be
///     // a dequeue where we have no work to do if there's nobody queued.
///     std::hint::spin_loop();
/// }
///
/// // Set the flag, and let the thread wake up.
/// // There is no race condition here: if `unpark`
/// // happens first, `park` will return immediately.
/// // There is also no other `park` that could consume this token,
/// // since we waited until the other thread got queued.
/// // Hence there is no risk of a deadlock.
/// FLAG.store(true, Ordering::Release);
/// println!("Unpark the thread");
/// parked_thread.thread().unpark();
///
/// parked_thread.join().unwrap();
/// ```
///
/// [`Thread`]: super::Thread
/// [`unpark`]: super::Thread::unpark
/// [`thread::park_timeout`]: park_timeout
/// [釋放序列]: https://en.cppreference.com/w/cpp/atomic/memory_order#Release_sequence
#[stable(feature = "rust1", since = "1.0.0")]
pub fn park() {
    let guard = PanicGuard;
    // SAFETY: park_timeout is called on the parker owned by this thread.
    unsafe {
        current().park();
    }
    // No panic occurred, do not abort.
    forget(guard);
}

/// 使用 [`park_timeout`]。
///
/// 阻塞，除非或直到當前執行緒的令牌可用或
/// 到達指定的持續時間（可能虛假喚醒）。
///
/// 這個函式的語義相當於 [`park`]，除了
/// 執行緒阻塞時間大約不超過 `dur`。由於預先搶佔或平台差異等異常，
/// 此方法不應用於精確計時，這些可能不會導致最大
/// 等待時間精確為 `ms` 毫秒。
///
/// 有關詳細資訊，請參閱 [park 文件][`park`]。
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "1.6.0", note = "replaced by `std::thread::park_timeout`")]
pub fn park_timeout_ms(ms: u32) {
    park_timeout(Duration::from_millis(ms as u64))
}

/// 阻塞，除非或直到當前執行緒的令牌可用或
/// 到達指定的持續時間（可能虛假喚醒）。
///
/// 這個函式的語義相當於 [`park`][park]，除了
/// 執行緒阻塞時間大約不超過 `dur`。由於預先搶佔或平台差異等異常，
/// 此方法不應用於精確計時，這些可能不會導致最大
/// 等待時間精確為 `dur`。
///
/// 有關詳細資訊，請參閱 [park 文件][park]。
///
/// # 平台特定行為
///
/// 不支援奈秒精度休眠的平台將
/// `dur` 向上捨入到它們能夠休眠的最近時間粒度。
///
/// # 範例
///
/// 等待逾時完全到期：
///
/// ```rust,no_run
/// use std::thread::park_timeout;
/// use std::time::{Instant, Duration};
///
/// let timeout = Duration::from_secs(2);
/// let beginning_park = Instant::now();
///
/// let mut timeout_remaining = timeout;
/// loop {
///     park_timeout(timeout_remaining);
///     let elapsed = beginning_park.elapsed();
///     if elapsed >= timeout {
///         break;
///     }
///     println!("restarting park_timeout after {elapsed:?}");
///     timeout_remaining = timeout - elapsed;
/// }
/// ```
#[stable(feature = "park_timeout", since = "1.4.0")]
pub fn park_timeout(dur: Duration) {
    let guard = PanicGuard;
    // SAFETY: park_timeout is called on a handle owned by this thread.
    unsafe {
        current().park_timeout(dur);
    }
    // No panic occurred, do not abort.
    forget(guard);
}

/// 回傳程式應使用的預設平行度估計值。
///
/// 平行度是一種資源。給定的機器提供一定的平行度容量，
/// 即它可以同時執行的計算數量上限。這個數字通常對應於
/// 電腦擁有的 CPU 數量，但在各種情況下可能有所不同。
///
/// 虛擬機器或容器協調器等宿主環境可能希望
/// 限制提供給其中程式的平行度數量。這
/// 通常是為了限制（非故意的）資源密集型程式對
/// 在同一機器上執行的其他程式的潛在影響。
///
/// # 限制
///
/// 這個 API 的目的是提供一種簡單且可移植的方式來查詢
/// 程式應使用的預設平行度數量。除其他事項外，它
/// 不公開 NUMA 區域的資訊，不考慮
/// （協）處理器能力或當前系統負載的差異，
/// 也不會修改程式的全域狀態以更精確地
/// 查詢可用平行度數量。
///
/// 當固定穩態和突發限制都可用時，將使用穩態
/// 容量以確保更可預測的延遲。
///
/// 資源限制可以在程式執行期間變更，因此該值
/// 不被快取，而是每次呼叫此函式時重新計算。不應
/// 在熱點程式碼中呼叫它。
///
/// 這個函式回傳的值應被視為在任何給定時間實際可用平行度的簡化
/// 近似值。為了更詳細或精確地了解程式可用的
/// 平行度，你可能還希望使用
/// 平台特定的 API。以下平台限制目前適用於 `available_parallelism`：
///
/// 在 Windows 上：
/// - 它可能低估了具有超過 64 個邏輯 CPU 的系統上可用的平行度。但是，程式通常需要特定支援才能
///   利用超過 64 個邏輯 CPU，在沒有此類支援的情況下，此函式回傳的數字準確反映了
///   程式預設可以使用的邏輯 CPU 數量。
/// - 它可能高估了受行程範圍親和性遮罩或工作物件限制的系統上可用的平行度。
///
/// 在 Linux 上：
/// - 當受行程範圍親和性遮罩或 cgroup 配額限制時，如果無法查詢 `sched_getaffinity()` 或 cgroup fs，
///   例如由於沙盒化，它可能高估可用的平行度。
/// - 如果當前執行緒的親和性遮罩不反映行程的 cpuset，例如由於固定的執行緒，
///   它可能低估平行度。
/// - 如果行程在 cgroup v1 cpu 控制器中，這可能需要
///   掃描掛載點以找到對應的 cgroup v1 控制器，
///   這在具有大量掛載點的系統上可能需要時間。
///   （這不適用於 cgroup v2，也不適用於不在
///   cgroup 中的行程。）
/// - 它不嘗試考慮 `ulimit`。如果對執行緒數量設置了限制，
///   `available_parallelism` 無法知道 Rust 程式應該使用多少限制，
///   也無法以可靠且無競爭條件的方式知道已使用了多少限制。
///
/// 在所有目標上：
/// - 在具有 CPU 使用量限制的虛擬機器中執行時（例如過度承諾的宿主機），
///   它可能高估可用的平行度。
///
/// # 錯誤
///
/// 這個函式將在以下情況下（但不限於）回傳錯誤：
///
/// - 如果目標平台的平行度數量未知。
/// - 如果程式沒有權限查詢提供給它的平行度數量。
///
/// # 範例
///
/// ```
/// # #![allow(dead_code)]
/// use std::{io, thread};
///
/// fn main() -> io::Result<()> {
///     let count = thread::available_parallelism()?.get();
///     assert!(count >= 1_usize);
///     Ok(())
/// }
/// ```
#[doc(alias = "available_concurrency")] // Alias for a previous name we gave this API on unstable.
#[doc(alias = "hardware_concurrency")] // Alias for C++ `std::thread::hardware_concurrency`.
#[doc(alias = "num_cpus")] // Alias for a popular ecosystem crate which provides similar functionality.
#[stable(feature = "available_parallelism", since = "1.59.0")]
pub fn available_parallelism() -> io::Result<NonZero<usize>> {
    imp::available_parallelism()
}
