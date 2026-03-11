//! 高效的讀寫鎖定，無需 `pthread_rwlock_t`。
//!
//! `pthread` 函式庫提供的讀者-寫者鎖定存在若干問題，使其不適合在 `std` 中使用：
//!
//! * 它是不可移動的，因此需要配置記憶體（延遲配置以使建構子為 `const`）。
//! * `pthread` 是外部函式庫，這意味著取得未競爭鎖定的快速路徑無法被內聯。
//! * 某些平台（至少 2.25 版之前的 glibc）有錯誤的實作，在安全的 Rust 程式碼中
//!   若未妥善防範，可能輕易導致未定義行為。
//! * 在某些平台（例如 macOS）上，鎖定非常慢。
//!
//! 因此，我們自己實作了 [`RwLock`]！直覺上，人們可能會想到自旋鎖，但當鎖定被競爭時，
//! 自旋鎖可能會相當[有問題][problematic]。
//!
//! 相反，此 [`RwLock`] 從 Windows [SRWLOCK] 和 [usync] 函式庫實作中複製其實作策略。
//!
//! 自旋仍用於快速路徑，但有上限：自旋失敗後，執行緒將以無鎖方式將包含 [`Thread`]
//! 控制代碼的資訊結構（[`Node`]）添加到與鎖定相關的等待者佇列中。鎖定擁有者在釋放
//! 鎖定時將掃描佇列並適當地喚醒執行緒，而新喚醒的執行緒將嘗試自己取得鎖定。
//!
//! 結果 [`RwLock`] 具有以下特性：
//!
//! * 自適應的，因為它在進行任何重量級的暫停操作之前會先自旋
//! * 無需配置記憶體，除了每個執行緒的 [`Thread`] 控制代碼，這在使用 `std` 建立的
//!   執行緒時本就會配置
//! * 寫者優先，即使某些讀者仍可能通過
//! * 不公平，這減少了上下文切換，從而大幅提升效能
//!
//! 在大多數情況下也相當快速。
//!
//! [problematic]: https://matklad.github.io/2020/01/02/spinlocks-considered-harmful.html
//! [SRWLOCK]: https://learn.microsoft.com/en-us/windows/win32/sync/slim-reader-writer--srw--locks
//! [usync]: https://crates.io/crates/usync
//!
//! # 實作
//!
//! ## 狀態
//!
//! 使用單一 [`AtomicPtr`] 作為狀態變數。最低四個位元用於表示其餘位元的含義：
//!
//! | [`LOCKED`] | [`QUEUED`] | [`QUEUE_LOCKED`] | [`DOWNGRADED`] | 其餘位元     |                                                                                                                             |
//! |------------|:-----------|:-----------------|:---------------|:-------------|:----------------------------------------------------------------------------------------------------------------------------|
//! | 0          | 0          | 0                | 0              | 0            | 鎖定未鎖定，沒有執行緒在等待                                                                                                |
//! | 1          | 0          | 0                | 0              | 0            | 鎖定被寫者鎖定，沒有執行緒在等待                                                                                            |
//! | 1          | 0          | 0                | 0              | n > 0        | 鎖定被 n 個讀者鎖定                                                                                                         |
//! | 0          | 1          | *                | 0              | `*mut Node`  | 鎖定未鎖定，但有執行緒在等待。只有寫者可以鎖定此鎖定                                                                       |
//! | 1          | 1          | *                | *              | `*mut Node`  | 鎖定已鎖定，但有執行緒在等待。若鎖定被讀者鎖定，則最後一個佇列節點包含讀者計數                                             |
//!
//! ## 等待者佇列
//!
//! 當執行緒在鎖定上等待（`QUEUE` 位元被設定）時，鎖定狀態指向一個等待者佇列，
//! 該佇列被實作為儲存在堆疊上的節點鏈結串列，以避免記憶體配置。
//!
//! 為了能夠無鎖地將新節點加入佇列，鏈結串列在建立時是單向鏈結的。
//!
//! 當鎖定被讀者鎖定時，鎖定計數（讀者數量）儲存在佇列最後一個連結中。執行緒在釋放
//! 鎖定時必須遍歷佇列以找到最後一個元素。為了避免每次想要存取讀者計數時都要遍歷整個
//! 串列，找到的尾部指標會快取在佇列（當前）第一個元素中。
//!
//! 另外，雖然鎖定出於效能原因是不公平的，但最好先喚醒尾部節點（FIFO 排序）。由於我們
//! 總是從佇列尾部取出節點，我們必須儲存指向前一個節點的反向連結，以便更新佇列（當前）
//! 第一個元素的 `tail` 欄位。添加反向連結與找到尾部同時完成（透過函式
//! [`find_tail_and_add_backlinks`]），因此在節點上遇到已設定的尾部欄位表示佇列中所有
//! 後續節點都已初始化。
//!
//! 簡而言之，以下是佇列的示意圖：
//!
//! ```text
//! state
//!   │
//!   ▼
//! ╭───────╮ next ╭───────╮ next ╭───────╮ next ╭───────╮
//! │       ├─────►│       ├─────►│       ├─────►│ count │
//! │       │      │       │      │       │      │       │
//! │       │      │       │◄─────┤       │◄─────┤       │
//! ╰───────╯      ╰───────╯ prev ╰───────╯ prev ╰───────╯
//!                      │                           ▲
//!                      └───────────────────────────┘
//!                                  tail
//! ```
//!
//! 不變量：
//! 1. 至少一個節點必須包含非 null 的當前 `tail` 欄位。
//! 2. 第一個非 null 的 `tail` 欄位必須有效且為當前值。
//! 3. 此節點之前的所有節點必須具有正確的非 null `next` 欄位。
//! 4. 此節點之後的所有節點必須具有正確的非 null `prev` 欄位。
//!
//! 佇列的存取由 `QUEUE_LOCKED` 位元控制。執行緒將在兩種情況下嘗試設定此位元：
//! 一是執行緒將自身加入佇列並急切地向佇列添加反向連結（這大幅提升效能），
//! 另一個是執行緒解鎖鎖定後喚醒下一個等待者。
//!
//! `QUEUE_LOCKED` 在加入佇列/解鎖操作的同時以原子方式設定。釋放 `QUEUE_LOCKED`
//! 位元的執行緒將檢查鎖定狀態（特別是是否使用 [`DOWNGRADED`] 位元請求了降級）
//! 並適當地喚醒等待者。即使解鎖執行緒無法取得佇列鎖定，這也能保證前向進展。
//!
//! ## 記憶體排序
//!
//! 為了正確同步受鎖定保護的資料的變更，鎖定的取得和釋放分別使用 [`Acquire`] 和
//! [`Release`] 排序。為了傳播節點的初始化，佇列鎖定的變更也使用這些排序進行。

