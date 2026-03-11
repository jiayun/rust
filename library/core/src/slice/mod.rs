//! 切片的管理與操作。
//!
//! 詳細資訊請參見 [`std::slice`]。
//!
//! [`std::slice`]: ../../std/slice/index.html

#![stable(feature = "rust1", since = "1.0.0")]

use crate::clone::TrivialClone;
use crate::cmp::Ordering::{self, Equal, Greater, Less};
use crate::intrinsics::{exact_div, unchecked_sub};
use crate::marker::Destruct;
use crate::mem::{self, MaybeUninit, SizedTypeProperties};
use crate::num::NonZero;
use crate::ops::{OneSidedRange, OneSidedRangeBound, Range, RangeBounds, RangeInclusive};
use crate::panic::const_panic;
use crate::simd::{self, Simd};
use crate::ub_checks::assert_unsafe_precondition;
use crate::{fmt, hint, ptr, range, slice};

#[unstable(
    feature = "slice_internals",
    issue = "none",
    reason = "exposed from core to be reused in std; use the memchr crate"
)]
#[doc(hidden)]
/// 純 Rust 的 memchr 實作，取自 rust-memchr
pub mod memchr;

#[unstable(
    feature = "slice_internals",
    issue = "none",
    reason = "exposed from core to be reused in std;"
)]
#[doc(hidden)]
pub mod sort;

mod ascii;
mod cmp;
pub(crate) mod index;
mod iter;
mod raw;
mod rotate;
mod specialize;

#[stable(feature = "inherent_ascii_escape", since = "1.60.0")]
pub use ascii::EscapeAscii;
#[unstable(feature = "str_internals", issue = "none")]
#[doc(hidden)]
pub use ascii::is_ascii_simple;
#[stable(feature = "slice_get_slice", since = "1.28.0")]
pub use index::SliceIndex;
#[unstable(feature = "slice_range", issue = "76393")]
pub use index::{range, try_range};
#[stable(feature = "array_windows", since = "1.94.0")]
pub use iter::ArrayWindows;
#[stable(feature = "slice_group_by", since = "1.77.0")]
pub use iter::{ChunkBy, ChunkByMut};
#[stable(feature = "rust1", since = "1.0.0")]
pub use iter::{Chunks, ChunksMut, Windows};
#[stable(feature = "chunks_exact", since = "1.31.0")]
pub use iter::{ChunksExact, ChunksExactMut};
#[stable(feature = "rust1", since = "1.0.0")]
pub use iter::{Iter, IterMut};
#[stable(feature = "rchunks", since = "1.31.0")]
pub use iter::{RChunks, RChunksExact, RChunksExactMut, RChunksMut};
#[stable(feature = "slice_rsplit", since = "1.27.0")]
pub use iter::{RSplit, RSplitMut};
#[stable(feature = "rust1", since = "1.0.0")]
pub use iter::{RSplitN, RSplitNMut, Split, SplitMut, SplitN, SplitNMut};
#[stable(feature = "split_inclusive", since = "1.51.0")]
pub use iter::{SplitInclusive, SplitInclusiveMut};
#[stable(feature = "from_ref", since = "1.28.0")]
pub use raw::{from_mut, from_ref};
#[unstable(feature = "slice_from_ptr_range", issue = "89792")]
pub use raw::{from_mut_ptr_range, from_ptr_range};
#[stable(feature = "rust1", since = "1.0.0")]
pub use raw::{from_raw_parts, from_raw_parts_mut};

/// 計算單側範圍的方向和分割點。
///
/// 這是 `split_off` 和 `split_off_mut` 的輔助函式，回傳
/// 分割的方向（前端或後端）以及分割的索引。
/// 若分割索引會溢位則回傳 `None`。
#[inline]
fn split_point_of(range: impl OneSidedRange<usize>) -> Option<(Direction, usize)> {
    use OneSidedRangeBound::{End, EndInclusive, StartInclusive};

    Some(match range.bound() {
        (StartInclusive, i) => (Direction::Back, i),
        (End, i) => (Direction::Front, i),
        (EndInclusive, i) => (Direction::Front, i.checked_add(1)?),
    })
}

enum Direction {
    Front,
    Back,
}

