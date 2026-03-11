//! 一個具有堆積配置內容的連續可增長陣列型別，寫作 `Vec<T>`。
//!
//! 向量具有 *O*(1) 的索引操作、均攤 *O*(1) 的推入（到尾端）和 *O*(1) 的彈出（從尾端）。
//!
//! 向量確保永遠不會配置超過 `isize::MAX` 位元組。
//!
//! # 範例
//!
//! 你可以明確地使用 [`Vec::new`] 建立一個 [`Vec`]：
//!
//! ```
//! let v: Vec<i32> = Vec::new();
//! ```
//!
//! ...或者使用 [`vec!`] 巨集：
//!
//! ```
//! let v: Vec<i32> = vec![];
//!
//! let v = vec![1, 2, 3, 4, 5];
//!
//! let v = vec![0; 10]; // ten zeroes
//! ```
//!
//! 你可以使用 [`push`] 將值推入向量的尾端（會在必要時擴展向量）：
//!
//! ```
//! let mut v = vec![1, 2];
//!
//! v.push(3);
//! ```
//!
//! 彈出值的方式大致相同：
//!
//! ```
//! let mut v = vec![1, 2];
//!
//! let two = v.pop();
//! ```
//!
//! 向量也支援索引（透過 [`Index`] 和 [`IndexMut`] 特徵）：
//!
//! ```
//! let mut v = vec![1, 2, 3];
//! let three = v[2];
//! v[1] = v[1] + 5;
//! ```
//!
//! # 記憶體佈局
//!
//! 當型別為非零大小且容量非零時，[`Vec`] 使用 [`Global`] 配置器進行配置。
//! 在 [`Global`] 配置器所配置的原始指標與這類 [`Vec`] 之間雙向轉換是合法的，
//! 前提是使用配置器的 [`Layout`] 對於型別的 `capacity` 個元素的序列是正確的，
//! 且原始指標指向的前 `len` 個值是有效的。更精確地說，一個使用 [`Global`] 配置器
//! 以 [`Layout::array::<T>(capacity)`][Layout::array] 配置的 `ptr: *mut T`，
//! 可以使用 [`Vec::<T>::from_raw_parts(ptr, len, capacity)`](Vec::from_raw_parts)
//! 轉換成向量。反之，從 [`Vec::<T>::as_mut_ptr`] 取得的 `value: *mut T` 所支援的
//! 記憶體，可以使用 [`Global`] 配置器以相同佈局進行釋放。
//!
//! 對於零大小型別（ZST），或當容量為零時，`Vec` 指標必須非空且對齊充分。
//! 若無法使用 [`vec!`]，建立 ZST 的 `Vec` 的建議方式是使用 [`ptr::NonNull::dangling`]。
//!
//! [`push`]: Vec::push
//! [`ptr::NonNull::dangling`]: NonNull::dangling
//! [`Layout`]: crate::alloc::Layout
//! [Layout::array]: crate::alloc::Layout::array

#![stable(feature = "rust1", since = "1.0.0")]

#[cfg(not(no_global_oom_handling))]
use core::clone::TrivialClone;
#[cfg(not(no_global_oom_handling))]
use core::cmp;
use core::cmp::Ordering;
use core::hash::{Hash, Hasher};
#[cfg(not(no_global_oom_handling))]
use core::iter;
#[cfg(not(no_global_oom_handling))]
use core::marker::Destruct;
use core::marker::{Freeze, PhantomData};
use core::mem::{self, Assume, ManuallyDrop, MaybeUninit, SizedTypeProperties, TransmuteFrom};
use core::ops::{self, Index, IndexMut, Range, RangeBounds};
use core::ptr::{self, NonNull};
use core::slice::{self, SliceIndex};
use core::{fmt, hint, intrinsics, ub_checks};

#[stable(feature = "extract_if", since = "1.87.0")]
pub use self::extract_if::ExtractIf;
use crate::alloc::{Allocator, Global};
use crate::borrow::{Cow, ToOwned};
use crate::boxed::Box;
use crate::collections::TryReserveError;
use crate::raw_vec::RawVec;

mod extract_if;

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "vec_splice", since = "1.21.0")]
pub use self::splice::Splice;

#[cfg(not(no_global_oom_handling))]
mod splice;

#[stable(feature = "drain", since = "1.6.0")]
pub use self::drain::Drain;

mod drain;

#[cfg(not(no_global_oom_handling))]
mod cow;

#[cfg(not(no_global_oom_handling))]
pub(crate) use self::in_place_collect::AsVecIntoIter;
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::into_iter::IntoIter;

mod into_iter;

#[cfg(not(no_global_oom_handling))]
use self::is_zero::IsZero;

#[cfg(not(no_global_oom_handling))]
mod is_zero;

#[cfg(not(no_global_oom_handling))]
mod in_place_collect;

mod partial_eq;

#[unstable(feature = "vec_peek_mut", issue = "122742")]
pub use self::peek_mut::PeekMut;

mod peek_mut;

#[cfg(not(no_global_oom_handling))]
use self::spec_from_elem::SpecFromElem;

#[cfg(not(no_global_oom_handling))]
mod spec_from_elem;

#[cfg(not(no_global_oom_handling))]
use self::set_len_on_drop::SetLenOnDrop;

#[cfg(not(no_global_oom_handling))]
mod set_len_on_drop;

#[cfg(not(no_global_oom_handling))]
use self::in_place_drop::{InPlaceDrop, InPlaceDstDataSrcBufDrop};

#[cfg(not(no_global_oom_handling))]
mod in_place_drop;

#[cfg(not(no_global_oom_handling))]
use self::spec_from_iter_nested::SpecFromIterNested;

#[cfg(not(no_global_oom_handling))]
mod spec_from_iter_nested;

#[cfg(not(no_global_oom_handling))]
use self::spec_from_iter::SpecFromIter;

#[cfg(not(no_global_oom_handling))]
mod spec_from_iter;

#[cfg(not(no_global_oom_handling))]
use self::spec_extend::SpecExtend;

#[cfg(not(no_global_oom_handling))]
mod spec_extend;

/// 一個連續可增長的陣列型別，寫作 `Vec<T>`，是 'vector'（向量）的縮寫。
///
/// # 範例
///
/// ```
/// let mut vec = Vec::new();
/// vec.push(1);
/// vec.push(2);
///
/// assert_eq!(vec.len(), 2);
/// assert_eq!(vec[0], 1);
///
/// assert_eq!(vec.pop(), Some(2));
/// assert_eq!(vec.len(), 1);
///
/// vec[0] = 7;
/// assert_eq!(vec[0], 7);
///
/// vec.extend([1, 2, 3]);
///
/// for x in &vec {
///     println!("{x}");
/// }
/// assert_eq!(vec, [7, 1, 2, 3]);
/// ```
///
/// [`vec!`] 巨集提供了便捷的初始化方式：
///
/// ```
/// let mut vec1 = vec![1, 2, 3];
/// vec1.push(4);
/// let vec2 = Vec::from([1, 2, 3, 4]);
/// assert_eq!(vec1, vec2);
/// ```
///
/// 它也可以使用給定值初始化 `Vec<T>` 的每個元素。
/// 這可能比分步進行配置和初始化更有效率，尤其是在初始化零值向量時：
///
/// ```
/// let vec = vec![0; 5];
/// assert_eq!(vec, [0, 0, 0, 0, 0]);
///
/// // The following is equivalent, but potentially slower:
/// let mut vec = Vec::with_capacity(5);
/// vec.resize(5, 0);
/// assert_eq!(vec, [0, 0, 0, 0, 0]);
/// ```
///
/// 詳細資訊請參閱[容量與重新配置](#capacity-and-reallocation)。
///
/// 使用 `Vec<T>` 作為高效的堆疊：
///
/// ```
/// let mut stack = Vec::new();
///
/// stack.push(1);
/// stack.push(2);
/// stack.push(3);
///
/// while let Some(top) = stack.pop() {
///     // Prints 3, 2, 1
///     println!("{top}");
/// }
/// ```
///
/// # 索引
///
/// `Vec` 型別允許透過索引存取值，因為它實作了 [`Index`] 特徵。以下範例更為明確：
///
/// ```
/// let v = vec![0, 2, 4, 6];
/// println!("{}", v[1]); // it will display '2'
/// ```
///
/// 但請注意：如果你試圖存取不在 `Vec` 中的索引，程式將會 panic！你不能這樣做：
///
/// ```should_panic
/// let v = vec![0, 2, 4, 6];
/// println!("{}", v[6]); // it will panic!
/// ```
///
/// 如果你想檢查索引是否在 `Vec` 中，請使用 [`get`] 和 [`get_mut`]。
///
/// # 切片
///
/// `Vec` 可以是可變的。另一方面，切片是唯讀物件。
/// 要取得[切片][prim@slice]，請使用 [`&`]。範例：
///
/// ```
/// fn read_slice(slice: &[usize]) {
///     // ...
/// }
///
/// let v = vec![0, 1];
/// read_slice(&v);
///
/// // ... and that's all!
/// // you can also do it like this:
/// let u: &[usize] = &v;
/// // or like this:
/// let u: &[_] = &v;
/// ```
///
/// 在 Rust 中，當你只想提供讀取存取時，傳遞切片作為參數比傳遞向量更常見。
/// 對於 [`String`] 和 [`&str`] 也是如此。
///
/// # 容量與重新配置
///
/// 向量的容量是為將來要新增到向量的元素所配置的空間量。不要與向量的*長度*混淆，
/// 長度指定了向量中實際元素的數量。如果向量的長度超過其容量，其容量將自動增加，
/// 但其元素必須重新配置。
///
/// 例如，容量為 10、長度為 0 的向量是一個空向量，有 10 個元素的空間。
/// 向向量推入 10 個或更少的元素不會改變其容量或導致重新配置。然而，如果向量的長度增加到 11，
/// 它必須重新配置，這可能很慢。因此，建議盡可能使用 [`Vec::with_capacity`] 指定向量預期的大小。
///
/// # 保證
///
/// 由於其極其基礎的性質，`Vec` 對其設計提供了許多保證。這確保它在一般情況下盡可能低開銷，
/// 並且可以透過 unsafe 程式碼以原始方式正確操作。請注意，這些保證指的是不加限定的 `Vec<T>`。
/// 如果添加了額外的型別參數（例如，為了支援自訂配置器），覆蓋其預設值可能會改變行為。
///
/// 最根本的是，`Vec` 永遠是且將永遠是一個（指標、容量、長度）三元組，不多也不少。
/// 這些欄位的順序完全未指定，你應該使用適當的方法來修改它們。
/// 指標永遠不會是空的，所以這個型別是空指標最佳化的。
///
/// 然而，指標實際上可能不指向已配置的記憶體。特別是，如果你透過 [`Vec::new`]、
/// [`vec![]`][`vec!`]、[`Vec::with_capacity(0)`][`Vec::with_capacity`] 建立容量為 0 的 `Vec`，
/// 或在空 Vec 上呼叫 [`shrink_to_fit`]，它不會配置記憶體。類似地，如果你在 `Vec` 中儲存
/// 零大小型別，它不會為它們配置空間。*注意，在這種情況下，`Vec` 可能不會回報 [`capacity`]
/// 為 0*。`Vec` 當且僅當 <code>[size_of::\<T>]\() * [capacity]\() > 0</code> 時才會配置。
/// 一般而言，`Vec` 的配置細節非常微妙——如果你打算使用 `Vec` 配置記憶體並將其用於
/// 其他用途（無論是傳遞給 unsafe 程式碼，還是建立自己的記憶體支援集合），請確保透過
/// 使用 `from_raw_parts` 恢復 `Vec` 然後丟棄它來釋放這塊記憶體。
///
/// 如果 `Vec` *已經*配置了記憶體，那麼它指向的記憶體在堆積上（由 Rust 預設配置的配置器
/// 所定義），其指標指向按順序排列的 [`len`] 個已初始化的連續元素（即強制轉換為切片後你
/// 看到的），之後是 <code>[capacity] - [len]</code> 個邏輯上未初始化的連續元素。
///
/// 一個包含元素 `'a'` 和 `'b'`、容量為 4 的向量可以如下可視化。
/// 上部是 `Vec` 結構體，它包含一個指向堆積上配置起始位置的指標、長度和容量。
/// 下部是堆積上的配置，一塊連續的記憶體區塊。
///
/// ```text
///             ptr      len  capacity
///        +--------+--------+--------+
///        | 0x0123 |      2 |      4 |
///        +--------+--------+--------+
///             |
///             v
/// Heap   +--------+--------+--------+--------+
///        |    'a' |    'b' | uninit | uninit |
///        +--------+--------+--------+--------+
/// ```
///
/// - **uninit** 表示未初始化的記憶體，請參閱 [`MaybeUninit`]。
/// - 注意：ABI 不穩定，`Vec` 對其記憶體佈局（包括欄位的順序）不提供任何保證。
///
/// `Vec` 永遠不會執行「小型最佳化」（即實際上把元素儲存在堆疊上），原因有二：
///
/// * 這會使 unsafe 程式碼更難以正確操作 `Vec`。如果 `Vec` 的內容只是被移動，
///   其地址就不穩定，而且更難判斷 `Vec` 是否已實際配置記憶體。
///
/// * 這會對一般情況造成懲罰，在每次存取時引入額外的分支。
///
/// `Vec` 永遠不會自動收縮，即使完全清空也如此。這確保不會發生不必要的配置或釋放。
/// 清空 `Vec` 然後再重新填滿到相同的 [`len`] 不應呼叫配置器。
/// 如果你希望釋放未使用的記憶體，請使用 [`shrink_to_fit`] 或 [`shrink_to`]。
///
/// 如果回報的容量足夠，[`push`] 和 [`insert`] 永遠不會（重新）配置。
/// 如果 <code>[len] == [capacity]</code>，[`push`] 和 [`insert`] *會*（重新）配置。
/// 也就是說，回報的容量是完全準確的，可以依賴它。甚至可以用它來手動釋放 `Vec`
/// 配置的記憶體（如果需要的話）。批次插入方法*可能*會重新配置，即使沒有必要。
///
/// `Vec` 在容量已滿時重新配置或呼叫 [`reserve`] 時，不保證任何特定的增長策略。
/// 目前的策略是基本的，可能希望使用非常數增長因子。無論使用何種策略，都將保證均攤
/// *O*(1) 的 [`push`]。
///
/// 為了尊重程式設計師的意圖，保證 `vec![e_1, e_2, ..., e_n]`、`vec![x; n]` 和
/// [`Vec::with_capacity(n)`] 都生成一個 `Vec`，向配置器請求剛好容納 `n` 個元素
/// 所需的精確大小的配置，而不是其他大小（例如，四捨五入到最近的 2 的冪次）。
/// 配置器將回傳至少與請求一樣大的配置，但可能更大。
///
/// 保證 [`Vec::capacity`] 方法回傳的值至少等於請求的容量，且不超過已配置的容量。
///
/// [`Vec::shrink_to_fit`] 方法將嘗試捨棄配置器給 `Vec` 的多餘容量。
/// 如果 <code>[len] == [capacity]</code>，那麼 `Vec<T>` 可以在不重新配置或移動
/// 元素的情況下與 [`Box<[T]>`][owned slice] 雙向轉換。
/// `Vec` 在實作常見轉換（如 [`into_boxed_slice`]）時盡可能地利用這一事實。
///
/// `Vec` 不會特意覆蓋從中移除的任何資料，但也不會特意保留它。它的未初始化記憶體是
/// 臨時空間，可以根據需要使用。一般來說，它只是做最有效率或最容易實作的事情。
/// 出於安全目的，不要依賴移除的資料被抹除。即使你丟棄 `Vec`，其緩衝區也可能被
/// 另一個配置重用。即使你先將 `Vec` 的記憶體清零，這也可能不會真正發生，因為
/// 最佳化器不認為這是必須保留的副作用。然而，有一種情況我們不會打破：使用
/// `unsafe` 程式碼寫入多餘容量，然後增加長度以匹配，這始終是有效的。
///
/// 目前，`Vec` 不保證元素被丟棄的順序。順序過去已經改變，將來可能再次改變。
///
/// [`get`]: slice::get
/// [`get_mut`]: slice::get_mut
/// [`String`]: crate::string::String
/// [`&str`]: type@str
/// [`shrink_to_fit`]: Vec::shrink_to_fit
/// [`shrink_to`]: Vec::shrink_to
/// [capacity]: Vec::capacity
/// [`capacity`]: Vec::capacity
/// [`Vec::capacity`]: Vec::capacity
/// [size_of::\<T>]: size_of
/// [len]: Vec::len
/// [`len`]: Vec::len
/// [`push`]: Vec::push
/// [`insert`]: Vec::insert
/// [`reserve`]: Vec::reserve
/// [`Vec::with_capacity(n)`]: Vec::with_capacity
/// [`MaybeUninit`]: core::mem::MaybeUninit
/// [owned slice]: Box
/// [`into_boxed_slice`]: Vec::into_boxed_slice
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "Vec"]
#[rustc_insignificant_dtor]
#[doc(alias = "list")]
#[doc(alias = "vector")]
pub struct Vec<T, #[unstable(feature = "allocator_api", issue = "32838")] A: Allocator = Global> {
    buf: RawVec<T, A>,
    len: usize,
}

////////////////////////////////////////////////////////////////////////////////
// Inherent methods
////////////////////////////////////////////////////////////////////////////////

