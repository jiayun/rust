//! 無法「隱式複製」的型別所使用的 `Clone` 特徵。
//!
//! 在 Rust 中，某些簡單型別是「隱式可複製的」，當你
//! 將它們賦值或作為參數傳遞時，接收方會得到一份副本，
//! 原始值仍然保留在原處。這些型別不需要
//! 配置記憶體即可複製，且沒有終結器（即它們不
//! 包含擁有的 box，也未實作 [`Drop`]），因此編譯器認為
//! 它們的複製成本低廉且安全。對於其他型別，複製必須
//! 以明確方式進行，慣例上是實作 [`Clone`] 特徵並呼叫
//! [`clone`] 方法。
//!
//! [`clone`]: Clone::clone
//!
//! 基本使用範例：
//!
//! ```
//! let s = String::new(); // String type implements Clone
//! let copy = s.clone(); // so we can clone it
//! ```
//!
//! 若要輕鬆實作 Clone 特徵，你也可以使用
//! `#[derive(Clone)]`。範例：
//!
//! ```
//! #[derive(Clone)] // we add the Clone trait to Morpheus struct
//! struct Morpheus {
//!    blue_pill: f32,
//!    red_pill: i64,
//! }
//!
//! fn main() {
//!    let f = Morpheus { blue_pill: 0.0, red_pill: 0 };
//!    let copy = f.clone(); // and now we can clone it!
//! }
//! ```

#![stable(feature = "rust1", since = "1.0.0")]

use crate::marker::{Destruct, PointeeSized};

mod uninit;

