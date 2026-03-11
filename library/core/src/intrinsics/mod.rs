//! 編譯器內建函式（intrinsics）。
//!
//! 此模組中的函式是 `core` 的實作細節，不應在標準函式庫之外使用。
//! 我們通常透過穩定的包裝函式來提供對內建函式的存取，請使用那些包裝函式。
//!
//! 這些是使內建函式可供 Rust 程式碼使用的匯入。實際的實作位於編譯器中。
//! 部分內建函式在 <https://github.com/rust-lang/rust/blob/HEAD/compiler/rustc_mir_transform/src/lower_intrinsics.rs> 中被降級至 MIR。
//! 其餘內建函式在 LLVM 後端的 <https://github.com/rust-lang/rust/blob/HEAD/compiler/rustc_codegen_ssa/src/mir/intrinsic.rs>
//! 和 <https://github.com/rust-lang/rust/blob/HEAD/compiler/rustc_codegen_llvm/src/intrinsic.rs> 中實作，
//! 並在常數求值方面於 <https://github.com/rust-lang/rust/blob/HEAD/compiler/rustc_const_eval/src/interpret/intrinsics.rs> 中實作。
//!
//! # 常數內建函式（Const intrinsics）
//!
//! 若要使不穩定的內建函式可在編譯期使用，請將實作從
//! <https://github.com/rust-lang/miri/blob/master/src/intrinsics> 複製到
//! <https://github.com/rust-lang/rust/blob/HEAD/compiler/rustc_const_eval/src/interpret/intrinsics.rs>，
//! 並將下面的內建函式宣告改為 `const fn`。此操作應與 wg-const-eval 協調進行。
//!
//! 若一個內建函式預計從帶有 `rustc_const_stable` 屬性的 `const fn` 中使用，
//! 則需要在該內建函式上加入 `#[rustc_intrinsic_const_stable_indirect]`。這樣的變更需要
//! T-lang 的批准，因為它可能會將某個功能烙印進語言中，而使用者程式碼若沒有編譯器支援便無法複製。
//!
//! # 揮發性操作（Volatiles）
//!
//! 揮發性內建函式提供針對 I/O 記憶體的操作，這些操作保證不會被編譯器在其他揮發性內建函式之間重新排序。
//! 請參見 [`read_volatile`][ptr::read_volatile] 和 [`write_volatile`][ptr::write_volatile]。
//!
//! # 原子操作（Atomics）
//!
//! 原子操作內建函式提供機器字組上常見的原子操作，支援多種記憶體排序方式。
//! 詳情請參見[原子型別][atomic]的文件。
//!
//! # 堆疊展開（Unwinding）
//!
//! Rust 的內建函式一般情況下可能會進行堆疊展開。若某個內建函式永遠不會展開，請加入
//! `#[rustc_nounwind]` 屬性，以便編譯器能利用這一事實。
//!
//! 然而，即使對於可能展開的內建函式，rustc 也假設 Rust 內建函式永遠不會發起外部（非 Rust）的展開，
//! 因此對於 panic=abort 的情況，我們始終可以假設這些內建函式不會展開。

#![unstable(
    feature = "core_intrinsics",
    reason = "intrinsics are unlikely to ever be stabilized, instead \
                      they should be used through stabilized interfaces \
                      in the rest of the standard library",
    issue = "none"
)]
#![allow(missing_docs)]

use crate::ffi::va_list::{VaArgSafe, VaList};
use crate::marker::{ConstParamTy, Destruct, DiscriminantKind, PointeeSized, Tuple};
use crate::{mem, ptr};

mod bounds;
pub mod fallback;
pub mod gpu;
pub mod mir;
pub mod simd;

// These imports are used for simplifying intra-doc links
#[allow(unused_imports)]
#[cfg(all(target_has_atomic = "8", target_has_atomic = "32", target_has_atomic = "ptr"))]
use crate::sync::atomic::{self, AtomicBool, AtomicI32, AtomicIsize, AtomicU32, Ordering};

/// 用於內建函式的原子排序參數型別。此型別與 `atomic::Ordering` 分開，
/// 以便我們能將其設為 `ConstParamTy` 並固定此處使用的值，
/// 而不會有將其洩漏至穩定程式碼的風險。
#[derive(Debug, ConstParamTy, PartialEq, Eq)]
pub enum AtomicOrdering {
    // These values must match the compiler's `AtomicOrdering` defined in
    // `rustc_middle/src/ty/consts/int.rs`!
    Relaxed = 0,
    Release = 1,
    Acquire = 2,
    AcqRel = 3,
    SeqCst = 4,
}

// N.B., these intrinsics take raw pointers because they mutate aliased
// memory, which is not valid for either `&` or `&mut`.

/// 若目前的值與 `old` 值相同，則儲存一個新值。
/// `T` 必須是整數或指標型別。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `compare_exchange` 方法使用。
/// 例如，[`AtomicBool::compare_exchange`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_cxchg<
    T: Copy,
    const ORD_SUCC: AtomicOrdering,
    const ORD_FAIL: AtomicOrdering,
>(
    dst: *mut T,
    old: T,
    src: T,
) -> (T, bool);

/// 若目前的值與 `old` 值相同，則儲存一個新值。
/// `T` 必須是整數或指標型別。比較操作可能會虛假地失敗。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `compare_exchange_weak` 方法使用。
/// 例如，[`AtomicBool::compare_exchange_weak`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_cxchgweak<
    T: Copy,
    const ORD_SUCC: AtomicOrdering,
    const ORD_FAIL: AtomicOrdering,
>(
    _dst: *mut T,
    _old: T,
    _src: T,
) -> (T, bool);

/// 載入指標的目前值。
/// `T` 必須是整數或指標型別。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `load` 方法使用。例如，[`AtomicBool::load`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_load<T: Copy, const ORD: AtomicOrdering>(src: *const T) -> T;

/// 將值儲存至指定的記憶體位置。
/// `T` 必須是整數或指標型別。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `store` 方法使用。例如，[`AtomicBool::store`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_store<T: Copy, const ORD: AtomicOrdering>(dst: *mut T, val: T);

/// 將值儲存至指定的記憶體位置，並回傳舊值。
/// `T` 必須是整數或指標型別。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `swap` 方法使用。例如，[`AtomicBool::swap`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_xchg<T: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: T) -> T;

/// 對目前值進行加法，並回傳先前的值。
/// `T` 必須是整數或指標型別。
/// 若 `T` 為整數型別，`U` 必須與 `T` 相同；若 `T` 為指標型別，`U` 必須為 `usize`。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `fetch_add` 方法使用。例如，[`AtomicIsize::fetch_add`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_xadd<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;

/// 從目前值進行減法，並回傳先前的值。
/// `T` 必須是整數或指標型別。
/// 若 `T` 為整數型別，`U` 必須與 `T` 相同；若 `T` 為指標型別，`U` 必須為 `usize`。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `fetch_sub` 方法使用。例如，[`AtomicIsize::fetch_sub`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_xsub<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;

/// 對目前值進行位元 AND 操作，並回傳先前的值。
/// `T` 必須是整數或指標型別。
/// 若 `T` 為整數型別，`U` 必須與 `T` 相同；若 `T` 為指標型別，`U` 必須為 `usize`。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `fetch_and` 方法使用。例如，[`AtomicBool::fetch_and`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_and<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;

/// 對目前值進行位元 NAND 操作，並回傳先前的值。
/// `T` 必須是整數或指標型別。
/// 若 `T` 為整數型別，`U` 必須與 `T` 相同；若 `T` 為指標型別，`U` 必須為 `usize`。
///
/// 此內建函式的穩定版本可透過 [`AtomicBool`] 型別的 `fetch_nand` 方法使用。例如，[`AtomicBool::fetch_nand`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_nand<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;

/// 對目前值進行位元 OR 操作，並回傳先前的值。
/// `T` 必須是整數或指標型別。
/// 若 `T` 為整數型別，`U` 必須與 `T` 相同；若 `T` 為指標型別，`U` 必須為 `usize`。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `fetch_or` 方法使用。例如，[`AtomicBool::fetch_or`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_or<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;

/// 對目前值進行位元 XOR 操作，並回傳先前的值。
/// `T` 必須是整數或指標型別。
/// 若 `T` 為整數型別，`U` 必須與 `T` 相同；若 `T` 為指標型別，`U` 必須為 `usize`。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 型別的 `fetch_xor` 方法使用。例如，[`AtomicBool::fetch_xor`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_xor<T: Copy, U: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: U) -> T;

/// 使用有號數比較與目前值取最大值。
/// `T` 必須是有號整數型別。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 有號整數型別的 `fetch_max` 方法使用。例如，[`AtomicI32::fetch_max`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_max<T: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: T) -> T;

/// 使用有號數比較與目前值取最小值。
/// `T` 必須是有號整數型別。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 有號整數型別的 `fetch_min` 方法使用。例如，[`AtomicI32::fetch_min`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_min<T: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: T) -> T;

/// 使用無號數比較與目前值取最小值。
/// `T` 必須是無號整數型別。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 無號整數型別的 `fetch_min` 方法使用。例如，[`AtomicU32::fetch_min`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_umin<T: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: T) -> T;

/// 使用無號數比較與目前值取最大值。
/// `T` 必須是無號整數型別。
///
/// 此內建函式的穩定版本可透過 [`atomic`] 無號整數型別的 `fetch_max` 方法使用。例如，[`AtomicU32::fetch_max`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_umax<T: Copy, const ORD: AtomicOrdering>(dst: *mut T, src: T) -> T;

/// 原子記憶體屏障（fence）。
///
/// 此內建函式的穩定版本可在 [`atomic::fence`] 中使用。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_fence<const ORD: AtomicOrdering>();

/// 用於單一執行緒內部同步的原子記憶體屏障。
///
/// 此內建函式的穩定版本可在 [`atomic::compiler_fence`] 中使用。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn atomic_singlethreadfence<const ORD: AtomicOrdering>();

/// `prefetch` 內建函式是對程式碼產生器的提示，若目標架構支援，則為指定位址插入預取指令；否則為空操作。
/// 預取操作不影響程式的行為，但可以改變其效能特性。
///
/// `LOCALITY` 參數是時間局部性指定符，範圍從 (0)（無局部性）到 (3)（極度局部，保留在快取中）。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
#[miri::intrinsic_fallback_is_spec]
pub const fn prefetch_read_data<T, const LOCALITY: i32>(data: *const T) {
    // This operation is a no-op, unless it is overridden by the backend.
    let _ = data;
}

/// `prefetch` 內建函式是對程式碼產生器的提示，若目標架構支援，則為指定位址插入預取指令；否則為空操作。
/// 預取操作不影響程式的行為，但可以改變其效能特性。
///
/// `LOCALITY` 參數是時間局部性指定符，範圍從 (0)（無局部性）到 (3)（極度局部，保留在快取中）。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
#[miri::intrinsic_fallback_is_spec]
pub const fn prefetch_write_data<T, const LOCALITY: i32>(data: *const T) {
    // This operation is a no-op, unless it is overridden by the backend.
    let _ = data;
}

/// `prefetch` 內建函式是對程式碼產生器的提示，若目標架構支援，則為指定位址插入預取指令；否則為空操作。
/// 預取操作不影響程式的行為，但可以改變其效能特性。
///
/// `LOCALITY` 參數是時間局部性指定符，範圍從 (0)（無局部性）到 (3)（極度局部，保留在快取中）。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
#[miri::intrinsic_fallback_is_spec]
pub const fn prefetch_read_instruction<T, const LOCALITY: i32>(data: *const T) {
    // This operation is a no-op, unless it is overridden by the backend.
    let _ = data;
}

/// `prefetch` 內建函式是對程式碼產生器的提示，若目標架構支援，則為指定位址插入預取指令；否則為空操作。
/// 預取操作不影響程式的行為，但可以改變其效能特性。
///
/// `LOCALITY` 參數是時間局部性指定符，範圍從 (0)（無局部性）到 (3)（極度局部，保留在快取中）。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
#[miri::intrinsic_fallback_is_spec]
pub const fn prefetch_write_instruction<T, const LOCALITY: i32>(data: *const T) {
    // This operation is a no-op, unless it is overridden by the backend.
    let _ = data;
}

/// 執行中斷點陷阱（breakpoint trap），供除錯器檢查。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn breakpoint();

/// 魔法內建函式，其意義由附加在函式上的屬性決定。
///
/// 例如，資料流分析使用此函式注入靜態斷言，
/// 使得 `rustc_peek(potentially_uninitialized)` 實際上能夠
/// 再次確認資料流分析確實計算出該點在控制流中是未初始化的。
///
/// 此內建函式不應在編譯器之外使用。
#[rustc_nounwind]
#[rustc_intrinsic]
pub fn rustc_peek<T>(_: T) -> T;

/// 中止行程的執行。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 若可能，建議優先使用 [`std::process::abort`](../../std/process/fn.abort.html)，
/// 因為其行為對使用者更為友善且更為穩定。
///
/// `intrinsics::abort` 的目前實作是在大多數平台上呼叫無效指令。
/// 在 Unix 上，行程可能會以 `SIGABRT`、`SIGILL`、`SIGTRAP`、`SIGSEGV` 或
/// `SIGBUS` 等訊號終止。確切的行為不保證且不穩定。
#[rustc_nounwind]
#[rustc_intrinsic]
pub fn abort() -> !;

/// 通知最佳化器此處的程式碼不可達，從而啟用進一步的最佳化。
///
/// 注意，這與 `unreachable!()` 巨集非常不同：與巨集在執行時觸發 panic 不同，
/// 到達以此函式標記的程式碼是*未定義行為*。
///
/// 此內建函式的穩定版本是 [`core::hint::unreachable_unchecked`]。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn unreachable() -> !;

/// 通知最佳化器某個條件永遠為真。
/// 若條件為假，則行為是未定義的。
///
/// 此內建函式不會產生任何程式碼，但最佳化器會嘗試在各個 pass 之間保留它（及其條件），
/// 這可能會干擾周圍程式碼的最佳化並降低效能。
/// 若最佳化器本身能夠發現此不變量，或者它不能啟用任何顯著的最佳化，則不應使用它。
///
/// 此內建函式的穩定版本是 [`core::hint::assert_unchecked`]。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
pub const unsafe fn assume(b: bool) {
    if !b {
        // SAFETY: the caller must guarantee the argument is never `false`
        unsafe { unreachable() }
    }
}

/// 提示編譯器目前的程式碼路徑是冷路徑（不常執行）。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式沒有穩定的對應版本。
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
#[rustc_nounwind]
#[miri::intrinsic_fallback_is_spec]
#[cold]
pub const fn cold_path() {}