impl<T> [T] {
    /// 回傳切片中的元素數量。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// assert_eq!(a.len(), 3);
    /// ```
    #[lang = "slice_len_fn"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_len", since = "1.39.0")]
    #[rustc_no_implicit_autorefs]
    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        ptr::metadata(self)
    }

    /// 若切片長度為 0 則回傳 `true`。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// assert!(!a.is_empty());
    ///
    /// let b: &[i32] = &[];
    /// assert!(b.is_empty());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_is_empty", since = "1.39.0")]
    #[rustc_no_implicit_autorefs]
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 回傳切片的第一個元素，若為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = [10, 40, 30];
    /// assert_eq!(Some(&10), v.first());
    ///
    /// let w: &[i32] = &[];
    /// assert_eq!(None, w.first());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_first_last_not_mut", since = "1.56.0")]
    #[inline]
    #[must_use]
    pub const fn first(&self) -> Option<&T> {
        if let [first, ..] = self { Some(first) } else { None }
    }

    /// 回傳切片第一個元素的可變參考，若切片為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some(first) = x.first_mut() {
    ///     *first = 5;
    /// }
    /// assert_eq!(x, &[5, 1, 2]);
    ///
    /// let y: &mut [i32] = &mut [];
    /// assert_eq!(None, y.first_mut());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_first_last", since = "1.83.0")]
    #[inline]
    #[must_use]
    pub const fn first_mut(&mut self) -> Option<&mut T> {
        if let [first, ..] = self { Some(first) } else { None }
    }

    /// 回傳切片的第一個元素及其餘所有元素，若切片為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &[0, 1, 2];
    ///
    /// if let Some((first, elements)) = x.split_first() {
    ///     assert_eq!(first, &0);
    ///     assert_eq!(elements, &[1, 2]);
    /// }
    /// ```
    #[stable(feature = "slice_splits", since = "1.5.0")]
    #[rustc_const_stable(feature = "const_slice_first_last_not_mut", since = "1.56.0")]
    #[inline]
    #[must_use]
    pub const fn split_first(&self) -> Option<(&T, &[T])> {
        if let [first, tail @ ..] = self { Some((first, tail)) } else { None }
    }

    /// 回傳切片的第一個元素及其餘所有元素的可變參考，若切片為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some((first, elements)) = x.split_first_mut() {
    ///     *first = 3;
    ///     elements[0] = 4;
    ///     elements[1] = 5;
    /// }
    /// assert_eq!(x, &[3, 4, 5]);
    /// ```
    #[stable(feature = "slice_splits", since = "1.5.0")]
    #[rustc_const_stable(feature = "const_slice_first_last", since = "1.83.0")]
    #[inline]
    #[must_use]
    pub const fn split_first_mut(&mut self) -> Option<(&mut T, &mut [T])> {
        if let [first, tail @ ..] = self { Some((first, tail)) } else { None }
    }

    /// 回傳切片的最後一個元素及其餘所有元素，若切片為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &[0, 1, 2];
    ///
    /// if let Some((last, elements)) = x.split_last() {
    ///     assert_eq!(last, &2);
    ///     assert_eq!(elements, &[0, 1]);
    /// }
    /// ```
    #[stable(feature = "slice_splits", since = "1.5.0")]
    #[rustc_const_stable(feature = "const_slice_first_last_not_mut", since = "1.56.0")]
    #[inline]
    #[must_use]
    pub const fn split_last(&self) -> Option<(&T, &[T])> {
        if let [init @ .., last] = self { Some((last, init)) } else { None }
    }

    /// 回傳切片的最後一個元素及其餘所有元素的可變參考，若切片為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some((last, elements)) = x.split_last_mut() {
    ///     *last = 3;
    ///     elements[0] = 4;
    ///     elements[1] = 5;
    /// }
    /// assert_eq!(x, &[4, 5, 3]);
    /// ```
    #[stable(feature = "slice_splits", since = "1.5.0")]
    #[rustc_const_stable(feature = "const_slice_first_last", since = "1.83.0")]
    #[inline]
    #[must_use]
    pub const fn split_last_mut(&mut self) -> Option<(&mut T, &mut [T])> {
        if let [init @ .., last] = self { Some((last, init)) } else { None }
    }

    /// 回傳切片的最後一個元素，若切片為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = [10, 40, 30];
    /// assert_eq!(Some(&30), v.last());
    ///
    /// let w: &[i32] = &[];
    /// assert_eq!(None, w.last());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_first_last_not_mut", since = "1.56.0")]
    #[inline]
    #[must_use]
    pub const fn last(&self) -> Option<&T> {
        if let [.., last] = self { Some(last) } else { None }
    }

    /// 回傳切片最後一個元素的可變參考，若切片為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some(last) = x.last_mut() {
    ///     *last = 10;
    /// }
    /// assert_eq!(x, &[0, 1, 10]);
    ///
    /// let y: &mut [i32] = &mut [];
    /// assert_eq!(None, y.last_mut());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_first_last", since = "1.83.0")]
    #[inline]
    #[must_use]
    pub const fn last_mut(&mut self) -> Option<&mut T> {
        if let [.., last] = self { Some(last) } else { None }
    }

    /// 回傳切片前 `N` 個元素的陣列參考。
    ///
    /// 若切片長度不足 `N`，則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let u = [10, 40, 30];
    /// assert_eq!(Some(&[10, 40]), u.first_chunk::<2>());
    ///
    /// let v: &[i32] = &[10];
    /// assert_eq!(None, v.first_chunk::<2>());
    ///
    /// let w: &[i32] = &[];
    /// assert_eq!(Some(&[]), w.first_chunk::<0>());
    /// ```
    #[inline]
    #[stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    #[rustc_const_stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    pub const fn first_chunk<const N: usize>(&self) -> Option<&[T; N]> {
        if self.len() < N {
            None
        } else {
            // SAFETY: We explicitly check for the correct number of elements,
            //   and do not let the reference outlive the slice.
            Some(unsafe { &*(self.as_ptr().cast_array()) })
        }
    }

    /// 回傳切片前 `N` 個元素的可變陣列參考。
    ///
    /// 若切片長度不足 `N`，則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some(first) = x.first_chunk_mut::<2>() {
    ///     first[0] = 5;
    ///     first[1] = 4;
    /// }
    /// assert_eq!(x, &[5, 4, 2]);
    ///
    /// assert_eq!(None, x.first_chunk_mut::<4>());
    /// ```
    #[inline]
    #[stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    #[rustc_const_stable(feature = "const_slice_first_last_chunk", since = "1.83.0")]
    pub const fn first_chunk_mut<const N: usize>(&mut self) -> Option<&mut [T; N]> {
        if self.len() < N {
            None
        } else {
            // SAFETY: We explicitly check for the correct number of elements,
            //   do not let the reference outlive the slice,
            //   and require exclusive access to the entire slice to mutate the chunk.
            Some(unsafe { &mut *(self.as_mut_ptr().cast_array()) })
        }
    }

    /// 回傳切片前 `N` 個元素的陣列參考以及剩餘切片。
    ///
    /// 若切片長度不足 `N`，則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &[0, 1, 2];
    ///
    /// if let Some((first, elements)) = x.split_first_chunk::<2>() {
    ///     assert_eq!(first, &[0, 1]);
    ///     assert_eq!(elements, &[2]);
    /// }
    ///
    /// assert_eq!(None, x.split_first_chunk::<4>());
    /// ```
    #[inline]
    #[stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    #[rustc_const_stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    pub const fn split_first_chunk<const N: usize>(&self) -> Option<(&[T; N], &[T])> {
        let Some((first, tail)) = self.split_at_checked(N) else { return None };

        // SAFETY: We explicitly check for the correct number of elements,
        //   and do not let the references outlive the slice.
        Some((unsafe { &*(first.as_ptr().cast_array()) }, tail))
    }

    /// 回傳切片前 `N` 個元素的可變陣列參考以及剩餘切片。
    ///
    /// 若切片長度不足 `N`，則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some((first, elements)) = x.split_first_chunk_mut::<2>() {
    ///     first[0] = 3;
    ///     first[1] = 4;
    ///     elements[0] = 5;
    /// }
    /// assert_eq!(x, &[3, 4, 5]);
    ///
    /// assert_eq!(None, x.split_first_chunk_mut::<4>());
    /// ```
    #[inline]
    #[stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    #[rustc_const_stable(feature = "const_slice_first_last_chunk", since = "1.83.0")]
    pub const fn split_first_chunk_mut<const N: usize>(
        &mut self,
    ) -> Option<(&mut [T; N], &mut [T])> {
        let Some((first, tail)) = self.split_at_mut_checked(N) else { return None };

        // SAFETY: We explicitly check for the correct number of elements,
        //   do not let the reference outlive the slice,
        //   and enforce exclusive mutability of the chunk by the split.
        Some((unsafe { &mut *(first.as_mut_ptr().cast_array()) }, tail))
    }

    /// 回傳切片最後 `N` 個元素的陣列參考以及剩餘切片。
    ///
    /// 若切片長度不足 `N`，則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &[0, 1, 2];
    ///
    /// if let Some((elements, last)) = x.split_last_chunk::<2>() {
    ///     assert_eq!(elements, &[0]);
    ///     assert_eq!(last, &[1, 2]);
    /// }
    ///
    /// assert_eq!(None, x.split_last_chunk::<4>());
    /// ```
    #[inline]
    #[stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    #[rustc_const_stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    pub const fn split_last_chunk<const N: usize>(&self) -> Option<(&[T], &[T; N])> {
        let Some(index) = self.len().checked_sub(N) else { return None };
        let (init, last) = self.split_at(index);

        // SAFETY: We explicitly check for the correct number of elements,
        //   and do not let the references outlive the slice.
        Some((init, unsafe { &*(last.as_ptr().cast_array()) }))
    }

    /// 回傳切片最後 `N` 個元素的可變陣列參考以及剩餘切片。
    ///
    /// 若切片長度不足 `N`，則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some((elements, last)) = x.split_last_chunk_mut::<2>() {
    ///     last[0] = 3;
    ///     last[1] = 4;
    ///     elements[0] = 5;
    /// }
    /// assert_eq!(x, &[5, 3, 4]);
    ///
    /// assert_eq!(None, x.split_last_chunk_mut::<4>());
    /// ```
    #[inline]
    #[stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    #[rustc_const_stable(feature = "const_slice_first_last_chunk", since = "1.83.0")]
    pub const fn split_last_chunk_mut<const N: usize>(
        &mut self,
    ) -> Option<(&mut [T], &mut [T; N])> {
        let Some(index) = self.len().checked_sub(N) else { return None };
        let (init, last) = self.split_at_mut(index);

        // SAFETY: We explicitly check for the correct number of elements,
        //   do not let the reference outlive the slice,
        //   and enforce exclusive mutability of the chunk by the split.
        Some((init, unsafe { &mut *(last.as_mut_ptr().cast_array()) }))
    }

    /// 回傳切片最後 `N` 個元素的陣列參考。
    ///
    /// 若切片長度不足 `N`，則回傳 `None`。
    ///
    /// # Examples
    ///
    /// ```
    /// let u = [10, 40, 30];
    /// assert_eq!(Some(&[40, 30]), u.last_chunk::<2>());
    ///
    /// let v: &[i32] = &[10];
    /// assert_eq!(None, v.last_chunk::<2>());
    ///
    /// let w: &[i32] = &[];
    /// assert_eq!(Some(&[]), w.last_chunk::<0>());
    /// ```
    #[inline]
    #[stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    #[rustc_const_stable(feature = "const_slice_last_chunk", since = "1.80.0")]
    pub const fn last_chunk<const N: usize>(&self) -> Option<&[T; N]> {
        // FIXME(const-hack): Without const traits, we need this instead of `get`.
        let Some(index) = self.len().checked_sub(N) else { return None };
        let (_, last) = self.split_at(index);

        // SAFETY: We explicitly check for the correct number of elements,
        //   and do not let the references outlive the slice.
        Some(unsafe { &*(last.as_ptr().cast_array()) })
    }

    /// 回傳切片最後 `N` 個元素的可變陣列參考。
    ///
    /// 若切片長度不足 `N`，則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some(last) = x.last_chunk_mut::<2>() {
    ///     last[0] = 10;
    ///     last[1] = 20;
    /// }
    /// assert_eq!(x, &[0, 10, 20]);
    ///
    /// assert_eq!(None, x.last_chunk_mut::<4>());
    /// ```
    #[inline]
    #[stable(feature = "slice_first_last_chunk", since = "1.77.0")]
    #[rustc_const_stable(feature = "const_slice_first_last_chunk", since = "1.83.0")]
    pub const fn last_chunk_mut<const N: usize>(&mut self) -> Option<&mut [T; N]> {
        // FIXME(const-hack): Without const traits, we need this instead of `get`.
        let Some(index) = self.len().checked_sub(N) else { return None };
        let (_, last) = self.split_at_mut(index);

        // SAFETY: We explicitly check for the correct number of elements,
        //   do not let the reference outlive the slice,
        //   and require exclusive access to the entire slice to mutate the chunk.
        Some(unsafe { &mut *(last.as_mut_ptr().cast_array()) })
    }

    /// 根據索引型別回傳元素或子切片的參考。
    ///
    /// - 若給定位置，則回傳該位置元素的參考，越界時回傳 `None`。
    /// - 若給定範圍，則回傳對應範圍的子切片，越界時回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = [10, 40, 30];
    /// assert_eq!(Some(&40), v.get(1));
    /// assert_eq!(Some(&[10, 40][..]), v.get(0..2));
    /// assert_eq!(None, v.get(3));
    /// assert_eq!(None, v.get(0..4));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_no_implicit_autorefs]
    #[inline]
    #[must_use]
    #[rustc_const_unstable(feature = "const_index", issue = "143775")]
    pub const fn get<I>(&self, index: I) -> Option<&I::Output>
    where
        I: [const] SliceIndex<Self>,
    {
        index.get(self)
    }

    /// 根據索引型別（參見 [`get`][slice::get]）回傳元素或子切片的可變參考，
    /// 若索引越界則回傳 `None`。
    ///
    /// [`get`]: slice::get
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [0, 1, 2];
    ///
    /// if let Some(elem) = x.get_mut(1) {
    ///     *elem = 42;
    /// }
    /// assert_eq!(x, &[0, 42, 2]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_no_implicit_autorefs]
    #[inline]
    #[must_use]
    #[rustc_const_unstable(feature = "const_index", issue = "143775")]
    pub const fn get_mut<I>(&mut self, index: I) -> Option<&mut I::Output>
    where
        I: [const] SliceIndex<Self>,
    {
        index.get_mut(self)
    }

    /// 回傳元素或子切片的參考，不進行邊界檢查。
    ///
    /// 安全的替代方案請參見 [`get`][slice::get]。
    ///
    /// # 安全性
    ///
    /// 以越界索引呼叫此方法是*[未定義行為][undefined behavior]*，
    /// 即使最終參考未被使用也是如此。
    ///
    /// 可以把它視為 `.get(index).unwrap_unchecked()`。呼叫
    /// `.get_unchecked(len)` 是未定義行為，即使你立即將其轉換為指標也是如此。
    /// 呼叫 `.get_unchecked(..len + 1)`、`.get_unchecked(..=len)` 等類似操作
    /// 同樣是未定義行為。
    ///
    /// [`get`]: slice::get
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &[1, 2, 4];
    ///
    /// unsafe {
    ///     assert_eq!(x.get_unchecked(1), &2);
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_no_implicit_autorefs]
    #[inline]
    #[must_use]
    #[track_caller]
    #[rustc_const_unstable(feature = "const_index", issue = "143775")]
    pub const unsafe fn get_unchecked<I>(&self, index: I) -> &I::Output
    where
        I: [const] SliceIndex<Self>,
    {
        // SAFETY: the caller must uphold most of the safety requirements for `get_unchecked`;
        // the slice is dereferenceable because `self` is a safe reference.
        // The returned pointer is safe because impls of `SliceIndex` have to guarantee that it is.
        unsafe { &*index.get_unchecked(self) }
    }

    /// 回傳元素或子切片的可變參考，不進行邊界檢查。
    ///
    /// 安全的替代方案請參見 [`get_mut`][slice::get_mut]。
    ///
    /// # 安全性
    ///
    /// 以越界索引呼叫此方法是*[未定義行為][undefined behavior]*，
    /// 即使最終參考未被使用也是如此。
    ///
    /// 可以把它視為 `.get_mut(index).unwrap_unchecked()`。呼叫
    /// `.get_unchecked_mut(len)` 是未定義行為，即使你立即將其轉換為指標也是如此。
    /// 呼叫 `.get_unchecked_mut(..len + 1)`、`.get_unchecked_mut(..=len)` 等類似操作
    /// 同樣是未定義行為。
    ///
    /// [`get_mut`]: slice::get_mut
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [1, 2, 4];
    ///
    /// unsafe {
    ///     let elem = x.get_unchecked_mut(1);
    ///     *elem = 13;
    /// }
    /// assert_eq!(x, &[1, 13, 4]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_no_implicit_autorefs]
    #[inline]
    #[must_use]
    #[track_caller]
    #[rustc_const_unstable(feature = "const_index", issue = "143775")]
    pub const unsafe fn get_unchecked_mut<I>(&mut self, index: I) -> &mut I::Output
    where
        I: [const] SliceIndex<Self>,
    {
        // SAFETY: the caller must uphold the safety requirements for `get_unchecked_mut`;
        // the slice is dereferenceable because `self` is a safe reference.
        // The returned pointer is safe because impls of `SliceIndex` have to guarantee that it is.
        unsafe { &mut *index.get_unchecked_mut(self) }
    }

    /// 回傳指向切片緩衝區的原始指標。
    ///
    /// 呼叫者必須確保切片的生命週期長於此函式回傳的指標，否則指標將成為懸空指標。
    ///
    /// 呼叫者還必須確保此指標（非遞移性地）所指向的記憶體永遠不會透過此指標或從中衍生的任何
    /// 指標進行寫入（`UnsafeCell` 內部除外）。若需要修改切片內容，請使用
    /// [`as_mut_ptr`][slice::as_mut_ptr]。
    ///
    /// 修改此切片所參考的容器可能導致其緩衝區被重新配置，這也會使所有指向它的指標失效。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &[1, 2, 4];
    /// let x_ptr = x.as_ptr();
    ///
    /// unsafe {
    ///     for i in 0..x.len() {
    ///         assert_eq!(x.get_unchecked(i), &*x_ptr.add(i));
    ///     }
    /// }
    /// ```
    ///
    /// [`as_mut_ptr`]: slice::as_mut_ptr
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_as_ptr", since = "1.32.0")]
    #[rustc_never_returns_null_ptr]
    #[rustc_as_ptr]
    #[inline(always)]
    #[must_use]
    pub const fn as_ptr(&self) -> *const T {
        self as *const [T] as *const T
    }

    /// 回傳指向切片緩衝區的不安全可變指標。
    ///
    /// 呼叫者必須確保切片的生命週期長於此函式回傳的指標，否則指標將成為懸空指標。
    ///
    /// 修改此切片所參考的容器可能導致其緩衝區被重新配置，這也會使所有指向它的指標失效。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [1, 2, 4];
    /// let x_ptr = x.as_mut_ptr();
    ///
    /// unsafe {
    ///     for i in 0..x.len() {
    ///         *x_ptr.add(i) += 2;
    ///     }
    /// }
    /// assert_eq!(x, &[3, 4, 6]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[rustc_never_returns_null_ptr]
    #[rustc_as_ptr]
    #[inline(always)]
    #[must_use]
    pub const fn as_mut_ptr(&mut self) -> *mut T {
        self as *mut [T] as *mut T
    }

    /// 回傳橫跨切片的兩個原始指標。
    ///
    /// 回傳的範圍是半開區間，這表示結束指標指向切片最後一個元素*之後一個位置*。
    /// 因此，空切片由兩個相等的指標表示，兩個指標之間的差值代表切片的大小。
    ///
    /// 使用這些指標時請參閱 [`as_ptr`][slice::as_ptr] 的警告說明。結束指標需要格外小心，
    /// 因為它並不指向切片中的有效元素。
    ///
    /// 此函式在與外部介面互動時非常有用，這些介面使用兩個指標來參考記憶體中的元素範圍，
    /// 這在 C++ 中很常見。
    ///
    /// 也可以用來檢查指向元素的指標是否參考此切片中的元素：
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// let x = &a[1] as *const _;
    /// let y = &5 as *const _;
    ///
    /// assert!(a.as_ptr_range().contains(&x));
    /// assert!(!a.as_ptr_range().contains(&y));
    /// ```
    ///
    /// [`as_ptr`]: slice::as_ptr
    #[stable(feature = "slice_ptr_range", since = "1.48.0")]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline]
    #[must_use]
    pub const fn as_ptr_range(&self) -> Range<*const T> {
        let start = self.as_ptr();
        // SAFETY: The `add` here is safe, because:
        //
        //   - Both pointers are part of the same object, as pointing directly
        //     past the object also counts.
        //
        //   - The size of the slice is never larger than `isize::MAX` bytes, as
        //     noted here:
        //       - https://github.com/rust-lang/unsafe-code-guidelines/issues/102#issuecomment-473340447
        //       - https://doc.rust-lang.org/reference/behavior-considered-undefined.html
        //       - https://doc.rust-lang.org/core/slice/fn.from_raw_parts.html#safety
        //     (This doesn't seem normative yet, but the very same assumption is
        //     made in many places, including the Index implementation of slices.)
        //
        //   - There is no wrapping around involved, as slices do not wrap past
        //     the end of the address space.
        //
        // See the documentation of [`pointer::add`].
        let end = unsafe { start.add(self.len()) };
        start..end
    }

    /// 回傳橫跨切片的兩個不安全可變指標。
    ///
    /// 回傳的範圍是半開區間，這表示結束指標指向切片最後一個元素*之後一個位置*。
    /// 因此，空切片由兩個相等的指標表示，兩個指標之間的差值代表切片的大小。
    ///
    /// 使用這些指標時請參閱 [`as_mut_ptr`][slice::as_mut_ptr] 的警告說明。結束指標需要格外小心，
    /// 因為它並不指向切片中的有效元素。
    ///
    /// 此函式在與外部介面互動時非常有用，這些介面使用兩個指標來參考記憶體中的元素範圍，
    /// 這在 C++ 中很常見。
    ///
    /// [`as_mut_ptr`]: slice::as_mut_ptr
    #[stable(feature = "slice_ptr_range", since = "1.48.0")]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline]
    #[must_use]
    pub const fn as_mut_ptr_range(&mut self) -> Range<*mut T> {
        let start = self.as_mut_ptr();
        // SAFETY: See as_ptr_range() above for why `add` here is safe.
        let end = unsafe { start.add(self.len()) };
        start..end
    }

    /// 取得底層陣列的參考。
    ///
    /// 若 `N` 不完全等於 `self` 的長度，則此方法回傳 `None`。
    #[stable(feature = "core_slice_as_array", since = "1.93.0")]
    #[rustc_const_stable(feature = "core_slice_as_array", since = "1.93.0")]
    #[inline]
    #[must_use]
    pub const fn as_array<const N: usize>(&self) -> Option<&[T; N]> {
        if self.len() == N {
            let ptr = self.as_ptr().cast_array();

            // SAFETY: The underlying array of a slice can be reinterpreted as an actual array `[T; N]` if `N` is not greater than the slice's length.
            let me = unsafe { &*ptr };
            Some(me)
        } else {
            None
        }
    }

    /// 取得切片底層陣列的可變參考。
    ///
    /// 若 `N` 不完全等於 `self` 的長度，則此方法回傳 `None`。
    #[stable(feature = "core_slice_as_array", since = "1.93.0")]
    #[rustc_const_stable(feature = "core_slice_as_array", since = "1.93.0")]
    #[inline]
    #[must_use]
    pub const fn as_mut_array<const N: usize>(&mut self) -> Option<&mut [T; N]> {
        if self.len() == N {
            let ptr = self.as_mut_ptr().cast_array();

            // SAFETY: The underlying array of a slice can be reinterpreted as an actual array `[T; N]` if `N` is not greater than the slice's length.
            let me = unsafe { &mut *ptr };
            Some(me)
        } else {
            None
        }
    }

    /// 交換切片中的兩個元素。
    ///
    /// 若 `a` 等於 `b`，則保證元素值不會改變。
    ///
    /// # 參數
    ///
    /// * a - 第一個元素的索引
    /// * b - 第二個元素的索引
    ///
    /// # 恐慌
    ///
    /// 若 `a` 或 `b` 越界則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = ["a", "b", "c", "d", "e"];
    /// v.swap(2, 4);
    /// assert!(v == ["a", "b", "e", "d", "c"]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_swap", since = "1.85.0")]
    #[inline]
    #[track_caller]
    pub const fn swap(&mut self, a: usize, b: usize) {
        // FIXME: use swap_unchecked here (https://github.com/rust-lang/rust/pull/88540#issuecomment-944344343)
        // Can't take two mutable loans from one vector, so instead use raw pointers.
        let pa = &raw mut self[a];
        let pb = &raw mut self[b];
        // SAFETY: `pa` and `pb` have been created from safe mutable references and refer
        // to elements in the slice and therefore are guaranteed to be valid and aligned.
        // Note that accessing the elements behind `a` and `b` is checked and will
        // panic when out of bounds.
        unsafe {
            ptr::swap(pa, pb);
        }
    }

    /// 交換切片中的兩個元素，不進行邊界檢查。
    ///
    /// 安全的替代方案請參見 [`swap`][slice::swap]。
    ///
    /// # 參數
    ///
    /// * a - 第一個元素的索引
    /// * b - 第二個元素的索引
    ///
    /// # 安全性
    ///
    /// 以越界索引呼叫此方法是*[未定義行為][undefined behavior]*。
    /// 呼叫者必須確保 `a < self.len()` 且 `b < self.len()`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_swap_unchecked)]
    ///
    /// let mut v = ["a", "b", "c", "d"];
    /// // SAFETY: we know that 1 and 3 are both indices of the slice
    /// unsafe { v.swap_unchecked(1, 3) };
    /// assert!(v == ["a", "d", "c", "b"]);
    /// ```
    ///
    /// [`swap`]: slice::swap
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    #[unstable(feature = "slice_swap_unchecked", issue = "88539")]
    #[track_caller]
    pub const unsafe fn swap_unchecked(&mut self, a: usize, b: usize) {
        assert_unsafe_precondition!(
            check_library_ub,
            "slice::swap_unchecked requires that the indices are within the slice",
            (
                len: usize = self.len(),
                a: usize = a,
                b: usize = b,
            ) => a < len && b < len,
        );

        let ptr = self.as_mut_ptr();
        // SAFETY: caller has to guarantee that `a < self.len()` and `b < self.len()`
        unsafe {
            ptr::swap(ptr.add(a), ptr.add(b));
        }
    }

    /// 就地反轉切片中元素的順序。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [1, 2, 3];
    /// v.reverse();
    /// assert!(v == [3, 2, 1]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_reverse", since = "1.90.0")]
    #[inline]
    pub const fn reverse(&mut self) {
        let half_len = self.len() / 2;
        let Range { start, end } = self.as_mut_ptr_range();

        // These slices will skip the middle item for an odd length,
        // since that one doesn't need to move.
        let (front_half, back_half) =
            // SAFETY: Both are subparts of the original slice, so the memory
            // range is valid, and they don't overlap because they're each only
            // half (or less) of the original slice.
            unsafe {
                (
                    slice::from_raw_parts_mut(start, half_len),
                    slice::from_raw_parts_mut(end.sub(half_len), half_len),
                )
            };

        // Introducing a function boundary here means that the two halves
        // get `noalias` markers, allowing better optimization as LLVM
        // knows that they're disjoint, unlike in the original slice.
        revswap(front_half, back_half, half_len);

        #[inline]
        const fn revswap<T>(a: &mut [T], b: &mut [T], n: usize) {
            debug_assert!(a.len() == n);
            debug_assert!(b.len() == n);

            // Because this function is first compiled in isolation,
            // this check tells LLVM that the indexing below is
            // in-bounds. Then after inlining -- once the actual
            // lengths of the slices are known -- it's removed.
            // FIXME(const_trait_impl) replace with let (a, b) = (&mut a[..n], &mut b[..n]);
            let (a, _) = a.split_at_mut(n);
            let (b, _) = b.split_at_mut(n);

            let mut i = 0;
            while i < n {
                mem::swap(&mut a[i], &mut b[n - 1 - i]);
                i += 1;
            }
        }
    }

    /// 回傳切片的迭代器。
    ///
    /// 迭代器從頭到尾依序產出所有元素。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &[1, 2, 4];
    /// let mut iterator = x.iter();
    ///
    /// assert_eq!(iterator.next(), Some(&1));
    /// assert_eq!(iterator.next(), Some(&2));
    /// assert_eq!(iterator.next(), Some(&4));
    /// assert_eq!(iterator.next(), None);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[rustc_diagnostic_item = "slice_iter"]
    pub const fn iter(&self) -> Iter<'_, T> {
        Iter::new(self)
    }

    /// 回傳允許修改每個值的迭代器。
    ///
    /// 迭代器從頭到尾依序產出所有元素。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [1, 2, 4];
    /// for elem in x.iter_mut() {
    ///     *elem += 2;
    /// }
    /// assert_eq!(x, &[3, 4, 6]);
    /// ```
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub const fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut::new(self)
    }

    /// 回傳長度為 `size` 的所有連續視窗的迭代器。視窗之間相互重疊。
    /// 若切片比 `size` 短，迭代器不產出任何值。
    ///
    /// # 恐慌
    ///
    /// 若 `size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = ['l', 'o', 'r', 'e', 'm'];
    /// let mut iter = slice.windows(3);
    /// assert_eq!(iter.next().unwrap(), &['l', 'o', 'r']);
    /// assert_eq!(iter.next().unwrap(), &['o', 'r', 'e']);
    /// assert_eq!(iter.next().unwrap(), &['r', 'e', 'm']);
    /// assert!(iter.next().is_none());
    /// ```
    ///
    /// 若切片比 `size` 短：
    ///
    /// ```
    /// let slice = ['f', 'o', 'o'];
    /// let mut iter = slice.windows(4);
    /// assert!(iter.next().is_none());
    /// ```
    ///
    /// 因為 [Iterator] 特徵無法表示所需的生命週期，所以不存在 `windows` 對應的
    /// `windows_mut`；`[0,1,2].windows_mut(2).collect()` 會違反[參考規則][the rules of references]
    ///（雖然 [LendingIterator] 的類比是可能的）。有時可以改用
    /// [`Cell::as_slice_of_cells`](crate::cell::Cell::as_slice_of_cells) 配合 `windows`：
    ///
    /// [the rules of references]: https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html#the-rules-of-references
    /// [LendingIterator]: https://blog.rust-lang.org/2022/10/28/gats-stabilization.html
    /// ```
    /// use std::cell::Cell;
    ///
    /// let mut array = ['R', 'u', 's', 't', ' ', '2', '0', '1', '5'];
    /// let slice = &mut array[..];
    /// let slice_of_cells: &[Cell<char>] = Cell::from_mut(slice).as_slice_of_cells();
    /// for w in slice_of_cells.windows(3) {
    ///     Cell::swap(&w[0], &w[2]);
    /// }
    /// assert_eq!(array, ['s', 't', ' ', '2', '0', '1', '5', 'u', 'R']);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn windows(&self, size: usize) -> Windows<'_, T> {
        let size = NonZero::new(size).expect("window size must be non-zero");
        Windows::new(self, size)
    }

    /// 回傳迭代器，每次從切片開頭產出 `chunk_size` 個元素。
    ///
    /// 區塊為切片且不重疊。若 `chunk_size` 無法整除切片長度，則最後一個區塊的
    /// 長度將不足 `chunk_size`。
    ///
    /// 若需要每次都精確回傳 `chunk_size` 個元素的迭代器，請參見 [`chunks_exact`][slice::chunks_exact]；
    /// 若需要從切片末端開始的相同迭代器，請參見 [`rchunks`][slice::rchunks]。
    ///
    /// 若 `chunk_size` 是常數，考慮改用 [`as_chunks`][slice::as_chunks]，
    /// 它會回傳精確長度陣列的參考，而非切片。
    ///
    /// # 恐慌
    ///
    /// 若 `chunk_size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = ['l', 'o', 'r', 'e', 'm'];
    /// let mut iter = slice.chunks(2);
    /// assert_eq!(iter.next().unwrap(), &['l', 'o']);
    /// assert_eq!(iter.next().unwrap(), &['r', 'e']);
    /// assert_eq!(iter.next().unwrap(), &['m']);
    /// assert!(iter.next().is_none());
    /// ```
    ///
    /// [`chunks_exact`]: slice::chunks_exact
    /// [`rchunks`]: slice::rchunks
    /// [`as_chunks`]: slice::as_chunks
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn chunks(&self, chunk_size: usize) -> Chunks<'_, T> {
        assert!(chunk_size != 0, "chunk size must be non-zero");
        Chunks::new(self, chunk_size)
    }

    /// 回傳迭代器，每次從切片開頭產出 `chunk_size` 個可變元素。
    ///
    /// 區塊為可變切片且不重疊。若 `chunk_size` 無法整除切片長度，則最後一個區塊的
    /// 長度將不足 `chunk_size`。
    ///
    /// 若需要每次都精確回傳 `chunk_size` 個元素的迭代器，請參見
    /// [`chunks_exact_mut`][slice::chunks_exact_mut]；若需要從切片末端開始的相同迭代器，
    /// 請參見 [`rchunks_mut`][slice::rchunks_mut]。
    ///
    /// 若 `chunk_size` 是常數，考慮改用 [`as_chunks_mut`][slice::as_chunks_mut]，
    /// 它會回傳精確長度陣列的參考，而非切片。
    ///
    /// # 恐慌
    ///
    /// 若 `chunk_size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &mut [0, 0, 0, 0, 0];
    /// let mut count = 1;
    ///
    /// for chunk in v.chunks_mut(2) {
    ///     for elem in chunk.iter_mut() {
    ///         *elem += count;
    ///     }
    ///     count += 1;
    /// }
    /// assert_eq!(v, &[1, 1, 2, 2, 3]);
    /// ```
    ///
    /// [`chunks_exact_mut`]: slice::chunks_exact_mut
    /// [`rchunks_mut`]: slice::rchunks_mut
    /// [`as_chunks_mut`]: slice::as_chunks_mut
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn chunks_mut(&mut self, chunk_size: usize) -> ChunksMut<'_, T> {
        assert!(chunk_size != 0, "chunk size must be non-zero");
        ChunksMut::new(self, chunk_size)
    }

    /// 回傳迭代器，每次從切片開頭精確產出 `chunk_size` 個元素。
    ///
    /// 區塊為切片且不重疊。若 `chunk_size` 無法整除切片長度，則最後至多 `chunk_size-1`
    /// 個元素將被省略，可透過迭代器的 `remainder` 函式取得。
    ///
    /// 由於每個區塊恰好有 `chunk_size` 個元素，編譯器通常能比 [`chunks`][slice::chunks]
    /// 的情況更好地最佳化生成的程式碼。
    ///
    /// 若需要也回傳餘數作為較小區塊的迭代器，請參見 [`chunks`][slice::chunks]；
    /// 若需要從切片末端開始的相同迭代器，請參見 [`rchunks_exact`][slice::rchunks_exact]。
    ///
    /// 若 `chunk_size` 是常數，考慮改用 [`as_chunks`][slice::as_chunks]，
    /// 它會回傳精確長度陣列的參考，而非切片。
    ///
    /// # 恐慌
    ///
    /// 若 `chunk_size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = ['l', 'o', 'r', 'e', 'm'];
    /// let mut iter = slice.chunks_exact(2);
    /// assert_eq!(iter.next().unwrap(), &['l', 'o']);
    /// assert_eq!(iter.next().unwrap(), &['r', 'e']);
    /// assert!(iter.next().is_none());
    /// assert_eq!(iter.remainder(), &['m']);
    /// ```
    ///
    /// [`chunks`]: slice::chunks
    /// [`rchunks_exact`]: slice::rchunks_exact
    /// [`as_chunks`]: slice::as_chunks
    #[stable(feature = "chunks_exact", since = "1.31.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn chunks_exact(&self, chunk_size: usize) -> ChunksExact<'_, T> {
        assert!(chunk_size != 0, "chunk size must be non-zero");
        ChunksExact::new(self, chunk_size)
    }

    /// 回傳迭代器，每次從切片開頭精確產出 `chunk_size` 個可變元素。
    ///
    /// 區塊為可變切片且不重疊。若 `chunk_size` 無法整除切片長度，則最後至多 `chunk_size-1`
    /// 個元素將被省略，可透過迭代器的 `into_remainder` 函式取得。
    ///
    /// 由於每個區塊恰好有 `chunk_size` 個元素，編譯器通常能比
    /// [`chunks_mut`][slice::chunks_mut] 的情況更好地最佳化生成的程式碼。
    ///
    /// 若需要也回傳餘數作為較小區塊的迭代器，請參見 [`chunks_mut`][slice::chunks_mut]；
    /// 若需要從切片末端開始的相同迭代器，請參見 [`rchunks_exact_mut`][slice::rchunks_exact_mut]。
    ///
    /// 若 `chunk_size` 是常數，考慮改用 [`as_chunks_mut`][slice::as_chunks_mut]，
    /// 它會回傳精確長度陣列的參考，而非切片。
    ///
    /// # 恐慌
    ///
    /// 若 `chunk_size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &mut [0, 0, 0, 0, 0];
    /// let mut count = 1;
    ///
    /// for chunk in v.chunks_exact_mut(2) {
    ///     for elem in chunk.iter_mut() {
    ///         *elem += count;
    ///     }
    ///     count += 1;
    /// }
    /// assert_eq!(v, &[1, 1, 2, 2, 0]);
    /// ```
    ///
    /// [`chunks_mut`]: slice::chunks_mut
    /// [`rchunks_exact_mut`]: slice::rchunks_exact_mut
    /// [`as_chunks_mut`]: slice::as_chunks_mut
    #[stable(feature = "chunks_exact", since = "1.31.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn chunks_exact_mut(&mut self, chunk_size: usize) -> ChunksExactMut<'_, T> {
        assert!(chunk_size != 0, "chunk size must be non-zero");
        ChunksExactMut::new(self, chunk_size)
    }

    /// 將切片分割為 `N` 個元素陣列的切片，假設沒有餘數。
    ///
    /// 此方法是 [`as_flattened`][slice::as_flattened] 的逆操作。
    ///
    /// [`as_flattened`]: slice::as_flattened
    ///
    /// 由於此方法是 `unsafe` 的，請考慮是否可以改用 [`as_chunks`][slice::as_chunks] 或
    /// [`as_rchunks`][slice::as_rchunks]，例如透過
    /// `if let (chunks, []) = slice.as_chunks()` 或
    /// `let (chunks, []) = slice.as_chunks() else { unreachable!() };`。
    ///
    /// [`as_chunks`]: slice::as_chunks
    /// [`as_rchunks`]: slice::as_rchunks
    ///
    /// # 安全性
    ///
    /// 僅在以下條件時才能呼叫此方法：
    /// - 切片能精確分割為 `N` 個元素的區塊（即 `self.len() % N == 0`）。
    /// - `N != 0`。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice: &[char] = &['l', 'o', 'r', 'e', 'm', '!'];
    /// let chunks: &[[char; 1]] =
    ///     // SAFETY: 1-element chunks never have remainder
    ///     unsafe { slice.as_chunks_unchecked() };
    /// assert_eq!(chunks, &[['l'], ['o'], ['r'], ['e'], ['m'], ['!']]);
    /// let chunks: &[[char; 3]] =
    ///     // SAFETY: The slice length (6) is a multiple of 3
    ///     unsafe { slice.as_chunks_unchecked() };
    /// assert_eq!(chunks, &[['l', 'o', 'r'], ['e', 'm', '!']]);
    ///
    /// // These would be unsound:
    /// // let chunks: &[[_; 5]] = slice.as_chunks_unchecked() // The slice length is not a multiple of 5
    /// // let chunks: &[[_; 0]] = slice.as_chunks_unchecked() // Zero-length chunks are never allowed
    /// ```
    #[stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[rustc_const_stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[inline]
    #[must_use]
    #[track_caller]
    pub const unsafe fn as_chunks_unchecked<const N: usize>(&self) -> &[[T; N]] {
        assert_unsafe_precondition!(
            check_language_ub,
            "slice::as_chunks_unchecked requires `N != 0` and the slice to split exactly into `N`-element chunks",
            (n: usize = N, len: usize = self.len()) => n != 0 && len.is_multiple_of(n),
        );
        // SAFETY: Caller must guarantee that `N` is nonzero and exactly divides the slice length
        let new_len = unsafe { exact_div(self.len(), N) };
        // SAFETY: We cast a slice of `new_len * N` elements into
        // a slice of `new_len` many `N` elements chunks.
        unsafe { from_raw_parts(self.as_ptr().cast(), new_len) }
    }

    /// 將切片分割為從切片開頭開始的 `N` 個元素陣列切片，
    /// 以及長度嚴格小於 `N` 的餘數切片。
    ///
    /// 餘數具有除法意義。給定 `let (chunks, remainder) = slice.as_chunks()`，則：
    /// - `chunks.len()` 等於 `slice.len() / N`，
    /// - `remainder.len()` 等於 `slice.len() % N`，以及
    /// - `slice.len()` 等於 `chunks.len() * N + remainder.len()`。
    ///
    /// 可以使用 [`as_flattened`][slice::as_flattened] 將區塊展平回 `T` 的切片。
    ///
    /// [`as_flattened`]: slice::as_flattened
    ///
    /// # 恐慌
    ///
    /// 若 `N` 為零則發生恐慌。
    ///
    /// 請注意，此檢查是針對 const 泛型參數而非執行期值，因此特定的單型化版本
    /// 要麼始終恐慌，要麼永遠不會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = ['l', 'o', 'r', 'e', 'm'];
    /// let (chunks, remainder) = slice.as_chunks();
    /// assert_eq!(chunks, &[['l', 'o'], ['r', 'e']]);
    /// assert_eq!(remainder, &['m']);
    /// ```
    ///
    /// 若預期切片長度是精確的倍數，可以結合 `let`-`else` 和空切片模式：
    /// ```
    /// let slice = ['R', 'u', 's', 't'];
    /// let (chunks, []) = slice.as_chunks::<2>() else {
    ///     panic!("slice didn't have even length")
    /// };
    /// assert_eq!(chunks, &[['R', 'u'], ['s', 't']]);
    /// ```
    #[stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[rustc_const_stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[inline]
    #[track_caller]
    #[must_use]
    pub const fn as_chunks<const N: usize>(&self) -> (&[[T; N]], &[T]) {
        assert!(N != 0, "chunk size must be non-zero");
        let len_rounded_down = self.len() / N * N;
        // SAFETY: The rounded-down value is always the same or smaller than the
        // original length, and thus must be in-bounds of the slice.
        let (multiple_of_n, remainder) = unsafe { self.split_at_unchecked(len_rounded_down) };
        // SAFETY: We already panicked for zero, and ensured by construction
        // that the length of the subslice is a multiple of N.
        let array_slice = unsafe { multiple_of_n.as_chunks_unchecked() };
        (array_slice, remainder)
    }

    /// 將切片分割為從切片末端開始的 `N` 個元素陣列切片，
    /// 以及長度嚴格小於 `N` 的餘數切片。
    ///
    /// 餘數具有除法意義。給定 `let (remainder, chunks) = slice.as_rchunks()`，則：
    /// - `remainder.len()` 等於 `slice.len() % N`，
    /// - `chunks.len()` 等於 `slice.len() / N`，以及
    /// - `slice.len()` 等於 `chunks.len() * N + remainder.len()`。
    ///
    /// 可以使用 [`as_flattened`][slice::as_flattened] 將區塊展平回 `T` 的切片。
    ///
    /// [`as_flattened`]: slice::as_flattened
    ///
    /// # 恐慌
    ///
    /// 若 `N` 為零則發生恐慌。
    ///
    /// 請注意，此檢查是針對 const 泛型參數而非執行期值，因此特定的單型化版本
    /// 要麼始終恐慌，要麼永遠不會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = ['l', 'o', 'r', 'e', 'm'];
    /// let (remainder, chunks) = slice.as_rchunks();
    /// assert_eq!(remainder, &['l']);
    /// assert_eq!(chunks, &[['o', 'r'], ['e', 'm']]);
    /// ```
    #[stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[rustc_const_stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[inline]
    #[track_caller]
    #[must_use]
    pub const fn as_rchunks<const N: usize>(&self) -> (&[T], &[[T; N]]) {
        assert!(N != 0, "chunk size must be non-zero");
        let len = self.len() / N;
        let (remainder, multiple_of_n) = self.split_at(self.len() - len * N);
        // SAFETY: We already panicked for zero, and ensured by construction
        // that the length of the subslice is a multiple of N.
        let array_slice = unsafe { multiple_of_n.as_chunks_unchecked() };
        (remainder, array_slice)
    }

    /// 將切片分割為可變 `N` 個元素陣列的切片，假設沒有餘數。
    ///
    /// 此方法是 [`as_flattened_mut`][slice::as_flattened_mut] 的逆操作。
    ///
    /// [`as_flattened_mut`]: slice::as_flattened_mut
    ///
    /// 由於此方法是 `unsafe` 的，請考慮是否可以改用 [`as_chunks_mut`][slice::as_chunks_mut] 或
    /// [`as_rchunks_mut`][slice::as_rchunks_mut]，例如透過
    /// `if let (chunks, []) = slice.as_chunks_mut()` 或
    /// `let (chunks, []) = slice.as_chunks_mut() else { unreachable!() };`。
    ///
    /// [`as_chunks_mut`]: slice::as_chunks_mut
    /// [`as_rchunks_mut`]: slice::as_rchunks_mut
    ///
    /// # 安全性
    ///
    /// 僅在以下條件時才能呼叫此方法：
    /// - 切片能精確分割為 `N` 個元素的區塊（即 `self.len() % N == 0`）。
    /// - `N != 0`。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice: &mut [char] = &mut ['l', 'o', 'r', 'e', 'm', '!'];
    /// let chunks: &mut [[char; 1]] =
    ///     // SAFETY: 1-element chunks never have remainder
    ///     unsafe { slice.as_chunks_unchecked_mut() };
    /// chunks[0] = ['L'];
    /// assert_eq!(chunks, &[['L'], ['o'], ['r'], ['e'], ['m'], ['!']]);
    /// let chunks: &mut [[char; 3]] =
    ///     // SAFETY: The slice length (6) is a multiple of 3
    ///     unsafe { slice.as_chunks_unchecked_mut() };
    /// chunks[1] = ['a', 'x', '?'];
    /// assert_eq!(slice, &['L', 'o', 'r', 'a', 'x', '?']);
    ///
    /// // These would be unsound:
    /// // let chunks: &[[_; 5]] = slice.as_chunks_unchecked_mut() // The slice length is not a multiple of 5
    /// // let chunks: &[[_; 0]] = slice.as_chunks_unchecked_mut() // Zero-length chunks are never allowed
    /// ```
    #[stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[rustc_const_stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[inline]
    #[must_use]
    #[track_caller]
    pub const unsafe fn as_chunks_unchecked_mut<const N: usize>(&mut self) -> &mut [[T; N]] {
        assert_unsafe_precondition!(
            check_language_ub,
            "slice::as_chunks_unchecked requires `N != 0` and the slice to split exactly into `N`-element chunks",
            (n: usize = N, len: usize = self.len()) => n != 0 && len.is_multiple_of(n)
        );
        // SAFETY: Caller must guarantee that `N` is nonzero and exactly divides the slice length
        let new_len = unsafe { exact_div(self.len(), N) };
        // SAFETY: We cast a slice of `new_len * N` elements into
        // a slice of `new_len` many `N` elements chunks.
        unsafe { from_raw_parts_mut(self.as_mut_ptr().cast(), new_len) }
    }

    /// 將可變切片分割為從切片開頭開始的可變 `N` 個元素陣列切片，
    /// 以及長度嚴格小於 `N` 的可變餘數切片。
    ///
    /// 餘數具有除法意義。給定 `let (chunks, remainder) = slice.as_chunks_mut()`，則：
    /// - `chunks.len()` 等於 `slice.len() / N`，
    /// - `remainder.len()` 等於 `slice.len() % N`，以及
    /// - `slice.len()` 等於 `chunks.len() * N + remainder.len()`。
    ///
    /// 可以使用 [`as_flattened_mut`][slice::as_flattened_mut] 將區塊展平回 `T` 的切片。
    ///
    /// [`as_flattened_mut`]: slice::as_flattened_mut
    ///
    /// # 恐慌
    ///
    /// 若 `N` 為零則發生恐慌。
    ///
    /// 請注意，此檢查是針對 const 泛型參數而非執行期值，因此特定的單型化版本
    /// 要麼始終恐慌，要麼永遠不會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &mut [0, 0, 0, 0, 0];
    /// let mut count = 1;
    ///
    /// let (chunks, remainder) = v.as_chunks_mut();
    /// remainder[0] = 9;
    /// for chunk in chunks {
    ///     *chunk = [count; 2];
    ///     count += 1;
    /// }
    /// assert_eq!(v, &[1, 1, 2, 2, 9]);
    /// ```
    #[stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[rustc_const_stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[inline]
    #[track_caller]
    #[must_use]
    pub const fn as_chunks_mut<const N: usize>(&mut self) -> (&mut [[T; N]], &mut [T]) {
        assert!(N != 0, "chunk size must be non-zero");
        let len_rounded_down = self.len() / N * N;
        // SAFETY: The rounded-down value is always the same or smaller than the
        // original length, and thus must be in-bounds of the slice.
        let (multiple_of_n, remainder) = unsafe { self.split_at_mut_unchecked(len_rounded_down) };
        // SAFETY: We already panicked for zero, and ensured by construction
        // that the length of the subslice is a multiple of N.
        let array_slice = unsafe { multiple_of_n.as_chunks_unchecked_mut() };
        (array_slice, remainder)
    }

    /// 將可變切片分割為從切片末端開始的可變 `N` 個元素陣列切片，
    /// 以及長度嚴格小於 `N` 的可變餘數切片。
    ///
    /// 餘數具有除法意義。給定 `let (remainder, chunks) = slice.as_rchunks_mut()`，則：
    /// - `remainder.len()` 等於 `slice.len() % N`，
    /// - `chunks.len()` 等於 `slice.len() / N`，以及
    /// - `slice.len()` 等於 `chunks.len() * N + remainder.len()`。
    ///
    /// 可以使用 [`as_flattened_mut`][slice::as_flattened_mut] 將區塊展平回 `T` 的切片。
    ///
    /// [`as_flattened_mut`]: slice::as_flattened_mut
    ///
    /// # 恐慌
    ///
    /// 若 `N` 為零則發生恐慌。
    ///
    /// 請注意，此檢查是針對 const 泛型參數而非執行期值，因此特定的單型化版本
    /// 要麼始終恐慌，要麼永遠不會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &mut [0, 0, 0, 0, 0];
    /// let mut count = 1;
    ///
    /// let (remainder, chunks) = v.as_rchunks_mut();
    /// remainder[0] = 9;
    /// for chunk in chunks {
    ///     *chunk = [count; 2];
    ///     count += 1;
    /// }
    /// assert_eq!(v, &[9, 1, 1, 2, 2]);
    /// ```
    #[stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[rustc_const_stable(feature = "slice_as_chunks", since = "1.88.0")]
    #[inline]
    #[track_caller]
    #[must_use]
    pub const fn as_rchunks_mut<const N: usize>(&mut self) -> (&mut [T], &mut [[T; N]]) {
        assert!(N != 0, "chunk size must be non-zero");
        let len = self.len() / N;
        let (remainder, multiple_of_n) = self.split_at_mut(self.len() - len * N);
        // SAFETY: We already panicked for zero, and ensured by construction
        // that the length of the subslice is a multiple of N.
        let array_slice = unsafe { multiple_of_n.as_chunks_unchecked_mut() };
        (remainder, array_slice)
    }

    /// 回傳從切片開頭開始，對切片的 `N` 個元素重疊視窗的迭代器。
    ///
    /// 這是 [`windows`][slice::windows] 的 const 泛型等效版本。
    ///
    /// 若 `N` 大於切片大小，則不會回傳任何視窗。
    ///
    /// # 恐慌
    ///
    /// 若 `N` 為零則發生恐慌。
    ///
    /// 請注意，此檢查是針對 const 泛型參數而非執行期值，因此特定的單型化版本
    /// 要麼始終恐慌，要麼永遠不會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = [0, 1, 2, 3];
    /// let mut iter = slice.array_windows();
    /// assert_eq!(iter.next().unwrap(), &[0, 1]);
    /// assert_eq!(iter.next().unwrap(), &[1, 2]);
    /// assert_eq!(iter.next().unwrap(), &[2, 3]);
    /// assert!(iter.next().is_none());
    /// ```
    ///
    /// [`windows`]: slice::windows
    #[stable(feature = "array_windows", since = "1.94.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn array_windows<const N: usize>(&self) -> ArrayWindows<'_, T, N> {
        assert!(N != 0, "window size must be non-zero");
        ArrayWindows::new(self)
    }

    /// 回傳迭代器，每次從切片末端產出 `chunk_size` 個元素。
    ///
    /// 區塊為切片且不重疊。若 `chunk_size` 無法整除切片長度，則最後一個區塊的
    /// 長度將不足 `chunk_size`。
    ///
    /// 若需要每次都精確回傳 `chunk_size` 個元素的迭代器，請參見
    /// [`rchunks_exact`][slice::rchunks_exact]；若需要從切片開頭開始的相同迭代器，
    /// 請參見 [`chunks`][slice::chunks]。
    ///
    /// 若 `chunk_size` 是常數，考慮改用 [`as_rchunks`][slice::as_rchunks]，
    /// 它會回傳精確長度陣列的參考，而非切片。
    ///
    /// # 恐慌
    ///
    /// 若 `chunk_size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = ['l', 'o', 'r', 'e', 'm'];
    /// let mut iter = slice.rchunks(2);
    /// assert_eq!(iter.next().unwrap(), &['e', 'm']);
    /// assert_eq!(iter.next().unwrap(), &['o', 'r']);
    /// assert_eq!(iter.next().unwrap(), &['l']);
    /// assert!(iter.next().is_none());
    /// ```
    ///
    /// [`rchunks_exact`]: slice::rchunks_exact
    /// [`chunks`]: slice::chunks
    /// [`as_rchunks`]: slice::as_rchunks
    #[stable(feature = "rchunks", since = "1.31.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn rchunks(&self, chunk_size: usize) -> RChunks<'_, T> {
        assert!(chunk_size != 0, "chunk size must be non-zero");
        RChunks::new(self, chunk_size)
    }

    /// 回傳迭代器，每次從切片末端產出 `chunk_size` 個可變元素。
    ///
    /// 區塊為可變切片且不重疊。若 `chunk_size` 無法整除切片長度，則最後一個區塊的
    /// 長度將不足 `chunk_size`。
    ///
    /// 若需要每次都精確回傳 `chunk_size` 個元素的迭代器，請參見
    /// [`rchunks_exact_mut`][slice::rchunks_exact_mut]；若需要從切片開頭開始的相同迭代器，
    /// 請參見 [`chunks_mut`][slice::chunks_mut]。
    ///
    /// 若 `chunk_size` 是常數，考慮改用 [`as_rchunks_mut`][slice::as_rchunks_mut]，
    /// 它會回傳精確長度陣列的參考，而非切片。
    ///
    /// # 恐慌
    ///
    /// 若 `chunk_size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &mut [0, 0, 0, 0, 0];
    /// let mut count = 1;
    ///
    /// for chunk in v.rchunks_mut(2) {
    ///     for elem in chunk.iter_mut() {
    ///         *elem += count;
    ///     }
    ///     count += 1;
    /// }
    /// assert_eq!(v, &[3, 2, 2, 1, 1]);
    /// ```
    ///
    /// [`rchunks_exact_mut`]: slice::rchunks_exact_mut
    /// [`chunks_mut`]: slice::chunks_mut
    /// [`as_rchunks_mut`]: slice::as_rchunks_mut
    #[stable(feature = "rchunks", since = "1.31.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn rchunks_mut(&mut self, chunk_size: usize) -> RChunksMut<'_, T> {
        assert!(chunk_size != 0, "chunk size must be non-zero");
        RChunksMut::new(self, chunk_size)
    }

    /// 回傳迭代器，每次從切片末端精確產出 `chunk_size` 個元素。
    ///
    /// 區塊為切片且不重疊。若 `chunk_size` 無法整除切片長度，則最後至多 `chunk_size-1`
    /// 個元素將被省略，可透過迭代器的 `remainder` 函式取得。
    ///
    /// 由於每個區塊恰好有 `chunk_size` 個元素，編譯器通常能比
    /// [`rchunks`][slice::rchunks] 的情況更好地最佳化生成的程式碼。
    ///
    /// 若需要也回傳餘數作為較小區塊的迭代器，請參見 [`rchunks`][slice::rchunks]；
    /// 若需要從切片開頭開始的相同迭代器，請參見 [`chunks_exact`][slice::chunks_exact]。
    ///
    /// 若 `chunk_size` 是常數，考慮改用 [`as_rchunks`][slice::as_rchunks]，
    /// 它會回傳精確長度陣列的參考，而非切片。
    ///
    /// # 恐慌
    ///
    /// 若 `chunk_size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = ['l', 'o', 'r', 'e', 'm'];
    /// let mut iter = slice.rchunks_exact(2);
    /// assert_eq!(iter.next().unwrap(), &['e', 'm']);
    /// assert_eq!(iter.next().unwrap(), &['o', 'r']);
    /// assert!(iter.next().is_none());
    /// assert_eq!(iter.remainder(), &['l']);
    /// ```
    ///
    /// [`chunks`]: slice::chunks
    /// [`rchunks`]: slice::rchunks
    /// [`chunks_exact`]: slice::chunks_exact
    /// [`as_rchunks`]: slice::as_rchunks
    #[stable(feature = "rchunks", since = "1.31.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn rchunks_exact(&self, chunk_size: usize) -> RChunksExact<'_, T> {
        assert!(chunk_size != 0, "chunk size must be non-zero");
        RChunksExact::new(self, chunk_size)
    }

    /// 回傳迭代器，每次從切片末端精確產出 `chunk_size` 個可變元素。
    ///
    /// 區塊為可變切片且不重疊。若 `chunk_size` 無法整除切片長度，則最後至多 `chunk_size-1`
    /// 個元素將被省略，可透過迭代器的 `into_remainder` 函式取得。
    ///
    /// 由於每個區塊恰好有 `chunk_size` 個元素，編譯器通常能比
    /// [`chunks_mut`][slice::chunks_mut] 的情況更好地最佳化生成的程式碼。
    ///
    /// 若需要也回傳餘數作為較小區塊的迭代器，請參見 [`rchunks_mut`][slice::rchunks_mut]；
    /// 若需要從切片開頭開始的相同迭代器，請參見 [`chunks_exact_mut`][slice::chunks_exact_mut]。
    ///
    /// 若 `chunk_size` 是常數，考慮改用 [`as_rchunks_mut`][slice::as_rchunks_mut]，
    /// 它會回傳精確長度陣列的參考，而非切片。
    ///
    /// # 恐慌
    ///
    /// 若 `chunk_size` 為零則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &mut [0, 0, 0, 0, 0];
    /// let mut count = 1;
    ///
    /// for chunk in v.rchunks_exact_mut(2) {
    ///     for elem in chunk.iter_mut() {
    ///         *elem += count;
    ///     }
    ///     count += 1;
    /// }
    /// assert_eq!(v, &[0, 2, 2, 1, 1]);
    /// ```
    ///
    /// [`chunks_mut`]: slice::chunks_mut
    /// [`rchunks_mut`]: slice::rchunks_mut
    /// [`chunks_exact_mut`]: slice::chunks_exact_mut
    /// [`as_rchunks_mut`]: slice::as_rchunks_mut
    #[stable(feature = "rchunks", since = "1.31.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[track_caller]
    pub const fn rchunks_exact_mut(&mut self, chunk_size: usize) -> RChunksExactMut<'_, T> {
        assert!(chunk_size != 0, "chunk size must be non-zero");
        RChunksExactMut::new(self, chunk_size)
    }

    /// 回傳切片的迭代器，使用謂詞函式分隔元素，產出不重疊的連續元素段。
    ///
    /// 謂詞函式對每對相鄰元素呼叫，即先對 `slice[0]` 和 `slice[1]` 呼叫，
    /// 再對 `slice[1]` 和 `slice[2]` 呼叫，以此類推。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = &[1, 1, 1, 3, 3, 2, 2, 2];
    ///
    /// let mut iter = slice.chunk_by(|a, b| a == b);
    ///
    /// assert_eq!(iter.next(), Some(&[1, 1, 1][..]));
    /// assert_eq!(iter.next(), Some(&[3, 3][..]));
    /// assert_eq!(iter.next(), Some(&[2, 2, 2][..]));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 此方法可用於提取已排序的子切片：
    ///
    /// ```
    /// let slice = &[1, 1, 2, 3, 2, 3, 2, 3, 4];
    ///
    /// let mut iter = slice.chunk_by(|a, b| a <= b);
    ///
    /// assert_eq!(iter.next(), Some(&[1, 1, 2, 3][..]));
    /// assert_eq!(iter.next(), Some(&[2, 3][..]));
    /// assert_eq!(iter.next(), Some(&[2, 3, 4][..]));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[stable(feature = "slice_group_by", since = "1.77.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    pub const fn chunk_by<F>(&self, pred: F) -> ChunkBy<'_, T, F>
    where
        F: FnMut(&T, &T) -> bool,
    {
        ChunkBy::new(self, pred)
    }

    /// 回傳切片的迭代器，使用謂詞函式分隔元素，產出不重疊的可變連續元素段。
    ///
    /// 謂詞函式對每對相鄰元素呼叫，即先對 `slice[0]` 和 `slice[1]` 呼叫，
    /// 再對 `slice[1]` 和 `slice[2]` 呼叫，以此類推。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = &mut [1, 1, 1, 3, 3, 2, 2, 2];
    ///
    /// let mut iter = slice.chunk_by_mut(|a, b| a == b);
    ///
    /// assert_eq!(iter.next(), Some(&mut [1, 1, 1][..]));
    /// assert_eq!(iter.next(), Some(&mut [3, 3][..]));
    /// assert_eq!(iter.next(), Some(&mut [2, 2, 2][..]));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 此方法可用於提取已排序的子切片：
    ///
    /// ```
    /// let slice = &mut [1, 1, 2, 3, 2, 3, 2, 3, 4];
    ///
    /// let mut iter = slice.chunk_by_mut(|a, b| a <= b);
    ///
    /// assert_eq!(iter.next(), Some(&mut [1, 1, 2, 3][..]));
    /// assert_eq!(iter.next(), Some(&mut [2, 3][..]));
    /// assert_eq!(iter.next(), Some(&mut [2, 3, 4][..]));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[stable(feature = "slice_group_by", since = "1.77.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    pub const fn chunk_by_mut<F>(&mut self, pred: F) -> ChunkByMut<'_, T, F>
    where
        F: FnMut(&T, &T) -> bool,
    {
        ChunkByMut::new(self, pred)
    }

    /// 在指定索引處將切片分割為兩部分。
    ///
    /// 第一部分包含所有索引 `[0, mid)` 的元素（不包含索引 `mid` 本身），
    /// 第二部分包含所有索引 `[mid, len)` 的元素（不包含索引 `len` 本身）。
    ///
    /// # 恐慌
    ///
    /// 若 `mid > len` 則發生恐慌。若需要不恐慌的替代方案，
    /// 請參見 [`split_at_checked`](slice::split_at_checked)。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = ['a', 'b', 'c'];
    ///
    /// {
    ///    let (left, right) = v.split_at(0);
    ///    assert_eq!(left, []);
    ///    assert_eq!(right, ['a', 'b', 'c']);
    /// }
    ///
    /// {
    ///     let (left, right) = v.split_at(2);
    ///     assert_eq!(left, ['a', 'b']);
    ///     assert_eq!(right, ['c']);
    /// }
    ///
    /// {
    ///     let (left, right) = v.split_at(3);
    ///     assert_eq!(left, ['a', 'b', 'c']);
    ///     assert_eq!(right, []);
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_split_at_not_mut", since = "1.71.0")]
    #[inline]
    #[track_caller]
    #[must_use]
    pub const fn split_at(&self, mid: usize) -> (&[T], &[T]) {
        match self.split_at_checked(mid) {
            Some(pair) => pair,
            None => panic!("mid > len"),
        }
    }

    /// 在指定索引處將可變切片分割為兩部分。
    ///
    /// 第一部分包含所有索引 `[0, mid)` 的元素（不包含索引 `mid` 本身），
    /// 第二部分包含所有索引 `[mid, len)` 的元素（不包含索引 `len` 本身）。
    ///
    /// # 恐慌
    ///
    /// 若 `mid > len` 則發生恐慌。若需要不恐慌的替代方案，
    /// 請參見 [`split_at_mut_checked`](slice::split_at_mut_checked)。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [1, 0, 3, 0, 5, 6];
    /// let (left, right) = v.split_at_mut(2);
    /// assert_eq!(left, [1, 0]);
    /// assert_eq!(right, [3, 0, 5, 6]);
    /// left[1] = 2;
    /// right[1] = 4;
    /// assert_eq!(v, [1, 2, 3, 4, 5, 6]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    #[track_caller]
    #[must_use]
    #[rustc_const_stable(feature = "const_slice_split_at_mut", since = "1.83.0")]
    pub const fn split_at_mut(&mut self, mid: usize) -> (&mut [T], &mut [T]) {
        match self.split_at_mut_checked(mid) {
            Some(pair) => pair,
            None => panic!("mid > len"),
        }
    }

    /// 在指定索引處將切片分割為兩部分，不進行邊界檢查。
    ///
    /// 第一部分包含所有索引 `[0, mid)` 的元素（不包含索引 `mid` 本身），
    /// 第二部分包含所有索引 `[mid, len)` 的元素（不包含索引 `len` 本身）。
    ///
    /// 安全的替代方案請參見 [`split_at`][slice::split_at]。
    ///
    /// # 安全性
    ///
    /// 以越界索引呼叫此方法是*[未定義行為][undefined behavior]*，
    /// 即使最終參考未被使用也是如此。呼叫者必須確保 `0 <= mid <= self.len()`。
    ///
    /// [`split_at`]: slice::split_at
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # 範例
    ///
    /// ```
    /// let v = ['a', 'b', 'c'];
    ///
    /// unsafe {
    ///    let (left, right) = v.split_at_unchecked(0);
    ///    assert_eq!(left, []);
    ///    assert_eq!(right, ['a', 'b', 'c']);
    /// }
    ///
    /// unsafe {
    ///     let (left, right) = v.split_at_unchecked(2);
    ///     assert_eq!(left, ['a', 'b']);
    ///     assert_eq!(right, ['c']);
    /// }
    ///
    /// unsafe {
    ///     let (left, right) = v.split_at_unchecked(3);
    ///     assert_eq!(left, ['a', 'b', 'c']);
    ///     assert_eq!(right, []);
    /// }
    /// ```
    #[stable(feature = "slice_split_at_unchecked", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_split_at_unchecked", since = "1.77.0")]
    #[inline]
    #[must_use]
    #[track_caller]
    pub const unsafe fn split_at_unchecked(&self, mid: usize) -> (&[T], &[T]) {
        // FIXME(const-hack): the const function `from_raw_parts` is used to make this
        // function const; previously the implementation used
        // `(self.get_unchecked(..mid), self.get_unchecked(mid..))`

        let len = self.len();
        let ptr = self.as_ptr();

        assert_unsafe_precondition!(
            check_library_ub,
            "slice::split_at_unchecked requires the index to be within the slice",
            (mid: usize = mid, len: usize = len) => mid <= len,
        );

        // SAFETY: Caller has to check that `0 <= mid <= self.len()`
        unsafe { (from_raw_parts(ptr, mid), from_raw_parts(ptr.add(mid), unchecked_sub(len, mid))) }
    }

    /// 在指定索引處將可變切片分割為兩部分，不進行邊界檢查。
    ///
    /// 第一部分包含所有索引 `[0, mid)` 的元素（不包含索引 `mid` 本身），
    /// 第二部分包含所有索引 `[mid, len)` 的元素（不包含索引 `len` 本身）。
    ///
    /// 安全的替代方案請參見 [`split_at_mut`][slice::split_at_mut]。
    ///
    /// # 安全性
    ///
    /// 以越界索引呼叫此方法是*[未定義行為][undefined behavior]*，
    /// 即使最終參考未被使用也是如此。呼叫者必須確保 `0 <= mid <= self.len()`。
    ///
    /// [`split_at_mut`]: slice::split_at_mut
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [1, 0, 3, 0, 5, 6];
    /// // scoped to restrict the lifetime of the borrows
    /// unsafe {
    ///     let (left, right) = v.split_at_mut_unchecked(2);
    ///     assert_eq!(left, [1, 0]);
    ///     assert_eq!(right, [3, 0, 5, 6]);
    ///     left[1] = 2;
    ///     right[1] = 4;
    /// }
    /// assert_eq!(v, [1, 2, 3, 4, 5, 6]);
    /// ```
    #[stable(feature = "slice_split_at_unchecked", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_split_at_mut", since = "1.83.0")]
    #[inline]
    #[must_use]
    #[track_caller]
    pub const unsafe fn split_at_mut_unchecked(&mut self, mid: usize) -> (&mut [T], &mut [T]) {
        let len = self.len();
        let ptr = self.as_mut_ptr();

        assert_unsafe_precondition!(
            check_library_ub,
            "slice::split_at_mut_unchecked requires the index to be within the slice",
            (mid: usize = mid, len: usize = len) => mid <= len,
        );

        // SAFETY: Caller has to check that `0 <= mid <= self.len()`.
        //
        // `[ptr; mid]` and `[mid; len]` are not overlapping, so returning a mutable reference
        // is fine.
        unsafe {
            (
                from_raw_parts_mut(ptr, mid),
                from_raw_parts_mut(ptr.add(mid), unchecked_sub(len, mid)),
            )
        }
    }

    /// 在指定索引處將切片分割為兩部分，若切片太短則回傳 `None`。
    ///
    /// 若 `mid ≤ len`，回傳一對切片，第一部分包含所有索引 `[0, mid)` 的元素
    /// （不包含索引 `mid` 本身），第二部分包含所有索引 `[mid, len)` 的元素
    /// （不包含索引 `len` 本身）。
    ///
    /// 否則，若 `mid > len`，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = [1, -2, 3, -4, 5, -6];
    ///
    /// {
    ///    let (left, right) = v.split_at_checked(0).unwrap();
    ///    assert_eq!(left, []);
    ///    assert_eq!(right, [1, -2, 3, -4, 5, -6]);
    /// }
    ///
    /// {
    ///     let (left, right) = v.split_at_checked(2).unwrap();
    ///     assert_eq!(left, [1, -2]);
    ///     assert_eq!(right, [3, -4, 5, -6]);
    /// }
    ///
    /// {
    ///     let (left, right) = v.split_at_checked(6).unwrap();
    ///     assert_eq!(left, [1, -2, 3, -4, 5, -6]);
    ///     assert_eq!(right, []);
    /// }
    ///
    /// assert_eq!(None, v.split_at_checked(7));
    /// ```
    #[stable(feature = "split_at_checked", since = "1.80.0")]
    #[rustc_const_stable(feature = "split_at_checked", since = "1.80.0")]
    #[inline]
    #[must_use]
    pub const fn split_at_checked(&self, mid: usize) -> Option<(&[T], &[T])> {
        if mid <= self.len() {
            // SAFETY: `[ptr; mid]` and `[mid; len]` are inside `self`, which
            // fulfills the requirements of `split_at_unchecked`.
            Some(unsafe { self.split_at_unchecked(mid) })
        } else {
            None
        }
    }

    /// 在指定索引處將可變切片分割為兩部分，若切片太短則回傳 `None`。
    ///
    /// 若 `mid ≤ len`，回傳一對切片，第一部分包含所有索引 `[0, mid)` 的元素
    /// （不包含索引 `mid` 本身），第二部分包含所有索引 `[mid, len)` 的元素
    /// （不包含索引 `len` 本身）。
    ///
    /// 否則，若 `mid > len`，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [1, 0, 3, 0, 5, 6];
    ///
    /// if let Some((left, right)) = v.split_at_mut_checked(2) {
    ///     assert_eq!(left, [1, 0]);
    ///     assert_eq!(right, [3, 0, 5, 6]);
    ///     left[1] = 2;
    ///     right[1] = 4;
    /// }
    /// assert_eq!(v, [1, 2, 3, 4, 5, 6]);
    ///
    /// assert_eq!(None, v.split_at_mut_checked(7));
    /// ```
    #[stable(feature = "split_at_checked", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_slice_split_at_mut", since = "1.83.0")]
    #[inline]
    #[must_use]
    pub const fn split_at_mut_checked(&mut self, mid: usize) -> Option<(&mut [T], &mut [T])> {
        if mid <= self.len() {
            // SAFETY: `[ptr; mid]` and `[mid; len]` are inside `self`, which
            // fulfills the requirements of `split_at_unchecked`.
            Some(unsafe { self.split_at_mut_unchecked(mid) })
        } else {
            None
        }
    }

    /// 回傳以符合 `pred` 的元素分隔的子切片迭代器。匹配的元素不包含在子切片中。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = [10, 40, 33, 20];
    /// let mut iter = slice.split(|num| num % 3 == 0);
    ///
    /// assert_eq!(iter.next().unwrap(), &[10, 40]);
    /// assert_eq!(iter.next().unwrap(), &[20]);
    /// assert!(iter.next().is_none());
    /// ```
    ///
    /// 若第一個元素匹配，迭代器回傳的第一個項目將是空切片。同樣地，
    /// 若切片的最後一個元素匹配，迭代器回傳的最後一個項目將是空切片：
    ///
    /// ```
    /// let slice = [10, 40, 33];
    /// let mut iter = slice.split(|num| num % 3 == 0);
    ///
    /// assert_eq!(iter.next().unwrap(), &[10, 40]);
    /// assert_eq!(iter.next().unwrap(), &[]);
    /// assert!(iter.next().is_none());
    /// ```
    ///
    /// 若兩個匹配元素相鄰，它們之間將出現一個空切片：
    ///
    /// ```
    /// let slice = [10, 6, 33, 20];
    /// let mut iter = slice.split(|num| num % 3 == 0);
    ///
    /// assert_eq!(iter.next().unwrap(), &[10]);
    /// assert_eq!(iter.next().unwrap(), &[]);
    /// assert_eq!(iter.next().unwrap(), &[20]);
    /// assert!(iter.next().is_none());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn split<F>(&self, pred: F) -> Split<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        Split::new(self, pred)
    }

    /// 回傳以符合 `pred` 的元素分隔的可變子切片迭代器。匹配的元素不包含在子切片中。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [10, 40, 30, 20, 60, 50];
    ///
    /// for group in v.split_mut(|num| *num % 3 == 0) {
    ///     group[0] = 1;
    /// }
    /// assert_eq!(v, [1, 40, 30, 1, 60, 1]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn split_mut<F>(&mut self, pred: F) -> SplitMut<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        SplitMut::new(self, pred)
    }

    /// 回傳以符合 `pred` 的元素分隔的子切片迭代器。
    /// 匹配的元素作為終結符包含在前一個子切片的末尾。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = [10, 40, 33, 20];
    /// let mut iter = slice.split_inclusive(|num| num % 3 == 0);
    ///
    /// assert_eq!(iter.next().unwrap(), &[10, 40, 33]);
    /// assert_eq!(iter.next().unwrap(), &[20]);
    /// assert!(iter.next().is_none());
    /// ```
    ///
    /// 若切片的最後一個元素匹配，該元素將被視為前一個切片的終結符。
    /// 該切片將是迭代器回傳的最後一個項目。
    ///
    /// ```
    /// let slice = [3, 10, 40, 33];
    /// let mut iter = slice.split_inclusive(|num| num % 3 == 0);
    ///
    /// assert_eq!(iter.next().unwrap(), &[3]);
    /// assert_eq!(iter.next().unwrap(), &[10, 40, 33]);
    /// assert!(iter.next().is_none());
    /// ```
    #[stable(feature = "split_inclusive", since = "1.51.0")]
    #[inline]
    pub fn split_inclusive<F>(&self, pred: F) -> SplitInclusive<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        SplitInclusive::new(self, pred)
    }

    /// 回傳以符合 `pred` 的元素分隔的可變子切片迭代器。
    /// 匹配的元素作為終結符包含在前一個子切片中。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [10, 40, 30, 20, 60, 50];
    ///
    /// for group in v.split_inclusive_mut(|num| *num % 3 == 0) {
    ///     let terminator_idx = group.len()-1;
    ///     group[terminator_idx] = 1;
    /// }
    /// assert_eq!(v, [10, 40, 1, 20, 1, 1]);
    /// ```
    #[stable(feature = "split_inclusive", since = "1.51.0")]
    #[inline]
    pub fn split_inclusive_mut<F>(&mut self, pred: F) -> SplitInclusiveMut<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        SplitInclusiveMut::new(self, pred)
    }

    /// 回傳以符合 `pred` 的元素分隔的子切片迭代器，從切片末端開始向前迭代。
    /// 匹配的元素不包含在子切片中。
    ///
    /// # 範例
    ///
    /// ```
    /// let slice = [11, 22, 33, 0, 44, 55];
    /// let mut iter = slice.rsplit(|num| *num == 0);
    ///
    /// assert_eq!(iter.next().unwrap(), &[44, 55]);
    /// assert_eq!(iter.next().unwrap(), &[11, 22, 33]);
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 與 `split()` 一樣，若第一個或最後一個元素匹配，迭代器回傳的第一個（或最後一個）
    /// 項目將是空切片。
    ///
    /// ```
    /// let v = &[0, 1, 1, 2, 3, 5, 8];
    /// let mut it = v.rsplit(|n| *n % 2 == 0);
    /// assert_eq!(it.next().unwrap(), &[]);
    /// assert_eq!(it.next().unwrap(), &[3, 5]);
    /// assert_eq!(it.next().unwrap(), &[1, 1]);
    /// assert_eq!(it.next().unwrap(), &[]);
    /// assert_eq!(it.next(), None);
    /// ```
    #[stable(feature = "slice_rsplit", since = "1.27.0")]
    #[inline]
    pub fn rsplit<F>(&self, pred: F) -> RSplit<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        RSplit::new(self, pred)
    }

    /// 回傳以符合 `pred` 的元素分隔的可變子切片迭代器，從切片末端開始向前迭代。
    /// 匹配的元素不包含在子切片中。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [100, 400, 300, 200, 600, 500];
    ///
    /// let mut count = 0;
    /// for group in v.rsplit_mut(|num| *num % 3 == 0) {
    ///     count += 1;
    ///     group[0] = count;
    /// }
    /// assert_eq!(v, [3, 400, 300, 2, 600, 1]);
    /// ```
    ///
    #[stable(feature = "slice_rsplit", since = "1.27.0")]
    #[inline]
    pub fn rsplit_mut<F>(&mut self, pred: F) -> RSplitMut<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        RSplitMut::new(self, pred)
    }

    /// 回傳以符合 `pred` 的元素分隔的子切片迭代器，最多回傳 `n` 個項目。
    /// 匹配的元素不包含在子切片中。
    ///
    /// 若有最後一個回傳的元素，它將包含切片的剩餘部分。
    ///
    /// # 範例
    ///
    /// 列印以能被 3 整除的數字分割一次的切片（即 `[10, 40]`、`[20, 60, 50]`）：
    ///
    /// ```
    /// let v = [10, 40, 30, 20, 60, 50];
    ///
    /// for group in v.splitn(2, |num| *num % 3 == 0) {
    ///     println!("{group:?}");
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn splitn<F>(&self, n: usize, pred: F) -> SplitN<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        SplitN::new(self.split(pred), n)
    }

    /// 回傳以符合 `pred` 的元素分隔的可變子切片迭代器，最多回傳 `n` 個項目。
    /// 匹配的元素不包含在子切片中。
    ///
    /// 若有最後一個回傳的元素，它將包含切片的剩餘部分。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [10, 40, 30, 20, 60, 50];
    ///
    /// for group in v.splitn_mut(2, |num| *num % 3 == 0) {
    ///     group[0] = 1;
    /// }
    /// assert_eq!(v, [1, 40, 30, 1, 60, 50]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn splitn_mut<F>(&mut self, n: usize, pred: F) -> SplitNMut<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        SplitNMut::new(self.split_mut(pred), n)
    }

    /// 回傳以符合 `pred` 的元素分隔的子切片迭代器，最多回傳 `n` 個項目，
    /// 從切片末端開始向前迭代。匹配的元素不包含在子切片中。
    ///
    /// 若有最後一個回傳的元素，它將包含切片的剩餘部分。
    ///
    /// # 範例
    ///
    /// 從末端開始，以能被 3 整除的數字分割一次並列印切片（即 `[50]`、`[10, 40, 30, 20]`）：
    ///
    /// ```
    /// let v = [10, 40, 30, 20, 60, 50];
    ///
    /// for group in v.rsplitn(2, |num| *num % 3 == 0) {
    ///     println!("{group:?}");
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn rsplitn<F>(&self, n: usize, pred: F) -> RSplitN<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        RSplitN::new(self.rsplit(pred), n)
    }

    /// 回傳以符合 `pred` 的元素分隔的可變子切片迭代器，最多回傳 `n` 個項目，
    /// 從切片末端開始向前迭代。匹配的元素不包含在子切片中。
    ///
    /// 若有最後一個回傳的元素，它將包含切片的剩餘部分。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut s = [10, 40, 30, 20, 60, 50];
    ///
    /// for group in s.rsplitn_mut(2, |num| *num % 3 == 0) {
    ///     group[0] = 1;
    /// }
    /// assert_eq!(s, [1, 40, 30, 20, 60, 1]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn rsplitn_mut<F>(&mut self, n: usize, pred: F) -> RSplitNMut<'_, T, F>
    where
        F: FnMut(&T) -> bool,
    {
        RSplitNMut::new(self.rsplit_mut(pred), n)
    }

    /// 在符合指定謂詞的第一個元素處分割切片。
    ///
    /// 若切片中存在任何匹配元素，回傳匹配前的前綴和匹配後的後綴。匹配的元素本身不包含。
    /// 若沒有元素匹配，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_split_once)]
    /// let s = [1, 2, 3, 2, 4];
    /// assert_eq!(s.split_once(|&x| x == 2), Some((
    ///     &[1][..],
    ///     &[3, 2, 4][..]
    /// )));
    /// assert_eq!(s.split_once(|&x| x == 0), None);
    /// ```
    #[unstable(feature = "slice_split_once", reason = "newly added", issue = "112811")]
    #[inline]
    pub fn split_once<F>(&self, pred: F) -> Option<(&[T], &[T])>
    where
        F: FnMut(&T) -> bool,
    {
        let index = self.iter().position(pred)?;
        Some((&self[..index], &self[index + 1..]))
    }

    /// 在符合指定謂詞的最後一個元素處分割切片。
    ///
    /// 若切片中存在任何匹配元素，回傳匹配前的前綴和匹配後的後綴。匹配的元素本身不包含。
    /// 若沒有元素匹配，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_split_once)]
    /// let s = [1, 2, 3, 2, 4];
    /// assert_eq!(s.rsplit_once(|&x| x == 2), Some((
    ///     &[1, 2, 3][..],
    ///     &[4][..]
    /// )));
    /// assert_eq!(s.rsplit_once(|&x| x == 0), None);
    /// ```
    #[unstable(feature = "slice_split_once", reason = "newly added", issue = "112811")]
    #[inline]
    pub fn rsplit_once<F>(&self, pred: F) -> Option<(&[T], &[T])>
    where
        F: FnMut(&T) -> bool,
    {
        let index = self.iter().rposition(pred)?;
        Some((&self[..index], &self[index + 1..]))
    }

    /// 若切片包含給定值的元素則回傳 `true`。
    ///
    /// 此操作的複雜度為 *O*(*n*)。
    ///
    /// 請注意，若你有一個已排序的切片，[`binary_search`][slice::binary_search] 可能更快。
    ///
    /// [`binary_search`]: slice::binary_search
    ///
    /// # 範例
    ///
    /// ```
    /// let v = [10, 40, 30];
    /// assert!(v.contains(&30));
    /// assert!(!v.contains(&50));
    /// ```
    ///
    /// 若你沒有 `&T`，但有其他可以與之比較的值（例如 `String` 實作了 `PartialEq<str>`），
    /// 可以使用 `iter().any`：
    ///
    /// ```
    /// let v = [String::from("hello"), String::from("world")]; // slice of `String`
    /// assert!(v.iter().any(|e| e == "hello")); // search with `&str`
    /// assert!(!v.iter().any(|e| e == "hi"));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    #[must_use]
    pub fn contains(&self, x: &T) -> bool
    where
        T: PartialEq,
    {
        cmp::SliceContains::slice_contains(x, self)
    }

    /// 若 `needle` 是切片的前綴或與切片相等則回傳 `true`。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = [10, 40, 30];
    /// assert!(v.starts_with(&[10]));
    /// assert!(v.starts_with(&[10, 40]));
    /// assert!(v.starts_with(&v));
    /// assert!(!v.starts_with(&[50]));
    /// assert!(!v.starts_with(&[10, 50]));
    /// ```
    ///
    /// 若 `needle` 是空切片則始終回傳 `true`：
    ///
    /// ```
    /// let v = &[10, 40, 30];
    /// assert!(v.starts_with(&[]));
    /// let v: &[u8] = &[];
    /// assert!(v.starts_with(&[]));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    pub fn starts_with(&self, needle: &[T]) -> bool
    where
        T: PartialEq,
    {
        let n = needle.len();
        self.len() >= n && needle == &self[..n]
    }

    /// 若 `needle` 是切片的後綴或與切片相等則回傳 `true`。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = [10, 40, 30];
    /// assert!(v.ends_with(&[30]));
    /// assert!(v.ends_with(&[40, 30]));
    /// assert!(v.ends_with(&v));
    /// assert!(!v.ends_with(&[50]));
    /// assert!(!v.ends_with(&[50, 30]));
    /// ```
    ///
    /// 若 `needle` 是空切片則始終回傳 `true`：
    ///
    /// ```
    /// let v = &[10, 40, 30];
    /// assert!(v.ends_with(&[]));
    /// let v: &[u8] = &[];
    /// assert!(v.ends_with(&[]));
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    pub fn ends_with(&self, needle: &[T]) -> bool
    where
        T: PartialEq,
    {
        let (m, n) = (self.len(), needle.len());
        m >= n && needle == &self[m - n..]
    }

    /// 回傳移除前綴後的子切片。
    ///
    /// 若切片以 `prefix` 開頭，回傳前綴後的子切片，包裝在 `Some` 中。
    /// 若 `prefix` 為空，直接回傳原始切片。若 `prefix` 等於原始切片，回傳空切片。
    ///
    /// 若切片不以 `prefix` 開頭，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &[10, 40, 30];
    /// assert_eq!(v.strip_prefix(&[10]), Some(&[40, 30][..]));
    /// assert_eq!(v.strip_prefix(&[10, 40]), Some(&[30][..]));
    /// assert_eq!(v.strip_prefix(&[10, 40, 30]), Some(&[][..]));
    /// assert_eq!(v.strip_prefix(&[50]), None);
    /// assert_eq!(v.strip_prefix(&[10, 50]), None);
    ///
    /// let prefix : &str = "he";
    /// assert_eq!(b"hello".strip_prefix(prefix.as_bytes()),
    ///            Some(b"llo".as_ref()));
    /// ```
    #[must_use = "returns the subslice without modifying the original"]
    #[stable(feature = "slice_strip", since = "1.51.0")]
    pub fn strip_prefix<P: SlicePattern<Item = T> + ?Sized>(&self, prefix: &P) -> Option<&[T]>
    where
        T: PartialEq,
    {
        // This function will need rewriting if and when SlicePattern becomes more sophisticated.
        let prefix = prefix.as_slice();
        let n = prefix.len();
        if n <= self.len() {
            let (head, tail) = self.split_at(n);
            if head == prefix {
                return Some(tail);
            }
        }
        None
    }

    /// 回傳移除後綴後的子切片。
    ///
    /// 若切片以 `suffix` 結尾，回傳後綴前的子切片，包裝在 `Some` 中。
    /// 若 `suffix` 為空，直接回傳原始切片。若 `suffix` 等於原始切片，回傳空切片。
    ///
    /// 若切片不以 `suffix` 結尾，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &[10, 40, 30];
    /// assert_eq!(v.strip_suffix(&[30]), Some(&[10, 40][..]));
    /// assert_eq!(v.strip_suffix(&[40, 30]), Some(&[10][..]));
    /// assert_eq!(v.strip_suffix(&[10, 40, 30]), Some(&[][..]));
    /// assert_eq!(v.strip_suffix(&[50]), None);
    /// assert_eq!(v.strip_suffix(&[50, 30]), None);
    /// ```
    #[must_use = "returns the subslice without modifying the original"]
    #[stable(feature = "slice_strip", since = "1.51.0")]
    pub fn strip_suffix<P: SlicePattern<Item = T> + ?Sized>(&self, suffix: &P) -> Option<&[T]>
    where
        T: PartialEq,
    {
        // This function will need rewriting if and when SlicePattern becomes more sophisticated.
        let suffix = suffix.as_slice();
        let (len, n) = (self.len(), suffix.len());
        if n <= len {
            let (head, tail) = self.split_at(len - n);
            if tail == suffix {
                return Some(head);
            }
        }
        None
    }

    /// 回傳移除前綴和後綴後的子切片。
    ///
    /// 若切片以 `prefix` 開頭且以 `suffix` 結尾，回傳前綴後和後綴前的子切片，包裝在 `Some` 中。
    ///
    /// 若切片不以 `prefix` 開頭或不以 `suffix` 結尾，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(strip_circumfix)]
    ///
    /// let v = &[10, 50, 40, 30];
    /// assert_eq!(v.strip_circumfix(&[10], &[30]), Some(&[50, 40][..]));
    /// assert_eq!(v.strip_circumfix(&[10], &[40, 30]), Some(&[50][..]));
    /// assert_eq!(v.strip_circumfix(&[10, 50], &[40, 30]), Some(&[][..]));
    /// assert_eq!(v.strip_circumfix(&[50], &[30]), None);
    /// assert_eq!(v.strip_circumfix(&[10], &[40]), None);
    /// assert_eq!(v.strip_circumfix(&[], &[40, 30]), Some(&[10, 50][..]));
    /// assert_eq!(v.strip_circumfix(&[10, 50], &[]), Some(&[40, 30][..]));
    /// ```
    #[must_use = "returns the subslice without modifying the original"]
    #[unstable(feature = "strip_circumfix", issue = "147946")]
    pub fn strip_circumfix<S, P>(&self, prefix: &P, suffix: &S) -> Option<&[T]>
    where
        T: PartialEq,
        S: SlicePattern<Item = T> + ?Sized,
        P: SlicePattern<Item = T> + ?Sized,
    {
        self.strip_prefix(prefix)?.strip_suffix(suffix)
    }

    /// 回傳移除可選前綴後的子切片。
    ///
    /// 若切片以 `prefix` 開頭，回傳前綴後的子切片。若 `prefix`
    /// 為空或切片不以 `prefix` 開頭，直接回傳原始切片。
    /// 若 `prefix` 等於原始切片，回傳空切片。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(trim_prefix_suffix)]
    ///
    /// let v = &[10, 40, 30];
    ///
    /// // Prefix present - removes it
    /// assert_eq!(v.trim_prefix(&[10]), &[40, 30][..]);
    /// assert_eq!(v.trim_prefix(&[10, 40]), &[30][..]);
    /// assert_eq!(v.trim_prefix(&[10, 40, 30]), &[][..]);
    ///
    /// // Prefix absent - returns original slice
    /// assert_eq!(v.trim_prefix(&[50]), &[10, 40, 30][..]);
    /// assert_eq!(v.trim_prefix(&[10, 50]), &[10, 40, 30][..]);
    ///
    /// let prefix : &str = "he";
    /// assert_eq!(b"hello".trim_prefix(prefix.as_bytes()), b"llo".as_ref());
    /// ```
    #[must_use = "returns the subslice without modifying the original"]
    #[unstable(feature = "trim_prefix_suffix", issue = "142312")]
    pub fn trim_prefix<P: SlicePattern<Item = T> + ?Sized>(&self, prefix: &P) -> &[T]
    where
        T: PartialEq,
    {
        // This function will need rewriting if and when SlicePattern becomes more sophisticated.
        let prefix = prefix.as_slice();
        let n = prefix.len();
        if n <= self.len() {
            let (head, tail) = self.split_at(n);
            if head == prefix {
                return tail;
            }
        }
        self
    }

    /// 回傳移除可選後綴後的子切片。
    ///
    /// 若切片以 `suffix` 結尾，回傳後綴前的子切片。若 `suffix`
    /// 為空或切片不以 `suffix` 結尾，直接回傳原始切片。
    /// 若 `suffix` 等於原始切片，回傳空切片。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(trim_prefix_suffix)]
    ///
    /// let v = &[10, 40, 30];
    ///
    /// // Suffix present - removes it
    /// assert_eq!(v.trim_suffix(&[30]), &[10, 40][..]);
    /// assert_eq!(v.trim_suffix(&[40, 30]), &[10][..]);
    /// assert_eq!(v.trim_suffix(&[10, 40, 30]), &[][..]);
    ///
    /// // Suffix absent - returns original slice
    /// assert_eq!(v.trim_suffix(&[50]), &[10, 40, 30][..]);
    /// assert_eq!(v.trim_suffix(&[50, 30]), &[10, 40, 30][..]);
    /// ```
    #[must_use = "returns the subslice without modifying the original"]
    #[unstable(feature = "trim_prefix_suffix", issue = "142312")]
    pub fn trim_suffix<P: SlicePattern<Item = T> + ?Sized>(&self, suffix: &P) -> &[T]
    where
        T: PartialEq,
    {
        // This function will need rewriting if and when SlicePattern becomes more sophisticated.
        let suffix = suffix.as_slice();
        let (len, n) = (self.len(), suffix.len());
        if n <= len {
            let (head, tail) = self.split_at(len - n);
            if tail == suffix {
                return head;
            }
        }
        self
    }

    /// 對此切片進行二元搜尋以尋找給定元素。
    /// 若切片未排序，回傳的結果是未指定且無意義的。
    ///
    /// 若找到該值，則回傳 [`Result::Ok`]，其中包含匹配元素的索引。若有多個匹配項，
    /// 則可能回傳其中任意一個。索引是確定性選擇的，但在未來版本的 Rust 中可能會改變。
    /// 若未找到該值，則回傳 [`Result::Err`]，其中包含在維持排序順序的情況下
    /// 可以插入匹配元素的索引。
    ///
    /// 另請參見 [`binary_search_by`][slice::binary_search_by]、[`binary_search_by_key`][slice::binary_search_by_key] 和 [`partition_point`][slice::partition_point]。
    ///
    /// [`binary_search_by`]: slice::binary_search_by
    /// [`binary_search_by_key`]: slice::binary_search_by_key
    /// [`partition_point`]: slice::partition_point
    ///
    /// # 範例
    ///
    /// 查找四個元素的系列。第一個被找到，位置唯一確定；
    /// 第二個和第三個未找到；第四個可能匹配 `[1, 4]` 中的任意位置。
    ///
    /// ```
    /// let s = [0, 1, 1, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
    ///
    /// assert_eq!(s.binary_search(&13),  Ok(9));
    /// assert_eq!(s.binary_search(&4),   Err(7));
    /// assert_eq!(s.binary_search(&100), Err(13));
    /// let r = s.binary_search(&1);
    /// assert!(match r { Ok(1..=4) => true, _ => false, });
    /// ```
    ///
    /// 若想找到整個*範圍*的匹配項目，而非任意一個，可使用 [`partition_point`][slice::partition_point]：
    /// ```
    /// let s = [0, 1, 1, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
    ///
    /// let low = s.partition_point(|x| x < &1);
    /// assert_eq!(low, 1);
    /// let high = s.partition_point(|x| x <= &1);
    /// assert_eq!(high, 5);
    /// let r = s.binary_search(&1);
    /// assert!((low..high).contains(&r.unwrap()));
    ///
    /// assert!(s[..low].iter().all(|&x| x < 1));
    /// assert!(s[low..high].iter().all(|&x| x == 1));
    /// assert!(s[high..].iter().all(|&x| x > 1));
    ///
    /// // For something not found, the "range" of equal items is empty
    /// assert_eq!(s.partition_point(|x| x < &11), 9);
    /// assert_eq!(s.partition_point(|x| x <= &11), 9);
    /// assert_eq!(s.binary_search(&11), Err(9));
    /// ```
    ///
    /// 若想在維持排序順序的情況下將元素插入已排序的向量，考慮使用 [`partition_point`][slice::partition_point]：
    ///
    /// ```
    /// let mut s = vec![0, 1, 1, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
    /// let num = 42;
    /// let idx = s.partition_point(|&x| x <= num);
    /// // If `num` is unique, `s.partition_point(|&x| x < num)` (with `<`) is equivalent to
    /// // `s.binary_search(&num).unwrap_or_else(|x| x)`, but using `<=` will allow `insert`
    /// // to shift less elements.
    /// s.insert(idx, num);
    /// assert_eq!(s, [0, 1, 1, 1, 1, 2, 3, 5, 8, 13, 21, 34, 42, 55]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn binary_search(&self, x: &T) -> Result<usize, usize>
    where
        T: Ord,
    {
        self.binary_search_by(|p| p.cmp(x))
    }

    /// 使用比較函數對此切片進行二元搜尋。
    ///
    /// 比較函數應回傳一個順序碼，表示其參數相對於目標是 `Less`、`Equal` 還是 `Greater`。
    /// 若切片未排序，或若比較函數未實作與底層切片排序順序一致的順序，
    /// 回傳的結果是未指定且無意義的。
    ///
    /// 若找到該值，則回傳 [`Result::Ok`]，其中包含匹配元素的索引。若有多個匹配項，
    /// 則可能回傳其中任意一個。索引是確定性選擇的，但在未來版本的 Rust 中可能會改變。
    /// 若未找到該值，則回傳 [`Result::Err`]，其中包含在維持排序順序的情況下
    /// 可以插入匹配元素的索引。
    ///
    /// 另請參見 [`binary_search`][slice::binary_search]、[`binary_search_by_key`][slice::binary_search_by_key] 和 [`partition_point`][slice::partition_point]。
    ///
    /// [`binary_search`]: slice::binary_search
    /// [`binary_search_by_key`]: slice::binary_search_by_key
    /// [`partition_point`]: slice::partition_point
    ///
    /// # 範例
    ///
    /// 查找四個元素的系列。第一個被找到，位置唯一確定；
    /// 第二個和第三個未找到；第四個可能匹配 `[1, 4]` 中的任意位置。
    ///
    /// ```
    /// let s = [0, 1, 1, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
    ///
    /// let seek = 13;
    /// assert_eq!(s.binary_search_by(|probe| probe.cmp(&seek)), Ok(9));
    /// let seek = 4;
    /// assert_eq!(s.binary_search_by(|probe| probe.cmp(&seek)), Err(7));
    /// let seek = 100;
    /// assert_eq!(s.binary_search_by(|probe| probe.cmp(&seek)), Err(13));
    /// let seek = 1;
    /// let r = s.binary_search_by(|probe| probe.cmp(&seek));
    /// assert!(match r { Ok(1..=4) => true, _ => false, });
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn binary_search_by<'a, F>(&'a self, mut f: F) -> Result<usize, usize>
    where
        F: FnMut(&'a T) -> Ordering,
    {
        let mut size = self.len();
        if size == 0 {
            return Err(0);
        }
        let mut base = 0usize;

        // This loop intentionally doesn't have an early exit if the comparison
        // returns Equal. We want the number of loop iterations to depend *only*
        // on the size of the input slice so that the CPU can reliably predict
        // the loop count.
        while size > 1 {
            let half = size / 2;
            let mid = base + half;

            // SAFETY: the call is made safe by the following invariants:
            // - `mid >= 0`: by definition
            // - `mid < size`: `mid = size / 2 + size / 4 + size / 8 ...`
            let cmp = f(unsafe { self.get_unchecked(mid) });

            // Binary search interacts poorly with branch prediction, so force
            // the compiler to use conditional moves if supported by the target
            // architecture.
            base = hint::select_unpredictable(cmp == Greater, base, mid);

            // This is imprecise in the case where `size` is odd and the
            // comparison returns Greater: the mid element still gets included
            // by `size` even though it's known to be larger than the element
            // being searched for.
            //
            // This is fine though: we gain more performance by keeping the
            // loop iteration count invariant (and thus predictable) than we
            // lose from considering one additional element.
            size -= half;
        }

        // SAFETY: base is always in [0, size) because base <= mid.
        let cmp = f(unsafe { self.get_unchecked(base) });
        if cmp == Equal {
            // SAFETY: same as the `get_unchecked` above.
            unsafe { hint::assert_unchecked(base < self.len()) };
            Ok(base)
        } else {
            let result = base + (cmp == Less) as usize;
            // SAFETY: same as the `get_unchecked` above.
            // Note that this is `<=`, unlike the assume in the `Ok` path.
            unsafe { hint::assert_unchecked(result <= self.len()) };
            Err(result)
        }
    }

    /// 使用鍵提取函數對此切片進行二元搜尋。
    ///
    /// 假設切片已按鍵排序，例如使用相同鍵提取函數的 [`sort_by_key`][slice::sort_by_key]。
    /// 若切片未按鍵排序，回傳的結果是未指定且無意義的。
    ///
    /// 若找到該值，則回傳 [`Result::Ok`]，其中包含匹配元素的索引。若有多個匹配項，
    /// 則可能回傳其中任意一個。索引是確定性選擇的，但在未來版本的 Rust 中可能會改變。
    /// 若未找到該值，則回傳 [`Result::Err`]，其中包含在維持排序順序的情況下
    /// 可以插入匹配元素的索引。
    ///
    /// 另請參見 [`binary_search`][slice::binary_search]、[`binary_search_by`][slice::binary_search_by] 和 [`partition_point`][slice::partition_point]。
    ///
    /// [`sort_by_key`]: slice::sort_by_key
    /// [`binary_search`]: slice::binary_search
    /// [`binary_search_by`]: slice::binary_search_by
    /// [`partition_point`]: slice::partition_point
    ///
    /// # 範例
    ///
    /// 在按第二個元素排序的配對切片中查找四個元素的系列。
    /// 第一個被找到，位置唯一確定；第二個和第三個未找到；
    /// 第四個可能匹配 `[1, 4]` 中的任意位置。
    ///
    /// ```
    /// let s = [(0, 0), (2, 1), (4, 1), (5, 1), (3, 1),
    ///          (1, 2), (2, 3), (4, 5), (5, 8), (3, 13),
    ///          (1, 21), (2, 34), (4, 55)];
    ///
    /// assert_eq!(s.binary_search_by_key(&13, |&(a, b)| b),  Ok(9));
    /// assert_eq!(s.binary_search_by_key(&4, |&(a, b)| b),   Err(7));
    /// assert_eq!(s.binary_search_by_key(&100, |&(a, b)| b), Err(13));
    /// let r = s.binary_search_by_key(&1, |&(a, b)| b);
    /// assert!(match r { Ok(1..=4) => true, _ => false, });
    /// ```
    // Lint rustdoc::broken_intra_doc_links is allowed as `slice::sort_by_key` is
    // in crate `alloc`, and as such doesn't exists yet when building `core`: #74481.
    // This breaks links when slice is displayed in core, but changing it to use relative links
    // would break when the item is re-exported. So allow the core links to be broken for now.
    #[allow(rustdoc::broken_intra_doc_links)]
    #[stable(feature = "slice_binary_search_by_key", since = "1.10.0")]
    #[inline]
    pub fn binary_search_by_key<'a, B, F>(&'a self, b: &B, mut f: F) -> Result<usize, usize>
    where
        F: FnMut(&'a T) -> B,
        B: Ord,
    {
        self.binary_search_by(|k| f(k).cmp(b))
    }

    /// 以遞增順序排序切片，**不**保留相等元素的初始順序。
    ///
    /// 此排序是不穩定的（即可能重新排序相等元素）、原地的（即不分配記憶體），
    /// 且最壞情況下是 *O*(*n* \* log(*n*))。
    ///
    /// 若 `T` 的 [`Ord`] 實作未實作[全序][total order]，函數可能會恐慌；
    /// 即使函數正常退出，切片中元素的結果順序也是未指定的。另請參見下方的恐慌說明。
    ///
    /// 例如，`|a, b| (a - b).cmp(a)` 是一個既不可傳遞也不可反射也非全序的比較函數，
    /// 對於 `a = 1, b = 2, c = 3` 有 `a < b < c < a`。更多資訊和範例請參見 [`Ord`] 文件。
    ///
    ///
    /// 所有原始元素都將留在切片中，通過內部可變性進行的任何可能修改都會在輸入中觀察到。
    /// 若 `T` 的 [`Ord`] 實作恐慌，同樣如此。
    ///
    /// 對只實作 [`PartialOrd`] 的型別（如 [`f32`] 和 [`f64`]）排序需要額外的注意。
    /// 例如，`f32::NAN != f32::NAN`，不滿足 [`Ord`] 的反射性要求。
    /// 透過使用 `slice::sort_unstable_by` 搭配 [`f32::total_cmp`] 或 [`f64::total_cmp`]
    /// 等定義[全序][total order]的替代比較函數，使用者可以排序包含浮點值的切片。
    /// 或者，若切片中的所有值保證在 [`PartialOrd::partial_cmp`] 形成[全序][total order]的子集中，
    /// 則可以使用 `sort_unstable_by(|a, b| a.partial_cmp(b).unwrap())` 排序切片。
    ///
    /// # 目前實作
    ///
    /// 目前的實作基於 Lukas Bergdoll 和 Orson Peters 的 [ipnsort]，
    /// 結合了快速排序的快速平均情況和堆積排序的快速最壞情況，
    /// 在完全排序和反向輸入上達到線性時間。在含有 k 個不同元素的輸入上，
    /// 排序資料的預期時間是 *O*(*n* \* log(*k*))。
    ///
    /// 它通常比穩定排序更快，除了少數特殊情況，例如切片部分排序時。
    ///
    /// # 恐慌
    ///
    /// 若 `T` 的 [`Ord`] 實作未實作[全序][total order]，或若 [`Ord`] 實作恐慌，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [4, -5, 1, -3, 2];
    ///
    /// v.sort_unstable();
    /// assert_eq!(v, [-5, -3, 1, 2, 4]);
    /// ```
    ///
    /// [ipnsort]: https://github.com/Voultapher/sort-research-rs/tree/main/ipnsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[stable(feature = "sort_unstable", since = "1.20.0")]
    #[inline]
    pub fn sort_unstable(&mut self)
    where
        T: Ord,
    {
        sort::unstable::sort(self, &mut T::lt);
    }

    /// 使用比較函數以遞增順序排序切片，**不**保留相等元素的初始順序。
    ///
    /// 此排序是不穩定的（即可能重新排序相等元素）、原地的（即不分配記憶體），
    /// 且最壞情況下是 *O*(*n* \* log(*n*))。
    ///
    /// 若比較函數 `compare` 未實作[全序][total order]，函數可能會恐慌；
    /// 即使函數正常退出，切片中元素的結果順序也是未指定的。另請參見下方的恐慌說明。
    ///
    /// 例如，`|a, b| (a - b).cmp(a)` 是一個既不可傳遞也不可反射也非全序的比較函數，
    /// 對於 `a = 1, b = 2, c = 3` 有 `a < b < c < a`。更多資訊和範例請參見 [`Ord`] 文件。
    ///
    /// 所有原始元素都將留在切片中，通過內部可變性進行的任何可能修改都會在輸入中觀察到。
    /// 若 `compare` 恐慌，同樣如此。
    ///
    /// # 目前實作
    ///
    /// 目前的實作基於 Lukas Bergdoll 和 Orson Peters 的 [ipnsort]，
    /// 結合了快速排序的快速平均情況和堆積排序的快速最壞情況，
    /// 在完全排序和反向輸入上達到線性時間。在含有 k 個不同元素的輸入上，
    /// 排序資料的預期時間是 *O*(*n* \* log(*k*))。
    ///
    /// 它通常比穩定排序更快，除了少數特殊情況，例如切片部分排序時。
    ///
    /// # 恐慌
    ///
    /// 若 `compare` 未實作[全序][total order]，或若 `compare` 本身恐慌，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [4, -5, 1, -3, 2];
    /// v.sort_unstable_by(|a, b| a.cmp(b));
    /// assert_eq!(v, [-5, -3, 1, 2, 4]);
    ///
    /// // reverse sorting
    /// v.sort_unstable_by(|a, b| b.cmp(a));
    /// assert_eq!(v, [4, 2, 1, -3, -5]);
    /// ```
    ///
    /// [ipnsort]: https://github.com/Voultapher/sort-research-rs/tree/main/ipnsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[stable(feature = "sort_unstable", since = "1.20.0")]
    #[inline]
    pub fn sort_unstable_by<F>(&mut self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        sort::unstable::sort(self, &mut |a, b| compare(a, b) == Ordering::Less);
    }

    /// 使用鍵提取函數以遞增順序排序切片，**不**保留相等元素的初始順序。
    ///
    /// 此排序是不穩定的（即可能重新排序相等元素）、原地的（即不分配記憶體），
    /// 且最壞情況下是 *O*(*n* \* log(*n*))。
    ///
    /// 若 `K` 的 [`Ord`] 實作未實作[全序][total order]，函數可能會恐慌；
    /// 即使函數正常退出，切片中元素的結果順序也是未指定的。另請參見下方的恐慌說明。
    ///
    /// 例如，`|a, b| (a - b).cmp(a)` 是一個既不可傳遞也不可反射也非全序的比較函數，
    /// 對於 `a = 1, b = 2, c = 3` 有 `a < b < c < a`。更多資訊和範例請參見 [`Ord`] 文件。
    ///
    /// 所有原始元素都將留在切片中，通過內部可變性進行的任何可能修改都會在輸入中觀察到。
    /// 若 `K` 的 [`Ord`] 實作恐慌，同樣如此。
    ///
    /// # 目前實作
    ///
    /// 目前的實作基於 Lukas Bergdoll 和 Orson Peters 的 [ipnsort]，
    /// 結合了快速排序的快速平均情況和堆積排序的快速最壞情況，
    /// 在完全排序和反向輸入上達到線性時間。在含有 k 個不同元素的輸入上，
    /// 排序資料的預期時間是 *O*(*n* \* log(*k*))。
    ///
    /// 它通常比穩定排序更快，除了少數特殊情況，例如切片部分排序時。
    ///
    /// # 恐慌
    ///
    /// 若 `K` 的 [`Ord`] 實作未實作[全序][total order]，或若 [`Ord`] 實作恐慌，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [4i32, -5, 1, -3, 2];
    ///
    /// v.sort_unstable_by_key(|k| k.abs());
    /// assert_eq!(v, [1, 2, -3, 4, -5]);
    /// ```
    ///
    /// [ipnsort]: https://github.com/Voultapher/sort-research-rs/tree/main/ipnsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[stable(feature = "sort_unstable", since = "1.20.0")]
    #[inline]
    pub fn sort_unstable_by_key<K, F>(&mut self, mut f: F)
    where
        F: FnMut(&T) -> K,
        K: Ord,
    {
        sort::unstable::sort(self, &mut |a, b| f(a).lt(&f(b)));
    }

    /// 以遞增順序部分排序切片，**不**保留相等元素的初始順序。
    ///
    /// 完成後，對於指定範圍 `start..end`，保證：
    ///
    /// 1. `self[..start]` 中的每個元素小於或等於
    /// 2. `self[start..end]` 中的每個元素（已排序），且小於或等於
    /// 3. `self[end..]` 中的每個元素。
    ///
    /// 此部分排序是不穩定的，表示可能會在指定範圍內重新排序相等元素。
    /// 也可能會重新排序指定範圍外的元素，但上述保證仍然成立。
    ///
    /// 此部分排序是原地的（即不分配記憶體），且最壞情況下是 *O*(*n* + *k* \* log(*k*))，
    /// 其中 *n* 是切片的長度，*k* 是指定範圍的長度。
    ///
    /// 請參見 [`sort_unstable`][slice::sort_unstable] 的文件以了解實作說明。
    ///
    /// # 恐慌
    ///
    /// 若 `T` 的 [`Ord`] 實作未實作全序，或若 [`Ord`] 實作恐慌，或若指定範圍越界，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_partial_sort_unstable)]
    ///
    /// let mut v = [4, -5, 1, -3, 2];
    ///
    /// // empty range at the beginning, nothing changed
    /// v.partial_sort_unstable(0..0);
    /// assert_eq!(v, [4, -5, 1, -3, 2]);
    ///
    /// // empty range in the middle, partitioning the slice
    /// v.partial_sort_unstable(2..2);
    /// for i in 0..2 {
    ///    assert!(v[i] <= v[2]);
    /// }
    /// for i in 3..v.len() {
    ///   assert!(v[2] <= v[i]);
    /// }
    ///
    /// // single element range, same as select_nth_unstable
    /// v.partial_sort_unstable(2..3);
    /// for i in 0..2 {
    ///    assert!(v[i] <= v[2]);
    /// }
    /// for i in 3..v.len() {
    ///   assert!(v[2] <= v[i]);
    /// }
    ///
    /// // partial sort a subrange
    /// v.partial_sort_unstable(1..4);
    /// assert_eq!(&v[1..4], [-3, 1, 2]);
    ///
    /// // partial sort the whole range, same as sort_unstable
    /// v.partial_sort_unstable(..);
    /// assert_eq!(v, [-5, -3, 1, 2, 4]);
    /// ```
    ///
    /// [`sort_unstable`]: slice::sort_unstable
    #[unstable(feature = "slice_partial_sort_unstable", issue = "149046")]
    #[inline]
    pub fn partial_sort_unstable<R>(&mut self, range: R)
    where
        T: Ord,
        R: RangeBounds<usize>,
    {
        sort::unstable::partial_sort(self, range, T::lt);
    }

    /// 使用比較函數以遞增順序部分排序切片，**不**保留相等元素的初始順序。
    ///
    /// 完成後，對於指定範圍 `start..end`，保證：
    ///
    /// 1. `self[..start]` 中的每個元素小於或等於
    /// 2. `self[start..end]` 中的每個元素（已排序），且小於或等於
    /// 3. `self[end..]` 中的每個元素。
    ///
    /// 此部分排序是不穩定的，表示可能會在指定範圍內重新排序相等元素。
    /// 也可能會重新排序指定範圍外的元素，但上述保證仍然成立。
    ///
    /// 此部分排序是原地的（即不分配記憶體），且最壞情況下是 *O*(*n* + *k* \* log(*k*))，
    /// 其中 *n* 是切片的長度，*k* 是指定範圍的長度。
    ///
    /// 請參見 [`sort_unstable_by`][slice::sort_unstable_by] 的文件以了解實作說明。
    ///
    /// # 恐慌
    ///
    /// 若 `compare` 未實作全序，或若 `compare` 本身恐慌，或若指定範圍越界，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_partial_sort_unstable)]
    ///
    /// let mut v = [4, -5, 1, -3, 2];
    ///
    /// // empty range at the beginning, nothing changed
    /// v.partial_sort_unstable_by(0..0, |a, b| b.cmp(a));
    /// assert_eq!(v, [4, -5, 1, -3, 2]);
    ///
    /// // empty range in the middle, partitioning the slice
    /// v.partial_sort_unstable_by(2..2, |a, b| b.cmp(a));
    /// for i in 0..2 {
    ///    assert!(v[i] >= v[2]);
    /// }
    /// for i in 3..v.len() {
    ///   assert!(v[2] >= v[i]);
    /// }
    ///
    /// // single element range, same as select_nth_unstable
    /// v.partial_sort_unstable_by(2..3, |a, b| b.cmp(a));
    /// for i in 0..2 {
    ///    assert!(v[i] >= v[2]);
    /// }
    /// for i in 3..v.len() {
    ///   assert!(v[2] >= v[i]);
    /// }
    ///
    /// // partial sort a subrange
    /// v.partial_sort_unstable_by(1..4, |a, b| b.cmp(a));
    /// assert_eq!(&v[1..4], [2, 1, -3]);
    ///
    /// // partial sort the whole range, same as sort_unstable
    /// v.partial_sort_unstable_by(.., |a, b| b.cmp(a));
    /// assert_eq!(v, [4, 2, 1, -3, -5]);
    /// ```
    ///
    /// [`sort_unstable_by`]: slice::sort_unstable_by
    #[unstable(feature = "slice_partial_sort_unstable", issue = "149046")]
    #[inline]
    pub fn partial_sort_unstable_by<F, R>(&mut self, range: R, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
        R: RangeBounds<usize>,
    {
        sort::unstable::partial_sort(self, range, |a, b| compare(a, b) == Less);
    }

    /// 使用鍵提取函數以遞增順序部分排序切片，**不**保留相等元素的初始順序。
    ///
    /// 完成後，對於指定範圍 `start..end`，保證：
    ///
    /// 1. `self[..start]` 中的每個元素小於或等於
    /// 2. `self[start..end]` 中的每個元素（已排序），且小於或等於
    /// 3. `self[end..]` 中的每個元素。
    ///
    /// 此部分排序是不穩定的，表示可能會在指定範圍內重新排序相等元素。
    /// 也可能會重新排序指定範圍外的元素，但上述保證仍然成立。
    ///
    /// 此部分排序是原地的（即不分配記憶體），且最壞情況下是 *O*(*n* + *k* \* log(*k*))，
    /// 其中 *n* 是切片的長度，*k* 是指定範圍的長度。
    ///
    /// 請參見 [`sort_unstable_by_key`][slice::sort_unstable_by_key] 的文件以了解實作說明。
    ///
    /// # 恐慌
    ///
    /// 若 `K` 的 [`Ord`] 實作未實作全序，或若 [`Ord`] 實作恐慌，或若指定範圍越界，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_partial_sort_unstable)]
    ///
    /// let mut v = [4i32, -5, 1, -3, 2];
    ///
    /// // empty range at the beginning, nothing changed
    /// v.partial_sort_unstable_by_key(0..0, |k| k.abs());
    /// assert_eq!(v, [4, -5, 1, -3, 2]);
    ///
    /// // empty range in the middle, partitioning the slice
    /// v.partial_sort_unstable_by_key(2..2, |k| k.abs());
    /// for i in 0..2 {
    ///    assert!(v[i].abs() <= v[2].abs());
    /// }
    /// for i in 3..v.len() {
    ///   assert!(v[2].abs() <= v[i].abs());
    /// }
    ///
    /// // single element range, same as select_nth_unstable
    /// v.partial_sort_unstable_by_key(2..3, |k| k.abs());
    /// for i in 0..2 {
    ///    assert!(v[i].abs() <= v[2].abs());
    /// }
    /// for i in 3..v.len() {
    ///   assert!(v[2].abs() <= v[i].abs());
    /// }
    ///
    /// // partial sort a subrange
    /// v.partial_sort_unstable_by_key(1..4, |k| k.abs());
    /// assert_eq!(&v[1..4], [2, -3, 4]);
    ///
    /// // partial sort the whole range, same as sort_unstable
    /// v.partial_sort_unstable_by_key(.., |k| k.abs());
    /// assert_eq!(v, [1, 2, -3, 4, -5]);
    /// ```
    ///
    /// [`sort_unstable_by_key`]: slice::sort_unstable_by_key
    #[unstable(feature = "slice_partial_sort_unstable", issue = "149046")]
    #[inline]
    pub fn partial_sort_unstable_by_key<K, F, R>(&mut self, range: R, mut f: F)
    where
        F: FnMut(&T) -> K,
        K: Ord,
        R: RangeBounds<usize>,
    {
        sort::unstable::partial_sort(self, range, |a, b| f(a).lt(&f(b)));
    }

    /// 重新排列切片，使 `index` 處的元素處於排序順序位置。
    /// `index` 之前的所有元素都將 `<=` 此值，之後的所有元素都將 `>=` 此值。
    ///
    /// 此重新排列是不穩定的（即任何與第 n 個元素比較相等的元素都可能最終到達該位置），
    /// 是原地的（即不分配記憶體），且在 *O*(*n*) 時間內執行。
    /// 此函數在其他函式庫中也稱為「第 k 個元素」。
    ///
    /// 回傳一個三元組，將重新排列的切片分成三部分：
    ///
    /// * `index` 之前未排序的子切片，其所有元素滿足 `x <= self[index]`。
    ///
    /// * `index` 處的元素。
    ///
    /// * `index` 之後未排序的子切片，其所有元素滿足 `x >= self[index]`。
    ///
    /// # 目前實作
    ///
    /// 目前的演算法是基於 Lukas Bergdoll 和 Orson Peters 的 [ipnsort] 的 introselect 實作，
    /// 也是 [`sort_unstable`][slice::sort_unstable] 的基礎。後備演算法是使用 Tukey 九分位數
    /// 進行軸點選取的中位數的中位數，保證所有輸入的線性執行時間。
    ///
    /// [`sort_unstable`]: slice::sort_unstable
    ///
    /// # 恐慌
    ///
    /// 當 `index >= len()` 時恐慌，因此在空切片上始終恐慌。
    ///
    /// 若 `T` 的 [`Ord`] 實作未實作[全序][total order]，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [-5i32, 4, 2, -3, 1];
    ///
    /// // Find the items `<=` to the median, the median itself, and the items `>=` to it.
    /// let (lesser, median, greater) = v.select_nth_unstable(2);
    ///
    /// assert!(lesser == [-3, -5] || lesser == [-5, -3]);
    /// assert_eq!(median, &mut 1);
    /// assert!(greater == [4, 2] || greater == [2, 4]);
    ///
    /// // We are only guaranteed the slice will be one of the following, based on the way we sort
    /// // about the specified index.
    /// assert!(v == [-3, -5, 1, 2, 4] ||
    ///         v == [-5, -3, 1, 2, 4] ||
    ///         v == [-3, -5, 1, 4, 2] ||
    ///         v == [-5, -3, 1, 4, 2]);
    /// ```
    ///
    /// [ipnsort]: https://github.com/Voultapher/sort-research-rs/tree/main/ipnsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[stable(feature = "slice_select_nth_unstable", since = "1.49.0")]
    #[inline]
    pub fn select_nth_unstable(&mut self, index: usize) -> (&mut [T], &mut T, &mut [T])
    where
        T: Ord,
    {
        sort::select::partition_at_index(self, index, T::lt)
    }

    /// 使用比較函數重新排列切片，使 `index` 處的元素處於排序順序位置。
    /// 根據比較函數，`index` 之前的所有元素都將 `<=` 此值，之後的所有元素都將 `>=` 此值。
    ///
    /// 此重新排列是不穩定的（即任何與第 n 個元素比較相等的元素都可能最終到達該位置），
    /// 是原地的（即不分配記憶體），且在 *O*(*n*) 時間內執行。
    /// 此函數在其他函式庫中也稱為「第 k 個元素」。
    ///
    /// 回傳一個三元組，將重新排列的切片分成三部分：
    ///
    /// * `index` 之前未排序的子切片，其所有元素滿足
    ///   `compare(x, self[index]).is_le()`。
    ///
    /// * `index` 處的元素。
    ///
    /// * `index` 之後未排序的子切片，其所有元素滿足
    ///   `compare(x, self[index]).is_ge()`。
    ///
    /// # 目前實作
    ///
    /// 目前的演算法是基於 Lukas Bergdoll 和 Orson Peters 的 [ipnsort] 的 introselect 實作，
    /// 也是 [`sort_unstable`][slice::sort_unstable] 的基礎。後備演算法是使用 Tukey 九分位數
    /// 進行軸點選取的中位數的中位數，保證所有輸入的線性執行時間。
    ///
    /// [`sort_unstable`]: slice::sort_unstable
    ///
    /// # 恐慌
    ///
    /// 當 `index >= len()` 時恐慌，因此在空切片上始終恐慌。
    ///
    /// 若 `compare` 未實作[全序][total order]，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [-5i32, 4, 2, -3, 1];
    ///
    /// // Find the items `>=` to the median, the median itself, and the items `<=` to it, by using
    /// // a reversed comparator.
    /// let (before, median, after) = v.select_nth_unstable_by(2, |a, b| b.cmp(a));
    ///
    /// assert!(before == [4, 2] || before == [2, 4]);
    /// assert_eq!(median, &mut 1);
    /// assert!(after == [-3, -5] || after == [-5, -3]);
    ///
    /// // We are only guaranteed the slice will be one of the following, based on the way we sort
    /// // about the specified index.
    /// assert!(v == [2, 4, 1, -5, -3] ||
    ///         v == [2, 4, 1, -3, -5] ||
    ///         v == [4, 2, 1, -5, -3] ||
    ///         v == [4, 2, 1, -3, -5]);
    /// ```
    ///
    /// [ipnsort]: https://github.com/Voultapher/sort-research-rs/tree/main/ipnsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[stable(feature = "slice_select_nth_unstable", since = "1.49.0")]
    #[inline]
    pub fn select_nth_unstable_by<F>(
        &mut self,
        index: usize,
        mut compare: F,
    ) -> (&mut [T], &mut T, &mut [T])
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        sort::select::partition_at_index(self, index, |a: &T, b: &T| compare(a, b) == Less)
    }

    /// 使用鍵提取函數重新排列切片，使 `index` 處的元素處於排序順序位置。
    /// `index` 之前的所有元素的鍵將 `<=` `index` 處的鍵，之後的所有元素的鍵將 `>=` 它。
    ///
    /// 此重新排列是不穩定的（即任何與第 n 個元素比較相等的元素都可能最終到達該位置），
    /// 是原地的（即不分配記憶體），且在 *O*(*n*) 時間內執行。
    /// 此函數在其他函式庫中也稱為「第 k 個元素」。
    ///
    /// 回傳一個三元組，將重新排列的切片分成三部分：
    ///
    /// * `index` 之前未排序的子切片，其所有元素滿足 `f(x) <= f(self[index])`。
    ///
    /// * `index` 處的元素。
    ///
    /// * `index` 之後未排序的子切片，其所有元素滿足 `f(x) >= f(self[index])`。
    ///
    /// # 目前實作
    ///
    /// 目前的演算法是基於 Lukas Bergdoll 和 Orson Peters 的 [ipnsort] 的 introselect 實作，
    /// 也是 [`sort_unstable`][slice::sort_unstable] 的基礎。後備演算法是使用 Tukey 九分位數
    /// 進行軸點選取的中位數的中位數，保證所有輸入的線性執行時間。
    ///
    /// [`sort_unstable`]: slice::sort_unstable
    ///
    /// # 恐慌
    ///
    /// 當 `index >= len()` 時恐慌，因此在空切片上始終恐慌。
    ///
    /// 若 `K: Ord` 未實作全序，可能會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [-5i32, 4, 1, -3, 2];
    ///
    /// // Find the items `<=` to the absolute median, the absolute median itself, and the items
    /// // `>=` to it.
    /// let (lesser, median, greater) = v.select_nth_unstable_by_key(2, |a| a.abs());
    ///
    /// assert!(lesser == [1, 2] || lesser == [2, 1]);
    /// assert_eq!(median, &mut -3);
    /// assert!(greater == [4, -5] || greater == [-5, 4]);
    ///
    /// // We are only guaranteed the slice will be one of the following, based on the way we sort
    /// // about the specified index.
    /// assert!(v == [1, 2, -3, 4, -5] ||
    ///         v == [1, 2, -3, -5, 4] ||
    ///         v == [2, 1, -3, 4, -5] ||
    ///         v == [2, 1, -3, -5, 4]);
    /// ```
    ///
    /// [ipnsort]: https://github.com/Voultapher/sort-research-rs/tree/main/ipnsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[stable(feature = "slice_select_nth_unstable", since = "1.49.0")]
    #[inline]
    pub fn select_nth_unstable_by_key<K, F>(
        &mut self,
        index: usize,
        mut f: F,
    ) -> (&mut [T], &mut T, &mut [T])
    where
        F: FnMut(&T) -> K,
        K: Ord,
    {
        sort::select::partition_at_index(self, index, |a: &T, b: &T| f(a).lt(&f(b)))
    }

    /// 根據 [`PartialEq`] 特徵實作，將所有連續重複元素移至切片末尾。
    ///
    /// 回傳兩個切片。第一個不包含連續重複元素。
    /// 第二個以未指定順序包含所有重複項。
    ///
    /// 若切片已排序，第一個回傳的切片不包含重複項。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_partition_dedup)]
    ///
    /// let mut slice = [1, 2, 2, 3, 3, 2, 1, 1];
    ///
    /// let (dedup, duplicates) = slice.partition_dedup();
    ///
    /// assert_eq!(dedup, [1, 2, 3, 2, 1]);
    /// assert_eq!(duplicates, [2, 3, 1]);
    /// ```
    #[unstable(feature = "slice_partition_dedup", issue = "54279")]
    #[inline]
    pub fn partition_dedup(&mut self) -> (&mut [T], &mut [T])
    where
        T: PartialEq,
    {
        self.partition_dedup_by(|a, b| a == b)
    }

    /// 根據給定的相等關係，將連續元素中除第一個外的所有元素移至切片末尾。
    ///
    /// 回傳兩個切片。第一個不包含連續重複元素。
    /// 第二個以未指定順序包含所有重複項。
    ///
    /// `same_bucket` 函數接收來自切片的兩個元素的參照，
    /// 必須確定元素是否相等。元素以與其在切片中順序相反的順序傳遞，
    /// 因此若 `same_bucket(a, b)` 回傳 `true`，`a` 將被移至切片末尾。
    ///
    /// 若切片已排序，第一個回傳的切片不包含重複項。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_partition_dedup)]
    ///
    /// let mut slice = ["foo", "Foo", "BAZ", "Bar", "bar", "baz", "BAZ"];
    ///
    /// let (dedup, duplicates) = slice.partition_dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    ///
    /// assert_eq!(dedup, ["foo", "BAZ", "Bar", "baz"]);
    /// assert_eq!(duplicates, ["bar", "Foo", "BAZ"]);
    /// ```
    #[unstable(feature = "slice_partition_dedup", issue = "54279")]
    #[inline]
    pub fn partition_dedup_by<F>(&mut self, mut same_bucket: F) -> (&mut [T], &mut [T])
    where
        F: FnMut(&mut T, &mut T) -> bool,
    {
        // Although we have a mutable reference to `self`, we cannot make
        // *arbitrary* changes. The `same_bucket` calls could panic, so we
        // must ensure that the slice is in a valid state at all times.
        //
        // The way that we handle this is by using swaps; we iterate
        // over all the elements, swapping as we go so that at the end
        // the elements we wish to keep are in the front, and those we
        // wish to reject are at the back. We can then split the slice.
        // This operation is still `O(n)`.
        //
        // Example: We start in this state, where `r` represents "next
        // read" and `w` represents "next_write".
        //
        //           r
        //     +---+---+---+---+---+---+
        //     | 0 | 1 | 1 | 2 | 3 | 3 |
        //     +---+---+---+---+---+---+
        //           w
        //
        // Comparing self[r] against self[w-1], this is not a duplicate, so
        // we swap self[r] and self[w] (no effect as r==w) and then increment both
        // r and w, leaving us with:
        //
        //               r
        //     +---+---+---+---+---+---+
        //     | 0 | 1 | 1 | 2 | 3 | 3 |
        //     +---+---+---+---+---+---+
        //               w
        //
        // Comparing self[r] against self[w-1], this value is a duplicate,
        // so we increment `r` but leave everything else unchanged:
        //
        //                   r
        //     +---+---+---+---+---+---+
        //     | 0 | 1 | 1 | 2 | 3 | 3 |
        //     +---+---+---+---+---+---+
        //               w
        //
        // Comparing self[r] against self[w-1], this is not a duplicate,
        // so swap self[r] and self[w] and advance r and w:
        //
        //                       r
        //     +---+---+---+---+---+---+
        //     | 0 | 1 | 2 | 1 | 3 | 3 |
        //     +---+---+---+---+---+---+
        //                   w
        //
        // Not a duplicate, repeat:
        //
        //                           r
        //     +---+---+---+---+---+---+
        //     | 0 | 1 | 2 | 3 | 1 | 3 |
        //     +---+---+---+---+---+---+
        //                       w
        //
        // Duplicate, advance r. End of slice. Split at w.

        let len = self.len();
        if len <= 1 {
            return (self, &mut []);
        }

        let ptr = self.as_mut_ptr();
        let mut next_read: usize = 1;
        let mut next_write: usize = 1;

        // SAFETY: the `while` condition guarantees `next_read` and `next_write`
        // are less than `len`, thus are inside `self`. `prev_ptr_write` points to
        // one element before `ptr_write`, but `next_write` starts at 1, so
        // `prev_ptr_write` is never less than 0 and is inside the slice.
        // This fulfils the requirements for dereferencing `ptr_read`, `prev_ptr_write`
        // and `ptr_write`, and for using `ptr.add(next_read)`, `ptr.add(next_write - 1)`
        // and `prev_ptr_write.offset(1)`.
        //
        // `next_write` is also incremented at most once per loop at most meaning
        // no element is skipped when it may need to be swapped.
        //
        // `ptr_read` and `prev_ptr_write` never point to the same element. This
        // is required for `&mut *ptr_read`, `&mut *prev_ptr_write` to be safe.
        // The explanation is simply that `next_read >= next_write` is always true,
        // thus `next_read > next_write - 1` is too.
        unsafe {
            // Avoid bounds checks by using raw pointers.
            while next_read < len {
                let ptr_read = ptr.add(next_read);
                let prev_ptr_write = ptr.add(next_write - 1);
                if !same_bucket(&mut *ptr_read, &mut *prev_ptr_write) {
                    if next_read != next_write {
                        let ptr_write = prev_ptr_write.add(1);
                        mem::swap(&mut *ptr_read, &mut *ptr_write);
                    }
                    next_write += 1;
                }
                next_read += 1;
            }
        }

        self.split_at_mut(next_write)
    }

    /// 將解析為相同鍵的連續元素中除第一個外的所有元素移至切片末尾。
    ///
    /// 回傳兩個切片。第一個不包含連續重複元素。
    /// 第二個以未指定順序包含所有重複項。
    ///
    /// 若切片已排序，第一個回傳的切片不包含重複項。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_partition_dedup)]
    ///
    /// let mut slice = [10, 20, 21, 30, 30, 20, 11, 13];
    ///
    /// let (dedup, duplicates) = slice.partition_dedup_by_key(|i| *i / 10);
    ///
    /// assert_eq!(dedup, [10, 20, 30, 20, 11]);
    /// assert_eq!(duplicates, [21, 30, 13]);
    /// ```
    #[unstable(feature = "slice_partition_dedup", issue = "54279")]
    #[inline]
    pub fn partition_dedup_by_key<K, F>(&mut self, mut key: F) -> (&mut [T], &mut [T])
    where
        F: FnMut(&mut T) -> K,
        K: PartialEq,
    {
        self.partition_dedup_by(|a, b| key(a) == key(b))
    }

    /// 就地旋轉切片，使切片的前 `mid` 個元素移至末尾，
    /// 而後 `self.len() - mid` 個元素移至前面。
    ///
    /// 呼叫 `rotate_left` 後，之前在索引 `mid` 處的元素將成為切片中的第一個元素。
    ///
    /// # 恐慌
    ///
    /// 若 `mid` 大於切片的長度，此函數將恐慌。請注意，`mid == self.len()` 不會恐慌，
    /// 是一個無操作的旋轉。
    ///
    /// # 複雜度
    ///
    /// 花費線性時間（相對於 `self.len()`）。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut a = ['a', 'b', 'c', 'd', 'e', 'f'];
    /// a.rotate_left(2);
    /// assert_eq!(a, ['c', 'd', 'e', 'f', 'a', 'b']);
    /// ```
    ///
    /// 旋轉子切片：
    ///
    /// ```
    /// let mut a = ['a', 'b', 'c', 'd', 'e', 'f'];
    /// a[1..5].rotate_left(1);
    /// assert_eq!(a, ['a', 'c', 'd', 'e', 'b', 'f']);
    /// ```
    #[stable(feature = "slice_rotate", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_slice_rotate", since = "1.92.0")]
    pub const fn rotate_left(&mut self, mid: usize) {
        assert!(mid <= self.len());
        let k = self.len() - mid;
        let p = self.as_mut_ptr();

        // SAFETY: The range `[p.add(mid) - mid, p.add(mid) + k)` is trivially
        // valid for reading and writing, as required by `ptr_rotate`.
        unsafe {
            rotate::ptr_rotate(mid, p.add(mid), k);
        }
    }

    /// 就地旋轉切片，使切片的前 `self.len() - k` 個元素移至末尾，
    /// 而後 `k` 個元素移至前面。
    ///
    /// 呼叫 `rotate_right` 後，之前在索引 `self.len() - k` 處的元素將成為切片中的第一個元素。
    ///
    /// # 恐慌
    ///
    /// 若 `k` 大於切片的長度，此函數將恐慌。請注意，`k == self.len()` 不會恐慌，
    /// 是一個無操作的旋轉。
    ///
    /// # 複雜度
    ///
    /// 花費線性時間（相對於 `self.len()`）。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut a = ['a', 'b', 'c', 'd', 'e', 'f'];
    /// a.rotate_right(2);
    /// assert_eq!(a, ['e', 'f', 'a', 'b', 'c', 'd']);
    /// ```
    ///
    /// 旋轉子切片：
    ///
    /// ```
    /// let mut a = ['a', 'b', 'c', 'd', 'e', 'f'];
    /// a[1..5].rotate_right(1);
    /// assert_eq!(a, ['a', 'e', 'b', 'c', 'd', 'f']);
    /// ```
    #[stable(feature = "slice_rotate", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_slice_rotate", since = "1.92.0")]
    pub const fn rotate_right(&mut self, k: usize) {
        assert!(k <= self.len());
        let mid = self.len() - k;
        let p = self.as_mut_ptr();

        // SAFETY: The range `[p.add(mid) - mid, p.add(mid) + k)` is trivially
        // valid for reading and writing, as required by `ptr_rotate`.
        unsafe {
            rotate::ptr_rotate(mid, p.add(mid), k);
        }
    }

    /// 透過複製 `value` 來填充 `self` 的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut buf = vec![0; 10];
    /// buf.fill(1);
    /// assert_eq!(buf, vec![1; 10]);
    /// ```
    #[doc(alias = "memset")]
    #[stable(feature = "slice_fill", since = "1.50.0")]
    pub fn fill(&mut self, value: T)
    where
        T: Clone,
    {
        specialize::SpecFill::spec_fill(self, value);
    }

    /// 透過重複呼叫閉包來填充 `self` 的元素。
    ///
    /// 此方法使用閉包建立新值。若您想 [`Clone`] 給定值，請使用 [`fill`][slice::fill]。
    /// 若您想使用 [`Default`] 特徵生成值，可以傳遞 [`Default::default`] 作為參數。
    ///
    /// [`fill`]: slice::fill
    ///
    /// # 範例
    ///
    /// ```
    /// let mut buf = vec![1; 10];
    /// buf.fill_with(Default::default);
    /// assert_eq!(buf, vec![0; 10]);
    /// ```
    #[stable(feature = "slice_fill_with", since = "1.51.0")]
    pub fn fill_with<F>(&mut self, mut f: F)
    where
        F: FnMut() -> T,
    {
        for el in self {
            *el = f();
        }
    }

    /// 從 `src` 複製元素到 `self`。
    ///
    /// `src` 的長度必須與 `self` 相同。
    ///
    /// # 恐慌
    ///
    /// 若兩個切片的長度不同，此函數將恐慌。
    ///
    /// # 範例
    ///
    /// 從一個切片複製兩個元素到另一個切片：
    ///
    /// ```
    /// let src = [1, 2, 3, 4];
    /// let mut dst = [0, 0];
    ///
    /// // Because the slices have to be the same length,
    /// // we slice the source slice from four elements
    /// // to two. It will panic if we don't do this.
    /// dst.clone_from_slice(&src[2..]);
    ///
    /// assert_eq!(src, [1, 2, 3, 4]);
    /// assert_eq!(dst, [3, 4]);
    /// ```
    ///
    /// Rust 強制要求在特定作用域中對特定資料只能有一個可變參照而沒有不可變參照。
    /// 因此，嘗試在單個切片上使用 `clone_from_slice` 將導致編譯失敗：
    ///
    /// ```compile_fail
    /// let mut slice = [1, 2, 3, 4, 5];
    ///
    /// slice[..2].clone_from_slice(&slice[3..]); // compile fail!
    /// ```
    ///
    /// 為了解決這個問題，我們可以使用 [`split_at_mut`][slice::split_at_mut] 從切片建立兩個不同的子切片：
    ///
    /// ```
    /// let mut slice = [1, 2, 3, 4, 5];
    ///
    /// {
    ///     let (left, right) = slice.split_at_mut(2);
    ///     left.clone_from_slice(&right[1..]);
    /// }
    ///
    /// assert_eq!(slice, [4, 5, 3, 4, 5]);
    /// ```
    ///
    /// [`copy_from_slice`]: slice::copy_from_slice
    /// [`split_at_mut`]: slice::split_at_mut
    #[stable(feature = "clone_from_slice", since = "1.7.0")]
    #[track_caller]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    pub const fn clone_from_slice(&mut self, src: &[T])
    where
        T: [const] Clone + [const] Destruct,
    {
        self.spec_clone_from(src);
    }

    /// 使用 memcpy 將 `src` 的所有元素複製到 `self`。
    ///
    /// `src` 的長度必須與 `self` 相同。
    ///
    /// 若 `T` 未實作 `Copy`，請使用 [`clone_from_slice`][slice::clone_from_slice]。
    ///
    /// # 恐慌
    ///
    /// 若兩個切片的長度不同，此函數將恐慌。
    ///
    /// # 範例
    ///
    /// 從一個切片複製兩個元素到另一個切片：
    ///
    /// ```
    /// let src = [1, 2, 3, 4];
    /// let mut dst = [0, 0];
    ///
    /// // Because the slices have to be the same length,
    /// // we slice the source slice from four elements
    /// // to two. It will panic if we don't do this.
    /// dst.copy_from_slice(&src[2..]);
    ///
    /// assert_eq!(src, [1, 2, 3, 4]);
    /// assert_eq!(dst, [3, 4]);
    /// ```
    ///
    /// Rust 強制要求在特定作用域中對特定資料只能有一個可變參照而沒有不可變參照。
    /// 因此，嘗試在單個切片上使用 `copy_from_slice` 將導致編譯失敗：
    ///
    /// ```compile_fail
    /// let mut slice = [1, 2, 3, 4, 5];
    ///
    /// slice[..2].copy_from_slice(&slice[3..]); // compile fail!
    /// ```
    ///
    /// 為了解決這個問題，我們可以使用 [`split_at_mut`][slice::split_at_mut] 從切片建立兩個不同的子切片：
    ///
    /// ```
    /// let mut slice = [1, 2, 3, 4, 5];
    ///
    /// {
    ///     let (left, right) = slice.split_at_mut(2);
    ///     left.copy_from_slice(&right[1..]);
    /// }
    ///
    /// assert_eq!(slice, [4, 5, 3, 4, 5]);
    /// ```
    ///
    /// [`clone_from_slice`]: slice::clone_from_slice
    /// [`split_at_mut`]: slice::split_at_mut
    #[doc(alias = "memcpy")]
    #[inline]
    #[stable(feature = "copy_from_slice", since = "1.9.0")]
    #[rustc_const_stable(feature = "const_copy_from_slice", since = "1.87.0")]
    #[track_caller]
    pub const fn copy_from_slice(&mut self, src: &[T])
    where
        T: Copy,
    {
        // SAFETY: `T` implements `Copy`.
        unsafe { copy_from_slice_impl(self, src) }
    }

    /// 使用 memmove 將切片的一部分複製到其自身的另一部分。
    ///
    /// `src` 是 `self` 中要複製來源的範圍。`dest` 是 `self` 中要複製到的範圍的起始索引，
    /// 其長度與 `src` 相同。兩個範圍可能重疊。兩個範圍的結尾必須小於或等於 `self.len()`。
    ///
    /// # 恐慌
    ///
    /// 若任一範圍超過切片末尾，或若 `src` 的末尾在起始之前，此函數將恐慌。
    ///
    /// # 範例
    ///
    /// 在切片內複製四個位元組：
    ///
    /// ```
    /// let mut bytes = *b"Hello, World!";
    ///
    /// bytes.copy_within(1..5, 8);
    ///
    /// assert_eq!(&bytes, b"Hello, Wello!");
    /// ```
    #[stable(feature = "copy_within", since = "1.37.0")]
    #[track_caller]
    pub fn copy_within<R: RangeBounds<usize>>(&mut self, src: R, dest: usize)
    where
        T: Copy,
    {
        let Range { start: src_start, end: src_end } = slice::range(src, ..self.len());
        let count = src_end - src_start;
        assert!(dest <= self.len() - count, "dest is out of bounds");
        // SAFETY: the conditions for `ptr::copy` have all been checked above,
        // as have those for `ptr::add`.
        unsafe {
            // Derive both `src_ptr` and `dest_ptr` from the same loan
            let ptr = self.as_mut_ptr();
            let src_ptr = ptr.add(src_start);
            let dest_ptr = ptr.add(dest);
            ptr::copy(src_ptr, dest_ptr, count);
        }
    }

    /// 將 `self` 中的所有元素與 `other` 中的元素交換。
    ///
    /// `other` 的長度必須與 `self` 相同。
    ///
    /// # 恐慌
    ///
    /// 若兩個切片的長度不同，此函數將恐慌。
    ///
    /// # 範例
    ///
    /// 跨切片交換兩個元素：
    ///
    /// ```
    /// let mut slice1 = [0, 0];
    /// let mut slice2 = [1, 2, 3, 4];
    ///
    /// slice1.swap_with_slice(&mut slice2[2..]);
    ///
    /// assert_eq!(slice1, [3, 4]);
    /// assert_eq!(slice2, [1, 2, 0, 0]);
    /// ```
    ///
    /// Rust 強制要求在特定作用域中對特定資料只能有一個可變參照。
    /// 因此，嘗試在單個切片上使用 `swap_with_slice` 將導致編譯失敗：
    ///
    /// ```compile_fail
    /// let mut slice = [1, 2, 3, 4, 5];
    /// slice[..2].swap_with_slice(&mut slice[3..]); // compile fail!
    /// ```
    ///
    /// 為了解決這個問題，我們可以使用 [`split_at_mut`][slice::split_at_mut] 從切片建立兩個不同的可變子切片：
    ///
    /// ```
    /// let mut slice = [1, 2, 3, 4, 5];
    ///
    /// {
    ///     let (left, right) = slice.split_at_mut(2);
    ///     left.swap_with_slice(&mut right[1..]);
    /// }
    ///
    /// assert_eq!(slice, [4, 5, 3, 1, 2]);
    /// ```
    ///
    /// [`split_at_mut`]: slice::split_at_mut
    #[stable(feature = "swap_with_slice", since = "1.27.0")]
    #[rustc_const_unstable(feature = "const_swap_with_slice", issue = "142204")]
    #[track_caller]
    pub const fn swap_with_slice(&mut self, other: &mut [T]) {
        assert!(self.len() == other.len(), "destination and source slices have different lengths");
        // SAFETY: `self` is valid for `self.len()` elements by definition, and `src` was
        // checked to have the same length. The slices cannot overlap because
        // mutable references are exclusive.
        unsafe {
            ptr::swap_nonoverlapping(self.as_mut_ptr(), other.as_mut_ptr(), self.len());
        }
    }

    /// 計算 `align_to{,_mut}` 的中間和尾部切片長度的函數。
    fn align_to_offsets<U>(&self) -> (usize, usize) {
        // What we gonna do about `rest` is figure out what multiple of `U`s we can put in a
        // lowest number of `T`s. And how many `T`s we need for each such "multiple".
        //
        // Consider for example T=u8 U=u16. Then we can put 1 U in 2 Ts. Simple. Now, consider
        // for example a case where size_of::<T> = 16, size_of::<U> = 24. We can put 2 Us in
        // place of every 3 Ts in the `rest` slice. A bit more complicated.
        //
        // Formula to calculate this is:
        //
        // Us = lcm(size_of::<T>, size_of::<U>) / size_of::<U>
        // Ts = lcm(size_of::<T>, size_of::<U>) / size_of::<T>
        //
        // Expanded and simplified:
        //
        // Us = size_of::<T> / gcd(size_of::<T>, size_of::<U>)
        // Ts = size_of::<U> / gcd(size_of::<T>, size_of::<U>)
        //
        // Luckily since all this is constant-evaluated... performance here matters not!
        const fn gcd(a: usize, b: usize) -> usize {
            if b == 0 { a } else { gcd(b, a % b) }
        }

        // Explicitly wrap the function call in a const block so it gets
        // constant-evaluated even in debug mode.
        let gcd: usize = const { gcd(size_of::<T>(), size_of::<U>()) };
        let ts: usize = size_of::<U>() / gcd;
        let us: usize = size_of::<T>() / gcd;

        // Armed with this knowledge, we can find how many `U`s we can fit!
        let us_len = self.len() / ts * us;
        // And how many `T`s will be in the trailing slice!
        let ts_len = self.len() % ts;
        (us_len, ts_len)
    }

    /// 將切片轉換為另一種型別的切片，確保型別的對齊方式得到維持。
    ///
    /// 此方法將切片分成三個不同的切片：前綴、正確對齊的新型別中間切片和後綴切片。
    /// 在給定的對齊約束和元素大小下，中間部分將盡可能大。
    ///
    /// 當輸入元素 `T` 或輸出元素 `U` 為零大小時，此方法沒有用途，
    /// 將回傳原始切片而不進行任何分割。
    ///
    /// # 安全性
    ///
    /// 此方法本質上是對回傳的中間切片中的元素進行 `transmute`，
    /// 因此適用於 `transmute::<T, U>` 的所有常見注意事項也適用於此處。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// unsafe {
    ///     let bytes: [u8; 7] = [1, 2, 3, 4, 5, 6, 7];
    ///     let (prefix, shorts, suffix) = bytes.align_to::<u16>();
    ///     // less_efficient_algorithm_for_bytes(prefix);
    ///     // more_efficient_algorithm_for_aligned_shorts(shorts);
    ///     // less_efficient_algorithm_for_bytes(suffix);
    /// }
    /// ```
    #[stable(feature = "slice_align_to", since = "1.30.0")]
    #[must_use]
    pub unsafe fn align_to<U>(&self) -> (&[T], &[U], &[T]) {
        // Note that most of this function will be constant-evaluated,
        if U::IS_ZST || T::IS_ZST {
            // handle ZSTs specially, which is – don't handle them at all.
            return (self, &[], &[]);
        }

        // First, find at what point do we split between the first and 2nd slice. Easy with
        // ptr.align_offset.
        let ptr = self.as_ptr();
        // SAFETY: See the `align_to_mut` method for the detailed safety comment.
        let offset = unsafe { crate::ptr::align_offset(ptr, align_of::<U>()) };
        if offset > self.len() {
            (self, &[], &[])
        } else {
            let (left, rest) = self.split_at(offset);
            let (us_len, ts_len) = rest.align_to_offsets::<U>();
            // Inform Miri that we want to consider the "middle" pointer to be suitably aligned.
            #[cfg(miri)]
            crate::intrinsics::miri_promise_symbolic_alignment(
                rest.as_ptr().cast(),
                align_of::<U>(),
            );
            // SAFETY: now `rest` is definitely aligned, so `from_raw_parts` below is okay,
            // since the caller guarantees that we can transmute `T` to `U` safely.
            unsafe {
                (
                    left,
                    from_raw_parts(rest.as_ptr() as *const U, us_len),
                    from_raw_parts(rest.as_ptr().add(rest.len() - ts_len), ts_len),
                )
            }
        }
    }

    /// 將可變切片轉換為另一種型別的可變切片，確保型別的對齊方式得到維持。
    ///
    /// 此方法將切片分成三個不同的切片：前綴、正確對齊的新型別中間切片和後綴切片。
    /// 在給定的對齊約束和元素大小下，中間部分將盡可能大。
    ///
    /// 當輸入元素 `T` 或輸出元素 `U` 為零大小時，此方法沒有用途，
    /// 將回傳原始切片而不進行任何分割。
    ///
    /// # 安全性
    ///
    /// 此方法本質上是對回傳的中間切片中的元素進行 `transmute`，
    /// 因此適用於 `transmute::<T, U>` 的所有常見注意事項也適用於此處。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// unsafe {
    ///     let mut bytes: [u8; 7] = [1, 2, 3, 4, 5, 6, 7];
    ///     let (prefix, shorts, suffix) = bytes.align_to_mut::<u16>();
    ///     // less_efficient_algorithm_for_bytes(prefix);
    ///     // more_efficient_algorithm_for_aligned_shorts(shorts);
    ///     // less_efficient_algorithm_for_bytes(suffix);
    /// }
    /// ```
    #[stable(feature = "slice_align_to", since = "1.30.0")]
    #[must_use]
    pub unsafe fn align_to_mut<U>(&mut self) -> (&mut [T], &mut [U], &mut [T]) {
        // Note that most of this function will be constant-evaluated,
        if U::IS_ZST || T::IS_ZST {
            // handle ZSTs specially, which is – don't handle them at all.
            return (self, &mut [], &mut []);
        }

        // First, find at what point do we split between the first and 2nd slice. Easy with
        // ptr.align_offset.
        let ptr = self.as_ptr();
        // SAFETY: Here we are ensuring we will use aligned pointers for U for the
        // rest of the method. This is done by passing a pointer to &[T] with an
        // alignment targeted for U.
        // `crate::ptr::align_offset` is called with a correctly aligned and
        // valid pointer `ptr` (it comes from a reference to `self`) and with
        // a size that is a power of two (since it comes from the alignment for U),
        // satisfying its safety constraints.
        let offset = unsafe { crate::ptr::align_offset(ptr, align_of::<U>()) };
        if offset > self.len() {
            (self, &mut [], &mut [])
        } else {
            let (left, rest) = self.split_at_mut(offset);
            let (us_len, ts_len) = rest.align_to_offsets::<U>();
            let rest_len = rest.len();
            let mut_ptr = rest.as_mut_ptr();
            // Inform Miri that we want to consider the "middle" pointer to be suitably aligned.
            #[cfg(miri)]
            crate::intrinsics::miri_promise_symbolic_alignment(
                mut_ptr.cast() as *const (),
                align_of::<U>(),
            );
            // We can't use `rest` again after this, that would invalidate its alias `mut_ptr`!
            // SAFETY: see comments for `align_to`.
            unsafe {
                (
                    left,
                    from_raw_parts_mut(mut_ptr as *mut U, us_len),
                    from_raw_parts_mut(mut_ptr.add(rest_len - ts_len), ts_len),
                )
            }
        }
    }

    /// 將切片分成前綴、對齊的 SIMD 型別中間部分和後綴。
    ///
    /// 這是 [`slice::align_to`] 的安全包裝，因此繼承了該方法相同的保證。
    ///
    /// # 恐慌
    ///
    /// 若 SIMD 型別的大小與純量的 `LANES` 倍不同，將發生恐慌。
    ///
    /// 在撰寫時，`Simd<T, LANES>` 上的特徵限制防止了這種情況發生，
    /// 因為只支援 2 的冪的通道數。在未來，這些限制可能以某種方式放寬，
    /// 從而使得對於 `LANES == 3` 之類的情況可能從此方法看到恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// use core::simd::prelude::*;
    ///
    /// let short = &[1, 2, 3];
    /// let (prefix, middle, suffix) = short.as_simd::<4>();
    /// assert_eq!(middle, []); // Not enough elements for anything in the middle
    ///
    /// // They might be split in any possible way between prefix and suffix
    /// let it = prefix.iter().chain(suffix).copied();
    /// assert_eq!(it.collect::<Vec<_>>(), vec![1, 2, 3]);
    ///
    /// fn basic_simd_sum(x: &[f32]) -> f32 {
    ///     use std::ops::Add;
    ///     let (prefix, middle, suffix) = x.as_simd();
    ///     let sums = f32x4::from_array([
    ///         prefix.iter().copied().sum(),
    ///         0.0,
    ///         0.0,
    ///         suffix.iter().copied().sum(),
    ///     ]);
    ///     let sums = middle.iter().copied().fold(sums, f32x4::add);
    ///     sums.reduce_sum()
    /// }
    ///
    /// let numbers: Vec<f32> = (1..101).map(|x| x as _).collect();
    /// assert_eq!(basic_simd_sum(&numbers[1..99]), 4949.0);
    /// ```
    #[unstable(feature = "portable_simd", issue = "86656")]
    #[must_use]
    pub fn as_simd<const LANES: usize>(&self) -> (&[T], &[Simd<T, LANES>], &[T])
    where
        Simd<T, LANES>: AsRef<[T; LANES]>,
        T: simd::SimdElement,
        simd::LaneCount<LANES>: simd::SupportedLaneCount,
    {
        // These are expected to always match, as vector types are laid out like
        // arrays per <https://llvm.org/docs/LangRef.html#vector-type>, but we
        // might as well double-check since it'll optimize away anyhow.
        assert_eq!(size_of::<Simd<T, LANES>>(), size_of::<[T; LANES]>());

        // SAFETY: The simd types have the same layout as arrays, just with
        // potentially-higher alignment, so the de-facto transmutes are sound.
        unsafe { self.align_to() }
    }

    /// 將可變切片分成可變前綴、對齊的 SIMD 型別中間部分和可變後綴。
    ///
    /// 這是 [`slice::align_to_mut`] 的安全包裝，因此繼承了該方法相同的保證。
    ///
    /// 這是 [`slice::as_simd`] 的可變版本；範例請參見那裡。
    ///
    /// # 恐慌
    ///
    /// 若 SIMD 型別的大小與純量的 `LANES` 倍不同，將發生恐慌。
    ///
    /// 在撰寫時，`Simd<T, LANES>` 上的特徵限制防止了這種情況發生，
    /// 因為只支援 2 的冪的通道數。在未來，這些限制可能以某種方式放寬，
    /// 從而使得對於 `LANES == 3` 之類的情況可能從此方法看到恐慌。
    #[unstable(feature = "portable_simd", issue = "86656")]
    #[must_use]
    pub fn as_simd_mut<const LANES: usize>(&mut self) -> (&mut [T], &mut [Simd<T, LANES>], &mut [T])
    where
        Simd<T, LANES>: AsMut<[T; LANES]>,
        T: simd::SimdElement,
        simd::LaneCount<LANES>: simd::SupportedLaneCount,
    {
        // These are expected to always match, as vector types are laid out like
        // arrays per <https://llvm.org/docs/LangRef.html#vector-type>, but we
        // might as well double-check since it'll optimize away anyhow.
        assert_eq!(size_of::<Simd<T, LANES>>(), size_of::<[T; LANES]>());

        // SAFETY: The simd types have the same layout as arrays, just with
        // potentially-higher alignment, so the de-facto transmutes are sound.
        unsafe { self.align_to_mut() }
    }

    /// 檢查此切片的元素是否已排序。
    ///
    /// 即對於每個元素 `a` 及其後繼元素 `b`，必須滿足 `a <= b`。若切片恰好產生零個或一個元素，
    /// 則回傳 `true`。
    ///
    /// 請注意，若 `Self::Item` 只有 `PartialOrd` 而非 `Ord`，上述定義意味著若任何兩個連續項目
    /// 不可比較，此函數回傳 `false`。
    ///
    /// # 範例
    ///
    /// ```
    /// let empty: [i32; 0] = [];
    ///
    /// assert!([1, 2, 2, 9].is_sorted());
    /// assert!(![1, 3, 2, 4].is_sorted());
    /// assert!([0].is_sorted());
    /// assert!(empty.is_sorted());
    /// assert!(![0.0, 1.0, f32::NAN].is_sorted());
    /// ```
    #[inline]
    #[stable(feature = "is_sorted", since = "1.82.0")]
    #[must_use]
    pub fn is_sorted(&self) -> bool
    where
        T: PartialOrd,
    {
        // This odd number works the best. 32 + 1 extra due to overlapping chunk boundaries.
        const CHUNK_SIZE: usize = 33;
        if self.len() < CHUNK_SIZE {
            return self.windows(2).all(|w| w[0] <= w[1]);
        }
        let mut i = 0;
        // Check in chunks for autovectorization.
        while i < self.len() - CHUNK_SIZE {
            let chunk = &self[i..i + CHUNK_SIZE];
            if !chunk.windows(2).fold(true, |acc, w| acc & (w[0] <= w[1])) {
                return false;
            }
            // We need to ensure that chunk boundaries are also sorted.
            // Overlap the next chunk with the last element of our last chunk.
            i += CHUNK_SIZE - 1;
        }
        self[i..].windows(2).all(|w| w[0] <= w[1])
    }

    /// 使用給定的比較函數檢查此切片的元素是否已排序。
    ///
    /// 此函數使用給定的 `compare` 函數來確定兩個元素是否被視為排序順序，
    /// 而非使用 `PartialOrd::partial_cmp`。
    ///
    /// # 範例
    ///
    /// ```
    /// assert!([1, 2, 2, 9].is_sorted_by(|a, b| a <= b));
    /// assert!(![1, 2, 2, 9].is_sorted_by(|a, b| a < b));
    ///
    /// assert!([0].is_sorted_by(|a, b| true));
    /// assert!([0].is_sorted_by(|a, b| false));
    ///
    /// let empty: [i32; 0] = [];
    /// assert!(empty.is_sorted_by(|a, b| false));
    /// assert!(empty.is_sorted_by(|a, b| true));
    /// ```
    #[stable(feature = "is_sorted", since = "1.82.0")]
    #[must_use]
    pub fn is_sorted_by<'a, F>(&'a self, mut compare: F) -> bool
    where
        F: FnMut(&'a T, &'a T) -> bool,
    {
        self.array_windows().all(|[a, b]| compare(a, b))
    }

    /// 使用給定的鍵提取函數檢查此切片的元素是否已排序。
    ///
    /// 此函數比較由 `f` 確定的元素鍵，而非直接比較切片的元素。
    /// 除此之外，它等同於 [`is_sorted`][slice::is_sorted]；更多資訊請參見其文件。
    ///
    /// [`is_sorted`]: slice::is_sorted
    ///
    /// # 範例
    ///
    /// ```
    /// assert!(["c", "bb", "aaa"].is_sorted_by_key(|s| s.len()));
    /// assert!(![-2i32, -1, 0, 3].is_sorted_by_key(|n| n.abs()));
    /// ```
    #[inline]
    #[stable(feature = "is_sorted", since = "1.82.0")]
    #[must_use]
    pub fn is_sorted_by_key<'a, F, K>(&'a self, f: F) -> bool
    where
        F: FnMut(&'a T) -> K,
        K: PartialOrd,
    {
        self.iter().is_sorted_by_key(f)
    }

    /// 根據給定謂詞回傳分割點的索引（第二個分割區的第一個元素的索引）。
    ///
    /// 假設切片已根據給定謂詞進行分割。這表示謂詞回傳 true 的所有元素都在切片的開頭，
    /// 謂詞回傳 false 的所有元素都在末尾。
    /// 例如，`[7, 15, 3, 5, 4, 12, 6]` 在謂詞 `x % 2 != 0` 下已分割（所有奇數在開頭，所有偶數在末尾）。
    ///
    /// 若此切片未分割，由於此方法執行一種二元搜尋，回傳的結果是未指定且無意義的。
    ///
    /// 另請參見 [`binary_search`][slice::binary_search]、[`binary_search_by`][slice::binary_search_by] 和 [`binary_search_by_key`][slice::binary_search_by_key]。
    ///
    /// [`binary_search`]: slice::binary_search
    /// [`binary_search_by`]: slice::binary_search_by
    /// [`binary_search_by_key`]: slice::binary_search_by_key
    ///
    /// # 範例
    ///
    /// ```
    /// let v = [1, 2, 3, 3, 5, 6, 7];
    /// let i = v.partition_point(|&x| x < 5);
    ///
    /// assert_eq!(i, 4);
    /// assert!(v[..i].iter().all(|&x| x < 5));
    /// assert!(v[i..].iter().all(|&x| !(x < 5)));
    /// ```
    ///
    /// 若切片的所有元素都匹配謂詞（包括切片為空時），則回傳切片的長度：
    ///
    /// ```
    /// let a = [2, 4, 8];
    /// assert_eq!(a.partition_point(|x| x < &100), a.len());
    /// let a: [i32; 0] = [];
    /// assert_eq!(a.partition_point(|x| x < &100), 0);
    /// ```
    ///
    /// 若想在維持排序順序的情況下將元素插入已排序的向量：
    ///
    /// ```
    /// let mut s = vec![0, 1, 1, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
    /// let num = 42;
    /// let idx = s.partition_point(|&x| x <= num);
    /// s.insert(idx, num);
    /// assert_eq!(s, [0, 1, 1, 1, 1, 2, 3, 5, 8, 13, 21, 34, 42, 55]);
    /// ```
    #[stable(feature = "partition_point", since = "1.52.0")]
    #[must_use]
    pub fn partition_point<P>(&self, mut pred: P) -> usize
    where
        P: FnMut(&T) -> bool,
    {
        self.binary_search_by(|x| if pred(x) { Less } else { Greater }).unwrap_or_else(|i| i)
    }

    /// 移除對應給定範圍的子切片並回傳其參照。
    ///
    /// 若給定範圍越界，回傳 `None` 且不修改切片。
    ///
    /// 請注意，此方法只接受單側範圍（如 `2..` 或 `..6`），但不接受 `2..6`。
    ///
    /// # 範例
    ///
    /// 從切片開頭切割三個元素：
    ///
    /// ```
    /// let mut slice: &[_] = &['a', 'b', 'c', 'd'];
    /// let mut first_three = slice.split_off(..3).unwrap();
    ///
    /// assert_eq!(slice, &['d']);
    /// assert_eq!(first_three, &['a', 'b', 'c']);
    /// ```
    ///
    /// 從第三個元素開始切割切片：
    ///
    /// ```
    /// let mut slice: &[_] = &['a', 'b', 'c', 'd'];
    /// let mut tail = slice.split_off(2..).unwrap();
    ///
    /// assert_eq!(slice, &['a', 'b']);
    /// assert_eq!(tail, &['c', 'd']);
    /// ```
    ///
    /// 當 `range` 越界時得到 `None`：
    ///
    /// ```
    /// let mut slice: &[_] = &['a', 'b', 'c', 'd'];
    ///
    /// assert_eq!(None, slice.split_off(5..));
    /// assert_eq!(None, slice.split_off(..5));
    /// assert_eq!(None, slice.split_off(..=4));
    /// let expected: &[char] = &['a', 'b', 'c', 'd'];
    /// assert_eq!(Some(expected), slice.split_off(..4));
    /// ```
    #[inline]
    #[must_use = "method does not modify the slice if the range is out of bounds"]
    #[stable(feature = "slice_take", since = "1.87.0")]
    pub fn split_off<'a, R: OneSidedRange<usize>>(
        self: &mut &'a Self,
        range: R,
    ) -> Option<&'a Self> {
        let (direction, split_index) = split_point_of(range)?;
        if split_index > self.len() {
            return None;
        }
        let (front, back) = self.split_at(split_index);
        match direction {
            Direction::Front => {
                *self = back;
                Some(front)
            }
            Direction::Back => {
                *self = front;
                Some(back)
            }
        }
    }

    /// 移除對應給定範圍的子切片並回傳其可變參照。
    ///
    /// 若給定範圍越界，回傳 `None` 且不修改切片。
    ///
    /// 請注意，此方法只接受單側範圍（如 `2..` 或 `..6`），但不接受 `2..6`。
    ///
    /// # 範例
    ///
    /// 從切片開頭切割三個元素：
    ///
    /// ```
    /// let mut slice: &mut [_] = &mut ['a', 'b', 'c', 'd'];
    /// let mut first_three = slice.split_off_mut(..3).unwrap();
    ///
    /// assert_eq!(slice, &mut ['d']);
    /// assert_eq!(first_three, &mut ['a', 'b', 'c']);
    /// ```
    ///
    /// 從第三個元素開始切割切片：
    ///
    /// ```
    /// let mut slice: &mut [_] = &mut ['a', 'b', 'c', 'd'];
    /// let mut tail = slice.split_off_mut(2..).unwrap();
    ///
    /// assert_eq!(slice, &mut ['a', 'b']);
    /// assert_eq!(tail, &mut ['c', 'd']);
    /// ```
    ///
    /// 當 `range` 越界時得到 `None`：
    ///
    /// ```
    /// let mut slice: &mut [_] = &mut ['a', 'b', 'c', 'd'];
    ///
    /// assert_eq!(None, slice.split_off_mut(5..));
    /// assert_eq!(None, slice.split_off_mut(..5));
    /// assert_eq!(None, slice.split_off_mut(..=4));
    /// let expected: &mut [_] = &mut ['a', 'b', 'c', 'd'];
    /// assert_eq!(Some(expected), slice.split_off_mut(..4));
    /// ```
    #[inline]
    #[must_use = "method does not modify the slice if the range is out of bounds"]
    #[stable(feature = "slice_take", since = "1.87.0")]
    pub fn split_off_mut<'a, R: OneSidedRange<usize>>(
        self: &mut &'a mut Self,
        range: R,
    ) -> Option<&'a mut Self> {
        let (direction, split_index) = split_point_of(range)?;
        if split_index > self.len() {
            return None;
        }
        let (front, back) = mem::take(self).split_at_mut(split_index);
        match direction {
            Direction::Front => {
                *self = back;
                Some(front)
            }
            Direction::Back => {
                *self = front;
                Some(back)
            }
        }
    }

    /// 移除切片的第一個元素並回傳其參照。
    ///
    /// 若切片為空，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut slice: &[_] = &['a', 'b', 'c'];
    /// let first = slice.split_off_first().unwrap();
    ///
    /// assert_eq!(slice, &['b', 'c']);
    /// assert_eq!(first, &'a');
    /// ```
    #[inline]
    #[stable(feature = "slice_take", since = "1.87.0")]
    #[rustc_const_unstable(feature = "const_split_off_first_last", issue = "138539")]
    pub const fn split_off_first<'a>(self: &mut &'a Self) -> Option<&'a T> {
        // FIXME(const-hack): Use `?` when available in const instead of `let-else`.
        let Some((first, rem)) = self.split_first() else { return None };
        *self = rem;
        Some(first)
    }

    /// 移除切片的第一個元素並回傳其可變參照。
    ///
    /// 若切片為空，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut slice: &mut [_] = &mut ['a', 'b', 'c'];
    /// let first = slice.split_off_first_mut().unwrap();
    /// *first = 'd';
    ///
    /// assert_eq!(slice, &['b', 'c']);
    /// assert_eq!(first, &'d');
    /// ```
    #[inline]
    #[stable(feature = "slice_take", since = "1.87.0")]
    #[rustc_const_unstable(feature = "const_split_off_first_last", issue = "138539")]
    pub const fn split_off_first_mut<'a>(self: &mut &'a mut Self) -> Option<&'a mut T> {
        // FIXME(const-hack): Use `mem::take` and `?` when available in const.
        // Original: `mem::take(self).split_first_mut()?`
        let Some((first, rem)) = mem::replace(self, &mut []).split_first_mut() else { return None };
        *self = rem;
        Some(first)
    }

    /// 移除切片的最後一個元素並回傳其參照。
    ///
    /// 若切片為空，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut slice: &[_] = &['a', 'b', 'c'];
    /// let last = slice.split_off_last().unwrap();
    ///
    /// assert_eq!(slice, &['a', 'b']);
    /// assert_eq!(last, &'c');
    /// ```
    #[inline]
    #[stable(feature = "slice_take", since = "1.87.0")]
    #[rustc_const_unstable(feature = "const_split_off_first_last", issue = "138539")]
    pub const fn split_off_last<'a>(self: &mut &'a Self) -> Option<&'a T> {
        // FIXME(const-hack): Use `?` when available in const instead of `let-else`.
        let Some((last, rem)) = self.split_last() else { return None };
        *self = rem;
        Some(last)
    }

    /// 移除切片的最後一個元素並回傳其可變參照。
    ///
    /// 若切片為空，回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut slice: &mut [_] = &mut ['a', 'b', 'c'];
    /// let last = slice.split_off_last_mut().unwrap();
    /// *last = 'd';
    ///
    /// assert_eq!(slice, &['a', 'b']);
    /// assert_eq!(last, &'d');
    /// ```
    #[inline]
    #[stable(feature = "slice_take", since = "1.87.0")]
    #[rustc_const_unstable(feature = "const_split_off_first_last", issue = "138539")]
    pub const fn split_off_last_mut<'a>(self: &mut &'a mut Self) -> Option<&'a mut T> {
        // FIXME(const-hack): Use `mem::take` and `?` when available in const.
        // Original: `mem::take(self).split_last_mut()?`
        let Some((last, rem)) = mem::replace(self, &mut []).split_last_mut() else { return None };
        *self = rem;
        Some(last)
    }

    /// 回傳同時對多個索引的可變參照，不進行任何檢查。
    ///
    /// 索引可以是 `usize`、[`Range`] 或 [`RangeInclusive`]。請注意，此方法接受陣列，
    /// 因此所有索引必須是相同型別。若傳入 `usize` 陣列，此方法回傳單個元素的可變參照陣列；
    /// 若傳入範圍陣列，則回傳切片的可變參照陣列。
    ///
    /// 安全的替代方案請參見 [`get_disjoint_mut`][slice::get_disjoint_mut]。
    ///
    /// # 安全性
    ///
    /// 以重疊或越界的索引呼叫此方法是*[未定義行為][undefined behavior]*，
    /// 即使結果參照未被使用也是如此。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = &mut [1, 2, 4];
    ///
    /// unsafe {
    ///     let [a, b] = x.get_disjoint_unchecked_mut([0, 2]);
    ///     *a *= 10;
    ///     *b *= 100;
    /// }
    /// assert_eq!(x, &[10, 2, 400]);
    ///
    /// unsafe {
    ///     let [a, b] = x.get_disjoint_unchecked_mut([0..1, 1..3]);
    ///     a[0] = 8;
    ///     b[0] = 88;
    ///     b[1] = 888;
    /// }
    /// assert_eq!(x, &[8, 88, 888]);
    ///
    /// unsafe {
    ///     let [a, b] = x.get_disjoint_unchecked_mut([1..=2, 0..=0]);
    ///     a[0] = 11;
    ///     a[1] = 111;
    ///     b[0] = 1;
    /// }
    /// assert_eq!(x, &[1, 11, 111]);
    /// ```
    ///
    /// [`get_disjoint_mut`]: slice::get_disjoint_mut
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    #[stable(feature = "get_many_mut", since = "1.86.0")]
    #[inline]
    #[track_caller]
    pub unsafe fn get_disjoint_unchecked_mut<I, const N: usize>(
        &mut self,
        indices: [I; N],
    ) -> [&mut I::Output; N]
    where
        I: GetDisjointMutIndex + SliceIndex<Self>,
    {
        // NB: This implementation is written as it is because any variation of
        // `indices.map(|i| self.get_unchecked_mut(i))` would make miri unhappy,
        // or generate worse code otherwise. This is also why we need to go
        // through a raw pointer here.
        let slice: *mut [T] = self;
        let mut arr: MaybeUninit<[&mut I::Output; N]> = MaybeUninit::uninit();
        let arr_ptr = arr.as_mut_ptr();

        // SAFETY: We expect `indices` to contain disjunct values that are
        // in bounds of `self`.
        unsafe {
            for i in 0..N {
                let idx = indices.get_unchecked(i).clone();
                arr_ptr.cast::<&mut I::Output>().add(i).write(&mut *slice.get_unchecked_mut(idx));
            }
            arr.assume_init()
        }
    }

    /// 同時回傳多個索引的可變參照。
    ///
    /// 索引可以是 `usize`、[`Range`] 或 [`RangeInclusive`]。請注意，此方法接受陣列，
    /// 因此所有索引必須是相同型別。若傳入 `usize` 陣列，此方法回傳單個元素的可變參照陣列；
    /// 若傳入範圍陣列，則回傳切片的可變參照陣列。
    ///
    /// 若任何索引越界或存在重疊索引，則回傳錯誤。
    /// 空範圍若位於另一個範圍的開頭或末尾，不視為重疊；但若位於中間，則視為重疊。
    ///
    /// 此方法執行 O(n^2) 檢查以確認沒有重疊索引，因此傳遞許多索引時請小心。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = &mut [1, 2, 3];
    /// if let Ok([a, b]) = v.get_disjoint_mut([0, 2]) {
    ///     *a = 413;
    ///     *b = 612;
    /// }
    /// assert_eq!(v, &[413, 2, 612]);
    ///
    /// if let Ok([a, b]) = v.get_disjoint_mut([0..1, 1..3]) {
    ///     a[0] = 8;
    ///     b[0] = 88;
    ///     b[1] = 888;
    /// }
    /// assert_eq!(v, &[8, 88, 888]);
    ///
    /// if let Ok([a, b]) = v.get_disjoint_mut([1..=2, 0..=0]) {
    ///     a[0] = 11;
    ///     a[1] = 111;
    ///     b[0] = 1;
    /// }
    /// assert_eq!(v, &[1, 11, 111]);
    /// ```
    #[stable(feature = "get_many_mut", since = "1.86.0")]
    #[inline]
    pub fn get_disjoint_mut<I, const N: usize>(
        &mut self,
        indices: [I; N],
    ) -> Result<[&mut I::Output; N], GetDisjointMutError>
    where
        I: GetDisjointMutIndex + SliceIndex<Self>,
    {
        get_disjoint_check_valid(&indices, self.len())?;
        // SAFETY: The `get_disjoint_check_valid()` call checked that all indices
        // are disjunct and in bounds.
        unsafe { Ok(self.get_disjoint_unchecked_mut(indices)) }
    }

    /// 回傳元素參照指向的索引。
    ///
    /// 若 `element` 未指向切片中元素的開頭，回傳 `None`。
    ///
    /// 此方法對於擴展切片迭代器（如 [`slice::split`]）非常有用。
    ///
    /// 請注意，此方法使用指標算術，**不比較元素**。
    /// 若要通過比較查找元素的索引，請使用
    /// [`.iter().position()`](crate::iter::Iterator::position) 代替。
    ///
    /// # 恐慌
    /// 若 `T` 為零大小，則恐慌。
    ///
    /// # 範例
    /// 基本用法：
    /// ```
    /// let nums: &[u32] = &[1, 7, 1, 1];
    /// let num = &nums[2];
    ///
    /// assert_eq!(num, &1);
    /// assert_eq!(nums.element_offset(num), Some(2));
    /// ```
    /// 非對齊元素回傳 `None`：
    /// ```
    /// let arr: &[[u32; 2]] = &[[0, 1], [2, 3]];
    /// let flat_arr: &[u32] = arr.as_flattened();
    ///
    /// let ok_elm: &[u32; 2] = flat_arr[0..2].try_into().unwrap();
    /// let weird_elm: &[u32; 2] = flat_arr[1..3].try_into().unwrap();
    ///
    /// assert_eq!(ok_elm, &[0, 1]);
    /// assert_eq!(weird_elm, &[1, 2]);
    ///
    /// assert_eq!(arr.element_offset(ok_elm), Some(0)); // Points to element 0
    /// assert_eq!(arr.element_offset(weird_elm), None); // Points between element 0 and 1
    /// ```
    #[must_use]
    #[stable(feature = "element_offset", since = "1.94.0")]
    pub fn element_offset(&self, element: &T) -> Option<usize> {
        if T::IS_ZST {
            panic!("elements are zero-sized");
        }

        let self_start = self.as_ptr().addr();
        let elem_start = ptr::from_ref(element).addr();

        let byte_offset = elem_start.wrapping_sub(self_start);

        if !byte_offset.is_multiple_of(size_of::<T>()) {
            return None;
        }

        let offset = byte_offset / size_of::<T>();

        if offset < self.len() { Some(offset) } else { None }
    }

    /// 回傳子切片指向的索引範圍。
    ///
    /// 若 `subslice` 未指向切片內，或若其與切片中的元素未對齊，回傳 `None`。
    ///
    /// 此方法**不比較元素**。相反，此方法查找切片中取得 `subslice` 的位置。
    /// 若要通過比較查找子切片的索引，請使用
    /// [`.windows()`](slice::windows)[`.position()`](crate::iter::Iterator::position) 代替。
    ///
    /// 此方法對於擴展切片迭代器（如 [`slice::split`]）非常有用。
    ///
    /// 請注意，若 `subslice` 的長度為零且指向另一個獨立切片的開頭或末尾，
    /// 可能會回傳誤報（`Some(0..0)` 或 `Some(self.len()..self.len())`）。
    ///
    /// # 恐慌
    /// 若 `T` 為零大小，則恐慌。
    ///
    /// # 範例
    /// 基本用法：
    /// ```
    /// #![feature(substr_range)]
    ///
    /// let nums = &[0, 5, 10, 0, 0, 5];
    ///
    /// let mut iter = nums
    ///     .split(|t| *t == 0)
    ///     .map(|n| nums.subslice_range(n).unwrap());
    ///
    /// assert_eq!(iter.next(), Some(0..0));
    /// assert_eq!(iter.next(), Some(1..3));
    /// assert_eq!(iter.next(), Some(4..4));
    /// assert_eq!(iter.next(), Some(5..6));
    /// ```
    #[must_use]
    #[unstable(feature = "substr_range", issue = "126769")]
    pub fn subslice_range(&self, subslice: &[T]) -> Option<Range<usize>> {
        if T::IS_ZST {
            panic!("elements are zero-sized");
        }

        let self_start = self.as_ptr().addr();
        let subslice_start = subslice.as_ptr().addr();

        let byte_start = subslice_start.wrapping_sub(self_start);

        if !byte_start.is_multiple_of(size_of::<T>()) {
            return None;
        }

        let start = byte_start / size_of::<T>();
        let end = start.wrapping_add(subslice.len());

        if start <= self.len() && end <= self.len() { Some(start..end) } else { None }
    }

    /// 回傳相同的切片 `&[T]`。
    ///
    /// 直接在 `&[T]` 上使用時，此方法是多餘的，但它有助於將其他「容器」型別解參照為切片，
    /// 例如 `Box<[T]>` 或 `Arc<[T]>`。
    #[inline]
    #[unstable(feature = "str_as_str", issue = "130366")]
    pub const fn as_slice(&self) -> &[T] {
        self
    }

    /// 回傳相同的切片 `&mut [T]`。
    ///
    /// 直接在 `&mut [T]` 上使用時，此方法是多餘的，但它有助於將其他「容器」型別解參照為切片，
    /// 例如 `Box<[T]>` 或 `MutexGuard<[T]>`。
    #[inline]
    #[unstable(feature = "str_as_str", issue = "130366")]
    pub const fn as_mut_slice(&mut self) -> &mut [T] {
        self
    }
}