/// 允許顯式建立重複值的通用特徵。
///
/// 呼叫 [`clone`] 總是會產生一個新值。
/// 然而，對於參考其他資料的型別（例如智慧指標或參考），
/// 新值可能仍指向相同的底層資料，而非複製它。
/// 詳細資訊請參閱 [`Clone::clone`]。
///
/// 當對包含智慧指標（如 `Arc<Mutex<T>>`）的結構體使用 `#[derive(Clone)]` 時，
/// 此區別尤其重要——克隆後的結構體將與原始結構體共享可變狀態。
///
/// 與 [`Copy`] 的差異在於：[`Copy`] 是隱式的，且是低成本的位元級複製；
/// 而 `Clone` 始終是顯式的，成本可高可低。[`Copy`] 沒有方法，因此無法
/// 改變其行為；但在實作 `Clone` 時，你提供的 `clone` 方法可以執行任意程式碼。
///
/// 由於 `Clone` 是 [`Copy`] 的父特徵，任何實作 `Copy` 的型別也必須實作 `Clone`。
///
/// ## 可衍生性
///
/// 若所有欄位都實作 `Clone`，此特徵可搭配 `#[derive]` 使用。`derive` 所
/// 自動產生的 [`Clone`] 實作會對每個欄位呼叫 [`clone`]。
///
/// [`clone`]: Clone::clone
///
/// 對於泛型結構體，`#[derive]` 會透過在泛型參數上新增 `Clone` 約束來
/// 有條件地實作 `Clone`。
///
/// ```
/// // `derive` implements Clone for Reading<T> when T is Clone.
/// #[derive(Clone)]
/// struct Reading<T> {
///     frequency: T,
/// }
/// ```
///
/// ## 如何實作 `Clone`？
///
/// 實作 [`Copy`] 的型別應有一個簡單的 `Clone` 實作。更正式地說：
/// 若 `T: Copy`、`x: T` 且 `y: &T`，則 `let x = y.clone();` 等同於 `let x = *y;`。
/// 手動實作應注意維護此不變條件；但 unsafe 程式碼不得依賴此條件來確保記憶體安全。
///
/// 一個例子是持有函數指標的泛型結構體。在這種情況下，
/// `Clone` 的實作無法透過 `derive` 產生，但可以這樣實作：
///
/// ```
/// struct Generate<T>(fn() -> T);
///
/// impl<T> Copy for Generate<T> {}
///
/// impl<T> Clone for Generate<T> {
///     fn clone(&self) -> Self {
///         *self
///     }
/// }
/// ```
///
/// 若使用 `derive`：
///
/// ```
/// #[derive(Copy, Clone)]
/// struct Generate<T>(fn() -> T);
/// ```
///
/// 自動衍生的實作將會有不必要的 `T: Copy` 和 `T: Clone` 約束：
///
/// ```
/// # struct Generate<T>(fn() -> T);
///
/// // Automatically derived
/// impl<T: Copy> Copy for Generate<T> { }
///
/// // Automatically derived
/// impl<T: Clone> Clone for Generate<T> {
///     fn clone(&self) -> Generate<T> {
///         Generate(Clone::clone(&self.0))
///     }
/// }
/// ```
///
/// 這些約束是不必要的，因為函數本身顯然應該可以複製和克隆，
/// 即使其回傳型別不行：
///
/// ```compile_fail,E0599
/// #[derive(Copy, Clone)]
/// struct Generate<T>(fn() -> T);
///
/// struct NotCloneable;
///
/// fn generate_not_cloneable() -> NotCloneable {
///     NotCloneable
/// }
///
/// Generate(generate_not_cloneable).clone(); // error: trait bounds were not satisfied
/// // Note: With the manual implementations the above line will compile.
/// ```
///
/// ## `Clone` 與 `PartialEq`/`Eq`
/// `Clone` 的目的是複製物件。因此，同時實作
/// `Clone` 和 [`PartialEq`] 時，預期應滿足以下性質：
/// ```text
/// x == x -> x.clone() == x
/// ```
/// 換句話說，若一個物件與自身相等，
/// 其克隆值也必須與原始值相等。
///
/// 對於同時實作 [`Eq`] 的型別——其中 `x == x` 始終成立——
/// 這意味著 `x.clone() == x` 必須永遠為真。
/// 標準函式庫集合如
/// [`HashMap`]、[`HashSet`]、[`BTreeMap`]、[`BTreeSet`] 和 [`BinaryHeap`]
/// 依賴其鍵遵守此性質才能正確運作。
/// 此外，這些集合要求克隆鍵時保留 [`Hash`] 和 [`Ord`] 方法的結果。
/// 值得慶幸的是，若 `Hash` 和 `Ord` 根據其自身要求正確實作，
/// 這一點可從 `x.clone() == x` 自動推導出來。
///
/// 當使用 `#[derive(Clone, PartialEq)]` 同時衍生 `Clone` 和 [`PartialEq`]，
/// 或額外使用 `#[derive(Clone, PartialEq, Eq)]` 衍生 [`Eq`] 時，
/// 此性質會自動成立——前提是底層型別也滿足此性質。
///
/// 違反此性質屬於邏輯錯誤。邏輯錯誤所導致的行為未作規定，
/// 但特徵的使用者必須確保此類邏輯錯誤*不會*產生未定義行為。
/// 這意味著 `unsafe` 程式碼**不得**依賴此性質被滿足。
///
/// ## 其他實作者
///
/// 除了[下方列出的實作者][impls]之外，
/// 以下型別也實作了 `Clone`：
///
/// * 函數項目型別（即為每個函數定義的不同型別）
/// * 函數指標型別（例如 `fn() -> i32`）
/// * 閉包型別，如果它們不從環境中捕獲任何值，
///   或所有被捕獲的值本身都實作了 `Clone`。
///   注意，以共享參考捕獲的變數始終實作 `Clone`
///   （即使被參考的值沒有），
///   而以可變參考捕獲的變數則永遠不實作 `Clone`。
///
/// [`HashMap`]: ../../std/collections/struct.HashMap.html
/// [`HashSet`]: ../../std/collections/struct.HashSet.html
/// [`BTreeMap`]: ../../std/collections/struct.BTreeMap.html
/// [`BTreeSet`]: ../../std/collections/struct.BTreeSet.html
/// [`BinaryHeap`]: ../../std/collections/struct.BinaryHeap.html
/// [impls]: #implementors
#[stable(feature = "rust1", since = "1.0.0")]
#[lang = "clone"]
#[rustc_diagnostic_item = "Clone"]
#[rustc_trivial_field_reads]
#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
pub const trait Clone: Sized {
    /// 回傳該值的一個副本。
    ///
    /// 注意「副本」的含義因型別而異：
    /// - 對大多數型別來說，這會建立一個深層的、獨立的複製
    /// - 對參考型別如 `&T` 來說，這會建立另一個指向相同值的參考
    /// - 對智慧指標如 [`Arc`] 或 [`Rc`] 來說，這會遞增參考計數，
    ///   但仍指向相同的底層資料
    ///
    /// [`Arc`]: ../../std/sync/struct.Arc.html
    /// [`Rc`]: ../../std/rc/struct.Rc.html
    ///
    /// # Examples
    ///
    /// ```
    /// # #![allow(noop_method_call)]
    /// let hello = "Hello"; // &str implements Clone
    ///
    /// assert_eq!("Hello", hello.clone());
    /// ```
    ///
    /// 使用參考計數型別的範例：
    ///
    /// ```
    /// use std::sync::{Arc, Mutex};
    ///
    /// let data = Arc::new(Mutex::new(vec![1, 2, 3]));
    /// let data_clone = data.clone(); // Creates another Arc pointing to the same Mutex
    ///
    /// {
    ///     let mut lock = data.lock().unwrap();
    ///     lock.push(4);
    /// }
    ///
    /// // Changes are visible through the clone because they share the same underlying data
    /// assert_eq!(*data_clone.lock().unwrap(), vec![1, 2, 3, 4]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "cloning is often expensive and is not expected to have side effects"]
    // Clone::clone is special because the compiler generates MIR to implement it for some types.
    // See InstanceKind::CloneShim.
    #[lang = "clone_fn"]
    fn clone(&self) -> Self;

    /// 從 `source` 執行複製賦值。
    ///
    /// `a.clone_from(&b)` 在功能上等同於 `a = b.clone()`，
    /// 但可以覆寫此方法以重複使用 `a` 的資源，
    /// 從而避免不必要的記憶體配置。
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn clone_from(&mut self, source: &Self)
    where
        Self: [const] Destruct,
    {
        *self = source.clone()
    }
}