impl<T> Vec<T> {
    /// 建構一個新的空 `Vec<T>`。
    ///
    /// 在元素被推入之前，向量不會進行配置。
    ///
    /// # 範例
    ///
    /// ```
    /// # #![allow(unused_mut)]
    /// let mut vec: Vec<i32> = Vec::new();
    /// ```
    #[inline]
    #[rustc_const_stable(feature = "const_vec_new", since = "1.39.0")]
    #[rustc_diagnostic_item = "vec_new"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    pub const fn new() -> Self {
        Vec { buf: RawVec::new(), len: 0 }
    }

    /// 建構一個新的空 `Vec<T>`，其容量至少為指定值。
    ///
    /// 向量將能夠在不重新配置的情況下容納至少 `capacity` 個元素。
    /// 此方法允許為比 `capacity` 更多的元素配置。如果 `capacity` 為零，向量不會配置。
    ///
    /// 重要的是要注意，雖然回傳的向量具有指定的最小*容量*，但向量的*長度*為零。
    /// 有關長度和容量之間差異的說明，請參閱*[容量與重新配置]*。
    ///
    /// 如果知道 `Vec` 確切配置的容量很重要，請務必在建構後使用 [`capacity`] 方法。
    ///
    /// 對於 `T` 是零大小型別的 `Vec<T>`，不會進行配置，容量將始終為 `usize::MAX`。
    ///
    /// [容量與重新配置]: #capacity-and-reallocation
    /// [`capacity`]: Vec::capacity
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個*位元組*則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = Vec::with_capacity(10);
    ///
    /// // The vector contains no items, even though it has capacity for more
    /// assert_eq!(vec.len(), 0);
    /// assert!(vec.capacity() >= 10);
    ///
    /// // These are all done without reallocating...
    /// for i in 0..10 {
    ///     vec.push(i);
    /// }
    /// assert_eq!(vec.len(), 10);
    /// assert!(vec.capacity() >= 10);
    ///
    /// // ...but this may make the vector reallocate
    /// vec.push(11);
    /// assert_eq!(vec.len(), 11);
    /// assert!(vec.capacity() >= 11);
    ///
    /// // A vector of a zero-sized type will always over-allocate, since no
    /// // allocation is necessary
    /// let vec_units = Vec::<()>::with_capacity(10);
    /// assert_eq!(vec_units.capacity(), usize::MAX);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use]
    #[rustc_diagnostic_item = "vec_with_capacity"]
    #[rustc_const_unstable(feature = "const_heap", issue = "79597")]
    pub const fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_in(capacity, Global)
    }

    /// 建構一個新的空 `Vec<T>`，其容量至少為指定值。
    ///
    /// 向量將能夠在不重新配置的情況下容納至少 `capacity` 個元素。
    /// 此方法允許為比 `capacity` 更多的元素配置。如果 `capacity` 為零，向量不會配置。
    ///
    /// # 錯誤
    ///
    /// 如果容量超過 `isize::MAX` 個*位元組*，或配置器回報配置失敗，則回傳錯誤。
    #[inline]
    #[unstable(feature = "try_with_capacity", issue = "91913")]
    pub fn try_with_capacity(capacity: usize) -> Result<Self, TryReserveError> {
        Self::try_with_capacity_in(capacity, Global)
    }

    /// 直接從指標、長度和容量建立 `Vec<T>`。
    ///
    /// # 安全性
    ///
    /// 這非常不安全，因為有許多未被檢查的不變量：
    ///
    /// * 如果 `T` 不是零大小型別且容量非零，`ptr` 必須已使用全域配置器配置，
    ///   例如透過 [`alloc::alloc`] 函式。如果 `T` 是零大小型別或容量為零，
    ///   `ptr` 只需非空且對齊。
    /// * `T` 需要與 `ptr` 配置時具有相同的對齊，如果指標需要被配置的話。
    ///   （`T` 具有較不嚴格的對齊是不夠的，對齊確實需要相等，以滿足 [`dealloc`]
    ///   要求記憶體必須以相同佈局進行配置和釋放。）
    /// * `T` 的大小乘以 `capacity`（即配置的位元組大小），如果非零，需要與指標配置時
    ///   的大小相同。（因為類似於對齊，[`dealloc`] 必須以相同的佈局 `size` 呼叫。）
    /// * `length` 需要小於或等於 `capacity`。
    /// * 前 `length` 個值必須是型別 `T` 的正確初始化值。
    /// * 如果指標需要被配置，`capacity` 需要是指標配置時的容量。
    /// * 配置的位元組大小不得超過 `isize::MAX`。
    ///   請參閱 [`pointer::offset`] 的安全文件。
    ///
    /// 這些要求對於任何透過 `Vec<T>` 配置的 `ptr` 始終成立。如果不變量得到維護，
    /// 也允許其他配置來源。
    ///
    /// 違反這些可能會導致問題，例如損壞配置器的內部資料結構。
    /// 例如，從指向 C `char` 陣列（長度為 `size_t`）的指標建立 `Vec<u8>` 通常**不**安全，
    /// 只有在陣列最初由 `Vec` 或 `String` 配置時才安全。
    /// 從 `Vec<u16>` 及其長度建立也不安全，因為配置器關心對齊，而這兩種型別具有不同的對齊。
    /// 緩衝區以對齊 2（針對 `u16`）配置，但轉換為 `Vec<u8>` 後將以對齊 1 釋放。
    /// 為了避免這些問題，通常最好改用 [`slice::from_raw_parts`] 進行型別轉換。
    ///
    /// `ptr` 的擁有權實際上轉移給了 `Vec<T>`，它可以隨意釋放、重新配置或更改指標
    /// 所指向的記憶體內容。確保呼叫此函式後沒有其他東西使用該指標。
    ///
    /// [`String`]: crate::string::String
    /// [`alloc::alloc`]: crate::alloc::alloc
    /// [`dealloc`]: crate::alloc::GlobalAlloc::dealloc
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ptr;
    ///
    /// let v = vec![1, 2, 3];
    ///
    /// // Deconstruct the vector into parts.
    /// let (p, len, cap) = v.into_raw_parts();
    ///
    /// unsafe {
    ///     // Overwrite memory with 4, 5, 6
    ///     for i in 0..len {
    ///         ptr::write(p.add(i), 4 + i);
    ///     }
    ///
    ///     // Put everything back together into a Vec
    ///     let rebuilt = Vec::from_raw_parts(p, len, cap);
    ///     assert_eq!(rebuilt, [4, 5, 6]);
    /// }
    /// ```
    ///
    /// 使用在其他地方配置的記憶體：
    ///
    /// ```rust
    /// use std::alloc::{alloc, Layout};
    ///
    /// fn main() {
    ///     let layout = Layout::array::<u32>(16).expect("overflow cannot happen");
    ///
    ///     let vec = unsafe {
    ///         let mem = alloc(layout).cast::<u32>();
    ///         if mem.is_null() {
    ///             return;
    ///         }
    ///
    ///         mem.write(1_000_000);
    ///
    ///         Vec::from_raw_parts(mem, 1, 16)
    ///     };
    ///
    ///     assert_eq!(vec, &[1_000_000]);
    ///     assert_eq!(vec.capacity(), 16);
    /// }
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub unsafe fn from_raw_parts(ptr: *mut T, length: usize, capacity: usize) -> Self {
        unsafe { Self::from_raw_parts_in(ptr, length, capacity, Global) }
    }

    #[doc(alias = "from_non_null_parts")]
    /// 直接從 `NonNull` 指標、長度和容量建立 `Vec<T>`。
    ///
    /// # 安全性
    ///
    /// 這非常不安全，因為有許多未被檢查的不變量：
    ///
    /// * `ptr` 必須已使用全域配置器配置，例如透過 [`alloc::alloc`] 函式。
    /// * `T` 需要與 `ptr` 配置時具有相同的對齊。
    ///   （`T` 具有較不嚴格的對齊是不夠的，對齊確實需要相等，以滿足 [`dealloc`]
    ///   要求記憶體必須以相同佈局進行配置和釋放。）
    /// * `T` 的大小乘以 `capacity`（即配置的位元組大小）需要與指標配置時的大小相同。
    ///   （因為類似於對齊，[`dealloc`] 必須以相同的佈局 `size` 呼叫。）
    /// * `length` 需要小於或等於 `capacity`。
    /// * 前 `length` 個值必須是型別 `T` 的正確初始化值。
    /// * `capacity` 需要是指標配置時的容量。
    /// * 配置的位元組大小不得超過 `isize::MAX`。
    ///   請參閱 [`pointer::offset`] 的安全文件。
    ///
    /// 這些要求對於任何透過 `Vec<T>` 配置的 `ptr` 始終成立。如果不變量得到維護，
    /// 也允許其他配置來源。
    ///
    /// 違反這些可能會導致問題，例如損壞配置器的內部資料結構。
    /// 例如，從指向 C `char` 陣列（長度為 `size_t`）的指標建立 `Vec<u8>` 通常**不**安全，
    /// 只有在陣列最初由 `Vec` 或 `String` 配置時才安全。
    /// 從 `Vec<u16>` 及其長度建立也不安全，因為配置器關心對齊，而這兩種型別具有不同的對齊。
    /// 緩衝區以對齊 2（針對 `u16`）配置，但轉換為 `Vec<u8>` 後將以對齊 1 釋放。
    /// 為了避免這些問題，通常最好改用 [`NonNull::slice_from_raw_parts`] 進行型別轉換。
    ///
    /// `ptr` 的擁有權實際上轉移給了 `Vec<T>`，它可以隨意釋放、重新配置或更改指標
    /// 所指向的記憶體內容。確保呼叫此函式後沒有其他東西使用該指標。
    ///
    /// [`String`]: crate::string::String
    /// [`alloc::alloc`]: crate::alloc::alloc
    /// [`dealloc`]: crate::alloc::GlobalAlloc::dealloc
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(box_vec_non_null)]
    ///
    /// let v = vec![1, 2, 3];
    ///
    /// // Deconstruct the vector into parts.
    /// let (p, len, cap) = v.into_parts();
    ///
    /// unsafe {
    ///     // Overwrite memory with 4, 5, 6
    ///     for i in 0..len {
    ///         p.add(i).write(4 + i);
    ///     }
    ///
    ///     // Put everything back together into a Vec
    ///     let rebuilt = Vec::from_parts(p, len, cap);
    ///     assert_eq!(rebuilt, [4, 5, 6]);
    /// }
    /// ```
    ///
    /// 使用在其他地方配置的記憶體：
    ///
    /// ```rust
    /// #![feature(box_vec_non_null)]
    ///
    /// use std::alloc::{alloc, Layout};
    /// use std::ptr::NonNull;
    ///
    /// fn main() {
    ///     let layout = Layout::array::<u32>(16).expect("overflow cannot happen");
    ///
    ///     let vec = unsafe {
    ///         let Some(mem) = NonNull::new(alloc(layout).cast::<u32>()) else {
    ///             return;
    ///         };
    ///
    ///         mem.write(1_000_000);
    ///
    ///         Vec::from_parts(mem, 1, 16)
    ///     };
    ///
    ///     assert_eq!(vec, &[1_000_000]);
    ///     assert_eq!(vec.capacity(), 16);
    /// }
    /// ```
    #[inline]
    #[unstable(feature = "box_vec_non_null", issue = "130364")]
    pub unsafe fn from_parts(ptr: NonNull<T>, length: usize, capacity: usize) -> Self {
        unsafe { Self::from_parts_in(ptr, length, capacity, Global) }
    }

    /// 建立一個 `Vec<T>`，其中每個元素是透過在向前遍歷 `Vec<T>` 時以元素索引呼叫 `f` 產生的。
    ///
    /// 這本質上與以下寫法相同：
    ///
    /// ```text
    /// vec![f(0), f(1), f(2), …, f(length - 2), f(length - 1)]
    /// ```
    /// 類似於 `(0..i).map(f)`，只是針對 `Vec<T>` 而非迭代器。
    ///
    /// 如果 `length == 0`，這將產生一個空的 `Vec<T>`，永遠不會呼叫 `f`。
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(vec_from_fn)]
    ///
    /// let vec = Vec::from_fn(5, |i| i);
    ///
    /// // indexes are:  0  1  2  3  4
    /// assert_eq!(vec, [0, 1, 2, 3, 4]);
    ///
    /// let vec2 = Vec::from_fn(8, |i| i * 2);
    ///
    /// // indexes are:   0  1  2  3  4  5   6   7
    /// assert_eq!(vec2, [0, 2, 4, 6, 8, 10, 12, 14]);
    ///
    /// let bool_vec = Vec::from_fn(5, |i| i % 2 == 0);
    ///
    /// // indexes are:       0     1      2     3      4
    /// assert_eq!(bool_vec, [true, false, true, false, true]);
    /// ```
    ///
    /// `Vec<T>` 按升序索引順序生成，從前向後，因此你可以使用帶有可變狀態的閉包：
    /// ```
    /// #![feature(vec_from_fn)]
    ///
    /// let mut state = 1;
    /// let a = Vec::from_fn(6, |_| { let x = state; state *= 2; x });
    ///
    /// assert_eq!(a, [1, 2, 4, 8, 16, 32]);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[inline]
    #[unstable(feature = "vec_from_fn", issue = "149698")]
    pub fn from_fn<F>(length: usize, f: F) -> Self
    where
        F: FnMut(usize) -> T,
    {
        (0..length).map(f).collect()
    }

    /// 將 `Vec<T>` 分解為其原始元件：`(指標, 長度, 容量)`。
    ///
    /// 回傳指向底層資料的原始指標、向量的長度（以元素計）和資料的已配置容量（以元素計）。
    /// 這些參數的順序與 [`from_raw_parts`] 的參數相同。
    ///
    /// 呼叫此函式後，呼叫者負責之前由 `Vec` 管理的記憶體。最常見的方式是使用
    /// [`from_raw_parts`] 函式將原始指標、長度和容量轉換回 `Vec`；更一般地，
    /// 如果 `T` 是非零大小且容量非零，可以使用任何以 `Layout::array::<T>(capacity)`
    /// 佈局呼叫 [`dealloc`] 的方法；如果 `T` 是零大小或容量為零，則無需執行任何操作。
    ///
    /// [`from_raw_parts`]: Vec::from_raw_parts
    /// [`dealloc`]: crate::alloc::GlobalAlloc::dealloc
    ///
    /// # 範例
    ///
    /// ```
    /// let v: Vec<i32> = vec![-1, 0, 1];
    ///
    /// let (ptr, len, cap) = v.into_raw_parts();
    ///
    /// let rebuilt = unsafe {
    ///     // We can now make changes to the components, such as
    ///     // transmuting the raw pointer to a compatible type.
    ///     let ptr = ptr as *mut u32;
    ///
    ///     Vec::from_raw_parts(ptr, len, cap)
    /// };
    /// assert_eq!(rebuilt, [4294967295, 0, 1]);
    /// ```
    #[must_use = "losing the pointer will leak memory"]
    #[stable(feature = "vec_into_raw_parts", since = "1.93.0")]
    pub fn into_raw_parts(self) -> (*mut T, usize, usize) {
        let mut me = ManuallyDrop::new(self);
        (me.as_mut_ptr(), me.len(), me.capacity())
    }

    #[doc(alias = "into_non_null_parts")]
    /// 將 `Vec<T>` 分解為其原始元件：`(NonNull 指標, 長度, 容量)`。
    ///
    /// 回傳指向底層資料的 `NonNull` 指標、向量的長度（以元素計）和資料的已配置容量（以元素計）。
    /// 這些參數的順序與 [`from_parts`] 的參數相同。
    ///
    /// 呼叫此函式後，呼叫者負責之前由 `Vec` 管理的記憶體。唯一的方式是使用 [`from_parts`]
    /// 函式將 `NonNull` 指標、長度和容量轉換回 `Vec`，讓解構子執行清理。
    ///
    /// [`from_parts`]: Vec::from_parts
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(box_vec_non_null)]
    ///
    /// let v: Vec<i32> = vec![-1, 0, 1];
    ///
    /// let (ptr, len, cap) = v.into_parts();
    ///
    /// let rebuilt = unsafe {
    ///     // We can now make changes to the components, such as
    ///     // transmuting the raw pointer to a compatible type.
    ///     let ptr = ptr.cast::<u32>();
    ///
    ///     Vec::from_parts(ptr, len, cap)
    /// };
    /// assert_eq!(rebuilt, [4294967295, 0, 1]);
    /// ```
    #[must_use = "losing the pointer will leak memory"]
    #[unstable(feature = "box_vec_non_null", issue = "130364")]
    pub fn into_parts(self) -> (NonNull<T>, usize, usize) {
        let (ptr, len, capacity) = self.into_raw_parts();
        // SAFETY: A `Vec` always has a non-null pointer.
        (unsafe { NonNull::new_unchecked(ptr) }, len, capacity)
    }

    /// 將 `Vec<T>` 拘留化，使底層記憶體變為唯讀。此方法應在編譯期呼叫。
    /// （如果在執行期呼叫則為空操作）
    ///
    /// 如果 `Vec` 使用的記憶體需要出現在常數的最終值中，則必須呼叫此方法。
    #[unstable(feature = "const_heap", issue = "79597")]
    #[rustc_const_unstable(feature = "const_heap", issue = "79597")]
    pub const fn const_make_global(mut self) -> &'static [T]
    where
        T: Freeze,
    {
        unsafe { core::intrinsics::const_make_global(self.as_mut_ptr().cast()) };
        let me = ManuallyDrop::new(self);
        unsafe { slice::from_raw_parts(me.as_ptr(), me.len) }
    }
}

#[cfg(not(no_global_oom_handling))]
#[rustc_const_unstable(feature = "const_heap", issue = "79597")]
#[rustfmt::skip] // FIXME(fee1-dead): temporary measure before rustfmt is bumped
const impl<T, A: [const] Allocator + [const] Destruct> Vec<T, A> {
    /// 使用提供的配置器，建構一個新的空 `Vec<T, A>`，其容量至少為指定值。
    ///
    /// 向量將能夠在不重新配置的情況下容納至少 `capacity` 個元素。
    /// 此方法允許為比 `capacity` 更多的元素配置。如果 `capacity` 為零，向量不會配置。
    ///
    /// 重要的是要注意，雖然回傳的向量具有指定的最小*容量*，但向量的*長度*為零。
    /// 有關長度和容量之間差異的說明，請參閱*[容量與重新配置]*。
    ///
    /// 如果知道 `Vec` 確切配置的容量很重要，請務必在建構後使用 [`capacity`] 方法。
    ///
    /// 對於 `T` 是零大小型別的 `Vec<T, A>`，不會進行配置，容量將始終為 `usize::MAX`。
    ///
    /// [容量與重新配置]: #capacity-and-reallocation
    /// [`capacity`]: Vec::capacity
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個*位元組*則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(allocator_api)]
    ///
    /// use std::alloc::System;
    ///
    /// let mut vec = Vec::with_capacity_in(10, System);
    ///
    /// // The vector contains no items, even though it has capacity for more
    /// assert_eq!(vec.len(), 0);
    /// assert!(vec.capacity() >= 10);
    ///
    /// // These are all done without reallocating...
    /// for i in 0..10 {
    ///     vec.push(i);
    /// }
    /// assert_eq!(vec.len(), 10);
    /// assert!(vec.capacity() >= 10);
    ///
    /// // ...but this may make the vector reallocate
    /// vec.push(11);
    /// assert_eq!(vec.len(), 11);
    /// assert!(vec.capacity() >= 11);
    ///
    /// // A vector of a zero-sized type will always over-allocate, since no
    /// // allocation is necessary
    /// let vec_units = Vec::<(), System>::with_capacity_in(10, System);
    /// assert_eq!(vec_units.capacity(), usize::MAX);
    /// ```
    #[inline]
    #[unstable(feature = "allocator_api", issue = "32838")]
    pub fn with_capacity_in(capacity: usize, alloc: A) -> Self {
        Vec { buf: RawVec::with_capacity_in(capacity, alloc), len: 0 }
    }

    /// 將元素附加到集合的尾端。
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個*位元組*則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1, 2];
    /// vec.push(3);
    /// assert_eq!(vec, [1, 2, 3]);
    /// ```
    ///
    /// # 時間複雜度
    ///
    /// 需要均攤 *O*(1) 時間。如果推入後向量的長度超過其容量，則需要 *O*(*capacity*)
    /// 時間將向量的元素複製到更大的配置。這個昂貴的操作由它允許的 *capacity* 個 *O*(1)
    /// 插入來抵消。
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_confusables("push_back", "put", "append")]
    pub fn push(&mut self, value: T) {
        let _ = self.push_mut(value);
    }

    /// 將元素附加到集合的尾端，並回傳對它的參考。
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個*位元組*則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(push_mut)]
    ///
    ///
    /// let mut vec = vec![1, 2];
    /// let last = vec.push_mut(3);
    /// assert_eq!(*last, 3);
    /// assert_eq!(vec, [1, 2, 3]);
    ///
    /// let last = vec.push_mut(3);
    /// *last += 1;
    /// assert_eq!(vec, [1, 2, 3, 4]);
    /// ```
    ///
    /// # 時間複雜度
    ///
    /// 需要均攤 *O*(1) 時間。如果推入後向量的長度超過其容量，則需要 *O*(*capacity*)
    /// 時間將向量的元素複製到更大的配置。這個昂貴的操作由它允許的 *capacity* 個 *O*(1)
    /// 插入來抵消。
    #[inline]
    #[unstable(feature = "push_mut", issue = "135974")]
    #[must_use = "if you don't need a reference to the value, use `Vec::push` instead"]
    pub fn push_mut(&mut self, value: T) -> &mut T {
        // Inform codegen that the length does not change across grow_one().
        let len = self.len;
        // This will panic or abort if we would allocate > isize::MAX bytes
        // or if the length increment would overflow for zero-sized types.
        if len == self.buf.capacity() {
            self.buf.grow_one();
        }
        unsafe {
            let end = self.as_mut_ptr().add(len);
            ptr::write(end, value);
            self.len = len + 1;
            // SAFETY: We just wrote a value to the pointer that will live the lifetime of the reference.
            &mut *end
        }
    }
}