#![forbid(unsafe_op_in_unsafe_fn)]

use crate::cell::OnceCell;
use crate::hint::spin_loop;
use crate::mem;
use crate::ptr::{self, NonNull, null_mut, without_provenance_mut};
use crate::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use crate::sync::atomic::{Atomic, AtomicBool, AtomicPtr};
use crate::thread::{self, Thread};

/// 原子鎖定狀態。
type AtomicState = Atomic<State>;
/// 內部鎖定狀態。
type State = *mut ();

const UNLOCKED: State = without_provenance_mut(0);
const LOCKED: usize = 1 << 0;
const QUEUED: usize = 1 << 1;
const QUEUE_LOCKED: usize = 1 << 2;
const DOWNGRADED: usize = 1 << 3;
const SINGLE: usize = 1 << 4;
const STATE: usize = DOWNGRADED | QUEUE_LOCKED | QUEUED | LOCKED;
const NODE_MASK: usize = !STATE;

/// 鎖定使用指數退避。`SPIN_COUNT` 表示鎖定操作將被重試的次數。
///
/// 換句話說，`spin_loop` 將被呼叫 `2.pow(SPIN_COUNT) - 1` 次。
const SPIN_COUNT: usize = 7;

/// 若可能，將狀態標記為寫者鎖定。
#[inline]
fn write_lock(state: State) -> Option<State> {
    if state.addr() & LOCKED == 0 { Some(state.map_addr(|addr| addr | LOCKED)) } else { None }
}

