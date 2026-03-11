//! 原子型別
//!
//! 原子型別提供執行緒間基本的共享記憶體通訊，是其他並行型別的基礎構建塊。
//!
//! 本模組定義了部分基本型別的原子版本，包括 [`AtomicBool`]、[`AtomicIsize`]、[`AtomicUsize`]、
//! [`AtomicI8`]、[`AtomicU16`] 等。原子型別提供的操作在正確使用時，能夠同步執行緒間的更新。
//!
//! 原子變數可以安全地在執行緒間共享（它們實作了 [`Sync`]），但本身並不提供共享機制，
//! 並遵循 Rust 的[執行緒模型](../../../std/thread/index.html#the-threading-model)。
//! 共享原子變數最常見的方式是將其放入 [`Arc`][arc]（原子引用計數的共享指標）中。
//!
//! [arc]: ../../../std/sync/struct.Arc.html
//!
//! 原子型別可以儲存在靜態變數中，使用類似 [`AtomicBool::new`][AtomicBool::new] 這樣的常數初始化器
//! 進行初始化。原子靜態變數常用於延遲的全域初始化。
//!
//! ## 原子存取的記憶體模型
//!
//! Rust 的原子型別目前遵循與 [C++20 原子型別][cpp]相同的規則，具體來說是
//! [`intro.races`][cpp-intro.races] 章節中的規則，但不包含「consume」記憶體排序。由於 C++ 使用
//! 基於物件的記憶體模型，而 Rust 是基於存取的，因此需要進行一些轉換才能將 C++ 規則應用到
//! Rust 中：每當 C++ 提到「物件的值」時，我們理解為讀取時獲得的位元組結果。C++ 標準中所說的
//! 「原子物件的值」，是指執行原子載入（透過本模組提供的操作）的結果。「修改原子物件」是指
//! 原子儲存。
//!
//! 最終結果 *幾乎* 等同於說：對 Rust 原子型別之一建立 *共享引用*，相當於在 C++ 中建立
//! `atomic_ref`，當共享引用的生命週期結束時，該 `atomic_ref` 也被銷毀。主要差異在於 Rust 允許
//! 對同一記憶體進行並行的原子與非原子讀取，因為這在 C++ 記憶體模型中不會造成問題；在 C++ 中
//! 這是被禁止的，因為記憶體被劃分為「原子物件」和「非原子物件」（`atomic_ref` 會暫時將非原子
//! 物件轉換為原子物件）。
//!
//! 此模型最重要的一點是：*資料競爭* 是未定義行為。資料競爭被定義為衝突的非同步存取，其中至少
//! 一次存取是非原子的。這裡的「衝突」是指存取影響到記憶體的重疊區域，且至少有一次是寫入。
//! （未成功的 `compare_exchange` 或 `compare_exchange_weak` 不視為寫入。）根據記憶體模型的
//! happens-before 順序，若兩次存取都不 *happens-before* 另一次，則為 *非同步* 的。
//!
//! 記憶體模型中另一個可能導致未定義行為的原因是混合大小存取：Rust 繼承了 C++ 的限制，即非同步
//! 的衝突原子存取不得部分重疊。換句話說，每對非同步原子存取必須是互不相交的、存取完全相同的
//! 記憶體（包括使用相同的存取大小），或兩者都是讀取。
//!
//! 每次原子存取都需要一個 [`Ordering`][Ordering]，用以定義操作如何與 happens-before 順序互動。
//! 這些排序的行為與對應的 [C++20 原子排序][cpp_memory_order]相同。更多資訊請參閱
//! [nomicon]。
//!
//! [cpp]: https://en.cppreference.com/w/cpp/atomic
//! [cpp-intro.races]: https://timsong-cpp.github.io/cppwp/n4868/intro.multithread#intro.races
//! [cpp_memory_order]: https://en.cppreference.com/w/cpp/atomic/memory_order
//! [nomicon]: ../../../nomicon/atomics.html
//!
//! ```rust,no_run undefined_behavior
//! use std::sync::atomic::{AtomicU16, AtomicU8, Ordering};
//! use std::mem::transmute;
//! use std::thread;
//!
//! let atomic = AtomicU16::new(0);
//!
//! thread::scope(|s| {
//!     // This is UB: conflicting non-synchronized accesses, at least one of which is non-atomic.
//!     s.spawn(|| atomic.store(1, Ordering::Relaxed)); // atomic store
//!     s.spawn(|| unsafe { atomic.as_ptr().write(2) }); // non-atomic write
//! });
//!
//! thread::scope(|s| {
//!     // This is fine: the accesses do not conflict (as none of them performs any modification).
//!     // In C++ this would be disallowed since creating an `atomic_ref` precludes
//!     // further non-atomic accesses, but Rust does not have that limitation.
//!     s.spawn(|| atomic.load(Ordering::Relaxed)); // atomic load
//!     s.spawn(|| unsafe { atomic.as_ptr().read() }); // non-atomic read
//! });
//!
//! thread::scope(|s| {
//!     // This is fine: `join` synchronizes the code in a way such that the atomic
//!     // store happens-before the non-atomic write.
//!     let handle = s.spawn(|| atomic.store(1, Ordering::Relaxed)); // atomic store
//!     handle.join().expect("thread won't panic"); // synchronize
//!     s.spawn(|| unsafe { atomic.as_ptr().write(2) }); // non-atomic write
//! });
//!
//! thread::scope(|s| {
//!     // This is UB: non-synchronized conflicting differently-sized atomic accesses.
//!     s.spawn(|| atomic.store(1, Ordering::Relaxed));
//!     s.spawn(|| unsafe {
//!         let differently_sized = transmute::<&AtomicU16, &AtomicU8>(&atomic);
//!         differently_sized.store(2, Ordering::Relaxed);
//!     });
//! });
//!
//! thread::scope(|s| {
//!     // This is fine: `join` synchronizes the code in a way such that
//!     // the 1-byte store happens-before the 2-byte store.
//!     let handle = s.spawn(|| atomic.store(1, Ordering::Relaxed));
//!     handle.join().expect("thread won't panic");
//!     s.spawn(|| unsafe {
//!         let differently_sized = transmute::<&AtomicU16, &AtomicU8>(&atomic);
//!         differently_sized.store(2, Ordering::Relaxed);
//!     });
//! });
//! ```
//!
//! # 可攜性
//!
//! 本模組中所有原子型別若可用，均保證是[無鎖定（lock-free）][lock-free]的。這意味著它們不會在
//! 內部獲取全域互斥鎖。原子型別和操作不保證是無等待（wait-free）的。這意味著像 `fetch_or`
//! 這樣的操作可能使用比較並交換（compare-and-swap）迴圈來實作。
//!
//! 原子操作可能在指令層面以更大尺寸的原子操作來實作。例如，某些平台使用 4 位元組原子指令來
//! 實作 `AtomicI8`。請注意，這種模擬不應影響程式碼的正確性，只是需要了解的事項。
//!
//! 本模組中的原子型別可能並非在所有平台上都可用。不過，這裡的原子型別都被廣泛支援，通常可以
//! 依賴其存在。一些值得注意的例外：
//!
//! * 使用 32 位元指標的 PowerPC 和 MIPS 平台沒有 `AtomicU64` 或 `AtomicI64` 型別。
//! * ARMv4T 和 ARMv5TE 等老舊 ARM 平台對原子操作的硬體支援非常有限。裸機目標會完全停用本
//!   模組，但 Linux 目標[使用核心][use the kernel]來輔助（但帶來效能損失）。直到 ARMv6K 及以後，
//!   ARM CPU 才在硬體中支援載入/儲存和比較並交換（CAS）原子操作。
//! * ARMv6-M 和 ARMv8-M 基線目標（`thumbv6m-*` 和 `thumbv8m.base-*`）只提供 `load` 和 `store`
//!   操作，不支援比較並交換（CAS）操作，例如 `swap`、`fetch_add` 等。完整的 CAS 支援在
//!   ARMv7-M 和 ARMv8-M Mainline（`thumbv7m-*`、`thumbv7em*` 和 `thumbv8m.main-*`）上可用。
//!
//! [use the kernel]: https://www.kernel.org/doc/Documentation/arm/kernel_user_helpers.txt
//!
//! 請注意，未來可能會新增同樣不支援某些原子操作的平台。追求最大可攜性的程式碼應謹慎選擇使用
//! 的原子型別。`AtomicUsize` 和 `AtomicIsize` 通常是可攜性最高的，但即使如此也並非隨處可用。
//! 作為參考，`std` 函式庫需要 `AtomicBool` 和指標大小的原子型別，但 `core` 則不需要。
//!
//! `#[cfg(target_has_atomic)]` 屬性可用於根據目標支援的位元寬度進行條件編譯。它是為每個支援的
//! 大小設置的鍵值選項，值為 "8"、"16"、"32"、"64"、"128" 以及表示指標大小原子型別的 "ptr"。
//!
//! [lock-free]: https://en.wikipedia.org/wiki/Non-blocking_algorithm
//!
//! # 對唯讀記憶體的原子存取
//!
//! 一般而言，*所有* 對唯讀記憶體的原子存取都是未定義行為。例如，嘗試執行一個肯定會失敗的
//! `compare_exchange`（概念上是唯讀操作），若底層記憶體頁以唯讀方式對映，仍可能導致記憶體區段
//! 錯誤（segmentation fault）。由於原子 `load` 可能使用比較交換操作來實作，即使是 `load` 也可能
//! 在唯讀記憶體上發生錯誤。
//!
//! 就本節而言，「唯讀記憶體」定義為在底層目標中為唯讀的記憶體，即頁面以唯讀旗標對映，任何寫入
//! 嘗試都會導致分頁錯誤。特別地，指向讀寫對映記憶體的 `&u128` 引用 *不* 被視為指向「唯讀記憶
//! 體」。在 Rust 中，幾乎所有記憶體都是讀寫的；唯一的例外是由不具有內部可變性的 `const` 項目
//! 或 `static` 項目建立的記憶體，以及由作業系統透過平台特定 API 明確標記為唯讀的記憶體。
//!
//! 作為上述一般規則的例外，使用 `Ordering::Relaxed` 的「足夠小」原子載入以一種在唯讀記憶體上
//! 也能工作的方式實作，因此不是未定義行為。使載入「足夠小」的確切大小限制因目標而異：
//!
//! | `target_arch` | 大小限制 |
//! |---------------|---------|
//! | `x86`, `arm`, `loongarch32`, `mips`, `mips32r6`, `powerpc`, `riscv32`, `sparc`, `hexagon` | 4 位元組 |
//! | `x86_64`, `aarch64`, `loongarch64`, `mips64`, `mips64r6`, `powerpc64`, `riscv64`, `sparc64`, `s390x` | 8 位元組 |
//!
//! 超過此限制的原子載入、排序不是 `Relaxed` 的原子載入，以及 *所有* 對未列於表格中目標的原子
//! 載入，在某些條件下可能仍是唯讀的，但這不是穩定的保證，不應依賴此行為。
//!
//! 若你需要在唯讀記憶體上執行 acquire 載入，可以改為先執行 relaxed 載入，再執行 acquire 柵欄。
//!
//! # 範例
//!
//! 一個簡單的自旋鎖：
//!
//! ```ignore-wasm
//! use std::sync::Arc;
//! use std::sync::atomic::{AtomicUsize, Ordering};
//! use std::{hint, thread};
//!
//! fn main() {
//!     let spinlock = Arc::new(AtomicUsize::new(1));
//!
//!     let spinlock_clone = Arc::clone(&spinlock);
//!
//!     let thread = thread::spawn(move || {
//!         spinlock_clone.store(0, Ordering::Release);
//!     });
//!
//!     // Wait for the other thread to release the lock
//!     while spinlock.load(Ordering::Acquire) != 0 {
//!         hint::spin_loop();
//!     }
//!
//!     if let Err(panic) = thread.join() {
//!         println!("Thread had an error: {panic:?}");
//!     }
//! }
//! ```
//!
//! 保持全域活躍執行緒計數：
//!
//! ```
//! use std::sync::atomic::{AtomicUsize, Ordering};
//!
//! static GLOBAL_THREAD_COUNT: AtomicUsize = AtomicUsize::new(0);
//!
//! // Note that Relaxed ordering doesn't synchronize anything
//! // except the global thread counter itself.
//! let old_thread_count = GLOBAL_THREAD_COUNT.fetch_add(1, Ordering::Relaxed);
//! // Note that this number may not be true at the moment of printing
//! // because some other thread may have changed static value already.
//! println!("live threads: {}", old_thread_count + 1);
//! ```

#![stable(feature = "rust1", since = "1.0.0")]
#![cfg_attr(not(target_has_atomic_load_store = "8"), allow(dead_code))]
#![cfg_attr(not(target_has_atomic_load_store = "8"), allow(unused_imports))]
#![rustc_diagnostic_item = "atomic_mod"]
// Clippy complains about the pattern of "safe function calling unsafe function taking pointers".
// This happens with AtomicPtr intrinsics but is fine, as the pointers clippy is concerned about
// are just normal values that get loaded/stored, but not dereferenced.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use self::Ordering::*;
use crate::cell::UnsafeCell;
use crate::hint::spin_loop;
use crate::intrinsics::AtomicOrdering as AO;
use crate::{fmt, intrinsics};

trait Sealed {}

/// 可原子修改的基本型別的標記特徵（marker trait）。
///
/// 這是 <code>[Atomic]\<T></code> 的實作細節，可能隨時消失或被替換。
///
/// # 安全性
///
/// 實作此特徵的型別必須是可原子修改的基本型別。
///
/// 關聯型別 `Self::AtomicInner` 必須與 `Self` 具有相同的大小和位元有效性，
/// 但可能有更高的對齊要求，因此以下 `transmute` 是合理的：
///
/// - `&mut Self::AtomicInner` 轉換為 `&mut Self`
/// - `Self` 轉換為 `Self::AtomicInner` 或反向轉換
#[unstable(
    feature = "atomic_internals",
    reason = "implementation detail which may disappear or be replaced at any time",
    issue = "none"
)]
#[expect(private_bounds)]
pub unsafe trait AtomicPrimitive: Sized + Copy + Sealed {
    /// 臨時的實作細節。
    type AtomicInner: Sized;
}

macro impl_atomic_primitive(
    $Atom:ident $(<$T:ident>)? ($Primitive:ty),
    size($size:literal),
    align($align:literal) $(,)?
) {
    impl $(<$T>)? Sealed for $Primitive {}

    #[unstable(
        feature = "atomic_internals",
        reason = "implementation detail which may disappear or be replaced at any time",
        issue = "none"
    )]
    #[cfg(target_has_atomic_load_store = $size)]
    unsafe impl $(<$T>)? AtomicPrimitive for $Primitive {
        type AtomicInner = $Atom $(<$T>)?;
    }
}

impl_atomic_primitive!(AtomicBool(bool), size("8"), align(1));
impl_atomic_primitive!(AtomicI8(i8), size("8"), align(1));
impl_atomic_primitive!(AtomicU8(u8), size("8"), align(1));
impl_atomic_primitive!(AtomicI16(i16), size("16"), align(2));
impl_atomic_primitive!(AtomicU16(u16), size("16"), align(2));
impl_atomic_primitive!(AtomicI32(i32), size("32"), align(4));
impl_atomic_primitive!(AtomicU32(u32), size("32"), align(4));
impl_atomic_primitive!(AtomicI64(i64), size("64"), align(8));
impl_atomic_primitive!(AtomicU64(u64), size("64"), align(8));
impl_atomic_primitive!(AtomicI128(i128), size("128"), align(16));
impl_atomic_primitive!(AtomicU128(u128), size("128"), align(16));

#[cfg(target_pointer_width = "16")]
impl_atomic_primitive!(AtomicIsize(isize), size("ptr"), align(2));
#[cfg(target_pointer_width = "32")]
impl_atomic_primitive!(AtomicIsize(isize), size("ptr"), align(4));
#[cfg(target_pointer_width = "64")]
impl_atomic_primitive!(AtomicIsize(isize), size("ptr"), align(8));

#[cfg(target_pointer_width = "16")]
impl_atomic_primitive!(AtomicUsize(usize), size("ptr"), align(2));
#[cfg(target_pointer_width = "32")]
impl_atomic_primitive!(AtomicUsize(usize), size("ptr"), align(4));
#[cfg(target_pointer_width = "64")]
impl_atomic_primitive!(AtomicUsize(usize), size("ptr"), align(8));

#[cfg(target_pointer_width = "16")]
impl_atomic_primitive!(AtomicPtr<T>(*mut T), size("ptr"), align(2));
#[cfg(target_pointer_width = "32")]
impl_atomic_primitive!(AtomicPtr<T>(*mut T), size("ptr"), align(4));
#[cfg(target_pointer_width = "64")]
impl_atomic_primitive!(AtomicPtr<T>(*mut T), size("ptr"), align(8));

/// 可從多個執行緒安全修改的記憶體位置。
///
/// 此型別與底層型別 `T` 具有相同的大小和位元有效性。然而，此型別的對齊始終等於其大小，
/// 即使在 `T` 的對齊小於其大小的目標平台上也是如此。
///
/// 關於原子型別與非原子型別的差異，以及此型別可攜性的更多資訊，請參閱
/// [模組層級文件][module-level documentation]。
///
/// **注意：** 此型別僅在支援對 `T` 進行原子載入和儲存的平台上可用。
///
/// [module-level documentation]: crate::sync::atomic
#[unstable(feature = "generic_atomic", issue = "130539")]
pub type Atomic<T> = <T as AtomicPrimitive>::AtomicInner;

// Some architectures don't have byte-sized atomics, which results in LLVM
// emulating them using a LL/SC loop. However for AtomicBool we can take
// advantage of the fact that it only ever contains 0 or 1 and use atomic OR/AND
// instead, which LLVM can emulate using a larger atomic OR/AND operation.
//
// This list should only contain architectures which have word-sized atomic-or/
// atomic-and instructions but don't natively support byte-sized atomics.
#[cfg(target_has_atomic = "8")]
const EMULATE_ATOMIC_BOOL: bool = cfg!(any(
    target_arch = "riscv32",
    target_arch = "riscv64",
    target_arch = "loongarch32",
    target_arch = "loongarch64"
));

/// 可在執行緒間安全共享的布林型別。
///
/// 此型別與 [`bool`] 具有相同的大小、對齊和位元有效性。
///
/// **注意：** 此型別僅在支援 `u8` 原子載入和儲存的平台上可用。
#[cfg(target_has_atomic_load_store = "8")]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "AtomicBool"]
#[repr(C, align(1))]
pub struct AtomicBool {
    v: UnsafeCell<u8>,
}

#[cfg(target_has_atomic_load_store = "8")]
#[stable(feature = "rust1", since = "1.0.0")]
impl Default for AtomicBool {
    /// 建立一個初始值為 `false` 的 `AtomicBool`。
    #[inline]
    fn default() -> Self {
        Self::new(false)
    }
}

// Send is implicitly implemented for AtomicBool.
#[cfg(target_has_atomic_load_store = "8")]
#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl Sync for AtomicBool {}

/// 可在執行緒間安全共享的原始指標型別。
///
/// 此型別與 `*mut T` 具有相同的大小和位元有效性。
///
/// **注意：** 此型別僅在支援指標原子載入和儲存的平台上可用。其大小取決於目標平台的指標大小。
#[cfg(target_has_atomic_load_store = "ptr")]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "AtomicPtr"]
#[cfg_attr(target_pointer_width = "16", repr(C, align(2)))]
#[cfg_attr(target_pointer_width = "32", repr(C, align(4)))]
#[cfg_attr(target_pointer_width = "64", repr(C, align(8)))]
pub struct AtomicPtr<T> {
    p: UnsafeCell<*mut T>,
}

#[cfg(target_has_atomic_load_store = "ptr")]
#[stable(feature = "rust1", since = "1.0.0")]
impl<T> Default for AtomicPtr<T> {
    /// 建立一個空指標 `AtomicPtr<T>`。
    fn default() -> AtomicPtr<T> {
        AtomicPtr::new(crate::ptr::null_mut())
    }
}