impl<T, A: Allocator> Vec<T, A> {
    /// 建構一個新的空 `Vec<T, A>`。
    ///
    /// 在元素被推入之前，向量不會進行配置。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(allocator_api)]
    ///
    /// use std::alloc::System;
    ///
    /// # #[allow(unused_mut)]
    /// let mut vec: Vec<i32, _> = Vec::new_in(System);
    /// ```
    #[inline]
    #[unstable(feature = "allocator_api", issue = "32838")]
    pub const fn new_in(alloc: A) -> Self {
        Vec { buf: RawVec::new_in(alloc), len: 0 }
    }

    /// 使用提供的配置器，建構一個新的空 `Vec<T, A>`，其容量至少為指定值。
    ///
    /// 向量將能夠在不重新配置的情況下容納至少 `capacity` 個元素。
    /// 此方法允許為比 `capacity` 更多的元素配置。如果 `capacity` 為零，向量不會配置。
    ///
    /// # 錯誤
    ///
    /// 如果容量超過 `isize::MAX` 個*位元組*，或配置器回報配置失敗，則回傳錯誤。
    #[inline]
    #[unstable(feature = "allocator_api", issue = "32838")]
    // #[unstable(feature = "try_with_capacity", issue = "91913")]
    pub fn try_with_capacity_in(capacity: usize, alloc: A) -> Result<Self, TryReserveError> {
        Ok(Vec { buf: RawVec::try_with_capacity_in(capacity, alloc)?, len: 0 })
    }

