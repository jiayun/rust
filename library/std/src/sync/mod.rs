//! 實用的同步原語。
//!
//! ## 同步的必要性
//!
//! 概念上，一個 Rust 程式是一系列將在電腦上執行的操作。
//! 程式中事件發生的時間軸與程式碼中操作的順序一致。
//!
//! 考慮以下程式碼，對一些全域靜態變數進行操作：
//!
//! ```rust
//! // FIXME(static_mut_refs): Do not allow `static_mut_refs` lint
//! #![allow(static_mut_refs)]
//!
//! static mut A: u32 = 0;
//! static mut B: u32 = 0;
//! static mut C: u32 = 0;
//!
//! fn main() {
//!     unsafe {
//!         A = 3;
//!         B = 4;
//!         A = A + B;
//!         C = B;
//!         println!("{A} {B} {C}");
//!         C = A;
//!     }
//! }
//! ```
//!
//! 看起來儲存在記憶體中的某些變數被修改了，執行了一次加法，
//! 結果存入 `A`，而變數 `C` 被修改了兩次。
//!
//! 只涉及單一執行緒時，結果符合預期：
//! 會印出 `7 4 4` 這一行。
//!
//! 至於幕後發生的事情，當啟用最佳化時，
//! 最終產生的機器碼可能與程式碼差異很大：
//!
//! - 對 `C` 的第一次儲存可能被移到對 `A` 或 `B` 的儲存之前，
//!   _就像_ 我們寫了 `C = 4; A = 3; B = 4`。
//!
//! - 將 `A + B` 賦值給 `A` 的操作可能被移除，因為總和可以儲存在
//!   一個暫存位置直到被印出，全域變數永遠不會被更新。
//!
//! - 最終結果可能只需在編譯時查看程式碼即可確定，
//!   所以[常數折疊][constant folding]可能會將整個區塊轉換為
//!   簡單的 `println!("7 4 4")`。
//!
//! 編譯器可以執行這些最佳化的任意組合，只要最終最佳化後的程式碼
//! 在執行時產生與未最佳化版本相同的結果。
//!
//! 由於現代電腦涉及的[並行性][concurrency]，
//! 關於程式執行順序的假設往往是錯誤的。存取全域變數可能導致
//! 不確定性的結果，**即使**停用了編譯器最佳化，仍然**有可能**
//! 引入同步錯誤。
//!
//! 請注意，得益於 Rust 的安全保證，存取全域（靜態）
//! 變數需要 `unsafe` 程式碼，假設我們不使用此模組中的任何
//! 同步原語。
//!
//! [constant folding]: https://en.wikipedia.org/wiki/Constant_folding
//! [concurrency]: https://en.wikipedia.org/wiki/Concurrency_(computer_science)
//!
//! ## 亂序執行
//!
//! 指令可能以與我們定義的不同順序執行，原因如下：
//!
//! - **編譯器**重新排序指令：如果編譯器能在更早的點發出指令，
//!   它會嘗試這樣做。例如，它可能將記憶體載入提升到程式碼區塊的頂部，
//!   讓 CPU 可以開始[預取][prefetching]記憶體中的值。
//!
//!   在單執行緒情境中，這在編寫訊號處理程式或某些類型的低階程式碼時
//!   可能造成問題。
//!   使用[編譯器屏障][compiler fences]來防止此重新排序。
//!
//! - **單一處理器**以[亂序][out-of-order]執行指令：
//!   現代 CPU 能夠進行[超純量][superscalar]執行，
//!   即多條指令可能同時執行，
//!   即使機器碼描述的是循序行程。
//!
//!   這種重新排序由 CPU 透明地處理。
//!
//! - **多處理器**系統同時執行多個硬體執行緒：
//!   在多執行緒情境中，您可以使用兩種
//!   原語來處理同步：
//!   - [記憶體屏障][memory fences]，確保記憶體存取以正確的順序
//!   對其他 CPU 可見。
//!   - [不可分割操作][atomic operations]，確保同時存取相同
//!   記憶體位置不會導致未定義行為。
//!
//! [prefetching]: https://en.wikipedia.org/wiki/Cache_prefetching
//! [compiler fences]: crate::sync::atomic::compiler_fence
//! [out-of-order]: https://en.wikipedia.org/wiki/Out-of-order_execution
//! [superscalar]: https://en.wikipedia.org/wiki/Superscalar_processor
//! [memory fences]: crate::sync::atomic::fence
//! [atomic operations]: crate::sync::atomic
//!
//! ## 較高階的同步物件
//!
//! 大多數低階同步原語相當容易出錯且使用不便，
//! 這就是為什麼標準函式庫也提供一些
//! 較高階的同步物件。
//!
//! 這些抽象可以從低階原語建構出來。
//! 為了效率，標準函式庫中的同步物件通常
//! 藉由作業系統核心的協助來實作，核心
//! 能夠在執行緒等待獲取鎖定時重新排程它們。
//!
//! 以下是可用同步物件的概覽：
//!
//! - [`Arc`]：不可分割參照計數指標，可用於
//!   多執行緒環境中，延長某些資料的生命週期，
//!   直到所有執行緒都使用完畢。
//!
//! - [`Barrier`]：確保多個執行緒會等待彼此
//!   到達程式中的某一點，然後再一起繼續執行。
//!
//! - [`Condvar`]：條件變數，提供在等待事件發生時
//!   阻塞執行緒的能力。
//!
//! - [`mpsc`]：多生產者、單一消費者佇列，用於
//!   基於訊息的通訊。可以提供輕量的
//!   執行緒間同步機制，代價是一些額外的記憶體。
//!
//! - [`mpmc`]：多生產者、多消費者佇列，用於
//!   基於訊息的通訊。可以提供輕量的
//!   執行緒間同步機制，代價是一些額外的記憶體。
//!
//! - [`Mutex`]：互斥鎖機制，確保最多
//!   一個執行緒能夠同時存取某些資料。
//!
//! - [`Once`]：用於執行緒安全的一次性全域初始化常式。
//!   主要用於實作其他型別，如 [`OnceLock`]。
//!
//! - [`OnceLock`]：用於執行緒安全的變數一次性初始化，
//!   可根據呼叫者使用不同的初始化器。
//!
//! - [`LazyLock`]：用於執行緒安全的變數一次性初始化，
//!   使用在建立時提供的一個無引數初始化函式。
//!
//! - [`RwLock`]：提供一種互斥鎖機制，允許
//!   同時有多個讀取者，但一次只允許一個
//!   寫入者。在某些情況下，這可能比
//!   互斥鎖更有效率。
//!
//! [`Arc`]: crate::sync::Arc
//! [`Barrier`]: crate::sync::Barrier
//! [`Condvar`]: crate::sync::Condvar
//! [`mpmc`]: crate::sync::mpmc
//! [`mpsc`]: crate::sync::mpsc
//! [`Mutex`]: crate::sync::Mutex
//! [`Once`]: crate::sync::Once
//! [`OnceLock`]: crate::sync::OnceLock
//! [`RwLock`]: crate::sync::RwLock

