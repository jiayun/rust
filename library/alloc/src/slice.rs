//! 切片基本型別的工具函式。
//!
//! *[另請參閱切片基本型別][slice]。*
//!
//! 此模組中的大多數結構體都是迭代器型別，只能透過特定函式建立。
//! 例如，`slice.iter()` 會產生一個 [`Iter`]。
//!
//! 此處提供了幾個函式，用於從值參考或原始指標建立切片。
#![stable(feature = "rust1", since = "1.0.0")]

use core::borrow::{Borrow, BorrowMut};
#[cfg(not(no_global_oom_handling))]
use core::clone::TrivialClone;
#[cfg(not(no_global_oom_handling))]
use core::cmp::Ordering::{self, Less};
#[cfg(not(no_global_oom_handling))]
use core::mem::MaybeUninit;
#[cfg(not(no_global_oom_handling))]
use core::ptr;
#[stable(feature = "array_windows", since = "1.94.0")]
pub use core::slice::ArrayWindows;
#[stable(feature = "inherent_ascii_escape", since = "1.60.0")]
pub use core::slice::EscapeAscii;
#[stable(feature = "get_many_mut", since = "1.86.0")]
pub use core::slice::GetDisjointMutError;
#[stable(feature = "slice_get_slice", since = "1.28.0")]
pub use core::slice::SliceIndex;
#[cfg(not(no_global_oom_handling))]
use core::slice::sort;
#[stable(feature = "slice_group_by", since = "1.77.0")]
pub use core::slice::{ChunkBy, ChunkByMut};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::slice::{Chunks, Windows};
#[stable(feature = "chunks_exact", since = "1.31.0")]
pub use core::slice::{ChunksExact, ChunksExactMut};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::slice::{ChunksMut, Split, SplitMut};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::slice::{Iter, IterMut};
#[stable(feature = "rchunks", since = "1.31.0")]
pub use core::slice::{RChunks, RChunksExact, RChunksExactMut, RChunksMut};
#[stable(feature = "slice_rsplit", since = "1.27.0")]
pub use core::slice::{RSplit, RSplitMut};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::slice::{RSplitN, RSplitNMut, SplitN, SplitNMut};
#[stable(feature = "split_inclusive", since = "1.51.0")]
pub use core::slice::{SplitInclusive, SplitInclusiveMut};
#[stable(feature = "from_ref", since = "1.28.0")]
pub use core::slice::{from_mut, from_ref};
#[unstable(feature = "slice_from_ptr_range", issue = "89792")]
pub use core::slice::{from_mut_ptr_range, from_ptr_range};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::slice::{from_raw_parts, from_raw_parts_mut};
#[unstable(feature = "slice_range", issue = "76393")]
pub use core::slice::{range, try_range};

////////////////////////////////////////////////////////////////////////////////
// Basic slice extension methods
////////////////////////////////////////////////////////////////////////////////
use crate::alloc::Allocator;
#[cfg(not(no_global_oom_handling))]
use crate::alloc::Global;
#[cfg(not(no_global_oom_handling))]
use crate::borrow::ToOwned;
use crate::boxed::Box;
use crate::vec::Vec;