    /// 直接從指標、長度、容量和配置器建立 `Vec<T, A>`。
    ///
    /// # 安全性
    ///
    /// 這非常不安全，因為有許多未被檢查的不變量：
    ///
    /// * `ptr` 必須透過給定的配置器 `alloc` [*當前已配置*]。
    /// * `T` 需要與 `ptr` 配置時具有相同的對齊。
    ///   （`T` 具有較不嚴格的對齊是不夠的，對齊確實需要相等，以滿足 [`dealloc`]
    ///   要求記憶體必須以相同佈局進行配置和釋放。）
    /// * `T` 的大小乘以 `capacity`（即配置的位元組大小）需要與指標配置時的大小相同。
    ///   （因為類似於對齊，[`dealloc`] 必須以相同的佈局 `size` 呼叫。）
    /// * `length` 需要小於或等於 `capacity`。
    /// * 前 `length` 個值必須是型別 `T` 的正確初始化值。
    /// * `capacity` 需要[*符合*]指標配置時的佈局大小。
    /// * 配置的位元組大小不得超過 `isize::MAX`。
    ///   請參閱 [`pointer::offset`] 的安全文件。
    ///
    /// 這些要求對於任何透過 `Vec<T, A>` 配置的 `ptr` 始終成立。如果不變量得到維護，
    /// 也允許其他配置來源。
    ///
    /// 違反這些可能會導致問題，例如損壞配置器的內部資料結構。
    /// 例如，從指向 C `char` 陣列（長度為 `size_t`）的指標建立 `Vec<u8>` **不**安全。
    /// 從 `Vec<u16>` 及其長度建立也不安全，因為配置器關心對齊，而這兩種型別具有不同的對齊。
    /// 緩衝區以對齊 2（針對 `u16`）配置，但轉換為 `Vec<u8>` 後將以對齊 1 釋放。
    ///
    /// `ptr` 的擁有權實際上轉移給了 `Vec<T>`，它可以隨意釋放、重新配置或更改指標
    /// 所指向的記憶體內容。確保呼叫此函式後沒有其他東西使用該指標。
    ///
    /// [`String`]: crate::string::String
    /// [`dealloc`]: crate::alloc::GlobalAlloc::dealloc
    /// [*當前已配置*]: crate::alloc::Allocator#currently-allocated-memory
    /// [*符合*]: crate::alloc::Allocator#memory-fitting
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(allocator_api)]
    ///
    /// use std::alloc::System;
    ///
    /// use std::ptr;
    ///
    /// let mut v = Vec::with_capacity_in(3, System);
    /// v.push(1);
    /// v.push(2);
    /// v.push(3);
    ///
    /// // Deconstruct the vector into parts.
    /// let (p, len, cap, alloc) = v.into_raw_parts_with_alloc();
    ///
    /// unsafe {
    ///     // Overwrite memory with 4, 5, 6
    ///     for i in 0..len {
    ///         ptr::write(p.add(i), 4 + i);
    ///     }
    ///
    ///     // Put everything back together into a Vec
    ///     let rebuilt = Vec::from_raw_parts_in(p, len, cap, alloc.clone());
    ///     assert_eq!(rebuilt, [4, 5, 6]);
    /// }
    /// ```
    ///
    /// 使用在其他地方配置的記憶體：
    ///
    /// ```rust
    /// #![feature(allocator_api)]
    ///
    /// use std::alloc::{AllocError, Allocator, Global, Layout};
    ///
    /// fn main() {
    ///     let layout = Layout::array::<u32>(16).expect("overflow cannot happen");
    ///
    ///     let vec = unsafe {
    ///         let mem = match Global.allocate(layout) {
    ///             Ok(mem) => mem.cast::<u32>().as_ptr(),
    ///             Err(AllocError) => return,
    ///         };
    ///
    ///         mem.write(1_000_000);
    ///
    ///         Vec::from_raw_parts_in(mem, 1, 16, Global)
    ///     };
    ///
    ///     assert_eq!(vec, &[1_000_000]);
    ///     assert_eq!(vec.capacity(), 16);
    /// }
    /// ```
    #[inline]
    #[unstable(feature = "allocator_api", issue = "32838")]
    pub unsafe fn from_raw_parts_in(ptr: *mut T, length: usize, capacity: usize, alloc: A) -> Self {
        ub_checks::assert_unsafe_precondition!(
            check_library_ub,
            "Vec::from_raw_parts_in requires that length <= capacity",
            (length: usize = length, capacity: usize = capacity) => length <= capacity
        );
        unsafe { Vec { buf: RawVec::from_raw_parts_in(ptr, capacity, alloc), len: length } }
    }

    #[doc(alias = "from_non_null_parts_in")]
    /// 直接從 `NonNull` 指標、長度、容量和配置器建立 `Vec<T, A>`。
    ///
    /// # 安全性
    ///
    /// 這非常不安全，因為有許多未被檢查的不變量：
    ///
    /// * `ptr` 必須通過給定的配置器 `alloc` [*當前已配置*]。
    /// * `T` 需要與 `ptr` 配置時具有相同的對齊方式。
    ///   （`T` 具有較不嚴格的對齊方式是不夠的，對齊方式真的需要相等，
    ///   才能滿足記憶體必須以相同佈局配置和釋放的 [`dealloc`] 要求。）
    /// * `T` 的大小乘以 `capacity`（即配置的位元組大小）需要
    ///   與指標配置時的大小相同。（因為類似於對齊方式，
    ///   [`dealloc`] 必須以相同的佈局 `size` 呼叫。）
    /// * `length` 需要小於或等於 `capacity`。
    /// * 前 `length` 個值必須是型別 `T` 的正確初始化值。
    /// * `capacity` 需要[*符合*]指標配置時的佈局大小。
    /// * 配置的位元組大小不得大於 `isize::MAX`。
    ///   請參閱 [`pointer::offset`] 的安全性文件。
    ///
    /// 通過 `Vec<T, A>` 配置的任何 `ptr` 始終滿足這些要求。
    /// 如果不變量得到滿足，也允許其他配置來源。
    ///
    /// 違反這些可能導致問題，例如損壞配置器的內部資料結構。
    /// 例如，從指向 C `char` 陣列的指標和長度 `size_t` 建立 `Vec<u8>` 是 **不** 安全的。
    /// 從 `Vec<u16>` 及其長度建立也不安全，因為配置器關心對齊方式，
    /// 而這兩種型別具有不同的對齊方式。緩衝區以對齊方式 2（針對 `u16`）配置，
    /// 但將其轉換為 `Vec<u8>` 後，它將以對齊方式 1 被釋放。
    ///
    /// `ptr` 的擁有權實際上轉移給了 `Vec<T>`，
    /// 後者可能隨意釋放、重新配置或更改指標指向的記憶體內容。
    /// 確保呼叫此函式後沒有其他任何東西使用該指標。
    ///
    /// [`String`]: crate::string::String
    /// [`dealloc`]: crate::alloc::GlobalAlloc::dealloc
    /// [*當前已配置*]: crate::alloc::Allocator#currently-allocated-memory
    /// [*符合*]: crate::alloc::Allocator#memory-fitting
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(allocator_api, box_vec_non_null)]
    ///
    /// use std::alloc::System;
    ///
    /// let mut v = Vec::with_capacity_in(3, System);
    /// v.push(1);
    /// v.push(2);
    /// v.push(3);
    ///
    /// // Deconstruct the vector into parts.
    /// let (p, len, cap, alloc) = v.into_parts_with_alloc();
    ///
    /// unsafe {
    ///     // Overwrite memory with 4, 5, 6
    ///     for i in 0..len {
    ///         p.add(i).write(4 + i);
    ///     }
    ///
    ///     // Put everything back together into a Vec
    ///     let rebuilt = Vec::from_parts_in(p, len, cap, alloc.clone());
    ///     assert_eq!(rebuilt, [4, 5, 6]);
    /// }
    /// ```
    ///
    /// 使用在其他地方配置的記憶體：
    ///
    /// ```rust
    /// #![feature(allocator_api, box_vec_non_null)]
    ///
    /// use std::alloc::{AllocError, Allocator, Global, Layout};
    ///
    /// fn main() {
    ///     let layout = Layout::array::<u32>(16).expect("overflow cannot happen");
    ///
    ///     let vec = unsafe {
    ///         let mem = match Global.allocate(layout) {
    ///             Ok(mem) => mem.cast::<u32>(),
    ///             Err(AllocError) => return,
    ///         };
    ///
    ///         mem.write(1_000_000);
    ///
    ///         Vec::from_parts_in(mem, 1, 16, Global)
    ///     };
    ///
    ///     assert_eq!(vec, &[1_000_000]);
    ///     assert_eq!(vec.capacity(), 16);
    /// }
    /// ```
    #[inline]
    #[unstable(feature = "allocator_api", issue = "32838")]
    // #[unstable(feature = "box_vec_non_null", issue = "130364")]
    pub unsafe fn from_parts_in(ptr: NonNull<T>, length: usize, capacity: usize, alloc: A) -> Self {
        ub_checks::assert_unsafe_precondition!(
            check_library_ub,
            "Vec::from_parts_in requires that length <= capacity",
            (length: usize = length, capacity: usize = capacity) => length <= capacity
        );
        unsafe { Vec { buf: RawVec::from_nonnull_in(ptr, capacity, alloc), len: length } }
    }

    /// 將 `Vec<T>` 分解為其原始組件：`(指標, 長度, 容量, 配置器)`。
    ///
    /// 回傳底層資料的原始指標、向量的長度（以元素為單位）、
    /// 資料的已配置容量（以元素為單位）以及配置器。這些參數
    /// 與 [`from_raw_parts_in`] 的參數順序相同。
    ///
    /// 呼叫此函式後，呼叫者負責管理先前由 `Vec` 管理的
    /// 記憶體。唯一的方式是使用 [`from_raw_parts_in`] 函式
    /// 將原始指標、長度和容量轉換回 `Vec`，以讓解構子執行清理。
    ///
    /// [`from_raw_parts_in`]: Vec::from_raw_parts_in
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(allocator_api)]
    ///
    /// use std::alloc::System;
    ///
    /// let mut v: Vec<i32, System> = Vec::new_in(System);
    /// v.push(-1);
    /// v.push(0);
    /// v.push(1);
    ///
    /// let (ptr, len, cap, alloc) = v.into_raw_parts_with_alloc();
    ///
    /// let rebuilt = unsafe {
    ///     // We can now make changes to the components, such as
    ///     // transmuting the raw pointer to a compatible type.
    ///     let ptr = ptr as *mut u32;
    ///
    ///     Vec::from_raw_parts_in(ptr, len, cap, alloc)
    /// };
    /// assert_eq!(rebuilt, [4294967295, 0, 1]);
    /// ```
    #[must_use = "losing the pointer will leak memory"]
    #[unstable(feature = "allocator_api", issue = "32838")]
    pub fn into_raw_parts_with_alloc(self) -> (*mut T, usize, usize, A) {
        let mut me = ManuallyDrop::new(self);
        let len = me.len();
        let capacity = me.capacity();
        let ptr = me.as_mut_ptr();
        let alloc = unsafe { ptr::read(me.allocator()) };
        (ptr, len, capacity, alloc)
    }

    #[doc(alias = "into_non_null_parts_with_alloc")]
    /// 將 `Vec<T>` 分解為其原始組件：`(NonNull 指標, 長度, 容量, 配置器)`。
    ///
    /// 回傳底層資料的 `NonNull` 指標、向量的長度（以元素為單位）、
    /// 資料的已配置容量（以元素為單位）以及配置器。這些參數
    /// 與 [`from_parts_in`] 的參數順序相同。
    ///
    /// 呼叫此函式後，呼叫者負責管理先前由 `Vec` 管理的
    /// 記憶體。唯一的方式是使用 [`from_parts_in`] 函式
    /// 將 `NonNull` 指標、長度和容量轉換回 `Vec`，以讓解構子執行清理。
    ///
    /// [`from_parts_in`]: Vec::from_parts_in
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(allocator_api, box_vec_non_null)]
    ///
    /// use std::alloc::System;
    ///
    /// let mut v: Vec<i32, System> = Vec::new_in(System);
    /// v.push(-1);
    /// v.push(0);
    /// v.push(1);
    ///
    /// let (ptr, len, cap, alloc) = v.into_parts_with_alloc();
    ///
    /// let rebuilt = unsafe {
    ///     // We can now make changes to the components, such as
    ///     // transmuting the raw pointer to a compatible type.
    ///     let ptr = ptr.cast::<u32>();
    ///
    ///     Vec::from_parts_in(ptr, len, cap, alloc)
    /// };
    /// assert_eq!(rebuilt, [4294967295, 0, 1]);
    /// ```
    #[must_use = "losing the pointer will leak memory"]
    #[unstable(feature = "allocator_api", issue = "32838")]
    // #[unstable(feature = "box_vec_non_null", issue = "130364")]
    pub fn into_parts_with_alloc(self) -> (NonNull<T>, usize, usize, A) {
        let (ptr, len, capacity, alloc) = self.into_raw_parts_with_alloc();
        // SAFETY: A `Vec` always has a non-null pointer.
        (unsafe { NonNull::new_unchecked(ptr) }, len, capacity, alloc)
    }

    /// 回傳向量在不重新配置記憶體的情況下可以容納的元素總數。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec: Vec<i32> = Vec::with_capacity(10);
    /// vec.push(42);
    /// assert!(vec.capacity() >= 10);
    /// ```
    ///
    /// 含有零大小元素的向量的容量始終為 usize::MAX：
    ///
    /// ```
    /// #[derive(Clone)]
    /// struct ZeroSized;
    ///
    /// fn main() {
    ///     assert_eq!(std::mem::size_of::<ZeroSized>(), 0);
    ///     let v = vec![ZeroSized; 0];
    ///     assert_eq!(v.capacity(), usize::MAX);
    /// }
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_vec_string_slice", since = "1.87.0")]
    pub const fn capacity(&self) -> usize {
        self.buf.capacity()
    }

    /// 為給定的 `Vec<T>` 保留至少可容納 `additional` 個更多元素的容量。
    /// 集合可能保留更多空間，以推測性地避免頻繁的重新配置。呼叫 `reserve` 後，
    /// 容量將大於或等於 `self.len() + additional`。
    /// 如果容量已足夠，則不執行任何操作。
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個 _位元組_，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1];
    /// vec.reserve(10);
    /// assert!(vec.capacity() >= 11);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "vec_reserve"]
    pub fn reserve(&mut self, additional: usize) {
        self.buf.reserve(self.len, additional);
    }

    /// 為給定的 `Vec<T>` 保留至少可容納 `additional` 個更多元素的最小容量。
    /// 與 [`reserve`][Vec::reserve] 不同，此函式不會刻意過度配置以推測性地避免頻繁配置。
    /// 呼叫 `reserve_exact` 後，容量將大於或等於
    /// `self.len() + additional`。如果容量已足夠，則不執行任何操作。
    ///
    /// 請注意，配置器給予集合的空間可能比請求的更多。
    /// 因此，無法依賴容量是精確的最小值。如果預期未來會有插入操作，
    /// 請優先使用 [`reserve`][Vec::reserve]。
    ///
    /// [`reserve`]: Vec::reserve
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個 _位元組_，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1];
    /// vec.reserve_exact(10);
    /// assert!(vec.capacity() >= 11);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn reserve_exact(&mut self, additional: usize) {
        self.buf.reserve_exact(self.len, additional);
    }

    /// 嘗試為給定的 `Vec<T>` 保留至少可容納 `additional` 個更多元素的容量。
    /// 集合可能保留更多空間，以推測性地避免頻繁的重新配置。呼叫 `try_reserve` 後，
    /// 如果回傳 `Ok(())`，容量將大於或等於 `self.len() + additional`。
    /// 如果容量已足夠，則不執行任何操作。即使發生錯誤，此方法也會保留內容。
    ///
    /// # 錯誤
    ///
    /// 如果容量溢位，或配置器回報失敗，則回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::collections::TryReserveError;
    ///
    /// fn process_data(data: &[u32]) -> Result<Vec<u32>, TryReserveError> {
    ///     let mut output = Vec::new();
    ///
    ///     // Pre-reserve the memory, exiting if we can't
    ///     output.try_reserve(data.len())?;
    ///
    ///     // Now we know this can't OOM in the middle of our complex work
    ///     output.extend(data.iter().map(|&val| {
    ///         val * 2 + 5 // very complicated
    ///     }));
    ///
    ///     Ok(output)
    /// }
    /// # process_data(&[1, 2, 3]).expect("why is the test harness OOMing on 12 bytes?");
    /// ```
    #[stable(feature = "try_reserve", since = "1.57.0")]
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.buf.try_reserve(self.len, additional)
    }

    /// 嘗試為給定的 `Vec<T>` 保留至少可容納 `additional` 個元素的最小容量。
    /// 與 [`try_reserve`][Vec::try_reserve] 不同，此函式不會刻意過度配置以推測性地避免頻繁配置。
    /// 呼叫 `try_reserve_exact` 後，如果回傳 `Ok(())`，容量將大於或等於
    /// `self.len() + additional`。如果容量已足夠，則不執行任何操作。
    ///
    /// 請注意，配置器給予集合的空間可能比請求的更多。
    /// 因此，無法依賴容量是精確的最小值。如果預期未來會有插入操作，
    /// 請優先使用 [`try_reserve`][Vec::try_reserve]。
    ///
    /// [`try_reserve`]: Vec::try_reserve
    ///
    /// # 錯誤
    ///
    /// 如果容量溢位，或配置器回報失敗，則回傳錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::collections::TryReserveError;
    ///
    /// fn process_data(data: &[u32]) -> Result<Vec<u32>, TryReserveError> {
    ///     let mut output = Vec::new();
    ///
    ///     // Pre-reserve the memory, exiting if we can't
    ///     output.try_reserve_exact(data.len())?;
    ///
    ///     // Now we know this can't OOM in the middle of our complex work
    ///     output.extend(data.iter().map(|&val| {
    ///         val * 2 + 5 // very complicated
    ///     }));
    ///
    ///     Ok(output)
    /// }
    /// # process_data(&[1, 2, 3]).expect("why is the test harness OOMing on 12 bytes?");
    /// ```
    #[stable(feature = "try_reserve", since = "1.57.0")]
    pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.buf.try_reserve_exact(self.len, additional)
    }

    /// 盡可能縮減向量的容量。
    ///
    /// 此方法的行為取決於配置器，配置器可能就地縮減向量或重新配置。
    /// 結果向量可能仍有一些多餘的容量，就像 [`with_capacity`][Vec::with_capacity] 的情況一樣。
    /// 詳情請參閱 [`Allocator::shrink`]。
    ///
    /// [`with_capacity`]: Vec::with_capacity
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = Vec::with_capacity(10);
    /// vec.extend([1, 2, 3]);
    /// assert!(vec.capacity() >= 10);
    /// vec.shrink_to_fit();
    /// assert!(vec.capacity() >= 3);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn shrink_to_fit(&mut self) {
        // The capacity is never less than the length, and there's nothing to do when
        // they are equal, so we can avoid the panic case in `RawVec::shrink_to_fit`
        // by only calling it with a greater capacity.
        if self.capacity() > self.len {
            self.buf.shrink_to_fit(self.len);
        }
    }

    /// 以下限縮減向量的容量。
    ///
    /// 容量將至少與長度和提供的值中較大者相同。
    ///
    /// 如果目前的容量小於下限，則為無操作。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = Vec::with_capacity(10);
    /// vec.extend([1, 2, 3]);
    /// assert!(vec.capacity() >= 10);
    /// vec.shrink_to(4);
    /// assert!(vec.capacity() >= 4);
    /// vec.shrink_to(0);
    /// assert!(vec.capacity() >= 3);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "shrink_to", since = "1.56.0")]
    pub fn shrink_to(&mut self, min_capacity: usize) {
        if self.capacity() > min_capacity {
            self.buf.shrink_to_fit(cmp::max(self.len, min_capacity));
        }
    }

    /// 將向量轉換為 [`Box<[T]>`][owned slice]（擁有的切片）。
    ///
    /// 在轉換前，此方法像 [`shrink_to_fit`][Vec::shrink_to_fit] 一樣捨棄多餘的容量。
    ///
    /// [owned slice]: Box
    /// [`shrink_to_fit`]: Vec::shrink_to_fit
    ///
    /// # 範例
    ///
    /// ```
    /// let v = vec![1, 2, 3];
    ///
    /// let slice = v.into_boxed_slice();
    /// ```
    ///
    /// 任何多餘的容量都會被移除：
    ///
    /// ```
    /// let mut vec = Vec::with_capacity(10);
    /// vec.extend([1, 2, 3]);
    ///
    /// assert!(vec.capacity() >= 10);
    /// let slice = vec.into_boxed_slice();
    /// assert_eq!(slice.into_vec().capacity(), 3);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn into_boxed_slice(mut self) -> Box<[T], A> {
        unsafe {
            self.shrink_to_fit();
            let me = ManuallyDrop::new(self);
            let buf = ptr::read(&me.buf);
            let len = me.len();
            buf.into_box(len).assume_init()
        }
    }

    /// 縮短向量，保留前 `len` 個元素並捨棄其餘元素。
    ///
    /// 如果 `len` 大於或等於向量的目前長度，則此方法無效。
    ///
    /// [`drain`][Vec::drain] 方法可以模擬 `truncate`，但會回傳多餘的元素而非捨棄它們。
    ///
    /// 請注意，此方法對向量的已配置容量沒有影響。
    ///
    /// # 範例
    ///
    /// 將五個元素的向量截短為兩個元素：
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3, 4, 5];
    /// vec.truncate(2);
    /// assert_eq!(vec, [1, 2]);
    /// ```
    ///
    /// 當 `len` 大於向量目前長度時不會發生截短：
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3];
    /// vec.truncate(8);
    /// assert_eq!(vec, [1, 2, 3]);
    /// ```
    ///
    /// 當 `len == 0` 時截短等同於呼叫 [`clear`][Vec::clear] 方法。
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3];
    /// vec.truncate(0);
    /// assert_eq!(vec, []);
    /// ```
    ///
    /// [`clear`]: Vec::clear
    /// [`drain`]: Vec::drain
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn truncate(&mut self, len: usize) {
        // This is safe because:
        //
        // * the slice passed to `drop_in_place` is valid; the `len > self.len`
        //   case avoids creating an invalid slice, and
        // * the `len` of the vector is shrunk before calling `drop_in_place`,
        //   such that no value will be dropped twice in case `drop_in_place`
        //   were to panic once (if it panics twice, the program aborts).
        unsafe {
            // Note: It's intentional that this is `>` and not `>=`.
            //       Changing it to `>=` has negative performance
            //       implications in some cases. See #78884 for more.
            if len > self.len {
                return;
            }
            let remaining_len = self.len - len;
            let s = ptr::slice_from_raw_parts_mut(self.as_mut_ptr().add(len), remaining_len);
            self.len = len;
            ptr::drop_in_place(s);
        }
    }

    /// 提取包含整個向量的切片。
    ///
    /// 等同於 `&s[..]`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{self, Write};
    /// let buffer = vec![1, 2, 3, 5, 8];
    /// io::sink().write(buffer.as_slice()).unwrap();
    /// ```
    #[inline]
    #[stable(feature = "vec_as_slice", since = "1.7.0")]
    #[rustc_diagnostic_item = "vec_as_slice"]
    #[rustc_const_stable(feature = "const_vec_string_slice", since = "1.87.0")]
    pub const fn as_slice(&self) -> &[T] {
        // SAFETY: `slice::from_raw_parts` requires pointee is a contiguous, aligned buffer of size
        // `len` containing properly-initialized `T`s. Data must not be mutated for the returned
        // lifetime. Further, `len * size_of::<T>` <= `isize::MAX`, and allocation does not
        // "wrap" through overflowing memory addresses.
        //
        // * Vec API guarantees that self.buf:
        //      * contains only properly-initialized items within 0..len
        //      * is aligned, contiguous, and valid for `len` reads
        //      * obeys size and address-wrapping constraints
        //
        // * We only construct `&mut` references to `self.buf` through `&mut self` methods; borrow-
        //   check ensures that it is not possible to mutably alias `self.buf` within the
        //   returned lifetime.
        unsafe {
            // normally this would use `slice::from_raw_parts`, but it's
            // instantiated often enough that avoiding the UB check is worth it
            &*core::intrinsics::aggregate_raw_ptr::<*const [T], _, _>(self.as_ptr(), self.len)
        }
    }

    /// 提取整個向量的可變切片。
    ///
    /// 等同於 `&mut s[..]`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::io::{self, Read};
    /// let mut buffer = vec![0; 3];
    /// io::repeat(0b101).read_exact(buffer.as_mut_slice()).unwrap();
    /// ```
    #[inline]
    #[stable(feature = "vec_as_slice", since = "1.7.0")]
    #[rustc_diagnostic_item = "vec_as_mut_slice"]
    #[rustc_const_stable(feature = "const_vec_string_slice", since = "1.87.0")]
    pub const fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: `slice::from_raw_parts_mut` requires pointee is a contiguous, aligned buffer of
        // size `len` containing properly-initialized `T`s. Data must not be accessed through any
        // other pointer for the returned lifetime. Further, `len * size_of::<T>` <=
        // `ISIZE::MAX` and allocation does not "wrap" through overflowing memory addresses.
        //
        // * Vec API guarantees that self.buf:
        //      * contains only properly-initialized items within 0..len
        //      * is aligned, contiguous, and valid for `len` reads
        //      * obeys size and address-wrapping constraints
        //
        // * We only construct references to `self.buf` through `&self` and `&mut self` methods;
        //   borrow-check ensures that it is not possible to construct a reference to `self.buf`
        //   within the returned lifetime.
        unsafe {
            // normally this would use `slice::from_raw_parts_mut`, but it's
            // instantiated often enough that avoiding the UB check is worth it
            &mut *core::intrinsics::aggregate_raw_ptr::<*mut [T], _, _>(self.as_mut_ptr(), self.len)
        }
    }

    /// 回傳指向向量緩衝區的原始指標，若向量沒有配置記憶體則回傳
    /// 對零大小讀取有效的懸空原始指標。
    ///
    /// 呼叫者必須確保向量的生命週期比此函式回傳的指標更長，否則指標將會懸空。
    /// 修改向量可能導致其緩衝區重新配置，這也會使任何指向它的指標無效。
    ///
    /// 呼叫者還必須確保，使用此指標或從其衍生的任何指標，
    /// 永遠不會對指標（非遞移性地）指向的記憶體進行寫入（除了在 `UnsafeCell` 內部）。
    /// 如果需要修改切片的內容，請使用 [`as_mut_ptr`][Vec::as_mut_ptr]。
    ///
    /// 此方法保證，就別名模型而言，此方法不會具體化對底層切片的參考，
    /// 因此回傳的指標在與其他呼叫 [`as_ptr`][Vec::as_ptr]、[`as_mut_ptr`][Vec::as_mut_ptr]
    /// 和 [`as_non_null`][Vec::as_non_null] 混合使用時仍保持有效。
    /// 請注意，呼叫其他會具體化對切片的可變參考的方法，
    /// 或對您計劃通過此指標存取的特定元素的可變參考，
    /// 以及寫入這些元素，仍可能使此指標無效。
    /// 請參閱下面的第二個範例，了解如何使用此保證。
    ///
    ///
    /// # 範例
    ///
    /// ```
    /// let x = vec![1, 2, 4];
    /// let x_ptr = x.as_ptr();
    ///
    /// unsafe {
    ///     for i in 0..x.len() {
    ///         assert_eq!(*x_ptr.add(i), 1 << i);
    ///     }
    /// }
    /// ```
    ///
    /// 由於別名保證，以下程式碼是合法的：
    ///
    /// ```rust
    /// unsafe {
    ///     let mut v = vec![0, 1, 2];
    ///     let ptr1 = v.as_ptr();
    ///     let _ = ptr1.read();
    ///     let ptr2 = v.as_mut_ptr().offset(2);
    ///     ptr2.write(2);
    ///     // Notably, the write to `ptr2` did *not* invalidate `ptr1`
    ///     // because it mutated a different element:
    ///     let _ = ptr1.read();
    /// }
    /// ```
    ///
    /// [`as_mut_ptr`]: Vec::as_mut_ptr
    /// [`as_ptr`]: Vec::as_ptr
    /// [`as_non_null`]: Vec::as_non_null
    #[stable(feature = "vec_as_ptr", since = "1.37.0")]
    #[rustc_const_stable(feature = "const_vec_string_slice", since = "1.87.0")]
    #[rustc_never_returns_null_ptr]
    #[rustc_as_ptr]
    #[inline]
    pub const fn as_ptr(&self) -> *const T {
        // We shadow the slice method of the same name to avoid going through
        // `deref`, which creates an intermediate reference.
        self.buf.ptr()
    }

    /// 回傳指向向量緩衝區的原始可變指標，若向量沒有配置記憶體則回傳
    /// 對零大小讀取有效的懸空原始指標。
    ///
    /// 呼叫者必須確保向量的生命週期比此函式回傳的指標更長，否則指標將會懸空。
    /// 修改向量可能導致其緩衝區重新配置，這也會使任何指向它的指標無效。
    ///
    /// 此方法保證，就別名模型而言，此方法不會具體化對底層切片的參考，
    /// 因此回傳的指標在與其他呼叫 [`as_ptr`][Vec::as_ptr]、[`as_mut_ptr`][Vec::as_mut_ptr]
    /// 和 [`as_non_null`][Vec::as_non_null] 混合使用時仍保持有效。
    /// 請注意，呼叫其他會具體化對切片的參考的方法，
    /// 或對您計劃通過此指標存取的特定元素的參考，仍可能使此指標無效。
    /// 請參閱下面的第二個範例，了解如何使用此保證。
    ///
    /// 此方法還保證，只要 `T` 不是零大小且容量非零，
    /// 就可以使用 `Layout::array::<T>(capacity)` 的佈局將指標傳入 [`dealloc`]
    /// 以釋放後端記憶體。若這樣做，請注意不要執行 `Vec` 的解構子，
    /// 因為丟棄它會導致雙重釋放。將 `Vec` 包裝在 [`ManuallyDrop`] 中是實現此目的的典型方式。
    ///
    /// # 範例
    ///
    /// ```
    /// // Allocate vector big enough for 4 elements.
    /// let size = 4;
    /// let mut x: Vec<i32> = Vec::with_capacity(size);
    /// let x_ptr = x.as_mut_ptr();
    ///
    /// // Initialize elements via raw pointer writes, then set length.
    /// unsafe {
    ///     for i in 0..size {
    ///         *x_ptr.add(i) = i as i32;
    ///     }
    ///     x.set_len(size);
    /// }
    /// assert_eq!(&*x, &[0, 1, 2, 3]);
    /// ```
    ///
    /// 由於別名保證，以下程式碼是合法的：
    ///
    /// ```rust
    /// unsafe {
    ///     let mut v = vec![0];
    ///     let ptr1 = v.as_mut_ptr();
    ///     ptr1.write(1);
    ///     let ptr2 = v.as_mut_ptr();
    ///     ptr2.write(2);
    ///     // Notably, the write to `ptr2` did *not* invalidate `ptr1`:
    ///     ptr1.write(3);
    /// }
    /// ```
    ///
    /// 使用 [`Box`]（內部使用 [`dealloc`]）釋放向量：
    ///
    /// ```
    /// use std::mem::{ManuallyDrop, MaybeUninit};
    ///
    /// let mut v = ManuallyDrop::new(vec![0, 1, 2]);
    /// let ptr = v.as_mut_ptr();
    /// let capacity = v.capacity();
    /// let slice_ptr: *mut [MaybeUninit<i32>] =
    ///     std::ptr::slice_from_raw_parts_mut(ptr.cast(), capacity);
    /// drop(unsafe { Box::from_raw(slice_ptr) });
    /// ```
    ///
    /// [`as_mut_ptr`]: Vec::as_mut_ptr
    /// [`as_ptr`]: Vec::as_ptr
    /// [`as_non_null`]: Vec::as_non_null
    /// [`dealloc`]: crate::alloc::GlobalAlloc::dealloc
    /// [`ManuallyDrop`]: core::mem::ManuallyDrop
    #[stable(feature = "vec_as_ptr", since = "1.37.0")]
    #[rustc_const_stable(feature = "const_vec_string_slice", since = "1.87.0")]
    #[rustc_never_returns_null_ptr]
    #[rustc_as_ptr]
    #[inline]
    pub const fn as_mut_ptr(&mut self) -> *mut T {
        // We shadow the slice method of the same name to avoid going through
        // `deref_mut`, which creates an intermediate reference.
        self.buf.ptr()
    }

    /// 回傳指向向量緩衝區的 `NonNull` 指標，若向量沒有配置記憶體則回傳
    /// 對零大小讀取有效的懸空 `NonNull` 指標。
    ///
    /// 呼叫者必須確保向量的生命週期比此函式回傳的指標更長，否則指標將會懸空。
    /// 修改向量可能導致其緩衝區重新配置，這也會使任何指向它的指標無效。
    ///
    /// 此方法保證，就別名模型而言，此方法不會具體化對底層切片的參考，
    /// 因此回傳的指標在與其他呼叫 [`as_ptr`][Vec::as_ptr]、[`as_mut_ptr`][Vec::as_mut_ptr]
    /// 和 [`as_non_null`][Vec::as_non_null] 混合使用時仍保持有效。
    /// 請注意，呼叫其他會具體化對切片的參考的方法，
    /// 或對您計劃通過此指標存取的特定元素的參考，仍可能使此指標無效。
    /// 請參閱下面的第二個範例，了解如何使用此保證。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(box_vec_non_null)]
    ///
    /// // Allocate vector big enough for 4 elements.
    /// let size = 4;
    /// let mut x: Vec<i32> = Vec::with_capacity(size);
    /// let x_ptr = x.as_non_null();
    ///
    /// // Initialize elements via raw pointer writes, then set length.
    /// unsafe {
    ///     for i in 0..size {
    ///         x_ptr.add(i).write(i as i32);
    ///     }
    ///     x.set_len(size);
    /// }
    /// assert_eq!(&*x, &[0, 1, 2, 3]);
    /// ```
    ///
    /// 由於別名保證，以下程式碼是合法的：
    ///
    /// ```rust
    /// #![feature(box_vec_non_null)]
    ///
    /// unsafe {
    ///     let mut v = vec![0];
    ///     let ptr1 = v.as_non_null();
    ///     ptr1.write(1);
    ///     let ptr2 = v.as_non_null();
    ///     ptr2.write(2);
    ///     // Notably, the write to `ptr2` did *not* invalidate `ptr1`:
    ///     ptr1.write(3);
    /// }
    /// ```
    ///
    /// [`as_mut_ptr`]: Vec::as_mut_ptr
    /// [`as_ptr`]: Vec::as_ptr
    /// [`as_non_null`]: Vec::as_non_null
    #[unstable(feature = "box_vec_non_null", issue = "130364")]
    #[rustc_const_unstable(feature = "box_vec_non_null", issue = "130364")]
    #[inline]
    pub const fn as_non_null(&mut self) -> NonNull<T> {
        self.buf.non_null()
    }

    /// 回傳對底層配置器的參考。
    #[unstable(feature = "allocator_api", issue = "32838")]
    #[inline]
    pub fn allocator(&self) -> &A {
        self.buf.allocator()
    }

    /// 強制將向量的長度設為 `new_len`。
    ///
    /// 這是一個低階操作，不維護型別的任何正常不變量。通常應使用安全操作
    /// 來更改向量的長度，例如 [`truncate`][Vec::truncate]、[`resize`][Vec::resize]、
    /// [`extend`][Extend::extend] 或 [`clear`][Vec::clear]。
    ///
    /// [`truncate`]: Vec::truncate
    /// [`resize`]: Vec::resize
    /// [`extend`]: Extend::extend
    /// [`clear`]: Vec::clear
    ///
    /// # 安全性
    ///
    /// - `new_len` 必須小於或等於 [`capacity()`][Vec::capacity]。
    /// - `old_len..new_len` 範圍內的元素必須已初始化。
    ///
    /// [`capacity()`]: Vec::capacity
    ///
    /// # 範例
    ///
    /// 請參閱 [`spare_capacity_mut()`][Vec::spare_capacity_mut] 以了解安全初始化容量元素
    /// 並使用此方法的範例。
    ///
    /// `set_len()` 在向量作為其他程式碼的緩衝區時很有用，尤其是在 FFI 中：
    ///
    /// ```no_run
    /// # #![allow(dead_code)]
    /// # // This is just a minimal skeleton for the doc example;
    /// # // don't use this as a starting point for a real library.
    /// # pub struct StreamWrapper { strm: *mut std::ffi::c_void }
    /// # const Z_OK: i32 = 0;
    /// # unsafe extern "C" {
    /// #     fn deflateGetDictionary(
    /// #         strm: *mut std::ffi::c_void,
    /// #         dictionary: *mut u8,
    /// #         dictLength: *mut usize,
    /// #     ) -> i32;
    /// # }
    /// # impl StreamWrapper {
    /// pub fn get_dictionary(&self) -> Option<Vec<u8>> {
    ///     // Per the FFI method's docs, "32768 bytes is always enough".
    ///     let mut dict = Vec::with_capacity(32_768);
    ///     let mut dict_length = 0;
    ///     // SAFETY: When `deflateGetDictionary` returns `Z_OK`, it holds that:
    ///     // 1. `dict_length` elements were initialized.
    ///     // 2. `dict_length` <= the capacity (32_768)
    ///     // which makes `set_len` safe to call.
    ///     unsafe {
    ///         // Make the FFI call...
    ///         let r = deflateGetDictionary(self.strm, dict.as_mut_ptr(), &mut dict_length);
    ///         if r == Z_OK {
    ///             // ...and update the length to what was initialized.
    ///             dict.set_len(dict_length);
    ///             Some(dict)
    ///         } else {
    ///             None
    ///         }
    ///     }
    /// }
    /// # }
    /// ```
    ///
    /// 雖然以下範例是安全的，但由於在呼叫 `set_len` 之前沒有釋放內部向量，
    /// 會造成記憶體洩漏：
    ///
    /// ```
    /// let mut vec = vec![vec![1, 0, 0],
    ///                    vec![0, 1, 0],
    ///                    vec![0, 0, 1]];
    /// // SAFETY:
    /// // 1. `old_len..0` is empty so no elements need to be initialized.
    /// // 2. `0 <= capacity` always holds whatever `capacity` is.
    /// unsafe {
    ///     vec.set_len(0);
    /// #   // FIXME(https://github.com/rust-lang/miri/issues/3670):
    /// #   // use -Zmiri-disable-leak-check instead of unleaking in tests meant to leak.
    /// #   vec.set_len(3);
    /// }
    /// ```
    ///
    /// 通常，在這種情況下應使用 [`clear`][Vec::clear] 來正確地丟棄內容，從而避免記憶體洩漏。
    ///
    /// [`spare_capacity_mut()`]: Vec::spare_capacity_mut
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub unsafe fn set_len(&mut self, new_len: usize) {
        ub_checks::assert_unsafe_precondition!(
            check_library_ub,
            "Vec::set_len requires that new_len <= capacity()",
            (new_len: usize = new_len, capacity: usize = self.capacity()) => new_len <= capacity
        );

        self.len = new_len;
    }

    /// 從向量中移除一個元素並回傳它。
    ///
    /// 被移除的元素由向量的最後一個元素替換。
    ///
    /// 這不會保留其餘元素的順序，但是 *O*(1)。
    /// 如果需要保留元素順序，請改用 [`remove`][Vec::remove]。
    ///
    /// [`remove`]: Vec::remove
    ///
    /// # Panics
    ///
    /// 如果 `index` 超出範圍，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = vec!["foo", "bar", "baz", "qux"];
    ///
    /// assert_eq!(v.swap_remove(1), "bar");
    /// assert_eq!(v, ["foo", "qux", "baz"]);
    ///
    /// assert_eq!(v.swap_remove(0), "foo");
    /// assert_eq!(v, ["baz", "qux"]);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn swap_remove(&mut self, index: usize) -> T {
        #[cold]
        #[cfg_attr(not(panic = "immediate-abort"), inline(never))]
        #[optimize(size)]
        fn assert_failed(index: usize, len: usize) -> ! {
            panic!("swap_remove index (is {index}) should be < len (is {len})");
        }

        let len = self.len();
        if index >= len {
            assert_failed(index, len);
        }
        unsafe {
            // We replace self[index] with the last element. Note that if the
            // bounds check above succeeds there must be a last element (which
            // can be self[index] itself).
            let value = ptr::read(self.as_ptr().add(index));
            let base_ptr = self.as_mut_ptr();
            ptr::copy(base_ptr.add(len - 1), base_ptr.add(index), 1);
            self.set_len(len - 1);
            value
        }
    }

    /// 在向量中的位置 `index` 處插入一個元素，將其後所有元素向右移動。
    ///
    /// # Panics
    ///
    /// 如果 `index > len`，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec!['a', 'b', 'c'];
    /// vec.insert(1, 'd');
    /// assert_eq!(vec, ['a', 'd', 'b', 'c']);
    /// vec.insert(4, 'e');
    /// assert_eq!(vec, ['a', 'd', 'b', 'c', 'e']);
    /// ```
    ///
    /// # 時間複雜度
    ///
    /// 需要 *O*([`Vec::len`]) 時間。插入索引後的所有項目必須向右移動。
    /// 最壞情況下，當插入索引為 0 時，所有元素都需要移動。
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[track_caller]
    pub fn insert(&mut self, index: usize, element: T) {
        let _ = self.insert_mut(index, element);
    }

    /// 在向量中的位置 `index` 處插入一個元素，將其後所有元素向右移動，
    /// 並回傳對新元素的參考。
    ///
    /// # Panics
    ///
    /// 如果 `index > len`，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(push_mut)]
    /// let mut vec = vec![1, 3, 5, 9];
    /// let x = vec.insert_mut(3, 6);
    /// *x += 1;
    /// assert_eq!(vec, [1, 3, 5, 7, 9]);
    /// ```
    ///
    /// # 時間複雜度
    ///
    /// 需要 *O*([`Vec::len`]) 時間。插入索引後的所有項目必須向右移動。
    /// 最壞情況下，當插入索引為 0 時，所有元素都需要移動。
    #[cfg(not(no_global_oom_handling))]
    #[inline]
    #[unstable(feature = "push_mut", issue = "135974")]
    #[track_caller]
    #[must_use = "if you don't need a reference to the value, use `Vec::insert` instead"]
    pub fn insert_mut(&mut self, index: usize, element: T) -> &mut T {
        #[cold]
        #[cfg_attr(not(panic = "immediate-abort"), inline(never))]
        #[track_caller]
        #[optimize(size)]
        fn assert_failed(index: usize, len: usize) -> ! {
            panic!("insertion index (is {index}) should be <= len (is {len})");
        }

        let len = self.len();
        if index > len {
            assert_failed(index, len);
        }

        // space for the new element
        if len == self.buf.capacity() {
            self.buf.grow_one();
        }

        unsafe {
            // infallible
            // The spot to put the new value
            let p = self.as_mut_ptr().add(index);
            {
                if index < len {
                    // Shift everything over to make space. (Duplicating the
                    // `index`th element into two consecutive places.)
                    ptr::copy(p, p.add(1), len - index);
                }
                // Write it in, overwriting the first copy of the `index`th
                // element.
                ptr::write(p, element);
            }
            self.set_len(len + 1);
            &mut *p
        }
    }

    /// 移除並回傳向量中位置 `index` 處的元素，將其後所有元素向左移動。
    ///
    /// 注意：由於這會移動其餘元素，最壞情況下的效能為 *O*(*n*)。
    /// 如果不需要保留元素順序，請改用 [`swap_remove`][Vec::swap_remove]。
    /// 如果您想從 `Vec` 的開頭移除元素，請考慮改用
    /// [`VecDeque::pop_front`][crate::collections::VecDeque::pop_front]。
    ///
    /// [`swap_remove`]: Vec::swap_remove
    /// [`VecDeque::pop_front`]: crate::collections::VecDeque::pop_front
    ///
    /// # Panics
    ///
    /// 如果 `index` 超出範圍，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = vec!['a', 'b', 'c'];
    /// assert_eq!(v.remove(1), 'b');
    /// assert_eq!(v, ['a', 'c']);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[track_caller]
    #[rustc_confusables("delete", "take")]
    pub fn remove(&mut self, index: usize) -> T {
        #[cold]
        #[cfg_attr(not(panic = "immediate-abort"), inline(never))]
        #[track_caller]
        #[optimize(size)]
        fn assert_failed(index: usize, len: usize) -> ! {
            panic!("removal index (is {index}) should be < len (is {len})");
        }

        match self.try_remove(index) {
            Some(elem) => elem,
            None => assert_failed(index, self.len()),
        }
    }

    /// 移除並回傳向量中位置 `index` 處的元素，將其後所有元素向左移動，
    /// 若不存在則回傳 [`None`]。
    ///
    /// 注意：由於這會移動其餘元素，最壞情況下的效能為 *O*(*n*)。
    /// 如果您想從 `Vec` 的開頭移除元素，請考慮改用
    /// [`VecDeque::pop_front`][crate::collections::VecDeque::pop_front]。
    ///
    /// [`VecDeque::pop_front`]: crate::collections::VecDeque::pop_front
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(vec_try_remove)]
    /// let mut v = vec![1, 2, 3];
    /// assert_eq!(v.try_remove(0), Some(1));
    /// assert_eq!(v.try_remove(2), None);
    /// ```
    #[unstable(feature = "vec_try_remove", issue = "146954")]
    #[rustc_confusables("delete", "take", "remove")]
    pub fn try_remove(&mut self, index: usize) -> Option<T> {
        let len = self.len();
        if index >= len {
            return None;
        }
        unsafe {
            // infallible
            let ret;
            {
                // the place we are taking from.
                let ptr = self.as_mut_ptr().add(index);
                // copy it out, unsafely having a copy of the value on
                // the stack and in the vector at the same time.
                ret = ptr::read(ptr);

                // Shift everything down to fill in that spot.
                ptr::copy(ptr.add(1), ptr, len - index - 1);
            }
            self.set_len(len - 1);
            Some(ret)
        }
    }

    /// 只保留謂詞指定的元素。
    ///
    /// 換句話說，移除所有 `f(&e)` 回傳 `false` 的元素 `e`。
    /// 此方法就地操作，按照原始順序恰好訪問每個元素一次，
    /// 並保留被保留元素的順序。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3, 4];
    /// vec.retain(|&x| x % 2 == 0);
    /// assert_eq!(vec, [2, 4]);
    /// ```
    ///
    /// 因為元素按照原始順序恰好被訪問一次，
    /// 可以使用外部狀態來決定保留哪些元素。
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3, 4, 5];
    /// let keep = [false, true, true, false, true];
    /// let mut iter = keep.iter();
    /// vec.retain(|_| *iter.next().unwrap());
    /// assert_eq!(vec, [2, 3, 5]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(&T) -> bool,
    {
        self.retain_mut(|elem| f(elem));
    }

    /// 只保留謂詞指定的元素，向謂詞傳遞可變參考。
    ///
    /// 換句話說，移除所有 `f(&mut e)` 回傳 `false` 的元素 `e`。
    /// 此方法就地操作，按照原始順序恰好訪問每個元素一次，
    /// 並保留被保留元素的順序。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3, 4];
    /// vec.retain_mut(|x| if *x <= 3 {
    ///     *x += 1;
    ///     true
    /// } else {
    ///     false
    /// });
    /// assert_eq!(vec, [2, 3, 4]);
    /// ```
    #[stable(feature = "vec_retain_mut", since = "1.61.0")]
    pub fn retain_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut T) -> bool,
    {
        let original_len = self.len();

        if original_len == 0 {
            // Empty case: explicit return allows better optimization, vs letting compiler infer it
            return;
        }

        // Vec: [Kept, Kept, Hole, Hole, Hole, Hole, Unchecked, Unchecked]
        //      |            ^- write                ^- read             |
        //      |<-              original_len                          ->|
        // Kept: Elements which predicate returns true on.
        // Hole: Moved or dropped element slot.
        // Unchecked: Unchecked valid elements.
        //
        // This drop guard will be invoked when predicate or `drop` of element panicked.
        // It shifts unchecked elements to cover holes and `set_len` to the correct length.
        // In cases when predicate and `drop` never panick, it will be optimized out.
        struct PanicGuard<'a, T, A: Allocator> {
            v: &'a mut Vec<T, A>,
            read: usize,
            write: usize,
            original_len: usize,
        }

        impl<T, A: Allocator> Drop for PanicGuard<'_, T, A> {
            #[cold]
            fn drop(&mut self) {
                let remaining = self.original_len - self.read;
                // SAFETY: Trailing unchecked items must be valid since we never touch them.
                unsafe {
                    ptr::copy(
                        self.v.as_ptr().add(self.read),
                        self.v.as_mut_ptr().add(self.write),
                        remaining,
                    );
                }
                // SAFETY: After filling holes, all items are in contiguous memory.
                unsafe {
                    self.v.set_len(self.write + remaining);
                }
            }
        }

        let mut read = 0;
        loop {
            // SAFETY: read < original_len
            let cur = unsafe { self.get_unchecked_mut(read) };
            if hint::unlikely(!f(cur)) {
                break;
            }
            read += 1;
            if read == original_len {
                // All elements are kept, return early.
                return;
            }
        }

        // Critical section starts here and at least one element is going to be removed.
        // Advance `g.read` early to avoid double drop if `drop_in_place` panicked.
        let mut g = PanicGuard { v: self, read: read + 1, write: read, original_len };
        // SAFETY: previous `read` is always less than original_len.
        unsafe { ptr::drop_in_place(&mut *g.v.as_mut_ptr().add(read)) };

        while g.read < g.original_len {
            // SAFETY: `read` is always less than original_len.
            let cur = unsafe { &mut *g.v.as_mut_ptr().add(g.read) };
            if !f(cur) {
                // Advance `read` early to avoid double drop if `drop_in_place` panicked.
                g.read += 1;
                // SAFETY: We never touch this element again after dropped.
                unsafe { ptr::drop_in_place(cur) };
            } else {
                // SAFETY: `read` > `write`, so the slots don't overlap.
                // We use copy for move, and never touch the source element again.
                unsafe {
                    let hole = g.v.as_mut_ptr().add(g.write);
                    ptr::copy_nonoverlapping(cur, hole, 1);
                }
                g.write += 1;
                g.read += 1;
            }
        }

        // We are leaving the critical section and no panic happened,
        // Commit the length change and forget the guard.
        // SAFETY: `write` is always less than or equal to original_len.
        unsafe { g.v.set_len(g.write) };
        mem::forget(g);
    }

    /// 移除向量中解析為相同鍵的連續元素中，除第一個以外的所有元素。
    ///
    /// 如果向量已排序，這將移除所有重複項。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![10, 20, 21, 30, 20];
    ///
    /// vec.dedup_by_key(|i| *i / 10);
    ///
    /// assert_eq!(vec, [10, 20, 30, 20]);
    /// ```
    #[stable(feature = "dedup_by", since = "1.16.0")]
    #[inline]
    pub fn dedup_by_key<F, K>(&mut self, mut key: F)
    where
        F: FnMut(&mut T) -> K,
        K: PartialEq,
    {
        self.dedup_by(|a, b| key(a) == key(b))
    }

    /// 移除向量中滿足給定相等關係的連續元素中，除第一個以外的所有元素。
    ///
    /// `same_bucket` 函式被傳入對向量中兩個元素的參考，必須確定元素是否相等。
    /// 元素以與切片中相反的順序傳入，因此如果 `same_bucket(a, b)` 回傳 `true`，則移除 `a`。
    ///
    /// 如果向量已排序，這將移除所有重複項。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec!["foo", "bar", "Bar", "baz", "bar"];
    ///
    /// vec.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    ///
    /// assert_eq!(vec, ["foo", "bar", "baz", "bar"]);
    /// ```
    #[stable(feature = "dedup_by", since = "1.16.0")]
    pub fn dedup_by<F>(&mut self, mut same_bucket: F)
    where
        F: FnMut(&mut T, &mut T) -> bool,
    {
        let len = self.len();
        if len <= 1 {
            return;
        }

        // Check if we ever want to remove anything.
        // This allows to use copy_non_overlapping in next cycle.
        // And avoids any memory writes if we don't need to remove anything.
        let mut first_duplicate_idx: usize = 1;
        let start = self.as_mut_ptr();
        while first_duplicate_idx != len {
            let found_duplicate = unsafe {
                // SAFETY: first_duplicate always in range [1..len)
                // Note that we start iteration from 1 so we never overflow.
                let prev = start.add(first_duplicate_idx.wrapping_sub(1));
                let current = start.add(first_duplicate_idx);
                // We explicitly say in docs that references are reversed.
                same_bucket(&mut *current, &mut *prev)
            };
            if found_duplicate {
                break;
            }
            first_duplicate_idx += 1;
        }
        // Don't need to remove anything.
        // We cannot get bigger than len.
        if first_duplicate_idx == len {
            return;
        }

        /* INVARIANT: vec.len() > read > write > write-1 >= 0 */
        struct FillGapOnDrop<'a, T, A: core::alloc::Allocator> {
            /* Offset of the element we want to check if it is duplicate */
            read: usize,

            /* Offset of the place where we want to place the non-duplicate
             * when we find it. */
            write: usize,

            /* The Vec that would need correction if `same_bucket` panicked */
            vec: &'a mut Vec<T, A>,
        }

        impl<'a, T, A: core::alloc::Allocator> Drop for FillGapOnDrop<'a, T, A> {
            fn drop(&mut self) {
                /* This code gets executed when `same_bucket` panics */

                /* SAFETY: invariant guarantees that `read - write`
                 * and `len - read` never overflow and that the copy is always
                 * in-bounds. */
                unsafe {
                    let ptr = self.vec.as_mut_ptr();
                    let len = self.vec.len();

                    /* How many items were left when `same_bucket` panicked.
                     * Basically vec[read..].len() */
                    let items_left = len.wrapping_sub(self.read);

                    /* Pointer to first item in vec[write..write+items_left] slice */
                    let dropped_ptr = ptr.add(self.write);
                    /* Pointer to first item in vec[read..] slice */
                    let valid_ptr = ptr.add(self.read);

                    /* Copy `vec[read..]` to `vec[write..write+items_left]`.
                     * The slices can overlap, so `copy_nonoverlapping` cannot be used */
                    ptr::copy(valid_ptr, dropped_ptr, items_left);

                    /* How many items have been already dropped
                     * Basically vec[read..write].len() */
                    let dropped = self.read.wrapping_sub(self.write);

                    self.vec.set_len(len - dropped);
                }
            }
        }

        /* Drop items while going through Vec, it should be more efficient than
         * doing slice partition_dedup + truncate */

        // Construct gap first and then drop item to avoid memory corruption if `T::drop` panics.
        let mut gap =
            FillGapOnDrop { read: first_duplicate_idx + 1, write: first_duplicate_idx, vec: self };
        unsafe {
            // SAFETY: we checked that first_duplicate_idx in bounds before.
            // If drop panics, `gap` would remove this item without drop.
            ptr::drop_in_place(start.add(first_duplicate_idx));
        }

        /* SAFETY: Because of the invariant, read_ptr, prev_ptr and write_ptr
         * are always in-bounds and read_ptr never aliases prev_ptr */
        unsafe {
            while gap.read < len {
                let read_ptr = start.add(gap.read);
                let prev_ptr = start.add(gap.write.wrapping_sub(1));

                // We explicitly say in docs that references are reversed.
                let found_duplicate = same_bucket(&mut *read_ptr, &mut *prev_ptr);
                if found_duplicate {
                    // Increase `gap.read` now since the drop may panic.
                    gap.read += 1;
                    /* We have found duplicate, drop it in-place */
                    ptr::drop_in_place(read_ptr);
                } else {
                    let write_ptr = start.add(gap.write);

                    /* read_ptr cannot be equal to write_ptr because at this point
                     * we guaranteed to skip at least one element (before loop starts).
                     */
                    ptr::copy_nonoverlapping(read_ptr, write_ptr, 1);

                    /* We have filled that place, so go further */
                    gap.write += 1;
                    gap.read += 1;
                }
            }

            /* Technically we could let `gap` clean up with its Drop, but
             * when `same_bucket` is guaranteed to not panic, this bloats a little
             * the codegen, so we just do it manually */
            gap.vec.set_len(gap.write);
            mem::forget(gap);
        }
    }

    /// 若有足夠的剩餘容量，則附加一個元素並回傳對它的參考，
    /// 否則回傳包含該元素的錯誤。
    ///
    /// 與 [`push`][Vec::push] 不同，當容量不足時此方法不會重新配置記憶體。
    /// 呼叫者應使用 [`reserve`][Vec::reserve] 或 [`try_reserve`][Vec::try_reserve]
    /// 來確保有足夠的容量。
    ///
    /// [`push`]: Vec::push
    /// [`reserve`]: Vec::reserve
    /// [`try_reserve`]: Vec::try_reserve
    ///
    /// # 範例
    ///
    /// [`FromIterator`] 的手動、無 panic 替代方案：
    ///
    /// ```
    /// #![feature(vec_push_within_capacity)]
    ///
    /// use std::collections::TryReserveError;
    /// fn from_iter_fallible<T>(iter: impl Iterator<Item=T>) -> Result<Vec<T>, TryReserveError> {
    ///     let mut vec = Vec::new();
    ///     for value in iter {
    ///         if let Err(value) = vec.push_within_capacity(value) {
    ///             vec.try_reserve(1)?;
    ///             // this cannot fail, the previous line either returned or added at least 1 free slot
    ///             let _ = vec.push_within_capacity(value);
    ///         }
    ///     }
    ///     Ok(vec)
    /// }
    /// assert_eq!(from_iter_fallible(0..100), Ok(Vec::from_iter(0..100)));
    /// ```
    ///
    /// # 時間複雜度
    ///
    /// 需要 *O*(1) 時間。
    #[inline]
    #[unstable(feature = "vec_push_within_capacity", issue = "100486")]
    // #[unstable(feature = "push_mut", issue = "135974")]
    pub fn push_within_capacity(&mut self, value: T) -> Result<&mut T, T> {
        if self.len == self.buf.capacity() {
            return Err(value);
        }

        unsafe {
            let end = self.as_mut_ptr().add(self.len);
            ptr::write(end, value);
            self.len += 1;

            // SAFETY: We just wrote a value to the pointer that will live the lifetime of the reference.
            Ok(&mut *end)
        }
    }

    /// 從向量中移除最後一個元素並回傳它，若向量為空則回傳 [`None`]。
    ///
    /// 如果您想彈出第一個元素，請考慮改用
    /// [`VecDeque::pop_front`][crate::collections::VecDeque::pop_front]。
    ///
    /// [`VecDeque::pop_front`]: crate::collections::VecDeque::pop_front
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3];
    /// assert_eq!(vec.pop(), Some(3));
    /// assert_eq!(vec, [1, 2]);
    /// ```
    ///
    /// # 時間複雜度
    ///
    /// 需要 *O*(1) 時間。
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "vec_pop"]
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            None
        } else {
            unsafe {
                self.len -= 1;
                core::hint::assert_unchecked(self.len < self.capacity());
                Some(ptr::read(self.as_ptr().add(self.len())))
            }
        }
    }

    /// 若謂詞回傳 `true`，則移除並回傳向量的最後一個元素，
    /// 若謂詞回傳 `false` 或向量為空（在此情況下謂詞不會被呼叫），則回傳 [`None`]。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3, 4];
    /// let pred = |x: &mut i32| *x % 2 == 0;
    ///
    /// assert_eq!(vec.pop_if(pred), Some(4));
    /// assert_eq!(vec, [1, 2, 3]);
    /// assert_eq!(vec.pop_if(pred), None);
    /// ```
    #[stable(feature = "vec_pop_if", since = "1.86.0")]
    pub fn pop_if(&mut self, predicate: impl FnOnce(&mut T) -> bool) -> Option<T> {
        let last = self.last_mut()?;
        if predicate(last) { self.pop() } else { None }
    }

    /// 回傳對向量中最後一個項目的可變參考，若向量為空則回傳 `None`。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// #![feature(vec_peek_mut)]
    /// let mut vec = Vec::new();
    /// assert!(vec.peek_mut().is_none());
    ///
    /// vec.push(1);
    /// vec.push(5);
    /// vec.push(2);
    /// assert_eq!(vec.last(), Some(&2));
    /// if let Some(mut val) = vec.peek_mut() {
    ///     *val = 0;
    /// }
    /// assert_eq!(vec.last(), Some(&0));
    /// ```
    #[inline]
    #[unstable(feature = "vec_peek_mut", issue = "122742")]
    pub fn peek_mut(&mut self) -> Option<PeekMut<'_, T, A>> {
        PeekMut::new(self)
    }

    /// 將 `other` 的所有元素移動到 `self` 中，使 `other` 為空。
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個 _位元組_，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3];
    /// let mut vec2 = vec![4, 5, 6];
    /// vec.append(&mut vec2);
    /// assert_eq!(vec, [1, 2, 3, 4, 5, 6]);
    /// assert_eq!(vec2, []);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[inline]
    #[stable(feature = "append", since = "1.4.0")]
    pub fn append(&mut self, other: &mut Self) {
        unsafe {
            self.append_elements(other.as_slice() as _);
            other.set_len(0);
        }
    }

    /// 從其他緩衝區向 `self` 附加元素。
    #[cfg(not(no_global_oom_handling))]
    #[inline]
    unsafe fn append_elements(&mut self, other: *const [T]) {
        let count = other.len();
        self.reserve(count);
        let len = self.len();
        unsafe { ptr::copy_nonoverlapping(other as *const T, self.as_mut_ptr().add(len), count) };
        self.len += count;
    }

    /// 從向量中移除給定範圍指示的子切片，
    /// 回傳被移除子切片的雙向迭代器。
    ///
    /// 如果迭代器在完全消耗之前被丟棄，它會丟棄剩餘的被移除元素。
    ///
    /// 回傳的迭代器保持對向量的可變借用以優化其實作。
    ///
    /// # Panics
    ///
    /// 如果範圍有 `start_bound > end_bound`，或者範圍的任一端有界且超過向量的長度，則 panic。
    ///
    /// # 洩漏
    ///
    /// 如果回傳的迭代器在沒有被丟棄的情況下超出範圍（例如由於 [`mem::forget`]），
    /// 向量可能任意地丟失和洩漏元素，包括範圍外的元素。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = vec![1, 2, 3];
    /// let u: Vec<_> = v.drain(1..).collect();
    /// assert_eq!(v, &[1]);
    /// assert_eq!(u, &[2, 3]);
    ///
    /// // A full range clears the vector, like `clear()` does
    /// v.drain(..);
    /// assert_eq!(v, &[]);
    /// ```
    #[stable(feature = "drain", since = "1.6.0")]
    pub fn drain<R>(&mut self, range: R) -> Drain<'_, T, A>
    where
        R: RangeBounds<usize>,
    {
        // Memory safety
        //
        // When the Drain is first created, it shortens the length of
        // the source vector to make sure no uninitialized or moved-from elements
        // are accessible at all if the Drain's destructor never gets to run.
        //
        // Drain will ptr::read out the values to remove.
        // When finished, remaining tail of the vec is copied back to cover
        // the hole, and the vector length is restored to the new length.
        //
        let len = self.len();
        let Range { start, end } = slice::range(range, ..len);

        unsafe {
            // set self.vec length's to start, to be safe in case Drain is leaked
            self.set_len(start);
            let range_slice = slice::from_raw_parts(self.as_ptr().add(start), end - start);
            Drain {
                tail_start: end,
                tail_len: len - end,
                iter: range_slice.iter(),
                vec: NonNull::from(self),
            }
        }
    }

    /// 清除向量，移除所有值。
    ///
    /// 請注意，此方法對向量的已配置容量沒有影響。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = vec![1, 2, 3];
    ///
    /// v.clear();
    ///
    /// assert!(v.is_empty());
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn clear(&mut self) {
        let elems: *mut [T] = self.as_mut_slice();

        // SAFETY:
        // - `elems` comes directly from `as_mut_slice` and is therefore valid.
        // - Setting `self.len` before calling `drop_in_place` means that,
        //   if an element's `Drop` impl panics, the vector's `Drop` impl will
        //   do nothing (leaking the rest of the elements) instead of dropping
        //   some twice.
        unsafe {
            self.len = 0;
            ptr::drop_in_place(elems);
        }
    }

    /// 回傳向量中的元素數量，也稱為其「長度」。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = vec![1, 2, 3];
    /// assert_eq!(a.len(), 3);
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_vec_string_slice", since = "1.87.0")]
    #[rustc_confusables("length", "size")]
    pub const fn len(&self) -> usize {
        let len = self.len;

        // SAFETY: The maximum capacity of `Vec<T>` is `isize::MAX` bytes, so the maximum value can
        // be returned is `usize::checked_div(size_of::<T>()).unwrap_or(usize::MAX)`, which
        // matches the definition of `T::MAX_SLICE_LEN`.
        unsafe { intrinsics::assume(len <= T::MAX_SLICE_LEN) };

        len
    }

    /// 若向量不包含任何元素，則回傳 `true`。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = Vec::new();
    /// assert!(v.is_empty());
    ///
    /// v.push(1);
    /// assert!(!v.is_empty());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "vec_is_empty"]
    #[rustc_const_stable(feature = "const_vec_string_slice", since = "1.87.0")]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 在給定索引處將集合分成兩個部分。
    ///
    /// 回傳一個新配置的向量，包含範圍 `[at, len)` 中的元素。
    /// 呼叫後，原始向量將保留元素 `[0, at)`，其先前的容量不變。
    ///
    /// - 如果您想取得向量的全部內容和容量的擁有權，請參閱 [`mem::take`] 或 [`mem::replace`]。
    /// - 如果您根本不需要回傳的向量，請參閱 [`Vec::truncate`]。
    /// - 如果您想取得任意子切片的擁有權，或不一定要將移除的項目存儲在向量中，
    ///   請參閱 [`Vec::drain`]。
    ///
    /// # Panics
    ///
    /// 如果 `at > len`，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec!['a', 'b', 'c'];
    /// let vec2 = vec.split_off(1);
    /// assert_eq!(vec, ['a']);
    /// assert_eq!(vec2, ['b', 'c']);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[inline]
    #[must_use = "use `.truncate()` if you don't need the other half"]
    #[stable(feature = "split_off", since = "1.4.0")]
    #[track_caller]
    pub fn split_off(&mut self, at: usize) -> Self
    where
        A: Clone,
    {
        #[cold]
        #[cfg_attr(not(panic = "immediate-abort"), inline(never))]
        #[track_caller]
        #[optimize(size)]
        fn assert_failed(at: usize, len: usize) -> ! {
            panic!("`at` split index (is {at}) should be <= len (is {len})");
        }

        if at > self.len() {
            assert_failed(at, self.len());
        }

        let other_len = self.len - at;
        let mut other = Vec::with_capacity_in(other_len, self.allocator().clone());

        // Unsafely `set_len` and copy items to `other`.
        unsafe {
            self.set_len(at);
            other.set_len(other_len);

            ptr::copy_nonoverlapping(self.as_ptr().add(at), other.as_mut_ptr(), other.len());
        }
        other
    }

    /// 就地調整 `Vec` 的大小，使 `len` 等於 `new_len`。
    ///
    /// 如果 `new_len` 大於 `len`，`Vec` 擴展差異部分，每個額外的插槽填充呼叫閉包 `f` 的結果。
    /// `f` 的回傳值將按照生成的順序出現在 `Vec` 中。
    ///
    /// 如果 `new_len` 小於 `len`，`Vec` 只是被截短。
    ///
    /// 此方法使用閉包在每次推送時建立新值。如果您寧願 [`Clone`] 某個給定的值，
    /// 請使用 [`Vec::resize`]。如果您想使用 [`Default`] 特徵來生成值，
    /// 可以將 [`Default::default`] 作為第二個參數傳入。
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個 _位元組_，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1, 2, 3];
    /// vec.resize_with(5, Default::default);
    /// assert_eq!(vec, [1, 2, 3, 0, 0]);
    ///
    /// let mut vec = vec![];
    /// let mut p = 1;
    /// vec.resize_with(4, || { p *= 2; p });
    /// assert_eq!(vec, [2, 4, 8, 16]);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "vec_resize_with", since = "1.33.0")]
    pub fn resize_with<F>(&mut self, new_len: usize, f: F)
    where
        F: FnMut() -> T,
    {
        let len = self.len();
        if new_len > len {
            self.extend_trusted(iter::repeat_with(f).take(new_len - len));
        } else {
            self.truncate(new_len);
        }
    }

    /// 消耗並洩漏 `Vec`，回傳對內容的可變參考 `&'a mut [T]`。
    ///
    /// 請注意，型別 `T` 必須比選擇的生命週期 `'a` 更長。如果型別只有靜態參考或根本沒有，
    /// 則可以選擇 `'static`。
    ///
    /// 從 Rust 1.57 開始，此方法不會重新配置或縮減 `Vec`，
    /// 因此洩漏的配置可能包括不屬於回傳切片的未使用容量。
    ///
    /// 此函式主要用於在程式剩餘生命週期內存活的資料。丟棄回傳的參考將導致記憶體洩漏。
    ///
    /// # 範例
    ///
    /// 簡單用法：
    ///
    /// ```
    /// let x = vec![1, 2, 3];
    /// let static_ref: &'static mut [usize] = x.leak();
    /// static_ref[0] += 1;
    /// assert_eq!(static_ref, &[2, 2, 3]);
    /// # // FIXME(https://github.com/rust-lang/miri/issues/3670):
    /// # // use -Zmiri-disable-leak-check instead of unleaking in tests meant to leak.
    /// # drop(unsafe { Box::from_raw(static_ref) });
    /// ```
    #[stable(feature = "vec_leak", since = "1.47.0")]
    #[inline]
    pub fn leak<'a>(self) -> &'a mut [T]
    where
        A: 'a,
    {
        let mut me = ManuallyDrop::new(self);
        unsafe { slice::from_raw_parts_mut(me.as_mut_ptr(), me.len) }
    }

    /// 以 `MaybeUninit<T>` 切片的形式回傳向量的剩餘備用容量。
    ///
    /// 回傳的切片可用於在使用 [`set_len`][Vec::set_len] 方法將資料標記為已初始化之前，
    /// 向向量填充資料（例如從檔案讀取）。
    ///
    /// [`set_len`]: Vec::set_len
    ///
    /// # 範例
    ///
    /// ```
    /// // Allocate vector big enough for 10 elements.
    /// let mut v = Vec::with_capacity(10);
    ///
    /// // Fill in the first 3 elements.
    /// let uninit = v.spare_capacity_mut();
    /// uninit[0].write(0);
    /// uninit[1].write(1);
    /// uninit[2].write(2);
    ///
    /// // Mark the first 3 elements of the vector as being initialized.
    /// unsafe {
    ///     v.set_len(3);
    /// }
    ///
    /// assert_eq!(&v, &[0, 1, 2]);
    /// ```
    #[stable(feature = "vec_spare_capacity", since = "1.60.0")]
    #[inline]
    pub fn spare_capacity_mut(&mut self) -> &mut [MaybeUninit<T>] {
        // Note:
        // This method is not implemented in terms of `split_at_spare_mut`,
        // to prevent invalidation of pointers to the buffer.
        unsafe {
            slice::from_raw_parts_mut(
                self.as_mut_ptr().add(self.len) as *mut MaybeUninit<T>,
                self.buf.capacity() - self.len,
            )
        }
    }

    /// 以 `T` 的切片形式回傳向量內容，以及以 `MaybeUninit<T>` 切片形式回傳向量的剩餘備用容量。
    ///
    /// 回傳的備用容量切片可用於在使用 [`set_len`][Vec::set_len] 方法將資料標記為已初始化之前，
    /// 向向量填充資料（例如從檔案讀取）。
    ///
    /// [`set_len`]: Vec::set_len
    ///
    /// 請注意，這是一個低階 API，應謹慎用於優化目的。如果需要向 `Vec` 追加資料，
    /// 可以根據確切需求使用 [`push`][Vec::push]、[`extend`][Vec::extend]、
    /// [`extend_from_slice`][Vec::extend_from_slice]、
    /// [`extend_from_within`][Vec::extend_from_within]、[`insert`][Vec::insert]、
    /// [`append`][Vec::append]、[`resize`][Vec::resize] 或 [`resize_with`][Vec::resize_with]。
    ///
    /// [`push`]: Vec::push
    /// [`extend`]: Vec::extend
    /// [`extend_from_slice`]: Vec::extend_from_slice
    /// [`extend_from_within`]: Vec::extend_from_within
    /// [`insert`]: Vec::insert
    /// [`append`]: Vec::append
    /// [`resize`]: Vec::resize
    /// [`resize_with`]: Vec::resize_with
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(vec_split_at_spare)]
    ///
    /// let mut v = vec![1, 1, 2];
    ///
    /// // Reserve additional space big enough for 10 elements.
    /// v.reserve(10);
    ///
    /// let (init, uninit) = v.split_at_spare_mut();
    /// let sum = init.iter().copied().sum::<u32>();
    ///
    /// // Fill in the next 4 elements.
    /// uninit[0].write(sum);
    /// uninit[1].write(sum * 2);
    /// uninit[2].write(sum * 3);
    /// uninit[3].write(sum * 4);
    ///
    /// // Mark the 4 elements of the vector as being initialized.
    /// unsafe {
    ///     let len = v.len();
    ///     v.set_len(len + 4);
    /// }
    ///
    /// assert_eq!(&v, &[1, 1, 2, 4, 8, 12, 16]);
    /// ```
    #[unstable(feature = "vec_split_at_spare", issue = "81944")]
    #[inline]
    pub fn split_at_spare_mut(&mut self) -> (&mut [T], &mut [MaybeUninit<T>]) {
        // SAFETY:
        // - len is ignored and so never changed
        let (init, spare, _) = unsafe { self.split_at_spare_mut_with_len() };
        (init, spare)
    }

    /// 安全性：更改回傳的 .2 (&mut usize) 被視為等同於呼叫 `.set_len(_)`。
    ///
    /// 此方法在 `extend_from_within` 中一次提供對所有 vec 部分的唯一存取。
    unsafe fn split_at_spare_mut_with_len(
        &mut self,
    ) -> (&mut [T], &mut [MaybeUninit<T>], &mut usize) {
        let ptr = self.as_mut_ptr();
        // SAFETY:
        // - `ptr` is guaranteed to be valid for `self.len` elements
        // - but the allocation extends out to `self.buf.capacity()` elements, possibly
        // uninitialized
        let spare_ptr = unsafe { ptr.add(self.len) };
        let spare_ptr = spare_ptr.cast_uninit();
        let spare_len = self.buf.capacity() - self.len;

        // SAFETY:
        // - `ptr` is guaranteed to be valid for `self.len` elements
        // - `spare_ptr` is pointing one element past the buffer, so it doesn't overlap with `initialized`
        unsafe {
            let initialized = slice::from_raw_parts_mut(ptr, self.len);
            let spare = slice::from_raw_parts_mut(spare_ptr, spare_len);

            (initialized, spare, &mut self.len)
        }
    }

    /// 將 `Vec<T>` 中的每 `N` 個元素分組為塊，以產生 `Vec<[T; N]>`，
    /// 捨棄剩餘部分的元素。`N` 必須大於零。
    ///
    /// 如果容量不是塊大小的倍數，緩衝區將通過重新配置或釋放縮減到最近的倍數。
    ///
    /// 此函式可用於反轉 [`Vec::into_flattened`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(vec_into_chunks)]
    ///
    /// let vec = vec![0, 1, 2, 3, 4, 5, 6, 7];
    /// assert_eq!(vec.into_chunks::<3>(), [[0, 1, 2], [3, 4, 5]]);
    ///
    /// let vec = vec![0, 1, 2, 3];
    /// let chunks: Vec<[u8; 10]> = vec.into_chunks();
    /// assert!(chunks.is_empty());
    ///
    /// let flat = vec![0; 8 * 8 * 8];
    /// let reshaped: Vec<[[[u8; 8]; 8]; 8]> = flat.into_chunks().into_chunks().into_chunks();
    /// assert_eq!(reshaped.len(), 1);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[unstable(feature = "vec_into_chunks", issue = "142137")]
    pub fn into_chunks<const N: usize>(mut self) -> Vec<[T; N], A> {
        const {
            assert!(N != 0, "chunk size must be greater than zero");
        }

        let (len, cap) = (self.len(), self.capacity());

        let len_remainder = len % N;
        if len_remainder != 0 {
            self.truncate(len - len_remainder);
        }

        let cap_remainder = cap % N;
        if !T::IS_ZST && cap_remainder != 0 {
            self.buf.shrink_to_fit(cap - cap_remainder);
        }

        let (ptr, _, _, alloc) = self.into_raw_parts_with_alloc();

        // SAFETY:
        // - `ptr` and `alloc` were just returned from `self.into_raw_parts_with_alloc()`
        // - `[T; N]` has the same alignment as `T`
        // - `size_of::<[T; N]>() * cap / N == size_of::<T>() * cap`
        // - `len / N <= cap / N` because `len <= cap`
        // - the allocated memory consists of `len / N` valid values of type `[T; N]`
        // - `cap / N` fits the size of the allocated memory after shrinking
        unsafe { Vec::from_raw_parts_in(ptr.cast(), len / N, cap / N, alloc) }
    }

    /// 清除此 `Vec` 並將配置回收到新的 `Vec` 中。
    /// 結果 `Vec` 的項目型別需要與原始 `Vec` 的項目型別具有相同的大小和對齊方式。
    ///
    /// # 範例
    ///
    ///  ```
    /// #![feature(vec_recycle, transmutability)]
    /// let a: Vec<u8> = vec![0; 100];
    /// let capacity = a.capacity();
    /// let addr = a.as_ptr().addr();
    /// let b: Vec<i8> = a.recycle();
    /// assert_eq!(b.len(), 0);
    /// assert_eq!(b.capacity(), capacity);
    /// assert_eq!(b.as_ptr().addr(), addr);
    /// ```
    ///
    /// `Recyclable` 約束阻止當 `T` 和 `U` 有不同大小時呼叫此方法，例如：
    ///
    ///  ```compile_fail,E0277
    /// #![feature(vec_recycle, transmutability)]
    /// let vec: Vec<[u8; 2]> = Vec::new();
    /// let _: Vec<[u8; 1]> = vec.recycle();
    /// ```
    /// ...或不同的對齊方式：
    ///
    ///  ```compile_fail,E0277
    /// #![feature(vec_recycle, transmutability)]
    /// let vec: Vec<[u16; 0]> = Vec::new();
    /// let _: Vec<[u8; 0]> = vec.recycle();
    /// ```
    ///
    /// 然而，由於 `Recyclable` 的臨時實作限制，
    /// 當 `T` 或 `U` 為切片、特徵物件或其他特殊型別時，此方法目前還不能呼叫；例如：
    ///
    /// ```compile_fail,E0277
    /// #![feature(vec_recycle, transmutability)]
    /// # let inputs = ["a b c", "d e f"];
    /// # fn process(_: &[&str]) {}
    /// let mut storage: Vec<&[&str]> = Vec::new();
    ///
    /// for input in inputs {
    ///     let mut buffer: Vec<&str> = storage.recycle();
    ///     buffer.extend(input.split(" "));
    ///     process(&buffer);
    ///     storage = buffer.recycle();
    /// }
    /// ```
    #[unstable(feature = "vec_recycle", issue = "148227")]
    #[expect(private_bounds)]
    pub fn recycle<U>(mut self) -> Vec<U, A>
    where
        U: Recyclable<T>,
    {
        self.clear();
        const {
            // FIXME(const-hack, 146097): compare `Layout`s
            assert!(size_of::<T>() == size_of::<U>());
            assert!(align_of::<T>() == align_of::<U>());
        };
        let (ptr, length, capacity, alloc) = self.into_parts_with_alloc();
        debug_assert_eq!(length, 0);
        // SAFETY:
        // - `ptr` and `alloc` were just returned from `self.into_raw_parts_with_alloc()`
        // - `T` & `U` have the same layout, so `capacity` does not need to be changed and we can safely use `alloc.dealloc` later
        // - the original vector was cleared, so there is no problem with "transmuting" the stored values
        unsafe { Vec::from_parts_in(ptr.cast::<U>(), length, capacity, alloc) }
    }
}

