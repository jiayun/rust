use super::super::{
    ArrayChunks, ByRefSized, Chain, Cloned, Copied, Cycle, Enumerate, Filter, FilterMap, FlatMap,
    Flatten, Fuse, Inspect, Intersperse, IntersperseWith, Map, MapWhile, MapWindows, Peekable,
    Product, Rev, Scan, Skip, SkipWhile, StepBy, Sum, Take, TakeWhile, TrustedRandomAccessNoCoerce,
    Zip, try_process,
};
use super::TrustedLen;
use crate::array;
use crate::cmp::{self, Ordering};
use crate::num::NonZero;
use crate::ops::{ChangeOutputType, ControlFlow, FromResidual, Residual, Try};

fn _assert_is_dyn_compatible(_: &dyn Iterator<Item = ()>) {}

/// 用於處理迭代器的特徵。
///
/// 這是主要的迭代器特徵。關於迭代器概念的更多資訊，請參閱[模組層級文件][module-level documentation]。
/// 特別是，您可能想了解如何[實作 `Iterator`][impl]。
///
/// [module-level documentation]: crate::iter
/// [impl]: crate::iter#implementing-iterator
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_on_unimplemented(
    on(
        Self = "core::ops::range::RangeTo<Idx>",
        note = "you might have meant to use a bounded `Range`"
    ),
    on(
        Self = "core::ops::range::RangeToInclusive<Idx>",
        note = "you might have meant to use a bounded `RangeInclusive`"
    ),
    label = "`{Self}` is not an iterator",
    message = "`{Self}` is not an iterator"
)]
#[doc(notable_trait)]
#[lang = "iterator"]
#[rustc_diagnostic_item = "Iterator"]
#[must_use = "iterators are lazy and do nothing unless consumed"]
pub trait Iterator {
    /// 被迭代的元素型別。
    #[rustc_diagnostic_item = "IteratorItem"]
    #[stable(feature = "rust1", since = "1.0.0")]
    type Item;

    /// 推進迭代器並回傳下一個值。
    ///
    /// 當迭代完成時回傳 [`None`]。個別迭代器實作可以選擇恢復迭代，
    /// 因此再次呼叫 `next()` 在某些時候可能會也可能不會再次開始回傳 [`Some(Item)`]。
    ///
    /// [`Some(Item)`]: Some
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter();
    ///
    /// // A call to next() returns the next value...
    /// assert_eq!(Some(1), iter.next());
    /// assert_eq!(Some(2), iter.next());
    /// assert_eq!(Some(3), iter.next());
    ///
    /// // ... and then None once it's over.
    /// assert_eq!(None, iter.next());
    ///
    /// // More calls may or may not return `None`. Here, they always will.
    /// assert_eq!(None, iter.next());
    /// assert_eq!(None, iter.next());
    /// ```
    #[lang = "next"]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn next(&mut self) -> Option<Self::Item>;

    /// 推進迭代器並回傳包含下一個 `N` 個值的陣列。
    ///
    /// 如果沒有足夠的元素來填充陣列，則回傳 `Err`，其中包含剩餘元素的迭代器。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// #![feature(iter_next_chunk)]
    ///
    /// let mut iter = "lorem".chars();
    ///
    /// assert_eq!(iter.next_chunk().unwrap(), ['l', 'o']);              // N is inferred as 2
    /// assert_eq!(iter.next_chunk().unwrap(), ['r', 'e', 'm']);         // N is inferred as 3
    /// assert_eq!(iter.next_chunk::<4>().unwrap_err().as_slice(), &[]); // N is explicitly 4
    /// ```
    ///
    /// 分割字串並取得前三個項目。
    ///
    /// ```
    /// #![feature(iter_next_chunk)]
    ///
    /// let quote = "not all those who wander are lost";
    /// let [first, second, third] = quote.split_whitespace().next_chunk().unwrap();
    /// assert_eq!(first, "not");
    /// assert_eq!(second, "all");
    /// assert_eq!(third, "those");
    /// ```
    #[inline]
    #[unstable(feature = "iter_next_chunk", issue = "98326")]
    fn next_chunk<const N: usize>(
        &mut self,
    ) -> Result<[Self::Item; N], array::IntoIter<Self::Item, N>>
    where
        Self: Sized,
    {
        array::iter_next_chunk(self)
    }