/// 提示編譯器分支條件很可能為真。
/// 回傳傳入的值。
///
/// 除了在 `if` 陳述式中使用之外，其他用法可能不會有任何效果。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式沒有穩定的對應版本。
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_nounwind]
#[inline(always)]
pub const fn likely(b: bool) -> bool {
    if b {
        true
    } else {
        cold_path();
        false
    }
}

/// 提示編譯器分支條件很可能為假。
/// 回傳傳入的值。
///
/// 除了在 `if` 陳述式中使用之外，其他用法可能不會有任何效果。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式沒有穩定的對應版本。
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_nounwind]
#[inline(always)]
pub const fn unlikely(b: bool) -> bool {
    if b {
        cold_path();
        true
    } else {
        false
    }
}

/// 根據條件 `b` 回傳 `true_val` 或 `false_val`，並提示編譯器此條件不太可能被
/// CPU 的分支預測器正確預測（例如二元搜尋）。
///
/// 在其他方面，此函式在功能上等同於 `if b { true_val } else { false_val }`。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的公開形式是 [`core::hint::select_unpredictable`]。
/// 然而，與公開形式不同，此內建函式不會丟棄未被選中的值。
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_const_unstable(feature = "const_select_unpredictable", issue = "145938")]
#[rustc_intrinsic]
#[rustc_nounwind]
#[miri::intrinsic_fallback_is_spec]
#[inline]
pub const fn select_unpredictable<T>(b: bool, true_val: T, false_val: T) -> T
where
    T: [const] Destruct,
{
    if b { true_val } else { false_val }
}

/// 用於 unsafe 函式的保護，若 `T` 為無人居住型別（uninhabited）則永遠不應執行：
/// 這將靜態地或 panic，或什麼都不做。它不*保證*一定會 panic，
/// 只應在斷言失敗意味著後續程式碼存在語言 UB 時才應呼叫。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn assert_inhabited<T>();

/// 用於 unsafe 函式的保護，若 `T` 不允許零初始化則永遠不應執行：
/// 這將靜態地或 panic，或什麼都不做。它不*保證*一定會 panic，
/// 只應在斷言失敗意味著後續程式碼存在語言 UB 時才應呼叫。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn assert_zero_valid<T>();

/// 用於 `std::mem::uninitialized` 的保護。這將靜態地或 panic，或什麼都不做。
/// 它不*保證*一定會 panic，只應在斷言失敗意味著後續程式碼存在語言 UB 時才應呼叫。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn assert_mem_uninitialized_valid<T>();

/// 取得指向呼叫位置的靜態 `Location` 參考。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 建議改用 [`core::panic::Location::caller`]。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn caller_location() -> &'static crate::panic::Location<'static>;

/// 將一個值移出作用域而不執行 drop 膠水（drop glue）。
///
/// 此函式僅為 [`crate::mem::forget_unsized`] 而存在；普通的 `forget` 改用
/// `ManuallyDrop`。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn forget<T: ?Sized>(_: T);

/// 將一個型別的值的位元重新解釋為另一個型別。
///
/// 兩種型別必須具有相同的大小。若無法保證這一點，編譯將會失敗。
///
/// `transmute` 在語意上等同於將一種型別的位元移動到另一種型別。
/// 它將位元從來源值複製到目標值，然後忘記原始值。
/// 請注意，來源和目標是以值傳遞的，這意味著若 `Src` 或 `Dst` 包含填充（padding），
/// 該填充*不*保證會被 `transmute` 保留。
///
/// 參數和結果都必須在其各自的型別上[合法](../../nomicon/what-unsafe-does.html)。
/// 違反此條件會導致[未定義行為][ub]。編譯器會生成程式碼，
/// *假設您（程式設計師）確保永遠不會出現未定義行為*。
/// 因此，您有責任保證傳遞給 `transmute` 的每個值在 `Src` 和 `Dst` 兩種型別上都是合法的。
/// 未能維護此條件可能會導致意外且不穩定的編譯結果。這使得 `transmute` **極其不安全**。
/// `transmute` 應該是絕對的最後手段。
///
/// 因為 `transmute` 是按值操作的，*被 transmute 的值本身*的對齊方式不是問題所在。
/// 與任何其他函式一樣，編譯器已確保 `Src` 和 `Dst` 都已正確對齊。
/// 然而，在 transmute *指向其他位置*的值（如指標、參考、boxes...）時，
/// 呼叫者必須確保被指向值的對齊方式正確。
///
/// [nomicon](../../nomicon/transmutes.html) 有額外的文件說明。
///
/// [ub]: ../../reference/behavior-considered-undefined.html
///
/// # 指標與整數之間的 transmute
///
/// 在指標和整數之間進行 transmute 時必須特別小心，例如在 `*const ()` 和 `usize` 之間的 transmute。
///
/// 在 `const` 上下文中將*指標 transmute 為整數*是[未定義行為][ub]，
/// 除非該指標最初是*由*整數建立的。（這包括此函式本身、整數到指標的轉型，
/// 以及如 [`dangling`][crate::ptr::dangling] 這樣的輔助函式，
/// 還有語意上等價的轉換，例如通過 `repr(C)` 聯合體欄位的雙關語。）
/// 任何嘗試將結果值用於整數運算的行為都會中止常數求值。
/// （即使在 `const` 之外，這樣的 transmute 也涉及 Rust 記憶體模型的許多未指定方面，應予以避免。
/// 請參閱下文了解替代方案。）
///
/// 將*整數 transmute 為指標*是一個大體上未指定的操作。它很可能*不*等同於 `as` 轉型。
/// 使用以這種方式構造的指標進行非零大小的記憶體存取，目前被認為是未定義行為。
///
/// 以上所有情況同樣適用於整數嵌套在陣列、元組、結構體或列舉內的情況。
/// 然而，`MaybeUninit<usize>` 在本節中不被視為整數型別。
/// 將 `*const ()` transmute 到 `MaybeUninit<usize>` 是可以的——但之後對結果呼叫
/// `assume_init()` 被認為是完成了指標到整數的 transmute，因此會遇到上述討論的問題。
///
/// 特別地，通過 `transmute` 進行指標→整數→指標的往返過程*不是*無損的。
/// 若要以能夠取回原始指標的方式將指標往返轉換為整數，
/// 需要使用 `as` 轉型，或將整數型別替換為 `MaybeUninit<$int>`（且永遠不呼叫 `assume_init()`）。
/// 若您需要儲存任意型別的資料，也請使用 `MaybeUninit<T>`（它還能處理由於填充引起的未初始化記憶體）。
/// 若您特別需要儲存「整數或指標」這樣的內容，請使用 `*mut ()`：整數可以無損地轉換為指標並再轉換回來
/// （通過 `as` 轉型或 `transmute`）。
///
/// # 範例
///
/// `transmute` 有幾種真正有用的用途。
///
/// 將指標轉換為函式指標。這*無法*移植到函式指標和資料指標大小不同的機器上。
///
/// ```
/// fn foo() -> i32 {
///     0
/// }
/// // Crucially, we `as`-cast to a raw pointer before `transmute`ing to a function pointer.
/// // This avoids an integer-to-pointer `transmute`, which can be problematic.
/// // Transmuting between raw pointers and function pointers (i.e., two pointer types) is fine.
/// let pointer = foo as fn() -> i32 as *const ();
/// let function = unsafe {
///     std::mem::transmute::<*const (), fn() -> i32>(pointer)
/// };
/// assert_eq!(function(), 0);
/// ```
///
/// 延長生命週期，或縮短不變生命週期。這是進階且非常不安全的 Rust！
///
/// ```
/// struct R<'a>(&'a i32);
/// unsafe fn extend_lifetime<'b>(r: R<'b>) -> R<'static> {
///     unsafe { std::mem::transmute::<R<'b>, R<'static>>(r) }
/// }
///
/// unsafe fn shorten_invariant_lifetime<'b, 'c>(r: &'b mut R<'static>)
///                                              -> &'b mut R<'c> {
///     unsafe { std::mem::transmute::<&'b mut R<'static>, &'b mut R<'c>>(r) }
/// }
/// ```
///
/// # 替代方案
///
/// 不必沮喪：`transmute` 的許多用途可以通過其他方式實現。
/// 以下是 `transmute` 的常見應用，這些應用可以用更安全的構造替換。
///
/// 將原始位元組（`[u8; SZ]`）轉換為 `u32`、`f64` 等：
///
/// ```
/// # #![allow(unnecessary_transmutes)]
/// let raw_bytes = [0x78, 0x56, 0x34, 0x12];
///
/// let num = unsafe {
///     std::mem::transmute::<[u8; 4], u32>(raw_bytes)
/// };
///
/// // use `u32::from_ne_bytes` instead
/// let num = u32::from_ne_bytes(raw_bytes);
/// // or use `u32::from_le_bytes` or `u32::from_be_bytes` to specify the endianness
/// let num = u32::from_le_bytes(raw_bytes);
/// assert_eq!(num, 0x12345678);
/// let num = u32::from_be_bytes(raw_bytes);
/// assert_eq!(num, 0x78563412);
/// ```
///
/// 將指標轉換為 `usize`：
///
/// ```no_run
/// let ptr = &0;
/// let ptr_num_transmute = unsafe {
///     std::mem::transmute::<&i32, usize>(ptr)
/// };
///
/// // Use an `as` cast instead
/// let ptr_num_cast = ptr as *const i32 as usize;
/// ```
///
/// 請注意，使用 `transmute` 將指標轉換為 `usize`（如上所述）在 `const` 上下文中是[未定義
/// 行為][ub]。即使在常數之外，此操作的行為也可能不如預期——這涉及 Rust 記憶體模型的許多未指定方面。
/// 根據程式碼的實際用途，以下替代方案優於指標到整數的 transmute：
/// - 若程式碼只是想在某個緩衝區中儲存任意型別的資料並需要為該緩衝區選擇型別，
///   可以使用 [`MaybeUninit`][crate::mem::MaybeUninit]。
/// - 若程式碼實際上想對指標所指向的位址進行操作，可以使用 `as` 轉型
///   或 [`ptr.addr()`][pointer::addr]。
///
/// 將 `*mut T` 轉換為 `&mut T`：
///
/// ```
/// let ptr: *mut i32 = &mut 0;
/// let ref_transmuted = unsafe {
///     std::mem::transmute::<*mut i32, &mut i32>(ptr)
/// };
///
/// // Use a reborrow instead
/// let ref_casted = unsafe { &mut *ptr };
/// ```
///
/// 將 `&mut T` 轉換為 `&mut U`：
///
/// ```
/// let ptr = &mut 0;
/// let val_transmuted = unsafe {
///     std::mem::transmute::<&mut i32, &mut u32>(ptr)
/// };
///
/// // Now, put together `as` and reborrowing - note the chaining of `as`
/// // `as` is not transitive
/// let val_casts = unsafe { &mut *(ptr as *mut i32 as *mut u32) };
/// ```
///
/// 將 `&str` 轉換為 `&[u8]`：
///
/// ```
/// // this is not a good way to do this.
/// let slice = unsafe { std::mem::transmute::<&str, &[u8]>("Rust") };
/// assert_eq!(slice, &[82, 117, 115, 116]);
///
/// // You could use `str::as_bytes`
/// let slice = "Rust".as_bytes();
/// assert_eq!(slice, &[82, 117, 115, 116]);
///
/// // Or, just use a byte string, if you have control over the string
/// // literal
/// assert_eq!(b"Rust", &[82, 117, 115, 116]);
/// ```
///
/// 將 `Vec<&T>` 轉換為 `Vec<Option<&T>>`。
///
/// 若要 transmute 容器內容的內部型別，必須確保不違反容器的任何不變量。
/// 對於 `Vec`，這意味著內部型別的大小*和對齊方式*必須匹配。
/// 其他容器可能依賴型別的大小、對齊方式，甚至 `TypeId`，在這種情況下，
/// 在不違反容器不變量的情況下，transmute 根本不可能。
///
/// ```
/// let store = [0, 1, 2, 3];
/// let v_orig = store.iter().collect::<Vec<&i32>>();
///
/// // clone the vector as we will reuse them later
/// let v_clone = v_orig.clone();
///
/// // Using transmute: this relies on the unspecified data layout of `Vec`, which is a
/// // bad idea and could cause Undefined Behavior.
/// // However, it is no-copy.
/// let v_transmuted = unsafe {
///     std::mem::transmute::<Vec<&i32>, Vec<Option<&i32>>>(v_clone)
/// };
///
/// let v_clone = v_orig.clone();
///
/// // This is the suggested, safe way.
/// // It may copy the entire vector into a new one though, but also may not.
/// let v_collected = v_clone.into_iter()
///                          .map(Some)
///                          .collect::<Vec<Option<&i32>>>();
///
/// let v_clone = v_orig.clone();
///
/// // This is the proper no-copy, unsafe way of "transmuting" a `Vec`, without relying on the
/// // data layout. Instead of literally calling `transmute`, we perform a pointer cast, but
/// // in terms of converting the original inner type (`&i32`) to the new one (`Option<&i32>`),
/// // this has all the same caveats. Besides the information provided above, also consult the
/// // [`from_raw_parts`] documentation.
/// let (ptr, len, capacity) = v_clone.into_raw_parts();
/// let v_from_raw = unsafe {
///     Vec::from_raw_parts(ptr.cast::<*mut Option<&i32>>(), len, capacity)
/// };
/// ```
///
/// [`from_raw_parts`]: ../../std/vec/struct.Vec.html#method.from_raw_parts
///
/// 實作 `split_at_mut`：
///
/// ```
/// use std::{slice, mem};
///
/// // There are multiple ways to do this, and there are multiple problems
/// // with the following (transmute) way.
/// fn split_at_mut_transmute<T>(slice: &mut [T], mid: usize)
///                              -> (&mut [T], &mut [T]) {
///     let len = slice.len();
///     assert!(mid <= len);
///     unsafe {
///         let slice2 = mem::transmute::<&mut [T], &mut [T]>(slice);
///         // first: transmute is not type safe; all it checks is that T and
///         // U are of the same size. Second, right here, you have two
///         // mutable references pointing to the same memory.
///         (&mut slice[0..mid], &mut slice2[mid..len])
///     }
/// }
///
/// // This gets rid of the type safety problems; `&mut *` will *only* give
/// // you a `&mut T` from a `&mut T` or `*mut T`.
/// fn split_at_mut_casts<T>(slice: &mut [T], mid: usize)
///                          -> (&mut [T], &mut [T]) {
///     let len = slice.len();
///     assert!(mid <= len);
///     unsafe {
///         let slice2 = &mut *(slice as *mut [T]);
///         // however, you still have two mutable references pointing to
///         // the same memory.
///         (&mut slice[0..mid], &mut slice2[mid..len])
///     }
/// }
///
/// // This is how the standard library does it. This is the best method, if
/// // you need to do something like this
/// fn split_at_stdlib<T>(slice: &mut [T], mid: usize)
///                       -> (&mut [T], &mut [T]) {
///     let len = slice.len();
///     assert!(mid <= len);
///     unsafe {
///         let ptr = slice.as_mut_ptr();
///         // This now has three mutable references pointing at the same
///         // memory. `slice`, the rvalue ret.0, and the rvalue ret.1.
///         // `slice` is never used after `let ptr = ...`, and so one can
///         // treat it as "dead", and therefore, you only have two real
///         // mutable slices.
///         (slice::from_raw_parts_mut(ptr, mid),
///          slice::from_raw_parts_mut(ptr.add(mid), len - mid))
///     }
/// }
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_allowed_through_unstable_modules = "import this function via `std::mem` instead"]
#[rustc_const_stable(feature = "const_transmute", since = "1.56.0")]
#[rustc_diagnostic_item = "transmute"]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn transmute<Src, Dst>(src: Src) -> Dst;