/// 表示 `From` 的配置可以被回收為 `Self` 的配置。
///
/// # 安全性
///
/// 如果 `Layout::new::<Self>() == Layout::new::<From>()`，則 `Self` 是 `Recyclable<From>`。
unsafe trait Recyclable<From: Sized>: Sized {}

#[unstable_feature_bound(transmutability)]
// SAFETY: enforced by `TransmuteFrom`
unsafe impl<From, To> Recyclable<From> for To
where
    for<'a> &'a MaybeUninit<To>: TransmuteFrom<&'a MaybeUninit<From>, { Assume::SAFETY }>,
    for<'a> &'a MaybeUninit<From>: TransmuteFrom<&'a MaybeUninit<To>, { Assume::SAFETY }>,
{
}

impl<T: Clone, A: Allocator> Vec<T, A> {
    /// 就地調整 `Vec` 的大小，使 `len` 等於 `new_len`。
    ///
    /// 如果 `new_len` 大於 `len`，`Vec` 擴展差異部分，每個額外的插槽填充 `value`。
    /// 如果 `new_len` 小於 `len`，`Vec` 只是被截短。
    ///
    /// 此方法需要 `T` 實作 [`Clone`]，以便能夠複製傳入的值。
    /// 如果您需要更多靈活性（或想依賴 [`Default`] 而不是 [`Clone`]），
    /// 請使用 [`Vec::resize_with`]。
    /// 如果您只需要縮小到較小的大小，請使用 [`Vec::truncate`]。
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個 _位元組_，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec!["hello"];
    /// vec.resize(3, "world");
    /// assert_eq!(vec, ["hello", "world", "world"]);
    ///
    /// let mut vec = vec!['a', 'b', 'c', 'd'];
    /// vec.resize(2, '_');
    /// assert_eq!(vec, ['a', 'b']);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "vec_resize", since = "1.5.0")]
    pub fn resize(&mut self, new_len: usize, value: T) {
        let len = self.len();

        if new_len > len {
            self.extend_with(new_len - len, value)
        } else {
            self.truncate(new_len);
        }
    }

