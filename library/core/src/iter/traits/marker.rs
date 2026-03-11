use crate::iter::Step;
use crate::num::NonZero;

/// 與 FusedIterator 相同
///
/// # Safety
///
/// 此特徵用於特化。因此實作不得依賴於生命週期。
#[unstable(issue = "none", feature = "trusted_fused")]
#[doc(hidden)]
#[rustc_specialization_trait]
pub unsafe trait TrustedFused {}

/// 耗盡後始終繼續產出 `None` 的迭代器。
///
/// 在已回傳 `None` 一次的融合迭代器上呼叫 next，保證會再次回傳 [`None`]。
/// 所有表現出這種行為的迭代器都應該實作此特徵，因為它允許最佳化 [`Iterator::fuse()`]。
///
/// 注意：一般而言，如果你需要融合的迭代器，不應在泛型界限中使用 `FusedIterator`。
/// 相反地，你應該直接在迭代器上呼叫 [`Iterator::fuse()`]。如果迭代器已經是融合的，
/// 額外的 [`Fuse`] 包裝器將是無操作且不帶任何效能損失。
///
/// [`Fuse`]: crate::iter::Fuse
#[stable(feature = "fused", since = "1.26.0")]
#[rustc_unsafe_specialization_marker]
// FIXME: this should be a #[marker] and have another blanket impl for T: TrustedFused
// but that ICEs iter::Fuse specializations.
#[lang = "fused_iterator"]
pub trait FusedIterator: Iterator {}

#[stable(feature = "fused", since = "1.26.0")]
impl<I: FusedIterator + ?Sized> FusedIterator for &mut I {}

/// 使用 size_hint 回報精確長度的迭代器。
///
/// 迭代器回報的大小提示是精確的（下界等於上界），或者上界為 [`None`]。
/// 只有當實際迭代器長度大於 [`usize::MAX`] 時，上界才必須為 [`None`]。
/// 在這種情況下，下界必須為 [`usize::MAX`]，導致 [`Iterator::size_hint()`]
/// 為 `(usize::MAX, None)`。
///
/// 迭代器必須精確地產出它所回報的元素數量，否則在到達末尾之前發散。
///
/// # 何時*不應*讓適配器實作 `TrustedLen`？
///
/// 如果適配器使迭代器*縮短*了一定數量，那麼讓該適配器實作 `TrustedLen`
/// 通常是不正確的。內部迭代器可能回傳超過 `usize::MAX` 個項目，
/// 但無法知道比那少 `k` 個元素是多少，因為來自內部迭代器的 `size_hint`
/// 已經飽和並失去了該資訊。
///
/// 這就是為什麼 [`Skip<I>`](crate::iter::Skip) 不是 `TrustedLen`，
/// 即使 `I` 實作了 `TrustedLen`。
///
/// # Safety
///
/// 只有在合約被遵守的情況下才能實作此特徵。此特徵的消費者
/// 必須檢查 [`Iterator::size_hint()`] 的上界。
#[unstable(feature = "trusted_len", issue = "37572")]
#[rustc_unsafe_specialization_marker]
pub unsafe trait TrustedLen: Iterator {}

#[unstable(feature = "trusted_len", issue = "37572")]
unsafe impl<I: TrustedLen + ?Sized> TrustedLen for &mut I {}

/// 當產出一個項目時，至少會從其底層 [`SourceIter`] 取出一個元素的迭代器。
///
/// 呼叫任何推進迭代器的方法，例如 [`next()`] 或 [`try_fold()`]，
/// 保證每一步至少有一個迭代器底層來源的值被移出，且迭代器鏈的結果
/// 可以被插入其位置，假設來源的結構約束允許這樣的插入。換句話說，
/// 此特徵表示迭代器管道可以就地收集。
///
/// 此特徵的主要用途是就地迭代。更多資訊請參閱 [`vec::in_place_collect`]
/// 模組文件。
///
/// [`vec::in_place_collect`]: ../../../../alloc/vec/in_place_collect/index.html
/// [`SourceIter`]: crate::iter::SourceIter
/// [`next()`]: Iterator::next
/// [`try_fold()`]: Iterator::try_fold
#[unstable(issue = "none", feature = "inplace_iteration")]
#[doc(hidden)]
#[rustc_specialization_trait]
pub unsafe trait InPlaceIterable {
    /// 整個迭代器管道中發生的一對多項目擴展的乘積。
    /// 例如 [[u8; 4]; 4].iter().flatten().flatten() 的 `EXPAND_BY` 為 16。
    /// 這是上界，即轉換每個輸入最多產出這麼多項目。它用於佈局計算。
    const EXPAND_BY: Option<NonZero<usize>>;
    /// 整個迭代器管道中發生的多對一項目縮減的乘積。
    /// 例如 [u8].iter().array_chunks::<4>().array_chunks::<4>() 的 `MERGE_BY` 為 16。
    /// 這是下界，即轉換每個輸出至少消耗這麼多項目。
    const MERGE_BY: Option<NonZero<usize>>;
}

/// 維護 [`Step`] 所有不變量的型別。
///
/// [`Step::steps_between()`] 的不變量是 [`TrustedLen`] 不變量的超集。
/// 因此，具有相同泛型型別參數的所有範圍型別都實作了 [`TrustedLen`]。
///
/// # Safety
///
/// 給定型別的 [`Step`] 實作必須保證所有方法的所有不變量都被維護。
/// 詳情請參閱 [`Step`] 特徵的文件。消費者可以在不安全程式碼中自由依賴這些不變量。
#[unstable(feature = "trusted_step", issue = "85731")]
#[rustc_specialization_trait]
pub unsafe trait TrustedStep: Step + Copy {}