/// 類似於 [`transmute`]，但在編譯期進行的檢查更少：
/// 不是對 `size_of::<Src>() != size_of::<Dst>()` 給出錯誤，
/// 而是在執行時產生**未定義行為**。
///
/// 盡量優先使用普通的 `transmute`，以獲得額外的檢查，
/// 因為若兩者都能編譯，在執行時它們做的事情完全相同。
///
/// 此函式預計不會直接暴露給使用者，而是最終可能通過某些更受約束的 API 暴露。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn transmute_unchecked<Src, Dst>(src: Src) -> Dst;

/// 若作為 `T` 給出的實際型別需要 drop 膠水，則回傳 `true`；
/// 若為 `T` 提供的實際型別實作了 `Copy`，則回傳 `false`。
///
/// 若實際型別既不需要 drop 膠水也不實作 `Copy`，則此函式的回傳值未指定。
///
/// 請注意，與大多數內建函式不同，此函式只能在編譯期呼叫，
/// 因為後端沒有其實作。唯一的呼叫者（其穩定版本）將此內建函式的呼叫包裝在 `const` 區塊中，
/// 使後端只看到求值後的常數。
///
/// 此內建函式的穩定版本是 [`mem::needs_drop`](crate::mem::needs_drop)。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn needs_drop<T: ?Sized>() -> bool;

/// 計算指標的偏移量。
///
/// 此函式以內建函式的形式實作，以避免與整數之間的相互轉換，
/// 因為這種轉換會丟失別名資訊（aliasing information）。
///
/// 此函式只能與 `Ptr`（作為指向 `Sized` 被指類型的原始指標型別，即 `*mut` 或 `*const`）
/// 以及 `Delta`（作為 `usize` 或 `isize`）一起使用。
/// 任何其他實例化可能會任意地產生錯誤行為，這*不*是編譯器錯誤。
///
/// # 安全性
///
/// 若計算出的偏移量非零，則起始指標和結果指標都必須在分配範圍內或位於分配末尾。
/// 若任一指標超出範圍或發生算術溢位，則此操作是未定義行為。
///
/// 此內建函式的穩定版本是 [`pointer::offset`]。
#[must_use = "returns a new pointer rather than modifying its argument"]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn offset<Ptr: bounds::BuiltinDeref, Delta>(dst: Ptr, offset: Delta) -> Ptr;

/// 計算指標的偏移量，可能發生迴繞（wrapping）。
///
/// 此函式以內建函式的形式實作，以避免與整數之間的相互轉換，
/// 因為這種轉換會抑制某些最佳化。
///
/// # 安全性
///
/// 與 `offset` 內建函式不同，此內建函式不限制結果指標必須指向已分配物件的內部或末尾，
/// 並且使用二補數算術進行迴繞。結果值不一定可用於實際的記憶體存取。
///
/// 此內建函式的穩定版本是 [`pointer::wrapping_offset`]。
#[must_use = "returns a new pointer rather than modifying its argument"]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn arith_offset<T>(dst: *const T, offset: isize) -> *const T;

/// 投影到 `slice_ptr` 的第 `index` 個元素，使用與提供切片相同類型的指標——
/// 即 `&mut [T] → &mut T`、`&[T] → &T`、
/// `*mut [T] → *mut T` 或 `*const [T] → *const T`——不進行邊界檢查。
///
/// 此函式通過 `<usize as SliceIndex>::get(_unchecked)(_mut)` 暴露，
/// 並不打算在其他地方使用。
///
/// 在 MIR 中根據涉及的型別展開為 `{&, &mut, &raw const, &raw mut} (*slice_ptr)[index]`，
/// 因此不需要後端支援。
///
/// # 安全性
///
/// - `index < PtrMetadata(slice_ptr)`，因此索引在切片範圍內
/// - 結果偏移量在分配範圍內，對於參考這始終成立，但對於指標需要手動維護
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn slice_get_unchecked<
    ItemPtr: bounds::ChangePointee<[T], Pointee = T, Output = SlicePtr>,
    SlicePtr,
    T,
>(
    slice_ptr: SlicePtr,
    index: usize,
) -> ItemPtr;

/// 根據遮罩（mask）遮蔽指標的位元。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 建議改用 [`pointer::mask`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub fn ptr_mask<T>(ptr: *const T, mask: usize) -> *const T;

/// 等同於適當的 `llvm.memcpy.p0i8.0i8.*` 內建函式，
/// 大小為 `count` * `size_of::<T>()`，對齊方式為 `align_of::<T>()`。
///
/// 此內建函式沒有穩定的對應版本。
/// # 安全性
///
/// 安全性要求與 [`copy_nonoverlapping`] 一致，
/// 但讀取和寫入行為是揮發性的，
/// 這意味著除非 `_count` 或 `size_of::<T>()` 等於零，否則不會被最佳化掉。
///
/// [`copy_nonoverlapping`]: ptr::copy_nonoverlapping
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn volatile_copy_nonoverlapping_memory<T>(dst: *mut T, src: *const T, count: usize);
/// 等同於適當的 `llvm.memmove.p0i8.0i8.*` 內建函式，
/// 大小為 `count * size_of::<T>()`，對齊方式為 `align_of::<T>()`。
///
/// 揮發性參數設為 `true`，因此除非大小等於零，否則不會被最佳化掉。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn volatile_copy_memory<T>(dst: *mut T, src: *const T, count: usize);
/// 等同於適當的 `llvm.memset.p0i8.*` 內建函式，
/// 大小為 `count * size_of::<T>()`，對齊方式為 `align_of::<T>()`。
///
/// 此內建函式沒有穩定的對應版本。
/// # 安全性
///
/// 安全性要求與 [`write_bytes`] 一致，但寫入行為是揮發性的，
/// 這意味著除非 `_count` 或 `size_of::<T>()` 等於零，否則不會被最佳化掉。
///
/// [`write_bytes`]: ptr::write_bytes
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn volatile_set_memory<T>(dst: *mut T, val: u8, count: usize);

/// 從 `src` 指標執行揮發性讀取。
///
/// 此內建函式的穩定版本是 [`core::ptr::read_volatile`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn volatile_load<T>(src: *const T) -> T;
/// 對 `dst` 指標執行揮發性寫入。
///
/// 此內建函式的穩定版本是 [`core::ptr::write_volatile`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn volatile_store<T>(dst: *mut T, val: T);

/// 從 `src` 指標執行揮發性讀取。
/// 指標不需要對齊。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
#[rustc_diagnostic_item = "intrinsics_unaligned_volatile_load"]
pub unsafe fn unaligned_volatile_load<T>(src: *const T) -> T;
/// 對 `dst` 指標執行揮發性寫入。
/// 指標不需要對齊。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
#[rustc_diagnostic_item = "intrinsics_unaligned_volatile_store"]
pub unsafe fn unaligned_volatile_store<T>(dst: *mut T, val: T);

/// 回傳 `f16` 的平方根。
///
/// 此內建函式的穩定版本是
/// [`f16::sqrt`](../../std/primitive.f16.html#method.sqrt)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sqrtf16(x: f16) -> f16;
/// 回傳 `f32` 的平方根。
///
/// 此內建函式的穩定版本是
/// [`f32::sqrt`](../../std/primitive.f32.html#method.sqrt)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sqrtf32(x: f32) -> f32;
/// 回傳 `f64` 的平方根。
///
/// 此內建函式的穩定版本是
/// [`f64::sqrt`](../../std/primitive.f64.html#method.sqrt)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sqrtf64(x: f64) -> f64;
/// 回傳 `f128` 的平方根。
///
/// 此內建函式的穩定版本是
/// [`f128::sqrt`](../../std/primitive.f128.html#method.sqrt)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sqrtf128(x: f128) -> f128;

/// 將 `f16` 提升至整數次方。
///
/// 此內建函式的穩定版本是
/// [`f16::powi`](../../std/primitive.f16.html#method.powi)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn powif16(a: f16, x: i32) -> f16;
/// 將 `f32` 提升至整數次方。
///
/// 此內建函式的穩定版本是
/// [`f32::powi`](../../std/primitive.f32.html#method.powi)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn powif32(a: f32, x: i32) -> f32;
/// 將 `f64` 提升至整數次方。
///
/// 此內建函式的穩定版本是
/// [`f64::powi`](../../std/primitive.f64.html#method.powi)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn powif64(a: f64, x: i32) -> f64;
/// 將 `f128` 提升至整數次方。
///
/// 此內建函式的穩定版本是
/// [`f128::powi`](../../std/primitive.f128.html#method.powi)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn powif128(a: f128, x: i32) -> f128;

/// 回傳 `f16` 的正弦值。
///
/// 此內建函式的穩定版本是
/// [`f16::sin`](../../std/primitive.f16.html#method.sin)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sinf16(x: f16) -> f16;
/// 回傳 `f32` 的正弦值。
///
/// 此內建函式的穩定版本是
/// [`f32::sin`](../../std/primitive.f32.html#method.sin)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sinf32(x: f32) -> f32;
/// 回傳 `f64` 的正弦值。
///
/// 此內建函式的穩定版本是
/// [`f64::sin`](../../std/primitive.f64.html#method.sin)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sinf64(x: f64) -> f64;
/// 回傳 `f128` 的正弦值。
///
/// 此內建函式的穩定版本是
/// [`f128::sin`](../../std/primitive.f128.html#method.sin)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn sinf128(x: f128) -> f128;

/// 回傳 `f16` 的餘弦值。
///
/// 此內建函式的穩定版本是
/// [`f16::cos`](../../std/primitive.f16.html#method.cos)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn cosf16(x: f16) -> f16;
/// 回傳 `f32` 的餘弦值。
///
/// 此內建函式的穩定版本是
/// [`f32::cos`](../../std/primitive.f32.html#method.cos)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn cosf32(x: f32) -> f32;
/// 回傳 `f64` 的餘弦值。
///
/// 此內建函式的穩定版本是
/// [`f64::cos`](../../std/primitive.f64.html#method.cos)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn cosf64(x: f64) -> f64;
/// 回傳 `f128` 的餘弦值。
///
/// 此內建函式的穩定版本是
/// [`f128::cos`](../../std/primitive.f128.html#method.cos)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn cosf128(x: f128) -> f128;

/// 將 `f16` 提升至 `f16` 次方。
///
/// 此內建函式的穩定版本是
/// [`f16::powf`](../../std/primitive.f16.html#method.powf)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn powf16(a: f16, x: f16) -> f16;
/// 將 `f32` 提升至 `f32` 次方。
///
/// 此內建函式的穩定版本是
/// [`f32::powf`](../../std/primitive.f32.html#method.powf)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn powf32(a: f32, x: f32) -> f32;
/// 將 `f64` 提升至 `f64` 次方。
///
/// 此內建函式的穩定版本是
/// [`f64::powf`](../../std/primitive.f64.html#method.powf)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn powf64(a: f64, x: f64) -> f64;
/// 將 `f128` 提升至 `f128` 次方。
///
/// 此內建函式的穩定版本是
/// [`f128::powf`](../../std/primitive.f128.html#method.powf)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn powf128(a: f128, x: f128) -> f128;

/// 回傳 `f16` 的指數（e^x）。
///
/// 此內建函式的穩定版本是
/// [`f16::exp`](../../std/primitive.f16.html#method.exp)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn expf16(x: f16) -> f16;
/// 回傳 `f32` 的指數（e^x）。
///
/// 此內建函式的穩定版本是
/// [`f32::exp`](../../std/primitive.f32.html#method.exp)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn expf32(x: f32) -> f32;
/// 回傳 `f64` 的指數（e^x）。
///
/// 此內建函式的穩定版本是
/// [`f64::exp`](../../std/primitive.f64.html#method.exp)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn expf64(x: f64) -> f64;
/// 回傳 `f128` 的指數（e^x）。
///
/// 此內建函式的穩定版本是
/// [`f128::exp`](../../std/primitive.f128.html#method.exp)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn expf128(x: f128) -> f128;

/// 回傳 2 的 `f16` 次方。
///
/// 此內建函式的穩定版本是
/// [`f16::exp2`](../../std/primitive.f16.html#method.exp2)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn exp2f16(x: f16) -> f16;
/// 回傳 2 的 `f32` 次方。
///
/// 此內建函式的穩定版本是
/// [`f32::exp2`](../../std/primitive.f32.html#method.exp2)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn exp2f32(x: f32) -> f32;
/// 回傳 2 的 `f64` 次方。
///
/// 此內建函式的穩定版本是
/// [`f64::exp2`](../../std/primitive.f64.html#method.exp2)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn exp2f64(x: f64) -> f64;
/// 回傳 2 的 `f128` 次方。
///
/// 此內建函式的穩定版本是
/// [`f128::exp2`](../../std/primitive.f128.html#method.exp2)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn exp2f128(x: f128) -> f128;

/// 回傳 `f16` 的自然對數。
///
/// 此內建函式的穩定版本是
/// [`f16::ln`](../../std/primitive.f16.html#method.ln)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn logf16(x: f16) -> f16;
/// 回傳 `f32` 的自然對數。
///
/// 此內建函式的穩定版本是
/// [`f32::ln`](../../std/primitive.f32.html#method.ln)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn logf32(x: f32) -> f32;
/// 回傳 `f64` 的自然對數。
///
/// 此內建函式的穩定版本是
/// [`f64::ln`](../../std/primitive.f64.html#method.ln)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn logf64(x: f64) -> f64;
/// 回傳 `f128` 的自然對數。
///
/// 此內建函式的穩定版本是
/// [`f128::ln`](../../std/primitive.f128.html#method.ln)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn logf128(x: f128) -> f128;