#[cfg(target_has_atomic_load_store = "ptr")]
#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T> Send for AtomicPtr<T> {}
#[cfg(target_has_atomic_load_store = "ptr")]
#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T> Sync for AtomicPtr<T> {}

/// 原子記憶體排序
///
/// 記憶體排序規定了原子操作同步記憶體的方式。在最弱的 [`Ordering::Relaxed`][Ordering::Relaxed]
/// 排序中，只有操作直接影響的記憶體才會被同步。另一方面，一對 [`Ordering::SeqCst`][Ordering::SeqCst]
/// 儲存-載入操作在同步其他記憶體的同時，還為所有執行緒中的此類操作額外保持全序（total order）。
///
/// Rust 的記憶體排序[與 C++20 相同](https://en.cppreference.com/w/cpp/atomic/memory_order)。
///
/// 更多資訊請參閱 [nomicon]。
///
/// [nomicon]: ../../../nomicon/atomics.html
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
#[rustc_diagnostic_item = "Ordering"]
pub enum Ordering {
    /// 無排序約束，僅原子操作。
    ///
    /// 對應於 C++20 中的 [`memory_order_relaxed`]。
    ///
    /// [`memory_order_relaxed`]: https://en.cppreference.com/w/cpp/atomic/memory_order#Relaxed_ordering
    #[stable(feature = "rust1", since = "1.0.0")]
    Relaxed,
    /// 與儲存操作搭配使用時，所有先前的操作都會在任何以 [`Acquire`][Acquire]（或更強）排序
    /// 載入此值之前排序。特別地，所有先前的寫入對於執行 [`Acquire`][Acquire]（或更強）載入
    /// 此值的所有執行緒都可見。
    ///
    /// 請注意，將此排序用於同時包含載入和儲存的操作，會導致 [`Relaxed`][Relaxed] 載入操作！
    ///
    /// 此排序僅適用於可執行儲存的操作。
    ///
    /// 對應於 C++20 中的 [`memory_order_release`]。
    ///
    /// [`memory_order_release`]: https://en.cppreference.com/w/cpp/atomic/memory_order#Release-Acquire_ordering
    #[stable(feature = "rust1", since = "1.0.0")]
    Release,
    /// 與載入操作搭配使用時，若載入的值是由具有 [`Release`][Release]（或更強）排序的儲存操作
    /// 寫入的，則所有後續操作都會在該儲存之後排序。特別地，所有後續載入都能看到儲存之前寫入的資料。
    ///
    /// 請注意，將此排序用於同時包含載入和儲存的操作，會導致 [`Relaxed`][Relaxed] 儲存操作！
    ///
    /// 此排序僅適用於可執行載入的操作。
    ///
    /// 對應於 C++20 中的 [`memory_order_acquire`]。
    ///
    /// [`memory_order_acquire`]: https://en.cppreference.com/w/cpp/atomic/memory_order#Release-Acquire_ordering
    #[stable(feature = "rust1", since = "1.0.0")]
    Acquire,
    /// 同時具有 [`Acquire`][Acquire] 和 [`Release`][Release] 的效果：
    /// 對於載入操作使用 [`Acquire`][Acquire] 排序，對於儲存操作使用 [`Release`][Release] 排序。
    ///
    /// 請注意，在 `compare_and_swap` 的情況下，操作可能最終不執行任何儲存，因此只有
    /// [`Acquire`][Acquire] 排序。然而，`AcqRel` 永遠不會執行 [`Relaxed`][Relaxed] 存取。
    ///
    /// 此排序僅適用於同時包含載入和儲存的操作。
    ///
    /// 對應於 C++20 中的 [`memory_order_acq_rel`]。
    ///
    /// [`memory_order_acq_rel`]: https://en.cppreference.com/w/cpp/atomic/memory_order#Release-Acquire_ordering
    #[stable(feature = "rust1", since = "1.0.0")]
    AcqRel,
    /// 類似 [`Acquire`][Acquire]/[`Release`][Release]/[`AcqRel`][AcqRel]（分別用於載入、儲存和
    /// 載入並儲存操作），並額外保證所有執行緒以相同順序看到所有順序一致（sequentially consistent）
    /// 的操作。
    ///
    /// 對應於 C++20 中的 [`memory_order_seq_cst`]。
    ///
    /// [`memory_order_seq_cst`]: https://en.cppreference.com/w/cpp/atomic/memory_order#Sequentially-consistent_ordering
    #[stable(feature = "rust1", since = "1.0.0")]
    SeqCst,
}

/// 初始化為 `false` 的 [`AtomicBool`][AtomicBool]。
#[cfg(target_has_atomic_load_store = "8")]
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(
    since = "1.34.0",
    note = "the `new` function is now preferred",
    suggestion = "AtomicBool::new(false)"
)]
pub const ATOMIC_BOOL_INIT: AtomicBool = AtomicBool::new(false);

#[cfg(target_has_atomic_load_store = "8")]
impl AtomicBool {
    /// 建立一個新的 `AtomicBool`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::AtomicBool;
    ///
    /// let atomic_true = AtomicBool::new(true);
    /// let atomic_false = AtomicBool::new(false);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_atomic_new", since = "1.24.0")]
    #[must_use]
    pub const fn new(v: bool) -> AtomicBool {
        AtomicBool { v: UnsafeCell::new(v as u8) }
    }

    /// 從指標建立新的 `AtomicBool`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{self, AtomicBool};
    ///
    /// // Get a pointer to an allocated value
    /// let ptr: *mut bool = Box::into_raw(Box::new(false));
    ///
    /// assert!(ptr.cast::<AtomicBool>().is_aligned());
    ///
    /// {
    ///     // Create an atomic view of the allocated value
    ///     let atomic = unsafe { AtomicBool::from_ptr(ptr) };
    ///
    ///     // Use `atomic` for atomic operations, possibly share it with other threads
    ///     atomic.store(true, atomic::Ordering::Relaxed);
    /// }
    ///
    /// // It's ok to non-atomically access the value behind `ptr`,
    /// // since the reference to the atomic ended its lifetime in the block above
    /// assert_eq!(unsafe { *ptr }, true);
    ///
    /// // Deallocate the value
    /// unsafe { drop(Box::from_raw(ptr)) }
    /// ```
    ///
    /// # 安全性
    ///
    /// * `ptr` 必須對齊到 `align_of::<AtomicBool>()`（請注意，這始終為真，因為
    ///   `align_of::<AtomicBool>() == 1`）。
    /// * `ptr` 在整個生命週期 `'a` 內必須對讀取和寫入都是[有效的][valid]。
    /// * 你必須遵守[原子存取的記憶體模型][Memory model for atomic accesses]。特別地，在未同步的
    ///   情況下，不允許混用衝突的原子與非原子存取，或不同大小的原子存取。
    ///
    /// [valid]: crate::ptr#safety
    /// [Memory model for atomic accesses]: self#memory-model-for-atomic-accesses
    #[inline]
    #[stable(feature = "atomic_from_ptr", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_atomic_from_ptr", since = "1.84.0")]
    pub const unsafe fn from_ptr<'a>(ptr: *mut bool) -> &'a AtomicBool {
        // SAFETY: guaranteed by the caller
        unsafe { &*ptr.cast() }
    }

    /// 回傳對底層 [`bool`] 的可變引用。
    ///
    /// 這是安全的，因為可變引用保證沒有其他執行緒同時存取原子資料。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let mut some_bool = AtomicBool::new(true);
    /// assert_eq!(*some_bool.get_mut(), true);
    /// *some_bool.get_mut() = false;
    /// assert_eq!(some_bool.load(Ordering::SeqCst), false);
    /// ```
    #[inline]
    #[stable(feature = "atomic_access", since = "1.15.0")]
    pub fn get_mut(&mut self) -> &mut bool {
        // SAFETY: the mutable reference guarantees unique ownership.
        unsafe { &mut *(self.v.get() as *mut bool) }
    }

    /// 取得對 `&mut bool` 的原子存取。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(atomic_from_mut)]
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let mut some_bool = true;
    /// let a = AtomicBool::from_mut(&mut some_bool);
    /// a.store(false, Ordering::Relaxed);
    /// assert_eq!(some_bool, false);
    /// ```
    #[inline]
    #[cfg(target_has_atomic_equal_alignment = "8")]
    #[unstable(feature = "atomic_from_mut", issue = "76314")]
    pub fn from_mut(v: &mut bool) -> &mut Self {
        // SAFETY: the mutable reference guarantees unique ownership, and
        // alignment of both `bool` and `Self` is 1.
        unsafe { &mut *(v as *mut bool as *mut Self) }
    }

    /// 取得對 `&mut [AtomicBool]` 切片的非原子存取。
    ///
    /// 這是安全的，因為可變引用保證沒有其他執行緒同時存取原子資料。
    ///
    /// # 範例
    ///
    /// ```ignore-wasm
    /// #![feature(atomic_from_mut)]
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let mut some_bools = [const { AtomicBool::new(false) }; 10];
    ///
    /// let view: &mut [bool] = AtomicBool::get_mut_slice(&mut some_bools);
    /// assert_eq!(view, [false; 10]);
    /// view[..5].copy_from_slice(&[true; 5]);
    ///
    /// std::thread::scope(|s| {
    ///     for t in &some_bools[..5] {
    ///         s.spawn(move || assert_eq!(t.load(Ordering::Relaxed), true));
    ///     }
    ///
    ///     for f in &some_bools[5..] {
    ///         s.spawn(move || assert_eq!(f.load(Ordering::Relaxed), false));
    ///     }
    /// });
    /// ```
    #[inline]
    #[unstable(feature = "atomic_from_mut", issue = "76314")]
    pub fn get_mut_slice(this: &mut [Self]) -> &mut [bool] {
        // SAFETY: the mutable reference guarantees unique ownership.
        unsafe { &mut *(this as *mut [Self] as *mut [bool]) }
    }

    /// 取得對 `&mut [bool]` 切片的原子存取。
    ///
    /// # 範例
    ///
    /// ```rust,ignore-wasm
    /// #![feature(atomic_from_mut)]
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let mut some_bools = [false; 10];
    /// let a = &*AtomicBool::from_mut_slice(&mut some_bools);
    /// std::thread::scope(|s| {
    ///     for i in 0..a.len() {
    ///         s.spawn(move || a[i].store(true, Ordering::Relaxed));
    ///     }
    /// });
    /// assert_eq!(some_bools, [true; 10]);
    /// ```
    #[inline]
    #[cfg(target_has_atomic_equal_alignment = "8")]
    #[unstable(feature = "atomic_from_mut", issue = "76314")]
    pub fn from_mut_slice(v: &mut [bool]) -> &mut [Self] {
        // SAFETY: the mutable reference guarantees unique ownership, and
        // alignment of both `bool` and `Self` is 1.
        unsafe { &mut *(v as *mut [bool] as *mut [Self]) }
    }

    /// 消耗原子型別並回傳其包含的值。
    ///
    /// 這是安全的，因為以值傳遞 `self` 保證沒有其他執行緒同時存取原子資料。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::AtomicBool;
    ///
    /// let some_bool = AtomicBool::new(true);
    /// assert_eq!(some_bool.into_inner(), true);
    /// ```
    #[inline]
    #[stable(feature = "atomic_access", since = "1.15.0")]
    #[rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0")]
    pub const fn into_inner(self) -> bool {
        self.v.into_inner() != 0
    }