impl<T> [MaybeUninit<T>] {
    /// 將可變未初始化切片轉換為另一種型別的可變未初始化切片，確保型別的對齊方式得到維持。
    ///
    /// 這是 [`slice::align_to_mut`] 的安全包裝，因此繼承了該方法相同的保證。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(align_to_uninit_mut)]
    /// use std::mem::MaybeUninit;
    ///
    /// pub struct BumpAllocator<'scope> {
    ///     memory: &'scope mut [MaybeUninit<u8>],
    /// }
    ///
    /// impl<'scope> BumpAllocator<'scope> {
    ///     pub fn new(memory: &'scope mut [MaybeUninit<u8>]) -> Self {
    ///         Self { memory }
    ///     }
    ///     pub fn try_alloc_uninit<T>(&mut self) -> Option<&'scope mut MaybeUninit<T>> {
    ///         let first_end = self.memory.as_ptr().align_offset(align_of::<T>()) + size_of::<T>();
    ///         let prefix = self.memory.split_off_mut(..first_end)?;
    ///         Some(&mut prefix.align_to_uninit_mut::<T>().1[0])
    ///     }
    ///     pub fn try_alloc_u32(&mut self, value: u32) -> Option<&'scope mut u32> {
    ///         let uninit = self.try_alloc_uninit()?;
    ///         Some(uninit.write(value))
    ///     }
    /// }
    ///
    /// let mut memory = [MaybeUninit::<u8>::uninit(); 10];
    /// let mut allocator = BumpAllocator::new(&mut memory);
    /// let v = allocator.try_alloc_u32(42);
    /// assert_eq!(v, Some(&mut 42));
    /// ```
    #[unstable(feature = "align_to_uninit_mut", issue = "139062")]
    #[inline]
    #[must_use]
    pub fn align_to_uninit_mut<U>(&mut self) -> (&mut Self, &mut [MaybeUninit<U>], &mut Self) {
        // SAFETY: `MaybeUninit` is transparent. Correct size and alignment are guaranteed by
        // `align_to_mut` itself. Therefore the only thing that we have to ensure for a safe
        // `transmute` is that the values are valid for the types involved. But for `MaybeUninit`
        // any values are valid, so this operation is safe.
        unsafe { self.align_to_mut() }
    }
}