/// 回傳 `f16` 的以 10 為底的對數。
///
/// 此內建函式的穩定版本是
/// [`f16::log10`](../../std/primitive.f16.html#method.log10)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn log10f16(x: f16) -> f16;
/// 回傳 `f32` 的以 10 為底的對數。
///
/// 此內建函式的穩定版本是
/// [`f32::log10`](../../std/primitive.f32.html#method.log10)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn log10f32(x: f32) -> f32;
/// 回傳 `f64` 的以 10 為底的對數。
///
/// 此內建函式的穩定版本是
/// [`f64::log10`](../../std/primitive.f64.html#method.log10)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn log10f64(x: f64) -> f64;
/// 回傳 `f128` 的以 10 為底的對數。
///
/// 此內建函式的穩定版本是
/// [`f128::log10`](../../std/primitive.f128.html#method.log10)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn log10f128(x: f128) -> f128;

/// 回傳 `f16` 的以 2 為底的對數。
///
/// 此內建函式的穩定版本是
/// [`f16::log2`](../../std/primitive.f16.html#method.log2)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn log2f16(x: f16) -> f16;
/// 回傳 `f32` 的以 2 為底的對數。
///
/// 此內建函式的穩定版本是
/// [`f32::log2`](../../std/primitive.f32.html#method.log2)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn log2f32(x: f32) -> f32;
/// 回傳 `f64` 的以 2 為底的對數。
///
/// 此內建函式的穩定版本是
/// [`f64::log2`](../../std/primitive.f64.html#method.log2)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn log2f64(x: f64) -> f64;
/// 回傳 `f128` 的以 2 為底的對數。
///
/// 此內建函式的穩定版本是
/// [`f128::log2`](../../std/primitive.f128.html#method.log2)
#[rustc_intrinsic]
#[rustc_nounwind]
pub fn log2f128(x: f128) -> f128;

/// 回傳 `f16` 值的 `a * b + c`。
///
/// 此內建函式的穩定版本是
/// [`f16::mul_add`](../../std/primitive.f16.html#method.mul_add)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn fmaf16(a: f16, b: f16, c: f16) -> f16;
/// 回傳 `f32` 值的 `a * b + c`。
///
/// 此內建函式的穩定版本是
/// [`f32::mul_add`](../../std/primitive.f32.html#method.mul_add)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn fmaf32(a: f32, b: f32, c: f32) -> f32;
/// 回傳 `f64` 值的 `a * b + c`。
///
/// 此內建函式的穩定版本是
/// [`f64::mul_add`](../../std/primitive.f64.html#method.mul_add)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn fmaf64(a: f64, b: f64, c: f64) -> f64;
/// 回傳 `f128` 值的 `a * b + c`。
///
/// 此內建函式的穩定版本是
/// [`f128::mul_add`](../../std/primitive.f128.html#method.mul_add)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn fmaf128(a: f128, b: f128, c: f128) -> f128;

/// 回傳 `f16` 值的 `a * b + c`，非確定性地執行
/// 融合乘加（fused multiply-add）或兩個帶中間結果捨入的操作。
///
/// 若程式碼產生器判斷目標指令集支援融合操作，且融合操作比等效的獨立乘法和加法指令對更高效，
/// 則該操作為融合操作。是否選擇融合操作是未指定的，可能取決於最佳化級別和上下文等因素。
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn fmuladdf16(a: f16, b: f16, c: f16) -> f16;
/// 回傳 `f32` 值的 `a * b + c`，非確定性地執行
/// 融合乘加（fused multiply-add）或兩個帶中間結果捨入的操作。
///
/// 若程式碼產生器判斷目標指令集支援融合操作，且融合操作比等效的獨立乘法和加法指令對更高效，
/// 則該操作為融合操作。是否選擇融合操作是未指定的，可能取決於最佳化級別和上下文等因素。
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn fmuladdf32(a: f32, b: f32, c: f32) -> f32;
/// 回傳 `f64` 值的 `a * b + c`，非確定性地執行
/// 融合乘加（fused multiply-add）或兩個帶中間結果捨入的操作。
///
/// 若程式碼產生器判斷目標指令集支援融合操作，且融合操作比等效的獨立乘法和加法指令對更高效，
/// 則該操作為融合操作。是否選擇融合操作是未指定的，可能取決於最佳化級別和上下文等因素。
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn fmuladdf64(a: f64, b: f64, c: f64) -> f64;
/// 回傳 `f128` 值的 `a * b + c`，非確定性地執行
/// 融合乘加（fused multiply-add）或兩個帶中間結果捨入的操作。
///
/// 若程式碼產生器判斷目標指令集支援融合操作，且融合操作比等效的獨立乘法和加法指令對更高效，
/// 則該操作為融合操作。是否選擇融合操作是未指定的，可能取決於最佳化級別和上下文等因素。
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn fmuladdf128(a: f128, b: f128, c: f128) -> f128;

/// 回傳小於或等於 `f16` 的最大整數。
///
/// 此內建函式的穩定版本是
/// [`f16::floor`](../../std/primitive.f16.html#method.floor)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn floorf16(x: f16) -> f16;
/// 回傳小於或等於 `f32` 的最大整數。
///
/// 此內建函式的穩定版本是
/// [`f32::floor`](../../std/primitive.f32.html#method.floor)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn floorf32(x: f32) -> f32;
/// 回傳小於或等於 `f64` 的最大整數。
///
/// 此內建函式的穩定版本是
/// [`f64::floor`](../../std/primitive.f64.html#method.floor)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn floorf64(x: f64) -> f64;
/// 回傳小於或等於 `f128` 的最大整數。
///
/// 此內建函式的穩定版本是
/// [`f128::floor`](../../std/primitive.f128.html#method.floor)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn floorf128(x: f128) -> f128;

/// 回傳大於或等於 `f16` 的最小整數。
///
/// 此內建函式的穩定版本是
/// [`f16::ceil`](../../std/primitive.f16.html#method.ceil)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn ceilf16(x: f16) -> f16;
/// 回傳大於或等於 `f32` 的最小整數。
///
/// 此內建函式的穩定版本是
/// [`f32::ceil`](../../std/primitive.f32.html#method.ceil)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn ceilf32(x: f32) -> f32;
/// 回傳大於或等於 `f64` 的最小整數。
///
/// 此內建函式的穩定版本是
/// [`f64::ceil`](../../std/primitive.f64.html#method.ceil)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn ceilf64(x: f64) -> f64;
/// 回傳大於或等於 `f128` 的最小整數。
///
/// 此內建函式的穩定版本是
/// [`f128::ceil`](../../std/primitive.f128.html#method.ceil)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn ceilf128(x: f128) -> f128;

/// 回傳 `f16` 的整數部分。
///
/// 此內建函式的穩定版本是
/// [`f16::trunc`](../../std/primitive.f16.html#method.trunc)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn truncf16(x: f16) -> f16;
/// 回傳 `f32` 的整數部分。
///
/// 此內建函式的穩定版本是
/// [`f32::trunc`](../../std/primitive.f32.html#method.trunc)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn truncf32(x: f32) -> f32;
/// 回傳 `f64` 的整數部分。
///
/// 此內建函式的穩定版本是
/// [`f64::trunc`](../../std/primitive.f64.html#method.trunc)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn truncf64(x: f64) -> f64;
/// 回傳 `f128` 的整數部分。
///
/// 此內建函式的穩定版本是
/// [`f128::trunc`](../../std/primitive.f128.html#method.trunc)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn truncf128(x: f128) -> f128;

/// 回傳最接近 `f16` 的整數。對於中間值（半途情況），捨入至最低有效位為偶數的數。
///
/// 此內建函式的穩定版本是
/// [`f16::round_ties_even`](../../std/primitive.f16.html#method.round_ties_even)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn round_ties_even_f16(x: f16) -> f16;

/// 回傳最接近 `f32` 的整數。對於中間值（半途情況），捨入至最低有效位為偶數的數。
///
/// 此內建函式的穩定版本是
/// [`f32::round_ties_even`](../../std/primitive.f32.html#method.round_ties_even)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn round_ties_even_f32(x: f32) -> f32;

/// 回傳最接近 `f64` 的整數。對於中間值（半途情況），捨入至最低有效位為偶數的數。
///
/// 此內建函式的穩定版本是
/// [`f64::round_ties_even`](../../std/primitive.f64.html#method.round_ties_even)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn round_ties_even_f64(x: f64) -> f64;

/// 回傳最接近 `f128` 的整數。對於中間值（半途情況），捨入至最低有效位為偶數的數。
///
/// 此內建函式的穩定版本是
/// [`f128::round_ties_even`](../../std/primitive.f128.html#method.round_ties_even)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn round_ties_even_f128(x: f128) -> f128;

/// 回傳最接近 `f16` 的整數。對於中間值（半途情況），遠離零捨入。
///
/// 此內建函式的穩定版本是
/// [`f16::round`](../../std/primitive.f16.html#method.round)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn roundf16(x: f16) -> f16;
/// 回傳最接近 `f32` 的整數。對於中間值（半途情況），遠離零捨入。
///
/// 此內建函式的穩定版本是
/// [`f32::round`](../../std/primitive.f32.html#method.round)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn roundf32(x: f32) -> f32;
/// 回傳最接近 `f64` 的整數。對於中間值（半途情況），遠離零捨入。
///
/// 此內建函式的穩定版本是
/// [`f64::round`](../../std/primitive.f64.html#method.round)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn roundf64(x: f64) -> f64;
/// 回傳最接近 `f128` 的整數。對於中間值（半途情況），遠離零捨入。
///
/// 此內建函式的穩定版本是
/// [`f128::round`](../../std/primitive.f128.html#method.round)
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[rustc_nounwind]
pub const fn roundf128(x: f128) -> f128;

/// 浮點加法，允許基於代數規則的最佳化。
/// 要求操作的輸入和輸出是有限的（finite），否則會產生未定義行為。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn fadd_fast<T: Copy>(a: T, b: T) -> T;

/// 浮點減法，允許基於代數規則的最佳化。
/// 要求操作的輸入和輸出是有限的（finite），否則會產生未定義行為。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn fsub_fast<T: Copy>(a: T, b: T) -> T;

/// 浮點乘法，允許基於代數規則的最佳化。
/// 要求操作的輸入和輸出是有限的（finite），否則會產生未定義行為。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn fmul_fast<T: Copy>(a: T, b: T) -> T;

/// 浮點除法，允許基於代數規則的最佳化。
/// 要求操作的輸入和輸出是有限的（finite），否則會產生未定義行為。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn fdiv_fast<T: Copy>(a: T, b: T) -> T;

/// 浮點取餘，允許基於代數規則的最佳化。
/// 要求操作的輸入和輸出是有限的（finite），否則會產生未定義行為。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn frem_fast<T: Copy>(a: T, b: T) -> T;

/// 使用 LLVM 的 fptoui/fptosi 進行轉換，對於超出範圍的值可能回傳 undef
/// (<https://github.com/rust-lang/rust/issues/10184>)
///
/// 穩定版本為 [`f32::to_int_unchecked`] 和 [`f64::to_int_unchecked`]。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn float_to_int_unchecked<Float: Copy, Int: Copy>(value: Float) -> Int;

/// 浮點加法，允許基於代數規則的最佳化。
///
/// 穩定版本為 [`f16::algebraic_add`]、[`f32::algebraic_add`]、[`f64::algebraic_add`] 和 [`f128::algebraic_add`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn fadd_algebraic<T: Copy>(a: T, b: T) -> T;

/// 浮點減法，允許基於代數規則的最佳化。
///
/// 穩定版本為 [`f16::algebraic_sub`]、[`f32::algebraic_sub`]、[`f64::algebraic_sub`] 和 [`f128::algebraic_sub`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn fsub_algebraic<T: Copy>(a: T, b: T) -> T;

/// 浮點乘法，允許基於代數規則的最佳化。
///
/// 穩定版本為 [`f16::algebraic_mul`]、[`f32::algebraic_mul`]、[`f64::algebraic_mul`] 和 [`f128::algebraic_mul`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn fmul_algebraic<T: Copy>(a: T, b: T) -> T;

/// 浮點除法，允許基於代數規則的最佳化。
///
/// 穩定版本為 [`f16::algebraic_div`]、[`f32::algebraic_div`]、[`f64::algebraic_div`] 和 [`f128::algebraic_div`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn fdiv_algebraic<T: Copy>(a: T, b: T) -> T;

/// 浮點取餘，允許基於代數規則的最佳化。
///
/// 穩定版本為 [`f16::algebraic_rem`]、[`f32::algebraic_rem`]、[`f64::algebraic_rem`] 和 [`f128::algebraic_rem`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn frem_algebraic<T: Copy>(a: T, b: T) -> T;

/// 回傳整數型別 `T` 中設定位元（1 的位元）的數量。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `count_ones` 方法使用。例如，
/// [`u32::count_ones`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn ctpop<T: Copy>(x: T) -> u32;

/// 回傳整數型別 `T` 中前導未設定位元（零）的數量。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `leading_zeros` 方法使用。例如，
/// [`u32::leading_zeros`]
///
/// # 範例
///
/// ```
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
///
/// use std::intrinsics::ctlz;
///
/// let x = 0b0001_1100_u8;
/// let num_leading = ctlz(x);
/// assert_eq!(num_leading, 3);
/// ```
///
/// 當 `x` 的值為 `0` 時，將回傳 `T` 的位元寬度。
///
/// ```
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
///
/// use std::intrinsics::ctlz;
///
/// let x = 0u16;
/// let num_leading = ctlz(x);
/// assert_eq!(num_leading, 16);
/// ```
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn ctlz<T: Copy>(x: T) -> u32;

/// 類似 `ctlz`，但額外不安全，因為當 `x` 的值為 `0` 時會回傳 `undef`。
///
/// 此內建函式沒有穩定的對應版本。
///
/// # 範例
///
/// ```
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
///
/// use std::intrinsics::ctlz_nonzero;
///
/// let x = 0b0001_1100_u8;
/// let num_leading = unsafe { ctlz_nonzero(x) };
/// assert_eq!(num_leading, 3);
/// ```
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn ctlz_nonzero<T: Copy>(x: T) -> u32;

/// 回傳整數型別 `T` 中尾隨未設定位元（零）的數量。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `trailing_zeros` 方法使用。例如，
/// [`u32::trailing_zeros`]
///
/// # 範例
///
/// ```
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
///
/// use std::intrinsics::cttz;
///
/// let x = 0b0011_1000_u8;
/// let num_trailing = cttz(x);
/// assert_eq!(num_trailing, 3);
/// ```
///
/// 當 `x` 的值為 `0` 時，將回傳 `T` 的位元寬度：
///
/// ```
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
///
/// use std::intrinsics::cttz;
///
/// let x = 0u16;
/// let num_trailing = cttz(x);
/// assert_eq!(num_trailing, 16);
/// ```
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn cttz<T: Copy>(x: T) -> u32;