/// 表示 `Clone` 的實作與複製值相同。
///
/// 這用於標準函式庫中的某些最佳化，這些最佳化會特化此特徵，
/// 以選擇更快的函數實作，例如
/// [`clone_from_slice`][slice::clone_from_slice]。使用 `#[derive(Clone, Copy)]` 時會自動實作。
///
/// 注意此特徵並不意味著型別是 `Copy`，因為例如
/// `core::ops::Range<i32>` 可以合理地實作此特徵。
///
/// # Safety
/// `Clone::clone` 必須等同於複製值，否則呼叫
/// `slice::clone_from_slice` 等函數可能產生未定義行為。
#[unstable(
    feature = "trivial_clone",
    reason = "this isn't part of any API guarantee",
    issue = "none"
)]
#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
#[lang = "trivial_clone"]
// SAFETY:
// It is sound to specialize on this because the `clone` implementation cannot be
// lifetime-dependent. Therefore, if `TrivialClone` is implemented for any lifetime,
// its invariant holds whenever `Clone` is implemented, even if the actual
// `TrivialClone` bound would not be satisfied because of lifetime bounds.
#[rustc_unsafe_specialization_marker]
// If `#[derive(Clone, Clone, Copy)]` is written, there will be multiple
// implementations of `TrivialClone`. To keep it from appearing in error
// messages, make it a `#[marker]` trait.
#[marker]
pub const unsafe trait TrivialClone: [const] Clone {}