    /// 從布林值載入一個值。
    ///
    /// `load` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 可用值為 [`SeqCst`][SeqCst]、[`Acquire`][Acquire] 和 [`Relaxed`][Relaxed]。
    ///
    /// # 恐慌（Panics）
    ///
    /// 若 `order` 為 [`Release`][Release] 或 [`AcqRel`][AcqRel] 則會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let some_bool = AtomicBool::new(true);
    ///
    /// assert_eq!(some_bool.load(Ordering::Relaxed), true);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    pub fn load(&self, order: Ordering) -> bool {
        // SAFETY: any data races are prevented by atomic intrinsics and the raw
        // pointer passed in is valid because we got it from a reference.
        unsafe { atomic_load(self.v.get(), order) != 0 }
    }

    /// 將一個值儲存到布林值中。
    ///
    /// `store` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 可用值為 [`SeqCst`][SeqCst]、[`Release`][Release] 和 [`Relaxed`][Relaxed]。
    ///
    /// # 恐慌（Panics）
    ///
    /// 若 `order` 為 [`Acquire`][Acquire] 或 [`AcqRel`][AcqRel] 則會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let some_bool = AtomicBool::new(true);
    ///
    /// some_bool.store(false, Ordering::Relaxed);
    /// assert_eq!(some_bool.load(Ordering::Relaxed), false);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn store(&self, val: bool, order: Ordering) {
        // SAFETY: any data races are prevented by atomic intrinsics and the raw
        // pointer passed in is valid because we got it from a reference.
        unsafe {
            atomic_store(self.v.get(), val as u8, order);
        }
    }

    /// 將一個值儲存到布林值中，並回傳先前的值。
    ///
    /// `swap` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let some_bool = AtomicBool::new(true);
    ///
    /// assert_eq!(some_bool.swap(false, Ordering::Relaxed), true);
    /// assert_eq!(some_bool.load(Ordering::Relaxed), false);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn swap(&self, val: bool, order: Ordering) -> bool {
        if EMULATE_ATOMIC_BOOL {
            if val { self.fetch_or(true, order) } else { self.fetch_and(false, order) }
        } else {
            // SAFETY: data races are prevented by atomic intrinsics.
            unsafe { atomic_swap(self.v.get(), val as u8, order) != 0 }
        }
    }

    /// 若當前值與 `current` 相同，則將一個值儲存到 [`bool`] 中。
    ///
    /// 回傳值始終是先前的值。若它等於 `current`，則值已被更新。
    ///
    /// `compare_and_swap` 也接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 請注意，即使使用 [`AcqRel`][AcqRel]，操作也可能失敗，因此只執行 `Acquire` 載入，
    /// 而不具有 `Release` 語義。使用 [`Acquire`][Acquire] 會使此操作的儲存部分（若發生）
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 遷移至 `compare_exchange` 和 `compare_exchange_weak`
    ///
    /// `compare_and_swap` 等同於使用以下記憶體排序映射的 `compare_exchange`：
    ///
    /// 原始     | 成功    | 失敗
    /// -------- | ------- | -------
    /// Relaxed  | Relaxed | Relaxed
    /// Acquire  | Acquire | Acquire
    /// Release  | Release | Relaxed
    /// AcqRel   | AcqRel  | Acquire
    /// SeqCst   | SeqCst  | SeqCst
    ///
    /// `compare_and_swap` 和 `compare_exchange` 的回傳型別也不同。你可以使用
    /// `compare_exchange(...).unwrap_or_else(|x| x)` 來恢復 `compare_and_swap` 的行為，
    /// 但在大多數情況下，更符合慣例的做法是檢查回傳值是 `Ok` 還是 `Err`，而不是根據讀取到
    /// 的值來推斷成功或失敗。
    ///
    /// 在遷移過程中，考慮是否有必要改用 `compare_exchange_weak`。
    /// `compare_exchange_weak` 允許在比較成功時也會發生虛假失敗（spurious failure），
    /// 這使編譯器在迴圈中使用比較並交換時能夠生成更好的組合語言程式碼。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let some_bool = AtomicBool::new(true);
    ///
    /// assert_eq!(some_bool.compare_and_swap(true, false, Ordering::Relaxed), true);
    /// assert_eq!(some_bool.load(Ordering::Relaxed), false);
    ///
    /// assert_eq!(some_bool.compare_and_swap(true, true, Ordering::Relaxed), false);
    /// assert_eq!(some_bool.load(Ordering::Relaxed), false);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[deprecated(
        since = "1.50.0",
        note = "Use `compare_exchange` or `compare_exchange_weak` instead"
    )]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn compare_and_swap(&self, current: bool, new: bool, order: Ordering) -> bool {
        match self.compare_exchange(current, new, order, strongest_failure_ordering(order)) {
            Ok(x) => x,
            Err(x) => x,
        }
    }

    /// 若當前值與 `current` 相同，則將一個值儲存到 [`bool`] 中。
    ///
    /// 回傳值是一個結果，指示新值是否已寫入，並包含先前的值。成功時，此值保證等於 `current`。
    ///
    /// `compare_exchange` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。
    /// `success` 描述了當與 `current` 的比較成功時所發生的讀-改-寫操作所需的排序。
    /// `failure` 描述了當比較失敗時所發生的載入操作所需的排序。將 [`Acquire`][Acquire] 用作
    /// 成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使
    /// 成功的載入為 [`Relaxed`][Relaxed]。失敗排序只能為 [`SeqCst`][SeqCst]、
    /// [`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let some_bool = AtomicBool::new(true);
    ///
    /// assert_eq!(some_bool.compare_exchange(true,
    ///                                       false,
    ///                                       Ordering::Acquire,
    ///                                       Ordering::Relaxed),
    ///            Ok(true));
    /// assert_eq!(some_bool.load(Ordering::Relaxed), false);
    ///
    /// assert_eq!(some_bool.compare_exchange(true, true,
    ///                                       Ordering::SeqCst,
    ///                                       Ordering::Acquire),
    ///            Err(false));
    /// assert_eq!(some_bool.load(Ordering::Relaxed), false);
    /// ```
    ///
    /// # 注意事項
    ///
    /// `compare_exchange` 是一個[比較並交換操作][compare-and-swap operation]，因此具有 CAS
    /// 操作的常見缺點。特別是，載入值後使用先前載入值成功執行 `compare_exchange`，*不能確保*
    /// 其他執行緒在此期間未更改該值。當 `compare_exchange` 中的 *相等* 檢查用於檢查值的
    /// *同一性* 時，這通常很重要，但相等不一定意味著同一性。在這種情況下，`compare_exchange`
    /// 可能導致 [ABA 問題][ABA problem]。
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    #[inline]
    #[stable(feature = "extended_compare_and_swap", since = "1.10.0")]
    #[doc(alias = "compare_and_swap")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn compare_exchange(
        &self,
        current: bool,
        new: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<bool, bool> {
        if EMULATE_ATOMIC_BOOL {
            // Pick the strongest ordering from success and failure.
            let order = match (success, failure) {
                (SeqCst, _) => SeqCst,
                (_, SeqCst) => SeqCst,
                (AcqRel, _) => AcqRel,
                (_, AcqRel) => {
                    panic!("there is no such thing as an acquire-release failure ordering")
                }
                (Release, Acquire) => AcqRel,
                (Acquire, _) => Acquire,
                (_, Acquire) => Acquire,
                (Release, Relaxed) => Release,
                (_, Release) => panic!("there is no such thing as a release failure ordering"),
                (Relaxed, Relaxed) => Relaxed,
            };
            let old = if current == new {
                // This is a no-op, but we still need to perform the operation
                // for memory ordering reasons.
                self.fetch_or(false, order)
            } else {
                // This sets the value to the new one and returns the old one.
                self.swap(new, order)
            };
            if old == current { Ok(old) } else { Err(old) }
        } else {
            // SAFETY: data races are prevented by atomic intrinsics.
            match unsafe {
                atomic_compare_exchange(self.v.get(), current as u8, new as u8, success, failure)
            } {
                Ok(x) => Ok(x != 0),
                Err(x) => Err(x != 0),
            }
        }
    }

    /// 若當前值與 `current` 相同，則將一個值儲存到 [`bool`] 中。
    ///
    /// 與 [`AtomicBool::compare_exchange`][AtomicBool::compare_exchange] 不同，此函式即使在比較
    /// 成功時也允許發生虛假失敗，這在某些平台上可能產生更高效的程式碼。回傳值是一個結果，
    /// 指示新值是否已寫入，並包含先前的值。
    ///
    /// `compare_exchange_weak` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。
    /// `success` 描述了當與 `current` 的比較成功時所發生的讀-改-寫操作所需的排序。
    /// `failure` 描述了當比較失敗時所發生的載入操作所需的排序。將 [`Acquire`][Acquire] 用作
    /// 成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使
    /// 成功的載入為 [`Relaxed`][Relaxed]。失敗排序只能為 [`SeqCst`][SeqCst]、
    /// [`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let val = AtomicBool::new(false);
    ///
    /// let new = true;
    /// let mut old = val.load(Ordering::Relaxed);
    /// loop {
    ///     match val.compare_exchange_weak(old, new, Ordering::SeqCst, Ordering::Relaxed) {
    ///         Ok(_) => break,
    ///         Err(x) => old = x,
    ///     }
    /// }
    /// ```
    ///
    /// # 注意事項
    ///
    /// `compare_exchange` 是一個[比較並交換操作][compare-and-swap operation]，因此具有 CAS
    /// 操作的常見缺點。特別是，載入值後使用先前載入值成功執行 `compare_exchange`，*不能確保*
    /// 其他執行緒在此期間未更改該值。當 `compare_exchange` 中的 *相等* 檢查用於檢查值的
    /// *同一性* 時，這通常很重要，但相等不一定意味著同一性。在這種情況下，`compare_exchange`
    /// 可能導致 [ABA 問題][ABA problem]。
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    #[inline]
    #[stable(feature = "extended_compare_and_swap", since = "1.10.0")]
    #[doc(alias = "compare_and_swap")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn compare_exchange_weak(
        &self,
        current: bool,
        new: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<bool, bool> {
        if EMULATE_ATOMIC_BOOL {
            return self.compare_exchange(current, new, success, failure);
        }

        // SAFETY: data races are prevented by atomic intrinsics.
        match unsafe {
            atomic_compare_exchange_weak(self.v.get(), current as u8, new as u8, success, failure)
        } {
            Ok(x) => Ok(x != 0),
            Err(x) => Err(x != 0),
        }
    }

    /// 與布林值進行邏輯「且」（AND）運算。
    ///
    /// 對當前值和參數 `val` 執行邏輯「且」操作，並將新值設置為結果。
    ///
    /// 回傳先前的值。
    ///
    /// `fetch_and` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let foo = AtomicBool::new(true);
    /// assert_eq!(foo.fetch_and(false, Ordering::SeqCst), true);
    /// assert_eq!(foo.load(Ordering::SeqCst), false);
    ///
    /// let foo = AtomicBool::new(true);
    /// assert_eq!(foo.fetch_and(true, Ordering::SeqCst), true);
    /// assert_eq!(foo.load(Ordering::SeqCst), true);
    ///
    /// let foo = AtomicBool::new(false);
    /// assert_eq!(foo.fetch_and(false, Ordering::SeqCst), false);
    /// assert_eq!(foo.load(Ordering::SeqCst), false);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_and(&self, val: bool, order: Ordering) -> bool {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_and(self.v.get(), val as u8, order) != 0 }
    }

    /// 與布林值進行邏輯「與非」（NAND）運算。
    ///
    /// 對當前值和參數 `val` 執行邏輯「與非」操作，並將新值設置為結果。
    ///
    /// 回傳先前的值。
    ///
    /// `fetch_nand` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let foo = AtomicBool::new(true);
    /// assert_eq!(foo.fetch_nand(false, Ordering::SeqCst), true);
    /// assert_eq!(foo.load(Ordering::SeqCst), true);
    ///
    /// let foo = AtomicBool::new(true);
    /// assert_eq!(foo.fetch_nand(true, Ordering::SeqCst), true);
    /// assert_eq!(foo.load(Ordering::SeqCst) as usize, 0);
    /// assert_eq!(foo.load(Ordering::SeqCst), false);
    ///
    /// let foo = AtomicBool::new(false);
    /// assert_eq!(foo.fetch_nand(false, Ordering::SeqCst), false);
    /// assert_eq!(foo.load(Ordering::SeqCst), true);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_nand(&self, val: bool, order: Ordering) -> bool {
        // We can't use atomic_nand here because it can result in a bool with
        // an invalid value. This happens because the atomic operation is done
        // with an 8-bit integer internally, which would set the upper 7 bits.
        // So we just use fetch_xor or swap instead.
        if val {
            // !(x & true) == !x
            // We must invert the bool.
            self.fetch_xor(true, order)
        } else {
            // !(x & false) == true
            // We must set the bool to true.
            self.swap(true, order)
        }
    }

    /// 與布林值進行邏輯「或」（OR）運算。
    ///
    /// 對當前值和參數 `val` 執行邏輯「或」操作，並將新值設置為結果。
    ///
    /// 回傳先前的值。
    ///
    /// `fetch_or` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let foo = AtomicBool::new(true);
    /// assert_eq!(foo.fetch_or(false, Ordering::SeqCst), true);
    /// assert_eq!(foo.load(Ordering::SeqCst), true);
    ///
    /// let foo = AtomicBool::new(false);
    /// assert_eq!(foo.fetch_or(true, Ordering::SeqCst), false);
    /// assert_eq!(foo.load(Ordering::SeqCst), true);
    ///
    /// let foo = AtomicBool::new(false);
    /// assert_eq!(foo.fetch_or(false, Ordering::SeqCst), false);
    /// assert_eq!(foo.load(Ordering::SeqCst), false);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_or(&self, val: bool, order: Ordering) -> bool {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_or(self.v.get(), val as u8, order) != 0 }
    }

    /// 與布林值進行邏輯「互斥或」（XOR）運算。
    ///
    /// 對當前值和參數 `val` 執行邏輯「互斥或」操作，並將新值設置為結果。
    ///
    /// 回傳先前的值。
    ///
    /// `fetch_xor` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let foo = AtomicBool::new(true);
    /// assert_eq!(foo.fetch_xor(false, Ordering::SeqCst), true);
    /// assert_eq!(foo.load(Ordering::SeqCst), true);
    ///
    /// let foo = AtomicBool::new(true);
    /// assert_eq!(foo.fetch_xor(true, Ordering::SeqCst), true);
    /// assert_eq!(foo.load(Ordering::SeqCst), false);
    ///
    /// let foo = AtomicBool::new(false);
    /// assert_eq!(foo.fetch_xor(false, Ordering::SeqCst), false);
    /// assert_eq!(foo.load(Ordering::SeqCst), false);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_xor(&self, val: bool, order: Ordering) -> bool {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_xor(self.v.get(), val as u8, order) != 0 }
    }

    /// 對布林值執行邏輯「非」（NOT）運算。
    ///
    /// 對當前值執行邏輯「非」操作，並將新值設置為結果。
    ///
    /// 回傳先前的值。
    ///
    /// `fetch_not` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let foo = AtomicBool::new(true);
    /// assert_eq!(foo.fetch_not(Ordering::SeqCst), true);
    /// assert_eq!(foo.load(Ordering::SeqCst), false);
    ///
    /// let foo = AtomicBool::new(false);
    /// assert_eq!(foo.fetch_not(Ordering::SeqCst), false);
    /// assert_eq!(foo.load(Ordering::SeqCst), true);
    /// ```
    #[inline]
    #[stable(feature = "atomic_bool_fetch_not", since = "1.81.0")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_not(&self, order: Ordering) -> bool {
        self.fetch_xor(true, order)
    }

    /// 回傳指向底層 [`bool`] 的可變原始指標。
    ///
    /// 對結果布林值進行非原子讀取和寫入可能會造成資料競爭。
    /// 此方法主要用於 FFI，其中函式簽章可能使用 `*mut bool` 而不是 `&AtomicBool`。
    ///
    /// 從此原子型別的共享引用回傳 `*mut` 指標是安全的，因為原子型別使用內部可變性工作。
    /// 原子型別的所有修改都透過共享引用更改值，只要使用原子操作就可以安全地這樣做。對回傳的
    /// 原始指標的任何使用都需要 `unsafe` 區塊，並且仍然必須遵守[記憶體模型][memory model]的要求。
    ///
    /// # 範例
    ///
    /// ```ignore (extern-declaration)
    /// # fn main() {
    /// use std::sync::atomic::AtomicBool;
    ///
    /// extern "C" {
    ///     fn my_atomic_op(arg: *mut bool);
    /// }
    ///
    /// let mut atomic = AtomicBool::new(true);
    /// unsafe {
    ///     my_atomic_op(atomic.as_ptr());
    /// }
    /// # }
    /// ```
    ///
    /// [memory model]: self#memory-model-for-atomic-accesses
    #[inline]
    #[stable(feature = "atomic_as_ptr", since = "1.70.0")]
    #[rustc_const_stable(feature = "atomic_as_ptr", since = "1.70.0")]
    #[rustc_never_returns_null_ptr]
    #[rustc_should_not_be_called_on_const_items]
    pub const fn as_ptr(&self) -> *mut bool {
        self.v.get().cast()
    }

    /// 取得值，並對其應用一個回傳可選新值的函式。若函式回傳 `Some(_)` 則回傳
    /// `Ok(previous_value)` 的 `Result`，否則回傳 `Err(previous_value)`。
    ///
    /// 注意：若其他執行緒在此期間更改了值，只要函式回傳 `Some(_)`，此函式可能會多次呼叫，
    /// 但函式只會被應用到儲存值一次。
    ///
    /// `fetch_update` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。第一個描述
    /// 操作最終成功時所需的排序，第二個描述載入所需的排序。這些分別對應於
    /// [`AtomicBool::compare_exchange`][AtomicBool::compare_exchange] 的成功和失敗排序。
    ///
    /// 將 [`Acquire`][Acquire] 用作成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，
    /// 使用 [`Release`][Release] 會使最終成功的載入為 [`Relaxed`][Relaxed]。（失敗的）載入排序
    /// 只能為 [`SeqCst`][SeqCst]、[`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 注意事項
    ///
    /// 此方法並非魔法；它不是由硬體提供的，也不像臨界區（critical section）或互斥鎖那樣運作。
    ///
    /// 它是建立在原子[比較並交換操作][compare-and-swap operation]之上的，因此受 CAS 操作常見
    /// 缺點的影響。特別要注意 [ABA 問題][ABA problem]。
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    ///
    /// # 範例
    ///
    /// ```rust
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let x = AtomicBool::new(false);
    /// assert_eq!(x.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |_| None), Err(false));
    /// assert_eq!(x.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(!x)), Ok(false));
    /// assert_eq!(x.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(!x)), Ok(true));
    /// assert_eq!(x.load(Ordering::SeqCst), false);
    /// ```
    #[inline]
    #[stable(feature = "atomic_fetch_update", since = "1.53.0")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_update<F>(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        mut f: F,
    ) -> Result<bool, bool>
    where
        F: FnMut(bool) -> Option<bool>,
    {
        let mut prev = self.load(fetch_order);
        while let Some(next) = f(prev) {
            match self.compare_exchange_weak(prev, next, set_order, fetch_order) {
                x @ Ok(_) => return x,
                Err(next_prev) => prev = next_prev,
            }
        }
        Err(prev)
    }

    /// 取得值，並對其應用一個回傳可選新值的函式。若函式回傳 `Some(_)` 則回傳
    /// `Ok(previous_value)` 的 `Result`，否則回傳 `Err(previous_value)`。
    ///
    /// 另請參閱：[`update`](`AtomicBool::update`)。
    ///
    /// 注意：若其他執行緒在此期間更改了值，只要函式回傳 `Some(_)`，此函式可能會多次呼叫，
    /// 但函式只會被應用到儲存值一次。
    ///
    /// `try_update` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。第一個描述
    /// 操作最終成功時所需的排序，第二個描述載入所需的排序。這些分別對應於
    /// [`AtomicBool::compare_exchange`][AtomicBool::compare_exchange] 的成功和失敗排序。
    ///
    /// 將 [`Acquire`][Acquire] 用作成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，
    /// 使用 [`Release`][Release] 會使最終成功的載入為 [`Relaxed`][Relaxed]。（失敗的）載入排序
    /// 只能為 [`SeqCst`][SeqCst]、[`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 注意事項
    ///
    /// 此方法並非魔法；它不是由硬體提供的，也不像臨界區（critical section）或互斥鎖那樣運作。
    ///
    /// 它是建立在原子[比較並交換操作][compare-and-swap operation]之上的，因此受 CAS 操作常見
    /// 缺點的影響。特別要注意 [ABA 問題][ABA problem]。
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(atomic_try_update)]
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let x = AtomicBool::new(false);
    /// assert_eq!(x.try_update(Ordering::SeqCst, Ordering::SeqCst, |_| None), Err(false));
    /// assert_eq!(x.try_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(!x)), Ok(false));
    /// assert_eq!(x.try_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(!x)), Ok(true));
    /// assert_eq!(x.load(Ordering::SeqCst), false);
    /// ```
    #[inline]
    #[unstable(feature = "atomic_try_update", issue = "135894")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn try_update(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        f: impl FnMut(bool) -> Option<bool>,
    ) -> Result<bool, bool> {
        // FIXME(atomic_try_update): this is currently an unstable alias to `fetch_update`;
        //      when stabilizing, turn `fetch_update` into a deprecated alias to `try_update`.
        self.fetch_update(set_order, fetch_order, f)
    }

    /// 取得值，並對其應用一個回傳新值的函式。新值被儲存，舊值被回傳。
    ///
    /// 另請參閱：[`try_update`](`AtomicBool::try_update`)。
    ///
    /// 注意：若其他執行緒在此期間更改了值，此函式可能會多次呼叫，但函式只會被應用到儲存值一次。
    ///
    /// `update` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。第一個描述操作
    /// 最終成功時所需的排序，第二個描述載入所需的排序。這些分別對應於
    /// [`AtomicBool::compare_exchange`][AtomicBool::compare_exchange] 的成功和失敗排序。
    ///
    /// 將 [`Acquire`][Acquire] 用作成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，
    /// 使用 [`Release`][Release] 會使最終成功的載入為 [`Relaxed`][Relaxed]。（失敗的）載入排序
    /// 只能為 [`SeqCst`][SeqCst]、[`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 `u8` 原子操作的平台上可用。
    ///
    /// # 注意事項
    ///
    /// 此方法並非魔法；它不是由硬體提供的，也不像臨界區（critical section）或互斥鎖那樣運作。
    ///
    /// 它是建立在原子[比較並交換操作][compare-and-swap operation]之上的，因此受 CAS 操作常見
    /// 缺點的影響。特別要注意 [ABA 問題][ABA problem]。
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(atomic_try_update)]
    ///
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let x = AtomicBool::new(false);
    /// assert_eq!(x.update(Ordering::SeqCst, Ordering::SeqCst, |x| !x), false);
    /// assert_eq!(x.update(Ordering::SeqCst, Ordering::SeqCst, |x| !x), true);
    /// assert_eq!(x.load(Ordering::SeqCst), false);
    /// ```
    #[inline]
    #[unstable(feature = "atomic_try_update", issue = "135894")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn update(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        mut f: impl FnMut(bool) -> bool,
    ) -> bool {
        let mut prev = self.load(fetch_order);
        loop {
            match self.compare_exchange_weak(prev, f(prev), set_order, fetch_order) {
                Ok(x) => break x,
                Err(next_prev) => prev = next_prev,
            }
        }
    }
}

#[cfg(target_has_atomic_load_store = "ptr")]
impl<T> AtomicPtr<T> {
    /// 建立一個新的 `AtomicPtr`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::AtomicPtr;
    ///
    /// let ptr = &mut 5;
    /// let atomic_ptr = AtomicPtr::new(ptr);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_atomic_new", since = "1.24.0")]
    pub const fn new(p: *mut T) -> AtomicPtr<T> {
        AtomicPtr { p: UnsafeCell::new(p) }
    }

    /// 從指標建立新的 `AtomicPtr`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{self, AtomicPtr};
    ///
    /// // Get a pointer to an allocated value
    /// let ptr: *mut *mut u8 = Box::into_raw(Box::new(std::ptr::null_mut()));
    ///
    /// assert!(ptr.cast::<AtomicPtr<u8>>().is_aligned());
    ///
    /// {
    ///     // Create an atomic view of the allocated value
    ///     let atomic = unsafe { AtomicPtr::from_ptr(ptr) };
    ///
    ///     // Use `atomic` for atomic operations, possibly share it with other threads
    ///     atomic.store(std::ptr::NonNull::dangling().as_ptr(), atomic::Ordering::Relaxed);
    /// }
    ///
    /// // It's ok to non-atomically access the value behind `ptr`,
    /// // since the reference to the atomic ended its lifetime in the block above
    /// assert!(!unsafe { *ptr }.is_null());
    ///
    /// // Deallocate the value
    /// unsafe { drop(Box::from_raw(ptr)) }
    /// ```
    ///
    /// # 安全性
    ///
    /// * `ptr` 必須對齊到 `align_of::<AtomicPtr<T>>()`（請注意，在某些平台上這可能大於
    ///   `align_of::<*mut T>()`）。
    /// * `ptr` 在整個生命週期 `'a` 內必須對讀取和寫入都是[有效的][valid]。
    /// * 你必須遵守[原子存取的記憶體模型][Memory model for atomic accesses]。特別地，在未同步的
    ///   情況下，不允許混用衝突的原子與非原子存取，或不同大小的原子存取。
    ///
    /// [valid]: crate::ptr#safety
    /// [Memory model for atomic accesses]: self#memory-model-for-atomic-accesses
    #[inline]
    #[stable(feature = "atomic_from_ptr", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_atomic_from_ptr", since = "1.84.0")]
    pub const unsafe fn from_ptr<'a>(ptr: *mut *mut T) -> &'a AtomicPtr<T> {
        // SAFETY: guaranteed by the caller
        unsafe { &*ptr.cast() }
    }