/// 類似 `cttz`，但額外不安全，因為當 `x` 的值為 `0` 時會回傳 `undef`。
///
/// 此內建函式沒有穩定的對應版本。
///
/// # 範例
///
/// ```
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
///
/// use std::intrinsics::cttz_nonzero;
///
/// let x = 0b0011_1000_u8;
/// let num_trailing = unsafe { cttz_nonzero(x) };
/// assert_eq!(num_trailing, 3);
/// ```
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn cttz_nonzero<T: Copy>(x: T) -> u32;

/// 反轉整數型別 `T` 中的位元組。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `swap_bytes` 方法使用。例如，
/// [`u32::swap_bytes`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn bswap<T: Copy>(x: T) -> T;

/// 反轉整數型別 `T` 中的位元。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `reverse_bits` 方法使用。例如，
/// [`u32::reverse_bits`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn bitreverse<T: Copy>(x: T) -> T;

/// 對兩個參數進行三路比較，
/// 這兩個參數必須是字元或整數（有號或無號）型別。
///
/// 最初加入此函式是因為它大大簡化了 `cmp` 實作中的 MIR，
/// 後來 LLVM 20 也為其加入了後端內建函式。
///
/// 此內建函式的穩定版本是 [`Ord::cmp`]。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn three_way_compare<T: Copy>(lhs: T, rhss: T) -> crate::cmp::Ordering;

/// 合併兩個沒有共同位元的值。
///
/// 這允許後端根據特定目標架構更容易實作的方式，將其實作為 `a + b` *或* `a | b`。
///
/// # 安全性
///
/// 要求 `(a & b) == 0`，或等價地 `(a | b) == (a + b)`。
///
/// 否則會立即產生未定義行為。
#[rustc_const_unstable(feature = "disjoint_bitor", issue = "135758")]
#[rustc_nounwind]
#[rustc_intrinsic]
#[track_caller]
#[miri::intrinsic_fallback_is_spec] // the fallbacks all `assume` to tell Miri
pub const unsafe fn disjoint_bitor<T: [const] fallback::DisjointBitOr>(a: T, b: T) -> T {
    // SAFETY: same preconditions as this function.
    unsafe { fallback::DisjointBitOr::disjoint_bitor(a, b) }
}

/// 執行有檢查的整數加法。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `overflowing_add` 方法使用。例如，
/// [`u32::overflowing_add`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn add_with_overflow<T: Copy>(x: T, y: T) -> (T, bool);

/// 執行有檢查的整數減法。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `overflowing_sub` 方法使用。例如，
/// [`u32::overflowing_sub`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn sub_with_overflow<T: Copy>(x: T, y: T) -> (T, bool);

/// 執行有檢查的整數乘法。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `overflowing_mul` 方法使用。例如，
/// [`u32::overflowing_mul`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn mul_with_overflow<T: Copy>(x: T, y: T) -> (T, bool);

/// 執行帶進位的全寬乘加運算：
/// `multiplier * multiplicand + addend + carry`。
///
/// 此操作不會溢位。對於 `uN`：
///    MAX * MAX + MAX + MAX
/// => (2ⁿ-1) × (2ⁿ-1) + (2ⁿ-1) + (2ⁿ-1)
/// => (2²ⁿ - 2ⁿ⁺¹ + 1) + (2ⁿ⁺¹ - 2)
/// => 2²ⁿ - 1
///
/// 對於 `iN`，上界為 MIN * MIN + MAX + MAX => 2²ⁿ⁻² + 2ⁿ - 2，
/// 下界為 MAX * MIN + MIN + MIN => -2²ⁿ⁻² - 2ⁿ + 2ⁿ⁺¹。
///
/// 目前此函式僅支援無號整數，不支援有號整數。
/// 此內建函式的穩定版本可在整數上使用。
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_const_unstable(feature = "const_carrying_mul_add", issue = "85532")]
#[rustc_nounwind]
#[rustc_intrinsic]
#[miri::intrinsic_fallback_is_spec]
pub const fn carrying_mul_add<T: [const] fallback::CarryingMulAdd<Unsigned = U>, U>(
    multiplier: T,
    multiplicand: T,
    addend: T,
    carry: T,
) -> (U, T) {
    multiplier.carrying_mul_add(multiplicand, addend, carry)
}

/// 執行精確除法，當 `x % y != 0`、`y == 0` 或 `x == T::MIN && y == -1` 時會產生未定義行為。
///
/// 此內建函式沒有穩定的對應版本。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn exact_div<T: Copy>(x: T, y: T) -> T;

/// 執行無檢查除法，當 `y == 0` 或 `x == T::MIN && y == -1` 時會產生未定義行為。
///
/// 此內建函式的安全包裝器可透過整數基本型別的 `checked_div` 方法使用。例如，
/// [`u32::checked_div`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn unchecked_div<T: Copy>(x: T, y: T) -> T;
/// 回傳無檢查除法的餘數，當 `y == 0` 或 `x == T::MIN && y == -1` 時會產生未定義行為。
///
/// 此內建函式的安全包裝器可透過整數基本型別的 `checked_rem` 方法使用。例如，
/// [`u32::checked_rem`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn unchecked_rem<T: Copy>(x: T, y: T) -> T;

/// 執行無檢查左移，當 `y < 0` 或 `y >= N`（其中 N 是 T 的位元寬度）時會產生未定義行為。
///
/// 此內建函式的安全包裝器可透過整數基本型別的 `checked_shl` 方法使用。例如，
/// [`u32::checked_shl`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn unchecked_shl<T: Copy, U: Copy>(x: T, y: U) -> T;
/// 執行無檢查右移，當 `y < 0` 或 `y >= N`（其中 N 是 T 的位元寬度）時會產生未定義行為。
///
/// 此內建函式的安全包裝器可透過整數基本型別的 `checked_shr` 方法使用。例如，
/// [`u32::checked_shr`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn unchecked_shr<T: Copy, U: Copy>(x: T, y: U) -> T;

/// 回傳無檢查加法的結果，當 `x + y > T::MAX` 或 `x + y < T::MIN` 時會產生未定義行為。
///
/// 此內建函式的穩定版本是各種整數型別上的 `unchecked_add`，例如 [`u16::unchecked_add`] 和 [`i64::unchecked_add`]。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn unchecked_add<T: Copy>(x: T, y: T) -> T;

/// 回傳無檢查減法的結果，當 `x - y > T::MAX` 或 `x - y < T::MIN` 時會產生未定義行為。
///
/// 此內建函式的穩定版本是各種整數型別上的 `unchecked_sub`，例如 [`u16::unchecked_sub`] 和 [`i64::unchecked_sub`]。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn unchecked_sub<T: Copy>(x: T, y: T) -> T;

/// 回傳無檢查乘法的結果，當 `x * y > T::MAX` 或 `x * y < T::MIN` 時會產生未定義行為。
///
/// 此內建函式的穩定版本是各種整數型別上的 `unchecked_mul`，例如 [`u16::unchecked_mul`] 和 [`i64::unchecked_mul`]。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn unchecked_mul<T: Copy>(x: T, y: T) -> T;

/// 執行循環左移。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `rotate_left` 方法使用。例如，
/// [`u32::rotate_left`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
#[rustc_allow_const_fn_unstable(const_trait_impl, funnel_shifts)]
#[miri::intrinsic_fallback_is_spec]
pub const fn rotate_left<T: [const] fallback::FunnelShift>(x: T, shift: u32) -> T {
    // Make sure to call the intrinsic for `funnel_shl`, not the fallback impl.
    // SAFETY: we modulo `shift` so that the result is definitely less than the size of
    // `T` in bits.
    unsafe { unchecked_funnel_shl(x, x, shift % (mem::size_of::<T>() as u32 * 8)) }
}

/// 執行循環右移。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `rotate_right` 方法使用。例如，
/// [`u32::rotate_right`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
#[rustc_allow_const_fn_unstable(const_trait_impl, funnel_shifts)]
#[miri::intrinsic_fallback_is_spec]
pub const fn rotate_right<T: [const] fallback::FunnelShift>(x: T, shift: u32) -> T {
    // Make sure to call the intrinsic for `funnel_shr`, not the fallback impl.
    // SAFETY: we modulo `shift` so that the result is definitely less than the size of
    // `T` in bits.
    unsafe { unchecked_funnel_shr(x, x, shift % (mem::size_of::<T>() as u32 * 8)) }
}

/// 回傳 (a + b) mod 2<sup>N</sup>，其中 N 是 T 的位元寬度。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `wrapping_add` 方法使用。例如，
/// [`u32::wrapping_add`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn wrapping_add<T: Copy>(a: T, b: T) -> T;
/// 回傳 (a - b) mod 2<sup>N</sup>，其中 N 是 T 的位元寬度。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `wrapping_sub` 方法使用。例如，
/// [`u32::wrapping_sub`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn wrapping_sub<T: Copy>(a: T, b: T) -> T;
/// 回傳 (a * b) mod 2<sup>N</sup>，其中 N 是 T 的位元寬度。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `wrapping_mul` 方法使用。例如，
/// [`u32::wrapping_mul`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn wrapping_mul<T: Copy>(a: T, b: T) -> T;

/// 計算 `a + b`，在數值邊界處飽和（saturating）。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `saturating_add` 方法使用。例如，
/// [`u32::saturating_add`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn saturating_add<T: Copy>(a: T, b: T) -> T;
/// 計算 `a - b`，在數值邊界處飽和（saturating）。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本可透過整數基本型別的 `saturating_sub` 方法使用。例如，
/// [`u32::saturating_sub`]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn saturating_sub<T: Copy>(a: T, b: T) -> T;

/// 漏斗左移（Funnel Shift left）。
///
/// 將 `a` 和 `b` 串接（`a` 在最高有效半部），
/// 建立一個寬度為原本兩倍的整數。然後將此整數左移 `shift` 位，
/// 並提取最高有效半部。若 `a` 和 `b` 相同，此操作等同於循環左移。
///
/// 若 `shift` 大於或等於 `T` 的位元大小，則為未定義行為。
///
/// 此內建函式的安全版本可透過整數基本型別的 `funnel_shl` 方法使用。例如，[`u32::funnel_shl`]。
#[rustc_intrinsic]
#[rustc_nounwind]
#[rustc_const_unstable(feature = "funnel_shifts", issue = "145686")]
#[unstable(feature = "funnel_shifts", issue = "145686")]
#[track_caller]
#[miri::intrinsic_fallback_is_spec]
pub const unsafe fn unchecked_funnel_shl<T: [const] fallback::FunnelShift>(
    a: T,
    b: T,
    shift: u32,
) -> T {
    // SAFETY: caller ensures that `shift` is in-range
    unsafe { a.unchecked_funnel_shl(b, shift) }
}

/// 漏斗右移（Funnel Shift right）。
///
/// 將 `a` 和 `b` 串接（`a` 在最高有效半部），
/// 建立一個寬度為原本兩倍的整數。然後將此整數右移 `shift` 位（對 `T` 的位元大小取模），
/// 並提取最低有效半部。若 `a` 和 `b` 相同，此操作等同於循環右移。
///
/// 若 `shift` 大於或等於 `T` 的位元大小，則為未定義行為。
///
/// 此內建函式的更安全版本可透過整數基本型別的 `funnel_shr` 方法使用。例如，[`u32::funnel_shr`]
#[rustc_intrinsic]
#[rustc_nounwind]
#[rustc_const_unstable(feature = "funnel_shifts", issue = "145686")]
#[unstable(feature = "funnel_shifts", issue = "145686")]
#[track_caller]
#[miri::intrinsic_fallback_is_spec]
pub const unsafe fn unchecked_funnel_shr<T: [const] fallback::FunnelShift>(
    a: T,
    b: T,
    shift: u32,
) -> T {
    // SAFETY: caller ensures that `shift` is in-range
    unsafe { a.unchecked_funnel_shr(b, shift) }
}

/// 這是 [`crate::ptr::read`] 的實作細節，不應在其他任何地方使用。
/// 關於此函式存在的原因，請參見其注釋。
///
/// 此內建函式*只能*在指標是不帶投影（projection）的局部變數時呼叫
/// （`read_via_copy(ptr)`，而非 `read_via_copy(*ptr)`），
/// 以便它能輕易地遵守運算元中解參考的執行時 MIR 規則。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn read_via_copy<T>(ptr: *const T) -> T;

/// 這是 [`crate::ptr::write`] 的實作細節，不應在其他任何地方使用。
/// 關於此函式存在的原因，請參見其注釋。
///
/// 此內建函式*只能*在指標是不帶投影（projection）的局部變數時呼叫
/// （`write_via_move(ptr, x)`，而非 `write_via_move(*ptr, x)`），
/// 以便它能輕易地遵守運算元中解參考的執行時 MIR 規則。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn write_via_move<T>(ptr: *mut T, value: T);

/// 回傳 'v' 中變體的判別值（discriminant）；
/// 若 `T` 沒有判別值，則回傳 `0`。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`core::mem::discriminant`]。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn discriminant_value<T>(v: &T) -> <T as DiscriminantKind>::Discriminant;

/// Rust 用於堆疊展開的「try catch」結構。使用資料指標 `data` 呼叫函式指標 `try_fn`，
/// 若在 `try_fn` 執行期間發生展開，則呼叫 `catch_fn`。
/// 若發生展開且 `catch_fn` 被呼叫，則回傳 `1`；否則回傳 `0`。
///
/// `catch_fn` 不得進行展開。
///
/// 第三個參數是若發生展開（包括 Rust `panic` 和外部展開）時呼叫的函式。
/// 此函式接受資料指標和指向捕獲的目標和執行時特定異常物件的指標。
///
/// 請注意，在外部展開操作的情況下，異常物件資料可能無法從 Rust 中安全使用，
/// 不應通過標準函式庫直接暴露。為防止不安全的存取，
/// 函式庫實作可以中止行程或向使用者呈現不透明的錯誤型別。
///
/// 有關更多資訊，請參見編譯器的原始碼，以及此內建函式的穩定版本 `std::panic::catch_unwind` 的文件。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn catch_unwind(
    _try_fn: fn(*mut u8),
    _data: *mut u8,
    _catch_fn: fn(*mut u8, *mut u8),
) -> i32;