/// 若可能，將狀態標記為讀者鎖定。
#[inline]
fn read_lock(state: State) -> Option<State> {
    if state.addr() & QUEUED == 0 && state.addr() != LOCKED {
        Some(without_provenance_mut(state.addr().checked_add(SINGLE)? | LOCKED))
    } else {
        None
    }
}

/// 透過遮罩狀態底部位元將 `State` 轉換為 `Node`，假設狀態指向佇列節點。
///
/// # 安全性
///
/// 狀態必須包含指向佇列節點的有效指標。
#[inline]
unsafe fn to_node(state: State) -> NonNull<Node> {
    unsafe { NonNull::new_unchecked(state.mask(NODE_MASK)).cast() }
}

/// 在鎖定佇列中等待的執行緒表示。
///
/// 我們在執行緒執行堆疊上初始化這些 `Node`，以避免記憶體配置。
///
/// 注意，我們需要 16 的對齊，以確保指向 `Node` 的任何指標的最後 4 個位元始終為零
/// （用於模組級文件中描述的位元旗標）。
#[repr(align(16))]
struct Node {
    next: AtomicLink,
    prev: AtomicLink,
    tail: AtomicLink,
    write: bool,
    thread: OnceCell<Thread>,
    completed: Atomic<bool>,
}

/// 具有寬鬆操作的原子節點指標。
struct AtomicLink(Atomic<*mut Node>);

impl AtomicLink {
    fn new(v: Option<NonNull<Node>>) -> AtomicLink {
        AtomicLink(AtomicPtr::new(v.map_or(null_mut(), NonNull::as_ptr)))
    }

    fn get(&self) -> Option<NonNull<Node>> {
        NonNull::new(self.0.load(Relaxed))
    }

    fn set(&self, v: Option<NonNull<Node>>) {
        self.0.store(v.map_or(null_mut(), NonNull::as_ptr), Relaxed);
    }
}

impl Node {
    /// 建立新的佇列節點。
    fn new(write: bool) -> Node {
        Node {
            next: AtomicLink::new(None),
            prev: AtomicLink::new(None),
            tail: AtomicLink::new(None),
            write,
            thread: OnceCell::new(),
            completed: AtomicBool::new(false),
        }
    }

    /// 準備此節點以進行等待。
    fn prepare(&mut self) {
        // Fall back to creating an unnamed `Thread` handle to allow locking in TLS destructors.
        self.thread.get_or_init(thread::current_or_unnamed);
        self.completed = AtomicBool::new(false);
    }

    /// 等待直到此節點被另一個執行緒標記為 [`complete`](Node::complete)d。
    ///
    /// # 安全性
    ///
    /// 只能從建立節點的執行緒呼叫。
    unsafe fn wait(&self) {
        while !self.completed.load(Acquire) {
            unsafe {
                self.thread.get().unwrap().park();
            }
        }
    }

    /// 以原子方式將此節點標記為已完成。
    ///
    /// # 安全性
    ///
    /// `node` 必須指向有效的 `Node`，且節點在此呼叫後不得繼續存活。
    unsafe fn complete(node: NonNull<Node>) {
        // Since the node may be destroyed immediately after the completed flag is set, clone the
        // thread handle before that.
        let thread = unsafe { node.as_ref().thread.get().unwrap().clone() };
        unsafe {
            node.as_ref().completed.store(true, Release);
        }
        thread.unpark();
    }
}

/// 遍歷佇列並找到尾部，在遍歷時向佇列添加反向連結。
///
/// 只要佇列未被修改，此函式可以同時被多個執行緒呼叫（這在解鎖多個讀者時發生）。
///
/// # 安全性
///
/// * `head` 必須指向有效佇列中的節點。
/// * `head` 必須位於上次用於執行移除操作的前一個頭部節點之前。
/// * 從 `head` 開始的佇列部分在此呼叫期間不得被修改。
unsafe fn find_tail_and_add_backlinks(head: NonNull<Node>) -> NonNull<Node> {
    let mut current = head;

    // Traverse the queue until we find a node that has a set `tail`.
    let tail = loop {
        let c = unsafe { current.as_ref() };
        if let Some(tail) = c.tail.get() {
            break tail;
        }

        // SAFETY: All `next` fields before the first node with a set `tail` are non-null and valid
        // (by Invariant 3).
        unsafe {
            let next = c.next.get().unwrap_unchecked();
            next.as_ref().prev.set(Some(current));
            current = next;
        }
    };

    unsafe {
        head.as_ref().tail.set(Some(tail));
        tail
    }
}