    /// 建立一個以空指標初始化的新 `AtomicPtr`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(atomic_ptr_null)]
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let atomic_ptr = AtomicPtr::<()>::null();
    /// assert!(atomic_ptr.load(Ordering::Relaxed).is_null());
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "atomic_ptr_null", issue = "150733")]
    pub const fn null() -> AtomicPtr<T> {
        AtomicPtr::new(crate::ptr::null_mut())
    }

    /// 回傳對底層指標的可變引用。
    ///
    /// 這是安全的，因為可變引用保證沒有其他執行緒同時存取原子資料。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let mut data = 10;
    /// let mut atomic_ptr = AtomicPtr::new(&mut data);
    /// let mut other_data = 5;
    /// *atomic_ptr.get_mut() = &mut other_data;
    /// assert_eq!(unsafe { *atomic_ptr.load(Ordering::SeqCst) }, 5);
    /// ```
    #[inline]
    #[stable(feature = "atomic_access", since = "1.15.0")]
    pub fn get_mut(&mut self) -> &mut *mut T {
        self.p.get_mut()
    }

    /// 取得對指標的原子存取。
    ///
    /// **注意：** 此函式僅在 `AtomicPtr<T>` 與 `*const T` 對齊相同的目標平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(atomic_from_mut)]
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let mut data = 123;
    /// let mut some_ptr = &mut data as *mut i32;
    /// let a = AtomicPtr::from_mut(&mut some_ptr);
    /// let mut other_data = 456;
    /// a.store(&mut other_data, Ordering::Relaxed);
    /// assert_eq!(unsafe { *some_ptr }, 456);
    /// ```
    #[inline]
    #[cfg(target_has_atomic_equal_alignment = "ptr")]
    #[unstable(feature = "atomic_from_mut", issue = "76314")]
    pub fn from_mut(v: &mut *mut T) -> &mut Self {
        let [] = [(); align_of::<AtomicPtr<()>>() - align_of::<*mut ()>()];
        // SAFETY:
        //  - the mutable reference guarantees unique ownership.
        //  - the alignment of `*mut T` and `Self` is the same on all platforms
        //    supported by rust, as verified above.
        unsafe { &mut *(v as *mut *mut T as *mut Self) }
    }

    /// 取得對 `&mut [AtomicPtr]` 切片的非原子存取。
    ///
    /// 這是安全的，因為可變引用保證沒有其他執行緒同時存取原子資料。
    ///
    /// # 範例
    ///
    /// ```ignore-wasm
    /// #![feature(atomic_from_mut)]
    /// use std::ptr::null_mut;
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let mut some_ptrs = [const { AtomicPtr::new(null_mut::<String>()) }; 10];
    ///
    /// let view: &mut [*mut String] = AtomicPtr::get_mut_slice(&mut some_ptrs);
    /// assert_eq!(view, [null_mut::<String>(); 10]);
    /// view
    ///     .iter_mut()
    ///     .enumerate()
    ///     .for_each(|(i, ptr)| *ptr = Box::into_raw(Box::new(format!("iteration#{i}"))));
    ///
    /// std::thread::scope(|s| {
    ///     for ptr in &some_ptrs {
    ///         s.spawn(move || {
    ///             let ptr = ptr.load(Ordering::Relaxed);
    ///             assert!(!ptr.is_null());
    ///
    ///             let name = unsafe { Box::from_raw(ptr) };
    ///             println!("Hello, {name}!");
    ///         });
    ///     }
    /// });
    /// ```
    #[inline]
    #[unstable(feature = "atomic_from_mut", issue = "76314")]
    pub fn get_mut_slice(this: &mut [Self]) -> &mut [*mut T] {
        // SAFETY: the mutable reference guarantees unique ownership.
        unsafe { &mut *(this as *mut [Self] as *mut [*mut T]) }
    }

    /// 取得對指標切片的原子存取。
    ///
    /// **注意：** 此函式僅在 `AtomicPtr<T>` 與 `*const T` 對齊相同的目標平台上可用。
    ///
    /// # 範例
    ///
    /// ```ignore-wasm
    /// #![feature(atomic_from_mut)]
    /// use std::ptr::null_mut;
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let mut some_ptrs = [null_mut::<String>(); 10];
    /// let a = &*AtomicPtr::from_mut_slice(&mut some_ptrs);
    /// std::thread::scope(|s| {
    ///     for i in 0..a.len() {
    ///         s.spawn(move || {
    ///             let name = Box::new(format!("thread{i}"));
    ///             a[i].store(Box::into_raw(name), Ordering::Relaxed);
    ///         });
    ///     }
    /// });
    /// for p in some_ptrs {
    ///     assert!(!p.is_null());
    ///     let name = unsafe { Box::from_raw(p) };
    ///     println!("Hello, {name}!");
    /// }
    /// ```
    #[inline]
    #[cfg(target_has_atomic_equal_alignment = "ptr")]
    #[unstable(feature = "atomic_from_mut", issue = "76314")]
    pub fn from_mut_slice(v: &mut [*mut T]) -> &mut [Self] {
        // SAFETY:
        //  - the mutable reference guarantees unique ownership.
        //  - the alignment of `*mut T` and `Self` is the same on all platforms
        //    supported by rust, as verified above.
        unsafe { &mut *(v as *mut [*mut T] as *mut [Self]) }
    }

    /// 消耗原子型別並回傳其包含的值。
    ///
    /// 這是安全的，因為以值傳遞 `self` 保證沒有其他執行緒同時存取原子資料。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::AtomicPtr;
    ///
    /// let mut data = 5;
    /// let atomic_ptr = AtomicPtr::new(&mut data);
    /// assert_eq!(unsafe { *atomic_ptr.into_inner() }, 5);
    /// ```
    #[inline]
    #[stable(feature = "atomic_access", since = "1.15.0")]
    #[rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0")]
    pub const fn into_inner(self) -> *mut T {
        self.p.into_inner()
    }

    /// 從指標載入一個值。
    ///
    /// `load` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 可用值為 [`SeqCst`][SeqCst]、[`Acquire`][Acquire] 和 [`Relaxed`][Relaxed]。
    ///
    /// # 恐慌（Panics）
    ///
    /// 若 `order` 為 [`Release`][Release] 或 [`AcqRel`][AcqRel] 則會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let ptr = &mut 5;
    /// let some_ptr = AtomicPtr::new(ptr);
    ///
    /// let value = some_ptr.load(Ordering::Relaxed);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    pub fn load(&self, order: Ordering) -> *mut T {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_load(self.p.get(), order) }
    }

    /// 將一個值儲存到指標中。
    ///
    /// `store` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 可用值為 [`SeqCst`][SeqCst]、[`Release`][Release] 和 [`Relaxed`][Relaxed]。
    ///
    /// # 恐慌（Panics）
    ///
    /// 若 `order` 為 [`Acquire`][Acquire] 或 [`AcqRel`][AcqRel] 則會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let ptr = &mut 5;
    /// let some_ptr = AtomicPtr::new(ptr);
    ///
    /// let other_ptr = &mut 10;
    ///
    /// some_ptr.store(other_ptr, Ordering::Relaxed);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn store(&self, ptr: *mut T, order: Ordering) {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe {
            atomic_store(self.p.get(), ptr, order);
        }
    }

    /// 將一個值儲存到指標中，並回傳先前的值。
    ///
    /// `swap` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援指標原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let ptr = &mut 5;
    /// let some_ptr = AtomicPtr::new(ptr);
    ///
    /// let other_ptr = &mut 10;
    ///
    /// let value = some_ptr.swap(other_ptr, Ordering::Relaxed);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg(target_has_atomic = "ptr")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn swap(&self, ptr: *mut T, order: Ordering) -> *mut T {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_swap(self.p.get(), ptr, order) }
    }

    /// 若當前值與 `current` 相同，則將一個值儲存到指標中。
    ///
    /// 回傳值始終是先前的值。若它等於 `current`，則值已被更新。
    ///
    /// `compare_and_swap` 也接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 請注意，即使使用 [`AcqRel`][AcqRel]，操作也可能失敗，因此只執行 `Acquire` 載入，
    /// 而不具有 `Release` 語義。使用 [`Acquire`][Acquire] 會使此操作的儲存部分（若發生）
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援指標原子操作的平台上可用。
    ///
    /// # 遷移至 `compare_exchange` 和 `compare_exchange_weak`
    ///
    /// `compare_and_swap` 等同於使用以下記憶體排序映射的 `compare_exchange`：
    ///
    /// 原始     | 成功    | 失敗
    /// -------- | ------- | -------
    /// Relaxed  | Relaxed | Relaxed
    /// Acquire  | Acquire | Acquire
    /// Release  | Release | Relaxed
    /// AcqRel   | AcqRel  | Acquire
    /// SeqCst   | SeqCst  | SeqCst
    ///
    /// `compare_and_swap` 和 `compare_exchange` 的回傳型別也不同。你可以使用
    /// `compare_exchange(...).unwrap_or_else(|x| x)` 來恢復 `compare_and_swap` 的行為，
    /// 但在大多數情況下，更符合慣例的做法是檢查回傳值是 `Ok` 還是 `Err`，而不是根據讀取到
    /// 的值來推斷成功或失敗。
    ///
    /// 在遷移過程中，考慮是否有必要改用 `compare_exchange_weak`。
    /// `compare_exchange_weak` 允許在比較成功時也會發生虛假失敗（spurious failure），
    /// 這使編譯器在迴圈中使用比較並交換時能夠生成更好的組合語言程式碼。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let ptr = &mut 5;
    /// let some_ptr = AtomicPtr::new(ptr);
    ///
    /// let other_ptr = &mut 10;
    ///
    /// let value = some_ptr.compare_and_swap(ptr, other_ptr, Ordering::Relaxed);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[deprecated(
        since = "1.50.0",
        note = "Use `compare_exchange` or `compare_exchange_weak` instead"
    )]
    #[cfg(target_has_atomic = "ptr")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn compare_and_swap(&self, current: *mut T, new: *mut T, order: Ordering) -> *mut T {
        match self.compare_exchange(current, new, order, strongest_failure_ordering(order)) {
            Ok(x) => x,
            Err(x) => x,
        }
    }

    /// 若當前值與 `current` 相同，則將一個值儲存到指標中。
    ///
    /// 回傳值是一個結果，指示新值是否已寫入，並包含先前的值。成功時，此值保證等於 `current`。
    ///
    /// `compare_exchange` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。
    /// `success` 描述了當與 `current` 的比較成功時所發生的讀-改-寫操作所需的排序。
    /// `failure` 描述了當比較失敗時所發生的載入操作所需的排序。將 [`Acquire`][Acquire] 用作
    /// 成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使
    /// 成功的載入為 [`Relaxed`][Relaxed]。失敗排序只能為 [`SeqCst`][SeqCst]、
    /// [`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援指標原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let ptr = &mut 5;
    /// let some_ptr = AtomicPtr::new(ptr);
    ///
    /// let other_ptr = &mut 10;
    ///
    /// let value = some_ptr.compare_exchange(ptr, other_ptr,
    ///                                       Ordering::SeqCst, Ordering::Relaxed);
    /// ```
    ///
    /// # 注意事項
    ///
    /// `compare_exchange` 是一個[比較並交換操作][compare-and-swap operation]，因此具有 CAS
    /// 操作的常見缺點。特別是，載入值後使用先前載入值成功執行 `compare_exchange`，*不能確保*
    /// 其他執行緒在此期間未更改該值。當 `compare_exchange` 中的 *相等* 檢查用於檢查值的
    /// *同一性* 時，這通常很重要，但相等不一定意味著同一性。對於指標來說，這是一個特別常見
    /// 的情況，因為持有相同位址的指標並不意味著該位址存在相同的物件！在這種情況下，
    /// `compare_exchange` 可能導致 [ABA 問題][ABA problem]。
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    #[inline]
    #[stable(feature = "extended_compare_and_swap", since = "1.10.0")]
    #[cfg(target_has_atomic = "ptr")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn compare_exchange(
        &self,
        current: *mut T,
        new: *mut T,
        success: Ordering,
        failure: Ordering,
    ) -> Result<*mut T, *mut T> {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_compare_exchange(self.p.get(), current, new, success, failure) }
    }

    /// 若當前值與 `current` 相同，則將一個值儲存到指標中。
    ///
    /// 與 [`AtomicPtr::compare_exchange`][AtomicPtr::compare_exchange] 不同，此函式即使在比較
    /// 成功時也允許發生虛假失敗，這在某些平台上可能產生更高效的程式碼。回傳值是一個結果，
    /// 指示新值是否已寫入，並包含先前的值。
    ///
    /// `compare_exchange_weak` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。
    /// `success` 描述了當與 `current` 的比較成功時所發生的讀-改-寫操作所需的排序。
    /// `failure` 描述了當比較失敗時所發生的載入操作所需的排序。將 [`Acquire`][Acquire] 用作
    /// 成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使
    /// 成功的載入為 [`Relaxed`][Relaxed]。失敗排序只能為 [`SeqCst`][SeqCst]、
    /// [`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援指標原子操作的平台上可用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let some_ptr = AtomicPtr::new(&mut 5);
    ///
    /// let new = &mut 10;
    /// let mut old = some_ptr.load(Ordering::Relaxed);
    /// loop {
    ///     match some_ptr.compare_exchange_weak(old, new, Ordering::SeqCst, Ordering::Relaxed) {
    ///         Ok(_) => break,
    ///         Err(x) => old = x,
    ///     }
    /// }
    /// ```
    ///
    /// # 注意事項
    ///
    /// `compare_exchange` 是一個[比較並交換操作][compare-and-swap operation]，因此具有 CAS
    /// 操作的常見缺點。特別是，載入值後使用先前載入值成功執行 `compare_exchange`，*不能確保*
    /// 其他執行緒在此期間未更改該值。當 `compare_exchange` 中的 *相等* 檢查用於檢查值的
    /// *同一性* 時，這通常很重要，但相等不一定意味著同一性。對於指標來說，這是一個特別常見
    /// 的情況，因為持有相同位址的指標並不意味著該位址存在相同的物件！在這種情況下，
    /// `compare_exchange` 可能導致 [ABA 問題][ABA problem]。
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    #[inline]
    #[stable(feature = "extended_compare_and_swap", since = "1.10.0")]
    #[cfg(target_has_atomic = "ptr")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn compare_exchange_weak(
        &self,
        current: *mut T,
        new: *mut T,
        success: Ordering,
        failure: Ordering,
    ) -> Result<*mut T, *mut T> {
        // SAFETY: This intrinsic is unsafe because it operates on a raw pointer
        // but we know for sure that the pointer is valid (we just got it from
        // an `UnsafeCell` that we have by reference) and the atomic operation
        // itself allows us to safely mutate the `UnsafeCell` contents.
        unsafe { atomic_compare_exchange_weak(self.p.get(), current, new, success, failure) }
    }

    /// 取得值，並對其應用一個回傳可選新值的函式。若函式回傳 `Some(_)` 則回傳
    /// `Ok(previous_value)` 的 `Result`，否則回傳 `Err(previous_value)`。
    ///
    /// 注意：若其他執行緒在此期間更改了值，只要函式回傳 `Some(_)`，此函式可能會多次呼叫，
    /// 但函式只會被應用到儲存值一次。
    ///
    /// `fetch_update` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。第一個描述
    /// 操作最終成功時所需的排序，第二個描述載入所需的排序。這些分別對應於
    /// [`AtomicPtr::compare_exchange`][AtomicPtr::compare_exchange] 的成功和失敗排序。
    ///
    /// 將 [`Acquire`][Acquire] 用作成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，
    /// 使用 [`Release`][Release] 會使最終成功的載入為 [`Relaxed`][Relaxed]。（失敗的）載入排序
    /// 只能為 [`SeqCst`][SeqCst]、[`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援指標原子操作的平台上可用。
    ///
    /// # 注意事項
    ///
    /// 此方法並非魔法；它不是由硬體提供的，也不像臨界區（critical section）或互斥鎖那樣運作。
    ///
    /// 它是建立在原子[比較並交換操作][compare-and-swap operation]之上的，因此受 CAS 操作常見
    /// 缺點的影響。特別要注意 [ABA 問題][ABA problem]，這對指標來說是個特別常見的陷阱！
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    ///
    /// # 範例
    ///
    /// ```rust
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let ptr: *mut _ = &mut 5;
    /// let some_ptr = AtomicPtr::new(ptr);
    ///
    /// let new: *mut _ = &mut 10;
    /// assert_eq!(some_ptr.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |_| None), Err(ptr));
    /// let result = some_ptr.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |x| {
    ///     if x == ptr {
    ///         Some(new)
    ///     } else {
    ///         None
    ///     }
    /// });
    /// assert_eq!(result, Ok(ptr));
    /// assert_eq!(some_ptr.load(Ordering::SeqCst), new);
    /// ```
    #[inline]
    #[stable(feature = "atomic_fetch_update", since = "1.53.0")]
    #[cfg(target_has_atomic = "ptr")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_update<F>(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        mut f: F,
    ) -> Result<*mut T, *mut T>
    where
        F: FnMut(*mut T) -> Option<*mut T>,
    {
        let mut prev = self.load(fetch_order);
        while let Some(next) = f(prev) {
            match self.compare_exchange_weak(prev, next, set_order, fetch_order) {
                x @ Ok(_) => return x,
                Err(next_prev) => prev = next_prev,
            }
        }
        Err(prev)
    }
    /// 取得值，並對其應用一個回傳可選新值的函式。若函式回傳 `Some(_)` 則回傳
    /// `Ok(previous_value)` 的 `Result`，否則回傳 `Err(previous_value)`。
    ///
    /// 另請參閱：[`update`](`AtomicPtr::update`)。
    ///
    /// 注意：若其他執行緒在此期間更改了值，只要函式回傳 `Some(_)`，此函式可能會多次呼叫，
    /// 但函式只會被應用到儲存值一次。
    ///
    /// `try_update` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。第一個描述
    /// 操作最終成功時所需的排序，第二個描述載入所需的排序。這些分別對應於
    /// [`AtomicPtr::compare_exchange`][AtomicPtr::compare_exchange] 的成功和失敗排序。
    ///
    /// 將 [`Acquire`][Acquire] 用作成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，
    /// 使用 [`Release`][Release] 會使最終成功的載入為 [`Relaxed`][Relaxed]。（失敗的）載入排序
    /// 只能為 [`SeqCst`][SeqCst]、[`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援指標原子操作的平台上可用。
    ///
    /// # 注意事項
    ///
    /// 此方法並非魔法；它不是由硬體提供的，也不像臨界區（critical section）或互斥鎖那樣運作。
    ///
    /// 它是建立在原子[比較並交換操作][compare-and-swap operation]之上的，因此受 CAS 操作常見
    /// 缺點的影響。特別要注意 [ABA 問題][ABA problem]，這對指標來說是個特別常見的陷阱！
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(atomic_try_update)]
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let ptr: *mut _ = &mut 5;
    /// let some_ptr = AtomicPtr::new(ptr);
    ///
    /// let new: *mut _ = &mut 10;
    /// assert_eq!(some_ptr.try_update(Ordering::SeqCst, Ordering::SeqCst, |_| None), Err(ptr));
    /// let result = some_ptr.try_update(Ordering::SeqCst, Ordering::SeqCst, |x| {
    ///     if x == ptr {
    ///         Some(new)
    ///     } else {
    ///         None
    ///     }
    /// });
    /// assert_eq!(result, Ok(ptr));
    /// assert_eq!(some_ptr.load(Ordering::SeqCst), new);
    /// ```
    #[inline]
    #[unstable(feature = "atomic_try_update", issue = "135894")]
    #[cfg(target_has_atomic = "ptr")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn try_update(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        f: impl FnMut(*mut T) -> Option<*mut T>,
    ) -> Result<*mut T, *mut T> {
        // FIXME(atomic_try_update): this is currently an unstable alias to `fetch_update`;
        //      when stabilizing, turn `fetch_update` into a deprecated alias to `try_update`.
        self.fetch_update(set_order, fetch_order, f)
    }

    /// 取得值，並對其應用一個回傳新值的函式。新值被儲存，舊值被回傳。
    ///
    /// 另請參閱：[`try_update`](`AtomicPtr::try_update`)。
    ///
    /// 注意：若其他執行緒在此期間更改了值，此函式可能會多次呼叫，但函式只會被應用到儲存值一次。
    ///
    /// `update` 接受兩個 [`Ordering`][Ordering] 參數來描述此操作的記憶體排序。第一個描述操作
    /// 最終成功時所需的排序，第二個描述載入所需的排序。這些分別對應於
    /// [`AtomicPtr::compare_exchange`][AtomicPtr::compare_exchange] 的成功和失敗排序。
    ///
    /// 將 [`Acquire`][Acquire] 用作成功排序會使此操作的儲存部分為 [`Relaxed`][Relaxed]，
    /// 使用 [`Release`][Release] 會使最終成功的載入為 [`Relaxed`][Relaxed]。（失敗的）載入排序
    /// 只能為 [`SeqCst`][SeqCst]、[`Acquire`][Acquire] 或 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援指標原子操作的平台上可用。
    ///
    /// # 注意事項
    ///
    /// 此方法並非魔法；它不是由硬體提供的，也不像臨界區（critical section）或互斥鎖那樣運作。
    ///
    /// 它是建立在原子[比較並交換操作][compare-and-swap operation]之上的，因此受 CAS 操作常見
    /// 缺點的影響。特別要注意 [ABA 問題][ABA problem]，這對指標來說是個特別常見的陷阱！
    ///
    /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
    /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(atomic_try_update)]
    ///
    /// use std::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let ptr: *mut _ = &mut 5;
    /// let some_ptr = AtomicPtr::new(ptr);
    ///
    /// let new: *mut _ = &mut 10;
    /// let result = some_ptr.update(Ordering::SeqCst, Ordering::SeqCst, |_| new);
    /// assert_eq!(result, ptr);
    /// assert_eq!(some_ptr.load(Ordering::SeqCst), new);
    /// ```
    #[inline]
    #[unstable(feature = "atomic_try_update", issue = "135894")]
    #[cfg(target_has_atomic = "8")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn update(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        mut f: impl FnMut(*mut T) -> *mut T,
    ) -> *mut T {
        let mut prev = self.load(fetch_order);
        loop {
            match self.compare_exchange_weak(prev, f(prev), set_order, fetch_order) {
                Ok(x) => break x,
                Err(next_prev) => prev = next_prev,
            }
        }
    }

    /// 透過加上 `val`（以 `T` 為單位）偏移指標的位址，並回傳先前的指標。
    ///
    /// 這等同於使用 [`wrapping_add`][wrapping_add] 以原子方式執行 `ptr = ptr.wrapping_add(val);`
    /// 的等效操作。
    ///
    /// 此方法以 `T` 為單位操作，這意味著它不能用於將指標偏移不是 `size_of::<T>()` 倍數的量。
    /// 這有時可能不方便，例如當你想要使用刻意未對齊的指標時。在這種情況下，你可以改用
    /// [`fetch_byte_add`](Self::fetch_byte_add) 方法。
    ///
    /// `fetch_ptr_add` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 [`AtomicPtr`][AtomicPtr] 原子操作的平台上可用。
    ///
    /// [`wrapping_add`]: pointer::wrapping_add
    ///
    /// # 範例
    ///
    /// ```
    /// use core::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let atom = AtomicPtr::<i64>::new(core::ptr::null_mut());
    /// assert_eq!(atom.fetch_ptr_add(1, Ordering::Relaxed).addr(), 0);
    /// // Note: units of `size_of::<i64>()`.
    /// assert_eq!(atom.load(Ordering::Relaxed).addr(), 8);
    /// ```
    #[inline]
    #[cfg(target_has_atomic = "ptr")]
    #[stable(feature = "strict_provenance_atomic_ptr", since = "1.91.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_ptr_add(&self, val: usize, order: Ordering) -> *mut T {
        self.fetch_byte_add(val.wrapping_mul(size_of::<T>()), order)
    }

    /// 透過減去 `val`（以 `T` 為單位）偏移指標的位址，並回傳先前的指標。
    ///
    /// 這等同於使用 [`wrapping_sub`][wrapping_sub] 以原子方式執行 `ptr = ptr.wrapping_sub(val);`
    /// 的等效操作。
    ///
    /// 此方法以 `T` 為單位操作，這意味著它不能用於將指標偏移不是 `size_of::<T>()` 倍數的量。
    /// 這有時可能不方便，例如當你想要使用刻意未對齊的指標時。在這種情況下，你可以改用
    /// [`fetch_byte_sub`](Self::fetch_byte_sub) 方法。
    ///
    /// `fetch_ptr_sub` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 [`AtomicPtr`][AtomicPtr] 原子操作的平台上可用。
    ///
    /// [`wrapping_sub`]: pointer::wrapping_sub
    ///
    /// # 範例
    ///
    /// ```
    /// use core::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let array = [1i32, 2i32];
    /// let atom = AtomicPtr::new(array.as_ptr().wrapping_add(1) as *mut _);
    ///
    /// assert!(core::ptr::eq(
    ///     atom.fetch_ptr_sub(1, Ordering::Relaxed),
    ///     &array[1],
    /// ));
    /// assert!(core::ptr::eq(atom.load(Ordering::Relaxed), &array[0]));
    /// ```
    #[inline]
    #[cfg(target_has_atomic = "ptr")]
    #[stable(feature = "strict_provenance_atomic_ptr", since = "1.91.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_ptr_sub(&self, val: usize, order: Ordering) -> *mut T {
        self.fetch_byte_sub(val.wrapping_mul(size_of::<T>()), order)
    }

    /// 透過加上 `val` *位元組* 偏移指標的位址，並回傳先前的指標。
    ///
    /// 這等同於使用 [`wrapping_byte_add`][wrapping_byte_add] 以原子方式執行
    /// `ptr = ptr.wrapping_byte_add(val)`。
    ///
    /// `fetch_byte_add` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 [`AtomicPtr`][AtomicPtr] 原子操作的平台上可用。
    ///
    /// [`wrapping_byte_add`]: pointer::wrapping_byte_add
    ///
    /// # 範例
    ///
    /// ```
    /// use core::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let atom = AtomicPtr::<i64>::new(core::ptr::null_mut());
    /// assert_eq!(atom.fetch_byte_add(1, Ordering::Relaxed).addr(), 0);
    /// // Note: in units of bytes, not `size_of::<i64>()`.
    /// assert_eq!(atom.load(Ordering::Relaxed).addr(), 1);
    /// ```
    #[inline]
    #[cfg(target_has_atomic = "ptr")]
    #[stable(feature = "strict_provenance_atomic_ptr", since = "1.91.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_byte_add(&self, val: usize, order: Ordering) -> *mut T {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_add(self.p.get(), val, order).cast() }
    }

    /// 透過減去 `val` *位元組* 偏移指標的位址，並回傳先前的指標。
    ///
    /// 這等同於使用 [`wrapping_byte_sub`][wrapping_byte_sub] 以原子方式執行
    /// `ptr = ptr.wrapping_byte_sub(val)`。
    ///
    /// `fetch_byte_sub` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 [`AtomicPtr`][AtomicPtr] 原子操作的平台上可用。
    ///
    /// [`wrapping_byte_sub`]: pointer::wrapping_byte_sub
    ///
    /// # 範例
    ///
    /// ```
    /// use core::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let mut arr = [0i64, 1];
    /// let atom = AtomicPtr::<i64>::new(&raw mut arr[1]);
    /// assert_eq!(atom.fetch_byte_sub(8, Ordering::Relaxed).addr(), (&raw const arr[1]).addr());
    /// assert_eq!(atom.load(Ordering::Relaxed).addr(), (&raw const arr[0]).addr());
    /// ```
    #[inline]
    #[cfg(target_has_atomic = "ptr")]
    #[stable(feature = "strict_provenance_atomic_ptr", since = "1.91.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_byte_sub(&self, val: usize, order: Ordering) -> *mut T {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_sub(self.p.get(), val, order).cast() }
    }

    /// 對當前指標的位址和參數 `val` 執行位元「或」（OR）操作，並儲存一個具有當前指標
    /// 來源（provenance）和結果位址的指標。
    ///
    /// 這等同於使用 [`map_addr`][map_addr] 以原子方式執行 `ptr = ptr.map_addr(|a| a | val)`。
    /// 這可用於帶標籤指標方案，以原子方式設置標籤位元。
    ///
    /// **注意事項**：此操作回傳先前的值。要計算儲存的值而不失去來源，你可以使用
    /// [`map_addr`][map_addr]。例如：`a.fetch_or(val).map_addr(|a| a | val)`。
    ///
    /// `fetch_or` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 [`AtomicPtr`][AtomicPtr] 原子操作的平台上可用。
    ///
    /// 此 API 及其所聲稱的語義是嚴格來源（Strict Provenance）實驗的一部分，詳情請參閱
    /// [`ptr` 的模組文件][crate::ptr]。
    ///
    /// [`map_addr`]: pointer::map_addr
    ///
    /// # 範例
    ///
    /// ```
    /// use core::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let pointer = &mut 3i64 as *mut i64;
    ///
    /// let atom = AtomicPtr::<i64>::new(pointer);
    /// // Tag the bottom bit of the pointer.
    /// assert_eq!(atom.fetch_or(1, Ordering::Relaxed).addr() & 1, 0);
    /// // Extract and untag.
    /// let tagged = atom.load(Ordering::Relaxed);
    /// assert_eq!(tagged.addr() & 1, 1);
    /// assert_eq!(tagged.map_addr(|p| p & !1), pointer);
    /// ```
    #[inline]
    #[cfg(target_has_atomic = "ptr")]
    #[stable(feature = "strict_provenance_atomic_ptr", since = "1.91.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_or(&self, val: usize, order: Ordering) -> *mut T {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_or(self.p.get(), val, order).cast() }
    }

    /// 對當前指標的位址和參數 `val` 執行位元「且」（AND）操作，並儲存一個具有當前指標
    /// 來源（provenance）和結果位址的指標。
    ///
    /// 這等同於使用 [`map_addr`][map_addr] 以原子方式執行 `ptr = ptr.map_addr(|a| a & val)`。
    /// 這可用於帶標籤指標方案，以原子方式清除標籤位元。
    ///
    /// **注意事項**：此操作回傳先前的值。要計算儲存的值而不失去來源，你可以使用
    /// [`map_addr`][map_addr]。例如：`a.fetch_and(val).map_addr(|a| a & val)`。
    ///
    /// `fetch_and` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 [`AtomicPtr`][AtomicPtr] 原子操作的平台上可用。
    ///
    /// 此 API 及其所聲稱的語義是嚴格來源（Strict Provenance）實驗的一部分，詳情請參閱
    /// [`ptr` 的模組文件][crate::ptr]。
    ///
    /// [`map_addr`]: pointer::map_addr
    ///
    /// # 範例
    ///
    /// ```
    /// use core::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let pointer = &mut 3i64 as *mut i64;
    /// // A tagged pointer
    /// let atom = AtomicPtr::<i64>::new(pointer.map_addr(|a| a | 1));
    /// assert_eq!(atom.fetch_or(1, Ordering::Relaxed).addr() & 1, 1);
    /// // Untag, and extract the previously tagged pointer.
    /// let untagged = atom.fetch_and(!1, Ordering::Relaxed)
    ///     .map_addr(|a| a & !1);
    /// assert_eq!(untagged, pointer);
    /// ```
    #[inline]
    #[cfg(target_has_atomic = "ptr")]
    #[stable(feature = "strict_provenance_atomic_ptr", since = "1.91.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_and(&self, val: usize, order: Ordering) -> *mut T {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_and(self.p.get(), val, order).cast() }
    }

    /// 對當前指標的位址和參數 `val` 執行位元「互斥或」（XOR）操作，並儲存一個具有當前指標
    /// 來源（provenance）和結果位址的指標。
    ///
    /// 這等同於使用 [`map_addr`][map_addr] 以原子方式執行 `ptr = ptr.map_addr(|a| a ^ val)`。
    /// 這可用於帶標籤指標方案，以原子方式切換標籤位元。
    ///
    /// **注意事項**：此操作回傳先前的值。要計算儲存的值而不失去來源，你可以使用
    /// [`map_addr`][map_addr]。例如：`a.fetch_xor(val).map_addr(|a| a ^ val)`。
    ///
    /// `fetch_xor` 接受一個 [`Ordering`][Ordering] 參數，用於描述此操作的記憶體排序。
    /// 所有排序模式都是可能的。請注意，使用 [`Acquire`][Acquire] 會使此操作的儲存部分
    /// 為 [`Relaxed`][Relaxed]，使用 [`Release`][Release] 會使載入部分為 [`Relaxed`][Relaxed]。
    ///
    /// **注意：** 此方法僅在支援 [`AtomicPtr`][AtomicPtr] 原子操作的平台上可用。
    ///
    /// 此 API 及其所聲稱的語義是嚴格來源（Strict Provenance）實驗的一部分，詳情請參閱
    /// [`ptr` 的模組文件][crate::ptr]。
    ///
    /// [`map_addr`]: pointer::map_addr
    ///
    /// # 範例
    ///
    /// ```
    /// use core::sync::atomic::{AtomicPtr, Ordering};
    ///
    /// let pointer = &mut 3i64 as *mut i64;
    /// let atom = AtomicPtr::<i64>::new(pointer);
    ///
    /// // Toggle a tag bit on the pointer.
    /// atom.fetch_xor(1, Ordering::Relaxed);
    /// assert_eq!(atom.load(Ordering::Relaxed).addr() & 1, 1);
    /// ```
    #[inline]
    #[cfg(target_has_atomic = "ptr")]
    #[stable(feature = "strict_provenance_atomic_ptr", since = "1.91.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[rustc_should_not_be_called_on_const_items]
    pub fn fetch_xor(&self, val: usize, order: Ordering) -> *mut T {
        // SAFETY: data races are prevented by atomic intrinsics.
        unsafe { atomic_xor(self.p.get(), val, order).cast() }
    }

    /// 回傳指向底層指標的可變原始指標。
    ///
    /// 對結果指標進行非原子讀取和寫入可能會造成資料競爭。
    /// 此方法主要用於 FFI，其中函式簽章可能使用 `*mut *mut T` 而不是 `&AtomicPtr<T>`。
    ///
    /// 從此原子型別的共享引用回傳 `*mut` 指標是安全的，因為原子型別使用內部可變性工作。
    /// 原子型別的所有修改都透過共享引用更改值，只要使用原子操作就可以安全地這樣做。對回傳的
    /// 原始指標的任何使用都需要 `unsafe` 區塊，並且仍然必須遵守[記憶體模型][memory model]的要求。
    ///
    /// # 範例
    ///
    /// ```ignore (extern-declaration)
    /// use std::sync::atomic::AtomicPtr;
    ///
    /// extern "C" {
    ///     fn my_atomic_op(arg: *mut *mut u32);
    /// }
    ///
    /// let mut value = 17;
    /// let atomic = AtomicPtr::new(&mut value);
    ///
    /// // SAFETY: Safe as long as `my_atomic_op` is atomic.
    /// unsafe {
    ///     my_atomic_op(atomic.as_ptr());
    /// }
    /// ```
    ///
    /// [memory model]: self#memory-model-for-atomic-accesses
    #[inline]
    #[stable(feature = "atomic_as_ptr", since = "1.70.0")]
    #[rustc_const_stable(feature = "atomic_as_ptr", since = "1.70.0")]
    #[rustc_never_returns_null_ptr]
    pub const fn as_ptr(&self) -> *mut *mut T {
        self.p.get()
    }
}