impl<T> [T] {
    /// 以升冪排序切片，保留相等元素的初始順序。
    ///
    /// 此排序是穩定的（即不會重新排列相等的元素），最壞情況為 *O*(*n* \* log(*n*))。
    ///
    /// 若 `T` 的 [`Ord`] 實作未實作[全序][total order]，此函式可能會
    /// panic；即使函式正常退出，切片中元素的結果順序也是未定義的。
    /// 另請參閱下方關於 panic 的說明。
    ///
    /// 在適用的情況下，不穩定排序通常比穩定排序更快，且不需要配置輔助記憶體，
    /// 因此較為推薦。請參閱 [`sort_unstable`](slice::sort_unstable)。
    /// 例外情況是部分已排序的切片，此時 `slice::sort` 可能更合適。
    ///
    /// 對於只實作 [`PartialOrd`] 的型別（如 [`f32`] 和 [`f64`]）進行排序時需要額外注意。
    /// 例如，`f32::NAN != f32::NAN` 不滿足 [`Ord`] 的自反性要求。
    /// 透過使用替代比較函式（如 [`f32::total_cmp`] 或 [`f64::total_cmp`]）
    /// 搭配 `slice::sort_by`，使用者可以對包含浮點數值的切片進行排序，
    /// 這些函式定義了[全序][total order]。或者，若切片中所有值都保證在某個子集中，
    /// 使得 [`PartialOrd::partial_cmp`] 形成[全序][total order]，
    /// 也可以用 `sort_by(|a, b| a.partial_cmp(b).unwrap())` 來排序。
    ///
    /// # 目前的實作
    ///
    /// 目前的實作基於 Orson Peters 和 Lukas Bergdoll 的 [driftsort]，
    /// 結合了快速排序的快速平均情況和歸併排序的快速最壞情況及部分執行檢測，
    /// 對完全排序和反向排序的輸入達到線性時間。對於含有 k 個相異元素的輸入，
    /// 排序資料的預期時間為 *O*(*n* \* log(*k*))。
    ///
    /// 輔助記憶體的配置行為取決於輸入長度。短切片不需要配置，
    /// 中等大小的切片配置 `self.len()`，超過此長度則上限為 `self.len() / 2`。
    ///
    /// # Panics
    ///
    /// 若 `T` 的 [`Ord`] 實作未實作[全序][total order]，
    /// 或 [`Ord`] 實作本身 panic，則可能 panic。
    ///
    /// 切片上的所有安全函式都保持不變式：即使函式 panic，所有原始元素仍會留在切片中，
    /// 且任何透過內部可變性進行的修改都會在輸入中反映。
    /// 這確保了恢復程式碼（例如在 `Drop` 中或在 `catch_unwind` 之後）
    /// 仍能存取所有原始元素。例如，若切片屬於 `Vec`，
    /// `Vec::drop` 方法將能夠處置所有包含的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [4, -5, 1, -3, 2];
    ///
    /// v.sort();
    /// assert_eq!(v, [-5, -3, 1, 2, 4]);
    /// ```
    ///
    /// [driftsort]: https://github.com/Voultapher/driftsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[cfg(not(no_global_oom_handling))]
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn sort(&mut self)
    where
        T: Ord,
    {
        stable_sort(self, T::lt);
    }

    /// 以升冪和比較函式排序切片，保留相等元素的初始順序。
    ///
    /// 此排序是穩定的（即不會重新排列相等的元素），最壞情況為 *O*(*n* \* log(*n*))。
    ///
    /// 若比較函式 `compare` 未實作[全序][total order]，此函式可能會
    /// panic；即使函式正常退出，切片中元素的結果順序也是未定義的。
    /// 另請參閱下方關於 panic 的說明。
    ///
    /// 例如 `|a, b| (a - b).cmp(a)` 是一個既不具傳遞性、也不具自反性，
    /// 也不具全序性的比較函式，對於 `a = 1, b = 2, c = 3` 有 `a < b < c < a`。
    /// 更多資訊和範例請見 [`Ord`] 文件。
    ///
    /// # 目前的實作
    ///
    /// 目前的實作基於 Orson Peters 和 Lukas Bergdoll 的 [driftsort]，
    /// 結合了快速排序的快速平均情況和歸併排序的快速最壞情況及部分執行檢測，
    /// 對完全排序和反向排序的輸入達到線性時間。對於含有 k 個相異元素的輸入，
    /// 排序資料的預期時間為 *O*(*n* \* log(*k*))。
    ///
    /// 輔助記憶體的配置行為取決於輸入長度。短切片不需要配置，
    /// 中等大小的切片配置 `self.len()`，超過此長度則上限為 `self.len() / 2`。
    ///
    /// # Panics
    ///
    /// 若 `compare` 未實作[全序][total order]，或 `compare` 本身 panic，則可能 panic。
    ///
    /// 切片上的所有安全函式都保持不變式：即使函式 panic，所有原始元素仍會留在切片中，
    /// 且任何透過內部可變性進行的修改都會在輸入中反映。
    /// 這確保了恢復程式碼（例如在 `Drop` 中或在 `catch_unwind` 之後）
    /// 仍能存取所有原始元素。例如，若切片屬於 `Vec`，
    /// `Vec::drop` 方法將能夠處置所有包含的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [4, -5, 1, -3, 2];
    /// v.sort_by(|a, b| a.cmp(b));
    /// assert_eq!(v, [-5, -3, 1, 2, 4]);
    ///
    /// // reverse sorting
    /// v.sort_by(|a, b| b.cmp(a));
    /// assert_eq!(v, [4, 2, 1, -3, -5]);
    /// ```
    ///
    /// [driftsort]: https://github.com/Voultapher/driftsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[cfg(not(no_global_oom_handling))]
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn sort_by<F>(&mut self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        stable_sort(self, |a, b| compare(a, b) == Less);
    }

