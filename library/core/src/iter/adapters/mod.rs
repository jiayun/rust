use crate::iter::InPlaceIterable;
use crate::num::NonZero;
use crate::ops::{ChangeOutputType, ControlFlow, FromResidual, Residual, Try};

mod array_chunks;
mod by_ref_sized;
mod chain;
mod cloned;
mod copied;
mod cycle;
mod enumerate;
mod filter;
mod filter_map;
mod flatten;
mod fuse;
mod inspect;
mod intersperse;
mod map;
mod map_while;
mod map_windows;
mod peekable;
mod rev;
mod scan;
mod skip;
mod skip_while;
mod step_by;
mod take;
mod take_while;
mod zip;

#[unstable(feature = "iter_array_chunks", issue = "100450")]
pub use self::array_chunks::ArrayChunks;
#[unstable(feature = "std_internals", issue = "none")]
pub use self::by_ref_sized::ByRefSized;
#[stable(feature = "iter_chain", since = "1.91.0")]
pub use self::chain::chain;
#[stable(feature = "iter_cloned", since = "1.1.0")]
pub use self::cloned::Cloned;
#[stable(feature = "iter_copied", since = "1.36.0")]
pub use self::copied::Copied;
#[stable(feature = "iterator_flatten", since = "1.29.0")]
pub use self::flatten::Flatten;
#[unstable(feature = "iter_intersperse", issue = "79524")]
pub use self::intersperse::{Intersperse, IntersperseWith};
#[stable(feature = "iter_map_while", since = "1.57.0")]
pub use self::map_while::MapWhile;
#[unstable(feature = "iter_map_windows", issue = "87155")]
pub use self::map_windows::MapWindows;
#[stable(feature = "iterator_step_by", since = "1.28.0")]
pub use self::step_by::StepBy;
#[unstable(feature = "trusted_random_access", issue = "none")]
pub use self::zip::TrustedRandomAccess;
#[unstable(feature = "trusted_random_access", issue = "none")]
pub use self::zip::TrustedRandomAccessNoCoerce;
#[stable(feature = "iter_zip", since = "1.59.0")]
pub use self::zip::zip;
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::{
    chain::Chain, cycle::Cycle, enumerate::Enumerate, filter::Filter, filter_map::FilterMap,
    flatten::FlatMap, fuse::Fuse, inspect::Inspect, map::Map, peekable::Peekable, rev::Rev,
    scan::Scan, skip::Skip, skip_while::SkipWhile, take::Take, take_while::TakeWhile, zip::Zip,
};

/// 此特徵在滿足以下條件時，提供對迭代器適配器管道中來源階段的傳遞存取：
/// * 迭代器來源 `S` 本身實作了 `SourceIter<Source = S>`
/// * 管道中介於來源與管道消費者之間的每個適配器都有委派實作此特徵。
///
/// 當來源是一個擁有所有權的迭代器結構（通常稱為 `IntoIter`）時，
/// 這對於特化 [`FromIterator`][FromIterator] 實作，或在迭代器部分耗盡後
/// 取回剩餘元素非常有用。
///
/// 請注意，實作不一定要提供對管道最內層來源的存取。
/// 一個有狀態的中間適配器可能會預先求值管道的一部分，
/// 並將其內部儲存作為來源暴露出來。
///
/// 此特徵是 unsafe 的，因為實作者必須遵守額外的安全性要求。
/// 詳情請見 [`as_inner`][SourceIter::as_inner]。
///
/// 此特徵的主要用途是原地迭代。請參閱 [`vec::in_place_collect`][vec::in_place_collect]
/// 模組文件以獲取更多資訊。
///
/// [`vec::in_place_collect`]: ../../../../alloc/vec/in_place_collect/index.html
///
/// # 範例
///
/// 取回部分消耗的來源：
///
/// ```
/// # #![feature(inplace_iteration)]
/// # use std::iter::SourceIter;
///
/// let mut iter = vec![9, 9, 9].into_iter().map(|i| i * i);
/// let _ = iter.next();
/// let mut remainder = std::mem::replace(unsafe { iter.as_inner() }, Vec::new().into_iter());
/// println!("n = {} elements remaining", remainder.len());
/// ```
///
/// [`FromIterator`]: crate::iter::FromIterator
/// [`as_inner`]: SourceIter::as_inner
#[unstable(issue = "none", feature = "inplace_iteration")]
#[doc(hidden)]
#[rustc_specialization_trait]
pub unsafe trait SourceIter {
    /// 迭代器管道中的來源階段。
    type Source;