    /// 複製並將切片中的所有元素附加到 `Vec`。
    ///
    /// 迭代切片 `other`，複製每個元素，然後將其附加到此 `Vec`。`other` 切片按順序遍歷。
    ///
    /// 請注意，此函式與 [`extend`][Vec::extend] 相同，
    /// 除了它也適用於 Clone 但非 Copy 的切片元素。
    /// 如果 Rust 獲得特化，此函式可能會被棄用。
    ///
    /// # Panics
    ///
    /// 如果新容量超過 `isize::MAX` 個 _位元組_，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1];
    /// vec.extend_from_slice(&[2, 3, 4]);
    /// assert_eq!(vec, [1, 2, 3, 4]);
    /// ```
    ///
    /// [`extend`]: Vec::extend
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "vec_extend_from_slice", since = "1.6.0")]
    pub fn extend_from_slice(&mut self, other: &[T]) {
        self.spec_extend(other.iter())
    }

    /// 給定範圍 `src`，複製該範圍中的元素切片並將其附加到末尾。
    ///
    /// `src` 必須是一個可以形成 `Vec` 有效子切片的範圍。
    ///
    /// # Panics
    ///
    /// 如果起始索引大於結束索引，如果索引大於向量的長度，
    /// 或者如果新容量超過 `isize::MAX` 個 _位元組_，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut characters = vec!['a', 'b', 'c', 'd', 'e'];
    /// characters.extend_from_within(2..);
    /// assert_eq!(characters, ['a', 'b', 'c', 'd', 'e', 'c', 'd', 'e']);
    ///
    /// let mut numbers = vec![0, 1, 2, 3, 4];
    /// numbers.extend_from_within(..2);
    /// assert_eq!(numbers, [0, 1, 2, 3, 4, 0, 1]);
    ///
    /// let mut strings = vec![String::from("hello"), String::from("world"), String::from("!")];
    /// strings.extend_from_within(1..=2);
    /// assert_eq!(strings, ["hello", "world", "!", "world", "!"]);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[stable(feature = "vec_extend_from_within", since = "1.53.0")]
    pub fn extend_from_within<R>(&mut self, src: R)
    where
        R: RangeBounds<usize>,
    {
        let range = slice::range(src, ..self.len());
        self.reserve(range.len());

        // SAFETY:
        // - `slice::range` guarantees that the given range is valid for indexing self
        unsafe {
            self.spec_extend_from_within(range);
        }
    }
}