    /// 以升冪和鍵提取函式排序切片，保留相等元素的初始順序。
    ///
    /// 此排序是穩定的（即不會重新排列相等的元素），最壞情況為
    /// *O*(*m* \* *n* \* log(*n*))，其中鍵函式的複雜度為 *O*(*m*)。
    ///
    /// 若 `K` 的 [`Ord`] 實作未實作[全序][total order]，此函式可能會
    /// panic；即使函式正常退出，切片中元素的結果順序也是未定義的。
    /// 另請參閱下方關於 panic 的說明。
    ///
    /// # 目前的實作
    ///
    /// 目前的實作基於 Orson Peters 和 Lukas Bergdoll 的 [driftsort]，
    /// 結合了快速排序的快速平均情況和歸併排序的快速最壞情況及部分執行檢測，
    /// 對完全排序和反向排序的輸入達到線性時間。對於含有 k 個相異元素的輸入，
    /// 排序資料的預期時間為 *O*(*n* \* log(*k*))。
    ///
    /// 輔助記憶體的配置行為取決於輸入長度。短切片不需要配置，
    /// 中等大小的切片配置 `self.len()`，超過此長度則上限為 `self.len() / 2`。
    ///
    /// # Panics
    ///
    /// 若 `K` 的 [`Ord`] 實作未實作[全序][total order]，或 [`Ord`] 實作
    /// 或鍵函式 `f` panic，則可能 panic。
    ///
    /// 切片上的所有安全函式都保持不變式：即使函式 panic，所有原始元素仍會留在切片中，
    /// 且任何透過內部可變性進行的修改都會在輸入中反映。
    /// 這確保了恢復程式碼（例如在 `Drop` 中或在 `catch_unwind` 之後）
    /// 仍能存取所有原始元素。例如，若切片屬於 `Vec`，
    /// `Vec::drop` 方法將能夠處置所有包含的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [4i32, -5, 1, -3, 2];
    ///
    /// v.sort_by_key(|k| k.abs());
    /// assert_eq!(v, [1, 2, -3, 4, -5]);
    /// ```
    ///
    /// [driftsort]: https://github.com/Voultapher/driftsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[cfg(not(no_global_oom_handling))]
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "slice_sort_by_key", since = "1.7.0")]
    #[inline]
    pub fn sort_by_key<K, F>(&mut self, mut f: F)
    where
        F: FnMut(&T) -> K,
        K: Ord,
    {
        stable_sort(self, |a, b| f(a).lt(&f(b)));
    }

    /// 以升冪和鍵提取函式排序切片，保留相等元素的初始順序。
    ///
    /// 此排序是穩定的（即不會重新排列相等的元素），最壞情況為
    /// *O*(*m* \* *n* + *n* \* log(*n*))，其中鍵函式的複雜度為 *O*(*m*)。
    ///
    /// 排序過程中，每個元素最多呼叫鍵函式一次，
    /// 使用暫時儲存來記住鍵求值的結果。
    /// 鍵函式的呼叫順序是未定義的，未來的標準函式庫版本可能會改變。
    ///
    /// 若 `K` 的 [`Ord`] 實作未實作[全序][total order]，此函式可能會
    /// panic；即使函式正常退出，切片中元素的結果順序也是未定義的。
    /// 另請參閱下方關於 panic 的說明。
    ///
    /// 對於簡單的鍵函式（例如屬性存取或基本運算），
    /// [`sort_by_key`](slice::sort_by_key) 可能更快。
    ///
    /// # 目前的實作
    ///
    /// 目前的實作基於 Lukas Bergdoll 的[指令並行網路排序][ipnsort]，
    /// 結合了隨機快速排序的快速平均情況和堆積排序的快速最壞情況，
    /// 同時對完全排序和反向排序的輸入達到線性時間。
    /// 對於輸入中有 *k* 個相異元素的情況，時間複雜度為 *O*(*k* \* log(*n*))。
    /// 它利用 CPU 中常見的超純量亂序執行能力來高效地執行操作。
    ///
    /// 最壞情況下，演算法在 `Vec<(K, usize)>` 中配置長度等於切片長度的暫時儲存。
    ///
    /// # Panics
    ///
    /// 若 `K` 的 [`Ord`] 實作未實作[全序][total order]，或 [`Ord`] 實作 panic，則可能 panic。
    ///
    /// 切片上的所有安全函式都保持不變式：即使函式 panic，所有原始元素仍會留在切片中，
    /// 且任何透過內部可變性進行的修改都會在輸入中反映。
    /// 這確保了恢復程式碼（例如在 `Drop` 中或在 `catch_unwind` 之後）
    /// 仍能存取所有原始元素。例如，若切片屬於 `Vec`，
    /// `Vec::drop` 方法將能夠處置所有包含的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = [4i32, -5, 1, -3, 2, 10];
    ///
    /// // Strings are sorted by lexicographical order.
    /// v.sort_by_cached_key(|k| k.to_string());
    /// assert_eq!(v, [-3, -5, 1, 10, 2, 4]);
    /// ```
    ///
    /// [ipnsort]: https://github.com/Voultapher/sort-research-rs/tree/main/ipnsort
    /// [total order]: https://en.wikipedia.org/wiki/Total_order
    #[cfg(not(no_global_oom_handling))]
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "slice_sort_by_cached_key", since = "1.34.0")]
    #[inline]
    pub fn sort_by_cached_key<K, F>(&mut self, f: F)
    where
        F: FnMut(&T) -> K,
        K: Ord,
    {
        // Helper macro for indexing our vector by the smallest possible type, to reduce allocation.
        macro_rules! sort_by_key {
            ($t:ty, $slice:ident, $f:ident) => {{
                let mut indices: Vec<_> =
                    $slice.iter().map($f).enumerate().map(|(i, k)| (k, i as $t)).collect();
                // The elements of `indices` are unique, as they are indexed, so any sort will be
                // stable with respect to the original slice. We use `sort_unstable` here because
                // it requires no memory allocation.
                indices.sort_unstable();
                for i in 0..$slice.len() {
                    let mut index = indices[i].1;
                    while (index as usize) < i {
                        index = indices[index as usize].1;
                    }
                    indices[i].1 = index;
                    $slice.swap(i, index as usize);
                }
            }};
        }

        let len = self.len();
        if len < 2 {
            return;
        }

        // Avoids binary-size usage in cases where the alignment doesn't work out to make this
        // beneficial or on 32-bit platforms.
        let is_using_u32_as_idx_type_helpful =
            const { size_of::<(K, u32)>() < size_of::<(K, usize)>() };

        // It's possible to instantiate this for u8 and u16 but, doing so is very wasteful in terms
        // of compile-times and binary-size, the peak saved heap memory for u16 is (u8 + u16) -> 4
        // bytes * u16::MAX vs (u8 + u32) -> 8 bytes * u16::MAX, the saved heap memory is at peak
        // ~262KB.
        if is_using_u32_as_idx_type_helpful && len <= (u32::MAX as usize) {
            return sort_by_key!(u32, self, f);
        }

        sort_by_key!(usize, self, f)
    }

    /// 將 `self` 複製到新的 `Vec` 中。
    ///
    /// # 範例
    ///
    /// ```
    /// let s = [10, 40, 30];
    /// let x = s.to_vec();
    /// // Here, `s` and `x` can be modified independently.
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[rustc_allow_incoherent_impl]
    #[rustc_conversion_suggestion]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.to_vec_in(Global)
    }

    /// 將 `self` 複製到帶有配置器的新 `Vec` 中。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(allocator_api)]
    ///
    /// use std::alloc::System;
    ///
    /// let s = [10, 40, 30];
    /// let x = s.to_vec_in(System);
    /// // Here, `s` and `x` can be modified independently.
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[rustc_allow_incoherent_impl]
    #[inline]
    #[unstable(feature = "allocator_api", issue = "32838")]
    pub fn to_vec_in<A: Allocator>(&self, alloc: A) -> Vec<T, A>
    where
        T: Clone,
    {
        return T::to_vec(self, alloc);

        trait ConvertVec {
            fn to_vec<A: Allocator>(s: &[Self], alloc: A) -> Vec<Self, A>
            where
                Self: Sized;
        }

        impl<T: Clone> ConvertVec for T {
            #[inline]
            default fn to_vec<A: Allocator>(s: &[Self], alloc: A) -> Vec<Self, A> {
                struct DropGuard<'a, T, A: Allocator> {
                    vec: &'a mut Vec<T, A>,
                    num_init: usize,
                }
                impl<'a, T, A: Allocator> Drop for DropGuard<'a, T, A> {
                    #[inline]
                    fn drop(&mut self) {
                        // SAFETY:
                        // items were marked initialized in the loop below
                        unsafe {
                            self.vec.set_len(self.num_init);
                        }
                    }
                }
                let mut vec = Vec::with_capacity_in(s.len(), alloc);
                let mut guard = DropGuard { vec: &mut vec, num_init: 0 };
                let slots = guard.vec.spare_capacity_mut();
                // .take(slots.len()) is necessary for LLVM to remove bounds checks
                // and has better codegen than zip.
                for (i, b) in s.iter().enumerate().take(slots.len()) {
                    guard.num_init = i;
                    slots[i].write(b.clone());
                }
                core::mem::forget(guard);
                // SAFETY:
                // the vec was allocated and initialized above to at least this length.
                unsafe {
                    vec.set_len(s.len());
                }
                vec
            }
        }

        impl<T: TrivialClone> ConvertVec for T {
            #[inline]
            fn to_vec<A: Allocator>(s: &[Self], alloc: A) -> Vec<Self, A> {
                let mut v = Vec::with_capacity_in(s.len(), alloc);
                // SAFETY:
                // allocated above with the capacity of `s`, and initialize to `s.len()` in
                // ptr::copy_to_non_overlapping below.
                unsafe {
                    s.as_ptr().copy_to_nonoverlapping(v.as_mut_ptr(), s.len());
                    v.set_len(s.len());
                }
                v
            }
        }
    }

    /// 將 `self` 轉換為向量，不複製也不配置記憶體。
    ///
    /// 回傳的向量可透過 `Vec<T>` 的 `into_boxed_slice` 方法轉換回 box。
    ///
    /// # 範例
    ///
    /// ```
    /// let s: Box<[i32]> = Box::new([10, 40, 30]);
    /// let x = s.into_vec();
    /// // `s` cannot be used anymore because it has been converted into `x`.
    ///
    /// assert_eq!(x, vec![10, 40, 30]);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    #[rustc_diagnostic_item = "slice_into_vec"]
    pub fn into_vec<A: Allocator>(self: Box<Self, A>) -> Vec<T, A> {
        unsafe {
            let len = self.len();
            let (b, alloc) = Box::into_raw_with_allocator(self);
            Vec::from_raw_parts_in(b as *mut T, len, len, alloc)
        }
    }

    /// 透過將切片複製 `n` 次來建立向量。
    ///
    /// # Panics
    ///
    /// 若容量溢位，此函式將 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!([1, 2].repeat(3), vec![1, 2, 1, 2, 1, 2]);
    /// ```
    ///
    /// 溢位時 panic：
    ///
    /// ```should_panic
    /// // this will panic at runtime
    /// b"0123456789abcdef".repeat(usize::MAX);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "repeat_generic_slice", since = "1.40.0")]
    pub fn repeat(&self, n: usize) -> Vec<T>
    where
        T: Copy,
    {
        if n == 0 {
            return Vec::new();
        }

        // If `n` is larger than zero, it can be split as
        // `n = 2^expn + rem (2^expn > rem, expn >= 0, rem >= 0)`.
        // `2^expn` is the number represented by the leftmost '1' bit of `n`,
        // and `rem` is the remaining part of `n`.

        // Using `Vec` to access `set_len()`.
        let capacity = self.len().checked_mul(n).expect("capacity overflow");
        let mut buf = Vec::with_capacity(capacity);

        // `2^expn` repetition is done by doubling `buf` `expn`-times.
        buf.extend(self);
        {
            let mut m = n >> 1;
            // If `m > 0`, there are remaining bits up to the leftmost '1'.
            while m > 0 {
                // `buf.extend(buf)`:
                unsafe {
                    ptr::copy_nonoverlapping::<T>(
                        buf.as_ptr(),
                        (buf.as_mut_ptr()).add(buf.len()),
                        buf.len(),
                    );
                    // `buf` has capacity of `self.len() * n`.
                    let buf_len = buf.len();
                    buf.set_len(buf_len * 2);
                }

                m >>= 1;
            }
        }

        // `rem` (`= n - 2^expn`) repetition is done by copying
        // first `rem` repetitions from `buf` itself.
        let rem_len = capacity - buf.len(); // `self.len() * rem`
        if rem_len > 0 {
            // `buf.extend(buf[0 .. rem_len])`:
            unsafe {
                // This is non-overlapping since `2^expn > rem`.
                ptr::copy_nonoverlapping::<T>(
                    buf.as_ptr(),
                    (buf.as_mut_ptr()).add(buf.len()),
                    rem_len,
                );
                // `buf.len() + rem_len` equals to `buf.capacity()` (`= self.len() * n`).
                buf.set_len(capacity);
            }
        }
        buf
    }

    /// 將 `T` 的切片展開為單一值 `Self::Output`。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(["hello", "world"].concat(), "helloworld");
    /// assert_eq!([[1, 2], [3, 4]].concat(), [1, 2, 3, 4]);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn concat<Item: ?Sized>(&self) -> <Self as Concat<Item>>::Output
    where
        Self: Concat<Item>,
    {
        Concat::concat(self)
    }

    /// 將 `T` 的切片展開為單一值 `Self::Output`，在各元素之間插入給定的分隔符。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(["hello", "world"].join(" "), "hello world");
    /// assert_eq!([[1, 2], [3, 4]].join(&0), [1, 2, 0, 3, 4]);
    /// assert_eq!([[1, 2], [3, 4]].join(&[0, 0][..]), [1, 2, 0, 0, 3, 4]);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "rename_connect_to_join", since = "1.3.0")]
    pub fn join<Separator>(&self, sep: Separator) -> <Self as Join<Separator>>::Output
    where
        Self: Join<Separator>,
    {
        Join::join(self, sep)
    }

    /// 將 `T` 的切片展開為單一值 `Self::Output`，在各元素之間插入給定的分隔符。
    ///
    /// # 範例
    ///
    /// ```
    /// # #![allow(deprecated)]
    /// assert_eq!(["hello", "world"].connect(" "), "hello world");
    /// assert_eq!([[1, 2], [3, 4]].connect(&0), [1, 2, 0, 3, 4]);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[deprecated(since = "1.3.0", note = "renamed to join", suggestion = "join")]
    pub fn connect<Separator>(&self, sep: Separator) -> <Self as Join<Separator>>::Output
    where
        Self: Join<Separator>,
    {
        Join::join(self, sep)
    }
}