/// 發出 `nontemporal`（非臨時）存儲，給 CPU 一個提示，表示該資料不應保留在快取中。
/// 除效能差異外，這在功能上完全等同於 `ptr.write(val)`。
///
/// 並非所有架構都提供此類操作。例如，x86 不提供：雖然存在 `MOVNT`，
/// 但該操作*不*等同於 `ptr.write(val)`（`MOVNT` 寫入可以以普通寫入不允許的方式重新排序）。
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn nontemporal_store<T>(ptr: *mut T, val: T);

/// 詳情請參見 `<*const T>::offset_from` 的文件。
#[rustc_intrinsic_const_stable_indirect]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn ptr_offset_from<T>(ptr: *const T, base: *const T) -> isize;

/// 詳情請參見 `<*const T>::offset_from_unsigned` 的文件。
#[rustc_nounwind]
#[rustc_intrinsic]
#[rustc_intrinsic_const_stable_indirect]
pub const unsafe fn ptr_offset_from_unsigned<T>(ptr: *const T, base: *const T) -> usize;

/// 詳情請參見 `<*const T>::guaranteed_eq` 的文件。
/// 若結果未知，回傳 `2`。
/// 若指標保證相等，回傳 `1`。
/// 若指標保證不相等，回傳 `0`。
#[rustc_intrinsic]
#[rustc_nounwind]
#[rustc_do_not_const_check]
#[inline]
#[miri::intrinsic_fallback_is_spec]
pub const fn ptr_guaranteed_cmp<T>(ptr: *const T, other: *const T) -> u8 {
    (ptr == other) as u8
}

/// 判斷兩個值的原始位元組是否相等。
///
/// 這對於陣列特別有用，因為它允許直接比較 `i96`，
/// 而不需要為 `[6 x i16]` 強制使用 `alloca`。
///
/// 超過某個後端決定的閾值時，此函式會發出 `memcmp` 呼叫，
/// 類似切片相等性的做法，而不是造成大量程式碼大小。
///
/// 由於此函式是通過比較底層位元組來工作的，實際的 `T` 型別並不特別重要。
/// 它將被用於其大小和對齊，但任何有效性限制將被忽略而非強制執行。
///
/// # 安全性
///
/// 若 `*a` 或 `*b` 中的任何*位元組*未初始化，則呼叫此函式是未定義行為。
/// 請注意，這比*值*完全初始化的標準更嚴格：若 `T` 有填充，則呼叫此內建函式是未定義行為。
///
/// 在編譯期，若 `*a` 或 `*b` 中的任何位元組有來源（provenance），呼叫此函式也是未定義行為。
///
/// （實作允許根據比較結果進行分支，若其輸入中有任何 `undef` 則是未定義行為。）
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn raw_eq<T>(a: &T, b: &T) -> bool;

/// 以無號位元組的字典序比較 `[left, left + bytes)` 和 `[right, right + bytes)`，
/// 若 `left` 較小則回傳負值，若所有位元組匹配則回傳零，若 `left` 較大則回傳正值。
///
/// 這是 `<[u8]>::cmp` 等操作的底層實作，通常會降級為 `memcmp`。
///
/// # 安全性
///
/// `left` 和 `right` 必須各自對 `bytes` 個位元組的讀取[合法][valid]。
///
/// 請注意，這適用於整個範圍，而不僅限於第一個不同的位元組。
/// 這允許可以大塊讀取的最佳化。
///
/// [valid]: crate::ptr#safety
#[rustc_nounwind]
#[rustc_intrinsic]
#[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
pub const unsafe fn compare_bytes(left: *const u8, right: *const u8, bytes: usize) -> i32;

/// 詳情請參見 [`std::hint::black_box`] 的文件。
///
/// [`std::hint::black_box`]: crate::hint::black_box
#[rustc_nounwind]
#[rustc_intrinsic]
#[rustc_intrinsic_const_stable_indirect]
pub const fn black_box<T>(dummy: T) -> T;

/// 根據上下文選擇要呼叫的函式。
///
/// 若此函式在編譯期被求值，則對此內建函式的呼叫將被替換為對 `called_in_const` 的呼叫。
/// 否則，它會被替換為對 `called_at_rt` 的呼叫。
///
/// 此函式呼叫是安全的，但請注意下面的穩定性問題。
///
/// # 型別要求
///
/// 兩個函式必須都是函式項目（function items）。它們不能是函式指標或閉包。
/// 第一個函式必須是 `const fn`。
///
/// `arg` 將是傳遞給兩個函式之一的元組化參數，因此兩個函式必須接受相同型別的參數。
/// 兩個函式都必須回傳 `RET`。
///
/// # 穩定性問題
///
/// Rust 尚未決定 `const fn` 是否被允許判斷它們是在編譯期還是執行時執行。
/// 因此，當在任何可從穩定版本到達的地方使用此內建函式時，
/// 至關重要的是穩定 `const fn` 的端到端行為在兩種執行模式下都相同。
/// （這裡，未定義行為被視為與任何其他行為「相同」，
/// 因此若函式在執行時表現出未定義行為，則它在編譯期可以做任何事情。）
///
/// 以下是一個可能導致問題的例子：
/// ```no_run
/// #![feature(const_eval_select)]
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
/// use std::intrinsics::const_eval_select;
///
/// // Standard library
/// pub const fn inconsistent() -> i32 {
///     fn runtime() -> i32 { 1 }
///     const fn compiletime() -> i32 { 2 }
///
///     // ⚠ This code violates the required equivalence of `compiletime`
///     // and `runtime`.
///     const_eval_select((), compiletime, runtime)
/// }
///
/// // User Crate
/// const X: i32 = inconsistent();
/// let x = inconsistent();
/// assert_eq!(x, X);
/// ```
///
/// 目前這樣的斷言始終會成功；在 Rust 做出其他決定之前，不應違反這一原則。
#[rustc_const_unstable(feature = "const_eval_select", issue = "124625")]
#[rustc_intrinsic]
pub const fn const_eval_select<ARG: Tuple, F, G, RET>(
    _arg: ARG,
    _called_in_const: F,
    _called_at_rt: G,
) -> RET
where
    G: FnOnce<ARG, Output = RET>,
    F: const FnOnce<ARG, Output = RET>;

