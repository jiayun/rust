//! 可組合的外部迭代。
//!
//! 若你曾擁有某種集合，並需要對該集合的元素執行操作，你很快就會遇到「迭代器」。
//! 迭代器在慣用的 Rust 程式碼中被大量使用，因此值得花些時間熟悉它們。
//!
//! 在進一步說明之前，先介紹本模組的結構：
//!
//! # 組織架構
//!
//! 本模組主要按型別組織：
//!
//! * [特徵][Traits]是核心部分：這些特徵定義了迭代器的種類以及你可以對其執行的操作。
//!   這些特徵的方法值得額外花時間研究。
//! * [函式][Functions]提供了一些建立基本迭代器的實用方式。
//! * [結構體][Structs]通常是本模組特徵上各種方法的回傳型別。你通常會想查看
//!   建立該 `struct` 的方法，而不是 `struct` 本身。關於原因的詳細說明，請參閱
//!   「[實作迭代器](#implementing-iterator)」。
//!
//! [Traits]: #traits
//! [Functions]: #functions
//! [Structs]: #structs
//!
//! 就這些！讓我們深入了解迭代器。
//!
//! # Iterator
//!
//! 本模組的核心是 [`Iterator`] 特徵。[`Iterator`] 的核心如下：
//!
//! ```
//! trait Iterator {
//!     type Item;
//!     fn next(&mut self) -> Option<Self::Item>;
//! }
//! ```
//!
//! 迭代器有一個方法 [`next`]，每次呼叫時會回傳
//! <code>[Option]\<Item></code>。只要還有元素，呼叫 [`next`] 就會回傳 [`Some(Item)`]，
//! 一旦全部耗盡，就會回傳 `None` 表示迭代結束。各個迭代器可以選擇繼續迭代，
//! 因此再次呼叫 [`next`] 可能在某個時間點開始再次回傳 [`Some(Item)`]，也可能不會
//! （例如，請參閱 [`TryIter`]）。
//!
//! [`Iterator`] 的完整定義還包含許多其他方法，但它們都是建立在 [`next`] 之上的
//! 預設方法，因此你可以免費獲得這些方法。
//!
//! 迭代器也是可組合的，通常會將它們鏈接在一起以執行更複雜的處理形式。
//! 請參閱下方的[適配器](#adapters)章節以取得更多詳情。
//!
//! [`Some(Item)`]: Some
//! [`next`]: Iterator::next
//! [`TryIter`]: ../../std/sync/mpsc/struct.TryIter.html
//!
//! # 三種迭代形式
//!
//! 有三種常見的方法可以從集合建立迭代器：
//!
//! * `iter()`，迭代 `&T`。
//! * `iter_mut()`，迭代 `&mut T`。
//! * `into_iter()`，迭代 `T`。
//!
//! 標準函式庫中的各種型別可能在適當的情況下實作其中一或多種。
//!
//! # 實作迭代器
//!
//! 建立自己的迭代器需要兩個步驟：建立一個 `struct` 來保存迭代器的狀態，
//! 然後為該 `struct` 實作 [`Iterator`]。這就是為什麼本模組中有這麼多 `struct`：
//! 每個迭代器和迭代器適配器都有一個。
//!
//! 讓我們建立一個名為 `Counter` 的迭代器，從 `1` 數到 `5`：
//!
//! ```
//! // First, the struct:
//!
//! /// An iterator which counts from one to five
//! struct Counter {
//!     count: usize,
//! }
//!
//! // we want our count to start at one, so let's add a new() method to help.
//! // This isn't strictly necessary, but is convenient. Note that we start
//! // `count` at zero, we'll see why in `next()`'s implementation below.
//! impl Counter {
//!     fn new() -> Counter {
//!         Counter { count: 0 }
//!     }
//! }
//!
//! // Then, we implement `Iterator` for our `Counter`:
//!
//! impl Iterator for Counter {
//!     // we will be counting with usize
//!     type Item = usize;
//!
//!     // next() is the only required method
//!     fn next(&mut self) -> Option<Self::Item> {
//!         // Increment our count. This is why we started at zero.
//!         self.count += 1;
//!
//!         // Check to see if we've finished counting or not.
//!         if self.count < 6 {
//!             Some(self.count)
//!         } else {
//!             None
//!         }
//!     }
//! }
//!
//! // And now we can use it!
//!
//! let mut counter = Counter::new();
//!
//! assert_eq!(counter.next(), Some(1));
//! assert_eq!(counter.next(), Some(2));
//! assert_eq!(counter.next(), Some(3));
//! assert_eq!(counter.next(), Some(4));
//! assert_eq!(counter.next(), Some(5));
//! assert_eq!(counter.next(), None);
//! ```
//!
//! 以這種方式反覆呼叫 [`next`] 很繁瑣。Rust 有一種構造可以呼叫迭代器的
//! [`next`]，直到它到達 `None`。接下來讓我們看看這個。
//!
//! 另外請注意，`Iterator` 為 `nth` 和 `fold` 等方法提供了預設實作，
//! 這些方法內部會呼叫 `next`。然而，如果迭代器可以在不呼叫 `next` 的情況下
//! 更有效率地計算 `nth` 和 `fold` 等方法，也可以為它們編寫自訂實作。
//!
//! # `for` 迴圈與 `IntoIterator`
//!
//! Rust 的 `for` 迴圈語法實際上是迭代器的語法糖。以下是 `for` 的基本範例：
//!
//! ```
//! let values = vec![1, 2, 3, 4, 5];
//!
//! for x in values {
//!     println!("{x}");
//! }
//! ```
//!
//! 這會逐行印出一到五的數字。但你會注意到一件事：我們從未在向量上呼叫任何東西
//! 來產生迭代器。這是怎麼回事？
//!
//! 標準函式庫中有一個用於將某物轉換為迭代器的特徵：[`IntoIterator`]。
//! 這個特徵有一個方法 [`into_iter`]，它將實作 [`IntoIterator`] 的東西轉換為迭代器。
//! 讓我們再看看那個 `for` 迴圈，以及編譯器將其轉換成什麼：
//!
//! [`into_iter`]: IntoIterator::into_iter
//!
//! ```
//! let values = vec![1, 2, 3, 4, 5];
//!
//! for x in values {
//!     println!("{x}");
//! }
//! ```
//!
//! Rust 將其去語法糖化為：
//!
//! ```
//! let values = vec![1, 2, 3, 4, 5];
//! {
//!     let result = match IntoIterator::into_iter(values) {
//!         mut iter => loop {
//!             let next;
//!             match iter.next() {
//!                 Some(val) => next = val,
//!                 None => break,
//!             };
//!             let x = next;
//!             let () = { println!("{x}"); };
//!         },
//!     };
//!     result
//! }
//! ```
//!
//! 首先，我們在值上呼叫 `into_iter()`。然後，我們對回傳的迭代器進行匹配，
//! 反覆呼叫 [`next`]，直到看到 `None`。此時，我們 `break` 跳出迴圈，迭代結束。
//!
//! 這裡還有一個細微之處：標準函式庫包含一個有趣的 [`IntoIterator`] 實作：
//!
//! ```ignore (only-for-syntax-highlight)
//! impl<I: Iterator> IntoIterator for I
//! ```
//!
//! 換句話說，所有 [`Iterator`] 都實作了 [`IntoIterator`]，只是回傳自身。
//! 這意味著兩件事：
//!
//! 1. 如果你正在編寫 [`Iterator`]，你可以在 `for` 迴圈中使用它。
//! 2. 如果你正在建立集合，為其實作 [`IntoIterator`] 將允許你的集合與
//!    `for` 迴圈一起使用。
//!
//! # 以引用進行迭代
//!
//! 由於 [`into_iter()`] 以值接受 `self`，使用 `for` 迴圈迭代集合會消耗該集合。
//! 通常，你可能想要在不消耗集合的情況下進行迭代。許多集合提供了在引用上進行
//! 迭代的方法，傳統上分別稱為 `iter()` 和 `iter_mut()`：
//!
//! ```
//! let mut values = vec![41];
//! for x in values.iter_mut() {
//!     *x += 1;
//! }
//! for x in values.iter() {
//!     assert_eq!(*x, 42);
//! }
//! assert_eq!(values.len(), 1); // `values` is still owned by this function.
//! ```
//!
//! 如果集合型別 `C` 提供了 `iter()`，它通常也為 `&C` 實作了 `IntoIterator`，
//! 其實作只是呼叫 `iter()`。同樣地，提供 `iter_mut()` 的集合 `C` 通常透過
//! 委派給 `iter_mut()` 來為 `&mut C` 實作 `IntoIterator`。這實現了一種便捷的簡寫：
//!
//! ```
//! let mut values = vec![41];
//! for x in &mut values {
//!     //   ^ same as `values.iter_mut()`
//!     *x += 1;
//! }
//! for x in &values {
//!     //   ^ same as `values.iter()`
//!     assert_eq!(*x, 42);
//! }
//! assert_eq!(values.len(), 1);
//! ```
//!
//! 雖然許多集合提供 `iter()`，但並非全部都提供 `iter_mut()`。例如，修改
//! [`HashSet<T>`] 的鍵可能會在鍵雜湊值改變時使集合進入不一致的狀態，
//! 因此這個集合只提供 `iter()`。
//!
//! [`into_iter()`]: IntoIterator::into_iter
//! [`HashSet<T>`]: ../../std/collections/struct.HashSet.html
//!
//! # 適配器
//!
//! 接受 [`Iterator`] 並回傳另一個 [`Iterator`] 的函式通常被稱為「迭代器適配器」，
//! 因為它們是「適配器模式」的一種形式。
//!
//! 常見的迭代器適配器包括 [`map`]、[`take`] 和 [`filter`]。
//! 更多詳情請參閱它們的文件。
//!
//! 如果迭代器適配器發生 panic，迭代器將處於未指定（但記憶體安全）的狀態。
//! 此狀態也不保證在不同版本的 Rust 之間保持相同，因此你應該避免依賴
//! 發生 panic 的迭代器所回傳的確切值。
//!
//! [`map`]: Iterator::map
//! [`take`]: Iterator::take
//! [`filter`]: Iterator::filter
//!
//! # 惰性求值
//!
//! 迭代器（及迭代器[適配器](#adapters)）是*惰性的*。這意味著僅建立迭代器
//! 並不會_做_太多事情。在你呼叫 [`next`] 之前，什麼都不會真正發生。
//! 當僅為了副作用而建立迭代器時，這有時會造成混淆。例如，[`map`] 方法
//! 在迭代的每個元素上呼叫閉包：
//!
//! ```
//! # #![allow(unused_must_use)]
//! # #![allow(map_unit_fn)]
//! let v = vec![1, 2, 3, 4, 5];
//! v.iter().map(|x| println!("{x}"));
//! ```
//!
//! 這不會印出任何值，因為我們只建立了迭代器，而沒有使用它。
//! 編譯器會對這種行為發出警告：
//!
//! ```text
//! warning: unused result that must be used: iterators are lazy and
//! do nothing unless consumed
//! ```
//!
//! 為副作用而使用 [`map`] 的慣用方式是使用 `for` 迴圈或呼叫 [`for_each`] 方法：
//!
//! ```
//! let v = vec![1, 2, 3, 4, 5];
//!
//! v.iter().for_each(|x| println!("{x}"));
//! // or
//! for x in &v {
//!     println!("{x}");
//! }
//! ```
//!
//! [`map`]: Iterator::map
//! [`for_each`]: Iterator::for_each
//!
//! 另一種常見的求值迭代器方式是使用 [`collect`] 方法來產生新的集合。
//!
//! [`collect`]: Iterator::collect
//!
//! # 無限性
//!
//! 迭代器不必是有限的。舉例來說，開放式範圍是一個無限迭代器：
//!
//! ```
//! let numbers = 0..;
//! ```
//!
//! 通常使用 [`take`] 迭代器適配器將無限迭代器轉換為有限迭代器：
//!
//! ```
//! let numbers = 0..;
//! let five_numbers = numbers.take(5);
//!
//! for number in five_numbers {
//!     println!("{number}");
//! }
//! ```
//!
//! 這將逐行印出 `0` 到 `4` 的數字。
//!
//! 請記住，無限迭代器上的方法，即使是那些在數學上可以在有限時間內確定結果的方法，
//! 也可能不會終止。特別是，像 [`min`] 這樣的方法在一般情況下需要遍歷迭代器中的
//! 每個元素，對於任何無限迭代器都可能無法成功回傳。
//!
//! ```no_run
//! let ones = std::iter::repeat(1);
//! let least = ones.min().unwrap(); // Oh no! An infinite loop!
//! // `ones.min()` causes an infinite loop, so we won't reach this point!
//! println!("The smallest number one is {least}.");
//! ```
//!
//! [`take`]: Iterator::take
//! [`min`]: Iterator::min