#[cfg(target_has_atomic_load_store = "8")]
#[stable(feature = "atomic_bool_from", since = "1.24.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl const From<bool> for AtomicBool {
    /// 將 `bool` 轉換為 `AtomicBool`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::sync::atomic::AtomicBool;
    /// let atomic_bool = AtomicBool::from(true);
    /// assert_eq!(format!("{atomic_bool:?}"), "true")
    /// ```
    #[inline]
    fn from(b: bool) -> Self {
        Self::new(b)
    }
}

#[cfg(target_has_atomic_load_store = "ptr")]
#[stable(feature = "atomic_from", since = "1.23.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T> const From<*mut T> for AtomicPtr<T> {
    /// 將 `*mut T` 轉換為 `AtomicPtr<T>`。
    #[inline]
    fn from(p: *mut T) -> Self {
        Self::new(p)
    }
}

#[allow(unused_macros)] // This macro ends up being unused on some architectures.
macro_rules! if_8_bit {
    (u8, $( yes = [$($yes:tt)*], )? $( no = [$($no:tt)*], )? ) => { concat!("", $($($yes)*)?) };
    (i8, $( yes = [$($yes:tt)*], )? $( no = [$($no:tt)*], )? ) => { concat!("", $($($yes)*)?) };
    ($_:ident, $( yes = [$($yes:tt)*], )? $( no = [$($no:tt)*], )? ) => { concat!("", $($($no)*)?) };
}