/// 產生 `Clone` 特徵實作的衍生巨集。
#[rustc_builtin_macro]
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
#[allow_internal_unstable(core_intrinsics, derive_clone_copy_internals, trivial_clone)]
pub macro Clone($item:item) {
    /* compiler built-in */
}

/// 適用於 [`Clone`] 實作輕量的物件（例如參考計數型別）的特徵
///
/// 實作此特徵的物件在克隆時，一般應：
/// - 不論物件管理的資料量，皆為 O(1)（常數）時間，
/// - 不需要配置記憶體，
/// - 不需要複製超過約 64 個位元組（典型的快取行大小），
/// - 不阻塞當前執行緒，
/// - 不產生任何語義上的副作用（例如配置檔案描述符），且
/// - 開銷不超過幾個原子操作。
///
/// `UseCloned` 特徵不提供方法；相反地，它表示
/// `Clone::clone` 是輕量的，並允許使用 `.use` 語法。
///
/// ## .use 後綴語法
///
/// 可以透過在想要使用的值後面加上 `.use` 後綴來 `.use` 一個值。
///
/// ```ignore (this won't work until we land use)
/// fn foo(f: Foo) {
///     // if `Foo` implements `Copy` f would be copied into x.
///     // if `Foo` implements `UseCloned` f would be cloned into x.
///     // otherwise f would be moved into x.
///     let x = f.use;
///     // ...
/// }
/// ```
///
/// ## use 閉包
///
/// Use 閉包允許被捕獲的值自動被使用。
/// 這類似於對每個被捕獲的值呼叫 `.use` 的閉包。
#[unstable(feature = "ergonomic_clones", issue = "132290")]
#[lang = "use_cloned"]
pub trait UseCloned: Clone {
    // Empty.
}

macro_rules! impl_use_cloned {
    ($($t:ty)*) => {
        $(
            #[unstable(feature = "ergonomic_clones", issue = "132290")]
            impl UseCloned for $t {}
        )*
    }
}

impl_use_cloned! {
    usize u8 u16 u32 u64 u128
    isize i8 i16 i32 i64 i128
             f16 f32 f64 f128
    bool char
}

// FIXME(aburka): these structs are used solely by #[derive] to
// assert that every component of a type implements Clone or Copy.
//
// These structs should never appear in user code.
#[doc(hidden)]
#[allow(missing_debug_implementations)]
#[unstable(
    feature = "derive_clone_copy_internals",
    reason = "deriving hack, should not be public",
    issue = "none"
)]
pub struct AssertParamIsClone<T: Clone + PointeeSized> {
    _field: crate::marker::PhantomData<T>,
}
#[doc(hidden)]
#[allow(missing_debug_implementations)]
#[unstable(
    feature = "derive_clone_copy_internals",
    reason = "deriving hack, should not be public",
    issue = "none"
)]
pub struct AssertParamIsCopy<T: Copy + PointeeSized> {
    _field: crate::marker::PhantomData<T>,
}