    /// 回傳迭代器剩餘長度的邊界。
    ///
    /// 具體來說，`size_hint()` 回傳一個元組，其中第一個元素是下界，第二個元素是上界。
    ///
    /// 回傳元組的第二個部分是 <code>[Option]<[usize]></code>。
    /// 這裡的 [`None`] 表示要麼沒有已知的上界，要麼上界大於 [`usize`]。
    ///
    /// # 實作說明
    ///
    /// 不強制要求迭代器實作產生所宣告數量的元素。有缺陷的迭代器可能產生少於下界或多於上界的元素。
    ///
    /// `size_hint()` 主要用於最佳化，例如為迭代器的元素預留空間，但不得依賴它來省略 unsafe 程式碼中的邊界檢查。
    /// `size_hint()` 的不正確實作不應導致記憶體安全違規。
    ///
    /// 話雖如此，實作應該提供正確的估計，否則就違反了特徵的協議。
    ///
    /// 預設實作回傳 <code>(0, [None])</code>，這對任何迭代器都是正確的。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// let mut iter = a.iter();
    ///
    /// assert_eq!((3, Some(3)), iter.size_hint());
    /// let _ = iter.next();
    /// assert_eq!((2, Some(2)), iter.size_hint());
    /// ```
    ///
    /// 更複雜的範例：
    ///
    /// ```
    /// // The even numbers in the range of zero to nine.
    /// let iter = (0..10).filter(|x| x % 2 == 0);
    ///
    /// // We might iterate from zero to ten times. Knowing that it's five
    /// // exactly wouldn't be possible without executing filter().
    /// assert_eq!((0, Some(10)), iter.size_hint());
    ///
    /// // Let's add five more numbers with chain()
    /// let iter = (0..10).filter(|x| x % 2 == 0).chain(15..20);
    ///
    /// // now both bounds are increased by five
    /// assert_eq!((5, Some(15)), iter.size_hint());
    /// ```
    ///
    /// 為上界回傳 `None`：
    ///
    /// ```
    /// // an infinite iterator has no upper bound
    /// // and the maximum possible lower bound
    /// let iter = 0..;
    ///
    /// assert_eq!((usize::MAX, None), iter.size_hint());
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, None)
    }

    /// 消費迭代器，計算迭代次數並回傳。
    ///
    /// 此方法將重複呼叫 [`next`]，直到遇到 [`None`]，回傳看到 [`Some`] 的次數。
    /// 注意，即使迭代器沒有任何元素，[`next`] 也必須至少被呼叫一次。
    ///
    /// [`next`]: Iterator::next
    ///
    /// # 溢位行為
    ///
    /// 此方法不防止溢位，因此計算包含超過 [`usize::MAX`] 個元素的迭代器的元素
    /// 要麼產生錯誤的結果，要麼發生 panic。如果啟用了溢位檢查，保證會 panic。
    ///
    /// # Panics
    ///
    /// 如果迭代器有超過 [`usize::MAX`] 個元素，此函式可能會 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// assert_eq!(a.iter().count(), 3);
    ///
    /// let a = [1, 2, 3, 4, 5];
    /// assert_eq!(a.iter().count(), 5);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn count(self) -> usize
    where
        Self: Sized,
    {
        self.fold(
            0,
            #[rustc_inherit_overflow_checks]
            |count, _| count + 1,
        )
    }

    /// 消費迭代器，回傳最後一個元素。
    ///
    /// 此方法將對迭代器求值直到其回傳 [`None`]。在此過程中，它會持續追蹤當前元素。
    /// 在回傳 [`None`] 之後，`last()` 將回傳它看到的最後一個元素。
    ///
    /// # Panics
    ///
    /// 如果迭代器是無限的，此函式可能會 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// assert_eq!(a.into_iter().last(), Some(3));
    ///
    /// let a = [1, 2, 3, 4, 5];
    /// assert_eq!(a.into_iter().last(), Some(5));
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn last(self) -> Option<Self::Item>
    where
        Self: Sized,
    {
        #[inline]
        fn some<T>(_: Option<T>, x: T) -> Option<T> {
            Some(x)
        }

        self.fold(None, some)
    }

    /// 將迭代器前進 `n` 個元素。
    ///
    /// 此方法將透過最多呼叫 [`next`] `n` 次來急切地跳過 `n` 個元素，直到遇到 [`None`]。
    ///
    /// 如果迭代器成功前進了 `n` 個元素，`advance_by(n)` 將回傳 `Ok(())`；
    /// 如果遇到 [`None`]，則回傳 `Err(NonZero<usize>)`，值為 `k`，其中 `k` 是由於迭代器耗盡而無法前進的剩餘步數。
    /// 如果 `self` 為空且 `n` 非零，則回傳 `Err(n)`。否則，`k` 始終小於 `n`。
    ///
    /// 呼叫 `advance_by(0)` 可以執行有意義的工作，例如 [`Flatten`][Flatten]
    /// 可以推進其外部迭代器直到找到一個非空的內部迭代器，這通常可以讓它回傳比初始狀態更精確的 `size_hint()`。
    ///
    /// [`Flatten`]: crate::iter::Flatten
    /// [`next`]: Iterator::next
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(iter_advance_by)]
    ///
    /// use std::num::NonZero;
    ///
    /// let a = [1, 2, 3, 4];
    /// let mut iter = a.into_iter();
    ///
    /// assert_eq!(iter.advance_by(2), Ok(()));
    /// assert_eq!(iter.next(), Some(3));
    /// assert_eq!(iter.advance_by(0), Ok(()));
    /// assert_eq!(iter.advance_by(100), Err(NonZero::new(99).unwrap())); // only `4` was skipped
    /// ```
    #[inline]
    #[unstable(feature = "iter_advance_by", issue = "77404")]
    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        /// 透過 `try_fold` 為 `Sized` 迭代器特化 `advance_by` 的輔助特徵。
        trait SpecAdvanceBy {
            fn spec_advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>>;
        }

        impl<I: Iterator + ?Sized> SpecAdvanceBy for I {
            default fn spec_advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
                for i in 0..n {
                    if self.next().is_none() {
                        // SAFETY: `i` is always less than `n`.
                        return Err(unsafe { NonZero::new_unchecked(n - i) });
                    }
                }
                Ok(())
            }
        }

        impl<I: Iterator> SpecAdvanceBy for I {
            fn spec_advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
                let Some(n) = NonZero::new(n) else {
                    return Ok(());
                };

                let res = self.try_fold(n, |n, _| NonZero::new(n.get() - 1));

                match res {
                    None => Ok(()),
                    Some(n) => Err(n),
                }
            }
        }

        self.spec_advance_by(n)
    }

    /// 回傳迭代器的第 `n` 個元素。
    ///
    /// 與大多數索引操作一樣，計數從零開始，因此 `nth(0)` 回傳第一個值，`nth(1)` 回傳第二個，依此類推。
    ///
    /// 注意，所有前面的元素以及回傳的元素都會從迭代器中被消費。這意味著前面的元素將被丟棄，
    /// 並且在同一個迭代器上多次呼叫 `nth(0)` 將回傳不同的元素。
    ///
    /// 如果 `n` 大於或等於迭代器的長度，`nth()` 將回傳 [`None`]。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// assert_eq!(a.into_iter().nth(1), Some(2));
    /// ```
    ///
    /// 多次呼叫 `nth()` 不會重置迭代器：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter();
    ///
    /// assert_eq!(iter.nth(1), Some(2));
    /// assert_eq!(iter.nth(1), None);
    /// ```
    ///
    /// 若少於 `n + 1` 個元素則回傳 `None`：
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// assert_eq!(a.into_iter().nth(10), None);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.advance_by(n).ok()?;
        self.next()
    }

    /// 建立一個從相同位置開始，但每次迭代以給定步長前進的迭代器。
    ///
    /// 注意 1：無論給定的步長如何，迭代器的第一個元素始終會被回傳。
    ///
    /// 注意 2：被忽略的元素被拉取的時機並不固定。`StepBy` 行為類似序列
    /// `self.next()`、`self.nth(step-1)`、`self.nth(step-1)`、…，
    /// 但也可以自由地行為像序列 `advance_n_and_return_first(&mut self, step)`、
    /// `advance_n_and_return_first(&mut self, step)`、…
    /// 出於效能原因，某些迭代器使用哪種方式可能會改變。
    /// 第二種方式將更早地推進迭代器，並可能消費更多項目。
    ///
    /// `advance_n_and_return_first` 等價於：
    /// ```
    /// fn advance_n_and_return_first<I>(iter: &mut I, n: usize) -> Option<I::Item>
    /// where
    ///     I: Iterator,
    /// {
    ///     let next = iter.next();
    ///     if n > 1 {
    ///         iter.nth(n - 2);
    ///     }
    ///     next
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// 如果給定的步長為 `0`，此方法將 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [0, 1, 2, 3, 4, 5];
    /// let mut iter = a.into_iter().step_by(2);
    ///
    /// assert_eq!(iter.next(), Some(0));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), Some(4));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[stable(feature = "iterator_step_by", since = "1.28.0")]
    fn step_by(self, step: usize) -> StepBy<Self>
    where
        Self: Sized,
    {
        StepBy::new(self, step)
    }

    /// 接受兩個迭代器並依序在兩者上建立一個新的迭代器。
    ///
    /// `chain()` 將回傳一個新的迭代器，它首先迭代第一個迭代器的值，然後迭代第二個迭代器的值。
    ///
    /// 換句話說，它將兩個迭代器連結在一起，形成一條鏈。🔗
    ///
    /// [`once`] 通常用於將單一值適配為其他類型迭代的鏈。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let s1 = "abc".chars();
    /// let s2 = "def".chars();
    ///
    /// let mut iter = s1.chain(s2);
    ///
    /// assert_eq!(iter.next(), Some('a'));
    /// assert_eq!(iter.next(), Some('b'));
    /// assert_eq!(iter.next(), Some('c'));
    /// assert_eq!(iter.next(), Some('d'));
    /// assert_eq!(iter.next(), Some('e'));
    /// assert_eq!(iter.next(), Some('f'));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 由於 `chain()` 的引數使用 [`IntoIterator`]，我們可以傳入任何可以轉換為 [`Iterator`] 的東西，
    /// 而不僅僅是 [`Iterator`] 本身。例如，陣列（`[T]`）實作了 [`IntoIterator`]，
    /// 因此可以直接傳給 `chain()`：
    ///
    /// ```
    /// let a1 = [1, 2, 3];
    /// let a2 = [4, 5, 6];
    ///
    /// let mut iter = a1.into_iter().chain(a2);
    ///
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), Some(3));
    /// assert_eq!(iter.next(), Some(4));
    /// assert_eq!(iter.next(), Some(5));
    /// assert_eq!(iter.next(), Some(6));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 如果您使用 Windows API，可能想將 [`OsStr`] 轉換為 `Vec<u16>`：
    ///
    /// ```
    /// #[cfg(windows)]
    /// fn os_str_to_utf16(s: &std::ffi::OsStr) -> Vec<u16> {
    ///     use std::os::windows::ffi::OsStrExt;
    ///     s.encode_wide().chain(std::iter::once(0)).collect()
    /// }
    /// ```
    ///
    /// [`once`]: crate::iter::once
    /// [`OsStr`]: ../../std/ffi/struct.OsStr.html
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn chain<U>(self, other: U) -> Chain<Self, U::IntoIter>
    where
        Self: Sized,
        U: IntoIterator<Item = Self::Item>,
    {
        Chain::new(self, other.into_iter())
    }

    /// 將兩個迭代器「壓縮」成一個包含配對的單一迭代器。
    ///
    /// `zip()` 回傳一個新的迭代器，它將在兩個其他迭代器上迭代，回傳一個元組，
    /// 其中第一個元素來自第一個迭代器，第二個元素來自第二個迭代器。
    ///
    /// 換句話說，它將兩個迭代器壓縮成一個。
    ///
    /// 如果任一迭代器回傳 [`None`]，壓縮後的迭代器的 [`next`] 將回傳 [`None`]。
    /// 如果壓縮後的迭代器沒有更多元素可回傳，則後續每次推進嘗試都會首先嘗試推進第一個迭代器最多一次，
    /// 如果它仍然產生一個項目，再嘗試推進第二個迭代器最多一次。
    ///
    /// 要「還原」壓縮兩個迭代器的結果，請參閱 [`unzip`][unzip]。
    ///
    /// [`unzip`]: Iterator::unzip
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let s1 = "abc".chars();
    /// let s2 = "def".chars();
    ///
    /// let mut iter = s1.zip(s2);
    ///
    /// assert_eq!(iter.next(), Some(('a', 'd')));
    /// assert_eq!(iter.next(), Some(('b', 'e')));
    /// assert_eq!(iter.next(), Some(('c', 'f')));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 由於 `zip()` 的引數使用 [`IntoIterator`]，我們可以傳入任何可以轉換為 [`Iterator`] 的東西，
    /// 而不僅僅是 [`Iterator`] 本身。例如，陣列（`[T]`）實作了 [`IntoIterator`]，
    /// 因此可以直接傳給 `zip()`：
    ///
    /// ```
    /// let a1 = [1, 2, 3];
    /// let a2 = [4, 5, 6];
    ///
    /// let mut iter = a1.into_iter().zip(a2);
    ///
    /// assert_eq!(iter.next(), Some((1, 4)));
    /// assert_eq!(iter.next(), Some((2, 5)));
    /// assert_eq!(iter.next(), Some((3, 6)));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// `zip()` 通常用於將無限迭代器與有限迭代器壓縮。這是因為有限迭代器最終會回傳 [`None`]，
    /// 從而結束壓縮。與 `(0..)` 壓縮看起來非常像 [`enumerate`][enumerate]：
    ///
    /// ```
    /// let enumerate: Vec<_> = "foo".chars().enumerate().collect();
    ///
    /// let zipper: Vec<_> = (0..).zip("foo".chars()).collect();
    ///
    /// assert_eq!((0, 'f'), enumerate[0]);
    /// assert_eq!((0, 'f'), zipper[0]);
    ///
    /// assert_eq!((1, 'o'), enumerate[1]);
    /// assert_eq!((1, 'o'), zipper[1]);
    ///
    /// assert_eq!((2, 'o'), enumerate[2]);
    /// assert_eq!((2, 'o'), zipper[2]);
    /// ```
    ///
    /// 如果兩個迭代器的語法大致相當，使用 [`zip`][zip] 可能更易讀：
    ///
    /// ```
    /// use std::iter::zip;
    ///
    /// let a = [1, 2, 3];
    /// let b = [2, 3, 4];
    ///
    /// let mut zipped = zip(
    ///     a.into_iter().map(|x| x * 2).skip(1),
    ///     b.into_iter().map(|x| x * 2).skip(1),
    /// );
    ///
    /// assert_eq!(zipped.next(), Some((4, 6)));
    /// assert_eq!(zipped.next(), Some((6, 8)));
    /// assert_eq!(zipped.next(), None);
    /// ```
    ///
    /// 相比於：
    ///
    /// ```
    /// # let a = [1, 2, 3];
    /// # let b = [2, 3, 4];
    /// #
    /// let mut zipped = a
    ///     .into_iter()
    ///     .map(|x| x * 2)
    ///     .skip(1)
    ///     .zip(b.into_iter().map(|x| x * 2).skip(1));
    /// #
    /// # assert_eq!(zipped.next(), Some((4, 6)));
    /// # assert_eq!(zipped.next(), Some((6, 8)));
    /// # assert_eq!(zipped.next(), None);
    /// ```
    ///
    /// [`enumerate`]: Iterator::enumerate
    /// [`next`]: Iterator::next
    /// [`zip`]: crate::iter::zip
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn zip<U>(self, other: U) -> Zip<Self, U::IntoIter>
    where
        Self: Sized,
        U: IntoIterator,
    {
        Zip::new(self, other.into_iter())
    }

    /// 建立一個新的迭代器，在原始迭代器的相鄰項目之間放置 `separator` 的副本。
    ///
    /// 如果 `separator` 未實作 [`Clone`] 或每次需要重新計算，請使用
    /// [`intersperse_with`][intersperse_with]。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// #![feature(iter_intersperse)]
    ///
    /// let mut a = [0, 1, 2].into_iter().intersperse(100);
    /// assert_eq!(a.next(), Some(0));   // The first element from `a`.
    /// assert_eq!(a.next(), Some(100)); // The separator.
    /// assert_eq!(a.next(), Some(1));   // The next element from `a`.
    /// assert_eq!(a.next(), Some(100)); // The separator.
    /// assert_eq!(a.next(), Some(2));   // The last element from `a`.
    /// assert_eq!(a.next(), None);       // The iterator is finished.
    /// ```
    ///
    /// `intersperse` 對於使用共同元素連接迭代器項目非常有用：
    /// ```
    /// #![feature(iter_intersperse)]
    ///
    /// let words = ["Hello", "World", "!"];
    /// let hello: String = words.into_iter().intersperse(" ").collect();
    /// assert_eq!(hello, "Hello World !");
    /// ```
    ///
    /// [`Clone`]: crate::clone::Clone
    /// [`intersperse_with`]: Iterator::intersperse_with
    #[inline]
    #[unstable(feature = "iter_intersperse", issue = "79524")]
    fn intersperse(self, separator: Self::Item) -> Intersperse<Self>
    where
        Self: Sized,
        Self::Item: Clone,
    {
        Intersperse::new(self, separator)
    }

    /// 建立一個新的迭代器，在原始迭代器的相鄰項目之間放置由 `separator` 產生的項目。
    ///
    /// 每次在底層迭代器的兩個相鄰項目之間放置項目時，閉包將被精確呼叫一次；
    /// 具體而言，如果底層迭代器產生少於兩個項目，或在最後一個項目產生後，閉包不會被呼叫。
    ///
    /// 如果迭代器的項目實作了 [`Clone`]，使用 [`intersperse`][intersperse] 可能更方便。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// #![feature(iter_intersperse)]
    ///
    /// #[derive(PartialEq, Debug)]
    /// struct NotClone(usize);
    ///
    /// let v = [NotClone(0), NotClone(1), NotClone(2)];
    /// let mut it = v.into_iter().intersperse_with(|| NotClone(99));
    ///
    /// assert_eq!(it.next(), Some(NotClone(0)));  // The first element from `v`.
    /// assert_eq!(it.next(), Some(NotClone(99))); // The separator.
    /// assert_eq!(it.next(), Some(NotClone(1)));  // The next element from `v`.
    /// assert_eq!(it.next(), Some(NotClone(99))); // The separator.
    /// assert_eq!(it.next(), Some(NotClone(2)));  // The last element from `v`.
    /// assert_eq!(it.next(), None);               // The iterator is finished.
    /// ```
    ///
    /// `intersperse_with` 可用於需要計算分隔符號的情況：
    /// ```
    /// #![feature(iter_intersperse)]
    ///
    /// let src = ["Hello", "to", "all", "people", "!!"].iter().copied();
    ///
    /// // The closure mutably borrows its context to generate an item.
    /// let mut happy_emojis = [" ❤️ ", " 😀 "].into_iter();
    /// let separator = || happy_emojis.next().unwrap_or(" 🦀 ");
    ///
    /// let result = src.intersperse_with(separator).collect::<String>();
    /// assert_eq!(result, "Hello ❤️ to 😀 all 🦀 people 🦀 !!");
    /// ```
    /// [`Clone`]: crate::clone::Clone
    /// [`intersperse`]: Iterator::intersperse
    #[inline]
    #[unstable(feature = "iter_intersperse", issue = "79524")]
    fn intersperse_with<G>(self, separator: G) -> IntersperseWith<Self, G>
    where
        Self: Sized,
        G: FnMut() -> Self::Item,
    {
        IntersperseWith::new(self, separator)
    }

    /// 接受一個閉包並建立一個迭代器，該迭代器在每個元素上呼叫該閉包。
    ///
    /// `map()` 透過其引數（實作了 [`FnMut`] 的東西）將一個迭代器轉換為另一個迭代器。
    /// 它產生一個新的迭代器，在原始迭代器的每個元素上呼叫此閉包。
    ///
    /// 如果您擅長類型思維，可以這樣理解 `map()`：
    /// 如果您有一個給您某型別 `A` 元素的迭代器，而您想要某個其他型別 `B` 的迭代器，
    /// 可以使用 `map()`，傳入一個接受 `A` 並回傳 `B` 的閉包。
    ///
    /// `map()` 在概念上類似於 [`for`] 迴圈。然而，由於 `map()` 是惰性的，
    /// 它最適合在您已經使用其他迭代器時使用。如果您只是為了副作用而做某種迴圈，
    /// 使用 [`for`] 而不是 `map()` 被認為更符合慣用風格。
    ///
    /// [`for`]: ../../book/ch03-05-control-flow.html#looping-through-a-collection-with-for
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.iter().map(|x| 2 * x);
    ///
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), Some(4));
    /// assert_eq!(iter.next(), Some(6));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 如果您在執行某種副作用，請優先使用 [`for`] 而非 `map()`：
    ///
    /// ```
    /// # #![allow(unused_must_use)]
    /// // don't do this:
    /// (0..5).map(|x| println!("{x}"));
    ///
    /// // it won't even execute, as it is lazy. Rust will warn you about this.
    ///
    /// // Instead, use a for-loop:
    /// for x in 0..5 {
    ///     println!("{x}");
    /// }
    /// ```
    #[rustc_diagnostic_item = "IteratorMap"]
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn map<B, F>(self, f: F) -> Map<Self, F>
    where
        Self: Sized,
        F: FnMut(Self::Item) -> B,
    {
        Map::new(self, f)
    }

    /// 對迭代器的每個元素呼叫一個閉包。
    ///
    /// 這等價於在迭代器上使用 [`for`] 迴圈，但閉包中無法使用 `break` 和 `continue`。
    /// 通常使用 `for` 迴圈更符合慣用風格，但在較長的迭代器鏈末尾處理項目時，`for_each` 可能更易讀。
    /// 在某些情況下，`for_each` 也可能比迴圈更快，因為它會在像 `Chain` 這樣的適配器上使用內部迭代。
    ///
    /// [`for`]: ../../book/ch03-05-control-flow.html#looping-through-a-collection-with-for
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// use std::sync::mpsc::channel;
    ///
    /// let (tx, rx) = channel();
    /// (0..5).map(|x| x * 2 + 1)
    ///       .for_each(move |x| tx.send(x).unwrap());
    ///
    /// let v: Vec<_> = rx.iter().collect();
    /// assert_eq!(v, vec![1, 3, 5, 7, 9]);
    /// ```
    ///
    /// 對於這樣的小範例，`for` 迴圈可能更清晰，但在較長的迭代器中保持函數式風格時，`for_each` 可能更可取：
    ///
    /// ```
    /// (0..5).flat_map(|x| (x * 100)..(x * 110))
    ///       .enumerate()
    ///       .filter(|&(i, x)| (i + x) % 3 == 0)
    ///       .for_each(|(i, x)| println!("{i}:{x}"));
    /// ```
    #[inline]
    #[stable(feature = "iterator_for_each", since = "1.21.0")]
    fn for_each<F>(self, f: F)
    where
        Self: Sized,
        F: FnMut(Self::Item),
    {
        #[inline]
        fn call<T>(mut f: impl FnMut(T)) -> impl FnMut((), T) {
            move |(), item| f(item)
        }

        self.fold((), call(f));
    }

    /// 建立一個使用閉包來決定是否應該產生某個元素的迭代器。
    ///
    /// 對於給定的元素，閉包必須回傳 `true` 或 `false`。回傳的迭代器只會產生閉包回傳 `true` 的元素。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [0i32, 1, 2];
    ///
    /// let mut iter = a.into_iter().filter(|x| x.is_positive());
    ///
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 由於傳給 `filter()` 的閉包接受引用，而許多迭代器在引用上迭代，這會導致一個可能令人困惑的情況，
    /// 其中閉包的型別是雙重引用：
    ///
    /// ```
    /// let s = &[0, 1, 2];
    ///
    /// let mut iter = s.iter().filter(|x| **x > 1); // needs two *s!
    ///
    /// assert_eq!(iter.next(), Some(&2));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 通常可以改為在引數上使用解構來去掉其中一層：
    ///
    /// ```
    /// let s = &[0, 1, 2];
    ///
    /// let mut iter = s.iter().filter(|&x| *x > 1); // both & and *
    ///
    /// assert_eq!(iter.next(), Some(&2));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 或兩層都去掉：
    ///
    /// ```
    /// let s = &[0, 1, 2];
    ///
    /// let mut iter = s.iter().filter(|&&x| x > 1); // two &s
    ///
    /// assert_eq!(iter.next(), Some(&2));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 這些層。
    ///
    /// 注意，`iter.filter(f).next()` 等價於 `iter.find(f)`。
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "iter_filter"]
    fn filter<P>(self, predicate: P) -> Filter<Self, P>
    where
        Self: Sized,
        P: FnMut(&Self::Item) -> bool,
    {
        Filter::new(self, predicate)
    }

    /// 建立一個同時進行過濾和映射的迭代器。
    ///
    /// 回傳的迭代器只產生提供的閉包回傳 `Some(value)` 的 `value`。
    ///
    /// `filter_map` 可用於使 [`filter`][filter] 和 [`map`][map] 的鏈更簡潔。
    /// 下面的範例展示了 `map().filter().map()` 如何縮短為對 `filter_map` 的單次呼叫。
    ///
    /// [`filter`]: Iterator::filter
    /// [`map`]: Iterator::map
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = ["1", "two", "NaN", "four", "5"];
    ///
    /// let mut iter = a.iter().filter_map(|s| s.parse().ok());
    ///
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(5));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 這是相同的範例，但使用 [`filter`][filter] 和 [`map`][map]：
    ///
    /// ```
    /// let a = ["1", "two", "NaN", "four", "5"];
    /// let mut iter = a.iter().map(|s| s.parse()).filter(|s| s.is_ok()).map(|s| s.unwrap());
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(5));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn filter_map<B, F>(self, f: F) -> FilterMap<Self, F>
    where
        Self: Sized,
        F: FnMut(Self::Item) -> Option<B>,
    {
        FilterMap::new(self, f)
    }

    /// 建立一個提供當前迭代計數以及下一個值的迭代器。
    ///
    /// 回傳的迭代器產生配對 `(i, val)`，其中 `i` 是當前迭代的索引，`val` 是迭代器回傳的值。
    ///
    /// `enumerate()` 將其計數保持為 [`usize`]。如果您想按不同大小的整數計數，
    /// [`zip`][zip] 函式提供類似的功能。
    ///
    /// # 溢位行為
    ///
    /// 此方法不防止溢位，因此枚舉超過 [`usize::MAX`] 個元素要麼產生錯誤的結果，要麼 panic。
    /// 如果啟用了溢位檢查，保證會 panic。
    ///
    /// # Panics
    ///
    /// 如果要回傳的索引會溢位 [`usize`]，回傳的迭代器可能會 panic。
    ///
    /// [`zip`]: Iterator::zip
    ///
    /// # 範例
    ///
    /// ```
    /// let a = ['a', 'b', 'c'];
    ///
    /// let mut iter = a.into_iter().enumerate();
    ///
    /// assert_eq!(iter.next(), Some((0, 'a')));
    /// assert_eq!(iter.next(), Some((1, 'b')));
    /// assert_eq!(iter.next(), Some((2, 'c')));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "enumerate_method"]
    fn enumerate(self) -> Enumerate<Self>
    where
        Self: Sized,
    {
        Enumerate::new(self)
    }

    /// 建立一個可以使用 [`peek`][peek] 和 [`peek_mut`][peek_mut] 方法來查看迭代器的下一個元素而不消費它的迭代器。
    /// 有關更多資訊，請參閱它們的文件。
    ///
    /// 注意，當第一次呼叫 [`peek`][peek] 或 [`peek_mut`][peek_mut] 時，底層迭代器仍然會被推進：
    /// 為了取得下一個元素，會在底層迭代器上呼叫 [`next`][next]，因此 [`next`][next] 方法的任何副作用
    /// （即除了取得下一個值以外的任何事情）都將發生。
    ///
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let xs = [1, 2, 3];
    ///
    /// let mut iter = xs.into_iter().peekable();
    ///
    /// // peek() lets us see into the future
    /// assert_eq!(iter.peek(), Some(&1));
    /// assert_eq!(iter.next(), Some(1));
    ///
    /// assert_eq!(iter.next(), Some(2));
    ///
    /// // we can peek() multiple times, the iterator won't advance
    /// assert_eq!(iter.peek(), Some(&3));
    /// assert_eq!(iter.peek(), Some(&3));
    ///
    /// assert_eq!(iter.next(), Some(3));
    ///
    /// // after the iterator is finished, so is peek()
    /// assert_eq!(iter.peek(), None);
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 使用 [`peek_mut`][peek_mut] 在不推進迭代器的情況下修改下一個項目：
    ///
    /// ```
    /// let xs = [1, 2, 3];
    ///
    /// let mut iter = xs.into_iter().peekable();
    ///
    /// // `peek_mut()` lets us see into the future
    /// assert_eq!(iter.peek_mut(), Some(&mut 1));
    /// assert_eq!(iter.peek_mut(), Some(&mut 1));
    /// assert_eq!(iter.next(), Some(1));
    ///
    /// if let Some(p) = iter.peek_mut() {
    ///     assert_eq!(*p, 2);
    ///     // put a value into the iterator
    ///     *p = 1000;
    /// }
    ///
    /// // The value reappears as the iterator continues
    /// assert_eq!(iter.collect::<Vec<_>>(), vec![1000, 3]);
    /// ```
    /// [`peek`]: Peekable::peek
    /// [`peek_mut`]: Peekable::peek_mut
    /// [`next`]: Iterator::next
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn peekable(self) -> Peekable<Self>
    where
        Self: Sized,
    {
        Peekable::new(self)
    }

    /// 建立一個基於謂詞來 [`skip`][skip] 元素的迭代器。
    ///
    /// [`skip`]: Iterator::skip
    ///
    /// `skip_while()` 接受一個閉包作為引數。它將在迭代器的每個元素上呼叫此閉包，
    /// 並忽略元素直到它回傳 `false`。
    ///
    /// 在回傳 `false` 之後，`skip_while()` 的工作就完成了，其餘的元素都會被產生。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [-1i32, 0, 1];
    ///
    /// let mut iter = a.into_iter().skip_while(|x| x.is_negative());
    ///
    /// assert_eq!(iter.next(), Some(0));
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 由於傳給 `skip_while()` 的閉包接受引用，而許多迭代器在引用上迭代，這會導致一個可能令人困惑的情況，
    /// 其中閉包引數的型別是雙重引用：
    ///
    /// ```
    /// let s = &[-1, 0, 1];
    ///
    /// let mut iter = s.iter().skip_while(|x| **x < 0); // need two *s!
    ///
    /// assert_eq!(iter.next(), Some(&0));
    /// assert_eq!(iter.next(), Some(&1));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 在最初的 `false` 後停止：
    ///
    /// ```
    /// let a = [-1, 0, 1, -2];
    ///
    /// let mut iter = a.into_iter().skip_while(|&x| x < 0);
    ///
    /// assert_eq!(iter.next(), Some(0));
    /// assert_eq!(iter.next(), Some(1));
    ///
    /// // while this would have been false, since we already got a false,
    /// // skip_while() isn't used any more
    /// assert_eq!(iter.next(), Some(-2));
    ///
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[doc(alias = "drop_while")]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn skip_while<P>(self, predicate: P) -> SkipWhile<Self, P>
    where
        Self: Sized,
        P: FnMut(&Self::Item) -> bool,
    {
        SkipWhile::new(self, predicate)
    }

    /// 建立一個基於謂詞來產生元素的迭代器。
    ///
    /// `take_while()` 接受一個閉包作為引數。它將在迭代器的每個元素上呼叫此閉包，
    /// 並在它回傳 `true` 時產生元素。
    ///
    /// 在回傳 `false` 之後，`take_while()` 的工作就完成了，其餘的元素都會被忽略。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [-1i32, 0, 1];
    ///
    /// let mut iter = a.into_iter().take_while(|x| x.is_negative());
    ///
    /// assert_eq!(iter.next(), Some(-1));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 由於傳給 `take_while()` 的閉包接受引用，而許多迭代器在引用上迭代，這會導致一個可能令人困惑的情況，
    /// 其中閉包的型別是雙重引用：
    ///
    /// ```
    /// let s = &[-1, 0, 1];
    ///
    /// let mut iter = s.iter().take_while(|x| **x < 0); // need two *s!
    ///
    /// assert_eq!(iter.next(), Some(&-1));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 在最初的 `false` 後停止：
    ///
    /// ```
    /// let a = [-1, 0, 1, -2];
    ///
    /// let mut iter = a.into_iter().take_while(|&x| x < 0);
    ///
    /// assert_eq!(iter.next(), Some(-1));
    ///
    /// // We have more elements that are less than zero, but since we already
    /// // got a false, take_while() ignores the remaining elements.
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 因為 `take_while()` 需要查看值以確定是否應包含它，消費性迭代器會看到它被移除：
    ///
    /// ```
    /// let a = [1, 2, 3, 4];
    /// let mut iter = a.into_iter();
    ///
    /// let result: Vec<i32> = iter.by_ref().take_while(|&n| n != 3).collect();
    ///
    /// assert_eq!(result, [1, 2]);
    ///
    /// let result: Vec<i32> = iter.collect();
    ///
    /// assert_eq!(result, [4]);
    /// ```
    ///
    /// `3` 不再存在，因為它被消費以查看是否應該停止迭代，但沒有被放回迭代器中。
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn take_while<P>(self, predicate: P) -> TakeWhile<Self, P>
    where
        Self: Sized,
        P: FnMut(&Self::Item) -> bool,
    {
        TakeWhile::new(self, predicate)
    }

    /// 建立一個同時基於謂詞產生元素並進行映射的迭代器。
    ///
    /// `map_while()` 接受一個閉包作為引數。它將在迭代器的每個元素上呼叫此閉包，
    /// 並在它回傳 [`Some(_)`][`Some`] 時產生元素。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [-1i32, 4, 0, 1];
    ///
    /// let mut iter = a.into_iter().map_while(|x| 16i32.checked_div(x));
    ///
    /// assert_eq!(iter.next(), Some(-16));
    /// assert_eq!(iter.next(), Some(4));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 這是相同的範例，但使用 [`take_while`][take_while] 和 [`map`][map]：
    ///
    /// [`take_while`]: Iterator::take_while
    /// [`map`]: Iterator::map
    ///
    /// ```
    /// let a = [-1i32, 4, 0, 1];
    ///
    /// let mut iter = a.into_iter()
    ///                 .map(|x| 16i32.checked_div(x))
    ///                 .take_while(|x| x.is_some())
    ///                 .map(|x| x.unwrap());
    ///
    /// assert_eq!(iter.next(), Some(-16));
    /// assert_eq!(iter.next(), Some(4));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 在最初的 [`None`] 後停止：
    ///
    /// ```
    /// let a = [0, 1, 2, -3, 4, 5, -6];
    ///
    /// let iter = a.into_iter().map_while(|x| u32::try_from(x).ok());
    /// let vec: Vec<_> = iter.collect();
    ///
    /// // We have more elements that could fit in u32 (such as 4, 5), but `map_while` returned `None` for `-3`
    /// // (as the `predicate` returned `None`) and `collect` stops at the first `None` encountered.
    /// assert_eq!(vec, [0, 1, 2]);
    /// ```
    ///
    /// 因為 `map_while()` 需要查看值以確定是否應包含它，消費性迭代器會看到它被移除：
    ///
    /// ```
    /// let a = [1, 2, -3, 4];
    /// let mut iter = a.into_iter();
    ///
    /// let result: Vec<u32> = iter.by_ref()
    ///                            .map_while(|n| u32::try_from(n).ok())
    ///                            .collect();
    ///
    /// assert_eq!(result, [1, 2]);
    ///
    /// let result: Vec<i32> = iter.collect();
    ///
    /// assert_eq!(result, [4]);
    /// ```
    ///
    /// `-3` 不再存在，因為它被消費以查看是否應該停止迭代，但沒有被放回迭代器中。
    ///
    /// 注意，與 [`take_while`][take_while] 不同，此迭代器**不**是融合的。
    /// 在第一個 [`None`] 被回傳後，此迭代器回傳什麼也沒有指定。
    /// 如果您需要融合的迭代器，請使用 [`fuse`][fuse]。
    ///
    /// [`fuse`]: Iterator::fuse
    #[inline]
    #[stable(feature = "iter_map_while", since = "1.57.0")]
    fn map_while<B, P>(self, predicate: P) -> MapWhile<Self, P>
    where
        Self: Sized,
        P: FnMut(Self::Item) -> Option<B>,
    {
        MapWhile::new(self, predicate)
    }

    /// 建立一個跳過前 `n` 個元素的迭代器。
    ///
    /// `skip(n)` 跳過元素直到跳過了 `n` 個元素或到達迭代器末尾（以先發生者為準）。
    /// 之後，所有剩餘的元素都會被產生。特別是，如果原始迭代器太短，則回傳的迭代器為空。
    ///
    /// 與其直接覆寫此方法，不如覆寫 `nth` 方法。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter().skip(2);
    ///
    /// assert_eq!(iter.next(), Some(3));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn skip(self, n: usize) -> Skip<Self>
    where
        Self: Sized,
    {
        Skip::new(self, n)
    }

    /// 建立一個產生前 `n` 個元素的迭代器，如果底層迭代器更早結束則產生較少的元素。
    ///
    /// `take(n)` 產生元素直到產生了 `n` 個元素或到達迭代器末尾（以先發生者為準）。
    /// 如果原始迭代器包含至少 `n` 個元素，則回傳的迭代器是長度為 `n` 的前綴，
    /// 否則它包含原始迭代器的所有（少於 `n` 個）元素。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter().take(2);
    ///
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// `take()` 通常與無限迭代器一起使用，使其有限：
    ///
    /// ```
    /// let mut iter = (0..).take(3);
    ///
    /// assert_eq!(iter.next(), Some(0));
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 如果可用的元素少於 `n` 個，`take` 將把自己限制在底層迭代器的大小：
    ///
    /// ```
    /// let v = [1, 2];
    /// let mut iter = v.into_iter().take(5);
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), None);
    /// ```
    ///
    /// 使用 [`by_ref`][by_ref] 從迭代器中取出而不消費它，然後繼續使用原始迭代器：
    ///
    /// ```
    /// let mut words = ["hello", "world", "of", "Rust"].into_iter();
    ///
    /// // Take the first two words.
    /// let hello_world: Vec<_> = words.by_ref().take(2).collect();
    /// assert_eq!(hello_world, vec!["hello", "world"]);
    ///
    /// // Collect the rest of the words.
    /// // We can only do this because we used `by_ref` earlier.
    /// let of_rust: Vec<_> = words.collect();
    /// assert_eq!(of_rust, vec!["of", "Rust"]);
    /// ```
    ///
    /// [`by_ref`]: Iterator::by_ref
    #[doc(alias = "limit")]
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn take(self, n: usize) -> Take<Self>
    where
        Self: Sized,
    {
        Take::new(self, n)
    }

    /// 一個迭代器適配器，類似於 [`fold`][fold]，持有內部狀態，但與 [`fold`][fold] 不同，它產生一個新的迭代器。
    ///
    /// [`fold`]: Iterator::fold
    ///
    /// `scan()` 接受兩個引數：一個用於初始化內部狀態的初始值，以及一個帶有兩個引數的閉包，
    /// 第一個是對內部狀態的可變引用，第二個是迭代器元素。閉包可以賦值給內部狀態以在迭代之間共享狀態。
    ///
    /// 在迭代時，閉包將應用於迭代器的每個元素，閉包的回傳值（一個 [`Option`]）由 `next` 方法回傳。
    /// 因此，閉包可以回傳 `Some(value)` 來產生 `value`，或回傳 `None` 來結束迭代。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3, 4];
    ///
    /// let mut iter = a.into_iter().scan(1, |state, x| {
    ///     // each iteration, we'll multiply the state by the element ...
    ///     *state = *state * x;
    ///
    ///     // ... and terminate if the state exceeds 6
    ///     if *state > 6 {
    ///         return None;
    ///     }
    ///     // ... else yield the negation of the state
    ///     Some(-*state)
    /// });
    ///
    /// assert_eq!(iter.next(), Some(-1));
    /// assert_eq!(iter.next(), Some(-2));
    /// assert_eq!(iter.next(), Some(-6));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn scan<St, B, F>(self, initial_state: St, f: F) -> Scan<Self, St, F>
    where
        Self: Sized,
        F: FnMut(&mut St, Self::Item) -> Option<B>,
    {
        Scan::new(self, initial_state, f)
    }

    /// 建立一個像 map 一樣工作但展平巢狀結構的迭代器。
    ///
    /// [`map`][map] 適配器非常有用，但僅在閉包引數產生值時有用。
    /// 如果它產生的是迭代器，則有一個額外的間接層。`flat_map()` 會自動移除這個額外的層。
    ///
    /// 您可以將 `flat_map(f)` 視為語義上等同於先 [`map`][map] 再 [`flatten`][flatten]，
    /// 即 `map(f).flatten()`。
    ///
    /// 另一種理解 `flat_map()` 的方式：[`map`][map] 的閉包為每個元素回傳一個項目，
    /// 而 `flat_map()` 的閉包為每個元素回傳一個迭代器。
    ///
    /// [`map`]: Iterator::map
    /// [`flatten`]: Iterator::flatten
    ///
    /// # 範例
    ///
    /// ```
    /// let words = ["alpha", "beta", "gamma"];
    ///
    /// // chars() returns an iterator
    /// let merged: String = words.iter()
    ///                           .flat_map(|s| s.chars())
    ///                           .collect();
    /// assert_eq!(merged, "alphabetagamma");
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn flat_map<U, F>(self, f: F) -> FlatMap<Self, U, F>
    where
        Self: Sized,
        U: IntoIterator,
        F: FnMut(Self::Item) -> U,
    {
        FlatMap::new(self, f)
    }

    /// 建立一個展平巢狀結構的迭代器。
    ///
    /// 這在您有一個迭代器的迭代器，或一個可以轉換為迭代器的東西的迭代器，
    /// 並且您想移除一層間接時很有用。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let data = vec![vec![1, 2, 3, 4], vec![5, 6]];
    /// let flattened: Vec<_> = data.into_iter().flatten().collect();
    /// assert_eq!(flattened, [1, 2, 3, 4, 5, 6]);
    /// ```
    ///
    /// 映射然後展平：
    ///
    /// ```
    /// let words = ["alpha", "beta", "gamma"];
    ///
    /// // chars() returns an iterator
    /// let merged: String = words.iter()
    ///                           .map(|s| s.chars())
    ///                           .flatten()
    ///                           .collect();
    /// assert_eq!(merged, "alphabetagamma");
    /// ```
    ///
    /// 您也可以用 [`flat_map()`][flat_map] 來重寫這個，在這種情況下更可取，因為它更清楚地表達了意圖：
    ///
    /// ```
    /// let words = ["alpha", "beta", "gamma"];
    ///
    /// // chars() returns an iterator
    /// let merged: String = words.iter()
    ///                           .flat_map(|s| s.chars())
    ///                           .collect();
    /// assert_eq!(merged, "alphabetagamma");
    /// ```
    ///
    /// 展平適用於任何 `IntoIterator` 型別，包括 `Option` 和 `Result`：
    ///
    /// ```
    /// let options = vec![Some(123), Some(321), None, Some(231)];
    /// let flattened_options: Vec<_> = options.into_iter().flatten().collect();
    /// assert_eq!(flattened_options, [123, 321, 231]);
    ///
    /// let results = vec![Ok(123), Ok(321), Err(456), Ok(231)];
    /// let flattened_results: Vec<_> = results.into_iter().flatten().collect();
    /// assert_eq!(flattened_results, [123, 321, 231]);
    /// ```
    ///
    /// 展平每次只移除一層巢狀結構：
    ///
    /// ```
    /// let d3 = [[[1, 2], [3, 4]], [[5, 6], [7, 8]]];
    ///
    /// let d2: Vec<_> = d3.into_iter().flatten().collect();
    /// assert_eq!(d2, [[1, 2], [3, 4], [5, 6], [7, 8]]);
    ///
    /// let d1: Vec<_> = d3.into_iter().flatten().flatten().collect();
    /// assert_eq!(d1, [1, 2, 3, 4, 5, 6, 7, 8]);
    /// ```
    ///
    /// 這裡我們可以看到 `flatten()` 不執行「深度」展平。相反，只移除一層巢狀結構。
    /// 也就是說，如果您對三維陣列執行 `flatten()`，結果將是二維而不是一維的。
    /// 要獲得一維結構，您必須再次執行 `flatten()`。
    ///
    /// [`flat_map()`]: Iterator::flat_map
    #[inline]
    #[stable(feature = "iterator_flatten", since = "1.29.0")]
    fn flatten(self) -> Flatten<Self>
    where
        Self: Sized,
        Self::Item: IntoIterator,
    {
        Flatten::new(self)
    }

    /// 對 `self` 上大小為 `N` 的每個連續視窗呼叫給定函式 `f`，並回傳 `f` 輸出的迭代器。
    /// 類似於 [`slice::windows()`][slice::windows]，映射期間的視窗也會重疊。
    ///
    /// 在以下範例中，閉包分別以引數 `&['a', 'b']`、`&['b', 'c']` 和 `&['c', 'd']` 被呼叫三次。
    ///
    /// ```
    /// #![feature(iter_map_windows)]
    ///
    /// let strings = "abcd".chars()
    ///     .map_windows(|[x, y]| format!("{}+{}", x, y))
    ///     .collect::<Vec<String>>();
    ///
    /// assert_eq!(strings, vec!["a+b", "b+c", "c+d"]);
    /// ```
    ///
    /// 注意，常數參數 `N` 通常由閉包中的解構引數推斷。
    ///
    /// 回傳的迭代器產生 𝑘 − `N` + 1 個項目（其中 𝑘 是 `self` 產生的項目數）。
    /// 如果 𝑘 小於 `N`，此方法產生空迭代器。
    ///
    /// 回傳的迭代器實作了 [`FusedIterator`][FusedIterator]，因為一旦 `self` 回傳 `None`，
    /// 即使它在後續迭代中再次回傳 `Some(T)`，我們也無法將其放入連續的陣列緩衝區，
    /// 因此回傳的迭代器應該被融合。
    ///
    /// [`slice::windows()`]: slice::windows
    /// [`FusedIterator`]: crate::iter::FusedIterator
    ///
    /// # Panics
    ///
    /// 如果 `N` 為零則 panic。在此方法穩定之前，此檢查很可能會被更改為編譯時錯誤。
    ///
    /// ```should_panic
    /// #![feature(iter_map_windows)]
    ///
    /// let iter = std::iter::repeat(0).map_windows(|&[]| ());
    /// ```
    ///
    /// # 範例
    ///
    /// 建立相鄰數字的和。
    ///
    /// ```
    /// #![feature(iter_map_windows)]
    ///
    /// let mut it = [1, 3, 8, 1].iter().map_windows(|&[a, b]| a + b);
    /// assert_eq!(it.next(), Some(4));  // 1 + 3
    /// assert_eq!(it.next(), Some(11)); // 3 + 8
    /// assert_eq!(it.next(), Some(9));  // 8 + 1
    /// assert_eq!(it.next(), None);
    /// ```
    ///
    /// 由於以下範例中的元素實作了 `Copy`，我們可以直接複製陣列並獲得視窗上的迭代器。
    ///
    /// ```
    /// #![feature(iter_map_windows)]
    ///
    /// let mut it = "ferris".chars().map_windows(|w: &[_; 3]| *w);
    /// assert_eq!(it.next(), Some(['f', 'e', 'r']));
    /// assert_eq!(it.next(), Some(['e', 'r', 'r']));
    /// assert_eq!(it.next(), Some(['r', 'r', 'i']));
    /// assert_eq!(it.next(), Some(['r', 'i', 's']));
    /// assert_eq!(it.next(), None);
    /// ```
    ///
    /// 您也可以使用此函式來檢查迭代器的排序性。對於簡單情況，請改用 [`Iterator::is_sorted`]。
    ///
    /// ```
    /// #![feature(iter_map_windows)]
    ///
    /// let mut it = [0.5, 1.0, 3.5, 3.0, 8.5, 8.5, f32::NAN].iter()
    ///     .map_windows(|[a, b]| a <= b);
    ///
    /// assert_eq!(it.next(), Some(true));  // 0.5 <= 1.0
    /// assert_eq!(it.next(), Some(true));  // 1.0 <= 3.5
    /// assert_eq!(it.next(), Some(false)); // 3.5 <= 3.0
    /// assert_eq!(it.next(), Some(true));  // 3.0 <= 8.5
    /// assert_eq!(it.next(), Some(true));  // 8.5 <= 8.5
    /// assert_eq!(it.next(), Some(false)); // 8.5 <= NAN
    /// assert_eq!(it.next(), None);
    /// ```
    ///
    /// 對於非融合迭代器，它們在 `map_windows` 之後會被融合。
    ///
    /// ```
    /// #![feature(iter_map_windows)]
    ///
    /// #[derive(Default)]
    /// struct NonFusedIterator {
    ///     state: i32,
    /// }
    ///
    /// impl Iterator for NonFusedIterator {
    ///     type Item = i32;
    ///
    ///     fn next(&mut self) -> Option<i32> {
    ///         let val = self.state;
    ///         self.state = self.state + 1;
    ///
    ///         // yields `0..5` first, then only even numbers since `6..`.
    ///         if val < 5 || val % 2 == 0 {
    ///             Some(val)
    ///         } else {
    ///             None
    ///         }
    ///     }
    /// }
    ///
    ///
    /// let mut iter = NonFusedIterator::default();
    ///
    /// // yields 0..5 first.
    /// assert_eq!(iter.next(), Some(0));
    /// assert_eq!(iter.next(), Some(1));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), Some(3));
    /// assert_eq!(iter.next(), Some(4));
    /// // then we can see our iterator going back and forth
    /// assert_eq!(iter.next(), None);
    /// assert_eq!(iter.next(), Some(6));
    /// assert_eq!(iter.next(), None);
    /// assert_eq!(iter.next(), Some(8));
    /// assert_eq!(iter.next(), None);
    ///
    /// // however, with `.map_windows()`, it is fused.
    /// let mut iter = NonFusedIterator::default()
    ///     .map_windows(|arr: &[_; 2]| *arr);
    ///
    /// assert_eq!(iter.next(), Some([0, 1]));
    /// assert_eq!(iter.next(), Some([1, 2]));
    /// assert_eq!(iter.next(), Some([2, 3]));
    /// assert_eq!(iter.next(), Some([3, 4]));
    /// assert_eq!(iter.next(), None);
    ///
    /// // it will always return `None` after the first time.
    /// assert_eq!(iter.next(), None);
    /// assert_eq!(iter.next(), None);
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[unstable(feature = "iter_map_windows", issue = "87155")]
    fn map_windows<F, R, const N: usize>(self, f: F) -> MapWindows<Self, F, N>
    where
        Self: Sized,
        F: FnMut(&[Self::Item; N]) -> R,
    {
        MapWindows::new(self, f)
    }

    /// 建立一個在第一個 [`None`] 之後結束的迭代器。
    ///
    /// 在迭代器回傳 [`None`] 之後，未來的呼叫可能會也可能不會再次產生 [`Some(T)`]。
    /// `fuse()` 適配一個迭代器，確保在給出 [`None`] 之後，它將永遠始終回傳 [`None`]。
    ///
    /// 注意，[`Fuse`][Fuse] 包裝器對於實作了 [`FusedIterator`][FusedIterator] 特徵的迭代器是無操作的。
    /// 因此，如果 [`FusedIterator`][FusedIterator] 特徵被不當實作，`fuse()` 可能會行為不正確。
    ///
    /// [`Some(T)`]: Some
    /// [`FusedIterator`]: crate::iter::FusedIterator
    ///
    /// # 範例
    ///
    /// ```
    /// // an iterator which alternates between Some and None
    /// struct Alternate {
    ///     state: i32,
    /// }
    ///
    /// impl Iterator for Alternate {
    ///     type Item = i32;
    ///
    ///     fn next(&mut self) -> Option<i32> {
    ///         let val = self.state;
    ///         self.state = self.state + 1;
    ///
    ///         // if it's even, Some(i32), else None
    ///         (val % 2 == 0).then_some(val)
    ///     }
    /// }
    ///
    /// let mut iter = Alternate { state: 0 };
    ///
    /// // we can see our iterator going back and forth
    /// assert_eq!(iter.next(), Some(0));
    /// assert_eq!(iter.next(), None);
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), None);
    ///
    /// // however, once we fuse it...
    /// let mut iter = iter.fuse();
    ///
    /// assert_eq!(iter.next(), Some(4));
    /// assert_eq!(iter.next(), None);
    ///
    /// // it will always return `None` after the first time.
    /// assert_eq!(iter.next(), None);
    /// assert_eq!(iter.next(), None);
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn fuse(self) -> Fuse<Self>
    where
        Self: Sized,
    {
        Fuse::new(self)
    }

    /// 對迭代器的每個元素做一些事情，並傳遞該值。
    ///
    /// 使用迭代器時，您通常會將多個迭代器連結在一起。在處理此類程式碼時，
    /// 您可能想查看管線各個部分的情況。為此，插入一個對 `inspect()` 的呼叫。
    ///
    /// `inspect()` 更常被用作除錯工具而不是存在於最終程式碼中，
    /// 但在某些需要在丟棄錯誤之前記錄它們的情況下，應用程式可能會發現它很有用。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 4, 2, 3];
    ///
    /// // this iterator sequence is complex.
    /// let sum = a.iter()
    ///     .cloned()
    ///     .filter(|x| x % 2 == 0)
    ///     .fold(0, |sum, i| sum + i);
    ///
    /// println!("{sum}");
    ///
    /// // let's add some inspect() calls to investigate what's happening
    /// let sum = a.iter()
    ///     .cloned()
    ///     .inspect(|x| println!("about to filter: {x}"))
    ///     .filter(|x| x % 2 == 0)
    ///     .inspect(|x| println!("made it through filter: {x}"))
    ///     .fold(0, |sum, i| sum + i);
    ///
    /// println!("{sum}");
    /// ```
    ///
    /// 這將輸出：
    ///
    /// ```text
    /// 6
    /// about to filter: 1
    /// about to filter: 4
    /// made it through filter: 4
    /// about to filter: 2
    /// made it through filter: 2
    /// about to filter: 3
    /// 6
    /// ```
    ///
    /// 在丟棄錯誤之前記錄它們：
    ///
    /// ```
    /// let lines = ["1", "2", "a"];
    ///
    /// let sum: i32 = lines
    ///     .iter()
    ///     .map(|line| line.parse::<i32>())
    ///     .inspect(|num| {
    ///         if let Err(ref e) = *num {
    ///             println!("Parsing error: {e}");
    ///         }
    ///     })
    ///     .filter_map(Result::ok)
    ///     .sum();
    ///
    /// println!("Sum: {sum}");
    /// ```
    ///
    /// 這將輸出：
    ///
    /// ```text
    /// Parsing error: invalid digit found in string
    /// Sum: 3
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn inspect<F>(self, f: F) -> Inspect<Self, F>
    where
        Self: Sized,
        F: FnMut(&Self::Item),
    {
        Inspect::new(self, f)
    }

    /// 為此 `Iterator` 實例建立一個「按引用」適配器。
    ///
    /// 在「按引用」適配器上的消費性方法呼叫（直接或間接呼叫 `next`）將消費原始迭代器，
    /// 但獲取擁有權的方法（那些帶有 `self` 參數的方法）只獲取「按引用」迭代器的擁有權。
    ///
    /// 這對於應用獲取擁有權的方法（如下面範例中的 `take`）而不放棄原始迭代器的擁有權很有用，
    /// 因此您之後可以使用原始迭代器。
    ///
    /// 使用 [`impl<I: Iterator + ?Sized> Iterator for &mut I { type Item = I::Item; ...}`](https://doc.rust-lang.org/nightly/std/iter/trait.Iterator.html#impl-Iterator-for-%26mut+I)。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut words = ["hello", "world", "of", "Rust"].into_iter();
    ///
    /// // Take the first two words.
    /// let hello_world: Vec<_> = words.by_ref().take(2).collect();
    /// assert_eq!(hello_world, vec!["hello", "world"]);
    ///
    /// // Collect the rest of the words.
    /// // We can only do this because we used `by_ref` earlier.
    /// let of_rust: Vec<_> = words.collect();
    /// assert_eq!(of_rust, vec!["of", "Rust"]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn by_ref(&mut self) -> &mut Self
    where
        Self: Sized,
    {
        self
    }

    /// 將迭代器轉換為集合。
    ///
    /// `collect()` 取得迭代器的擁有權並產生您請求的任何集合型別。迭代器本身不攜帶關於最終容器的知識；
    /// 目標集合完全由您要求 `collect()` 回傳的型別決定。這使得 `collect()` 成為標準函式庫中最強大的方法之一，
    /// 並且出現在各種廣泛的情境中。
    ///
    /// `collect()` 最基本的使用模式是將一個集合轉換為另一個。您取得一個集合，對其呼叫 [`iter`][iter]，
    /// 進行一系列轉換，然後在最後呼叫 `collect()`。
    ///
    /// `collect()` 也可以建立非典型集合型別的實例。例如，可以從 [`char`][char] 建立 [`String`][String]，
    /// 而 [`Result<T, E>`][`Result`] 項目的迭代器可以收集到 `Result<Collection<T>, E>`。
    /// 有關更多資訊，請參閱下面的範例。
    ///
    /// 由於 `collect()` 非常通用，它可能會導致型別推斷問題。因此，`collect()` 是少數幾個您會看到
    /// 親切地稱為「turbofish」的語法 `::<>` 的地方。這幫助推斷演算法確切地理解您想要收集到哪個集合。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let doubled: Vec<i32> = a.iter()
    ///                          .map(|x| x * 2)
    ///                          .collect();
    ///
    /// assert_eq!(vec![2, 4, 6], doubled);
    /// ```
    ///
    /// 注意，我們在左側需要 `: Vec<i32>`。這是因為我們也可以收集到例如 [`VecDeque<T>`] 中：
    ///
    /// [`VecDeque<T>`]: ../../std/collections/struct.VecDeque.html
    ///
    /// ```
    /// use std::collections::VecDeque;
    ///
    /// let a = [1, 2, 3];
    ///
    /// let doubled: VecDeque<i32> = a.iter().map(|x| x * 2).collect();
    ///
    /// assert_eq!(2, doubled[0]);
    /// assert_eq!(4, doubled[1]);
    /// assert_eq!(6, doubled[2]);
    /// ```
    ///
    /// 使用「turbofish」而不是標注 `doubled`：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let doubled = a.iter().map(|x| x * 2).collect::<Vec<i32>>();
    ///
    /// assert_eq!(vec![2, 4, 6], doubled);
    /// ```
    ///
    /// 因為 `collect()` 只關心您收集到什麼，您仍然可以使用 turbofish 與部分型別提示 `_`：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let doubled = a.iter().map(|x| x * 2).collect::<Vec<_>>();
    ///
    /// assert_eq!(vec![2, 4, 6], doubled);
    /// ```
    ///
    /// 使用 `collect()` 來建立 [`String`][String]：
    ///
    /// ```
    /// let chars = ['g', 'd', 'k', 'k', 'n'];
    ///
    /// let hello: String = chars.into_iter()
    ///     .map(|x| x as u8)
    ///     .map(|x| (x + 1) as char)
    ///     .collect();
    ///
    /// assert_eq!("hello", hello);
    /// ```
    ///
    /// 如果您有一個 [`Result<T, E>`][`Result`] 的列表，您可以使用 `collect()` 來查看是否有任何失敗：
    ///
    /// ```
    /// let results = [Ok(1), Err("nope"), Ok(3), Err("bad")];
    ///
    /// let result: Result<Vec<_>, &str> = results.into_iter().collect();
    ///
    /// // gives us the first error
    /// assert_eq!(Err("nope"), result);
    ///
    /// let results = [Ok(1), Ok(3)];
    ///
    /// let result: Result<Vec<_>, &str> = results.into_iter().collect();
    ///
    /// // gives us the list of answers
    /// assert_eq!(Ok(vec![1, 3]), result);
    /// ```
    ///
    /// [`iter`]: Iterator::next
    /// [`String`]: ../../std/string/struct.String.html
    /// [`char`]: type@char
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "if you really need to exhaust the iterator, consider `.for_each(drop)` instead"]
    #[rustc_diagnostic_item = "iterator_collect_fn"]
    fn collect<B: FromIterator<Self::Item>>(self) -> B
    where
        Self: Sized,
    {
        // This is too aggressive to turn on for everything all the time, but PR#137908
        // accidentally noticed that some rustc iterators had malformed `size_hint`s,
        // so this will help catch such things in debug-assertions-std runners,
        // even if users won't actually ever see it.
        if cfg!(debug_assertions) {
            let hint = self.size_hint();
            assert!(hint.1.is_none_or(|high| high >= hint.0), "Malformed size_hint {hint:?}");
        }

        FromIterator::from_iter(self)
    }

    /// 將迭代器轉換為集合，如果遇到失敗則短路。
    ///
    /// `try_collect()` 是 [`collect()`][`collect`] 的一個變體，允許在收集過程中進行可能失敗的轉換。
    /// 其主要用例是簡化從產生 [`Option<T>`][`Option`] 的迭代器到 `Option<Collection<T>>` 的轉換，
    /// 或類似地用於其他 [`Try`] 型別（例如 [`Result`]）。
    ///
    /// 重要的是，`try_collect()` 不要求外部 [`Try`] 型別也實作 [`FromIterator`]；
    /// 只有 `Try::Output` 上產生的內部型別必須實作它。具體來說，這意味著收集到
    /// `ControlFlow<_, Vec<i32>>` 是有效的，因為 `Vec<i32>` 實作了 [`FromIterator`]，
    /// 即使 [`ControlFlow`] 沒有。
    ///
    /// 此外，如果在 `try_collect()` 期間遇到失敗，迭代器仍然有效並且可以繼續使用，
    /// 在這種情況下，它將從觸發失敗的元素之後繼續迭代。有關其工作原理的範例，請參閱下面的最後一個範例。
    ///
    /// # 範例
    /// 成功地將 `Option<i32>` 的迭代器收集到 `Option<Vec<i32>>`：
    /// ```
    /// #![feature(iterator_try_collect)]
    ///
    /// let u = vec![Some(1), Some(2), Some(3)];
    /// let v = u.into_iter().try_collect::<Vec<i32>>();
    /// assert_eq!(v, Some(vec![1, 2, 3]));
    /// ```
    ///
    /// 以相同方式收集失敗：
    /// ```
    /// #![feature(iterator_try_collect)]
    ///
    /// let u = vec![Some(1), Some(2), None, Some(3)];
    /// let v = u.into_iter().try_collect::<Vec<i32>>();
    /// assert_eq!(v, None);
    /// ```
    ///
    /// 類似的範例，但使用 `Result`：
    /// ```
    /// #![feature(iterator_try_collect)]
    ///
    /// let u: Vec<Result<i32, ()>> = vec![Ok(1), Ok(2), Ok(3)];
    /// let v = u.into_iter().try_collect::<Vec<i32>>();
    /// assert_eq!(v, Ok(vec![1, 2, 3]));
    ///
    /// let u = vec![Ok(1), Ok(2), Err(()), Ok(3)];
    /// let v = u.into_iter().try_collect::<Vec<i32>>();
    /// assert_eq!(v, Err(()));
    /// ```
    ///
    /// 最後，即使 [`ControlFlow`] 不實作 [`FromIterator`]，它也可以使用。
    /// 也請注意，即使遇到失敗，迭代器也可以繼續使用：
    ///
    /// ```
    /// #![feature(iterator_try_collect)]
    ///
    /// use core::ops::ControlFlow::{Break, Continue};
    ///
    /// let u = [Continue(1), Continue(2), Break(3), Continue(4), Continue(5)];
    /// let mut it = u.into_iter();
    ///
    /// let v = it.try_collect::<Vec<_>>();
    /// assert_eq!(v, Break(3));
    ///
    /// let v = it.try_collect::<Vec<_>>();
    /// assert_eq!(v, Continue(vec![4, 5]));
    /// ```
    ///
    /// [`collect`]: Iterator::collect
    #[inline]
    #[unstable(feature = "iterator_try_collect", issue = "94047")]
    fn try_collect<B>(&mut self) -> ChangeOutputType<Self::Item, B>
    where
        Self: Sized,
        Self::Item: Try<Residual: Residual<B>>,
        B: FromIterator<<Self::Item as Try>::Output>,
    {
        try_process(ByRefSized(self), |i| i.collect())
    }

    /// 將迭代器的所有項目收集到集合中。
    ///
    /// 此方法消費迭代器並將其所有項目加入到傳入的集合中。然後回傳集合，因此可以繼續呼叫鏈。
    ///
    /// 這在您已有集合並想要將迭代器項目加入其中時很有用。
    ///
    /// 此方法是呼叫 [Extend::extend](trait.Extend.html) 的便捷方法，
    /// 但它不是在集合上呼叫，而是在迭代器上呼叫。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// #![feature(iter_collect_into)]
    ///
    /// let a = [1, 2, 3];
    /// let mut vec: Vec::<i32> = vec![0, 1];
    ///
    /// a.iter().map(|x| x * 2).collect_into(&mut vec);
    /// a.iter().map(|x| x * 10).collect_into(&mut vec);
    ///
    /// assert_eq!(vec, vec![0, 1, 2, 4, 6, 10, 20, 30]);
    /// ```
    ///
    /// `Vec` 可以手動設定容量以避免重新分配：
    ///
    /// ```
    /// #![feature(iter_collect_into)]
    ///
    /// let a = [1, 2, 3];
    /// let mut vec: Vec::<i32> = Vec::with_capacity(6);
    ///
    /// a.iter().map(|x| x * 2).collect_into(&mut vec);
    /// a.iter().map(|x| x * 10).collect_into(&mut vec);
    ///
    /// assert_eq!(6, vec.capacity());
    /// assert_eq!(vec, vec![2, 4, 6, 10, 20, 30]);
    /// ```
    ///
    /// 回傳的可變引用可用於繼續呼叫鏈：
    ///
    /// ```
    /// #![feature(iter_collect_into)]
    ///
    /// let a = [1, 2, 3];
    /// let mut vec: Vec::<i32> = Vec::with_capacity(6);
    ///
    /// let count = a.iter().collect_into(&mut vec).iter().count();
    ///
    /// assert_eq!(count, vec.len());
    /// assert_eq!(vec, vec![1, 2, 3]);
    ///
    /// let count = a.iter().collect_into(&mut vec).iter().count();
    ///
    /// assert_eq!(count, vec.len());
    /// assert_eq!(vec, vec![1, 2, 3, 1, 2, 3]);
    /// ```
    #[inline]
    #[unstable(feature = "iter_collect_into", issue = "94780")]
    fn collect_into<E: Extend<Self::Item>>(self, collection: &mut E) -> &mut E
    where
        Self: Sized,
    {
        collection.extend(self);
        collection
    }

    /// 消費迭代器，從中建立兩個集合。
    ///
    /// 傳遞給 `partition()` 的謂詞可以回傳 `true` 或 `false`。
    /// `partition()` 回傳一個配對，所有謂詞回傳 `true` 的元素，以及所有謂詞回傳 `false` 的元素。
    ///
    /// 另請參閱 [`is_partitioned()`][is_partitioned] 和 [`partition_in_place()`][partition_in_place]。
    ///
    /// [`is_partitioned()`]: Iterator::is_partitioned
    /// [`partition_in_place()`]: Iterator::partition_in_place
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let (even, odd): (Vec<_>, Vec<_>) = a
    ///     .into_iter()
    ///     .partition(|n| n % 2 == 0);
    ///
    /// assert_eq!(even, [2]);
    /// assert_eq!(odd, [1, 3]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn partition<B, F>(self, f: F) -> (B, B)
    where
        Self: Sized,
        B: Default + Extend<Self::Item>,
        F: FnMut(&Self::Item) -> bool,
    {
        #[inline]
        fn extend<'a, T, B: Extend<T>>(
            mut f: impl FnMut(&T) -> bool + 'a,
            left: &'a mut B,
            right: &'a mut B,
        ) -> impl FnMut((), T) + 'a {
            move |(), x| {
                if f(&x) {
                    left.extend_one(x);
                } else {
                    right.extend_one(x);
                }
            }
        }

        let mut left: B = Default::default();
        let mut right: B = Default::default();

        self.fold((), extend(f, &mut left, &mut right));

        (left, right)
    }

    /// 根據給定謂詞*原地*重新排序此迭代器的元素，使得所有回傳 `true` 的元素先於所有回傳 `false` 的元素。
    /// 回傳找到的 `true` 元素數量。
    ///
    /// 分區後項目的相對順序不保留。
    ///
    /// # 目前的實作
    ///
    /// 目前的演算法嘗試找到謂詞求值為 false 的第一個元素和求值為 true 的最後一個元素，並反覆交換它們。
    ///
    /// 時間複雜度：*O*(*n*)
    ///
    /// 另請參閱 [`is_partitioned()`][is_partitioned] 和 [`partition()`][partition]。
    ///
    /// [`is_partitioned()`]: Iterator::is_partitioned
    /// [`partition()`]: Iterator::partition
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(iter_partition_in_place)]
    ///
    /// let mut a = [1, 2, 3, 4, 5, 6, 7];
    ///
    /// // Partition in-place between evens and odds
    /// let i = a.iter_mut().partition_in_place(|n| n % 2 == 0);
    ///
    /// assert_eq!(i, 3);
    /// assert!(a[..i].iter().all(|n| n % 2 == 0)); // evens
    /// assert!(a[i..].iter().all(|n| n % 2 == 1)); // odds
    /// ```
    #[unstable(feature = "iter_partition_in_place", issue = "62543")]
    fn partition_in_place<'a, T: 'a, P>(mut self, ref mut predicate: P) -> usize
    where
        Self: Sized + DoubleEndedIterator<Item = &'a mut T>,
        P: FnMut(&T) -> bool,
    {
        // FIXME: should we worry about the count overflowing? The only way to have more than
        // `usize::MAX` mutable references is with ZSTs, which aren't useful to partition...

        // These closure "factory" functions exist to avoid genericity in `Self`.

        #[inline]
        fn is_false<'a, T>(
            predicate: &'a mut impl FnMut(&T) -> bool,
            true_count: &'a mut usize,
        ) -> impl FnMut(&&mut T) -> bool + 'a {
            move |x| {
                let p = predicate(&**x);
                *true_count += p as usize;
                !p
            }
        }

        #[inline]
        fn is_true<T>(predicate: &mut impl FnMut(&T) -> bool) -> impl FnMut(&&mut T) -> bool + '_ {
            move |x| predicate(&**x)
        }

        // Repeatedly find the first `false` and swap it with the last `true`.
        let mut true_count = 0;
        while let Some(head) = self.find(is_false(predicate, &mut true_count)) {
            if let Some(tail) = self.rfind(is_true(predicate)) {
                crate::mem::swap(head, tail);
                true_count += 1;
            } else {
                break;
            }
        }
        true_count
    }

    /// 檢查此迭代器的元素是否根據給定謂詞進行了分區，使得所有回傳 `true` 的元素先於所有回傳 `false` 的元素。
    ///
    /// 另請參閱 [`partition()`][partition] 和 [`partition_in_place()`][partition_in_place]。
    ///
    /// [`partition()`]: Iterator::partition
    /// [`partition_in_place()`]: Iterator::partition_in_place
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(iter_is_partitioned)]
    ///
    /// assert!("Iterator".chars().is_partitioned(char::is_uppercase));
    /// assert!(!"IntoIterator".chars().is_partitioned(char::is_uppercase));
    /// ```
    #[unstable(feature = "iter_is_partitioned", issue = "62544")]
    fn is_partitioned<P>(mut self, mut predicate: P) -> bool
    where
        Self: Sized,
        P: FnMut(Self::Item) -> bool,
    {
        // Either all items test `true`, or the first clause stops at `false`
        // and we check that there are no more `true` items after that.
        self.all(&mut predicate) || !self.any(predicate)
    }

    /// 一個迭代器方法，只要函式成功回傳就應用該函式，產生單一的最終值。
    ///
    /// `try_fold()` 接受兩個引數：一個初始值，以及一個帶有兩個引數的閉包：一個「累加器」和一個元素。
    /// 閉包要麼成功回傳（帶有累加器在下一次迭代應具有的值），要麼失敗回傳（帶有立即傳播回呼叫者的錯誤值，即短路）。
    ///
    /// 初始值是累加器在第一次呼叫時將具有的值。如果對迭代器的每個元素應用閉包都成功，
    /// `try_fold()` 將最終累加器作為成功回傳。
    ///
    /// 折疊在您有某些東西的集合並想從中產生單一值時很有用。
    ///
    /// # 給實作者的注意事項
    ///
    /// 其他幾個（前向）方法在此方法基礎上有預設實作，所以如果它能比預設的 `for` 迴圈實作做得更好，
    /// 請嘗試明確實作這個方法。
    ///
    /// 特別是，嘗試讓此方法在組成此迭代器的內部部分上呼叫 `try_fold()`。
    /// 如果需要多次呼叫，`?` 運算符可以方便地串接累加器值，
    /// 但要注意在這些早期回傳之前需要維護的任何不變量。這是一個 `&mut self` 方法，
    /// 所以在這裡遇到錯誤後迭代需要能夠恢復。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// // the checked sum of all of the elements of the array
    /// let sum = a.into_iter().try_fold(0i8, |acc, x| acc.checked_add(x));
    ///
    /// assert_eq!(sum, Some(6));
    /// ```
    ///
    /// 短路：
    ///
    /// ```
    /// let a = [10, 20, 30, 100, 40, 50];
    /// let mut iter = a.into_iter();
    ///
    /// // This sum overflows when adding the 100 element
    /// let sum = iter.try_fold(0i8, |acc, x| acc.checked_add(x));
    /// assert_eq!(sum, None);
    ///
    /// // Because it short-circuited, the remaining elements are still
    /// // available through the iterator.
    /// assert_eq!(iter.len(), 2);
    /// assert_eq!(iter.next(), Some(40));
    /// ```
    ///
    /// 雖然您不能從閉包中 `break`，但 [`ControlFlow`] 型別允許類似的概念：
    ///
    /// ```
    /// use std::ops::ControlFlow;
    ///
    /// let triangular = (1..30).try_fold(0_i8, |prev, x| {
    ///     if let Some(next) = prev.checked_add(x) {
    ///         ControlFlow::Continue(next)
    ///     } else {
    ///         ControlFlow::Break(prev)
    ///     }
    /// });
    /// assert_eq!(triangular, ControlFlow::Break(120));
    ///
    /// let triangular = (1..30).try_fold(0_u64, |prev, x| {
    ///     if let Some(next) = prev.checked_add(x) {
    ///         ControlFlow::Continue(next)
    ///     } else {
    ///         ControlFlow::Break(prev)
    ///     }
    /// });
    /// assert_eq!(triangular, ControlFlow::Continue(435));
    /// ```
    #[inline]
    #[stable(feature = "iterator_try_fold", since = "1.27.0")]
    fn try_fold<B, F, R>(&mut self, init: B, mut f: F) -> R
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> R,
        R: Try<Output = B>,
    {
        let mut accum = init;
        while let Some(x) = self.next() {
            accum = f(accum, x)?;
        }
        try { accum }
    }

    /// 一個迭代器方法，對迭代器中的每個項目應用一個可能失敗的函式，在第一個錯誤時停止並回傳該錯誤。
    ///
    /// 這也可以被視為 [`for_each()`][for_each] 的可失敗形式，或 [`try_fold()`][try_fold] 的無狀態版本。
    ///
    /// [`for_each()`]: Iterator::for_each
    /// [`try_fold()`]: Iterator::try_fold
    ///
    /// # 範例
    ///
    /// ```
    /// use std::fs::rename;
    /// use std::io::{stdout, Write};
    /// use std::path::Path;
    ///
    /// let data = ["no_tea.txt", "stale_bread.json", "torrential_rain.png"];
    ///
    /// let res = data.iter().try_for_each(|x| writeln!(stdout(), "{x}"));
    /// assert!(res.is_ok());
    ///
    /// let mut it = data.iter().cloned();
    /// let res = it.try_for_each(|x| rename(x, Path::new(x).with_extension("old")));
    /// assert!(res.is_err());
    /// // It short-circuited, so the remaining items are still in the iterator:
    /// assert_eq!(it.next(), Some("stale_bread.json"));
    /// ```
    ///
    /// [`ControlFlow`] 型別可以與此方法一起使用，適用於您在普通迴圈中使用 `break` 和 `continue` 的情況：
    ///
    /// ```
    /// use std::ops::ControlFlow;
    ///
    /// let r = (2..100).try_for_each(|x| {
    ///     if 323 % x == 0 {
    ///         return ControlFlow::Break(x)
    ///     }
    ///
    ///     ControlFlow::Continue(())
    /// });
    /// assert_eq!(r, ControlFlow::Break(17));
    /// ```
    #[inline]
    #[stable(feature = "iterator_try_fold", since = "1.27.0")]
    fn try_for_each<F, R>(&mut self, f: F) -> R
    where
        Self: Sized,
        F: FnMut(Self::Item) -> R,
        R: Try<Output = ()>,
    {
        #[inline]
        fn call<T, R>(mut f: impl FnMut(T) -> R) -> impl FnMut((), T) -> R {
            move |(), x| f(x)
        }

        self.try_fold((), call(f))
    }

    /// 通過應用一個操作將每個元素折疊到一個累加器中，回傳最終結果。
    ///
    /// `fold()` 接受兩個引數：一個初始值，以及一個帶有兩個引數的閉包：一個「累加器」和一個元素。
    /// 閉包回傳累加器在下一次迭代應具有的值。
    ///
    /// 初始值是累加器在第一次呼叫時將具有的值。
    ///
    /// 在將此閉包應用於迭代器的每個元素後，`fold()` 回傳累加器。
    ///
    /// 此操作有時稱為「reduce」或「inject」。
    ///
    /// 折疊在您有某些東西的集合並想從中產生單一值時很有用。
    ///
    /// 注意：`fold()` 以及遍歷整個迭代器的類似方法，對於無限迭代器可能不會終止，
    /// 即使對於結果可在有限時間內確定的特徵也是如此。
    ///
    /// 注意：如果累加器型別和項目型別相同，可以使用 [`reduce()`][reduce] 將第一個元素用作初始值。
    ///
    /// 注意：`fold()` 以*左結合*方式組合元素。對於像 `+` 這樣的結合運算子，
    /// 元素組合的順序不重要，但對於像 `-` 這樣的非結合運算子，順序將影響最終結果。
    /// 有關 `fold()` 的*右結合*版本，請參閱 [`DoubleEndedIterator::rfold()`]。
    ///
    /// # 給實作者的注意事項
    ///
    /// 其他幾個（前向）方法在此方法基礎上有預設實作，所以如果它能比預設的 `for` 迴圈實作做得更好，
    /// 請嘗試明確實作這個方法。
    ///
    /// 特別是，嘗試讓此方法在組成此迭代器的內部部分上呼叫 `fold()`。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// // the sum of all of the elements of the array
    /// let sum = a.iter().fold(0, |acc, x| acc + x);
    ///
    /// assert_eq!(sum, 6);
    /// ```
    ///
    /// 讓我們逐步了解這裡的每一步迭代：
    ///
    /// | element | acc | x | result |
    /// |---------|-----|---|--------|
    /// |         | 0   |   |        |
    /// | 1       | 0   | 1 | 1      |
    /// | 2       | 1   | 2 | 3      |
    /// | 3       | 3   | 3 | 6      |
    ///
    /// 因此，我們的最終結果是 `6`。
    ///
    /// 此範例展示了 `fold()` 的左結合特性：它從初始值開始，從前到後繼續每個元素來建立字串：
    ///
    /// ```
    /// let numbers = [1, 2, 3, 4, 5];
    ///
    /// let zero = "0".to_string();
    ///
    /// let result = numbers.iter().fold(zero, |acc, &x| {
    ///     format!("({acc} + {x})")
    /// });
    ///
    /// assert_eq!(result, "(((((0 + 1) + 2) + 3) + 4) + 5)");
    /// ```
    /// 對於那些沒有大量使用迭代器的人來說，通常會使用 `for` 迴圈和一個列表來建立結果。
    /// 這些可以轉換為 `fold()`：
    ///
    /// [`for`]: ../../book/ch03-05-control-flow.html#looping-through-a-collection-with-for
    ///
    /// ```
    /// let numbers = [1, 2, 3, 4, 5];
    ///
    /// let mut result = 0;
    ///
    /// // for loop:
    /// for i in &numbers {
    ///     result = result + i;
    /// }
    ///
    /// // fold:
    /// let result2 = numbers.iter().fold(0, |acc, &x| acc + x);
    ///
    /// // they're the same
    /// assert_eq!(result, result2);
    /// ```
    ///
    /// [`reduce()`]: Iterator::reduce
    #[doc(alias = "inject", alias = "foldl")]
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn fold<B, F>(mut self, init: B, mut f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        let mut accum = init;
        while let Some(x) = self.next() {
            accum = f(accum, x);
        }
        accum
    }

    /// 通過反覆應用歸約操作將元素歸約為單一元素。
    ///
    /// 如果迭代器為空，回傳 [`None`]；否則，回傳歸約的結果。
    ///
    /// 歸約函式是一個帶有兩個引數的閉包：一個「累加器」和一個元素。
    /// 對於至少有一個元素的迭代器，這與以迭代器的第一個元素作為初始累加器值的 [`fold()`][fold] 相同，
    /// 將每個後續元素折疊進去。
    ///
    /// [`fold()`]: Iterator::fold
    ///
    /// # 範例
    ///
    /// ```
    /// let reduced: i32 = (1..10).reduce(|acc, e| acc + e).unwrap_or(0);
    /// assert_eq!(reduced, 45);
    ///
    /// // Which is equivalent to doing it with `fold`:
    /// let folded: i32 = (1..10).fold(0, |acc, e| acc + e);
    /// assert_eq!(reduced, folded);
    /// ```
    #[inline]
    #[stable(feature = "iterator_fold_self", since = "1.51.0")]
    fn reduce<F>(mut self, f: F) -> Option<Self::Item>
    where
        Self: Sized,
        F: FnMut(Self::Item, Self::Item) -> Self::Item,
    {
        let first = self.next()?;
        Some(self.fold(first, f))
    }

    /// 通過反覆應用歸約操作將元素歸約為單一元素。如果閉包回傳失敗，失敗立即傳播回呼叫者。
    ///
    /// 此方法的回傳型別取決於閉包的回傳型別。如果閉包回傳 `Result<Self::Item, E>`，
    /// 則此函式將回傳 `Result<Option<Self::Item>, E>`。
    /// 如果閉包回傳 `Option<Self::Item>`，則此函式將回傳 `Option<Option<Self::Item>>`。
    ///
    /// 在空迭代器上呼叫時，此函式將根據提供的閉包型別回傳 `Some(None)` 或 `Ok(None)`。
    ///
    /// 對於至少有一個元素的迭代器，這本質上與以迭代器的第一個元素作為初始累加器值呼叫 [`try_fold()`][try_fold] 相同。
    ///
    /// [`try_fold()`]: Iterator::try_fold
    ///
    /// # 範例
    ///
    /// 安全地計算一系列數字的和：
    ///
    /// ```
    /// #![feature(iterator_try_reduce)]
    ///
    /// let numbers: Vec<usize> = vec![10, 20, 5, 23, 0];
    /// let sum = numbers.into_iter().try_reduce(|x, y| x.checked_add(y));
    /// assert_eq!(sum, Some(Some(58)));
    /// ```
    ///
    /// 確定歸約何時短路：
    ///
    /// ```
    /// #![feature(iterator_try_reduce)]
    ///
    /// let numbers = vec![1, 2, 3, usize::MAX, 4, 5];
    /// let sum = numbers.into_iter().try_reduce(|x, y| x.checked_add(y));
    /// assert_eq!(sum, None);
    /// ```
    ///
    /// 確定因為沒有元素而未執行歸約：
    ///
    /// ```
    /// #![feature(iterator_try_reduce)]
    ///
    /// let numbers: Vec<usize> = Vec::new();
    /// let sum = numbers.into_iter().try_reduce(|x, y| x.checked_add(y));
    /// assert_eq!(sum, Some(None));
    /// ```
    ///
    /// 使用 [`Result`] 而非 [`Option`]：
    ///
    /// ```
    /// #![feature(iterator_try_reduce)]
    ///
    /// let numbers = vec!["1", "2", "3", "4", "5"];
    /// let max: Result<Option<_>, <usize as std::str::FromStr>::Err> =
    ///     numbers.into_iter().try_reduce(|x, y| {
    ///         if x.parse::<usize>()? > y.parse::<usize>()? { Ok(x) } else { Ok(y) }
    ///     });
    /// assert_eq!(max, Ok(Some("5")));
    /// ```
    #[inline]
    #[unstable(feature = "iterator_try_reduce", issue = "87053")]
    fn try_reduce<R>(
        &mut self,
        f: impl FnMut(Self::Item, Self::Item) -> R,
    ) -> ChangeOutputType<R, Option<R::Output>>
    where
        Self: Sized,
        R: Try<Output = Self::Item, Residual: Residual<Option<Self::Item>>>,
    {
        let first = match self.next() {
            Some(i) => i,
            None => return Try::from_output(None),
        };

        match self.try_fold(first, f).branch() {
            ControlFlow::Break(r) => FromResidual::from_residual(r),
            ControlFlow::Continue(i) => Try::from_output(Some(i)),
        }
    }

    /// 測試迭代器的每個元素是否匹配一個謂詞。
    ///
    /// `all()` 接受一個回傳 `true` 或 `false` 的閉包。它將此閉包應用於迭代器的每個元素，
    /// 如果它們都回傳 `true`，那麼 `all()` 也回傳 `true`。如果任何一個回傳 `false`，它回傳 `false`。
    ///
    /// `all()` 是短路的；換句話說，一旦找到 `false`，它就會停止處理，因為無論如何結果也將是 `false`。
    ///
    /// 空迭代器回傳 `true`。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// assert!(a.into_iter().all(|x| x > 0));
    ///
    /// assert!(!a.into_iter().all(|x| x > 2));
    /// ```
    ///
    /// 在第一個 `false` 時停止：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter();
    ///
    /// assert!(!iter.all(|x| x != 2));
    ///
    /// // we can still use `iter`, as there are more elements.
    /// assert_eq!(iter.next(), Some(3));
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn all<F>(&mut self, f: F) -> bool
    where
        Self: Sized,
        F: FnMut(Self::Item) -> bool,
    {
        #[inline]
        fn check<T>(mut f: impl FnMut(T) -> bool) -> impl FnMut((), T) -> ControlFlow<()> {
            move |(), x| {
                if f(x) { ControlFlow::Continue(()) } else { ControlFlow::Break(()) }
            }
        }
        self.try_fold((), check(f)) == ControlFlow::Continue(())
    }

    /// 測試迭代器是否有任何元素匹配一個謂詞。
    ///
    /// `any()` 接受一個回傳 `true` 或 `false` 的閉包。它將此閉包應用於迭代器的每個元素，
    /// 如果任何一個回傳 `true`，那麼 `any()` 也回傳 `true`。如果它們都回傳 `false`，它回傳 `false`。
    ///
    /// `any()` 是短路的；換句話說，一旦找到 `true`，它就會停止處理，因為無論如何結果也將是 `true`。
    ///
    /// 空迭代器回傳 `false`。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// assert!(a.into_iter().any(|x| x > 0));
    ///
    /// assert!(!a.into_iter().any(|x| x > 5));
    /// ```
    ///
    /// 在第一個 `true` 時停止：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter();
    ///
    /// assert!(iter.any(|x| x != 2));
    ///
    /// // we can still use `iter`, as there are more elements.
    /// assert_eq!(iter.next(), Some(2));
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn any<F>(&mut self, f: F) -> bool
    where
        Self: Sized,
        F: FnMut(Self::Item) -> bool,
    {
        #[inline]
        fn check<T>(mut f: impl FnMut(T) -> bool) -> impl FnMut((), T) -> ControlFlow<()> {
            move |(), x| {
                if f(x) { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
            }
        }

        self.try_fold((), check(f)) == ControlFlow::Break(())
    }

    /// 搜尋迭代器中滿足謂詞的元素。
    ///
    /// `find()` 接受一個回傳 `true` 或 `false` 的閉包。它將此閉包應用於迭代器的每個元素，
    /// 如果任何一個回傳 `true`，則 `find()` 回傳 [`Some(element)`]。如果它們都回傳 `false`，
    /// 它回傳 [`None`]。
    ///
    /// `find()` 是短路的；換句話說，一旦閉包回傳 `true`，它就會停止處理。
    ///
    /// 由於 `find()` 接受引用，而許多迭代器在引用上迭代，這會導致一個可能令人困惑的情況，
    /// 其中引數是雙重引用。您可以在下面的範例中看到這個效果，帶有 `&&x`。
    ///
    /// 如果您需要元素的索引，請參閱 [`position()`][position]。
    ///
    /// [`Some(element)`]: Some
    /// [`position()`]: Iterator::position
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// assert_eq!(a.into_iter().find(|&x| x == 2), Some(2));
    /// assert_eq!(a.into_iter().find(|&x| x == 5), None);
    /// ```
    ///
    /// 在引用上迭代：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// // `iter()` yields references i.e. `&i32` and `find()` takes a
    /// // reference to each element.
    /// assert_eq!(a.iter().find(|&&x| x == 2), Some(&2));
    /// assert_eq!(a.iter().find(|&&x| x == 5), None);
    /// ```
    ///
    /// 在第一個 `true` 時停止：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter();
    ///
    /// assert_eq!(iter.find(|&x| x == 2), Some(2));
    ///
    /// // we can still use `iter`, as there are more elements.
    /// assert_eq!(iter.next(), Some(3));
    /// ```
    ///
    /// 注意，`iter.find(f)` 等價於 `iter.filter(f).next()`。
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn find<P>(&mut self, predicate: P) -> Option<Self::Item>
    where
        Self: Sized,
        P: FnMut(&Self::Item) -> bool,
    {
        #[inline]
        fn check<T>(mut predicate: impl FnMut(&T) -> bool) -> impl FnMut((), T) -> ControlFlow<T> {
            move |(), x| {
                if predicate(&x) { ControlFlow::Break(x) } else { ControlFlow::Continue(()) }
            }
        }

        self.try_fold((), check(predicate)).break_value()
    }

    /// 對迭代器的元素應用函式並回傳第一個非 none 的結果。
    ///
    /// `iter.find_map(f)` 等價於 `iter.filter_map(f).next()`。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = ["lol", "NaN", "2", "5"];
    ///
    /// let first_number = a.iter().find_map(|s| s.parse().ok());
    ///
    /// assert_eq!(first_number, Some(2));
    /// ```
    #[inline]
    #[stable(feature = "iterator_find_map", since = "1.30.0")]
    fn find_map<B, F>(&mut self, f: F) -> Option<B>
    where
        Self: Sized,
        F: FnMut(Self::Item) -> Option<B>,
    {
        #[inline]
        fn check<T, B>(mut f: impl FnMut(T) -> Option<B>) -> impl FnMut((), T) -> ControlFlow<B> {
            move |(), x| match f(x) {
                Some(x) => ControlFlow::Break(x),
                None => ControlFlow::Continue(()),
            }
        }

        self.try_fold((), check(f)).break_value()
    }

    /// 對迭代器的元素應用函式並回傳第一個 true 結果或第一個錯誤。
    ///
    /// 此方法的回傳型別取決於閉包的回傳型別。如果您從閉包回傳 `Result<bool, E>`，
    /// 您將獲得 `Result<Option<Self::Item>, E>`。
    /// 如果您從閉包回傳 `Option<bool>`，您將獲得 `Option<Option<Self::Item>>`。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(try_find)]
    ///
    /// let a = ["1", "2", "lol", "NaN", "5"];
    ///
    /// let is_my_num = |s: &str, search: i32| -> Result<bool, std::num::ParseIntError> {
    ///     Ok(s.parse::<i32>()? == search)
    /// };
    ///
    /// let result = a.into_iter().try_find(|&s| is_my_num(s, 2));
    /// assert_eq!(result, Ok(Some("2")));
    ///
    /// let result = a.into_iter().try_find(|&s| is_my_num(s, 5));
    /// assert!(result.is_err());
    /// ```
    ///
    /// 這也支持其他實作了 [`Try`] 的型別，不僅僅是 [`Result`]。
    ///
    /// ```
    /// #![feature(try_find)]
    ///
    /// use std::num::NonZero;
    ///
    /// let a = [3, 5, 7, 4, 9, 0, 11u32];
    /// let result = a.into_iter().try_find(|&x| NonZero::new(x).map(|y| y.is_power_of_two()));
    /// assert_eq!(result, Some(Some(4)));
    /// let result = a.into_iter().take(3).try_find(|&x| NonZero::new(x).map(|y| y.is_power_of_two()));
    /// assert_eq!(result, Some(None));
    /// let result = a.into_iter().rev().try_find(|&x| NonZero::new(x).map(|y| y.is_power_of_two()));
    /// assert_eq!(result, None);
    /// ```
    #[inline]
    #[unstable(feature = "try_find", issue = "63178")]
    fn try_find<R>(
        &mut self,
        f: impl FnMut(&Self::Item) -> R,
    ) -> ChangeOutputType<R, Option<Self::Item>>
    where
        Self: Sized,
        R: Try<Output = bool, Residual: Residual<Option<Self::Item>>>,
    {
        #[inline]
        fn check<I, V, R>(
            mut f: impl FnMut(&I) -> V,
        ) -> impl FnMut((), I) -> ControlFlow<R::TryType>
        where
            V: Try<Output = bool, Residual = R>,
            R: Residual<Option<I>>,
        {
            move |(), x| match f(&x).branch() {
                ControlFlow::Continue(false) => ControlFlow::Continue(()),
                ControlFlow::Continue(true) => ControlFlow::Break(Try::from_output(Some(x))),
                ControlFlow::Break(r) => ControlFlow::Break(FromResidual::from_residual(r)),
            }
        }

        match self.try_fold((), check(f)) {
            ControlFlow::Break(x) => x,
            ControlFlow::Continue(()) => Try::from_output(None),
        }
    }

    /// 在迭代器中搜尋元素，回傳其索引。
    ///
    /// `position()` 接受一個回傳 `true` 或 `false` 的閉包。它將此閉包應用於迭代器的每個元素，
    /// 如果其中一個回傳 `true`，則 `position()` 回傳 [`Some(index)`]。如果所有都回傳 `false`，
    /// 它回傳 [`None`]。
    ///
    /// `position()` 是短路的；換句話說，一旦找到 `true`，它就會停止處理。
    ///
    /// # 溢位行為
    ///
    /// 此方法不防止溢位，因此如果有超過 [`usize::MAX`] 個不匹配的元素，
    /// 它要麼產生錯誤的結果，要麼 panic。如果啟用了溢位檢查，保證會 panic。
    ///
    /// # Panics
    ///
    /// 如果迭代器有超過 `usize::MAX` 個不匹配的元素，此函式可能會 panic。
    ///
    /// [`Some(index)`]: Some
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// assert_eq!(a.into_iter().position(|x| x == 2), Some(1));
    ///
    /// assert_eq!(a.into_iter().position(|x| x == 5), None);
    /// ```
    ///
    /// 在第一個 `true` 時停止：
    ///
    /// ```
    /// let a = [1, 2, 3, 4];
    ///
    /// let mut iter = a.into_iter();
    ///
    /// assert_eq!(iter.position(|x| x >= 2), Some(1));
    ///
    /// // we can still use `iter`, as there are more elements.
    /// assert_eq!(iter.next(), Some(3));
    ///
    /// // The returned index depends on iterator state
    /// assert_eq!(iter.position(|x| x == 4), Some(0));
    ///
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn position<P>(&mut self, predicate: P) -> Option<usize>
    where
        Self: Sized,
        P: FnMut(Self::Item) -> bool,
    {
        #[inline]
        fn check<'a, T>(
            mut predicate: impl FnMut(T) -> bool + 'a,
            acc: &'a mut usize,
        ) -> impl FnMut((), T) -> ControlFlow<usize, ()> + 'a {
            #[rustc_inherit_overflow_checks]
            move |_, x| {
                if predicate(x) {
                    ControlFlow::Break(*acc)
                } else {
                    *acc += 1;
                    ControlFlow::Continue(())
                }
            }
        }

        let mut acc = 0;
        self.try_fold((), check(predicate, &mut acc)).break_value()
    }

    /// 從右側搜尋迭代器中的元素，回傳其索引。
    ///
    /// `rposition()` 接受一個回傳 `true` 或 `false` 的閉包。它將此閉包應用於迭代器的每個元素，
    /// 從末尾開始，如果其中一個回傳 `true`，則 `rposition()` 回傳 [`Some(index)`]。
    /// 如果所有都回傳 `false`，它回傳 [`None`]。
    ///
    /// `rposition()` 是短路的；換句話說，一旦找到 `true`，它就會停止處理。
    ///
    /// [`Some(index)`]: Some
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// assert_eq!(a.into_iter().rposition(|x| x == 3), Some(2));
    ///
    /// assert_eq!(a.into_iter().rposition(|x| x == 5), None);
    /// ```
    ///
    /// 在第一個 `true` 時停止：
    ///
    /// ```
    /// let a = [-1, 2, 3, 4];
    ///
    /// let mut iter = a.into_iter();
    ///
    /// assert_eq!(iter.rposition(|x| x >= 2), Some(3));
    ///
    /// // we can still use `iter`, as there are more elements.
    /// assert_eq!(iter.next(), Some(-1));
    /// assert_eq!(iter.next_back(), Some(3));
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn rposition<P>(&mut self, predicate: P) -> Option<usize>
    where
        P: FnMut(Self::Item) -> bool,
        Self: Sized + ExactSizeIterator + DoubleEndedIterator,
    {
        // No need for an overflow check here, because `ExactSizeIterator`
        // implies that the number of elements fits into a `usize`.
        #[inline]
        fn check<T>(
            mut predicate: impl FnMut(T) -> bool,
        ) -> impl FnMut(usize, T) -> ControlFlow<usize, usize> {
            move |i, x| {
                let i = i - 1;
                if predicate(x) { ControlFlow::Break(i) } else { ControlFlow::Continue(i) }
            }
        }

        let n = self.len();
        self.try_rfold(n, check(predicate)).break_value()
    }

    /// 回傳迭代器的最大元素。
    ///
    /// 如果幾個元素同等最大，則回傳最後一個元素。如果迭代器為空，則回傳 [`None`]。
    ///
    /// 注意，[`f32`]/[`f64`] 由於 NaN 不可比較而未實作 [`Ord`]。
    /// 您可以使用 [`Iterator::reduce`] 來解決這個問題：
    /// ```
    /// assert_eq!(
    ///     [2.4, f32::NAN, 1.3]
    ///         .into_iter()
    ///         .reduce(f32::max)
    ///         .unwrap_or(0.),
    ///     2.4
    /// );
    /// ```
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// let b: [u32; 0] = [];
    ///
    /// assert_eq!(a.into_iter().max(), Some(3));
    /// assert_eq!(b.into_iter().max(), None);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn max(self) -> Option<Self::Item>
    where
        Self: Sized,
        Self::Item: Ord,
    {
        self.max_by(Ord::cmp)
    }

    /// 回傳迭代器的最小元素。
    ///
    /// 如果幾個元素同等最小，則回傳第一個元素。如果迭代器為空，則回傳 [`None`]。
    ///
    /// 注意，[`f32`]/[`f64`] 由於 NaN 不可比較而未實作 [`Ord`]。
    /// 您可以使用 [`Iterator::reduce`] 來解決這個問題：
    /// ```
    /// assert_eq!(
    ///     [2.4, f32::NAN, 1.3]
    ///         .into_iter()
    ///         .reduce(f32::min)
    ///         .unwrap_or(0.),
    ///     1.3
    /// );
    /// ```
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// let b: [u32; 0] = [];
    ///
    /// assert_eq!(a.into_iter().min(), Some(1));
    /// assert_eq!(b.into_iter().min(), None);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn min(self) -> Option<Self::Item>
    where
        Self: Sized,
        Self::Item: Ord,
    {
        self.min_by(Ord::cmp)
    }

    /// 回傳從指定函式得到最大值的元素。
    ///
    /// 如果幾個元素同等最大，則回傳最後一個元素。如果迭代器為空，則回傳 [`None`]。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [-3_i32, 0, 1, 5, -10];
    /// assert_eq!(a.into_iter().max_by_key(|x| x.abs()).unwrap(), -10);
    /// ```
    #[inline]
    #[stable(feature = "iter_cmp_by_key", since = "1.6.0")]
    fn max_by_key<B: Ord, F>(self, f: F) -> Option<Self::Item>
    where
        Self: Sized,
        F: FnMut(&Self::Item) -> B,
    {
        #[inline]
        fn key<T, B>(mut f: impl FnMut(&T) -> B) -> impl FnMut(T) -> (B, T) {
            move |x| (f(&x), x)
        }

        #[inline]
        fn compare<T, B: Ord>((x_p, _): &(B, T), (y_p, _): &(B, T)) -> Ordering {
            x_p.cmp(y_p)
        }

        let (_, x) = self.map(key(f)).max_by(compare)?;
        Some(x)
    }

    /// 回傳關於指定比較函式具有最大值的元素。
    ///
    /// 如果幾個元素同等最大，則回傳最後一個元素。如果迭代器為空，則回傳 [`None`]。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [-3_i32, 0, 1, 5, -10];
    /// assert_eq!(a.into_iter().max_by(|x, y| x.cmp(y)).unwrap(), 5);
    /// ```
    #[inline]
    #[stable(feature = "iter_max_by", since = "1.15.0")]
    fn max_by<F>(self, compare: F) -> Option<Self::Item>
    where
        Self: Sized,
        F: FnMut(&Self::Item, &Self::Item) -> Ordering,
    {
        #[inline]
        fn fold<T>(mut compare: impl FnMut(&T, &T) -> Ordering) -> impl FnMut(T, T) -> T {
            move |x, y| cmp::max_by(x, y, &mut compare)
        }

        self.reduce(fold(compare))
    }

    /// 回傳從指定函式得到最小值的元素。
    ///
    /// 如果幾個元素同等最小，則回傳第一個元素。如果迭代器為空，則回傳 [`None`]。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [-3_i32, 0, 1, 5, -10];
    /// assert_eq!(a.into_iter().min_by_key(|x| x.abs()).unwrap(), 0);
    /// ```
    #[inline]
    #[stable(feature = "iter_cmp_by_key", since = "1.6.0")]
    fn min_by_key<B: Ord, F>(self, f: F) -> Option<Self::Item>
    where
        Self: Sized,
        F: FnMut(&Self::Item) -> B,
    {
        #[inline]
        fn key<T, B>(mut f: impl FnMut(&T) -> B) -> impl FnMut(T) -> (B, T) {
            move |x| (f(&x), x)
        }

        #[inline]
        fn compare<T, B: Ord>((x_p, _): &(B, T), (y_p, _): &(B, T)) -> Ordering {
            x_p.cmp(y_p)
        }

        let (_, x) = self.map(key(f)).min_by(compare)?;
        Some(x)
    }

    /// 回傳關於指定比較函式具有最小值的元素。
    ///
    /// 如果幾個元素同等最小，則回傳第一個元素。如果迭代器為空，則回傳 [`None`]。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [-3_i32, 0, 1, 5, -10];
    /// assert_eq!(a.into_iter().min_by(|x, y| x.cmp(y)).unwrap(), -10);
    /// ```
    #[inline]
    #[stable(feature = "iter_min_by", since = "1.15.0")]
    fn min_by<F>(self, compare: F) -> Option<Self::Item>
    where
        Self: Sized,
        F: FnMut(&Self::Item, &Self::Item) -> Ordering,
    {
        #[inline]
        fn fold<T>(mut compare: impl FnMut(&T, &T) -> Ordering) -> impl FnMut(T, T) -> T {
            move |x, y| cmp::min_by(x, y, &mut compare)
        }

        self.reduce(fold(compare))
    }

    /// 反轉迭代器的方向。
    ///
    /// 通常，迭代器從左到右迭代。使用 `rev()` 之後，迭代器將改為從右到左迭代。
    ///
    /// 只有在迭代器有末尾的情況下才能這樣做，所以 `rev()` 只適用於 [`DoubleEndedIterator`]。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter().rev();
    ///
    /// assert_eq!(iter.next(), Some(3));
    /// assert_eq!(iter.next(), Some(2));
    /// assert_eq!(iter.next(), Some(1));
    ///
    /// assert_eq!(iter.next(), None);
    /// ```
    #[inline]
    #[doc(alias = "reverse")]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn rev(self) -> Rev<Self>
    where
        Self: Sized + DoubleEndedIterator,
    {
        Rev::new(self)
    }

    /// 將配對的迭代器轉換為一對容器。
    ///
    /// `unzip()` 消費整個配對的迭代器，產生兩個集合：一個來自配對的左側元素，一個來自右側元素。
    ///
    /// 在某種意義上，此函式是 [`zip`][zip] 的反面。
    ///
    /// [`zip`]: Iterator::zip
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [(1, 2), (3, 4), (5, 6)];
    ///
    /// let (left, right): (Vec<_>, Vec<_>) = a.into_iter().unzip();
    ///
    /// assert_eq!(left, [1, 3, 5]);
    /// assert_eq!(right, [2, 4, 6]);
    ///
    /// // you can also unzip multiple nested tuples at once
    /// let a = [(1, (2, 3)), (4, (5, 6))];
    ///
    /// let (x, (y, z)): (Vec<_>, (Vec<_>, Vec<_>)) = a.into_iter().unzip();
    /// assert_eq!(x, [1, 4]);
    /// assert_eq!(y, [2, 5]);
    /// assert_eq!(z, [3, 6]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn unzip<A, B, FromA, FromB>(self) -> (FromA, FromB)
    where
        FromA: Default + Extend<A>,
        FromB: Default + Extend<B>,
        Self: Sized + Iterator<Item = (A, B)>,
    {
        let mut unzipped: (FromA, FromB) = Default::default();
        unzipped.extend(self);
        unzipped
    }

    /// 建立一個複製其所有元素的迭代器。
    ///
    /// 當您有一個 `&T` 的迭代器但需要 `T` 的迭代器時，這很有用。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let v_copied: Vec<_> = a.iter().copied().collect();
    ///
    /// // copied is the same as .map(|&x| x)
    /// let v_map: Vec<_> = a.iter().map(|&x| x).collect();
    ///
    /// assert_eq!(v_copied, [1, 2, 3]);
    /// assert_eq!(v_map, [1, 2, 3]);
    /// ```
    #[stable(feature = "iter_copied", since = "1.36.0")]
    #[rustc_diagnostic_item = "iter_copied"]
    fn copied<'a, T>(self) -> Copied<Self>
    where
        T: Copy + 'a,
        Self: Sized + Iterator<Item = &'a T>,
    {
        Copied::new(self)
    }

    /// 建立一個 [`clone`][clone] 其所有元素的迭代器。
    ///
    /// 當您有一個 `&T` 的迭代器但需要 `T` 的迭代器時，這很有用。
    ///
    /// 對於 `clone` 方法實際上是否被呼叫*或*被最佳化掉，沒有任何保證。因此程式碼不應依賴其中任何一個。
    ///
    /// [`clone`]: Clone::clone
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let v_cloned: Vec<_> = a.iter().cloned().collect();
    ///
    /// // cloned is the same as .map(|&x| x), for integers
    /// let v_map: Vec<_> = a.iter().map(|&x| x).collect();
    ///
    /// assert_eq!(v_cloned, [1, 2, 3]);
    /// assert_eq!(v_map, [1, 2, 3]);
    /// ```
    ///
    /// 為了獲得最佳效能，請嘗試晚些時候克隆：
    ///
    /// ```
    /// let a = [vec![0_u8, 1, 2], vec![3, 4], vec![23]];
    /// // don't do this:
    /// let slower: Vec<_> = a.iter().cloned().filter(|s| s.len() == 1).collect();
    /// assert_eq!(&[vec![23]], &slower[..]);
    /// // instead call `cloned` late
    /// let faster: Vec<_> = a.iter().filter(|s| s.len() == 1).cloned().collect();
    /// assert_eq!(&[vec![23]], &faster[..]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "iter_cloned"]
    fn cloned<'a, T>(self) -> Cloned<Self>
    where
        T: Clone + 'a,
        Self: Sized + Iterator<Item = &'a T>,
    {
        Cloned::new(self)
    }

    /// 無限重複迭代器。
    ///
    /// 不是在 [`None`] 時停止，迭代器將改為從頭再次開始。再次迭代後，它將再次從頭開始。
    /// 又再次。又再次。永遠。注意，如果原始迭代器為空，則結果迭代器也將為空。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    ///
    /// let mut iter = a.into_iter().cycle();
    ///
    /// loop {
    ///     assert_eq!(iter.next(), Some(1));
    ///     assert_eq!(iter.next(), Some(2));
    ///     assert_eq!(iter.next(), Some(3));
    /// #   break;
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    fn cycle(self) -> Cycle<Self>
    where
        Self: Sized + Clone,
    {
        Cycle::new(self)
    }

    /// 回傳一次迭代 `N` 個元素的迭代器。
    ///
    /// 區塊不重疊。如果 `N` 不整除迭代器的長度，則最後最多 `N-1` 個元素將被省略，
    /// 可以從迭代器的 [`.into_remainder()`][ArrayChunks::into_remainder] 函式取得。
    ///
    /// # Panics
    ///
    /// 如果 `N` 為零則 panic。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// #![feature(iter_array_chunks)]
    ///
    /// let mut iter = "lorem".chars().array_chunks();
    /// assert_eq!(iter.next(), Some(['l', 'o']));
    /// assert_eq!(iter.next(), Some(['r', 'e']));
    /// assert_eq!(iter.next(), None);
    /// assert_eq!(iter.into_remainder().as_slice(), &['m']);
    /// ```
    ///
    /// ```
    /// #![feature(iter_array_chunks)]
    ///
    /// let data = [1, 1, 2, -2, 6, 0, 3, 1];
    /// //          ^-----^  ^------^
    /// for [x, y, z] in data.iter().array_chunks() {
    ///     assert_eq!(x + y + z, 4);
    /// }
    /// ```
    #[track_caller]
    #[unstable(feature = "iter_array_chunks", issue = "100450")]
    fn array_chunks<const N: usize>(self) -> ArrayChunks<Self, N>
    where
        Self: Sized,
    {
        ArrayChunks::new(self)
    }

    /// 對迭代器的元素求和。
    ///
    /// 取每個元素，將它們相加，並回傳結果。
    ///
    /// 空迭代器回傳型別的*加法單位元*（「零」），對整數是 `0`，對浮點數是 `-0.0`。
    ///
    /// `sum()` 可用於對任何實作了 [`Sum`][`core::iter::Sum`] 的型別求和，
    /// 包括 [`Option`][`Option::sum`] 和 [`Result`][`Result::sum`]。
    ///
    /// # Panics
    ///
    /// 當呼叫 `sum()` 且回傳原始整數型別時，如果計算溢位且啟用了溢位檢查，此方法將 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// let sum: i32 = a.iter().sum();
    ///
    /// assert_eq!(sum, 6);
    ///
    /// let b: Vec<f32> = vec![];
    /// let sum: f32 = b.iter().sum();
    /// assert_eq!(sum, -0.0_f32);
    /// ```
    #[stable(feature = "iter_arith", since = "1.11.0")]
    fn sum<S>(self) -> S
    where
        Self: Sized,
        S: Sum<Self::Item>,
    {
        Sum::sum(self)
    }

    /// 迭代整個迭代器，將所有元素相乘。
    ///
    /// 空迭代器回傳該型別的乘法單位元（一）。
    ///
    /// `product()` 可用於對任何實作了 [`Product`][`core::iter::Product`] 的型別求積，
    /// 包括 [`Option`][`Option::product`] 和 [`Result`][`Result::product`]。
    ///
    /// # Panics
    ///
    /// 當呼叫 `product()` 且回傳原始整數型別時，如果計算溢位且啟用了溢位檢查，此方法將 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// fn factorial(n: u32) -> u32 {
    ///     (1..=n).product()
    /// }
    /// assert_eq!(factorial(0), 1);
    /// assert_eq!(factorial(1), 1);
    /// assert_eq!(factorial(5), 120);
    /// ```
    #[stable(feature = "iter_arith", since = "1.11.0")]
    fn product<P>(self) -> P
    where
        Self: Sized,
        P: Product<Self::Item>,
    {
        Product::product(self)
    }

    /// [按字典序](Ord#lexicographical-comparison)比較此 [`Iterator`] 的元素與另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::cmp::Ordering;
    ///
    /// assert_eq!([1].iter().cmp([1].iter()), Ordering::Equal);
    /// assert_eq!([1].iter().cmp([1, 2].iter()), Ordering::Less);
    /// assert_eq!([1, 2].iter().cmp([1].iter()), Ordering::Greater);
    /// ```
    #[stable(feature = "iter_order", since = "1.5.0")]
    fn cmp<I>(self, other: I) -> Ordering
    where
        I: IntoIterator<Item = Self::Item>,
        Self::Item: Ord,
        Self: Sized,
    {
        self.cmp_by(other, |x, y| x.cmp(&y))
    }

    /// [按字典序](Ord#lexicographical-comparison)根據指定的比較函式比較此 [`Iterator`] 的元素與另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(iter_order_by)]
    ///
    /// use std::cmp::Ordering;
    ///
    /// let xs = [1, 2, 3, 4];
    /// let ys = [1, 4, 9, 16];
    ///
    /// assert_eq!(xs.into_iter().cmp_by(ys, |x, y| x.cmp(&y)), Ordering::Less);
    /// assert_eq!(xs.into_iter().cmp_by(ys, |x, y| (x * x).cmp(&y)), Ordering::Equal);
    /// assert_eq!(xs.into_iter().cmp_by(ys, |x, y| (2 * x).cmp(&y)), Ordering::Greater);
    /// ```
    #[unstable(feature = "iter_order_by", issue = "64295")]
    fn cmp_by<I, F>(self, other: I, cmp: F) -> Ordering
    where
        Self: Sized,
        I: IntoIterator,
        F: FnMut(Self::Item, I::Item) -> Ordering,
    {
        #[inline]
        fn compare<X, Y, F>(mut cmp: F) -> impl FnMut(X, Y) -> ControlFlow<Ordering>
        where
            F: FnMut(X, Y) -> Ordering,
        {
            move |x, y| match cmp(x, y) {
                Ordering::Equal => ControlFlow::Continue(()),
                non_eq => ControlFlow::Break(non_eq),
            }
        }

        match iter_compare(self, other.into_iter(), compare(cmp)) {
            ControlFlow::Continue(ord) => ord,
            ControlFlow::Break(ord) => ord,
        }
    }

    /// [按字典序](Ord#lexicographical-comparison)比較此 [`Iterator`] 的 [`PartialOrd`] 元素與另一個的元素。
    /// 比較工作類似於短路求值，在不比較剩餘元素的情況下回傳結果。
    /// 一旦可以確定順序，求值就會停止並回傳結果。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::cmp::Ordering;
    ///
    /// assert_eq!([1.].iter().partial_cmp([1.].iter()), Some(Ordering::Equal));
    /// assert_eq!([1.].iter().partial_cmp([1., 2.].iter()), Some(Ordering::Less));
    /// assert_eq!([1., 2.].iter().partial_cmp([1.].iter()), Some(Ordering::Greater));
    /// ```
    ///
    /// 對於浮點數，NaN 沒有全序，比較時將得到 `None`：
    ///
    /// ```
    /// assert_eq!([f64::NAN].iter().partial_cmp([1.].iter()), None);
    /// ```
    ///
    /// 結果由求值順序決定。
    ///
    /// ```
    /// use std::cmp::Ordering;
    ///
    /// assert_eq!([1.0, f64::NAN].iter().partial_cmp([2.0, f64::NAN].iter()), Some(Ordering::Less));
    /// assert_eq!([2.0, f64::NAN].iter().partial_cmp([1.0, f64::NAN].iter()), Some(Ordering::Greater));
    /// assert_eq!([f64::NAN, 1.0].iter().partial_cmp([f64::NAN, 2.0].iter()), None);
    /// ```
    ///
    #[stable(feature = "iter_order", since = "1.5.0")]
    fn partial_cmp<I>(self, other: I) -> Option<Ordering>
    where
        I: IntoIterator,
        Self::Item: PartialOrd<I::Item>,
        Self: Sized,
    {
        self.partial_cmp_by(other, |x, y| x.partial_cmp(&y))
    }

    /// [按字典序](Ord#lexicographical-comparison)根據指定的比較函式比較此 [`Iterator`] 的元素與另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(iter_order_by)]
    ///
    /// use std::cmp::Ordering;
    ///
    /// let xs = [1.0, 2.0, 3.0, 4.0];
    /// let ys = [1.0, 4.0, 9.0, 16.0];
    ///
    /// assert_eq!(
    ///     xs.iter().partial_cmp_by(ys, |x, y| x.partial_cmp(&y)),
    ///     Some(Ordering::Less)
    /// );
    /// assert_eq!(
    ///     xs.iter().partial_cmp_by(ys, |x, y| (x * x).partial_cmp(&y)),
    ///     Some(Ordering::Equal)
    /// );
    /// assert_eq!(
    ///     xs.iter().partial_cmp_by(ys, |x, y| (2.0 * x).partial_cmp(&y)),
    ///     Some(Ordering::Greater)
    /// );
    /// ```
    #[unstable(feature = "iter_order_by", issue = "64295")]
    fn partial_cmp_by<I, F>(self, other: I, partial_cmp: F) -> Option<Ordering>
    where
        Self: Sized,
        I: IntoIterator,
        F: FnMut(Self::Item, I::Item) -> Option<Ordering>,
    {
        #[inline]
        fn compare<X, Y, F>(mut partial_cmp: F) -> impl FnMut(X, Y) -> ControlFlow<Option<Ordering>>
        where
            F: FnMut(X, Y) -> Option<Ordering>,
        {
            move |x, y| match partial_cmp(x, y) {
                Some(Ordering::Equal) => ControlFlow::Continue(()),
                non_eq => ControlFlow::Break(non_eq),
            }
        }

        match iter_compare(self, other.into_iter(), compare(partial_cmp)) {
            ControlFlow::Continue(ord) => Some(ord),
            ControlFlow::Break(ord) => ord,
        }
    }

    /// 確定此 [`Iterator`] 的元素是否等於另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!([1].iter().eq([1].iter()), true);
    /// assert_eq!([1].iter().eq([1, 2].iter()), false);
    /// ```
    #[stable(feature = "iter_order", since = "1.5.0")]
    fn eq<I>(self, other: I) -> bool
    where
        I: IntoIterator,
        Self::Item: PartialEq<I::Item>,
        Self: Sized,
    {
        self.eq_by(other, |x, y| x == y)
    }

    /// 根據指定的相等函式確定此 [`Iterator`] 的元素是否等於另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(iter_order_by)]
    ///
    /// let xs = [1, 2, 3, 4];
    /// let ys = [1, 4, 9, 16];
    ///
    /// assert!(xs.iter().eq_by(ys, |x, y| x * x == y));
    /// ```
    #[unstable(feature = "iter_order_by", issue = "64295")]
    fn eq_by<I, F>(self, other: I, eq: F) -> bool
    where
        Self: Sized,
        I: IntoIterator,
        F: FnMut(Self::Item, I::Item) -> bool,
    {
        #[inline]
        fn compare<X, Y, F>(mut eq: F) -> impl FnMut(X, Y) -> ControlFlow<()>
        where
            F: FnMut(X, Y) -> bool,
        {
            move |x, y| {
                if eq(x, y) { ControlFlow::Continue(()) } else { ControlFlow::Break(()) }
            }
        }

        SpecIterEq::spec_iter_eq(self, other.into_iter(), compare(eq))
    }

    /// 確定此 [`Iterator`] 的元素是否不等於另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!([1].iter().ne([1].iter()), false);
    /// assert_eq!([1].iter().ne([1, 2].iter()), true);
    /// ```
    #[stable(feature = "iter_order", since = "1.5.0")]
    fn ne<I>(self, other: I) -> bool
    where
        I: IntoIterator,
        Self::Item: PartialEq<I::Item>,
        Self: Sized,
    {
        !self.eq(other)
    }

    /// 確定此 [`Iterator`] 的元素是否[按字典序](Ord#lexicographical-comparison)小於另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!([1].iter().lt([1].iter()), false);
    /// assert_eq!([1].iter().lt([1, 2].iter()), true);
    /// assert_eq!([1, 2].iter().lt([1].iter()), false);
    /// assert_eq!([1, 2].iter().lt([1, 2].iter()), false);
    /// ```
    #[stable(feature = "iter_order", since = "1.5.0")]
    fn lt<I>(self, other: I) -> bool
    where
        I: IntoIterator,
        Self::Item: PartialOrd<I::Item>,
        Self: Sized,
    {
        self.partial_cmp(other) == Some(Ordering::Less)
    }

    /// 確定此 [`Iterator`] 的元素是否[按字典序](Ord#lexicographical-comparison)小於或等於另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!([1].iter().le([1].iter()), true);
    /// assert_eq!([1].iter().le([1, 2].iter()), true);
    /// assert_eq!([1, 2].iter().le([1].iter()), false);
    /// assert_eq!([1, 2].iter().le([1, 2].iter()), true);
    /// ```
    #[stable(feature = "iter_order", since = "1.5.0")]
    fn le<I>(self, other: I) -> bool
    where
        I: IntoIterator,
        Self::Item: PartialOrd<I::Item>,
        Self: Sized,
    {
        matches!(self.partial_cmp(other), Some(Ordering::Less | Ordering::Equal))
    }

    /// 確定此 [`Iterator`] 的元素是否[按字典序](Ord#lexicographical-comparison)大於另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!([1].iter().gt([1].iter()), false);
    /// assert_eq!([1].iter().gt([1, 2].iter()), false);
    /// assert_eq!([1, 2].iter().gt([1].iter()), true);
    /// assert_eq!([1, 2].iter().gt([1, 2].iter()), false);
    /// ```
    #[stable(feature = "iter_order", since = "1.5.0")]
    fn gt<I>(self, other: I) -> bool
    where
        I: IntoIterator,
        Self::Item: PartialOrd<I::Item>,
        Self: Sized,
    {
        self.partial_cmp(other) == Some(Ordering::Greater)
    }

    /// 確定此 [`Iterator`] 的元素是否[按字典序](Ord#lexicographical-comparison)大於或等於另一個的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!([1].iter().ge([1].iter()), true);
    /// assert_eq!([1].iter().ge([1, 2].iter()), false);
    /// assert_eq!([1, 2].iter().ge([1].iter()), true);
    /// assert_eq!([1, 2].iter().ge([1, 2].iter()), true);
    /// ```
    #[stable(feature = "iter_order", since = "1.5.0")]
    fn ge<I>(self, other: I) -> bool
    where
        I: IntoIterator,
        Self::Item: PartialOrd<I::Item>,
        Self: Sized,
    {
        matches!(self.partial_cmp(other), Some(Ordering::Greater | Ordering::Equal))
    }

    /// 檢查此迭代器的元素是否已排序。
    ///
    /// 也就是說，對於每個元素 `a` 及其後續元素 `b`，必須滿足 `a <= b`。如果
    /// 迭代器恰好產生零個或一個元素，則回傳 `true`。
    ///
    /// 注意，如果 `Self::Item` 只實作了 `PartialOrd` 而非 `Ord`，上述定義
    /// 意味著如果任意兩個連續元素無法比較，此函式將回傳 `false`。
    ///
    /// # 範例
    ///
    /// ```
    /// assert!([1, 2, 2, 9].iter().is_sorted());
    /// assert!(![1, 3, 2, 4].iter().is_sorted());
    /// assert!([0].iter().is_sorted());
    /// assert!(std::iter::empty::<i32>().is_sorted());
    /// assert!(![0.0, 1.0, f32::NAN].iter().is_sorted());
    /// ```
    #[inline]
    #[stable(feature = "is_sorted", since = "1.82.0")]
    fn is_sorted(self) -> bool
    where
        Self: Sized,
        Self::Item: PartialOrd,
    {
        self.is_sorted_by(|a, b| a <= b)
    }

    /// 使用給定的比較函式檢查此迭代器的元素是否已排序。
    ///
    /// 此函式不使用 `PartialOrd::partial_cmp`，而是使用給定的 `compare`
    /// 函式來判斷兩個元素是否應視為已排序。
    ///
    /// # 範例
    ///
    /// ```
    /// assert!([1, 2, 2, 9].iter().is_sorted_by(|a, b| a <= b));
    /// assert!(![1, 2, 2, 9].iter().is_sorted_by(|a, b| a < b));
    ///
    /// assert!([0].iter().is_sorted_by(|a, b| true));
    /// assert!([0].iter().is_sorted_by(|a, b| false));
    ///
    /// assert!(std::iter::empty::<i32>().is_sorted_by(|a, b| false));
    /// assert!(std::iter::empty::<i32>().is_sorted_by(|a, b| true));
    /// ```
    #[stable(feature = "is_sorted", since = "1.82.0")]
    fn is_sorted_by<F>(mut self, compare: F) -> bool
    where
        Self: Sized,
        F: FnMut(&Self::Item, &Self::Item) -> bool,
    {
        #[inline]
        fn check<'a, T>(
            last: &'a mut T,
            mut compare: impl FnMut(&T, &T) -> bool + 'a,
        ) -> impl FnMut(T) -> bool + 'a {
            move |curr| {
                if !compare(&last, &curr) {
                    return false;
                }
                *last = curr;
                true
            }
        }

        let mut last = match self.next() {
            Some(e) => e,
            None => return true,
        };

        self.all(check(&mut last, compare))
    }

    /// 使用給定的鍵提取函式檢查此迭代器的元素是否已排序。
    ///
    /// 此函式不直接比較迭代器的元素，而是比較由 `f` 確定的元素鍵。
    /// 除此之外，它等同於 [`is_sorted`][Iterator::is_sorted]；詳見其文件說明。
    ///
    /// # 範例
    ///
    /// ```
    /// assert!(["c", "bb", "aaa"].iter().is_sorted_by_key(|s| s.len()));
    /// assert!(![-2i32, -1, 0, 3].iter().is_sorted_by_key(|n| n.abs()));
    /// ```
    #[inline]
    #[stable(feature = "is_sorted", since = "1.82.0")]
    fn is_sorted_by_key<F, K>(self, f: F) -> bool
    where
        Self: Sized,
        F: FnMut(Self::Item) -> K,
        K: PartialOrd,
    {
        self.map(f).is_sorted()
    }

    /// 參見 [TrustedRandomAccess][super::super::TrustedRandomAccess]
    // The unusual name is to avoid name collisions in method resolution
    // see #76479.
    #[inline]
    #[doc(hidden)]
    #[unstable(feature = "trusted_random_access", issue = "none")]
    unsafe fn __iterator_get_unchecked(&mut self, _idx: usize) -> Self::Item
    where
        Self: TrustedRandomAccessNoCoerce,
    {
        unreachable!("Always specialized");
    }
}