#![stable(feature = "rust1", since = "1.0.0")]

// No formatting: this file is just re-exports, and their order is worth preserving.
#![cfg_attr(rustfmt, rustfmt::skip)]

// These come from `core` & `alloc` and only in one flavor: no poisoning.
#[unstable(feature = "exclusive_wrapper", issue = "98407")]
pub use core::sync::Exclusive;
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::sync::atomic;

#[unstable(feature = "unique_rc_arc", issue = "112566")]
pub use alloc_crate::sync::UniqueArc;
#[stable(feature = "rust1", since = "1.0.0")]
pub use alloc_crate::sync::{Arc, Weak};

#[unstable(feature = "mpmc_channel", issue = "126840")]
pub mod mpmc;
pub mod mpsc;
#[unstable(feature = "oneshot_channel", issue = "143674")]
pub mod oneshot;

pub(crate) mod once; // `pub(crate)` for the `sys::sync::once` implementations and `LazyLock`.

#[stable(feature = "rust1", since = "1.0.0")]
pub use self::once::{Once, OnceState};

#[stable(feature = "rust1", since = "1.0.0")]
#[doc(inline)]
#[expect(deprecated)]
pub use self::once::ONCE_INIT;

mod barrier;
mod lazy_lock;
mod once_lock;
mod reentrant_lock;