/// 將 [`Clone`] 推廣至儲存在任意容器中的[動態大小型別][DST]。
///
/// 此特徵為所有實作 [`Clone`] 的型別、所有此類型別的[切片](slice)，
/// 以及標準函式庫中其他動態大小型別所實作。
/// 你也可以實作此特徵以啟用自訂 DST 的克隆
/// （包含動態大小欄位的結構體），或將其用作父特徵以啟用
/// [特徵物件][trait object]的克隆。
///
/// 此特徵通常透過支援 DST 的容器型別的操作間接使用，
/// 因此通常不需要直接呼叫 `.clone_to_uninit()`，
/// 除非在實作此類容器、進行顯式記憶體管理，
/// 或在實作 `CloneToUninit` 本身時。
///
/// # Safety
///
/// 實作必須確保：當 `.clone_to_uninit(dest)` 正常回傳（而非 panic）時，
/// 它始終將 `*dest` 初始化為型別 `Self` 的有效值。
///
/// # Examples
///
// FIXME(#126799): when `Box::clone` allows use of `CloneToUninit`, rewrite these examples with it
// since `Rc` is a distraction.
///
/// 若你正在定義一個特徵，可以將 `CloneToUninit` 作為父特徵，
/// 以啟用你的特徵的 `dyn` 值的克隆：
///
/// ```
/// #![feature(clone_to_uninit)]
/// use std::rc::Rc;
///
/// trait Foo: std::fmt::Debug + std::clone::CloneToUninit {
///     fn modify(&mut self);
///     fn value(&self) -> i32;
/// }
///
/// impl Foo for i32 {
///     fn modify(&mut self) {
///         *self *= 10;
///     }
///     fn value(&self) -> i32 {
///         *self
///     }
/// }
///
/// let first: Rc<dyn Foo> = Rc::new(1234);
///
/// let mut second = first.clone();
/// Rc::make_mut(&mut second).modify(); // make_mut() will call clone_to_uninit()
///
/// assert_eq!(first.value(), 1234);
/// assert_eq!(second.value(), 12340);
/// ```
///
/// 以下是為自訂 DST 實作 `CloneToUninit` 的範例。
/// （這本質上是 `derive(CloneToUninit)` 會做的事情的有限形式，
/// 如果這樣的衍生巨集存在的話。）
///
/// ```
/// #![feature(clone_to_uninit)]
/// use std::clone::CloneToUninit;
/// use std::mem::offset_of;
/// use std::rc::Rc;
///
/// #[derive(PartialEq)]
/// struct MyDst<T: ?Sized> {
///     label: String,
///     contents: T,
/// }
///
/// unsafe impl<T: ?Sized + CloneToUninit> CloneToUninit for MyDst<T> {
///     unsafe fn clone_to_uninit(&self, dest: *mut u8) {
///         // The offset of `self.contents` is dynamic because it depends on the alignment of T
///         // which can be dynamic (if `T = dyn SomeTrait`). Therefore, we have to obtain it
///         // dynamically by examining `self`, rather than using `offset_of!`.
///         //
///         // SAFETY: `self` by definition points somewhere before `&self.contents` in the same
///         // allocation.
///         let offset_of_contents = unsafe {
///             (&raw const self.contents).byte_offset_from_unsigned(self)
///         };
///
///         // Clone the *sized* fields of `self` (just one, in this example).
///         // (By cloning this first and storing it temporarily in a local variable, we avoid
///         // leaking it in case of any panic, using the ordinary automatic cleanup of local
///         // variables. Such a leak would be sound, but undesirable.)
///         let label = self.label.clone();
///
///         // SAFETY: The caller must provide a `dest` such that these field offsets are valid
///         // to write to.
///         unsafe {
///             // Clone the unsized field directly from `self` to `dest`.
///             self.contents.clone_to_uninit(dest.add(offset_of_contents));
///
///             // Now write all the sized fields.
///             //
///             // Note that we only do this once all of the clone() and clone_to_uninit() calls
///             // have completed, and therefore we know that there are no more possible panics;
///             // this ensures no memory leaks in case of panic.
///             dest.add(offset_of!(Self, label)).cast::<String>().write(label);
///         }
///         // All fields of the struct have been initialized; therefore, the struct is initialized,
///         // and we have satisfied our `unsafe impl CloneToUninit` obligations.
///     }
/// }
///
/// fn main() {
///     // Construct MyDst<[u8; 4]>, then coerce to MyDst<[u8]>.
///     let first: Rc<MyDst<[u8]>> = Rc::new(MyDst {
///         label: String::from("hello"),
///         contents: [1, 2, 3, 4],
///     });
///
///     let mut second = first.clone();
///     // make_mut() will call clone_to_uninit().
///     for elem in Rc::make_mut(&mut second).contents.iter_mut() {
///         *elem *= 10;
///     }
///
///     assert_eq!(first.contents, [1, 2, 3, 4]);
///     assert_eq!(second.contents, [10, 20, 30, 40]);
///     assert_eq!(second.label, "hello");
/// }
/// ```
///
/// # See Also
///
/// * [`Clone::clone_from`] 是一個安全的函數，當 [`Self: Sized`](Sized)
///   且目標已初始化時可以改用此函數；它可能能夠重複使用目標所擁有的記憶體配置，
///   而 `clone_to_uninit` 則不行，因為其目標假定為未初始化。
/// * [`ToOwned`]，它會配置一個新的目標容器。
///
/// [`ToOwned`]: ../../std/borrow/trait.ToOwned.html
/// [DST]: https://doc.rust-lang.org/reference/dynamically-sized-types.html
/// [trait object]: https://doc.rust-lang.org/reference/types/trait-object.html
#[unstable(feature = "clone_to_uninit", issue = "126799")]
pub unsafe trait CloneToUninit {
    /// 從 `self` 對 `dest` 執行複製賦值。
    ///
    /// 這類似於 `std::ptr::write(dest.cast(), self.clone())`，
    /// 但 `Self` 可以是動態大小型別（[`!Sized`](Sized)）。
    ///
    /// 在呼叫此函數之前，`dest` 可能指向未初始化的記憶體。
    /// 呼叫此函數之後，`dest` 將指向已初始化的記憶體；
    /// 使用來自 `self` 的[指標元資料][pointer metadata]從該指標建立 `&Self` 參考將是合法的。
    ///
    /// # Safety
    ///
    /// 若違反以下任何條件，行為是未定義的：
    ///
    /// * `dest` 對於 `size_of_val(self)` 個位元組的寫入必須是[有效的][valid]。
    /// * `dest` 必須正確對齊至 `align_of_val(self)`。
    ///
    /// [valid]: crate::ptr#safety
    /// [pointer metadata]: crate::ptr::metadata()
    ///
    /// # Panics
    ///
    /// 此函數可能 panic。（例如，若為 `self` 所擁有的值建立克隆時記憶體配置失敗。）
    /// 若呼叫 panic，則 `*dest` 應被視為未初始化的記憶體；不得讀取或丟棄它，
    /// 因為即使它之前是有效的，也可能已被部分覆寫。
    ///
    /// 呼叫者可能需要注意釋放 `dest` 所指向的記憶體配置（如適用），
    /// 以避免記憶體洩漏（但這不是必要條件）。
    ///
    /// 實作者應透過在展開時丟棄所有可能已建立的元件值來避免洩漏值。
    /// （例如，若正在克隆一個長度為 3 的 `[Foo]`，而對 `Foo::clone()` 的三次呼叫中的
    /// 第二次展開，則第一個已克隆的 `Foo` 應被丟棄。）
    unsafe fn clone_to_uninit(&self, dest: *mut u8);
}