/// [`complete`](Node::complete)s 以 `tail` 結尾的佇列中所有執行緒。
///
/// # 安全性
///
/// * `tail` 必須是完全連結佇列的有效尾部。
/// * 當前執行緒必須對該佇列具有獨佔存取權。
unsafe fn complete_all(tail: NonNull<Node>) {
    let mut current = tail;

    // Traverse backwards through the queue (FIFO) and `complete` all of the nodes.
    loop {
        let prev = unsafe { current.as_ref().prev.get() };
        unsafe {
            Node::complete(current);
        }
        match prev {
            Some(prev) => current = prev,
            None => return,
        }
    }
}

/// 防止因 panic 導致節點所在堆疊展開的守衛型別。
struct PanicGuard;

impl Drop for PanicGuard {
    fn drop(&mut self) {
        rtabort!("tried to drop node in intrusive list.");
    }
}

/// 公開的內部 `RwLock` 型別。
pub struct RwLock {
    state: AtomicState,
}

impl RwLock {
    #[inline]
    pub const fn new() -> RwLock {
        RwLock { state: AtomicPtr::new(UNLOCKED) }
    }

    #[inline]
    pub fn try_read(&self) -> bool {
        self.state.fetch_update(Acquire, Relaxed, read_lock).is_ok()
    }

    #[inline]
    pub fn read(&self) {
        if !self.try_read() {
            self.lock_contended(false)
        }
    }

    #[inline]
    pub fn try_write(&self) -> bool {
        // Atomically set the `LOCKED` bit. This is lowered to a single atomic instruction on most
        // modern processors (e.g. "lock bts" on x86 and "ldseta" on modern AArch64), and therefore
        // is more efficient than `fetch_update(lock(true))`, which can spuriously fail if a new
        // node is appended to the queue.
        self.state.fetch_or(LOCKED, Acquire).addr() & LOCKED == 0
    }

    #[inline]
    pub fn write(&self) {
        if !self.try_write() {
            self.lock_contended(true)
        }
    }

    #[cold]
    fn lock_contended(&self, write: bool) {
        let mut node = Node::new(write);
        let mut state = self.state.load(Relaxed);
        let mut count = 0;
        let update_fn = if write { write_lock } else { read_lock };

        loop {
            // Optimistically update the state.
            if let Some(next) = update_fn(state) {
                // The lock is available, try locking it.
                match self.state.compare_exchange_weak(state, next, Acquire, Relaxed) {
                    Ok(_) => return,
                    Err(new) => state = new,
                }
                continue;
            } else if state.addr() & QUEUED == 0 && count < SPIN_COUNT {
                // If the lock is not available and no threads are queued, optimistically spin for a
                // while, using exponential backoff to decrease cache contention.
                for _ in 0..(1 << count) {
                    spin_loop();
                }
                state = self.state.load(Relaxed);
                count += 1;
                continue;
            }
            // The optimistic paths did not succeed, so fall back to parking the thread.

            // First, prepare the node.
            node.prepare();

            // If there are threads queued, this will set the `next` field to be a pointer to the
            // first node in the queue.
            // If the state is read-locked, this will set `next` to the lock count.
            // If it is write-locked, it will set `next` to zero.
            node.next.0 = AtomicPtr::new(state.mask(NODE_MASK).cast());
            node.prev = AtomicLink::new(None);

            // Set the `QUEUED` bit and preserve the `LOCKED` and `DOWNGRADED` bit.
            let mut next = ptr::from_ref(&node)
                .map_addr(|addr| addr | QUEUED | (state.addr() & (DOWNGRADED | LOCKED)))
                as State;

            let mut is_queue_locked = false;
            if state.addr() & QUEUED == 0 {
                // If this is the first node in the queue, set the `tail` field to the node itself
                // to ensure there is a valid `tail` field in the queue (Invariants 1 & 2).
                // This needs to use `set` to avoid invalidating the new pointer.
                node.tail.set(Some(NonNull::from(&node)));
            } else {
                // Otherwise, the tail of the queue is not known.
                node.tail.set(None);

                // Try locking the queue to eagerly add backlinks.
                next = next.map_addr(|addr| addr | QUEUE_LOCKED);

                // Track if we changed the `QUEUE_LOCKED` bit from off to on.
                is_queue_locked = state.addr() & QUEUE_LOCKED == 0;
            }

            // Register the node, using release ordering to propagate our changes to the waking
            // thread.
            if let Err(new) = self.state.compare_exchange_weak(state, next, AcqRel, Relaxed) {
                // The state has changed, just try again.
                state = new;
                continue;
            }
            // The node has been registered, so the structure must not be mutably accessed or
            // destroyed while other threads may be accessing it.

            // Guard against unwinds using a `PanicGuard` that aborts when dropped.
            let guard = PanicGuard;

            // If the current thread locked the queue, unlock it to eagerly adding backlinks.
            if is_queue_locked {
                // SAFETY: This thread set the `QUEUE_LOCKED` bit above.
                unsafe {
                    self.unlock_queue(next);
                }
            }

            // Wait until the node is removed from the queue.
            // SAFETY: the node was created by the current thread.
            unsafe {
                node.wait();
            }

            // The node was removed from the queue, disarm the guard.
            mem::forget(guard);

            // Reload the state and try again.
            state = self.state.load(Relaxed);
            count = 0;
        }
    }