    /// 取回迭代器管道的來源。
    ///
    /// # 安全性
    ///
    /// 實作必須在其生命週期內回傳相同的可變參考，除非被呼叫者替換。
    ///
    /// 呼叫者只能在停止迭代並在提取來源後丟棄迭代器管道時才能替換參考。
    ///
    /// 這意味著迭代器適配器可以依賴來源在迭代期間不會改變，
    /// 但它們在 Drop 實作中不能依賴此假設。
    ///
    /// 實作此方法意味著適配器放棄了對其來源的私有存取，
    /// 只能依賴基於方法接收者型別所做的保證。
    /// 缺乏受限存取也要求適配器必須遵守來源的公開 API，
    /// 即使它們能存取其內部實作。
    ///
    /// 呼叫者反過來必須預期來源可能處於與其公開 API 一致的任何狀態，
    /// 因為介於它與來源之間的適配器擁有相同的存取權。
    /// 特別地，一個適配器可能消耗了比嚴格必要更多的元素。
    ///
    /// 這些要求的整體目標是讓管道的消費者能夠使用：
    /// * 迭代停止後來源中剩餘的任何內容
    /// * 推進消耗性迭代器後變得未使用的記憶體
    ///
    /// [`next()`]: Iterator::next()
    unsafe fn as_inner(&mut self) -> &mut Self::Source;
}

/// 一個迭代器適配器，只要底層迭代器產生的值使 `Try::branch` 回傳
/// `ControlFlow::Continue`，就持續產生輸出。
///
/// 若遇到 `ControlFlow::Break`，迭代器停止並儲存剩餘值。
pub(crate) struct GenericShunt<'a, I, R> {
    iter: I,
    residual: &'a mut Option<R>,
}

/// 處理給定的迭代器，將其視為產生元素的 `Try::Output` 型別。
/// 任何遇到的 `Try::Residual` 都會停止內部迭代器，並傳播回整體結果。
pub(crate) fn try_process<I, T, R, F, U>(iter: I, mut f: F) -> ChangeOutputType<I::Item, U>
where
    I: Iterator<Item: Try<Output = T, Residual = R>>,
    for<'a> F: FnMut(GenericShunt<'a, I, R>) -> U,
    R: Residual<U>,
{
    let mut residual = None;
    let shunt = GenericShunt { iter, residual: &mut residual };
    let value = f(shunt);
    match residual {
        Some(r) => FromResidual::from_residual(r),
        None => Try::from_output(value),
    }
}

impl<I, R> Iterator for GenericShunt<'_, I, R>
where
    I: Iterator<Item: Try<Residual = R>>,
{
    type Item = <I::Item as Try>::Output;

    fn next(&mut self) -> Option<Self::Item> {
        self.try_for_each(ControlFlow::Break).break_value()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.residual.is_some() {
            (0, Some(0))
        } else {
            let (_, upper) = self.iter.size_hint();
            (0, upper)
        }
    }

    fn try_fold<B, F, T>(&mut self, init: B, mut f: F) -> T
    where
        F: FnMut(B, Self::Item) -> T,
        T: Try<Output = B>,
    {
        self.iter
            .try_fold(init, |acc, x| match Try::branch(x) {
                ControlFlow::Continue(x) => ControlFlow::from_try(f(acc, x)),
                ControlFlow::Break(r) => {
                    *self.residual = Some(r);
                    ControlFlow::Break(try { acc })
                }
            })
            .into_try()
    }

    impl_fold_via_try_fold! { fold -> try_fold }
}

#[unstable(issue = "none", feature = "inplace_iteration")]
unsafe impl<I, R> SourceIter for GenericShunt<'_, I, R>
where
    I: SourceIter,
{
    type Source = I::Source;

    #[inline]
    unsafe fn as_inner(&mut self) -> &mut Self::Source {
        // SAFETY: unsafe function forwarding to unsafe function with the same requirements
        unsafe { SourceIter::as_inner(&mut self.iter) }
    }
}

// SAFETY: GenericShunt::next calls `I::try_for_each`, which has to advance `iter`
// in order to return `Some(_)`. Since `iter` has type `I: InPlaceIterable` it's
// guaranteed that at least one item will be moved out from the underlying source.
#[unstable(issue = "none", feature = "inplace_iteration")]
unsafe impl<I, R> InPlaceIterable for GenericShunt<'_, I, R>
where
    I: InPlaceIterable,
{
    const EXPAND_BY: Option<NonZero<usize>> = I::EXPAND_BY;
    const MERGE_BY: Option<NonZero<usize>> = I::MERGE_BY;
}