#[cfg(target_has_atomic_load_store)]
macro_rules! atomic_int {
    ($cfg_cas:meta,
     $cfg_align:meta,
     $stable:meta,
     $stable_cxchg:meta,
     $stable_debug:meta,
     $stable_access:meta,
     $stable_from:meta,
     $stable_nand:meta,
     $const_stable_new:meta,
     $const_stable_into_inner:meta,
     $diagnostic_item:meta,
     $s_int_type:literal,
     $extra_feature:expr,
     $min_fn:ident, $max_fn:ident,
     $align:expr,
     $int_type:ident $atomic_type:ident) => {
        /// 可在執行緒間安全共享的整數型別。
        ///
        /// 此型別與底層整數型別 [`
        #[doc = $s_int_type]
        /// `] 具有相同的
        #[doc = if_8_bit!(
            $int_type,
            yes = ["大小、對齊和位元有效性"],
            no = ["大小和位元有效性"],
        )]
        /// 。
        #[doc = if_8_bit! {
            $int_type,
            no = [
                "然而，此型別的對齊始終等於其大小，即使在 [`", $s_int_type, "`] 的對齊小於其大小的目標平台上也是如此。"
            ],
        }]
        ///
        /// 關於原子型別與非原子型別的差異，以及此型別可攜性的更多資訊，請參閱
        /// [模組層級文件][module-level documentation]。
        ///
        /// **注意：** 此型別僅在支援 [`
        #[doc = $s_int_type]
        /// `] 原子載入和儲存的平台上可用。
        ///
        /// [module-level documentation]: crate::sync::atomic
        #[$stable]
        #[$diagnostic_item]
        #[repr(C, align($align))]
        pub struct $atomic_type {
            v: UnsafeCell<$int_type>,
        }

        #[$stable]
        impl Default for $atomic_type {
            #[inline]
            fn default() -> Self {
                Self::new(Default::default())
            }
        }

        #[$stable_from]
        #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
        impl const From<$int_type> for $atomic_type {
            #[doc = concat!("Converts an `", stringify!($int_type), "` into an `", stringify!($atomic_type), "`.")]
            #[inline]
            fn from(v: $int_type) -> Self { Self::new(v) }
        }

        #[$stable_debug]
        impl fmt::Debug for $atomic_type {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Debug::fmt(&self.load(Ordering::Relaxed), f)
            }
        }

        // Send is implicitly implemented.
        #[$stable]
        unsafe impl Sync for $atomic_type {}

        impl $atomic_type {
            /// 建立一個新的原子整數。
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::", stringify!($atomic_type), ";")]
            ///
            #[doc = concat!("let atomic_forty_two = ", stringify!($atomic_type), "::new(42);")]
            /// ```
            #[inline]
            #[$stable]
            #[$const_stable_new]
            #[must_use]
            pub const fn new(v: $int_type) -> Self {
                Self {v: UnsafeCell::new(v)}
            }

            /// 從指標建立對原子整數的新引用。
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{self, ", stringify!($atomic_type), "};")]
            ///
            /// // Get a pointer to an allocated value
            #[doc = concat!("let ptr: *mut ", stringify!($int_type), " = Box::into_raw(Box::new(0));")]
            ///
            #[doc = concat!("assert!(ptr.cast::<", stringify!($atomic_type), ">().is_aligned());")]
            ///
            /// {
            ///     // Create an atomic view of the allocated value
            // SAFETY: this is a doc comment, tidy, it can't hurt you (also guaranteed by the construction of `ptr` and the assert above)
            #[doc = concat!("    let atomic = unsafe {", stringify!($atomic_type), "::from_ptr(ptr) };")]
            ///
            ///     // Use `atomic` for atomic operations, possibly share it with other threads
            ///     atomic.store(1, atomic::Ordering::Relaxed);
            /// }
            ///
            /// // It's ok to non-atomically access the value behind `ptr`,
            /// // since the reference to the atomic ended its lifetime in the block above
            /// assert_eq!(unsafe { *ptr }, 1);
            ///
            /// // Deallocate the value
            /// unsafe { drop(Box::from_raw(ptr)) }
            /// ```
            ///
            /// # 安全性
            ///
            /// * `ptr` 必須對齊到
            #[doc = concat!("  `align_of::<", stringify!($atomic_type), ">()`")]
            #[doc = if_8_bit!{
                $int_type,
                yes = [
                    "  （請注意，這始終為真，因為 `align_of::<",
                    stringify!($atomic_type), ">() == 1`）。"
                ],
                no = [
                    "  （請注意，在某些平台上這可能大於 `align_of::<",
                    stringify!($int_type), ">()`）。"
                ],
            }]
            /// * `ptr` 在整個生命週期 `'a` 內必須對讀取和寫入都是[有效的][valid]。
            /// * 你必須遵守[原子存取的記憶體模型][Memory model for atomic accesses]。特別地，
            ///   在未同步的情況下，不允許混用衝突的原子與非原子存取，或不同大小的原子存取。
            ///
            /// [valid]: crate::ptr#safety
            /// [Memory model for atomic accesses]: self#memory-model-for-atomic-accesses
            #[inline]
            #[stable(feature = "atomic_from_ptr", since = "1.75.0")]
            #[rustc_const_stable(feature = "const_atomic_from_ptr", since = "1.84.0")]
            pub const unsafe fn from_ptr<'a>(ptr: *mut $int_type) -> &'a $atomic_type {
                // SAFETY: guaranteed by the caller
                unsafe { &*ptr.cast() }
            }


            /// 回傳對底層整數的可變引用。
            ///
            /// 這是安全的，因為可變引用保證沒有其他執行緒同時存取原子資料。
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let mut some_var = ", stringify!($atomic_type), "::new(10);")]
            /// assert_eq!(*some_var.get_mut(), 10);
            /// *some_var.get_mut() = 5;
            /// assert_eq!(some_var.load(Ordering::SeqCst), 5);
            /// ```
            #[inline]
            #[$stable_access]
            pub fn get_mut(&mut self) -> &mut $int_type {
                self.v.get_mut()
            }

            #[doc = concat!("取得對 `&mut ", stringify!($int_type), "` 的原子存取。")]
            ///
            #[doc = if_8_bit! {
                $int_type,
                no = [
                    "**注意：** 此函式僅在 `",
                    stringify!($atomic_type), "` 與 `", stringify!($int_type), "` 對齊相同的目標平台上可用。"
                ],
            }]
            ///
            /// # 範例
            ///
            /// ```
            /// #![feature(atomic_from_mut)]
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            /// let mut some_int = 123;
            #[doc = concat!("let a = ", stringify!($atomic_type), "::from_mut(&mut some_int);")]
            /// a.store(100, Ordering::Relaxed);
            /// assert_eq!(some_int, 100);
            /// ```
            ///
            #[inline]
            #[$cfg_align]
            #[unstable(feature = "atomic_from_mut", issue = "76314")]
            pub fn from_mut(v: &mut $int_type) -> &mut Self {
                let [] = [(); align_of::<Self>() - align_of::<$int_type>()];
                // SAFETY:
                //  - the mutable reference guarantees unique ownership.
                //  - the alignment of `$int_type` and `Self` is the
                //    same, as promised by $cfg_align and verified above.
                unsafe { &mut *(v as *mut $int_type as *mut Self) }
            }

            #[doc = concat!("取得對 `&mut [", stringify!($atomic_type), "]` 切片的非原子存取")]
            ///
            /// 這是安全的，因為可變引用保證沒有其他執行緒正在同時存取原子資料。
            ///
            /// # 範例
            ///
            /// ```ignore-wasm
            /// #![feature(atomic_from_mut)]
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let mut some_ints = [const { ", stringify!($atomic_type), "::new(0) }; 10];")]
            ///
            #[doc = concat!("let view: &mut [", stringify!($int_type), "] = ", stringify!($atomic_type), "::get_mut_slice(&mut some_ints);")]
            /// assert_eq!(view, [0; 10]);
            /// view
            ///     .iter_mut()
            ///     .enumerate()
            ///     .for_each(|(idx, int)| *int = idx as _);
            ///
            /// std::thread::scope(|s| {
            ///     some_ints
            ///         .iter()
            ///         .enumerate()
            ///         .for_each(|(idx, int)| {
            ///             s.spawn(move || assert_eq!(int.load(Ordering::Relaxed), idx as _));
            ///         })
            /// });
            /// ```
            #[inline]
            #[unstable(feature = "atomic_from_mut", issue = "76314")]
            pub fn get_mut_slice(this: &mut [Self]) -> &mut [$int_type] {
                // SAFETY: the mutable reference guarantees unique ownership.
                unsafe { &mut *(this as *mut [Self] as *mut [$int_type]) }
            }

            #[doc = concat!("取得對 `&mut [", stringify!($int_type), "]` 切片的原子存取。")]
            ///
            #[doc = if_8_bit! {
                $int_type,
                no = [
                    "**注意：** 此函式僅在 `",
                    stringify!($atomic_type), "` 與 `", stringify!($int_type), "` 對齊相同的目標平台上可用。"
                ],
            }]
            ///
            /// # 範例
            ///
            /// ```ignore-wasm
            /// #![feature(atomic_from_mut)]
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            /// let mut some_ints = [0; 10];
            #[doc = concat!("let a = &*", stringify!($atomic_type), "::from_mut_slice(&mut some_ints);")]
            /// std::thread::scope(|s| {
            ///     for i in 0..a.len() {
            ///         s.spawn(move || a[i].store(i as _, Ordering::Relaxed));
            ///     }
            /// });
            /// for (i, n) in some_ints.into_iter().enumerate() {
            ///     assert_eq!(i, n as usize);
            /// }
            /// ```
            #[inline]
            #[$cfg_align]
            #[unstable(feature = "atomic_from_mut", issue = "76314")]
            pub fn from_mut_slice(v: &mut [$int_type]) -> &mut [Self] {
                let [] = [(); align_of::<Self>() - align_of::<$int_type>()];
                // SAFETY:
                //  - the mutable reference guarantees unique ownership.
                //  - the alignment of `$int_type` and `Self` is the
                //    same, as promised by $cfg_align and verified above.
                unsafe { &mut *(v as *mut [$int_type] as *mut [Self]) }
            }

            /// 消耗原子值並回傳其中包含的值。
            ///
            /// 這是安全的，因為以值傳遞 `self` 保證沒有其他執行緒正在同時存取原子資料。
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::", stringify!($atomic_type), ";")]
            ///
            #[doc = concat!("let some_var = ", stringify!($atomic_type), "::new(5);")]
            /// assert_eq!(some_var.into_inner(), 5);
            /// ```
            #[inline]
            #[$stable_access]
            #[$const_stable_into_inner]
            pub const fn into_inner(self) -> $int_type {
                self.v.into_inner()
            }

            /// 從原子整數載入一個值。
            ///
            /// `load` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 可能的值為 [`SeqCst`]、[`Acquire`] 和 [`Relaxed`]。
            ///
            /// # 恐慌（Panics）
            ///
            /// 如果 `order` 是 [`Release`] 或 [`AcqRel`] 則 panic。
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let some_var = ", stringify!($atomic_type), "::new(5);")]
            ///
            /// assert_eq!(some_var.load(Ordering::Relaxed), 5);
            /// ```
            #[inline]
            #[$stable]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            pub fn load(&self, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_load(self.v.get(), order) }
            }

            /// 將一個值儲存到原子整數中。
            ///
            /// `store` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 可能的值為 [`SeqCst`]、[`Release`] 和 [`Relaxed`]。
            ///
            /// # 恐慌（Panics）
            ///
            /// 如果 `order` 是 [`Acquire`] 或 [`AcqRel`] 則 panic。
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let some_var = ", stringify!($atomic_type), "::new(5);")]
            ///
            /// some_var.store(10, Ordering::Relaxed);
            /// assert_eq!(some_var.load(Ordering::Relaxed), 10);
            /// ```
            #[inline]
            #[$stable]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn store(&self, val: $int_type, order: Ordering) {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_store(self.v.get(), val, order); }
            }

            /// 將一個值儲存到原子整數中，並回傳先前的值。
            ///
            /// `swap` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let some_var = ", stringify!($atomic_type), "::new(5);")]
            ///
            /// assert_eq!(some_var.swap(10, Ordering::Relaxed), 5);
            /// ```
            #[inline]
            #[$stable]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn swap(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_swap(self.v.get(), val, order) }
            }

            /// 若原子整數的當前值與 `current` 值相同，則將一個值儲存到原子整數中。
            ///
            /// 回傳值始終是先前的值。如果它等於 `current`，則表示值已被更新。
            ///
            /// `compare_and_swap` 也接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 注意，即使使用 [`AcqRel`]，操作也可能失敗，因此只執行 `Acquire` 載入，而沒有
            /// `Release` 語義。使用 [`Acquire`] 會在儲存部分發生時使其為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 遷移至 `compare_exchange` 和 `compare_exchange_weak`
            ///
            /// `compare_and_swap` 等效於 `compare_exchange`，以下是記憶體排序的對應關係：
            ///
            /// 原始       | 成功    | 失敗
            /// -------- | ------- | -------
            /// Relaxed  | Relaxed | Relaxed
            /// Acquire  | Acquire | Acquire
            /// Release  | Release | Relaxed
            /// AcqRel   | AcqRel  | Acquire
            /// SeqCst   | SeqCst  | SeqCst
            ///
            /// `compare_and_swap` 和 `compare_exchange` 的回傳型別也不同。你可以使用
            /// `compare_exchange(...).unwrap_or_else(|x| x)` 來恢復 `compare_and_swap` 的行為，
            /// 但在大多數情況下，更慣用的做法是檢查回傳值是 `Ok` 還是 `Err`，
            /// 而不是根據讀取到的值來推斷成功或失敗。
            ///
            /// 遷移期間，考慮是否改用 `compare_exchange_weak` 更合適。
            /// `compare_exchange_weak` 允許在比較成功時也虛假地失敗，
            /// 這讓編譯器在比較與交換用於迴圈時能產生更好的組合語言程式碼。
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let some_var = ", stringify!($atomic_type), "::new(5);")]
            ///
            /// assert_eq!(some_var.compare_and_swap(5, 10, Ordering::Relaxed), 5);
            /// assert_eq!(some_var.load(Ordering::Relaxed), 10);
            ///
            /// assert_eq!(some_var.compare_and_swap(6, 12, Ordering::Relaxed), 10);
            /// assert_eq!(some_var.load(Ordering::Relaxed), 10);
            /// ```
            #[inline]
            #[$stable]
            #[deprecated(
                since = "1.50.0",
                note = "Use `compare_exchange` or `compare_exchange_weak` instead")
            ]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn compare_and_swap(&self,
                                    current: $int_type,
                                    new: $int_type,
                                    order: Ordering) -> $int_type {
                match self.compare_exchange(current,
                                            new,
                                            order,
                                            strongest_failure_ordering(order)) {
                    Ok(x) => x,
                    Err(x) => x,
                }
            }

            /// 若原子整數的當前值與 `current` 值相同，則將一個值儲存到原子整數中。
            ///
            /// 回傳值是一個結果，指示新值是否已被寫入，並包含先前的值。
            /// 成功時，此值保證等於 `current`。
            ///
            /// `compare_exchange` 接受兩個 [`排序`][`Ordering`] 參數來描述此操作的記憶體排序。
            /// `success` 描述當與 `current` 的比較成功時所發生的讀取-修改-寫入操作所需的排序。
            /// `failure` 描述當比較失敗時所發生的載入操作所需的排序。使用 [`Acquire`] 作為成功排序
            /// 會使此操作的儲存部分為 [`Relaxed`]，使用 [`Release`] 會使成功的載入為 [`Relaxed`]。
            /// 失敗排序只能是 [`SeqCst`]、[`Acquire`] 或 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let some_var = ", stringify!($atomic_type), "::new(5);")]
            ///
            /// assert_eq!(some_var.compare_exchange(5, 10,
            ///                                      Ordering::Acquire,
            ///                                      Ordering::Relaxed),
            ///            Ok(5));
            /// assert_eq!(some_var.load(Ordering::Relaxed), 10);
            ///
            /// assert_eq!(some_var.compare_exchange(6, 12,
            ///                                      Ordering::SeqCst,
            ///                                      Ordering::Acquire),
            ///            Err(10));
            /// assert_eq!(some_var.load(Ordering::Relaxed), 10);
            /// ```
            ///
            /// # 注意事項
            ///
            /// `compare_exchange` 是一個[比較並交換操作][compare-and-swap operation]，因此表現出 CAS 操作的
            /// 一般缺點。特別是，載入值後以先前載入的值成功執行 `compare_exchange`，*並不能確保*其他執行緒
            /// 在此期間沒有更改該值！當 `compare_exchange` 中的*相等性*檢查被用於檢查值的*身份*時，這通常
            /// 很重要，但相等性不一定意味著身份。這對於指標來說是特別常見的情況，因為持有相同位址的指標
            /// 並不意味著該位址存在相同的物件！在這種情況下，`compare_exchange` 可能導致 [ABA 問題][ABA problem]。
            ///
            /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
            /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
            #[inline]
            #[$stable_cxchg]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn compare_exchange(&self,
                                    current: $int_type,
                                    new: $int_type,
                                    success: Ordering,
                                    failure: Ordering) -> Result<$int_type, $int_type> {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_compare_exchange(self.v.get(), current, new, success, failure) }
            }

            /// 若原子整數的當前值與 `current` 值相同，則將一個值儲存到原子整數中。
            ///
            #[doc = concat!("與 [`", stringify!($atomic_type), "::compare_exchange`] 不同，")]
            /// 此函式允許在比較成功時也虛假地失敗，
            /// 這在某些平台上可能產生更高效的程式碼。回傳值是一個結果，
            /// 指示新值是否已被寫入，並包含先前的值。
            ///
            /// `compare_exchange_weak` 接受兩個 [`排序`][`Ordering`] 參數來描述此操作的記憶體排序。
            /// `success` 描述當與 `current` 的比較成功時所發生的讀取-修改-寫入操作所需的排序。
            /// `failure` 描述當比較失敗時所發生的載入操作所需的排序。使用 [`Acquire`] 作為成功排序
            /// 會使此操作的儲存部分為 [`Relaxed`]，使用 [`Release`] 會使成功的載入為 [`Relaxed`]。
            /// 失敗排序只能是 [`SeqCst`]、[`Acquire`] 或 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let val = ", stringify!($atomic_type), "::new(4);")]
            ///
            /// let mut old = val.load(Ordering::Relaxed);
            /// loop {
            ///     let new = old * 2;
            ///     match val.compare_exchange_weak(old, new, Ordering::SeqCst, Ordering::Relaxed) {
            ///         Ok(_) => break,
            ///         Err(x) => old = x,
            ///     }
            /// }
            /// ```
            ///
            /// # 注意事項
            ///
            /// `compare_exchange` 是一個[比較並交換操作][compare-and-swap operation]，因此表現出 CAS 操作的
            /// 一般缺點。特別是，載入值後以先前載入的值成功執行 `compare_exchange`，*並不能確保*其他執行緒
            /// 在此期間沒有更改該值。當 `compare_exchange` 中的*相等性*檢查被用於檢查值的*身份*時，這通常
            /// 很重要，但相等性不一定意味著身份。這對於指標來說是特別常見的情況，因為持有相同位址的指標
            /// 並不意味著該位址存在相同的物件！在這種情況下，`compare_exchange` 可能導致 [ABA 問題][ABA problem]。
            ///
            /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
            /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
            #[inline]
            #[$stable_cxchg]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn compare_exchange_weak(&self,
                                         current: $int_type,
                                         new: $int_type,
                                         success: Ordering,
                                         failure: Ordering) -> Result<$int_type, $int_type> {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe {
                    atomic_compare_exchange_weak(self.v.get(), current, new, success, failure)
                }
            }

            /// 對當前值進行加法，並回傳先前的值。
            ///
            /// 此操作在溢出時回繞。
            ///
            /// `fetch_add` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(0);")]
            /// assert_eq!(foo.fetch_add(10, Ordering::SeqCst), 0);
            /// assert_eq!(foo.load(Ordering::SeqCst), 10);
            /// ```
            #[inline]
            #[$stable]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_add(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_add(self.v.get(), val, order) }
            }

            /// 對當前值進行減法，並回傳先前的值。
            ///
            /// 此操作在溢出時回繞。
            ///
            /// `fetch_sub` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(20);")]
            /// assert_eq!(foo.fetch_sub(10, Ordering::SeqCst), 20);
            /// assert_eq!(foo.load(Ordering::SeqCst), 10);
            /// ```
            #[inline]
            #[$stable]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_sub(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_sub(self.v.get(), val, order) }
            }

            /// 對當前值進行位元「與」運算。
            ///
            /// 對當前值和參數 `val` 執行位元「與」操作，並將新值設為結果。
            ///
            /// 回傳先前的值。
            ///
            /// `fetch_and` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(0b101101);")]
            /// assert_eq!(foo.fetch_and(0b110011, Ordering::SeqCst), 0b101101);
            /// assert_eq!(foo.load(Ordering::SeqCst), 0b100001);
            /// ```
            #[inline]
            #[$stable]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_and(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_and(self.v.get(), val, order) }
            }

            /// 對當前值進行位元「與非」運算。
            ///
            /// 對當前值和參數 `val` 執行位元「與非」操作，並將新值設為結果。
            ///
            /// 回傳先前的值。
            ///
            /// `fetch_nand` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(0x13);")]
            /// assert_eq!(foo.fetch_nand(0x31, Ordering::SeqCst), 0x13);
            /// assert_eq!(foo.load(Ordering::SeqCst), !(0x13 & 0x31));
            /// ```
            #[inline]
            #[$stable_nand]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_nand(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_nand(self.v.get(), val, order) }
            }

            /// 對當前值進行位元「或」運算。
            ///
            /// 對當前值和參數 `val` 執行位元「或」操作，並將新值設為結果。
            ///
            /// 回傳先前的值。
            ///
            /// `fetch_or` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(0b101101);")]
            /// assert_eq!(foo.fetch_or(0b110011, Ordering::SeqCst), 0b101101);
            /// assert_eq!(foo.load(Ordering::SeqCst), 0b111111);
            /// ```
            #[inline]
            #[$stable]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_or(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_or(self.v.get(), val, order) }
            }

            /// 對當前值進行位元「互斥或」運算。
            ///
            /// 對當前值和參數 `val` 執行位元「互斥或」操作，並將新值設為結果。
            ///
            /// 回傳先前的值。
            ///
            /// `fetch_xor` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(0b101101);")]
            /// assert_eq!(foo.fetch_xor(0b110011, Ordering::SeqCst), 0b101101);
            /// assert_eq!(foo.load(Ordering::SeqCst), 0b011110);
            /// ```
            #[inline]
            #[$stable]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_xor(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { atomic_xor(self.v.get(), val, order) }
            }

            /// 取得值，並對其應用一個函式，該函式回傳可選的新值。
            /// 如果函式回傳 `Some(_)` 則回傳 `Ok(previous_value)`，否則回傳 `Err(previous_value)`。
            ///
            /// 注意：如果在此期間其他執行緒更改了值，且函式回傳 `Some(_)`，
            /// 此方法可能多次呼叫函式，但函式只會對已儲存的值應用一次。
            ///
            /// `fetch_update` 接受兩個 [`排序`][`Ordering`] 參數來描述此操作的記憶體排序。
            /// 第一個描述操作最終成功時所需的排序，第二個描述載入所需的排序。
            /// 這些分別對應於
            #[doc = concat!("[`", stringify!($atomic_type), "::compare_exchange`]")]
            /// 的成功和失敗排序。
            ///
            /// 使用 [`Acquire`] 作為成功排序會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使最終成功的載入為 [`Relaxed`]。
            /// 失敗的載入排序只能是 [`SeqCst`]、[`Acquire`] 或 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 注意事項
            ///
            /// 此方法並非魔法；它不由硬體提供，且不像臨界區段或互斥鎖那樣運作。
            ///
            /// 它建立在原子[比較並交換操作][compare-and-swap operation]之上，因此受到 CAS 操作的
            /// 一般缺點的影響。特別是，如果此原子整數是索引，或者更一般地說，如果僅知道原子的
            /// *位元值*本身不足以確保任何必要的前提條件，請注意 [ABA 問題][ABA problem]。
            ///
            /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
            /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
            ///
            /// # 範例
            ///
            /// ```rust
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let x = ", stringify!($atomic_type), "::new(7);")]
            /// assert_eq!(x.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |_| None), Err(7));
            /// assert_eq!(x.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(x + 1)), Ok(7));
            /// assert_eq!(x.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(x + 1)), Ok(8));
            /// assert_eq!(x.load(Ordering::SeqCst), 9);
            /// ```
            #[inline]
            #[stable(feature = "no_more_cas", since = "1.45.0")]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_update<F>(&self,
                                   set_order: Ordering,
                                   fetch_order: Ordering,
                                   mut f: F) -> Result<$int_type, $int_type>
            where F: FnMut($int_type) -> Option<$int_type> {
                let mut prev = self.load(fetch_order);
                while let Some(next) = f(prev) {
                    match self.compare_exchange_weak(prev, next, set_order, fetch_order) {
                        x @ Ok(_) => return x,
                        Err(next_prev) => prev = next_prev
                    }
                }
                Err(prev)
            }

            /// 取得值，並對其應用一個函式，該函式回傳可選的新值。
            /// 如果函式回傳 `Some(_)` 則回傳 `Ok(previous_value)`，否則回傳 `Err(previous_value)`。
            ///
            #[doc = concat!("另請參閱：[`update`](`", stringify!($atomic_type), "::update`)。")]
            ///
            /// 注意：如果在此期間其他執行緒更改了值，且函式回傳 `Some(_)`，
            /// 此方法可能多次呼叫函式，但函式只會對已儲存的值應用一次。
            ///
            /// `try_update` 接受兩個 [`排序`][`Ordering`] 參數來描述此操作的記憶體排序。
            /// 第一個描述操作最終成功時所需的排序，第二個描述載入所需的排序。
            /// 這些分別對應於
            #[doc = concat!("[`", stringify!($atomic_type), "::compare_exchange`]")]
            /// 的成功和失敗排序。
            ///
            /// 使用 [`Acquire`] 作為成功排序會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使最終成功的載入為 [`Relaxed`]。
            /// 失敗的載入排序只能是 [`SeqCst`]、[`Acquire`] 或 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 注意事項
            ///
            /// 此方法並非魔法；它不由硬體提供，且不像臨界區段或互斥鎖那樣運作。
            ///
            /// 它建立在原子[比較並交換操作][compare-and-swap operation]之上，因此受到 CAS 操作的
            /// 一般缺點的影響。特別是，如果此原子整數是索引，或者更一般地說，如果僅知道原子的
            /// *位元值*本身不足以確保任何必要的前提條件，請注意 [ABA 問題][ABA problem]。
            ///
            /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
            /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
            ///
            /// # 範例
            ///
            /// ```rust
            /// #![feature(atomic_try_update)]
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let x = ", stringify!($atomic_type), "::new(7);")]
            /// assert_eq!(x.try_update(Ordering::SeqCst, Ordering::SeqCst, |_| None), Err(7));
            /// assert_eq!(x.try_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(x + 1)), Ok(7));
            /// assert_eq!(x.try_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(x + 1)), Ok(8));
            /// assert_eq!(x.load(Ordering::SeqCst), 9);
            /// ```
            #[inline]
            #[unstable(feature = "atomic_try_update", issue = "135894")]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn try_update(
                &self,
                set_order: Ordering,
                fetch_order: Ordering,
                f: impl FnMut($int_type) -> Option<$int_type>,
            ) -> Result<$int_type, $int_type> {
                // FIXME(atomic_try_update): this is currently an unstable alias to `fetch_update`;
                //      when stabilizing, turn `fetch_update` into a deprecated alias to `try_update`.
                self.fetch_update(set_order, fetch_order, f)
            }

            /// 取得值，對其應用一個回傳新值的函式。
            /// 新值被儲存，舊值被回傳。
            ///
            #[doc = concat!("另請參閱：[`try_update`](`", stringify!($atomic_type), "::try_update`)。")]
            ///
            /// 注意：如果在此期間其他執行緒更改了值，此方法可能多次呼叫函式，
            /// 但函式只會對已儲存的值應用一次。
            ///
            /// `update` 接受兩個 [`排序`][`Ordering`] 參數來描述此操作的記憶體排序。
            /// 第一個描述操作最終成功時所需的排序，第二個描述載入所需的排序。
            /// 這些分別對應於
            #[doc = concat!("[`", stringify!($atomic_type), "::compare_exchange`]")]
            /// 的成功和失敗排序。
            ///
            /// 使用 [`Acquire`] 作為成功排序會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使最終成功的載入為 [`Relaxed`]。
            /// 失敗的載入排序只能是 [`SeqCst`]、[`Acquire`] 或 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 注意事項
            ///
            /// [CAS operation]: https://en.wikipedia.org/wiki/Compare-and-swap
            /// 此方法並非魔法；它不由硬體提供，且不像臨界區段或互斥鎖那樣運作。
            ///
            /// 它建立在原子[比較並交換操作][compare-and-swap operation]之上，因此受到 CAS 操作的
            /// 一般缺點的影響。特別是，如果此原子整數是索引，或者更一般地說，如果僅知道原子的
            /// *位元值*本身不足以確保任何必要的前提條件，請注意 [ABA 問題][ABA problem]。
            ///
            /// [ABA Problem]: https://en.wikipedia.org/wiki/ABA_problem
            /// [compare-and-swap operation]: https://en.wikipedia.org/wiki/Compare-and-swap
            ///
            /// # 範例
            ///
            /// ```rust
            /// #![feature(atomic_try_update)]
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let x = ", stringify!($atomic_type), "::new(7);")]
            /// assert_eq!(x.update(Ordering::SeqCst, Ordering::SeqCst, |x| x + 1), 7);
            /// assert_eq!(x.update(Ordering::SeqCst, Ordering::SeqCst, |x| x + 1), 8);
            /// assert_eq!(x.load(Ordering::SeqCst), 9);
            /// ```
            #[inline]
            #[unstable(feature = "atomic_try_update", issue = "135894")]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn update(
                &self,
                set_order: Ordering,
                fetch_order: Ordering,
                mut f: impl FnMut($int_type) -> $int_type,
            ) -> $int_type {
                let mut prev = self.load(fetch_order);
                loop {
                    match self.compare_exchange_weak(prev, f(prev), set_order, fetch_order) {
                        Ok(x) => break x,
                        Err(next_prev) => prev = next_prev,
                    }
                }
            }

            /// 取當前值的最大值。
            ///
            /// 找出當前值和參數 `val` 的最大值，並將新值設為結果。
            ///
            /// 回傳先前的值。
            ///
            /// `fetch_max` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(23);")]
            /// assert_eq!(foo.fetch_max(42, Ordering::SeqCst), 23);
            /// assert_eq!(foo.load(Ordering::SeqCst), 42);
            /// ```
            ///
            /// 如果你想在一個步驟中取得最大值，可以使用以下方法：
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(23);")]
            /// let bar = 42;
            /// let max_foo = foo.fetch_max(bar, Ordering::SeqCst).max(bar);
            /// assert!(max_foo == 42);
            /// ```
            #[inline]
            #[stable(feature = "atomic_min_max", since = "1.45.0")]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_max(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { $max_fn(self.v.get(), val, order) }
            }

            /// 取當前值的最小值。
            ///
            /// 找出當前值和參數 `val` 的最小值，並將新值設為結果。
            ///
            /// 回傳先前的值。
            ///
            /// `fetch_min` 接受一個 [`排序`][`Ordering`] 參數，用於描述此操作的記憶體排序。
            /// 所有排序模式均可使用。注意，使用 [`Acquire`] 會使此操作的儲存部分為 [`Relaxed`]，
            /// 使用 [`Release`] 會使載入部分為 [`Relaxed`]。
            ///
            /// **注意**：此方法僅在支援對
            #[doc = concat!("[`", $s_int_type, "`] 進行原子操作的平台上可用。")]
            ///
            /// # 範例
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(23);")]
            /// assert_eq!(foo.fetch_min(42, Ordering::Relaxed), 23);
            /// assert_eq!(foo.load(Ordering::Relaxed), 23);
            /// assert_eq!(foo.fetch_min(22, Ordering::Relaxed), 23);
            /// assert_eq!(foo.load(Ordering::Relaxed), 22);
            /// ```
            ///
            /// 如果你想在一個步驟中取得最小值，可以使用以下方法：
            ///
            /// ```
            #[doc = concat!($extra_feature, "use std::sync::atomic::{", stringify!($atomic_type), ", Ordering};")]
            ///
            #[doc = concat!("let foo = ", stringify!($atomic_type), "::new(23);")]
            /// let bar = 12;
            /// let min_foo = foo.fetch_min(bar, Ordering::SeqCst).min(bar);
            /// assert_eq!(min_foo, 12);
            /// ```
            #[inline]
            #[stable(feature = "atomic_min_max", since = "1.45.0")]
            #[$cfg_cas]
            #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
            #[rustc_should_not_be_called_on_const_items]
            pub fn fetch_min(&self, val: $int_type, order: Ordering) -> $int_type {
                // SAFETY: data races are prevented by atomic intrinsics.
                unsafe { $min_fn(self.v.get(), val, order) }
            }

            /// 回傳指向底層整數的可變指標。
            ///
            /// 對結果整數進行非原子讀寫可能導致資料競爭。
            /// 此方法主要用於 FFI，其中函式簽名可能使用
            #[doc = concat!("`*mut ", stringify!($int_type), "` 而非 `&", stringify!($atomic_type), "`。")]
            ///
            /// 從此原子的共享引用回傳 `*mut` 指標是安全的，因為原子型別使用內部可變性。
            /// 對原子的所有修改都透過共享引用更改值，只要使用原子操作就可以安全地執行。
            /// 使用回傳的原始指標需要 `unsafe` 區塊，且仍須遵守[記憶體模型][memory model]的要求。
            ///
            /// # 範例
            ///
            /// ```ignore (extern-declaration)
            /// # fn main() {
            #[doc = concat!($extra_feature, "use std::sync::atomic::", stringify!($atomic_type), ";")]
            ///
            /// extern "C" {
            #[doc = concat!("    fn my_atomic_op(arg: *mut ", stringify!($int_type), ");")]
            /// }
            ///
            #[doc = concat!("let atomic = ", stringify!($atomic_type), "::new(1);")]
            ///
            /// // SAFETY: Safe as long as `my_atomic_op` is atomic.
            /// unsafe {
            ///     my_atomic_op(atomic.as_ptr());
            /// }
            /// # }
            /// ```
            ///
            /// [memory model]: self#memory-model-for-atomic-accesses
            #[inline]
            #[stable(feature = "atomic_as_ptr", since = "1.70.0")]
            #[rustc_const_stable(feature = "atomic_as_ptr", since = "1.70.0")]
            #[rustc_never_returns_null_ptr]
            pub const fn as_ptr(&self) -> *mut $int_type {
                self.v.get()
            }
        }
    }
}