// These exist only in one flavor: no poisoning.
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::barrier::{Barrier, BarrierWaitResult};
#[stable(feature = "lazy_cell", since = "1.80.0")]
pub use self::lazy_lock::LazyLock;
#[stable(feature = "once_cell", since = "1.70.0")]
pub use self::once_lock::OnceLock;
#[unstable(feature = "reentrant_lock", issue = "121440")]
pub use self::reentrant_lock::{ReentrantLock, ReentrantLockGuard};

// Note: in the future we will change the default version in `std::sync` to the non-poisoning
// version over an edition.
// See https://github.com/rust-lang/rust/issues/134645#issuecomment-3324577500 for more details.

#[unstable(feature = "sync_nonpoison", issue = "134645")]
pub mod nonpoison;
#[unstable(feature = "sync_poison_mod", issue = "134646")]
pub mod poison;

// FIXME(sync_poison_mod): remove all `#[doc(inline)]` once the modules are stabilized.

// These exist only with poisoning.
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(inline)]
pub use self::poison::{LockResult, PoisonError};

// These exist in both flavors: with and without poisoning.
// The historical default is the version with poisoning.
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(inline)]
pub use self::poison::{
    TryLockError, TryLockResult,
    Mutex, MutexGuard,
    RwLock, RwLockReadGuard, RwLockWriteGuard,
    Condvar,
};

#[unstable(feature = "mapped_lock_guards", issue = "117108")]
#[doc(inline)]
pub use self::poison::{MappedMutexGuard, MappedRwLockReadGuard, MappedRwLockWriteGuard};

/// 一個型別，表示在條件變數上的計時等待是否因逾時而回傳。
///
/// 由 [`wait_timeout`] 方法回傳。
///
/// [`wait_timeout`]: Condvar::wait_timeout
#[derive(Debug, PartialEq, Eq, Copy, Clone)]
#[stable(feature = "wait_timeout", since = "1.5.0")]
pub struct WaitTimeoutResult(bool);

impl WaitTimeoutResult {
    /// 若已知等待已逾時，回傳 `true`。
    ///
    /// # 範例
    ///
    /// 此範例產生一個執行緒，該執行緒將在更新布林值並
    /// 通知條件變數之前休眠 20 毫秒。
    ///
    /// 主執行緒將在條件變數上以 10 毫秒的逾時等待，
    /// 並在逾時時離開迴圈。
    ///
    /// ```
    /// use std::sync::{Arc, Condvar, Mutex};
    /// use std::thread;
    /// use std::time::Duration;
    ///
    /// let pair = Arc::new((Mutex::new(false), Condvar::new()));
    /// let pair2 = Arc::clone(&pair);
    ///
    /// # let handle =
    /// thread::spawn(move || {
    ///     let (lock, cvar) = &*pair2;
    ///
    ///     // Let's wait 20 milliseconds before notifying the condvar.
    ///     thread::sleep(Duration::from_millis(20));
    ///
    ///     let mut started = lock.lock().unwrap();
    ///     // We update the boolean value.
    ///     *started = true;
    ///     cvar.notify_one();
    /// });
    ///
    /// // Wait for the thread to start up.
    /// let (lock, cvar) = &*pair;
    /// loop {
    ///     // Let's put a timeout on the condvar's wait.
    ///     let result = cvar.wait_timeout(lock.lock().unwrap(), Duration::from_millis(10)).unwrap();
    ///     // 10 milliseconds have passed.
    ///     if result.1.timed_out() {
    ///         // timed out now and we can leave.
    ///         break
    ///     }
    /// }
    /// # // Prevent leaks for Miri.
    /// # let _ = handle.join();
    /// ```
    #[must_use]
    #[stable(feature = "wait_timeout", since = "1.5.0")]
    pub fn timed_out(&self) -> bool {
        self.0
    }
}