trait SpecIterEq<B: Iterator>: Iterator {
    fn spec_iter_eq<F>(self, b: B, f: F) -> bool
    where
        F: FnMut(Self::Item, <B as Iterator>::Item) -> ControlFlow<()>;
}

impl<A: Iterator, B: Iterator> SpecIterEq<B> for A {
    #[inline]
    default fn spec_iter_eq<F>(self, b: B, f: F) -> bool
    where
        F: FnMut(Self::Item, <B as Iterator>::Item) -> ControlFlow<()>,
    {
        iter_eq(self, b, f)
    }
}

impl<A: Iterator + TrustedLen, B: Iterator + TrustedLen> SpecIterEq<B> for A {
    #[inline]
    fn spec_iter_eq<F>(self, b: B, f: F) -> bool
    where
        F: FnMut(Self::Item, <B as Iterator>::Item) -> ControlFlow<()>,
    {
        // we *can't* short-circuit if:
        match (self.size_hint(), b.size_hint()) {
            // ... both iterators have the same length
            ((_, Some(a)), (_, Some(b))) if a == b => {}
            // ... or both of them are longer than `usize::MAX` (i.e. have an unknown length).
            ((_, None), (_, None)) => {}
            // otherwise, we can ascertain that they are unequal without actually comparing items
            _ => return false,
        }

        iter_eq(self, b, f)
    }
}