#[cfg(target_has_atomic_load_store = "8")]
atomic_int! {
    cfg(target_has_atomic = "8"),
    cfg(target_has_atomic_equal_alignment = "8"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    rustc_const_stable(feature = "const_integer_atomics", since = "1.34.0"),
    rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
    rustc_diagnostic_item = "AtomicI8",
    "i8",
    "",
    atomic_min, atomic_max,
    1,
    i8 AtomicI8
}
#[cfg(target_has_atomic_load_store = "8")]
atomic_int! {
    cfg(target_has_atomic = "8"),
    cfg(target_has_atomic_equal_alignment = "8"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    rustc_const_stable(feature = "const_integer_atomics", since = "1.34.0"),
    rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
    rustc_diagnostic_item = "AtomicU8",
    "u8",
    "",
    atomic_umin, atomic_umax,
    1,
    u8 AtomicU8
}
#[cfg(target_has_atomic_load_store = "16")]
atomic_int! {
    cfg(target_has_atomic = "16"),
    cfg(target_has_atomic_equal_alignment = "16"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    rustc_const_stable(feature = "const_integer_atomics", since = "1.34.0"),
    rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
    rustc_diagnostic_item = "AtomicI16",
    "i16",
    "",
    atomic_min, atomic_max,
    2,
    i16 AtomicI16
}
#[cfg(target_has_atomic_load_store = "16")]
atomic_int! {
    cfg(target_has_atomic = "16"),
    cfg(target_has_atomic_equal_alignment = "16"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    rustc_const_stable(feature = "const_integer_atomics", since = "1.34.0"),
    rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
    rustc_diagnostic_item = "AtomicU16",
    "u16",
    "",
    atomic_umin, atomic_umax,
    2,
    u16 AtomicU16
}
#[cfg(target_has_atomic_load_store = "32")]
atomic_int! {
    cfg(target_has_atomic = "32"),
    cfg(target_has_atomic_equal_alignment = "32"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    rustc_const_stable(feature = "const_integer_atomics", since = "1.34.0"),
    rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
    rustc_diagnostic_item = "AtomicI32",
    "i32",
    "",
    atomic_min, atomic_max,
    4,
    i32 AtomicI32
}
#[cfg(target_has_atomic_load_store = "32")]
atomic_int! {
    cfg(target_has_atomic = "32"),
    cfg(target_has_atomic_equal_alignment = "32"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    rustc_const_stable(feature = "const_integer_atomics", since = "1.34.0"),
    rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
    rustc_diagnostic_item = "AtomicU32",
    "u32",
    "",
    atomic_umin, atomic_umax,
    4,
    u32 AtomicU32
}
#[cfg(target_has_atomic_load_store = "64")]
atomic_int! {
    cfg(target_has_atomic = "64"),
    cfg(target_has_atomic_equal_alignment = "64"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    rustc_const_stable(feature = "const_integer_atomics", since = "1.34.0"),
    rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
    rustc_diagnostic_item = "AtomicI64",
    "i64",
    "",
    atomic_min, atomic_max,
    8,
    i64 AtomicI64
}
#[cfg(target_has_atomic_load_store = "64")]
atomic_int! {
    cfg(target_has_atomic = "64"),
    cfg(target_has_atomic_equal_alignment = "64"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    stable(feature = "integer_atomics_stable", since = "1.34.0"),
    rustc_const_stable(feature = "const_integer_atomics", since = "1.34.0"),
    rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
    rustc_diagnostic_item = "AtomicU64",
    "u64",
    "",
    atomic_umin, atomic_umax,
    8,
    u64 AtomicU64
}
#[cfg(target_has_atomic_load_store = "128")]
atomic_int! {
    cfg(target_has_atomic = "128"),
    cfg(target_has_atomic_equal_alignment = "128"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    rustc_const_unstable(feature = "integer_atomics", issue = "99069"),
    rustc_const_unstable(feature = "integer_atomics", issue = "99069"),
    rustc_diagnostic_item = "AtomicI128",
    "i128",
    "#![feature(integer_atomics)]\n\n",
    atomic_min, atomic_max,
    16,
    i128 AtomicI128
}
#[cfg(target_has_atomic_load_store = "128")]
atomic_int! {
    cfg(target_has_atomic = "128"),
    cfg(target_has_atomic_equal_alignment = "128"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    unstable(feature = "integer_atomics", issue = "99069"),
    rustc_const_unstable(feature = "integer_atomics", issue = "99069"),
    rustc_const_unstable(feature = "integer_atomics", issue = "99069"),
    rustc_diagnostic_item = "AtomicU128",
    "u128",
    "#![feature(integer_atomics)]\n\n",
    atomic_umin, atomic_umax,
    16,
    u128 AtomicU128
}

#[cfg(target_has_atomic_load_store = "ptr")]
macro_rules! atomic_int_ptr_sized {
    ( $($target_pointer_width:literal $align:literal)* ) => { $(
        #[cfg(target_pointer_width = $target_pointer_width)]
        atomic_int! {
            cfg(target_has_atomic = "ptr"),
            cfg(target_has_atomic_equal_alignment = "ptr"),
            stable(feature = "rust1", since = "1.0.0"),
            stable(feature = "extended_compare_and_swap", since = "1.10.0"),
            stable(feature = "atomic_debug", since = "1.3.0"),
            stable(feature = "atomic_access", since = "1.15.0"),
            stable(feature = "atomic_from", since = "1.23.0"),
            stable(feature = "atomic_nand", since = "1.27.0"),
            rustc_const_stable(feature = "const_ptr_sized_atomics", since = "1.24.0"),
            rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
            rustc_diagnostic_item = "AtomicIsize",
            "isize",
            "",
            atomic_min, atomic_max,
            $align,
            isize AtomicIsize
        }
        #[cfg(target_pointer_width = $target_pointer_width)]
        atomic_int! {
            cfg(target_has_atomic = "ptr"),
            cfg(target_has_atomic_equal_alignment = "ptr"),
            stable(feature = "rust1", since = "1.0.0"),
            stable(feature = "extended_compare_and_swap", since = "1.10.0"),
            stable(feature = "atomic_debug", since = "1.3.0"),
            stable(feature = "atomic_access", since = "1.15.0"),
            stable(feature = "atomic_from", since = "1.23.0"),
            stable(feature = "atomic_nand", since = "1.27.0"),
            rustc_const_stable(feature = "const_ptr_sized_atomics", since = "1.24.0"),
            rustc_const_stable(feature = "const_atomic_into_inner", since = "1.79.0"),
            rustc_diagnostic_item = "AtomicUsize",
            "usize",
            "",
            atomic_umin, atomic_umax,
            $align,
            usize AtomicUsize
        }

        /// 初始化為 `0` 的 [`AtomicIsize`]。
        #[cfg(target_pointer_width = $target_pointer_width)]
        #[stable(feature = "rust1", since = "1.0.0")]
        #[deprecated(
            since = "1.34.0",
            note = "the `new` function is now preferred",
            suggestion = "AtomicIsize::new(0)",
        )]
        pub const ATOMIC_ISIZE_INIT: AtomicIsize = AtomicIsize::new(0);

        /// 初始化為 `0` 的 [`AtomicUsize`]。
        #[cfg(target_pointer_width = $target_pointer_width)]
        #[stable(feature = "rust1", since = "1.0.0")]
        #[deprecated(
            since = "1.34.0",
            note = "the `new` function is now preferred",
            suggestion = "AtomicUsize::new(0)",
        )]
        pub const ATOMIC_USIZE_INIT: AtomicUsize = AtomicUsize::new(0);
    )* };
}

#[cfg(target_has_atomic_load_store = "ptr")]
atomic_int_ptr_sized! {
    "16" 2
    "32" 4
    "64" 8
}

#[inline]
#[cfg(target_has_atomic)]
fn strongest_failure_ordering(order: Ordering) -> Ordering {
    match order {
        Release => Relaxed,
        Relaxed => Relaxed,
        SeqCst => SeqCst,
        Acquire => Acquire,
        AcqRel => Acquire,
    }
}

#[inline]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_store<T: Copy>(dst: *mut T, val: T, order: Ordering) {
    // SAFETY: the caller must uphold the safety contract for `atomic_store`.
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_store::<T, { AO::Relaxed }>(dst, val),
            Release => intrinsics::atomic_store::<T, { AO::Release }>(dst, val),
            SeqCst => intrinsics::atomic_store::<T, { AO::SeqCst }>(dst, val),
            Acquire => panic!("there is no such thing as an acquire store"),
            AcqRel => panic!("there is no such thing as an acquire-release store"),
        }
    }
}

#[inline]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_load<T: Copy>(dst: *const T, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_load`.
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_load::<T, { AO::Relaxed }>(dst),
            Acquire => intrinsics::atomic_load::<T, { AO::Acquire }>(dst),
            SeqCst => intrinsics::atomic_load::<T, { AO::SeqCst }>(dst),
            Release => panic!("there is no such thing as a release load"),
            AcqRel => panic!("there is no such thing as an acquire-release load"),
        }
    }
}

#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_swap<T: Copy>(dst: *mut T, val: T, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_swap`.
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_xchg::<T, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_xchg::<T, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_xchg::<T, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_xchg::<T, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_xchg::<T, { AO::SeqCst }>(dst, val),
        }
    }
}

/// 回傳先前的值（類似 __sync_fetch_and_add）。
#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_add<T: Copy, U: Copy>(dst: *mut T, val: U, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_add`.
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_xadd::<T, U, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_xadd::<T, U, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_xadd::<T, U, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_xadd::<T, U, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_xadd::<T, U, { AO::SeqCst }>(dst, val),
        }
    }
}

/// 回傳先前的值（類似 __sync_fetch_and_sub）。
#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_sub<T: Copy, U: Copy>(dst: *mut T, val: U, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_sub`.
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_xsub::<T, U, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_xsub::<T, U, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_xsub::<T, U, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_xsub::<T, U, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_xsub::<T, U, { AO::SeqCst }>(dst, val),
        }
    }
}