impl [u8] {
    /// 回傳一個向量，其中包含此切片的副本，
    /// 每個位元組都映射到其對應的 ASCII 大寫字母。
    ///
    /// ASCII 字母 'a' 到 'z' 映射為 'A' 到 'Z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要就地轉換為大寫，請使用 [`make_ascii_uppercase`]。
    ///
    /// [`make_ascii_uppercase`]: slice::make_ascii_uppercase
    #[cfg(not(no_global_oom_handling))]
    #[rustc_allow_incoherent_impl]
    #[must_use = "this returns the uppercase bytes as a new Vec, \
                  without modifying the original"]
    #[stable(feature = "ascii_methods_on_intrinsics", since = "1.23.0")]
    #[inline]
    pub fn to_ascii_uppercase(&self) -> Vec<u8> {
        let mut me = self.to_vec();
        me.make_ascii_uppercase();
        me
    }

    /// 回傳一個向量，其中包含此切片的副本，
    /// 每個位元組都映射到其對應的 ASCII 小寫字母。
    ///
    /// ASCII 字母 'A' 到 'Z' 映射為 'a' 到 'z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要就地轉換為小寫，請使用 [`make_ascii_lowercase`]。
    ///
    /// [`make_ascii_lowercase`]: slice::make_ascii_lowercase
    #[cfg(not(no_global_oom_handling))]
    #[rustc_allow_incoherent_impl]
    #[must_use = "this returns the lowercase bytes as a new Vec, \
                  without modifying the original"]
    #[stable(feature = "ascii_methods_on_intrinsics", since = "1.23.0")]
    #[inline]
    pub fn to_ascii_lowercase(&self) -> Vec<u8> {
        let mut me = self.to_vec();
        me.make_ascii_lowercase();
        me
    }
}