    #[inline]
    pub unsafe fn read_unlock(&self) {
        match self.state.fetch_update(Release, Acquire, |state| {
            if state.addr() & QUEUED == 0 {
                // If there are no threads queued, simply decrement the reader count.
                let count = state.addr() - (SINGLE | LOCKED);
                Some(if count > 0 { without_provenance_mut(count | LOCKED) } else { UNLOCKED })
            } else if state.addr() & DOWNGRADED != 0 {
                // This thread used to have exclusive access, but requested a downgrade. This has
                // not been completed yet, so we still have exclusive access.
                // Retract the downgrade request and unlock, but leave waking up new threads to the
                // thread that already holds the queue lock.
                Some(state.mask(!(DOWNGRADED | LOCKED)))
            } else {
                None
            }
        }) {
            Ok(_) => {}
            // There are waiters queued and the lock count was moved to the tail of the queue.
            Err(state) => unsafe { self.read_unlock_contended(state) },
        }
    }

    /// # 安全性
    ///
    /// * 鎖定上必須有執行緒排隊等待。
    /// * `state` 必須是指向有效佇列中節點的指標。
    /// * 不能有進行中的 `downgrade`。
    #[cold]
    unsafe fn read_unlock_contended(&self, state: State) {
        // SAFETY:
        // The state was observed with acquire ordering above, so the current thread will have
        // observed all node initializations.
        // We also know that no threads can be modifying the queue starting at `state`: because new
        // read-locks cannot be acquired while there are any threads queued on the lock, all
        // queue-lock owners will observe a set `LOCKED` bit in `self.state` and will not modify
        // the queue. The other case that a thread could modify the queue is if a downgrade is in
        // progress (removal of the entire queue), but since that is part of this function's safety
        // contract, we can guarantee that no other threads can modify the queue.
        let tail = unsafe { find_tail_and_add_backlinks(to_node(state)).as_ref() };

        // The lock count is stored in the `next` field of `tail`.
        // Decrement it, making sure to observe all changes made to the queue by the other lock
        // owners by using acquire-release ordering.
        let was_last = tail.next.0.fetch_byte_sub(SINGLE, AcqRel).addr() - SINGLE == 0;
        if was_last {
            // SAFETY: Other threads cannot read-lock while threads are queued. Also, the `LOCKED`
            // bit is still set, so there are no writers. Thus the current thread exclusively owns
            // this lock, even though it is a reader.
            unsafe { self.unlock_contended(state) }
        }
    }