impl<T, A: Allocator, const N: usize> Vec<[T; N], A> {
    /// 取得一個 `Vec<[T; N]>` 並將其展平為 `Vec<T>`。
    ///
    /// # Panics
    ///
    /// 如果結果向量的長度會溢出 `usize`，則 panic。
    ///
    /// 這只有在展平零大小型別的陣列向量時才可能發生，因此在實踐中通常不相關。
    /// 如果 `size_of::<T>() > 0`，此方法永遠不會 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    /// assert_eq!(vec.pop(), Some([7, 8, 9]));
    ///
    /// let mut flattened = vec.into_flattened();
    /// assert_eq!(flattened.pop(), Some(6));
    /// ```
    #[stable(feature = "slice_flatten", since = "1.80.0")]
    pub fn into_flattened(self) -> Vec<T, A> {
        let (ptr, len, cap, alloc) = self.into_raw_parts_with_alloc();
        let (new_len, new_cap) = if T::IS_ZST {
            (len.checked_mul(N).expect("vec len overflow"), usize::MAX)
        } else {
            // SAFETY:
            // - `cap * N` cannot overflow because the allocation is already in
            // the address space.
            // - Each `[T; N]` has `N` valid elements, so there are `len * N`
            // valid elements in the allocation.
            unsafe { (len.unchecked_mul(N), cap.unchecked_mul(N)) }
        };
        // SAFETY:
        // - `ptr` was allocated by `self`
        // - `ptr` is well-aligned because `[T; N]` has the same alignment as `T`.
        // - `new_cap` refers to the same sized allocation as `cap` because
        // `new_cap * size_of::<T>()` == `cap * size_of::<[T; N]>()`
        // - `len` <= `cap`, so `len * N` <= `cap * N`.
        unsafe { Vec::<T, A>::from_raw_parts_in(ptr.cast(), new_len, new_cap, alloc) }
    }
}

impl<T: Clone, A: Allocator> Vec<T, A> {
    #[cfg(not(no_global_oom_handling))]
    /// 通過 `n` 個值的複製擴展向量。
    fn extend_with(&mut self, n: usize, value: T) {
        self.reserve(n);

        unsafe {
            let mut ptr = self.as_mut_ptr().add(self.len());
            // Use SetLenOnDrop to work around bug where compiler
            // might not realize the store through `ptr` through self.set_len()
            // don't alias.
            let mut local_len = SetLenOnDrop::new(&mut self.len);

            // Write all elements except the last one
            for _ in 1..n {
                ptr::write(ptr, value.clone());
                ptr = ptr.add(1);
                // Increment the length in every step in case clone() panics
                local_len.increment_len(1);
            }

            if n > 0 {
                // We can write the last element directly without cloning needlessly
                ptr::write(ptr, value);
                local_len.increment_len(1);
            }

            // len set by scope guard
        }
    }
}

impl<T: PartialEq, A: Allocator> Vec<T, A> {
    /// 根據 [`PartialEq`] 特徵實作，移除向量中連續重複的元素。
    ///
    /// 如果向量已排序，這將移除所有重複項。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut vec = vec![1, 2, 2, 3, 2];
    ///
    /// vec.dedup();
    ///
    /// assert_eq!(vec, [1, 2, 3, 2]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn dedup(&mut self) {
        self.dedup_by(|a, b| a == b)
    }
}

////////////////////////////////////////////////////////////////////////////////
// Internal methods and functions
////////////////////////////////////////////////////////////////////////////////

#[doc(hidden)]
#[cfg(not(no_global_oom_handling))]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "vec_from_elem"]
pub fn from_elem<T: Clone>(elem: T, n: usize) -> Vec<T> {
    <T as SpecFromElem>::from_elem(elem, n, Global)
}

#[doc(hidden)]
#[cfg(not(no_global_oom_handling))]
#[unstable(feature = "allocator_api", issue = "32838")]
pub fn from_elem_in<T: Clone, A: Allocator>(elem: T, n: usize, alloc: A) -> Vec<T, A> {
    <T as SpecFromElem>::from_elem(elem, n, alloc)
}

#[cfg(not(no_global_oom_handling))]
trait ExtendFromWithinSpec {
    /// # Safety
    ///
    /// - `src` needs to be valid index
    /// - `self.capacity() - self.len()` must be `>= src.len()`
    unsafe fn spec_extend_from_within(&mut self, src: Range<usize>);
}

#[cfg(not(no_global_oom_handling))]
impl<T: Clone, A: Allocator> ExtendFromWithinSpec for Vec<T, A> {
    default unsafe fn spec_extend_from_within(&mut self, src: Range<usize>) {
        // SAFETY:
        // - len is increased only after initializing elements
        let (this, spare, len) = unsafe { self.split_at_spare_mut_with_len() };

        // SAFETY:
        // - caller guarantees that src is a valid index
        let to_clone = unsafe { this.get_unchecked(src) };

        iter::zip(to_clone, spare)
            .map(|(src, dst)| dst.write(src.clone()))
            // Note:
            // - Element was just initialized with `MaybeUninit::write`, so it's ok to increase len
            // - len is increased after each element to prevent leaks (see issue #82533)
            .for_each(|_| *len += 1);
    }
}

#[cfg(not(no_global_oom_handling))]
impl<T: TrivialClone, A: Allocator> ExtendFromWithinSpec for Vec<T, A> {
    unsafe fn spec_extend_from_within(&mut self, src: Range<usize>) {
        let count = src.len();
        {
            let (init, spare) = self.split_at_spare_mut();

            // SAFETY:
            // - caller guarantees that `src` is a valid index
            let source = unsafe { init.get_unchecked(src) };

            // SAFETY:
            // - Both pointers are created from unique slice references (`&mut [_]`)
            //   so they are valid and do not overlap.
            // - Elements implement `TrivialClone` so this is equivalent to calling
            //   `clone` on every one of them.
            // - `count` is equal to the len of `source`, so source is valid for
            //   `count` reads
            // - `.reserve(count)` guarantees that `spare.len() >= count` so spare
            //   is valid for `count` writes
            unsafe { ptr::copy_nonoverlapping(source.as_ptr(), spare.as_mut_ptr() as _, count) };
        }

        // SAFETY:
        // - The elements were just initialized by `copy_nonoverlapping`
        self.len += count;
    }
}