impl<T, const N: usize> [[T; N]] {
    /// 接受 `&[[T; N]]`，並將其展平為 `&[T]`。
    ///
    /// 相反的操作請參見 [`as_chunks`][slice::as_chunks] 和 [`as_rchunks`][slice::as_rchunks]。
    ///
    /// [`as_chunks`]: slice::as_chunks
    /// [`as_rchunks`]: slice::as_rchunks
    ///
    /// # 恐慌
    ///
    /// 若結果切片的長度會溢出 `usize`，則恐慌。
    ///
    /// 這只有在展平零大小型別的陣列切片時才可能發生，因此在實踐中往往無關緊要。
    /// 若 `size_of::<T>() > 0`，則永遠不會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!([[1, 2, 3], [4, 5, 6]].as_flattened(), &[1, 2, 3, 4, 5, 6]);
    ///
    /// assert_eq!(
    ///     [[1, 2, 3], [4, 5, 6]].as_flattened(),
    ///     [[1, 2], [3, 4], [5, 6]].as_flattened(),
    /// );
    ///
    /// let slice_of_empty_arrays: &[[i32; 0]] = &[[], [], [], [], []];
    /// assert!(slice_of_empty_arrays.as_flattened().is_empty());
    ///
    /// let empty_slice_of_arrays: &[[u32; 10]] = &[];
    /// assert!(empty_slice_of_arrays.as_flattened().is_empty());
    /// ```
    #[stable(feature = "slice_flatten", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_slice_flatten", since = "1.87.0")]
    pub const fn as_flattened(&self) -> &[T] {
        let len = if T::IS_ZST {
            self.len().checked_mul(N).expect("slice len overflow")
        } else {
            // SAFETY: `self.len() * N` cannot overflow because `self` is
            // already in the address space.
            unsafe { self.len().unchecked_mul(N) }
        };
        // SAFETY: `[T]` is layout-identical to `[T; N]`
        unsafe { from_raw_parts(self.as_ptr().cast(), len) }
    }