////////////////////////////////////////////////////////////////////////////////
// Extension traits for slices over specific kinds of data
////////////////////////////////////////////////////////////////////////////////

/// [`[T]::concat`](slice::concat) 的輔助特徵。
///
/// 注意：`Item` 型別參數在此特徵中並未使用，
/// 但它允許 impl 更加泛型化。
/// 若沒有它，我們會得到以下錯誤：
///
/// ```error
/// error[E0207]: the type parameter `T` is not constrained by the impl trait, self type, or predica
///    --> library/alloc/src/slice.rs:608:6
///     |
/// 608 | impl<T: Clone, V: Borrow<[T]>> Concat for [V] {
///     |      ^ unconstrained type parameter
/// ```
///
/// 這是因為可能存在具有多個 `Borrow<[_]>` impl 的 `V` 型別，
/// 使得多個 `T` 型別都適用：
///
/// ```
/// # #[allow(dead_code)]
/// pub struct Foo(Vec<u32>, Vec<String>);
///
/// impl std::borrow::Borrow<[u32]> for Foo {
///     fn borrow(&self) -> &[u32] { &self.0 }
/// }
///
/// impl std::borrow::Borrow<[String]> for Foo {
///     fn borrow(&self) -> &[String] { &self.1 }
/// }
/// ```
#[unstable(feature = "slice_concat_trait", issue = "27747")]
pub trait Concat<Item: ?Sized> {
    #[unstable(feature = "slice_concat_trait", issue = "27747")]
    /// 串接後的結果型別
    type Output;