/// 使用給定函式逐元素比較兩個迭代器。
///
/// 如果函式回傳 `ControlFlow::Continue(())`，比較會繼續兩個迭代器的下一個
/// 元素。回傳 `ControlFlow::Break(x)` 會短路迭代並回傳 `ControlFlow::Break(x)`。
/// 如果其中一個迭代器的元素耗盡，則回傳 `ControlFlow::Continue(ord)`，
/// 其中 `ord` 是比較兩個迭代器長度的結果。
///
/// 隔離 ['cmp_by'](Iterator::cmp_by)、
/// ['partial_cmp_by'](Iterator::partial_cmp_by) 和 ['eq_by'](Iterator::eq_by) 共享的邏輯。
#[inline]
fn iter_compare<A, B, F, T>(mut a: A, mut b: B, f: F) -> ControlFlow<T, Ordering>
where
    A: Iterator,
    B: Iterator,
    F: FnMut(A::Item, B::Item) -> ControlFlow<T>,
{
    #[inline]
    fn compare<'a, B, X, T>(
        b: &'a mut B,
        mut f: impl FnMut(X, B::Item) -> ControlFlow<T> + 'a,
    ) -> impl FnMut(X) -> ControlFlow<ControlFlow<T, Ordering>> + 'a
    where
        B: Iterator,
    {
        move |x| match b.next() {
            None => ControlFlow::Break(ControlFlow::Continue(Ordering::Greater)),
            Some(y) => f(x, y).map_break(ControlFlow::Break),
        }
    }

    match a.try_for_each(compare(&mut b, f)) {
        ControlFlow::Continue(()) => ControlFlow::Continue(match b.next() {
            None => Ordering::Equal,
            Some(_) => Ordering::Less,
        }),
        ControlFlow::Break(x) => x,
    }
}