    /// 接受 `&mut [[T; N]]`，並將其展平為 `&mut [T]`。
    ///
    /// 相反的操作請參見 [`as_chunks_mut`][slice::as_chunks_mut] 和 [`as_rchunks_mut`][slice::as_rchunks_mut]。
    ///
    /// [`as_chunks_mut`]: slice::as_chunks_mut
    /// [`as_rchunks_mut`]: slice::as_rchunks_mut
    ///
    /// # 恐慌
    ///
    /// 若結果切片的長度會溢出 `usize`，則恐慌。
    ///
    /// 這只有在展平零大小型別的陣列切片時才可能發生，因此在實踐中往往無關緊要。
    /// 若 `size_of::<T>() > 0`，則永遠不會恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// fn add_5_to_all(slice: &mut [i32]) {
    ///     for i in slice {
    ///         *i += 5;
    ///     }
    /// }
    ///
    /// let mut array = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    /// add_5_to_all(array.as_flattened_mut());
    /// assert_eq!(array, [[6, 7, 8], [9, 10, 11], [12, 13, 14]]);
    /// ```
    #[stable(feature = "slice_flatten", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_slice_flatten", since = "1.87.0")]
    pub const fn as_flattened_mut(&mut self) -> &mut [T] {
        let len = if T::IS_ZST {
            self.len().checked_mul(N).expect("slice len overflow")
        } else {
            // SAFETY: `self.len() * N` cannot overflow because `self` is
            // already in the address space.
            unsafe { self.len().unchecked_mul(N) }
        };
        // SAFETY: `[T]` is layout-identical to `[T; N]`
        unsafe { from_raw_parts_mut(self.as_mut_ptr().cast(), len) }
    }
}