/// 公開給 stdarch 使用；其他人不應使用此函式。
#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
#[unstable(feature = "core_intrinsics", issue = "none")]
#[doc(hidden)]
pub unsafe fn atomic_compare_exchange<T: Copy>(
    dst: *mut T,
    old: T,
    new: T,
    success: Ordering,
    failure: Ordering,
) -> Result<T, T> {
    // SAFETY: the caller must uphold the safety contract for `atomic_compare_exchange`.
    let (val, ok) = unsafe {
        match (success, failure) {
            (Relaxed, Relaxed) => {
                intrinsics::atomic_cxchg::<T, { AO::Relaxed }, { AO::Relaxed }>(dst, old, new)
            }
            (Relaxed, Acquire) => {
                intrinsics::atomic_cxchg::<T, { AO::Relaxed }, { AO::Acquire }>(dst, old, new)
            }
            (Relaxed, SeqCst) => {
                intrinsics::atomic_cxchg::<T, { AO::Relaxed }, { AO::SeqCst }>(dst, old, new)
            }
            (Acquire, Relaxed) => {
                intrinsics::atomic_cxchg::<T, { AO::Acquire }, { AO::Relaxed }>(dst, old, new)
            }
            (Acquire, Acquire) => {
                intrinsics::atomic_cxchg::<T, { AO::Acquire }, { AO::Acquire }>(dst, old, new)
            }
            (Acquire, SeqCst) => {
                intrinsics::atomic_cxchg::<T, { AO::Acquire }, { AO::SeqCst }>(dst, old, new)
            }
            (Release, Relaxed) => {
                intrinsics::atomic_cxchg::<T, { AO::Release }, { AO::Relaxed }>(dst, old, new)
            }
            (Release, Acquire) => {
                intrinsics::atomic_cxchg::<T, { AO::Release }, { AO::Acquire }>(dst, old, new)
            }
            (Release, SeqCst) => {
                intrinsics::atomic_cxchg::<T, { AO::Release }, { AO::SeqCst }>(dst, old, new)
            }
            (AcqRel, Relaxed) => {
                intrinsics::atomic_cxchg::<T, { AO::AcqRel }, { AO::Relaxed }>(dst, old, new)
            }
            (AcqRel, Acquire) => {
                intrinsics::atomic_cxchg::<T, { AO::AcqRel }, { AO::Acquire }>(dst, old, new)
            }
            (AcqRel, SeqCst) => {
                intrinsics::atomic_cxchg::<T, { AO::AcqRel }, { AO::SeqCst }>(dst, old, new)
            }
            (SeqCst, Relaxed) => {
                intrinsics::atomic_cxchg::<T, { AO::SeqCst }, { AO::Relaxed }>(dst, old, new)
            }
            (SeqCst, Acquire) => {
                intrinsics::atomic_cxchg::<T, { AO::SeqCst }, { AO::Acquire }>(dst, old, new)
            }
            (SeqCst, SeqCst) => {
                intrinsics::atomic_cxchg::<T, { AO::SeqCst }, { AO::SeqCst }>(dst, old, new)
            }
            (_, AcqRel) => panic!("there is no such thing as an acquire-release failure ordering"),
            (_, Release) => panic!("there is no such thing as a release failure ordering"),
        }
    };
    if ok { Ok(val) } else { Err(val) }
}

#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_compare_exchange_weak<T: Copy>(
    dst: *mut T,
    old: T,
    new: T,
    success: Ordering,
    failure: Ordering,
) -> Result<T, T> {
    // SAFETY: the caller must uphold the safety contract for `atomic_compare_exchange_weak`.
    let (val, ok) = unsafe {
        match (success, failure) {
            (Relaxed, Relaxed) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Relaxed }, { AO::Relaxed }>(dst, old, new)
            }
            (Relaxed, Acquire) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Relaxed }, { AO::Acquire }>(dst, old, new)
            }
            (Relaxed, SeqCst) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Relaxed }, { AO::SeqCst }>(dst, old, new)
            }
            (Acquire, Relaxed) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Acquire }, { AO::Relaxed }>(dst, old, new)
            }
            (Acquire, Acquire) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Acquire }, { AO::Acquire }>(dst, old, new)
            }
            (Acquire, SeqCst) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Acquire }, { AO::SeqCst }>(dst, old, new)
            }
            (Release, Relaxed) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Release }, { AO::Relaxed }>(dst, old, new)
            }
            (Release, Acquire) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Release }, { AO::Acquire }>(dst, old, new)
            }
            (Release, SeqCst) => {
                intrinsics::atomic_cxchgweak::<T, { AO::Release }, { AO::SeqCst }>(dst, old, new)
            }
            (AcqRel, Relaxed) => {
                intrinsics::atomic_cxchgweak::<T, { AO::AcqRel }, { AO::Relaxed }>(dst, old, new)
            }
            (AcqRel, Acquire) => {
                intrinsics::atomic_cxchgweak::<T, { AO::AcqRel }, { AO::Acquire }>(dst, old, new)
            }
            (AcqRel, SeqCst) => {
                intrinsics::atomic_cxchgweak::<T, { AO::AcqRel }, { AO::SeqCst }>(dst, old, new)
            }
            (SeqCst, Relaxed) => {
                intrinsics::atomic_cxchgweak::<T, { AO::SeqCst }, { AO::Relaxed }>(dst, old, new)
            }
            (SeqCst, Acquire) => {
                intrinsics::atomic_cxchgweak::<T, { AO::SeqCst }, { AO::Acquire }>(dst, old, new)
            }
            (SeqCst, SeqCst) => {
                intrinsics::atomic_cxchgweak::<T, { AO::SeqCst }, { AO::SeqCst }>(dst, old, new)
            }
            (_, AcqRel) => panic!("there is no such thing as an acquire-release failure ordering"),
            (_, Release) => panic!("there is no such thing as a release failure ordering"),
        }
    };
    if ok { Ok(val) } else { Err(val) }
}

#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_and<T: Copy, U: Copy>(dst: *mut T, val: U, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_and`
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_and::<T, U, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_and::<T, U, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_and::<T, U, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_and::<T, U, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_and::<T, U, { AO::SeqCst }>(dst, val),
        }
    }
}

#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_nand<T: Copy, U: Copy>(dst: *mut T, val: U, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_nand`
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_nand::<T, U, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_nand::<T, U, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_nand::<T, U, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_nand::<T, U, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_nand::<T, U, { AO::SeqCst }>(dst, val),
        }
    }
}

#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_or<T: Copy, U: Copy>(dst: *mut T, val: U, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_or`
    unsafe {
        match order {
            SeqCst => intrinsics::atomic_or::<T, U, { AO::SeqCst }>(dst, val),
            Acquire => intrinsics::atomic_or::<T, U, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_or::<T, U, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_or::<T, U, { AO::AcqRel }>(dst, val),
            Relaxed => intrinsics::atomic_or::<T, U, { AO::Relaxed }>(dst, val),
        }
    }
}

#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_xor<T: Copy, U: Copy>(dst: *mut T, val: U, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_xor`
    unsafe {
        match order {
            SeqCst => intrinsics::atomic_xor::<T, U, { AO::SeqCst }>(dst, val),
            Acquire => intrinsics::atomic_xor::<T, U, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_xor::<T, U, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_xor::<T, U, { AO::AcqRel }>(dst, val),
            Relaxed => intrinsics::atomic_xor::<T, U, { AO::Relaxed }>(dst, val),
        }
    }
}

/// 更新 `*dst` 為 `val` 和舊值的最大值（有號比較）
#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_max<T: Copy>(dst: *mut T, val: T, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_max`
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_max::<T, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_max::<T, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_max::<T, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_max::<T, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_max::<T, { AO::SeqCst }>(dst, val),
        }
    }
}

/// 更新 `*dst` 為 `val` 和舊值的最小值（有號比較）
#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_min<T: Copy>(dst: *mut T, val: T, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_min`
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_min::<T, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_min::<T, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_min::<T, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_min::<T, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_min::<T, { AO::SeqCst }>(dst, val),
        }
    }
}

/// 更新 `*dst` 為 `val` 和舊值的最大值（無號比較）
#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_umax<T: Copy>(dst: *mut T, val: T, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_umax`
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_umax::<T, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_umax::<T, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_umax::<T, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_umax::<T, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_umax::<T, { AO::SeqCst }>(dst, val),
        }
    }
}

/// 更新 `*dst` 為 `val` 和舊值的最小值（無號比較）
#[inline]
#[cfg(target_has_atomic)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
unsafe fn atomic_umin<T: Copy>(dst: *mut T, val: T, order: Ordering) -> T {
    // SAFETY: the caller must uphold the safety contract for `atomic_umin`
    unsafe {
        match order {
            Relaxed => intrinsics::atomic_umin::<T, { AO::Relaxed }>(dst, val),
            Acquire => intrinsics::atomic_umin::<T, { AO::Acquire }>(dst, val),
            Release => intrinsics::atomic_umin::<T, { AO::Release }>(dst, val),
            AcqRel => intrinsics::atomic_umin::<T, { AO::AcqRel }>(dst, val),
            SeqCst => intrinsics::atomic_umin::<T, { AO::SeqCst }>(dst, val),
        }
    }
}

/// 原子柵欄。
///
/// 柵欄在自身與其他執行緒中的原子操作或柵欄之間建立同步。為實現這一點，
/// 柵欄阻止編譯器和 CPU 在其周圍重新排序某些類型的記憶體操作。
///
/// 使用原子柵欄有 3 種不同方式：
///
/// - 原子 - 柵欄同步：具有（至少）[`Release`] 排序語義的原子操作與具有（至少）[`Acquire`]
///   排序語義的柵欄同步。
/// - 柵欄 - 原子同步：具有（至少）[`Release`] 排序語義的柵欄與具有（至少）[`Acquire`]
///   排序語義的原子操作同步。
/// - 柵欄 - 柵欄同步：具有（至少）[`Release`] 排序語義的柵欄與具有（至少）[`Acquire`]
///   排序語義的柵欄同步。
///
/// 這 3 種方式補充了常規的、無柵欄的原子 - 原子同步。
///
/// ## 原子 - 柵欄
///
/// 當以下條件成立時，一個執行緒上的原子操作將與另一個執行緒上的柵欄同步：
///
/// -   在執行緒 1 上：
///     -   在某個原子物件 'm' 上具有（至少）[`Release`] 排序語義的原子操作 'X'，
///
/// -   與執行緒 2 上的以下操作配對：
///     -   對 'm' 以任意順序進行原子讀取 'Y'，
///     -   接著是具有（至少）[`Acquire`] 排序語義的柵欄 'B'。
///
/// 這提供了 X 和 B 之間的先行發生依賴關係。
///
/// ```text
///     Thread 1                                          Thread 2
///
/// m.store(3, Release); X ---------
///                                |
///                                |
///                                -------------> Y  if m.load(Relaxed) == 3 {
///                                               B      fence(Acquire);
///                                                      ...
///                                                  }
/// ```
///
/// ## 柵欄 - 原子
///
/// 當以下條件成立時，一個執行緒上的柵欄將與另一個執行緒上的原子操作同步：
///
/// -   在執行緒上：
///     -   具有（至少）[`Release`] 排序語義的柵欄 'A'，
///     -   接著是對某個原子物件 'm' 以任意順序進行的原子寫入 'X'，
///
/// -   與執行緒 2 上的以下操作配對：
///     -   具有（至少）[`Acquire`] 排序語義的原子操作 'Y'。
///
/// 這提供了 A 和 Y 之間的先行發生依賴關係。
///
/// ```text
///     Thread 1                                          Thread 2
///
/// fence(Release);      A
/// m.store(3, Relaxed); X ---------
///                                |
///                                |
///                                -------------> Y  if m.load(Acquire) == 3 {
///                                                      ...
///                                                  }
/// ```
///
/// ## 柵欄 - 柵欄
///
/// 當以下條件成立時，一個執行緒上的柵欄將與另一個執行緒上的柵欄同步：
///
/// -   在執行緒 1 上：
///     -   具有（至少）[`Release`] 排序語義的柵欄 'A'，
///     -   接著是對某個原子物件 'm' 以任意順序進行的原子寫入 'X'，
///
/// -   與執行緒 2 上的以下操作配對：
///     -   對 'm' 以任意順序進行的原子讀取 'Y'，
///     -   接著是具有（至少）[`Acquire`] 排序語義的柵欄 'B'。
///
/// 這提供了 A 和 B 之間的先行發生依賴關係。
///
/// ```text
///     Thread 1                                          Thread 2
///
/// fence(Release);      A --------------
/// m.store(3, Relaxed); X ---------    |
///                                |    |
///                                |    |
///                                -------------> Y  if m.load(Relaxed) == 3 {
///                                     |-------> B      fence(Acquire);
///                                                      ...
///                                                  }
/// ```
///
/// ## 強制原子
///
/// 注意，在上述範例中，對 `m` 的存取必須是原子的，這一點至關重要。柵欄不能用於在
/// 不同執行緒的非原子存取之間建立同步。然而，由於先行發生關係，任何在具有（至少）
/// [`Release`] 排序語義的原子操作或柵欄之前發生的非原子存取，現在也與在具有（至少）
/// [`Acquire`] 排序語義的原子操作或柵欄之後發生的任何非原子存取正確同步。
///
/// ## 記憶體排序
///
/// 具有 [`SeqCst`] 排序的柵欄除了同時具有 [`Acquire`] 和 [`Release`] 語義外，
/// 還參與其他 [`SeqCst`] 操作和/或柵欄的全域程式順序。
///
/// 接受 [`Acquire`]、[`Release`]、[`AcqRel`] 和 [`SeqCst`] 排序。
///
/// # 恐慌（Panics）
///
/// 如果 `order` 是 [`Relaxed`] 則 panic。
///
/// # 範例
///
/// ```
/// use std::sync::atomic::AtomicBool;
/// use std::sync::atomic::fence;
/// use std::sync::atomic::Ordering;
///
/// // A mutual exclusion primitive based on spinlock.
/// pub struct Mutex {
///     flag: AtomicBool,
/// }
///
/// impl Mutex {
///     pub fn new() -> Mutex {
///         Mutex {
///             flag: AtomicBool::new(false),
///         }
///     }
///
///     pub fn lock(&self) {
///         // Wait until the old value is `false`.
///         while self
///             .flag
///             .compare_exchange_weak(false, true, Ordering::Relaxed, Ordering::Relaxed)
///             .is_err()
///         {}
///         // This fence synchronizes-with store in `unlock`.
///         fence(Ordering::Acquire);
///     }
///
///     pub fn unlock(&self) {
///         self.flag.store(false, Ordering::Release);
///     }
/// }
/// ```
#[inline]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "fence"]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
pub fn fence(order: Ordering) {
    // SAFETY: using an atomic fence is safe.
    unsafe {
        match order {
            Acquire => intrinsics::atomic_fence::<{ AO::Acquire }>(),
            Release => intrinsics::atomic_fence::<{ AO::Release }>(),
            AcqRel => intrinsics::atomic_fence::<{ AO::AcqRel }>(),
            SeqCst => intrinsics::atomic_fence::<{ AO::SeqCst }>(),
            Relaxed => panic!("there is no such thing as a relaxed fence"),
        }
    }
}

/// 「僅限編譯器」的原子柵欄。
///
/// 與 [`柵欄`][`fence`] 類似，此函式與其他原子操作和柵欄建立同步。然而，與 [`fence`] 不同，
/// `compiler_fence` 僅與*同一執行緒*中的操作建立同步。這乍看之下似乎毫無用處，因為執行緒內的
/// 程式碼通常已經完全有序，不需要進一步的同步。然而，在某些情況下，程式碼可以在同一執行緒上
/// 運行而沒有排序：
/// - 最常見的情況是*信號處理器*：信號處理器在與其中斷的程式碼相同的執行緒中運行，
///   但它與該程式碼沒有排序關係。`compiler_fence` 可用於在執行緒與其信號處理器之間建立同步，
///   就像 `fence` 可用於在執行緒之間建立同步一樣。
/// - 在嵌入式程式設計的中斷處理器中，或在搶佔式綠色執行緒的自定義實作中，也會出現類似情況。
///   一般而言，`compiler_fence` 可以與保證在同一硬體 CPU 上運行的程式碼建立同步。
///
/// 有關如何使用柵欄來實現同步，請參閱 [`fence`][`fence`]。請注意，就像 [`fence`][`fence`] 一樣，
/// 同步仍然需要在兩個執行緒中使用原子操作——不可能僅透過柵欄和非原子操作來執行同步。
///
/// `compiler_fence` 不發出任何機器碼，但限制了編譯器允許執行的記憶體重新排序類型。
/// `compiler_fence` 對應於 C 和 C++ 中的 [`atomic_signal_fence`]。
///
/// [`atomic_signal_fence`]: https://en.cppreference.com/w/cpp/atomic/atomic_signal_fence
///
/// # 恐慌（Panics）
///
/// 如果 `order` 是 [`Relaxed`] 則 panic。
///
/// # 範例
///
/// 如果沒有兩個 `compiler_fence` 呼叫，`signal_handler` 中對 `IMPORTANT_VARIABLE` 的讀取
/// 將因資料競爭而產生*未定義行為*，儘管所有事情都發生在單一執行緒中。這是因為信號處理器被認為
/// 與其關聯的執行緒並行運行，且需要明確的同步才能在執行緒和其信號處理器之間傳遞資料。
/// 下面的程式碼使用兩個 `compiler_fence` 呼叫來建立常見的釋放-獲取同步模式
/// （有關圖示，請參閱 [`fence`][`fence`]）。
///
/// ```
/// use std::sync::atomic::AtomicBool;
/// use std::sync::atomic::Ordering;
/// use std::sync::atomic::compiler_fence;
///
/// static mut IMPORTANT_VARIABLE: usize = 0;
/// static IS_READY: AtomicBool = AtomicBool::new(false);
///
/// fn main() {
///     unsafe { IMPORTANT_VARIABLE = 42 };
///     // Marks earlier writes as being released with future relaxed stores.
///     compiler_fence(Ordering::Release);
///     IS_READY.store(true, Ordering::Relaxed);
/// }
///
/// fn signal_handler() {
///     if IS_READY.load(Ordering::Relaxed) {
///         // Acquires writes that were released with relaxed stores that we read from.
///         compiler_fence(Ordering::Acquire);
///         assert_eq!(unsafe { IMPORTANT_VARIABLE }, 42);
///     }
/// }
/// ```
#[inline]
#[stable(feature = "compiler_fences", since = "1.21.0")]
#[rustc_diagnostic_item = "compiler_fence"]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
pub fn compiler_fence(order: Ordering) {
    // SAFETY: using an atomic fence is safe.
    unsafe {
        match order {
            Acquire => intrinsics::atomic_singlethreadfence::<{ AO::Acquire }>(),
            Release => intrinsics::atomic_singlethreadfence::<{ AO::Release }>(),
            AcqRel => intrinsics::atomic_singlethreadfence::<{ AO::AcqRel }>(),
            SeqCst => intrinsics::atomic_singlethreadfence::<{ AO::SeqCst }>(),
            Relaxed => panic!("there is no such thing as a relaxed fence"),
        }
    }
}

#[cfg(target_has_atomic_load_store = "8")]
#[stable(feature = "atomic_debug", since = "1.3.0")]
impl fmt::Debug for AtomicBool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.load(Ordering::Relaxed), f)
    }
}

#[cfg(target_has_atomic_load_store = "ptr")]
#[stable(feature = "atomic_debug", since = "1.3.0")]
impl<T> fmt::Debug for AtomicPtr<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.load(Ordering::Relaxed), f)
    }
}

#[cfg(target_has_atomic_load_store = "ptr")]
#[stable(feature = "atomic_pointer", since = "1.24.0")]
impl<T> fmt::Pointer for AtomicPtr<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(&self.load(Ordering::Relaxed), f)
    }
}

/// 向處理器發出信號，表示正在忙碌等待的自旋迴圈（「自旋鎖」）中。
///
/// 此函式已棄用，請改用 [`hint::spin_loop`][`hint::spin_loop`]。
///
/// [`hint::spin_loop`]: crate::hint::spin_loop
#[inline]
#[stable(feature = "spin_loop_hint", since = "1.24.0")]
#[deprecated(since = "1.51.0", note = "use hint::spin_loop instead")]
pub fn spin_loop_hint() {
    spin_loop()
}