/// 一個使 const_eval_select 更易於呼叫的巨集。用法如下：
/// ```rust,ignore (just a macro example)
/// const_eval_select!(
///     @capture { arg1: i32 = some_expr, arg2: T = other_expr } -> U:
///     if const #[attributes_for_const_arm] {
///         // Compile-time code goes here.
///     } else #[attributes_for_runtime_arm] {
///         // Run-time code goes here.
///     }
/// )
/// ```
/// `@capture` 區塊宣告哪些周圍的變數/運算式可以在 `if const` 內部使用。
/// 請注意，此 `if` 的兩個分支實際上各自成為獨立的函式，這也是為什麼此巨集支援為這些函式設定屬性。
/// 兩個函式都標記為 `#[inline]`。
///
/// 有關該內建函式的規則和要求，請參見 [`const_eval_select()`]。
pub(crate) macro const_eval_select {
    (
        @capture$([$($binders:tt)*])? { $($arg:ident : $ty:ty = $val:expr),* $(,)? } $( -> $ret:ty )? :
        if const
            $(#[$compiletime_attr:meta])* $compiletime:block
        else
            $(#[$runtime_attr:meta])* $runtime:block
    ) => {{
        #[inline]
        $(#[$runtime_attr])*
        fn runtime$(<$($binders)*>)?($($arg: $ty),*) $( -> $ret )? {
            $runtime
        }

        #[inline]
        $(#[$compiletime_attr])*
        const fn compiletime$(<$($binders)*>)?($($arg: $ty),*) $( -> $ret )? {
            // Don't warn if one of the arguments is unused.
            $(let _ = $arg;)*

            $compiletime
        }

        const_eval_select(($($val,)*), compiletime, runtime)
    }},
    // We support leaving away the `val` expressions for *all* arguments
    // (but not for *some* arguments, that's too tricky).
    (
        @capture$([$($binders:tt)*])? { $($arg:ident : $ty:ty),* $(,)? } $( -> $ret:ty )? :
        if const
            $(#[$compiletime_attr:meta])* $compiletime:block
        else
            $(#[$runtime_attr:meta])* $runtime:block
    ) => {
        $crate::intrinsics::const_eval_select!(
            @capture$([$($binders)*])? { $($arg : $ty = $arg),* } $(-> $ret)? :
            if const
                $(#[$compiletime_attr])* $compiletime
            else
                $(#[$runtime_attr])* $runtime
        )
    },
}

/// 回傳參數的值是否在編譯期靜態已知。
///
/// 這在以下情況很有用：當某些變數有已知值時，可以用更*快*的方式編寫程式碼，
/// 但在一般情況下*較慢*：可以使用 `if is_val_statically_known(var)` 在這兩種變體之間選擇。
/// `if` 將被最佳化掉，只保留所需的分支。
///
/// 形式上，此函式非確定性地回傳 `true` 或 `false`，
/// 呼叫者必須確保兩種情況下都具有健全的行為。
/// 換句話說，以下程式碼具有*未定義行為*：
///
/// ```no_run
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
/// use std::hint::unreachable_unchecked;
/// use std::intrinsics::is_val_statically_known;
///
/// if !is_val_statically_known(0) { unsafe { unreachable_unchecked(); } }
/// ```
///
/// 這也意味著以下程式碼的行為是未指定的；它可能 panic，也可能不會：
///
/// ```no_run
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
/// use std::intrinsics::is_val_statically_known;
///
/// assert_eq!(is_val_statically_known(0), is_val_statically_known(0));
/// ```
///
/// 不安全程式碼不得依賴 `is_val_statically_known` 回傳任何特定值。
/// 然而，編譯器通常只在參數的值實際已知時才使其回傳 `true`。
///
/// # 穩定性問題
///
/// 雖然呼叫是安全的，但此內建函式在 `const` 上下文中的行為可能與其他情況不同。
/// 有關可能引起的問題的說明，請參見 [`const_eval_select()`] 文件。
/// 與 `const_eval_select` 不同，此內建函式即使在 `const` 上下文中也不保證行為確定。
///
/// # 型別要求
///
/// `T` 必須是 `bool`、`char`、基本數值型別（例如 `f32`，但不包括 `NonZeroISize`）
/// 或任何薄指標（thin pointer，例如 `*mut String`）。
/// 任何其他參數型別*可能*導致編譯器錯誤。
///
/// ## 指標
///
/// 當輸入是指標時，只考慮指標本身。被指向的值沒有影響。目前，以下函式的行為完全相同：
///
/// ```
/// #![feature(core_intrinsics)]
/// # #![allow(internal_features)]
/// use std::intrinsics::is_val_statically_known;
///
/// fn foo(x: &i32) -> bool {
///     is_val_statically_known(x)
/// }
///
/// fn bar(x: &i32) -> bool {
///     is_val_statically_known(
///         (x as *const i32).addr()
///     )
/// }
/// # _ = foo(&5_i32);
/// # _ = bar(&5_i32);
/// ```
#[rustc_const_stable_indirect]
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
pub const fn is_val_statically_known<T: Copy>(_arg: T) -> bool {
    false
}

/// 對單個值進行非重疊的*型別化*交換。
///
/// 當 `T` 是可以作為立即數載入和存儲的簡單型別時，
/// 程式碼產生後端將用更好的實作替換此函式。
///
/// 此內建函式的穩定形式是 [`crate::mem::swap`]。
///
/// # 安全性
/// 若違反以下任何條件，則行為未定義：
///
/// * `x` 和 `y` 都必須對讀取和寫入[合法][valid]。
///
/// * `x` 和 `y` 都必須正確對齊。
///
/// * 從 `x` 開始的記憶體區域必須*不*與從 `y` 開始的記憶體區域重疊。
///
/// * `x` 和 `y` 所指的記憶體都必須包含型別 `T` 的值。
///
/// [valid]: crate::ptr#safety
#[rustc_nounwind]
#[inline]
#[rustc_intrinsic]
#[rustc_intrinsic_const_stable_indirect]
pub const unsafe fn typed_swap_nonoverlapping<T>(x: *mut T, y: *mut T) {
    // SAFETY: The caller provided single non-overlapping items behind
    // pointers, so swapping them with `count: 1` is fine.
    unsafe { ptr::swap_nonoverlapping(x, y, 1) };
}

/// 回傳我們是否應該在執行時執行某些未定義行為檢查。最終求值為
/// `cfg!(ub_checks)`，但在混合使用不同標誌編譯的 crate 時行為與 `cfg!` 不同：
/// 若 crate 啟用了未定義行為檢查或帶有 `#[rustc_preserve_ub_checks]` 屬性，
/// 則求值會延遲到單態化（monomorphization）時（或直到呼叫被內嵌（inline）到不再延遲求值的 crate 中）；
/// 否則可以在任何時候發生。
///
/// 常見情況是使用者程式使用 ub_checks 編譯，連結到分發的 sysroot，
/// 後者不使用 ub_checks 但帶有 `#[rustc_preserve_ub_checks]` 編譯。
/// 對於在使用者 crate 中被單態化的程式碼（即泛型函式和帶有 `#[inline]` 的函式），
/// 使用 `ub_checks()` 而非 `cfg!(ub_checks)` 來控制斷言意味著，
/// 只要*使用者 crate* 啟用了未定義行為檢查，斷言就會啟用。
/// 然而，若使用者禁用了未定義行為檢查，這些檢查仍然會被最佳化掉。
/// 此內建函式主要由 [`crate::ub_checks::assert_unsafe_precondition`] 使用。
#[rustc_intrinsic_const_stable_indirect] // just for UB checks
#[inline(always)]
#[rustc_intrinsic]
pub const fn ub_checks() -> bool {
    cfg!(ub_checks)
}

/// 回傳我們是否應該在執行時執行某些溢位檢查。最終求值為
/// `cfg!(overflow_checks)`，但在混合使用不同標誌編譯的 crate 時行為與 `cfg!` 不同：
/// 若 crate 啟用了溢位檢查或帶有 `#[rustc_inherit_overflow_checks]` 屬性，
/// 則求值會延遲到單態化時（或直到呼叫被內嵌到不再延遲求值的 crate 中）；
/// 否則可以在任何時候發生。
///
/// 常見情況是使用者程式使用 overflow_checks 編譯，連結到分發的 sysroot，
/// 後者不使用 overflow_checks 但帶有 `#[rustc_inherit_overflow_checks]` 編譯。
/// 對於在使用者 crate 中被單態化的程式碼（即泛型函式和帶有 `#[inline]` 的函式），
/// 使用 `overflow_checks()` 而非 `cfg!(overflow_checks)` 來控制斷言意味著，
/// 只要*使用者 crate* 啟用了溢位檢查，斷言就會啟用。
/// 然而，若使用者禁用了溢位檢查，這些檢查仍然會被最佳化掉。
#[inline(always)]
#[rustc_intrinsic]
pub const fn overflow_checks() -> bool {
    cfg!(debug_assertions)
}

/// 在編譯期分配一塊記憶體。
/// 在執行時，只回傳空指標。
///
/// # 安全性
///
/// - `align` 參數必須是 2 的次方。
///    - 在編譯期，若違反此限制則會發生編譯錯誤。
///    - 在執行時，不會進行檢查。
#[rustc_const_unstable(feature = "const_heap", issue = "79597")]
#[rustc_nounwind]
#[rustc_intrinsic]
#[miri::intrinsic_fallback_is_spec]
pub const unsafe fn const_allocate(_size: usize, _align: usize) -> *mut u8 {
    // const eval overrides this function, but runtime code for now just returns null pointers.
    // See <https://github.com/rust-lang/rust/issues/93935>.
    crate::ptr::null_mut()
}

/// 釋放在編譯期由 `intrinsics::const_allocate` 分配的記憶體。
/// 在執行時，什麼都不做。
///
/// # 安全性
///
/// - `align` 參數必須是 2 的次方。
///    - 在編譯期，若違反此限制則會發生編譯錯誤。
///    - 在執行時，不會進行檢查。
/// - 若 `ptr` 是在另一個常數中建立的，此內建函式不會釋放它。
/// - 若 `ptr` 指向局部變數，此內建函式不會釋放它。
#[rustc_const_unstable(feature = "const_heap", issue = "79597")]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_nounwind]
#[rustc_intrinsic]
#[miri::intrinsic_fallback_is_spec]
pub const unsafe fn const_deallocate(_ptr: *mut u8, _size: usize, _align: usize) {
    // Runtime NOP
}

#[rustc_const_unstable(feature = "const_heap", issue = "79597")]
#[rustc_nounwind]
#[rustc_intrinsic]
#[miri::intrinsic_fallback_is_spec]
pub const unsafe fn const_make_global(ptr: *mut u8) -> *const u8 {
    // const eval overrides this function; at runtime, it is a NOP.
    ptr
}

/// 檢查前置條件（pre-condition）`cond` 是否已滿足。
///
/// 預設情況下，若啟用了 `contract_checks`，當條件回傳 false 時，
/// 此函式將在不展開的情況下 panic。
///
/// 請注意，此函式在常數求值期間是空操作。
#[unstable(feature = "contracts_internals", issue = "128044")]
// Calls to this function get inserted by an AST expansion pass, which uses the equivalent of
// `#[allow_internal_unstable]` to allow using `contracts_internals` functions. Const-checking
// doesn't honor `#[allow_internal_unstable]`, so for the const feature gate we use the user-facing
// `contracts` feature rather than the perma-unstable `contracts_internals`
#[rustc_const_unstable(feature = "contracts", issue = "128044")]
#[lang = "contract_check_requires"]
#[rustc_intrinsic]
pub const fn contract_check_requires<C: Fn() -> bool + Copy>(cond: C) {
    const_eval_select!(
        @capture[C: Fn() -> bool + Copy] { cond: C } :
        if const {
                // Do nothing
        } else {
            if !cond() {
                // Emit no unwind panic in case this was a safety requirement.
                crate::panicking::panic_nounwind("failed requires check");
            }
        }
    )
}

/// 檢查後置條件（post-condition）`cond` 是否已滿足。
///
/// 預設情況下，若啟用了 `contract_checks`，當條件回傳 false 時，
/// 此函式將在不展開的情況下 panic。
///
/// 若 `cond` 為 `None`，則不執行後置條件檢查。
///
/// 請注意，此函式在常數求值期間是空操作。
#[unstable(feature = "contracts_internals", issue = "128044")]
// Similar to `contract_check_requires`, we need to use the user-facing
// `contracts` feature rather than the perma-unstable `contracts_internals`.
// Const-checking doesn't honor allow_internal_unstable logic used by contract expansion.
#[rustc_const_unstable(feature = "contracts", issue = "128044")]
#[lang = "contract_check_ensures"]
#[rustc_intrinsic]
pub const fn contract_check_ensures<C: Fn(&Ret) -> bool + Copy, Ret>(
    cond: Option<C>,
    ret: Ret,
) -> Ret {
    const_eval_select!(
        @capture[C: Fn(&Ret) -> bool + Copy, Ret] { cond: Option<C>, ret: Ret } -> Ret :
        if const {
            // Do nothing
            ret
        } else {
            match cond {
                crate::option::Option::Some(cond) => {
                    if !cond(&ret) {
                        // Emit no unwind panic in case this was a safety requirement.
                        crate::panicking::panic_nounwind("failed ensures check");
                    }
                },
                crate::option::Option::None => {},
            }
            ret
        }
    )
}

/// 此內建函式將回傳儲存在該虛擬函式表（vtable）中的大小。
///
/// # 安全性
///
/// `ptr` 必須指向一個虛擬函式表。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
pub unsafe fn vtable_size(ptr: *const ()) -> usize;

/// 此內建函式將回傳儲存在該虛擬函式表（vtable）中的對齊值。
///
/// # 安全性
///
/// `ptr` 必須指向一個虛擬函式表。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
pub unsafe fn vtable_align(ptr: *const ()) -> usize;

/// 若 `T` 可以強制轉換為特徵物件型別 `U`，此內建函式回傳 `T` 的 `U` 虛擬函式表。
///
/// # 編譯期失敗
/// 判斷 `T` 是否可以強制轉換為特徵物件型別 `U` 需要編譯器進行特徵解析（trait resolution）。
/// 在某些情況下，該解析可能超過遞迴限制，
/// 導致編譯失敗而非此函式回傳 `None`。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
pub const fn vtable_for<T, U: ptr::Pointee<Metadata = ptr::DynMetadata<U>> + ?Sized>()
-> Option<ptr::DynMetadata<U>>;

/// 型別的位元組大小。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 更具體地說，這是相同型別的連續項目之間的位元組偏移量，包括對齊填充。
///
/// 請注意，與大多數內建函式不同，此函式只能在編譯期呼叫，
/// 因為後端沒有其實作。唯一的呼叫者（其穩定版本）將此內建函式的呼叫包裝在 `const` 區塊中，
/// 使後端只看到求值後的常數。
///
/// 此內建函式的穩定版本是 [`core::mem::size_of`]。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn size_of<T>() -> usize;

/// 型別的最小對齊要求。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 請注意，與大多數內建函式不同，此函式只能在編譯期呼叫，
/// 因為後端沒有其實作。唯一的呼叫者（其穩定版本）將此內建函式的呼叫包裝在 `const` 區塊中，
/// 使後端只看到求值後的常數。
///
/// 此內建函式的穩定版本是 [`core::mem::align_of`]。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn align_of<T>() -> usize;

/// 型別中欄位的偏移量。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式只能在編譯期求值，且只應出現在常數或內嵌常數區塊中。
///
/// 此內建函式的穩定版本是 [`core::mem::offset_of`]。
/// 此內建函式也是一個語言項目（lang item），因此 `offset_of!` 可以降糖為對它的呼叫。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_const_unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
#[lang = "offset_of"]
pub const fn offset_of<T: PointeeSized>(variant: u32, field: u32) -> usize;

/// 回傳型別 `T` 的變體數量，強制轉換為 `usize`；
/// 若 `T` 沒有變體，則回傳 `0`。無人居住的（uninhabited）變體也會被計入。
///
/// 請注意，與大多數內建函式不同，此函式只能在編譯期呼叫，
/// 因為後端沒有其實作。唯一的呼叫者（其穩定版本）將此內建函式的呼叫包裝在 `const` 區塊中，
/// 使後端只看到求值後的常數。
///
/// 此內建函式即將穩定的版本是 [`crate::mem::variant_count`]。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
pub const fn variant_count<T>() -> usize;

/// 被參考值的位元組大小。
///
/// 此內建函式的穩定版本是 [`core::mem::size_of_val`]。
///
/// # 安全性
///
/// 有關安全條件，請參見 [`crate::mem::size_of_val_raw`]。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
#[rustc_intrinsic_const_stable_indirect]
pub const unsafe fn size_of_val<T: ?Sized>(ptr: *const T) -> usize;

/// 被參考值所需的對齊要求。
///
/// 此內建函式的穩定版本是 [`core::mem::align_of_val`]。
///
/// # 安全性
///
/// 有關安全條件，請參見 [`crate::mem::align_of_val_raw`]。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
#[rustc_intrinsic_const_stable_indirect]
pub const unsafe fn align_of_val<T: ?Sized>(ptr: *const T) -> usize;

/// 計算具體型別的型別資訊。
/// 此函式只能在編譯期呼叫，後端不實作它。
#[rustc_intrinsic]
#[unstable(feature = "core_intrinsics", issue = "none")]
pub const fn type_of(_id: crate::any::TypeId) -> crate::mem::type_info::Type {
    panic!("`TypeId::info` can only be called at compile-time")
}

/// 取得包含型別名稱的靜態字串切片。
///
/// 請注意，與大多數內建函式不同，此函式只能在編譯期呼叫，
/// 因為後端沒有其實作。唯一的呼叫者（其穩定版本）將此內建函式的呼叫包裝在 `const` 區塊中，
/// 使後端只看到求值後的常數。
///
/// 此內建函式的穩定版本是 [`core::any::type_name`]。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
pub const fn type_name<T: ?Sized>() -> &'static str;

/// 取得對指定型別全域唯一的識別符。此函式對於一個型別無論在哪個 crate 中呼叫都會回傳相同的值。
///
/// 請注意，與大多數內建函式不同，此函式只能在編譯期呼叫，
/// 因為後端沒有其實作。唯一的呼叫者（其穩定版本）將此內建函式的呼叫包裝在 `const` 區塊中，
/// 使後端只看到求值後的常數。
///
/// 此內建函式的穩定版本是 [`core::any::TypeId::of`]。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
pub const fn type_id<T: ?Sized + 'static>() -> crate::any::TypeId;

/// （在編譯期）測試兩個 [`crate::any::TypeId`] 實例是否識別相同的型別。
/// 這是必要的，因為在常數求值期間，實際的判別資料是不透明的，無法直接檢查。
///
/// 此內建函式的穩定版本是 [`core::any::TypeId`] 的 [PartialEq] 實作。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic]
#[rustc_do_not_const_check]
pub const fn type_id_eq(a: crate::any::TypeId, b: crate::any::TypeId) -> bool {
    a.data == b.data
}

/// 在 MIR 中降級為帶有 `AggregateKind::RawPtr` 的 `Rvalue::Aggregate`。
///
/// 這用於以與編譯器能夠更改指標可能佈局相容的方式實作 `slice::from_raw_parts_mut` 和
/// `ptr::from_raw_parts` 等函式。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn aggregate_raw_ptr<P: bounds::BuiltinDeref, D, M>(data: D, meta: M) -> P
where
    <P as bounds::BuiltinDeref>::Pointee: ptr::Pointee<Metadata = M>;

/// 在 MIR 中降級為帶有 `UnOp::PtrMetadata` 的 `Rvalue::UnaryOp`。
///
/// 這用於實作 `ptr::metadata` 等函式。
#[rustc_nounwind]
#[unstable(feature = "core_intrinsics", issue = "none")]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn ptr_metadata<P: ptr::Pointee<Metadata = M> + PointeeSized, M>(ptr: *const P) -> M;

/// 這是 [`ptr::copy_nonoverlapping`] 的意外穩定別名；請改用那個。
// Note (intentionally not in the doc comment): `ptr::copy_nonoverlapping` adds some extra
// debug assertions; if you are writing compiler tests or code inside the standard library
// that wants to avoid those debug assertions, directly call this intrinsic instead.
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_allowed_through_unstable_modules = "import this function via `std::ptr` instead"]
#[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn copy_nonoverlapping<T>(src: *const T, dst: *mut T, count: usize);

/// 這是 [`ptr::copy`] 的意外穩定別名；請改用那個。
// Note (intentionally not in the doc comment): `ptr::copy` adds some extra
// debug assertions; if you are writing compiler tests or code inside the standard library
// that wants to avoid those debug assertions, directly call this intrinsic instead.
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_allowed_through_unstable_modules = "import this function via `std::ptr` instead"]
#[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn copy<T>(src: *const T, dst: *mut T, count: usize);

/// 這是 [`ptr::write_bytes`] 的意外穩定別名；請改用那個。
// Note (intentionally not in the doc comment): `ptr::write_bytes` adds some extra
// debug assertions; if you are writing compiler tests or code inside the standard library
// that wants to avoid those debug assertions, directly call this intrinsic instead.
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_allowed_through_unstable_modules = "import this function via `std::ptr` instead"]
#[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
#[rustc_nounwind]
#[rustc_intrinsic]
pub const unsafe fn write_bytes<T>(dst: *mut T, val: u8, count: usize);

/// 回傳兩個 `f16` 值中的最小值，忽略 NaN。
///
/// 若其中一個參數是 NaN（靜態或訊號型），則回傳另一個參數。
/// 若兩個參數都是 NaN，則回傳 NaN。
/// 若輸入比較相等（如 `+0.0` 和 `-0.0` 的情況），則非確定性地回傳任一輸入。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`f16::min`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn minnumf16(x: f16, y: f16) -> f16;

/// 回傳兩個 `f32` 值中的最小值，忽略 NaN。
///
/// 若其中一個參數是 NaN（靜態或訊號型），則回傳另一個參數。
/// 若兩個參數都是 NaN，則回傳 NaN。
/// 若輸入比較相等（如 `+0.0` 和 `-0.0` 的情況），則非確定性地回傳任一輸入。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`f32::min`]。
#[rustc_nounwind]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn minnumf32(x: f32, y: f32) -> f32;

/// 回傳兩個 `f64` 值中的最小值，忽略 NaN。
///
/// 若其中一個參數是 NaN（靜態或訊號型），則回傳另一個參數。
/// 若兩個參數都是 NaN，則回傳 NaN。
/// 若輸入比較相等（如 `+0.0` 和 `-0.0` 的情況），則非確定性地回傳任一輸入。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`f64::min`]。
#[rustc_nounwind]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn minnumf64(x: f64, y: f64) -> f64;

/// 回傳兩個 `f128` 值中的最小值，忽略 NaN。
///
/// 若其中一個參數是 NaN（靜態或訊號型），則回傳另一個參數。
/// 若兩個參數都是 NaN，則回傳 NaN。
/// 若輸入比較相等（如 `+0.0` 和 `-0.0` 的情況），則非確定性地回傳任一輸入。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`f128::min`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn minnumf128(x: f128, y: f128) -> f128;

/// 回傳兩個 `f16` 值中的最小值，傳播 NaN。
///
/// 此函式的行為遵循 IEEE 754-2019 的 minimum 規則。特別地：
/// 若其中一個參數是 NaN，則使用通常的 NaN 傳播規則回傳一個 NaN。
/// 對於此操作，-0.0 被認為嚴格小於 +0.0。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn minimumf16(x: f16, y: f16) -> f16 {
    if x < y {
        x
    } else if y < x {
        y
    } else if x == y {
        if x.is_sign_negative() && y.is_sign_positive() { x } else { y }
    } else {
        // At least one input is NaN. Use `+` to perform NaN propagation and quieting.
        x + y
    }
}

/// 回傳兩個 `f32` 值中的最小值，傳播 NaN。
///
/// 此函式的行為遵循 IEEE 754-2019 的 minimum 規則。特別地：
/// 若其中一個參數是 NaN，則使用通常的 NaN 傳播規則回傳一個 NaN。
/// 對於此操作，-0.0 被認為嚴格小於 +0.0。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn minimumf32(x: f32, y: f32) -> f32 {
    if x < y {
        x
    } else if y < x {
        y
    } else if x == y {
        if x.is_sign_negative() && y.is_sign_positive() { x } else { y }
    } else {
        // At least one input is NaN. Use `+` to perform NaN propagation and quieting.
        x + y
    }
}

/// 回傳兩個 `f64` 值中的最小值，傳播 NaN。
///
/// 此函式的行為遵循 IEEE 754-2019 的 minimum 規則。特別地：
/// 若其中一個參數是 NaN，則使用通常的 NaN 傳播規則回傳一個 NaN。
/// 對於此操作，-0.0 被認為嚴格小於 +0.0。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn minimumf64(x: f64, y: f64) -> f64 {
    if x < y {
        x
    } else if y < x {
        y
    } else if x == y {
        if x.is_sign_negative() && y.is_sign_positive() { x } else { y }
    } else {
        // At least one input is NaN. Use `+` to perform NaN propagation and quieting.
        x + y
    }
}

/// 回傳兩個 `f128` 值中的最小值，傳播 NaN。
///
/// 此函式的行為遵循 IEEE 754-2019 的 minimum 規則。特別地：
/// 若其中一個參數是 NaN，則使用通常的 NaN 傳播規則回傳一個 NaN。
/// 對於此操作，-0.0 被認為嚴格小於 +0.0。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn minimumf128(x: f128, y: f128) -> f128 {
    if x < y {
        x
    } else if y < x {
        y
    } else if x == y {
        if x.is_sign_negative() && y.is_sign_positive() { x } else { y }
    } else {
        // At least one input is NaN. Use `+` to perform NaN propagation and quieting.
        x + y
    }
}

/// 回傳兩個 `f16` 值中的最大值，忽略 NaN。
///
/// 若其中一個參數是 NaN（靜態或訊號型），則回傳另一個參數。
/// 若兩個參數都是 NaN，則回傳 NaN。
/// 若輸入比較相等（如 `+0.0` 和 `-0.0` 的情況），則非確定性地回傳任一輸入。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`f16::max`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn maxnumf16(x: f16, y: f16) -> f16;

/// 回傳兩個 `f32` 值中的最大值，忽略 NaN。
///
/// 若其中一個參數是 NaN（靜態或訊號型），則回傳另一個參數。
/// 若兩個參數都是 NaN，則回傳 NaN。
/// 若輸入比較相等（如 `+0.0` 和 `-0.0` 的情況），則非確定性地回傳任一輸入。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`f32::max`]。
#[rustc_nounwind]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn maxnumf32(x: f32, y: f32) -> f32;

/// 回傳兩個 `f64` 值中的最大值，忽略 NaN。
///
/// 若其中一個參數是 NaN（靜態或訊號型），則回傳另一個參數。
/// 若兩個參數都是 NaN，則回傳 NaN。
/// 若輸入比較相等（如 `+0.0` 和 `-0.0` 的情況），則非確定性地回傳任一輸入。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`f64::max`]。
#[rustc_nounwind]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn maxnumf64(x: f64, y: f64) -> f64;

/// 回傳兩個 `f128` 值中的最大值，忽略 NaN。
///
/// 若其中一個參數是 NaN（靜態或訊號型），則回傳另一個參數。
/// 若兩個參數都是 NaN，則回傳 NaN。
/// 若輸入比較相等（如 `+0.0` 和 `-0.0` 的情況），則非確定性地回傳任一輸入。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
///
/// 此內建函式的穩定版本是 [`f128::max`]。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn maxnumf128(x: f128, y: f128) -> f128;

/// 回傳兩個 `f16` 值中的最大值，傳播 NaN。
///
/// 此函式的行為遵循 IEEE 754-2019 的 maximum 規則。特別地：
/// 若其中一個參數是 NaN，則使用通常的 NaN 傳播規則回傳一個 NaN。
/// 對於此操作，-0.0 被認為嚴格小於 +0.0。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn maximumf16(x: f16, y: f16) -> f16 {
    if x > y {
        x
    } else if y > x {
        y
    } else if x == y {
        if x.is_sign_positive() && y.is_sign_negative() { x } else { y }
    } else {
        x + y
    }
}