#![stable(feature = "rust1", since = "1.0.0")]

// This needs to be up here in order to be usable in the child modules
macro_rules! impl_fold_via_try_fold {
    (fold -> try_fold) => {
        impl_fold_via_try_fold! { @internal fold -> try_fold }
    };
    (rfold -> try_rfold) => {
        impl_fold_via_try_fold! { @internal rfold -> try_rfold }
    };
    (spec_fold -> spec_try_fold) => {
        impl_fold_via_try_fold! { @internal spec_fold -> spec_try_fold }
    };
    (spec_rfold -> spec_try_rfold) => {
        impl_fold_via_try_fold! { @internal spec_rfold -> spec_try_rfold }
    };
    (@internal $fold:ident -> $try_fold:ident) => {
        #[inline]
        fn $fold<AAA, FFF>(mut self, init: AAA, fold: FFF) -> AAA
        where
            FFF: FnMut(AAA, Self::Item) -> AAA,
        {
            use crate::ops::NeverShortCircuit;

            self.$try_fold(init, NeverShortCircuit::wrap_mut_2(fold)).0
        }
    };
}

#[unstable(feature = "iter_array_chunks", issue = "100450")]
pub use self::adapters::ArrayChunks;
#[unstable(feature = "std_internals", issue = "none")]
pub use self::adapters::ByRefSized;
#[stable(feature = "iter_cloned", since = "1.1.0")]
pub use self::adapters::Cloned;
#[stable(feature = "iter_copied", since = "1.36.0")]
pub use self::adapters::Copied;
#[stable(feature = "iterator_flatten", since = "1.29.0")]
pub use self::adapters::Flatten;
#[stable(feature = "iter_map_while", since = "1.57.0")]
pub use self::adapters::MapWhile;
#[unstable(feature = "iter_map_windows", issue = "87155")]
pub use self::adapters::MapWindows;
#[unstable(feature = "inplace_iteration", issue = "none")]
pub use self::adapters::SourceIter;
#[stable(feature = "iterator_step_by", since = "1.28.0")]
pub use self::adapters::StepBy;
#[unstable(feature = "trusted_random_access", issue = "none")]
pub use self::adapters::TrustedRandomAccess;
#[unstable(feature = "trusted_random_access", issue = "none")]
pub use self::adapters::TrustedRandomAccessNoCoerce;
#[stable(feature = "iter_chain", since = "1.91.0")]
pub use self::adapters::chain;
pub(crate) use self::adapters::try_process;
#[stable(feature = "iter_zip", since = "1.59.0")]
pub use self::adapters::zip;
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::adapters::{
    Chain, Cycle, Enumerate, Filter, FilterMap, FlatMap, Fuse, Inspect, Map, Peekable, Rev, Scan,
    Skip, SkipWhile, Take, TakeWhile, Zip,
};
#[unstable(feature = "iter_intersperse", issue = "79524")]
pub use self::adapters::{Intersperse, IntersperseWith};
#[unstable(
    feature = "step_trait",
    reason = "likely to be replaced by finer-grained traits",
    issue = "42168"
)]
pub use self::range::Step;
#[unstable(feature = "iter_macro", issue = "142269", reason = "generators are unstable")]
pub use self::sources::iter;
#[stable(feature = "iter_empty", since = "1.2.0")]
pub use self::sources::{Empty, empty};
#[unstable(
    feature = "iter_from_coroutine",
    issue = "43122",
    reason = "coroutines are unstable"
)]
pub use self::sources::{FromCoroutine, from_coroutine};
#[stable(feature = "iter_from_fn", since = "1.34.0")]
pub use self::sources::{FromFn, from_fn};
#[stable(feature = "iter_once", since = "1.2.0")]
pub use self::sources::{Once, once};
#[stable(feature = "iter_once_with", since = "1.43.0")]
pub use self::sources::{OnceWith, once_with};
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::sources::{Repeat, repeat};
#[stable(feature = "iter_repeat_n", since = "1.82.0")]
pub use self::sources::{RepeatN, repeat_n};
#[stable(feature = "iterator_repeat_with", since = "1.28.0")]
pub use self::sources::{RepeatWith, repeat_with};
#[stable(feature = "iter_successors", since = "1.34.0")]
pub use self::sources::{Successors, successors};
#[stable(feature = "fused", since = "1.26.0")]
pub use self::traits::FusedIterator;
#[unstable(issue = "none", feature = "inplace_iteration")]
pub use self::traits::InPlaceIterable;
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::traits::Iterator;
#[unstable(issue = "none", feature = "trusted_fused")]
pub use self::traits::TrustedFused;
#[unstable(feature = "trusted_len", issue = "37572")]
pub use self::traits::TrustedLen;
#[unstable(feature = "trusted_step", issue = "85731")]
pub use self::traits::TrustedStep;
pub(crate) use self::traits::UncheckedIterator;
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::traits::{
    DoubleEndedIterator, ExactSizeIterator, Extend, FromIterator, IntoIterator, Product, Sum,
};

mod adapters;
mod range;
mod sources;
mod traits;