#[unstable(feature = "clone_to_uninit", issue = "126799")]
unsafe impl<T: Clone> CloneToUninit for T {
    #[inline]
    unsafe fn clone_to_uninit(&self, dest: *mut u8) {
        // SAFETY: we're calling a specialization with the same contract
        unsafe { <T as self::uninit::CopySpec>::clone_one(self, dest.cast::<T>()) }
    }
}

#[unstable(feature = "clone_to_uninit", issue = "126799")]
unsafe impl<T: Clone> CloneToUninit for [T] {
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    unsafe fn clone_to_uninit(&self, dest: *mut u8) {
        let dest: *mut [T] = dest.with_metadata_of(self);
        // SAFETY: we're calling a specialization with the same contract
        unsafe { <T as self::uninit::CopySpec>::clone_slice(self, dest) }
    }
}

#[unstable(feature = "clone_to_uninit", issue = "126799")]
unsafe impl CloneToUninit for str {
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    unsafe fn clone_to_uninit(&self, dest: *mut u8) {
        // SAFETY: str is just a [u8] with UTF-8 invariant
        unsafe { self.as_bytes().clone_to_uninit(dest) }
    }
}

#[unstable(feature = "clone_to_uninit", issue = "126799")]
unsafe impl CloneToUninit for crate::ffi::CStr {
    #[cfg_attr(debug_assertions, track_caller)]
    unsafe fn clone_to_uninit(&self, dest: *mut u8) {
        // SAFETY: For now, CStr is just a #[repr(trasnsparent)] [c_char] with some invariants.
        // And we can cast [c_char] to [u8] on all supported platforms (see: to_bytes_with_nul).
        // The pointer metadata properly preserves the length (so NUL is also copied).
        // See: `cstr_metadata_is_length_with_nul` in tests.
        unsafe { self.to_bytes_with_nul().clone_to_uninit(dest) }
    }
}