/// 回傳兩個 `f32` 值中的最大值，傳播 NaN。
///
/// 此函式的行為遵循 IEEE 754-2019 的 maximum 規則。特別地：
/// 若其中一個參數是 NaN，則使用通常的 NaN 傳播規則回傳一個 NaN。
/// 對於此操作，-0.0 被認為嚴格小於 +0.0。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn maximumf32(x: f32, y: f32) -> f32 {
    if x > y {
        x
    } else if y > x {
        y
    } else if x == y {
        if x.is_sign_positive() && y.is_sign_negative() { x } else { y }
    } else {
        x + y
    }
}

/// 回傳兩個 `f64` 值中的最大值，傳播 NaN。
///
/// 此函式的行為遵循 IEEE 754-2019 的 maximum 規則。特別地：
/// 若其中一個參數是 NaN，則使用通常的 NaN 傳播規則回傳一個 NaN。
/// 對於此操作，-0.0 被認為嚴格小於 +0.0。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn maximumf64(x: f64, y: f64) -> f64 {
    if x > y {
        x
    } else if y > x {
        y
    } else if x == y {
        if x.is_sign_positive() && y.is_sign_negative() { x } else { y }
    } else {
        x + y
    }
}

/// 回傳兩個 `f128` 值中的最大值，傳播 NaN。
///
/// 此函式的行為遵循 IEEE 754-2019 的 maximum 規則。特別地：
/// 若其中一個參數是 NaN，則使用通常的 NaN 傳播規則回傳一個 NaN。
/// 對於此操作，-0.0 被認為嚴格小於 +0.0。
///
/// 請注意，與大多數內建函式不同，此函式呼叫是安全的；
/// 它不需要 `unsafe` 區塊。
/// 因此，實作不得要求使用者維護任何安全不變量。
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn maximumf128(x: f128, y: f128) -> f128 {
    if x > y {
        x
    } else if y > x {
        y
    } else if x == y {
        if x.is_sign_positive() && y.is_sign_negative() { x } else { y }
    } else {
        x + y
    }
}

/// 回傳 `f16` 的絕對值。
///
/// 此內建函式的穩定版本是
/// [`f16::abs`](../../std/primitive.f16.html#method.abs)
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn fabsf16(x: f16) -> f16;

/// 回傳 `f32` 的絕對值。
///
/// 此內建函式的穩定版本是
/// [`f32::abs`](../../std/primitive.f32.html#method.abs)
#[rustc_nounwind]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn fabsf32(x: f32) -> f32;

/// 回傳 `f64` 的絕對值。
///
/// 此內建函式的穩定版本是
/// [`f64::abs`](../../std/primitive.f64.html#method.abs)
#[rustc_nounwind]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn fabsf64(x: f64) -> f64;

/// 回傳 `f128` 的絕對值。
///
/// 此內建函式的穩定版本是
/// [`f128::abs`](../../std/primitive.f128.html#method.abs)
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn fabsf128(x: f128) -> f128;

/// 將 `f16` 值的符號從 `y` 複製到 `x`。
///
/// 此內建函式的穩定版本是
/// [`f16::copysign`](../../std/primitive.f16.html#method.copysign)
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn copysignf16(x: f16, y: f16) -> f16;

/// 將 `f32` 值的符號從 `y` 複製到 `x`。
///
/// 此內建函式的穩定版本是
/// [`f32::copysign`](../../std/primitive.f32.html#method.copysign)
#[rustc_nounwind]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn copysignf32(x: f32, y: f32) -> f32;
/// 將 `f64` 值的符號從 `y` 複製到 `x`。
///
/// 此內建函式的穩定版本是
/// [`f64::copysign`](../../std/primitive.f64.html#method.copysign)
#[rustc_nounwind]
#[rustc_intrinsic_const_stable_indirect]
#[rustc_intrinsic]
pub const fn copysignf64(x: f64, y: f64) -> f64;

/// 將 `f128` 值的符號從 `y` 複製到 `x`。
///
/// 此內建函式的穩定版本是
/// [`f128::copysign`](../../std/primitive.f128.html#method.copysign)
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn copysignf128(x: f128, y: f128) -> f128;

/// 使用 Enzyme 為函式 `f` 產生自動微分的 LLVM 本體，
/// 以 `df` 作為導函式，`args` 作為其參數。
///
/// 在展開 `#[autodiff_forward]` 和 `#[autodiff_reverse]` 屬性巨集時，
/// 內部作為 `df` 的本體使用。
///
/// 型別參數：
/// - `F`：要微分的原始函式。必須是函式項目。
/// - `G`：導函式。必須是函式項目。
/// - `T`：傳遞給 `df` 的參數元組。
/// - `R`：導函式的回傳型別。
///
/// 以下展示 `autodiff` 內建函式在巨集展開期間的使用位置：
///
/// ```rust,ignore (macro example)
/// #[autodiff_forward(df1, Dual, Const, Dual)]
/// pub fn f1(x: &[f64], y: f64) -> f64 {
///     unimplemented!()
/// }
/// ```
///
/// 展開為：
///
/// ```rust,ignore (macro example)
/// #[rustc_autodiff]
/// #[inline(never)]
/// pub fn f1(x: &[f64], y: f64) -> f64 {
///     ::core::panicking::panic("not implemented")
/// }
/// #[rustc_autodiff(Forward, 1, Dual, Const, Dual)]
/// pub fn df1(x: &[f64], bx_0: &[f64], y: f64) -> (f64, f64) {
///     ::core::intrinsics::autodiff(f1::<>, df1::<>, (x, bx_0, y))
/// }
/// ```
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn autodiff<F, G, T: crate::marker::Tuple, R>(f: F, df: G, args: T) -> R;

/// 產生包裝函式的 LLVM 本體，以將核心函式 `f` 卸載（offload）執行。
///
/// 型別參數：
/// - `F`：要卸載的核心函式。必須是函式項目。
/// - `T`：傳遞給 `f` 的參數元組。
/// - `R`：核心函式的回傳型別。
///
/// 參數：
/// - `f`：要卸載的核心函式。
/// - `workgroup_dim`：指定要啟動的工作群組數量的 3D 大小。
/// - `thread_dim`：指定每個工作群組的執行緒數量的 3D 大小。
/// - `args`：轉發給 `f` 的參數元組。
///
/// 使用範例（虛擬碼）：
///
/// ```rust,ignore (pseudocode)
/// fn kernel(x: *mut [f64; 128]) {
///     core::intrinsics::offload(kernel_1, [256, 1, 1], [32, 1, 1], (x,))
/// }
///
/// #[cfg(target_os = "linux")]
/// extern "C" {
///     pub fn kernel_1(array_b: *mut [f64; 128]);
/// }
///
/// #[cfg(not(target_os = "linux"))]
/// #[rustc_offload_kernel]
/// extern "gpu-kernel" fn kernel_1(x: *mut [f64; 128]) {
///     unsafe { (*x)[0] = 21.0 };
/// }
/// ```
///
/// 參考資料，請見 Clang 關於卸載的文件：
/// <https://clang.llvm.org/docs/OffloadingDesign.html>.
#[rustc_nounwind]
#[rustc_intrinsic]
pub const fn offload<F, T: crate::marker::Tuple, R>(
    f: F,
    workgroup_dim: [u32; 3],
    thread_dim: [u32; 3],
    args: T,
) -> R;

/// 告知 Miri 給定的指標確實具有特定對齊方式。
#[cfg(miri)]
#[rustc_allow_const_fn_unstable(const_eval_select)]
pub(crate) const fn miri_promise_symbolic_alignment(ptr: *const (), align: usize) {
    unsafe extern "Rust" {
        /// Miri 提供的外部函式，用於保證給定指標對於「符號性」對齊檢查是正確對齊的。
        /// 若指標實際上未對齊或 `align` 不是 2 的冪次，則會失敗。
        /// 當對齊檢查為具體（concrete）時（這是預設值），此函式無任何效果。
        fn miri_promise_symbolic_alignment(ptr: *const (), align: usize);
    }

    const_eval_select!(
        @capture { ptr: *const (), align: usize}:
        if const {
            // Do nothing.
        } else {
            // SAFETY: this call is always safe.
            unsafe {
                miri_promise_symbolic_alignment(ptr, align);
            }
        }
    )
}

/// 將引數列表 `src` 的當前位置複製到引數列表 `dst`。
///
/// # 安全性
///
/// 呼叫此函式之前，你必須確認以下不變條件：
///
/// - `dest` 必須為非空值，並指向有效的可寫入記憶體。
/// - `dest` 不得與 `src` 有別名（alias）關係。
///
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn va_copy<'f>(dest: *mut VaList<'f>, src: &VaList<'f>);

/// 從 `va_list` `ap` 載入型別為 `T` 的引數，並遞增 `ap` 所指向的引數。
///
/// # 安全性
///
/// 此函式只有在以下條件下呼叫才是健全的（sound）：
///
/// - 存在下一個可用的可變引數。
/// - 下一個引數的型別必須與型別 `T` 具有 ABI 相容性。
/// - 下一個引數必須具有型別 `T` 的正確初始化值。
///
/// 以不相容的型別、無效的值呼叫此函式，或在沒有更多可變引數時呼叫，均為不健全的（unsound）。
///
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn va_arg<T: VaArgSafe>(ap: &mut VaList<'_>) -> T;

/// 在以 `va_start` 或 `va_copy` 初始化後，銷毀引數列表 `ap`。
///
/// # 安全性
///
/// 此呼叫之後，`ap` 不得再用於存取可變引數。
///
#[rustc_intrinsic]
#[rustc_nounwind]
pub unsafe fn va_end(ap: &mut VaList<'_>);