impl [f32] {
    /// 排序浮點數切片。
    ///
    /// 此排序是原地的（即不分配記憶體），最壞情況下是 *O*(*n* \* log(*n*))，
    /// 並使用 [`f32::total_cmp`] 定義的順序。
    ///
    /// # 目前實作
    ///
    /// 這使用與 [`sort_unstable_by`](slice::sort_unstable_by) 相同的排序演算法。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(sort_floats)]
    /// let mut v = [2.6, -5e-8, f32::NAN, 8.29, f32::INFINITY, -1.0, 0.0, -f32::INFINITY, -0.0];
    ///
    /// v.sort_floats();
    /// let sorted = [-f32::INFINITY, -1.0, -5e-8, -0.0, 0.0, 2.6, 8.29, f32::INFINITY, f32::NAN];
    /// assert_eq!(&v[..8], &sorted[..8]);
    /// assert!(v[8].is_nan());
    /// ```
    #[unstable(feature = "sort_floats", issue = "93396")]
    #[inline]
    pub fn sort_floats(&mut self) {
        self.sort_unstable_by(f32::total_cmp);
    }
}

impl [f64] {
    /// 排序浮點數切片。
    ///
    /// 此排序是原地的（即不分配記憶體），最壞情況下是 *O*(*n* \* log(*n*))，
    /// 並使用 [`f64::total_cmp`] 定義的順序。
    ///
    /// # 目前實作
    ///
    /// 這使用與 [`sort_unstable_by`](slice::sort_unstable_by) 相同的排序演算法。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(sort_floats)]
    /// let mut v = [2.6, -5e-8, f64::NAN, 8.29, f64::INFINITY, -1.0, 0.0, -f64::INFINITY, -0.0];
    ///
    /// v.sort_floats();
    /// let sorted = [-f64::INFINITY, -1.0, -5e-8, -0.0, 0.0, 2.6, 8.29, f64::INFINITY, f64::NAN];
    /// assert_eq!(&v[..8], &sorted[..8]);
    /// assert!(v[8].is_nan());
    /// ```
    #[unstable(feature = "sort_floats", issue = "93396")]
    #[inline]
    pub fn sort_floats(&mut self) {
        self.sort_unstable_by(f64::total_cmp);
    }
}