#[unstable(feature = "bstr", issue = "134915")]
unsafe impl CloneToUninit for crate::bstr::ByteStr {
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    unsafe fn clone_to_uninit(&self, dst: *mut u8) {
        // SAFETY: ByteStr is a `#[repr(transparent)]` wrapper around `[u8]`
        unsafe { self.as_bytes().clone_to_uninit(dst) }
    }
}

/// 基本型別的 `Clone` 實作。
///
/// 無法在 Rust 中描述的實作
/// 在 `rustc_trait_selection` 中的
/// `traits::SelectionContext::copy_clone_conditions()` 裡實作。
mod impls {
    use super::TrivialClone;
    use crate::marker::PointeeSized;

    macro_rules! impl_clone {
        ($($t:ty)*) => {
            $(
                #[stable(feature = "rust1", since = "1.0.0")]
                #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
                impl const Clone for $t {
                    #[inline(always)]
                    fn clone(&self) -> Self {
                        *self
                    }
                }

                #[doc(hidden)]
                #[unstable(feature = "trivial_clone", issue = "none")]
                #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
                unsafe impl const TrivialClone for $t {}
            )*
        }
    }

    impl_clone! {
        usize u8 u16 u32 u64 u128
        isize i8 i16 i32 i64 i128
        f16 f32 f64 f128
        bool char
    }

    #[unstable(feature = "never_type", issue = "35121")]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    impl const Clone for ! {
        #[inline]
        fn clone(&self) -> Self {
            *self
        }
    }

    #[doc(hidden)]
    #[unstable(feature = "trivial_clone", issue = "none")]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    unsafe impl const TrivialClone for ! {}

    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    impl<T: PointeeSized> const Clone for *const T {
        #[inline(always)]
        fn clone(&self) -> Self {
            *self
        }
    }

    #[doc(hidden)]
    #[unstable(feature = "trivial_clone", issue = "none")]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    unsafe impl<T: PointeeSized> const TrivialClone for *const T {}

    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    impl<T: PointeeSized> const Clone for *mut T {
        #[inline(always)]
        fn clone(&self) -> Self {
            *self
        }
    }

    #[doc(hidden)]
    #[unstable(feature = "trivial_clone", issue = "none")]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    unsafe impl<T: PointeeSized> const TrivialClone for *mut T {}

    /// 共享參考可以克隆，但可變參考**不能**！
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    impl<T: PointeeSized> const Clone for &T {
        #[inline(always)]
        #[rustc_diagnostic_item = "noop_method_clone"]
        fn clone(&self) -> Self {
            self
        }
    }

    #[doc(hidden)]
    #[unstable(feature = "trivial_clone", issue = "none")]
    #[rustc_const_unstable(feature = "const_clone", issue = "142757")]
    unsafe impl<T: PointeeSized> const TrivialClone for &T {}

    /// 共享參考可以克隆，但可變參考**不能**！
    #[stable(feature = "rust1", since = "1.0.0")]
    impl<T: PointeeSized> !Clone for &mut T {}
}