    /// [`[T]::concat`](slice::concat) 的實作
    #[unstable(feature = "slice_concat_trait", issue = "27747")]
    fn concat(slice: &Self) -> Self::Output;
}

/// [`[T]::join`](slice::join) 的輔助特徵
#[unstable(feature = "slice_concat_trait", issue = "27747")]
pub trait Join<Separator> {
    #[unstable(feature = "slice_concat_trait", issue = "27747")]
    /// 串接後的結果型別
    type Output;

    /// [`[T]::join`](slice::join) 的實作
    #[unstable(feature = "slice_concat_trait", issue = "27747")]
    fn join(slice: &Self, sep: Separator) -> Self::Output;
}

#[cfg(not(no_global_oom_handling))]
#[unstable(feature = "slice_concat_ext", issue = "27747")]
impl<T: Clone, V: Borrow<[T]>> Concat<T> for [V] {
    type Output = Vec<T>;

    fn concat(slice: &Self) -> Vec<T> {
        let size = slice.iter().map(|slice| slice.borrow().len()).sum();
        let mut result = Vec::with_capacity(size);
        for v in slice {
            result.extend_from_slice(v.borrow())
        }
        result
    }
}

#[cfg(not(no_global_oom_handling))]
#[unstable(feature = "slice_concat_ext", issue = "27747")]
impl<T: Clone, V: Borrow<[T]>> Join<&T> for [V] {
    type Output = Vec<T>;