/// 將 `src` 複製到 `dest`。
///
/// # 安全性
/// `T` 必須實作 `Copy` 或 `TrivialClone` 之一。
#[track_caller]
const unsafe fn copy_from_slice_impl<T: Clone>(dest: &mut [T], src: &[T]) {
    // The panic code path was put into a cold function to not bloat the
    // call site.
    #[cfg_attr(not(panic = "immediate-abort"), inline(never), cold)]
    #[cfg_attr(panic = "immediate-abort", inline)]
    #[track_caller]
    const fn len_mismatch_fail(dst_len: usize, src_len: usize) -> ! {
        const_panic!(
            "copy_from_slice: source slice length does not match destination slice length",
            "copy_from_slice: source slice length ({src_len}) does not match destination slice length ({dst_len})",
            src_len: usize,
            dst_len: usize,
        )
    }

    if dest.len() != src.len() {
        len_mismatch_fail(dest.len(), src.len());
    }

    // SAFETY: `self` is valid for `self.len()` elements by definition, and `src` was
    // checked to have the same length. The slices cannot overlap because
    // mutable references are exclusive.
    unsafe {
        ptr::copy_nonoverlapping(src.as_ptr(), dest.as_mut_ptr(), dest.len());
    }
}

#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
const trait CloneFromSpec<T> {
    fn spec_clone_from(&mut self, src: &[T])
    where
        T: [const] Destruct;
}

