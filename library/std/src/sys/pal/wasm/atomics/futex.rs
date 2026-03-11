#[cfg(target_arch = "wasm32")]
use core::arch::wasm32 as wasm;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64 as wasm;

use crate::sync::atomic::Atomic;
use crate::time::Duration;

/// 用作 futex 的原子型別，至少 32 位元但可能更大。
pub type Futex = Atomic<Primitive>;
/// 必須是 Futex 的底層型別。
pub type Primitive = u32;

/// 用作 futex 的原子型別，至少 8 位元但可能更大。
pub type SmallFutex = Atomic<SmallPrimitive>;
/// 必須是 SmallFutex 的底層型別。
pub type SmallPrimitive = u32;

/// 等待 futex_wake 操作喚醒我們。
///
/// 如果 futex 未持有預期值，則直接回傳。
///
/// 超時時回傳 false，其他所有情況回傳 true。
pub fn futex_wait(futex: &Atomic<u32>, expected: u32, timeout: Option<Duration>) -> bool {
    let timeout = timeout.and_then(|t| t.as_nanos().try_into().ok()).unwrap_or(-1);
    unsafe {
        wasm::memory_atomic_wait32(
            futex as *const Atomic<u32> as *mut i32,
            expected as i32,
            timeout,
        ) < 2
    }
}

/// 喚醒一個被此 futex 上的 `futex_wait` 阻塞的執行緒。
///
/// 如果確實喚醒了這樣的執行緒則回傳 true，
/// 如果沒有執行緒在此 futex 上等待則回傳 false。
pub fn futex_wake(futex: &Atomic<u32>) -> bool {
    unsafe { wasm::memory_atomic_notify(futex as *const Atomic<u32> as *mut i32, 1) > 0 }
}

/// 喚醒所有在此 futex 上等待 `futex_wait` 的執行緒。
pub fn futex_wake_all(futex: &Atomic<u32>) {
    unsafe {
        wasm::memory_atomic_notify(futex as *const Atomic<u32> as *mut i32, i32::MAX as u32);
    }
}