    fn join(slice: &Self, sep: &T) -> Vec<T> {
        let mut iter = slice.iter();
        let first = match iter.next() {
            Some(first) => first,
            None => return vec![],
        };
        let size = slice.iter().map(|v| v.borrow().len()).sum::<usize>() + slice.len() - 1;
        let mut result = Vec::with_capacity(size);
        result.extend_from_slice(first.borrow());

        for v in iter {
            result.push(sep.clone());
            result.extend_from_slice(v.borrow())
        }
        result
    }
}

#[cfg(not(no_global_oom_handling))]
#[unstable(feature = "slice_concat_ext", issue = "27747")]
impl<T: Clone, V: Borrow<[T]>> Join<&[T]> for [V] {
    type Output = Vec<T>;

    fn join(slice: &Self, sep: &[T]) -> Vec<T> {
        let mut iter = slice.iter();
        let first = match iter.next() {
            Some(first) => first,
            None => return vec![],
        };
        let size =
            slice.iter().map(|v| v.borrow().len()).sum::<usize>() + sep.len() * (slice.len() - 1);
        let mut result = Vec::with_capacity(size);
        result.extend_from_slice(first.borrow());

        for v in iter {
            result.extend_from_slice(sep);
            result.extend_from_slice(v.borrow())
        }
        result
    }
}

