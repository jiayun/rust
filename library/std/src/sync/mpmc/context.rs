//! 執行緒本地通道上下文。

use super::select::Selected;
use super::waker::current_thread_id;
use crate::cell::Cell;
use crate::ptr;
use crate::sync::Arc;
use crate::sync::atomic::{Atomic, AtomicPtr, AtomicUsize, Ordering};
use crate::thread::{self, Thread};
use crate::time::Instant;

/// 執行緒本地上下文。
#[derive(Debug, Clone)]
pub struct Context {
    inner: Arc<Inner>,
}

/// `Context` 的內部表示。
#[derive(Debug)]
struct Inner {
    /// 已選擇的操作。
    select: Atomic<usize>,

    /// 另一個執行緒可以將其 `Packet` 指標存入的插槽。
    packet: Atomic<*mut ()>,

    /// 執行緒句柄。
    thread: Thread,

    /// 執行緒 ID。
    thread_id: usize,
}

impl Context {
    /// 為閉包的持續時間建立一個新的上下文。
    #[inline]
    pub fn with<F, R>(f: F) -> R
    where
        F: FnOnce(&Context) -> R,
    {
        thread_local! {
            /// 已快取的執行緒本地上下文。
            static CONTEXT: Cell<Option<Context>> = Cell::new(Some(Context::new()));
        }

        let mut f = Some(f);
        let mut f = |cx: &Context| -> R {
            let f = f.take().unwrap();
            f(cx)
        };

        CONTEXT
            .try_with(|cell| match cell.take() {
                None => f(&Context::new()),
                Some(cx) => {
                    cx.reset();
                    let res = f(&cx);
                    cell.set(Some(cx));
                    res
                }
            })
            .unwrap_or_else(|_| f(&Context::new()))
    }

    /// 建立一個新的 `Context`。
    #[cold]
    fn new() -> Context {
        Context {
            inner: Arc::new(Inner {
                select: AtomicUsize::new(Selected::Waiting.into()),
                packet: AtomicPtr::new(ptr::null_mut()),
                thread: thread::current_or_unnamed(),
                thread_id: current_thread_id(),
            }),
        }
    }

    /// 重置 `select` 和 `packet`。
    #[inline]
    fn reset(&self) {
        self.inner.select.store(Selected::Waiting.into(), Ordering::Release);
        self.inner.packet.store(ptr::null_mut(), Ordering::Release);
    }

    /// 嘗試選擇一個操作。
    ///
    /// 若失敗，則回傳先前選擇的操作。
    #[inline]
    pub fn try_select(&self, select: Selected) -> Result<(), Selected> {
        self.inner
            .select
            .compare_exchange(
                Selected::Waiting.into(),
                select.into(),
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .map(|_| ())
            .map_err(|e| e.into())
    }

    /// 儲存封包。
    ///
    /// 此方法必須在 `try_select` 成功且有封包需要提供時呼叫。
    #[inline]
    pub fn store_packet(&self, packet: *mut ()) {
        if !packet.is_null() {
            self.inner.packet.store(packet, Ordering::Release);
        }
    }

    /// 等待直到某個操作被選擇並回傳它。
    ///
    /// 若到達截止時間，將選擇 `Selected::Aborted`。
    ///
    /// # 安全性
    /// 只能從此 `Context` 所屬的執行緒呼叫。
    #[inline]
    pub unsafe fn wait_until(&self, deadline: Option<Instant>) -> Selected {
        loop {
            // Check whether an operation has been selected.
            let sel = Selected::from(self.inner.select.load(Ordering::Acquire));
            if sel != Selected::Waiting {
                return sel;
            }

            // If there's a deadline, park the current thread until the deadline is reached.
            if let Some(end) = deadline {
                let now = Instant::now();

                if now < end {
                    // SAFETY: guaranteed by caller.
                    unsafe { self.inner.thread.park_timeout(end - now) };
                } else {
                    // The deadline has been reached. Try aborting select.
                    return match self.try_select(Selected::Aborted) {
                        Ok(()) => Selected::Aborted,
                        Err(s) => s,
                    };
                }
            } else {
                // SAFETY: guaranteed by caller.
                unsafe { self.inner.thread.park() };
            }
        }
    }

    /// 喚起此上下文所屬的執行緒。
    #[inline]
    pub fn unpark(&self) {
        self.inner.thread.unpark();
    }

    /// 回傳此上下文所屬執行緒的 ID。
    #[inline]
    pub fn thread_id(&self) -> usize {
        self.inner.thread_id
    }
}
