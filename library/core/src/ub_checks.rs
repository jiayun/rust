//! 提供 [`assert_unsafe_precondition`] 巨集以及一些涵蓋常見前置條件的工具函式。

use crate::intrinsics::{self, const_eval_select};

/// 檢查 unsafe 函式的前置條件是否被遵守。
///
/// 若在呼叫者被單態化時啟用了偵錯斷言，則在執行期啟用此檢查。
/// 在 const-eval/Miri 中，以此巨集實作的語言 UB 檢查總是被忽略。
///
/// 此巨集應以如下方式呼叫：
/// `assert_unsafe_precondition!(check_{library,language}_ub, "message", (ident: type = expr, ident: type = expr) => check_expr)`
/// 其中每個 `expr` 將被求值並作為函式參數 `ident: type` 傳入。然後所有這些
/// 參數被傳遞給主體為 `check_expr` 的函式。
/// 當此處守護的是違反語言 UB 時（即 Rust 抽象機的立即 UB），使用 `check_language_ub`。
/// 當此處守護的是違反已記錄的函式庫前置條件（不*立即*導致語言 UB）時，
/// 使用 `check_library_ub`。
///
/// 若使用了 `check_library_ub` 但檢查實際上是守護語言 UB，則檢查會使
/// const-eval/Miri 變慢，我們得到的是 panic 訊息而非直譯器的良好診斷，
/// 但我們偵測 UB 的能力不變。
/// 但若在實際為函式庫 UB 的檢查中使用了 `check_language_ub`，則該檢查在
/// const-eval/Miri 中被省略，因此 UB 可能未被偵測到。即使我們最終執行了
/// 依賴於函式庫 UB 的語言 UB，Miri 報告的回溯可能與原始原因相距甚遠。
///
/// 這些檢查位於一個在程式碼生成時（而非像 [`debug_assert`] 那樣在展開時）
/// 求值的條件之後。這意味著以最佳化和停用偵錯斷言建置的標準函式庫將在
/// 其單態化中最佳化掉這些檢查，但若標準函式庫的呼叫者啟用了偵錯斷言並
/// 單態化此巨集的展開，則該單態化將包含此檢查。
///
/// 由於這些檢查無法在 MIR 中被最佳化掉，在呼叫和實作中都必須小心以
/// 降低其編譯時開銷。對此巨集的呼叫總是展開為以下結構：
/// ```ignore (pseudocode)
/// if ::core::intrinsics::check_language_ub() {
///     precondition_check(args)
/// }
/// ```
/// 其中 `precondition_check` 是帶有 `#[rustc_nounwind]`、`#[inline]` 和
/// `#[rustc_no_mir_inline]` 屬性的單態函式。這些屬性組合確保實際的檢查邏輯
/// 只被編譯一次並生成最少量的 IR，因為檢查無法在 MIR 中被內嵌，但*可以*
/// 被程式碼生成後端內嵌並完全最佳化。
///
/// 呼叫者應避免引入任何其他 `let` 綁定或在此巨集之外的任何程式碼以呼叫它。
/// 由於預編譯的標準函式庫是以完整偵錯資訊建置的，且這些變數無法在 MIR 中
/// 被最佳化掉，一個看似無害的 `let` 可能產生足夠的偵錯資訊，對偵錯建置的
/// 編譯時間產生可測量的影響。
#[macro_export]
#[unstable(feature = "ub_checks", issue = "none")]
macro_rules! assert_unsafe_precondition {
    ($kind:ident, $message:expr, ($($name:ident:$ty:ty = $arg:expr),*$(,)?) => $e:expr $(,)?) => {
        {
            // This check is inlineable, but not by the MIR inliner.
            // The reason for this is that the MIR inliner is in an exceptionally bad position
            // to think about whether or not to inline this. In MIR, this call is gated behind `debug_assertions`,
            // which will codegen to `false` in release builds. Inlining the check would be wasted work in that case and
            // would be bad for compile times.
            //
            // LLVM on the other hand sees the constant branch, so if it's `false`, it can immediately delete it without
            // inlining the check. If it's `true`, it can inline it and get significantly better performance.
            #[rustc_no_mir_inline]
            #[inline]
            #[rustc_nounwind]
            #[track_caller]
            const fn precondition_check($($name:$ty),*) {
                if !$e {
                    let msg = concat!("unsafe precondition(s) violated: ", $message,
                        "\n\nThis indicates a bug in the program. \
                        This Undefined Behavior check is optional, and cannot be relied on for safety.");
                    ::core::panicking::panic_nounwind_fmt(::core::fmt::Arguments::from_str(msg), false);
                }
            }

            if ::core::ub_checks::$kind() {
                precondition_check($($arg,)*);
            }
        }
    };
}
#[unstable(feature = "ub_checks", issue = "none")]
pub use assert_unsafe_precondition;
/// 進行 UB 檢查時，函式庫 UB 檢查總是啟用的
/// （我們使用重新匯出，以避免產生不必要的包裝函式）。
#[unstable(feature = "ub_checks", issue = "none")]
pub use intrinsics::ub_checks as check_library_ub;