////////////////////////////////////////////////////////////////////////////////
// Standard trait implementations for slices
////////////////////////////////////////////////////////////////////////////////

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A: Allocator> Borrow<[T]> for Vec<T, A> {
    fn borrow(&self) -> &[T] {
        &self[..]
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A: Allocator> BorrowMut<[T]> for Vec<T, A> {
    fn borrow_mut(&mut self) -> &mut [T] {
        &mut self[..]
    }
}

// Specializable trait for implementing ToOwned::clone_into. This is
// public in the crate and has the Allocator parameter so that
// vec::clone_from use it too.
#[cfg(not(no_global_oom_handling))]
pub(crate) trait SpecCloneIntoVec<T, A: Allocator> {
    fn clone_into(&self, target: &mut Vec<T, A>);
}

#[cfg(not(no_global_oom_handling))]
impl<T: Clone, A: Allocator> SpecCloneIntoVec<T, A> for [T] {
    default fn clone_into(&self, target: &mut Vec<T, A>) {
        // drop anything in target that will not be overwritten
        target.truncate(self.len());

        // target.len <= self.len due to the truncate above, so the
        // slices here are always in-bounds.
        let (init, tail) = self.split_at(target.len());

        // reuse the contained values' allocations/resources.
        target.clone_from_slice(init);
        target.extend_from_slice(tail);
    }
}

#[cfg(not(no_global_oom_handling))]
impl<T: TrivialClone, A: Allocator> SpecCloneIntoVec<T, A> for [T] {
    fn clone_into(&self, target: &mut Vec<T, A>) {
        target.clear();
        target.extend_from_slice(self);
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: Clone> ToOwned for [T] {
    type Owned = Vec<T>;

    fn to_owned(&self) -> Vec<T> {
        self.to_vec()
    }

    fn clone_into(&self, target: &mut Vec<T>) {
        SpecCloneIntoVec::clone_into(self, target);
    }
}

////////////////////////////////////////////////////////////////////////////////
// Sorting
////////////////////////////////////////////////////////////////////////////////

#[inline]
#[cfg(not(no_global_oom_handling))]
fn stable_sort<T, F>(v: &mut [T], mut is_less: F)
where
    F: FnMut(&T, &T) -> bool,
{
    sort::stable::sort::<T, F, Vec<T>>(v, &mut is_less);
}

#[cfg(not(no_global_oom_handling))]
#[unstable(issue = "none", feature = "std_internals")]
impl<T> sort::stable::BufGuard<T> for Vec<T> {
    fn with_capacity(capacity: usize) -> Self {
        Vec::with_capacity(capacity)
    }

    fn as_uninit_slice_mut(&mut self) -> &mut [MaybeUninit<T>] {
        self.spare_capacity_mut()
    }
}