    #[inline]
    pub unsafe fn write_unlock(&self) {
        if let Err(state) =
            self.state.compare_exchange(without_provenance_mut(LOCKED), UNLOCKED, Release, Relaxed)
        {
            // SAFETY: Since other threads cannot acquire the lock, the state can only have changed
            // because there are threads queued on the lock.
            unsafe { self.unlock_contended(state) }
        }
    }

    /// # 安全性
    ///
    /// * 鎖定必須由此執行緒獨佔擁有。
    /// * 鎖定上必須有執行緒排隊等待。
    /// * `state` 必須是指向有效佇列中節點的指標。
    /// * 不能有進行中的 `downgrade`。
    #[cold]
    unsafe fn unlock_contended(&self, state: State) {
        debug_assert_eq!(state.addr() & (DOWNGRADED | QUEUED | LOCKED), QUEUED | LOCKED);

        let mut current = state;

        // We want to atomically release the lock and try to acquire the queue lock.
        loop {
            // First check if the queue lock is already held.
            if current.addr() & QUEUE_LOCKED != 0 {
                // Another thread holds the queue lock, so let them wake up waiters for us.
                let next = current.mask(!LOCKED);
                match self.state.compare_exchange_weak(current, next, Release, Relaxed) {
                    Ok(_) => return,
                    Err(new) => {
                        current = new;
                        continue;
                    }
                }
            }

            // Atomically release the lock and try to acquire the queue lock.
            let next = current.map_addr(|addr| (addr & !LOCKED) | QUEUE_LOCKED);
            match self.state.compare_exchange_weak(current, next, AcqRel, Relaxed) {
                // Now that we have the queue lock, we can wake up the next waiter.
                Ok(_) => {
                    // SAFETY: This thread just acquired the queue lock, and this function's safety
                    // contract requires that there are threads already queued on the lock.
                    unsafe { self.unlock_queue(next) };
                    return;
                }
                Err(new) => current = new,
            }
        }
    }

    /// # 安全性
    ///
    /// * 鎖定必須由此執行緒以寫者方式鎖定。
    #[inline]
    pub unsafe fn downgrade(&self) {
        // Optimistically change the state from write-locked with a single writer and no waiters to
        // read-locked with a single reader and no waiters.
        if let Err(state) = self.state.compare_exchange(
            without_provenance_mut(LOCKED),
            without_provenance_mut(SINGLE | LOCKED),
            Release,
            Relaxed,
        ) {
            // SAFETY: The only way the state can have changed is if there are threads queued.
            // Wake all of them up.
            unsafe { self.downgrade_slow(state) }
        }
    }

    /// 在有執行緒等待佇列的情況下，將鎖定從寫者鎖定降級為讀者鎖定。
    ///
    /// 此函式將喚醒等待佇列中的所有等待者，或指定當前佇列鎖定持有者代替喚醒所有等待者。
    /// 等待者醒來後，將在 `lock_contended` 的執行迴圈中繼續。
    ///
    /// # 安全性
    ///
    /// * 鎖定必須由此執行緒以寫者方式鎖定。
    /// * `state` 必須是指向有效佇列中節點的指標。
    /// * 鎖定上必須有執行緒排隊等待。
    #[cold]
    unsafe fn downgrade_slow(&self, mut state: State) {
        debug_assert_eq!(state.addr() & (DOWNGRADED | QUEUED | LOCKED), QUEUED | LOCKED);

        // Attempt to wake up all waiters by taking ownership of the entire waiter queue.
        loop {
            if state.addr() & QUEUE_LOCKED != 0 {
                // Another thread already holds the queue lock. Tell it to wake up all waiters.
                // If the other thread succeeds in waking up waiters before we release our lock, the
                // effect will be just the same as if we had changed the state below.
                // Otherwise, the `DOWNGRADED` bit will still be set, meaning that when this thread
                // calls `read_unlock` later (because it holds a read lock and must unlock
                // eventually), it will realize that the lock is still exclusively locked and act
                // accordingly.
                let next = state.map_addr(|addr| addr | DOWNGRADED);
                match self.state.compare_exchange_weak(state, next, Release, Relaxed) {
                    Ok(_) => return,
                    Err(new) => state = new,
                }
            } else {
                // Grab the entire queue by swapping the `state` with a single reader.
                let next = ptr::without_provenance_mut(SINGLE | LOCKED);
                if let Err(new) = self.state.compare_exchange_weak(state, next, AcqRel, Relaxed) {
                    state = new;
                    continue;
                }

                // SAFETY: We have full ownership of this queue now, so nobody else can modify it.
                let tail = unsafe { find_tail_and_add_backlinks(to_node(state)) };

                // Wake up all waiters.
                // SAFETY: `tail` was just computed, meaning the whole queue is linked, and we have
                // full ownership of the queue, so we have exclusive access.
                unsafe { complete_all(tail) };

                return;
            }
        }
    }