/// 決定是否應檢查語言 UB。
///
/// 目的是在直譯器中執行時不進行此類檢查，因為直譯器有自己的
/// 語言 UB 檢查，通常能產生更好的錯誤訊息。
#[inline]
#[rustc_allow_const_fn_unstable(const_eval_select)]
pub(crate) const fn check_language_ub() -> bool {
    // Only used for UB checks so we may const_eval_select.
    const_eval_select!(
        @capture { } -> bool:
        if const {
            // Always disable UB checks.
            false
        } else {
            // Disable UB checks in Miri.
            !cfg!(miri)
        }
    ) && intrinsics::ub_checks()
}

/// 檢查 `ptr` 對給定的對齊要求是否已正確對齊，以及
/// 若 `is_zst == false`，則 `ptr` 不為空指標。
///
/// 在 `const` 中此檢查是近似的，可能會偽陰性地失敗。它主要用於
/// 搭配 `check_language_ub` 的 `assert_unsafe_precondition!`，在此情況下
/// 該檢查在 `const` 中無論如何都不會被執行。
#[inline]
#[rustc_allow_const_fn_unstable(const_eval_select)]
pub(crate) const fn maybe_is_aligned_and_not_null(
    ptr: *const (),
    align: usize,
    is_zst: bool,
) -> bool {
    // This is just for safety checks so we can const_eval_select.
    maybe_is_aligned(ptr, align) && (is_zst || !ptr.is_null())
}

/// 檢查 `ptr` 對給定的對齊要求是否已正確對齊。
///
/// 在 `const` 中此檢查是近似的，可能會偽陰性地失敗。它主要用於
/// 搭配 `check_language_ub` 的 `assert_unsafe_precondition!`，在此情況下
/// 該檢查在 `const` 中無論如何都不會被執行。
#[inline]
#[rustc_allow_const_fn_unstable(const_eval_select)]
pub(crate) const fn maybe_is_aligned(ptr: *const (), align: usize) -> bool {
    // This is just for safety checks so we can const_eval_select.
    const_eval_select!(
        @capture { ptr: *const (), align: usize } -> bool:
        if const {
            true
        } else {
            ptr.is_aligned_to(align)
        }
    )
}

#[inline]
pub(crate) const fn is_valid_allocation_size(size: usize, len: usize) -> bool {
    let max_len = if size == 0 { usize::MAX } else { isize::MAX as usize / size };
    len <= max_len
}

/// 檢查從 `src` 和 `dst` 開始、大小為 `count * size` 的記憶體區域是否*不*重疊。
///
/// 注意在 const-eval 中此函式僅回傳 `true`，因此必須
/// 只與 `assert_unsafe_precondition!` 搭配使用，類似於 `is_aligned_and_not_null`。
#[inline]
#[rustc_allow_const_fn_unstable(const_eval_select)]
pub(crate) const fn maybe_is_nonoverlapping(
    src: *const (),
    dst: *const (),
    size: usize,
    count: usize,
) -> bool {
    // This is just for safety checks so we can const_eval_select.
    const_eval_select!(
        @capture { src: *const (), dst: *const (), size: usize, count: usize } -> bool:
        if const {
            true
        } else {
            let src_usize = src.addr();
            let dst_usize = dst.addr();
            let Some(size) = size.checked_mul(count) else {
                crate::panicking::panic_nounwind(
                    "is_nonoverlapping: `size_of::<T>() * count` overflows a usize",
                )
            };
            let diff = src_usize.abs_diff(dst_usize);
            // If the absolute distance between the ptrs is at least as big as the size of the buffer,
            // they do not overlap.
            diff >= size
        }
    )
}