////////////////////////////////////////////////////////////////////////////////
// Common trait implementations for Vec
////////////////////////////////////////////////////////////////////////////////

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A: Allocator> ops::Deref for Vec<T, A> {
    type Target = [T];

    #[inline]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A: Allocator> ops::DerefMut for Vec<T, A> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

#[unstable(feature = "deref_pure_trait", issue = "87121")]
unsafe impl<T, A: Allocator> ops::DerefPure for Vec<T, A> {}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: Clone, A: Allocator + Clone> Clone for Vec<T, A> {
    fn clone(&self) -> Self {
        let alloc = self.allocator().clone();
        <[T]>::to_vec_in(&**self, alloc)
    }

    /// 用 `source` 內容的複製覆寫 `self` 的內容。
    ///
    /// 此方法優先於簡單地將 `source.clone()` 賦值給 `self`，
    /// 因為它在可能的情況下避免重新配置。此外，如果元素型別 `T` 覆寫了 `clone_from()`，
    /// 這也會重複使用 `self` 元素的資源。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = vec![5, 6, 7];
    /// let mut y = vec![8, 9, 10];
    /// let yp: *const i32 = y.as_ptr();
    ///
    /// y.clone_from(&x);
    ///
    /// // The value is the same
    /// assert_eq!(x, y);
    ///
    /// // And no reallocation occurred
    /// assert_eq!(yp, y.as_ptr());
    /// ```
    fn clone_from(&mut self, source: &Self) {
        crate::slice::SpecCloneIntoVec::clone_into(source.as_slice(), self);
    }
}

/// 如 `core::borrow::Borrow` 實作所要求，向量的雜湊值與對應切片的雜湊值相同。
///
/// ```
/// use std::hash::BuildHasher;
///
/// let b = std::hash::RandomState::new();
/// let v: Vec<u8> = vec![0xa8, 0x3c, 0x09];
/// let s: &[u8] = &[0xa8, 0x3c, 0x09];
/// assert_eq!(b.hash_one(v), b.hash_one(s));
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: Hash, A: Allocator> Hash for Vec<T, A> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        Hash::hash(&**self, state)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, I: SliceIndex<[T]>, A: Allocator> Index<I> for Vec<T, A> {
    type Output = I::Output;

    #[inline]
    fn index(&self, index: I) -> &Self::Output {
        Index::index(&**self, index)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, I: SliceIndex<[T]>, A: Allocator> IndexMut<I> for Vec<T, A> {
    #[inline]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        IndexMut::index_mut(&mut **self, index)
    }
}

/// 將迭代器收集到 Vec 中，通常通過 [`Iterator::collect()`] 呼叫
///
/// # 配置行為
///
/// 一般而言，`Vec` 不保證任何特定的增長或配置策略。這也適用於此特徵實作。
///
/// **注意：** 本節涵蓋實作細節，因此不受穩定性保證的約束。
///
/// Vec 可能根據提供的迭代器使用以下策略中的任何一個或都不使用：
///
/// * 根據 [`Iterator::size_hint()`] 預先配置
///   * 如果項目數量超出提供的下限/上限，則 panic
/// * 使用類似一次推送一個項目的攤銷增長策略
/// * 就地在支撐迭代器的原始配置上執行迭代
///
/// 最後一種情況值得注意。它是一種優化，在許多情況下可以減少峰值記憶體消耗
/// 並提高快取局部性。但是當建立大型、短命的配置時，只有一小部分項目被收集，
/// 備用容量沒有進一步使用，而結果 `Vec` 被移入壽命更長的結構，
/// 這可能導致大型配置的生命週期被不必要地延長，從而導致增加的記憶體佔用。
///
/// 在這種情況下，可以使用 [`Vec::shrink_to()`]、[`Vec::shrink_to_fit()`]
/// 或改為收集到 [`Box<[T]>`][owned slice]（這還可以減少長命結構的大小）來丟棄多餘的容量。
///
/// [owned slice]: Box
///
/// ```rust
/// # use std::sync::Mutex;
/// static LONG_LIVED: Mutex<Vec<Vec<u16>>> = Mutex::new(Vec::new());
///
/// for i in 0..10 {
///     let big_temporary: Vec<u16> = (0..1024).collect();
///     // discard most items
///     let mut result: Vec<_> = big_temporary.into_iter().filter(|i| i % 100 == 0).collect();
///     // without this a lot of unused capacity might be moved into the global
///     result.shrink_to_fit();
///     LONG_LIVED.lock().unwrap().push(result);
/// }
/// ```
#[cfg(not(no_global_oom_handling))]
#[stable(feature = "rust1", since = "1.0.0")]
impl<T> FromIterator<T> for Vec<T> {
    #[inline]
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Vec<T> {
        <Self as SpecFromIter<T, I::IntoIter>>::from_iter(iter.into_iter())
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A: Allocator> IntoIterator for Vec<T, A> {
    type Item = T;
    type IntoIter = IntoIter<T, A>;

    /// 建立一個消費型迭代器，即將每個值從向量中移出（從頭到尾）的迭代器。
    /// 呼叫此方法後，向量無法再使用。
    ///
    /// # 範例
    ///
    /// ```
    /// let v = vec!["a".to_string(), "b".to_string()];
    /// let mut v_iter = v.into_iter();
    ///
    /// let first_element: Option<String> = v_iter.next();
    ///
    /// assert_eq!(first_element, Some("a".to_string()));
    /// assert_eq!(v_iter.next(), Some("b".to_string()));
    /// assert_eq!(v_iter.next(), None);
    /// ```
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        unsafe {
            let me = ManuallyDrop::new(self);
            let alloc = ManuallyDrop::new(ptr::read(me.allocator()));
            let buf = me.buf.non_null();
            let begin = buf.as_ptr();
            let end = if T::IS_ZST {
                begin.wrapping_byte_add(me.len())
            } else {
                begin.add(me.len()) as *const T
            };
            let cap = me.buf.capacity();
            IntoIter { buf, phantom: PhantomData, cap, alloc, ptr: buf, end }
        }
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<'a, T, A: Allocator> IntoIterator for &'a Vec<T, A> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<'a, T, A: Allocator> IntoIterator for &'a mut Vec<T, A> {
    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A: Allocator> Extend<T> for Vec<T, A> {
    #[inline]
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        <Self as SpecExtend<T, I::IntoIter>>::spec_extend(self, iter.into_iter())
    }

    #[inline]
    fn extend_one(&mut self, item: T) {
        self.push(item);
    }

    #[inline]
    fn extend_reserve(&mut self, additional: usize) {
        self.reserve(additional);
    }

    #[inline]
    unsafe fn extend_one_unchecked(&mut self, item: T) {
        // SAFETY: Our preconditions ensure the space has been reserved, and `extend_reserve` is implemented correctly.
        unsafe {
            let len = self.len();
            ptr::write(self.as_mut_ptr().add(len), item);
            self.set_len(len + 1);
        }
    }
}

impl<T, A: Allocator> Vec<T, A> {
    // leaf method to which various SpecFrom/SpecExtend implementations delegate when
    // they have no further optimizations to apply
    #[cfg(not(no_global_oom_handling))]
    fn extend_desugared<I: Iterator<Item = T>>(&mut self, mut iterator: I) {
        // This is the case for a general iterator.
        //
        // This function should be the moral equivalent of:
        //
        //      for item in iterator {
        //          self.push(item);
        //      }
        while let Some(element) = iterator.next() {
            let len = self.len();
            if len == self.capacity() {
                let (lower, _) = iterator.size_hint();
                self.reserve(lower.saturating_add(1));
            }
            unsafe {
                ptr::write(self.as_mut_ptr().add(len), element);
                // Since next() executes user code which can panic we have to bump the length
                // after each step.
                // NB can't overflow since we would have had to alloc the address space
                self.set_len(len + 1);
            }
        }
    }

    // specific extend for `TrustedLen` iterators, called both by the specializations
    // and internal places where resolving specialization makes compilation slower
    #[cfg(not(no_global_oom_handling))]
    fn extend_trusted(&mut self, iterator: impl iter::TrustedLen<Item = T>) {
        let (low, high) = iterator.size_hint();
        if let Some(additional) = high {
            debug_assert_eq!(
                low,
                additional,
                "TrustedLen iterator's size hint is not exact: {:?}",
                (low, high)
            );
            self.reserve(additional);
            unsafe {
                let ptr = self.as_mut_ptr();
                let mut local_len = SetLenOnDrop::new(&mut self.len);
                iterator.for_each(move |element| {
                    ptr::write(ptr.add(local_len.current_len()), element);
                    // Since the loop executes user code which can panic we have to update
                    // the length every step to correctly drop what we've written.
                    // NB can't overflow since we would have had to alloc the address space
                    local_len.increment_len(1);
                });
            }
        } else {
            // Per TrustedLen contract a `None` upper bound means that the iterator length
            // truly exceeds usize::MAX, which would eventually lead to a capacity overflow anyway.
            // Since the other branch already panics eagerly (via `reserve()`) we do the same here.
            // This avoids additional codegen for a fallback code path which would eventually
            // panic anyway.
            panic!("capacity overflow");
        }
    }

    /// 建立一個拼接迭代器，用給定的 `replace_with` 迭代器替換向量中指定的範圍，
    /// 並產生被移除的項目。`replace_with` 不需要與 `range` 的長度相同。
    ///
    /// 即使 `Splice` 迭代器在被丟棄前沒有被消耗，`range` 也會被移除。
    ///
    /// 如果 `Splice` 值被洩漏，從向量中移除多少元素是未指定的。
    ///
    /// 輸入迭代器 `replace_with` 只有在 `Splice` 值被丟棄時才會被消耗。
    ///
    /// 在以下情況下是最優的：
    ///
    /// * 尾部（向量中 `range` 之後的元素）為空，
    /// * 或 `replace_with` 產生的元素數量少於或等於 `range` 的長度
    /// * 或其 `size_hint()` 的下限是精確的。
    ///
    /// 否則，會分配一個臨時向量，尾部會被移動兩次。
    ///
    /// # Panics
    ///
    /// 如果範圍有 `start_bound > end_bound`，或者範圍的任一端有界且超過向量的長度，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let mut v = vec![1, 2, 3, 4];
    /// let new = [7, 8, 9];
    /// let u: Vec<_> = v.splice(1..3, new).collect();
    /// assert_eq!(v, [1, 7, 8, 9, 4]);
    /// assert_eq!(u, [2, 3]);
    /// ```
    ///
    /// 使用 `splice` 通過空範圍在向量的特定位置高效地插入新項目：
    ///
    /// ```
    /// let mut v = vec![1, 5];
    /// let new = [2, 3, 4];
    /// v.splice(1..1, new);
    /// assert_eq!(v, [1, 2, 3, 4, 5]);
    /// ```
    #[cfg(not(no_global_oom_handling))]
    #[inline]
    #[stable(feature = "vec_splice", since = "1.21.0")]
    pub fn splice<R, I>(&mut self, range: R, replace_with: I) -> Splice<'_, I::IntoIter, A>
    where
        R: RangeBounds<usize>,
        I: IntoIterator<Item = T>,
    {
        Splice { drain: self.drain(range), replace_with: replace_with.into_iter() }
    }

    /// 建立一個使用閉包來確定範圍中的元素是否應被移除的迭代器。
    ///
    /// 如果閉包回傳 `true`，則從向量中移除元素並產生它。
    /// 如果閉包回傳 `false` 或 panic，元素保留在向量中且不會被產生。
    ///
    /// 只有在提供範圍內的元素才被考慮進行提取，但如果有任何元素被提取，
    /// 範圍後的任何元素仍然必須被移動。
    ///
    /// 如果回傳的 `ExtractIf` 沒有被耗盡，例如因為它在沒有迭代的情況下被丟棄
    /// 或迭代短路，那麼剩餘的元素將被保留。
    /// 如果您不需要回傳的迭代器，請使用 `extract_if().for_each(drop)`，
    /// 或者如果您也不需要限制範圍，請使用帶有否定謂詞的 [`retain_mut`][Vec::retain_mut]。
    ///
    /// [`retain_mut`]: Vec::retain_mut
    ///
    /// 使用此方法等同於以下程式碼：
    ///
    /// ```
    /// # let some_predicate = |x: &mut i32| { *x % 2 == 1 };
    /// # let mut vec = vec![0, 1, 2, 3, 4, 5, 6];
    /// # let mut vec2 = vec.clone();
    /// # let range = 1..5;
    /// let mut i = range.start;
    /// let end_items = vec.len() - range.end;
    /// # let mut extracted = vec![];
    ///
    /// while i < vec.len() - end_items {
    ///     if some_predicate(&mut vec[i]) {
    ///         let val = vec.remove(i);
    ///         // your code here
    /// #         extracted.push(val);
    ///     } else {
    ///         i += 1;
    ///     }
    /// }
    ///
    /// # let extracted2: Vec<_> = vec2.extract_if(range, some_predicate).collect();
    /// # assert_eq!(vec, vec2);
    /// # assert_eq!(extracted, extracted2);
    /// ```
    ///
    /// 但 `extract_if` 更易於使用。`extract_if` 也更高效，因為它可以批量反向移動陣列的元素。
    ///
    /// 迭代器還允許您在閉包中修改每個元素的值，
    /// 無論您選擇保留還是移除它。
    ///
    /// # Panics
    ///
    /// 如果 `range` 超出範圍。
    ///
    /// # 範例
    ///
    /// 將向量分成偶數和奇數值，重複使用原始向量：
    ///
    /// ```
    /// let mut numbers = vec![1, 2, 3, 4, 5, 6, 8, 9, 11, 13, 14, 15];
    ///
    /// let evens = numbers.extract_if(.., |x| *x % 2 == 0).collect::<Vec<_>>();
    /// let odds = numbers;
    ///
    /// assert_eq!(evens, vec![2, 4, 6, 8, 14]);
    /// assert_eq!(odds, vec![1, 3, 5, 9, 11, 13, 15]);
    /// ```
    ///
    /// 使用範圍參數只處理向量的一部分：
    ///
    /// ```
    /// let mut items = vec![0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 2, 1, 2];
    /// let ones = items.extract_if(7.., |x| *x == 1).collect::<Vec<_>>();
    /// assert_eq!(items, vec![0, 0, 0, 0, 0, 0, 0, 2, 2, 2]);
    /// assert_eq!(ones.len(), 3);
    /// ```
    #[stable(feature = "extract_if", since = "1.87.0")]
    pub fn extract_if<F, R>(&mut self, range: R, filter: F) -> ExtractIf<'_, T, F, A>
    where
        F: FnMut(&mut T) -> bool,
        R: RangeBounds<usize>,
    {
        ExtractIf::new(self, filter, range)
    }
}

/// Extend 實作，在將元素推送到 Vec 之前從參考中複製元素。
///
/// 此實作針對切片迭代器進行了特化，使用 [`copy_from_slice`][slice::copy_from_slice]
/// 一次性附加整個切片。
///
/// [`copy_from_slice`]: slice::copy_from_slice
#[cfg(not(no_global_oom_handling))]
#[stable(feature = "extend_ref", since = "1.2.0")]
impl<'a, T: Copy + 'a, A: Allocator> Extend<&'a T> for Vec<T, A> {
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        self.spec_extend(iter.into_iter())
    }

    #[inline]
    fn extend_one(&mut self, &item: &'a T) {
        self.push(item);
    }

    #[inline]
    fn extend_reserve(&mut self, additional: usize) {
        self.reserve(additional);
    }

    #[inline]
    unsafe fn extend_one_unchecked(&mut self, &item: &'a T) {
        // SAFETY: Our preconditions ensure the space has been reserved, and `extend_reserve` is implemented correctly.
        unsafe {
            let len = self.len();
            ptr::write(self.as_mut_ptr().add(len), item);
            self.set_len(len + 1);
        }
    }
}

/// 實作向量的[按字典序](Ord#lexicographical-comparison)比較。
#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A1, A2> PartialOrd<Vec<T, A2>> for Vec<T, A1>
where
    T: PartialOrd,
    A1: Allocator,
    A2: Allocator,
{
    #[inline]
    fn partial_cmp(&self, other: &Vec<T, A2>) -> Option<Ordering> {
        PartialOrd::partial_cmp(&**self, &**other)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: Eq, A: Allocator> Eq for Vec<T, A> {}

/// 實作向量的[按字典序](Ord#lexicographical-comparison)排序。
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: Ord, A: Allocator> Ord for Vec<T, A> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        Ord::cmp(&**self, &**other)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<#[may_dangle] T, A: Allocator> Drop for Vec<T, A> {
    fn drop(&mut self) {
        unsafe {
            // use drop for [T]
            // use a raw slice to refer to the elements of the vector as weakest necessary type;
            // could avoid questions of validity in certain cases
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.as_mut_ptr(), self.len))
        }
        // RawVec handles deallocation
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_default", issue = "143894")]
impl<T> const Default for Vec<T> {
    /// 建立一個空的 `Vec<T>`。
    ///
    /// 向量在有元素被推入之前不會配置記憶體。
    fn default() -> Vec<T> {
        Vec::new()
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: fmt::Debug, A: Allocator> fmt::Debug for Vec<T, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A: Allocator> AsRef<Vec<T, A>> for Vec<T, A> {
    fn as_ref(&self) -> &Vec<T, A> {
        self
    }
}

#[stable(feature = "vec_as_mut", since = "1.5.0")]
impl<T, A: Allocator> AsMut<Vec<T, A>> for Vec<T, A> {
    fn as_mut(&mut self) -> &mut Vec<T, A> {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T, A: Allocator> AsRef<[T]> for Vec<T, A> {
    fn as_ref(&self) -> &[T] {
        self
    }
}

#[stable(feature = "vec_as_mut", since = "1.5.0")]
impl<T, A: Allocator> AsMut<[T]> for Vec<T, A> {
    fn as_mut(&mut self) -> &mut [T] {
        self
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: Clone> From<&[T]> for Vec<T> {
    /// 配置一個 `Vec<T>` 並通過複製 `s` 的項目來填充它。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(Vec::from(&[1, 2, 3][..]), vec![1, 2, 3]);
    /// ```
    fn from(s: &[T]) -> Vec<T> {
        s.to_vec()
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "vec_from_mut", since = "1.19.0")]
impl<T: Clone> From<&mut [T]> for Vec<T> {
    /// 配置一個 `Vec<T>` 並通過複製 `s` 的項目來填充它。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(Vec::from(&mut [1, 2, 3][..]), vec![1, 2, 3]);
    /// ```
    fn from(s: &mut [T]) -> Vec<T> {
        s.to_vec()
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "vec_from_array_ref", since = "1.74.0")]
impl<T: Clone, const N: usize> From<&[T; N]> for Vec<T> {
    /// 配置一個 `Vec<T>` 並通過複製 `s` 的項目來填充它。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(Vec::from(&[1, 2, 3]), vec![1, 2, 3]);
    /// ```
    fn from(s: &[T; N]) -> Vec<T> {
        Self::from(s.as_slice())
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "vec_from_array_ref", since = "1.74.0")]
impl<T: Clone, const N: usize> From<&mut [T; N]> for Vec<T> {
    /// 配置一個 `Vec<T>` 並通過複製 `s` 的項目來填充它。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(Vec::from(&mut [1, 2, 3]), vec![1, 2, 3]);
    /// ```
    fn from(s: &mut [T; N]) -> Vec<T> {
        Self::from(s.as_mut_slice())
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "vec_from_array", since = "1.44.0")]
impl<T, const N: usize> From<[T; N]> for Vec<T> {
    /// 配置一個 `Vec<T>` 並將 `s` 的項目移入其中。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(Vec::from([1, 2, 3]), vec![1, 2, 3]);
    /// ```
    fn from(s: [T; N]) -> Vec<T> {
        <[T]>::into_vec(Box::new(s))
    }
}

#[stable(feature = "vec_from_cow_slice", since = "1.14.0")]
impl<'a, T> From<Cow<'a, [T]>> for Vec<T>
where
    [T]: ToOwned<Owned = Vec<T>>,
{
    /// 將寫時複製切片轉換為向量。
    ///
    /// 如果 `s` 已擁有一個 `Vec<T>`，它將直接被回傳。
    /// 如果 `s` 在借用一個切片，將配置一個新的 `Vec<T>` 並通過複製 `s` 的項目來填充它。
    ///
    /// # 範例
    ///
    /// ```
    /// # use std::borrow::Cow;
    /// let o: Cow<'_, [i32]> = Cow::Owned(vec![1, 2, 3]);
    /// let b: Cow<'_, [i32]> = Cow::Borrowed(&[1, 2, 3]);
    /// assert_eq!(Vec::from(o), Vec::from(b));
    /// ```
    fn from(s: Cow<'a, [T]>) -> Vec<T> {
        s.into_owned()
    }
}

// note: test pulls in std, which causes errors here
#[stable(feature = "vec_from_box", since = "1.18.0")]
impl<T, A: Allocator> From<Box<[T], A>> for Vec<T, A> {
    /// 通過轉移現有堆配置的擁有權，將 Box 化的切片轉換為向量。
    ///
    /// # 範例
    ///
    /// ```
    /// let b: Box<[i32]> = vec![1, 2, 3].into_boxed_slice();
    /// assert_eq!(Vec::from(b), vec![1, 2, 3]);
    /// ```
    fn from(s: Box<[T], A>) -> Self {
        s.into_vec()
    }
}

// note: test pulls in std, which causes errors here
#[cfg(not(no_global_oom_handling))]
#[stable(feature = "box_from_vec", since = "1.20.0")]
impl<T, A: Allocator> From<Vec<T, A>> for Box<[T], A> {
    /// 將向量轉換為 Box 化的切片。
    ///
    /// 在轉換之前，此方法像 [`Vec::shrink_to_fit`] 一樣丟棄多餘的容量。
    ///
    /// [owned slice]: Box
    /// [`Vec::shrink_to_fit`]: Vec::shrink_to_fit
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(Box::from(vec![1, 2, 3]), vec![1, 2, 3].into_boxed_slice());
    /// ```
    ///
    /// 任何多餘的容量都會被移除：
    /// ```
    /// let mut vec = Vec::with_capacity(10);
    /// vec.extend([1, 2, 3]);
    ///
    /// assert_eq!(Box::from(vec), vec![1, 2, 3].into_boxed_slice());
    /// ```
    fn from(v: Vec<T, A>) -> Self {
        v.into_boxed_slice()
    }
}

#[cfg(not(no_global_oom_handling))]
#[stable(feature = "rust1", since = "1.0.0")]
impl From<&str> for Vec<u8> {
    /// 配置一個 `Vec<u8>` 並用 UTF-8 字串填充它。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(Vec::from("123"), vec![b'1', b'2', b'3']);
    /// ```
    fn from(s: &str) -> Vec<u8> {
        From::from(s.as_bytes())
    }
}

#[stable(feature = "array_try_from_vec", since = "1.48.0")]
impl<T, A: Allocator, const N: usize> TryFrom<Vec<T, A>> for [T; N] {
    type Error = Vec<T, A>;

    /// 如果 `Vec<T>` 的大小與請求的陣列的大小完全匹配，
    /// 則以陣列形式獲取 `Vec<T>` 的全部內容。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(vec![1, 2, 3].try_into(), Ok([1, 2, 3]));
    /// assert_eq!(<Vec<i32>>::new().try_into(), Ok([]));
    /// ```
    ///
    /// 如果長度不匹配，輸入會在 `Err` 中回來：
    /// ```
    /// let r: Result<[i32; 4], _> = (0..10).collect::<Vec<_>>().try_into();
    /// assert_eq!(r, Err(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9]));
    /// ```
    ///
    /// 如果您只需要獲取 `Vec<T>` 的前綴，可以先呼叫 [`.truncate(N)`](Vec::truncate)。
    /// ```
    /// let mut v = String::from("hello world").into_bytes();
    /// v.sort();
    /// v.truncate(2);
    /// let [a, b]: [_; 2] = v.try_into().unwrap();
    /// assert_eq!(a, b' ');
    /// assert_eq!(b, b'd');
    /// ```
    fn try_from(mut vec: Vec<T, A>) -> Result<[T; N], Vec<T, A>> {
        if vec.len() != N {
            return Err(vec);
        }

        // SAFETY: `.set_len(0)` is always sound.
        unsafe { vec.set_len(0) };

        // SAFETY: A `Vec`'s pointer is always aligned properly, and
        // the alignment the array needs is the same as the items.
        // We checked earlier that we have sufficient items.
        // The items will not double-drop as the `set_len`
        // tells the `Vec` not to also drop them.
        let array = unsafe { ptr::read(vec.as_ptr() as *const [T; N]) };
        Ok(array)
    }
}