    /// 解鎖佇列。若請求了降級則喚醒所有執行緒，否則在鎖定未鎖定時喚醒下一個符合條件的執行緒。
    ///
    /// # 安全性
    ///
    /// * 佇列鎖定必須由當前執行緒持有。
    /// * `state` 必須是指向有效佇列中節點的指標。
    /// * 鎖定上必須有執行緒排隊等待。
    unsafe fn unlock_queue(&self, mut state: State) {
        debug_assert_eq!(state.addr() & (QUEUED | QUEUE_LOCKED), QUEUED | QUEUE_LOCKED);

        loop {
            // SAFETY: Since we have the queue lock, nobody else can be modifying the queue.
            let tail = unsafe { find_tail_and_add_backlinks(to_node(state)) };

            if state.addr() & (DOWNGRADED | LOCKED) == LOCKED {
                // Another thread has locked the lock and no downgrade was requested.
                // Leave waking up waiters to them by releasing the queue lock.
                match self.state.compare_exchange_weak(
                    state,
                    state.mask(!QUEUE_LOCKED),
                    Release,
                    Acquire,
                ) {
                    Ok(_) => return,
                    Err(new) => {
                        state = new;
                        continue;
                    }
                }
            }

            // Since we hold the queue lock and downgrades cannot be requested if the lock is
            // already read-locked, we have exclusive control over the queue here and can make
            // modifications.

            let downgrade = state.addr() & DOWNGRADED != 0;
            let is_writer = unsafe { tail.as_ref().write };
            if !downgrade
                && is_writer
                && let Some(prev) = unsafe { tail.as_ref().prev.get() }
            {
                // If we are not downgrading and the next thread is a writer, only wake up that
                // writing thread.

                // Split off `tail`.
                // There are no set `tail` links before the node pointed to by `state`, so the first
                // non-null tail field will be current (Invariant 2).
                // We also fulfill Invariant 4 since `find_tail` was called on this node, which
                // ensures all backlinks are set.
                unsafe {
                    to_node(state).as_ref().tail.set(Some(prev));
                }

                // Try to release the queue lock. We need to check the state again since another
                // thread might have acquired the lock and requested a downgrade.
                let next = state.mask(!QUEUE_LOCKED);
                if let Err(new) = self.state.compare_exchange_weak(state, next, Release, Acquire) {
                    // Undo the tail modification above, so that we can find the tail again above.
                    // As mentioned above, we have exclusive control over the queue, so no other
                    // thread could have noticed the change.
                    unsafe {
                        to_node(state).as_ref().tail.set(Some(tail));
                    }
                    state = new;
                    continue;
                }

                // The tail was split off and the lock was released. Mark the node as completed.
                unsafe {
                    return Node::complete(tail);
                }
            } else {
                // We are either downgrading, the next waiter is a reader, or the queue only
                // consists of one waiter. In any case, just wake all threads.

                // Clear the queue.
                let next =
                    if downgrade { ptr::without_provenance_mut(SINGLE | LOCKED) } else { UNLOCKED };
                if let Err(new) = self.state.compare_exchange_weak(state, next, Release, Acquire) {
                    state = new;
                    continue;
                }

                // SAFETY: we computed `tail` above, and no new nodes can have been added since
                // (otherwise the CAS above would have failed).
                // Thus we have complete control over the whole queue.
                unsafe {
                    return complete_all(tail);
                }
            }
        }
    }
}