#[inline]
fn iter_eq<A, B, F>(a: A, b: B, f: F) -> bool
where
    A: Iterator,
    B: Iterator,
    F: FnMut(A::Item, B::Item) -> ControlFlow<()>,
{
    iter_compare(a, b, f).continue_value().is_some_and(|ord| ord == Ordering::Equal)
}

/// 為迭代器的可變參考實作 `Iterator`，例如由 [`Iterator::by_ref`] 產生的那些。
///
/// 此實作將所有方法呼叫傳遞給原始迭代器。
#[stable(feature = "rust1", since = "1.0.0")]
impl<I: Iterator + ?Sized> Iterator for &mut I {
    type Item = I::Item;
    #[inline]
    fn next(&mut self) -> Option<I::Item> {
        (**self).next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (**self).size_hint()
    }
    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        (**self).advance_by(n)
    }
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        (**self).nth(n)
    }
    fn fold<B, F>(self, init: B, f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B,
    {
        self.spec_fold(init, f)
    }
    fn try_fold<B, F, R>(&mut self, init: B, f: F) -> R
    where
        F: FnMut(B, Self::Item) -> R,
        R: Try<Output = B>,
    {
        self.spec_try_fold(init, f)
    }
}

/// 用於特化 `&mut I where I: Sized` 的 `fold` 和 `try_fold` 的輔助特徵
trait IteratorRefSpec: Iterator {
    fn spec_fold<B, F>(self, init: B, f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B;

    fn spec_try_fold<B, F, R>(&mut self, init: B, f: F) -> R
    where
        F: FnMut(B, Self::Item) -> R,
        R: Try<Output = B>;
}

impl<I: Iterator + ?Sized> IteratorRefSpec for &mut I {
    default fn spec_fold<B, F>(self, init: B, mut f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B,
    {
        let mut accum = init;
        while let Some(x) = self.next() {
            accum = f(accum, x);
        }
        accum
    }

    default fn spec_try_fold<B, F, R>(&mut self, init: B, mut f: F) -> R
    where
        F: FnMut(B, Self::Item) -> R,
        R: Try<Output = B>,
    {
        let mut accum = init;
        while let Some(x) = self.next() {
            accum = f(accum, x)?;
        }
        try { accum }
    }
}

impl<I: Iterator> IteratorRefSpec for &mut I {
    impl_fold_via_try_fold! { spec_fold -> spec_try_fold }

    fn spec_try_fold<B, F, R>(&mut self, init: B, f: F) -> R
    where
        F: FnMut(B, Self::Item) -> R,
        R: Try<Output = B>,
    {
        (**self).try_fold(init, f)
    }
}
