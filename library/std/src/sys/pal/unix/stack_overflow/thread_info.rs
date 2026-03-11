//! TLS，但非同步訊號安全。
//!
//! 遺憾的是，由於執行緒本地儲存並非非同步訊號安全，
//! 我們無法在堆疊溢位處理常式中安全地使用它。雖然這在大多數平台上
//! 可以正常運作，但在其他平台（如 GNU/Linux）上可能導致未定義行為。
//! 幸運的是，POSIX 規範記錄了兩個可在非同步訊號處理常式中存取的
//! 執行緒特定值：`pthread_self()` 的值和 `errno` 的位址。
//! 由於 `pthread_t` 是不透明的平台特定型別，我們在這裡使用 `errno` 的位址。
//! 由於它是執行緒特定的且在執行緒的生命週期內不會改變，
//! 我們可以使用 `&errno` 作為儲存執行緒特定資料的 `BTreeMap` 的鍵。
//!
//! 對此映射的並行存取由兩個鎖同步——一個外部 [`Mutex`] 和
//! 一個也記住鎖擁有者身份的內部自旋鎖：
//! * 自旋鎖是主要的同步手段：由於它只使用原生原子操作，
//!   可以在訊號處理常式內安全使用，而 [`Mutex`] 可能不是非同步訊號安全的。
//! * [`Mutex`] 防止設定邏輯中的忙等待，因為所有存取都在持有
//!   [`Mutex`] 的情況下執行，這使得自旋鎖在一般情況下是多餘的。
//! * 最後，透過使用 `errno` 位址作為自旋鎖的鎖定值，
//!   我們可以偵測在執行緒資訊被修改時發生 SIGSEGV 的情況。

use crate::collections::BTreeMap;
use crate::hint::spin_loop;
use crate::ops::Range;
use crate::sync::Mutex;
use crate::sync::atomic::{AtomicUsize, Ordering};
use crate::sys::io::errno_location;

pub struct ThreadInfo {
    pub tid: u64,
    pub name: Option<Box<str>>,
    pub guard_page_range: Range<usize>,
}

static LOCK: Mutex<()> = Mutex::new(());
static SPIN_LOCK: AtomicUsize = AtomicUsize::new(0);
// This uses a `BTreeMap` instead of a hashmap since it supports constant
// initialization and automatically reduces the amount of memory used when
// items are removed.
static mut THREAD_INFO: BTreeMap<usize, ThreadInfo> = BTreeMap::new();

struct UnlockOnDrop;

impl Drop for UnlockOnDrop {
    fn drop(&mut self) {
        SPIN_LOCK.store(0, Ordering::Release);
    }
}

/// 取得目前執行緒的資訊（如果有的話）。
///
/// 呼叫此函式可能會凍結其他執行緒，如果它們嘗試修改其執行緒資訊。
/// 因此，呼叫者應確保在呼叫此函式後不久中止進程。
///
/// 如果 `f` 也是非同步訊號安全的，此函式保證是非同步訊號安全的。
pub fn with_current_info<R>(f: impl FnOnce(Option<&ThreadInfo>) -> R) -> R {
    let this = errno_location().addr();
    let mut attempt = 0;
    let _guard = loop {
        // If we are just spinning endlessly, it's very likely that the thread
        // modifying the thread info map has a lower priority than us and will
        // not continue until we stop running. Just give up in that case.
        if attempt == 10_000_000 {
            rtprintpanic!("deadlock in SIGSEGV handler");
            return f(None);
        }

        match SPIN_LOCK.compare_exchange(0, this, Ordering::Acquire, Ordering::Relaxed) {
            Ok(_) => break UnlockOnDrop,
            Err(owner) if owner == this => {
                rtabort!("a thread received SIGSEGV while modifying its stack overflow information")
            }
            // Spin until the lock can be acquired – there is nothing better to
            // do. This is unfortunately a priority hole, but a stack overflow
            // is a fatal error anyway.
            Err(_) => {
                spin_loop();
                attempt += 1;
            }
        }
    };

    // SAFETY: we own the spin lock, so `THREAD_INFO` cannot not be aliased.
    let thread_info = unsafe { &*(&raw const THREAD_INFO) };
    f(thread_info.get(&this))
}

fn spin_lock_in_setup(this: usize) -> UnlockOnDrop {
    loop {
        match SPIN_LOCK.compare_exchange(0, this, Ordering::Acquire, Ordering::Relaxed) {
            Ok(_) => return UnlockOnDrop,
            Err(owner) if owner == this => {
                unreachable!("the thread info setup logic isn't recursive")
            }
            // This function is always called with the outer lock held,
            // meaning the only time locking can fail is if another thread has
            // encountered a stack overflow. Since that will abort the process,
            // we just stop the current thread until that time. We use `pause`
            // instead of spinning to avoid priority inversion.
            // SAFETY: this doesn't have any safety preconditions.
            Err(_) => drop(unsafe { libc::pause() }),
        }
    }
}

pub fn set_current_info(guard_page_range: Range<usize>) {
    let tid = crate::thread::current_os_id();
    let name = crate::thread::with_current_name(|name| name.map(Box::from));

    let this = errno_location().addr();
    let _lock_guard = LOCK.lock();
    let _spin_guard = spin_lock_in_setup(this);

    // SAFETY: we own the spin lock, so `THREAD_INFO` cannot be aliased.
    let thread_info = unsafe { &mut *(&raw mut THREAD_INFO) };
    thread_info.insert(this, ThreadInfo { tid, name, guard_page_range });
}

pub fn delete_current_info() {
    let this = errno_location().addr();
    let _lock_guard = LOCK.lock();
    let _spin_guard = spin_lock_in_setup(this);

    // SAFETY: we own the spin lock, so `THREAD_INFO` cannot not be aliased.
    let thread_info = unsafe { &mut *(&raw mut THREAD_INFO) };
    thread_info.remove(&this);
}