#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
impl<T> const CloneFromSpec<T> for [T]
where
    T: [const] Clone + [const] Destruct,
{
    #[track_caller]
    default fn spec_clone_from(&mut self, src: &[T]) {
        assert!(self.len() == src.len(), "destination and source slices have different lengths");
        // NOTE: We need to explicitly slice them to the same length
        // to make it easier for the optimizer to elide bounds checking.
        // But since it can't be relied on we also have an explicit specialization for T: Copy.
        let len = self.len();
        let src = &src[..len];
        // FIXME(const_hack): make this a `for idx in 0..self.len()` loop.
        let mut idx = 0;
        while idx < self.len() {
            self[idx].clone_from(&src[idx]);
            idx += 1;
        }
    }
}

#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
impl<T> const CloneFromSpec<T> for [T]
where
    T: [const] TrivialClone + [const] Destruct,
{
    #[track_caller]
    fn spec_clone_from(&mut self, src: &[T]) {
        // SAFETY: `T` implements `TrivialClone`.
        unsafe {
            copy_from_slice_impl(self, src);
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_default", issue = "143894")]
impl<T> const Default for &[T] {
    /// 建立一個空切片。
    fn default() -> Self {
        &[]
    }
}

#[stable(feature = "mut_slice_default", since = "1.5.0")]
#[rustc_const_unstable(feature = "const_default", issue = "143894")]
impl<T> const Default for &mut [T] {
    /// 建立一個可變的空切片。
    fn default() -> Self {
        &mut []
    }
}

#[unstable(feature = "slice_pattern", reason = "stopgap trait for slice patterns", issue = "56345")]
/// 切片中的模式 - 目前只由 `strip_prefix` 和 `strip_suffix` 使用。在未來某個時間點，
/// 我們希望將 `core::str::Pattern`（在撰寫時僅限於 `str`）推廣到切片，
/// 屆時此特徵將被替換或廢除。
pub trait SlicePattern {
    /// 正在匹配的切片的元素型別。
    type Item;

    /// 目前，`SlicePattern` 的消費者需要一個切片。
    fn as_slice(&self) -> &[Self::Item];
}

#[stable(feature = "slice_strip", since = "1.51.0")]
impl<T> SlicePattern for [T] {
    type Item = T;

    #[inline]
    fn as_slice(&self) -> &[Self::Item] {
        self
    }
}

#[stable(feature = "slice_strip", since = "1.51.0")]
impl<T, const N: usize> SlicePattern for [T; N] {
    type Item = T;

    #[inline]
    fn as_slice(&self) -> &[Self::Item] {
        self
    }
}

/// 這會將每個索引與彼此以及 `len` 進行比較。
///
/// 這將執行 `binomial(N + 1, 2) = N * (N + 1) / 2 = 0, 1, 3, 6, 10, ..`
/// 次比較操作。
#[inline]
fn get_disjoint_check_valid<I: GetDisjointMutIndex, const N: usize>(
    indices: &[I; N],
    len: usize,
) -> Result<(), GetDisjointMutError> {
    // NB: The optimizer should inline the loops into a sequence
    // of instructions without additional branching.
    for (i, idx) in indices.iter().enumerate() {
        if !idx.is_in_bounds(len) {
            return Err(GetDisjointMutError::IndexOutOfBounds);
        }
        for idx2 in &indices[..i] {
            if idx.is_overlapping(idx2) {
                return Err(GetDisjointMutError::OverlappingIndices);
            }
        }
    }
    Ok(())
}

/// [`get_disjoint_mut`][`slice::get_disjoint_mut`] 回傳的錯誤型別。
///
/// 它表示以下兩種可能的錯誤之一：
/// - 索引越界。
/// - 相同的索引在陣列中出現多次
///   （或提供範圍時，不同但重疊的索引）。
///
/// # 範例
///
/// ```
/// use std::slice::GetDisjointMutError;
///
/// let v = &mut [1, 2, 3];
/// assert_eq!(v.get_disjoint_mut([0, 999]), Err(GetDisjointMutError::IndexOutOfBounds));
/// assert_eq!(v.get_disjoint_mut([1, 1]), Err(GetDisjointMutError::OverlappingIndices));
/// ```
#[stable(feature = "get_many_mut", since = "1.86.0")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GetDisjointMutError {
    /// 提供的索引對切片越界。
    IndexOutOfBounds,
    /// 提供的兩個索引重疊。
    OverlappingIndices,
}

#[stable(feature = "get_many_mut", since = "1.86.0")]
impl fmt::Display for GetDisjointMutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            GetDisjointMutError::IndexOutOfBounds => "an index is out of bounds",
            GetDisjointMutError::OverlappingIndices => "there were overlapping indices",
        };
        fmt::Display::fmt(msg, f)
    }
}

mod private_get_disjoint_mut_index {
    use super::{Range, RangeInclusive, range};

    #[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
    pub trait Sealed {}

    #[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
    impl Sealed for usize {}
    #[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
    impl Sealed for Range<usize> {}
    #[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
    impl Sealed for RangeInclusive<usize> {}
    #[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
    impl Sealed for range::Range<usize> {}
    #[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
    impl Sealed for range::RangeInclusive<usize> {}
}

/// `<[T]>::get_disjoint_mut()` 的輔助特徵。
///
/// # 安全性
///
/// 若 `is_in_bounds()` 回傳 `true` 且 `is_overlapping()` 回傳 `false`，
/// 則用這些索引對切片進行索引必須是安全的。
#[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
pub unsafe trait GetDisjointMutIndex:
    Clone + private_get_disjoint_mut_index::Sealed
{
    /// 若 `self` 在 `len` 個切片元素的範圍內，回傳 `true`。
    #[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
    fn is_in_bounds(&self, len: usize) -> bool;

    /// 若 `self` 與 `other` 重疊，回傳 `true`。
    ///
    /// 請注意，我們不認為零長度範圍在開頭或末尾重疊，
    /// 但認為它們在中間重疊。
    #[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
    fn is_overlapping(&self, other: &Self) -> bool;
}

#[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
// SAFETY: We implement `is_in_bounds()` and `is_overlapping()` correctly.
unsafe impl GetDisjointMutIndex for usize {
    #[inline]
    fn is_in_bounds(&self, len: usize) -> bool {
        *self < len
    }

    #[inline]
    fn is_overlapping(&self, other: &Self) -> bool {
        *self == *other
    }
}

#[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
// SAFETY: We implement `is_in_bounds()` and `is_overlapping()` correctly.
unsafe impl GetDisjointMutIndex for Range<usize> {
    #[inline]
    fn is_in_bounds(&self, len: usize) -> bool {
        (self.start <= self.end) & (self.end <= len)
    }

    #[inline]
    fn is_overlapping(&self, other: &Self) -> bool {
        (self.start < other.end) & (other.start < self.end)
    }
}

#[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
// SAFETY: We implement `is_in_bounds()` and `is_overlapping()` correctly.
unsafe impl GetDisjointMutIndex for RangeInclusive<usize> {
    #[inline]
    fn is_in_bounds(&self, len: usize) -> bool {
        (self.start <= self.end) & (self.end < len)
    }

    #[inline]
    fn is_overlapping(&self, other: &Self) -> bool {
        (self.start <= other.end) & (other.start <= self.end)
    }
}

#[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
// SAFETY: We implement `is_in_bounds()` and `is_overlapping()` correctly.
unsafe impl GetDisjointMutIndex for range::Range<usize> {
    #[inline]
    fn is_in_bounds(&self, len: usize) -> bool {
        Range::from(*self).is_in_bounds(len)
    }

    #[inline]
    fn is_overlapping(&self, other: &Self) -> bool {
        Range::from(*self).is_overlapping(&Range::from(*other))
    }
}

#[unstable(feature = "get_disjoint_mut_helpers", issue = "none")]
// SAFETY: We implement `is_in_bounds()` and `is_overlapping()` correctly.
unsafe impl GetDisjointMutIndex for range::RangeInclusive<usize> {
    #[inline]
    fn is_in_bounds(&self, len: usize) -> bool {
        RangeInclusive::from(*self).is_in_bounds(len)
    }

    #[inline]
    fn is_overlapping(&self, other: &Self) -> bool {
        RangeInclusive::from(*self).is_overlapping(&RangeInclusive::from(*other))
    }
}
