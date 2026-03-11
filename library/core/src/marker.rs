//! 表示型別基本屬性的原始特徵與型別。
//!
//! Rust 型別可以根據其固有屬性以各種有用的方式分類。
//! 這些分類以特徵的形式表示。

#![stable(feature = "rust1", since = "1.0.0")]

mod variance;

#[unstable(feature = "phantom_variance_markers", issue = "135806")]
pub use self::variance::{
    PhantomContravariant, PhantomContravariantLifetime, PhantomCovariant, PhantomCovariantLifetime,
    PhantomInvariant, PhantomInvariantLifetime, Variance, variance,
};
use crate::cell::UnsafeCell;
use crate::clone::TrivialClone;
use crate::cmp;
use crate::fmt::Debug;
use crate::hash::{Hash, Hasher};
use crate::pin::UnsafePinned;

// NOTE: for consistent error messages between `core` and `minicore`, all `diagnostic` attributes
// should be replicated exactly in `minicore` (if `minicore` defines the item).

/// 同時為多個型別實作給定的標記特徵。
///
/// 基本語法如下：
/// ```ignore private macro
/// marker_impls! { MarkerTrait for u8, i8 }
/// ```
/// 也可以實作 `unsafe` 特徵
/// ```ignore private macro
/// marker_impls! { unsafe MarkerTrait for u8, i8 }
/// ```
/// 為所有 impl 添加屬性：
/// ```ignore private macro
/// marker_impls! {
///     #[allow(lint)]
///     #[unstable(feature = "marker_trait", issue = "none")]
///     MarkerTrait for u8, i8
/// }
/// ```
/// 以及使用泛型：
/// ```ignore private macro
/// marker_impls! {
///     MarkerTrait for
///         u8, i8,
///         {T: ?Sized} *const T,
///         {T: ?Sized} *mut T,
///         {T: MarkerTrait} PhantomData<T>,
///         u32,
/// }
/// ```
#[unstable(feature = "internal_impls_macro", issue = "none")]
// Allow implementations of `UnsizedConstParamTy` even though std cannot use that feature.
#[allow_internal_unstable(unsized_const_params)]
macro marker_impls {
    ( $(#[$($meta:tt)*])* $Trait:ident for $({$($bounds:tt)*})? $T:ty $(, $($rest:tt)*)? ) => {
        $(#[$($meta)*])* impl< $($($bounds)*)? > $Trait for $T {}
        marker_impls! { $(#[$($meta)*])* $Trait for $($($rest)*)? }
    },
    ( $(#[$($meta:tt)*])* $Trait:ident for ) => {},

    ( $(#[$($meta:tt)*])* unsafe $Trait:ident for $({$($bounds:tt)*})? $T:ty $(, $($rest:tt)*)? ) => {
        $(#[$($meta)*])* unsafe impl< $($($bounds)*)? > $Trait for $T {}
        marker_impls! { $(#[$($meta)*])* unsafe $Trait for $($($rest)*)? }
    },
    ( $(#[$($meta:tt)*])* unsafe $Trait:ident for ) => {},
}

/// 可以跨執行緒邊界傳遞的型別。
///
/// 此特徵在編譯器認為適當時自動實作。
///
/// 非 `Send` 型別的範例是引用計數指標 [`rc::Rc`][`Rc`]。如果兩個執行緒嘗試複製指向相同
/// 引用計數值的 [`Rc`]，它們可能嘗試同時更新引用計數，這是[未定義行為][ub]，
/// 因為 [`Rc`] 不使用原子操作。它的同類 [`sync::Arc`][arc] 使用原子操作（有一些額外開銷），
/// 因此是 `Send`。
///
/// 更多詳情請參閱 [Nomicon](../../nomicon/send-and-sync.html) 和 [`Sync`] 特徵。
///
/// [`Rc`]: ../../std/rc/struct.Rc.html
/// [arc]: ../../std/sync/struct.Arc.html
/// [ub]: ../../reference/behavior-considered-undefined.html
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "Send"]
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be sent between threads safely",
    label = "`{Self}` cannot be sent between threads safely"
)]
pub unsafe auto trait Send {
    // empty.
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> !Send for *const T {}
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> !Send for *mut T {}

// Most instances arise automatically, but this instance is needed to link up `T: Sync` with
// `&T: Send` (and it also removes the unsound default instance `T Send` -> `&T: Send` that would
// otherwise exist).
#[stable(feature = "rust1", since = "1.0.0")]
unsafe impl<T: Sync + PointeeSized> Send for &T {}

/// 在編譯時具有固定已知大小的型別。
///
/// 所有型別參數都有隱式的 `Sized` 約束。若此約束不適用，可使用特殊語法 `?Sized` 移除它。
///
/// ```
/// # #![allow(dead_code)]
/// struct Foo<T>(T);
/// struct Bar<T: ?Sized>(T);
///
/// // struct FooUse(Foo<[i32]>); // error: Sized is not implemented for [i32]
/// struct BarUse(Bar<[i32]>); // OK
/// ```
///
/// 唯一的例外是特徵的隱式 `Self` 型別。特徵沒有隱式的 `Sized` 約束，
/// 因為這與[特徵物件][trait object]不相容——根據定義，特徵需要與所有可能的實作者一起工作，
/// 因此可以是任意大小。
///
/// 雖然 Rust 允許你將 `Sized` 綁定到特徵，但你之後將無法使用它來形成特徵物件：
///
/// ```
/// # #![allow(unused_variables)]
/// trait Foo { }
/// trait Bar: Sized { }
///
/// struct Impl;
/// impl Foo for Impl { }
/// impl Bar for Impl { }
///
/// let x: &dyn Foo = &Impl;    // OK
/// // let y: &dyn Bar = &Impl; // error: the trait `Bar` cannot be made into an object
/// ```
///
/// [trait object]: ../../book/ch17-02-trait-objects.html
#[doc(alias = "?", alias = "?Sized")]
#[stable(feature = "rust1", since = "1.0.0")]
#[lang = "sized"]
#[diagnostic::on_unimplemented(
    message = "the size for values of type `{Self}` cannot be known at compilation time",
    label = "doesn't have a size known at compile-time"
)]
#[fundamental] // for Default, for example, which requires that `[T]: !Default` be evaluatable
#[rustc_specialization_trait]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
// `Sized` being coinductive, despite having supertraits, is okay as there are no user-written impls,
// and we know that the supertraits are always implemented if the subtrait is just by looking at
// the builtin impls.
#[rustc_coinductive]
pub trait Sized: MetaSized {
    // Empty.
}

/// 可以從指標元資料確定大小的型別。
#[unstable(feature = "sized_hierarchy", issue = "144404")]
#[lang = "meta_sized"]
#[diagnostic::on_unimplemented(
    message = "the size for values of type `{Self}` cannot be known",
    label = "doesn't have a known size"
)]
#[fundamental]
#[rustc_specialization_trait]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
// `MetaSized` being coinductive, despite having supertraits, is okay for the same reasons as
// `Sized` above.
#[rustc_coinductive]
pub trait MetaSized: PointeeSized {
    // Empty
}

/// 可能有也可能沒有大小的型別。
#[unstable(feature = "sized_hierarchy", issue = "144404")]
#[lang = "pointee_sized"]
#[diagnostic::on_unimplemented(
    message = "values of type `{Self}` may or may not have a size",
    label = "may or may not have a known size"
)]
#[fundamental]
#[rustc_specialization_trait]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
#[rustc_coinductive]
pub trait PointeeSized {
    // Empty
}

/// 可以「unsized」為動態大小型別的型別。
///
/// 例如，固定大小陣列型別 `[i8; 2]` 實作 `Unsize<[i8]>` 和 `Unsize<dyn fmt::Debug>`。
///
/// `Unsize` 的所有實作都由編譯器自動提供。這些實作包括：
///
/// - 陣列 `[T; N]` 實作 `Unsize<[T]>`。
/// - 若以下所有條件都滿足，型別實作 `Unsize<dyn Trait + 'a>`：
///   - 該型別實作 `Trait`。
///   - `Trait` 是 dyn 相容的[^1]。
///   - 該型別是固定大小的。
///   - 該型別的生命週期超過 `'a`。
/// - 若以下所有條件都滿足，特徵物件 `dyn TraitA + AutoA... + 'a` 實作 `Unsize<dyn TraitB + AutoB... + 'b>`：
///   - `TraitB` 是 `TraitA` 的父特徵。
///   - `AutoB...` 是 `AutoA...` 的子集。
///   - `'a` 的生命週期超過 `'b`。
/// - 若以下所有條件都滿足，結構體 `Foo<..., T1, ..., Tn, ...>` 實作 `Unsize<Foo<..., U1, ..., Un, ...>>`
///   （任意數量的（型別和常量）參數可以改變）：
///   - `Foo` 只有最後一個欄位的型別涉及參數 `T1`、...、`Tn`。
///   - 結構體的所有其他參數相等。
///   - `Field<T1, ..., Tn>: Unsize<Field<U1, ..., Un>>`，其中 `Field<...>` 代表結構體最後欄位的實際型別。
///
/// `Unsize` 與 [`ops::CoerceUnsized`] 一起使用，以允許像 [`Rc`] 這樣的「使用者定義」容器
/// 包含動態大小型別。更多詳情請參閱 [DST 強制轉換 RFC][RFC982] 和 [Nomicon 中的強制轉換章節][nomicon-coerce]。
///
/// [`ops::CoerceUnsized`]: crate::ops::CoerceUnsized
/// [`Rc`]: ../../std/rc/struct.Rc.html
/// [RFC982]: https://github.com/rust-lang/rfcs/blob/master/text/0982-dst-coercion.md
/// [nomicon-coerce]: ../../nomicon/coercions.html
/// [^1]: 原名為*物件安全*。
#[unstable(feature = "unsize", issue = "18598")]
#[lang = "unsize"]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
pub trait Unsize<T: PointeeSized>: PointeeSized {
    // Empty.
}

/// 在模式匹配中使用常量所需的特徵。
///
/// 常量只有在以下情況下才允許作為模式使用：(a) 其型別實作 `PartialEq`，且 (b) 將常量值
/// 解釋為模式等同於呼叫 `PartialEq`。這確保作為模式使用的常量不會以意外方式暴露實作細節
/// 或造成 semver 危害。
///
/// 此特徵確保條件 (b)。任何派生 `PartialEq` 的型別都自動實作此特徵。
///
/// 實作此特徵（不穩定）是型別作者明確允許比較此型別的常量值的方式；
/// 該操作將遞迴比較所有欄位（包括私有欄位），即使該行為與 `PartialEq` 不同。
/// 這可能使向型別添加更多私有欄位成為 semver 破壞性變更。
#[unstable(feature = "structural_match", issue = "31434")]
#[diagnostic::on_unimplemented(message = "the type `{Self}` does not `#[derive(PartialEq)]`")]
#[lang = "structural_peq"]
pub trait StructuralPartialEq {
    // Empty.
}

marker_impls! {
    #[unstable(feature = "structural_match", issue = "31434")]
    StructuralPartialEq for
        usize, u8, u16, u32, u64, u128,
        isize, i8, i16, i32, i64, i128,
        bool,
        char,
        str /* Technically requires `[u8]: StructuralPartialEq` */,
        (),
        {T, const N: usize} [T; N],
        {T} [T],
        {T: PointeeSized} &T,
}

/// 可以透過簡單複製位元來複製值的型別。
///
/// 預設情況下，變數綁定具有「移動語義」。換句話說：
///
/// ```
/// #[derive(Debug)]
/// struct Foo;
///
/// let x = Foo;
///
/// let y = x;
///
/// // `x` has moved into `y`, and so cannot be used
///
/// // println!("{x:?}"); // error: use of moved value
/// ```
///
/// 然而，如果型別實作 `Copy`，它改而具有「複製語義」：
///
/// ```
/// // We can derive a `Copy` implementation. `Clone` is also required, as it's
/// // a supertrait of `Copy`.
/// #[derive(Debug, Copy, Clone)]
/// struct Foo;
///
/// let x = Foo;
///
/// let y = x;
///
/// // `y` is a copy of `x`
///
/// println!("{x:?}"); // A-OK!
/// ```
///
/// 重要的是注意，在這兩個範例中，唯一的差別是賦值後是否允許訪問 `x`。
/// 在底層，複製和移動都可能導致位元在記憶體中被複製，雖然有時會被最佳化掉。
///
/// ## 如何實作 `Copy`？
///
/// 有兩種方式在你的型別上實作 `Copy`。最簡單的是使用 `derive`：
///
/// ```
/// #[derive(Copy, Clone)]
/// struct MyStruct;
/// ```
///
/// 你也可以手動實作 `Copy` 和 `Clone`：
///
/// ```
/// struct MyStruct;
///
/// impl Copy for MyStruct { }
///
/// impl Clone for MyStruct {
///     fn clone(&self) -> MyStruct {
///         *self
///     }
/// }
/// ```
///
/// 兩者之間有微小差別。`derive` 策略還會在型別參數上放置 `Copy` 約束：
///
/// ```
/// #[derive(Clone)]
/// struct MyStruct<T>(T);
///
/// impl<T: Copy> Copy for MyStruct<T> { }
/// ```
///
/// 這並非總是所需的。例如，共享引用（`&T`）無論 `T` 是否為 `Copy` 都可以複製。
/// 同樣，包含 [`PhantomData`] 等標記的泛型結構體也可能可以通過位複製來複製。
///
/// ## `Copy` 和 `Clone` 有什麼區別？
///
/// 複製是隱式發生的，例如作為賦值 `y = x` 的一部分。`Copy` 的行為不可多載；
/// 它總是簡單的位複製。
///
/// 複製（Clone）是顯式動作，`x.clone()`。[`Clone`] 的實作可以提供安全複製值所需的任何
/// 型別特定行為。例如，[`String`] 的 [`Clone`] 實作需要複製堆上的字串緩衝區。
/// 對 [`String`] 值進行簡單的位複製只會複製指標，導致之後的雙重釋放。
/// 因此，[`String`] 是 [`Clone`] 但不是 `Copy`。
///
/// [`Clone`] 是 `Copy` 的父特徵，因此所有 `Copy` 的型別也必須實作 [`Clone`]。
/// 如果型別是 `Copy`，其 [`Clone`] 實作只需要回傳 `*self`（見上面的範例）。
///
/// ## 我的型別何時可以是 `Copy`？
///
/// 如果型別的所有組成部分都實作 `Copy`，則型別可以實作 `Copy`。例如，以下結構體可以是 `Copy`：
///
/// ```
/// # #[allow(dead_code)]
/// #[derive(Copy, Clone)]
/// struct Point {
///    x: i32,
///    y: i32,
/// }
/// ```
///
/// 結構體可以是 `Copy`，且 [`i32`] 是 `Copy`，因此 `Point` 有資格成為 `Copy`。
/// 相比之下，考慮：
///
/// ```
/// # #![allow(dead_code)]
/// # struct Point;
/// struct PointList {
///     points: Vec<Point>,
/// }
/// ```
///
/// 結構體 `PointList` 不能實作 `Copy`，因為 [`Vec<T>`] 不是 `Copy`。
/// 如果我們嘗試 derive `Copy` 實作，我們會得到錯誤：
///
/// ```text
/// the trait `Copy` cannot be implemented for this type; field `points` does not implement `Copy`
/// ```
///
/// 共享引用（`&T`）也是 `Copy`，因此即使型別持有非 `Copy` 型別 `T` 的共享引用，
/// 型別也可以是 `Copy`。考慮以下結構體，它可以實作 `Copy`，因為它只持有上面非 `Copy`
/// 型別 `PointList` 的*共享引用*：
///
/// ```
/// # #![allow(dead_code)]
/// # struct PointList;
/// #[derive(Copy, Clone)]
/// struct PointListWrapper<'a> {
///     point_list_ref: &'a PointList,
/// }
/// ```
///
/// ## 我的型別何時*不能*是 `Copy`？
///
/// 某些型別無法安全複製。例如，複製 `&mut T` 會創建別名可變引用。
/// 複製 [`String`] 會重複管理 [`String`] 緩衝區的責任，導致雙重釋放。
///
/// 推廣後一種情況，任何實作 [`Drop`] 的型別都不能是 `Copy`，
/// 因為它在管理除自身 [`size_of::<T>`] 位元組之外的某些資源。
///
/// 如果你嘗試在包含非 `Copy` 資料的結構體或列舉上實作 `Copy`，你會得到錯誤 [E0204]。
///
/// [E0204]: ../../error_codes/E0204.html
///
/// ## 我的型別何時*應該*是 `Copy`？
///
/// 一般而言，如果你的型別_能夠_實作 `Copy`，它就應該實作。但請記住，實作 `Copy` 是你
/// 型別公共 API 的一部分。如果型別將來可能成為非 `Copy`，現在省略 `Copy` 實作可能是明智的，
/// 以避免破壞性的 API 變更。
///
/// ## 其他實作者
///
/// 除了[下面列出的實作者][impls]外，以下型別也實作 `Copy`：
///
/// * 函式項型別（即為每個函式定義的不同型別）
/// * 函式指標型別（例如 `fn() -> i32`）
/// * 閉包型別，如果它們不捕獲環境中的任何值，或者所有捕獲的值本身實作 `Copy`。
///   注意，通過共享引用捕獲的變數始終實作 `Copy`（即使被引用的值不是），
///   而通過可變引用捕獲的變數永遠不實作 `Copy`。
///
/// [`Vec<T>`]: ../../std/vec/struct.Vec.html
/// [`String`]: ../../std/string/struct.String.html
/// [`size_of::<T>`]: size_of
/// [impls]: #implementors
#[stable(feature = "rust1", since = "1.0.0")]
#[lang = "copy"]
// This is unsound, but required by `hashbrown`
// FIXME(joboet): change `hashbrown` to use `TrivialClone`
#[rustc_unsafe_specialization_marker]
#[rustc_diagnostic_item = "Copy"]
pub trait Copy: Clone {
    // Empty.
}

/// 產生 `Copy` 特徵 impl 的 derive 巨集。
#[rustc_builtin_macro]
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
#[allow_internal_unstable(core_intrinsics, derive_clone_copy_internals)]
pub macro Copy($item:item) {
    /* compiler built-in */
}

// Implementations of `Copy` for primitive types.
//
// Implementations that cannot be described in Rust
// are implemented in `traits::SelectionContext::copy_clone_conditions()`
// in `rustc_trait_selection`.
marker_impls! {
    #[stable(feature = "rust1", since = "1.0.0")]
    Copy for
        usize, u8, u16, u32, u64, u128,
        isize, i8, i16, i32, i64, i128,
        f16, f32, f64, f128,
        bool, char,
        {T: PointeeSized} *const T,
        {T: PointeeSized} *mut T,

}

#[unstable(feature = "never_type", issue = "35121")]
impl Copy for ! {}

/// 共享引用可以複製，但可變引用*不能*！
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> Copy for &T {}

/// 允許在 union 欄位和 unsafe binder 型別中使用的型別的標記特徵。
///
/// 為以下型別實作：
/// * 所有 `T` 的 `&T`、`&mut T`，
/// * 所有 `T` 的 `ManuallyDrop<T>`，
/// * 元素實作 `BikeshedGuaranteedNoDrop` 的元組和陣列，
/// * 或者其他所有 `Copy` 的型別。
///
/// 值得注意的是，出於 semver 原因，這不包括所有可簡單析構的型別。
///
/// 目前暫定名稱。此特徵除了反映 union 中欄位有效性允許的型別集合外，不做其他任何事情。
#[unstable(feature = "bikeshed_guaranteed_no_drop", issue = "none")]
#[lang = "bikeshed_guaranteed_no_drop"]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
#[doc(hidden)]
pub trait BikeshedGuaranteedNoDrop {}

/// 在執行緒之間共享引用是安全的型別。
///
/// 此特徵在編譯器認為適當時自動實作。
///
/// 精確定義是：型別 `T` 是 [`Sync`] 若且唯若 `&T` 是 [`Send`]。換句話說，
/// 如果在執行緒之間傳遞 `&T` 引用時不存在[未定義行為][ub]（包括資料競爭）的可能性。
///
/// 可以預期，像 [`u8`] 和 [`f64`] 這樣的原始型別都是 [`Sync`]，
/// 包含它們的簡單聚合型別（如元組、結構體和列舉）也是。
/// 更多基本 [`Sync`] 型別的範例包括像 `&T` 這樣的「不可變」型別，
/// 以及具有簡單繼承可變性的型別，例如 [`Box<T>`][box]、[`Vec<T>`][vec] 和大多數其他集合型別。
/// （泛型參數需要是 [`Sync`] 才能使其容器成為 [`Sync`]。）
///
/// 定義的一個有些令人驚訝的結果是，`&mut T`（如果 `T` 是 `Sync`）是 `Sync`，
/// 即使看起來這可能提供不同步的可變性。訣竅是共享引用後面的可變引用（即 `& &mut T`）
/// 變為只讀，就好像它是 `& &T` 一樣。因此不存在資料競爭的風險。
///
/// [`Sync`] 和 [`Send`] 與引用的關係的簡短概述：
/// * `&T` 是 [`Send`] 若且唯若 `T` 是 [`Sync`]
/// * `&mut T` 是 [`Send`] 若且唯若 `T` 是 [`Send`]
/// * `&T` 和 `&mut T` 是 [`Sync`] 若且唯若 `T` 是 [`Sync`]
///
/// 不是 `Sync` 的型別是那些以非執行緒安全形式具有「內部可變性」的型別，
/// 例如 [`Cell`][cell] 和 [`RefCell`][refcell]。這些型別允許即使通過不可變的共享引用也能
/// 改變其內容。例如，[`Cell<T>`][cell] 上的 `set` 方法接受 `&self`，因此它只需要一個
/// 共享引用 [`&Cell<T>`][cell]。該方法不執行任何同步，因此 [`Cell`][cell] 不能是 `Sync`。
///
/// 非 `Sync` 型別的另一個範例是引用計數指標 [`Rc`][rc]。
/// 給定任何引用 [`&Rc<T>`][rc]，你可以克隆一個新的 [`Rc<T>`][rc]，以非原子方式修改引用計數。
///
/// 對於需要執行緒安全內部可變性的情況，Rust 提供了[原子資料型別][atomic data types]，
/// 以及通過 [`sync::Mutex`][mutex] 和 [`sync::RwLock`][rwlock] 的顯式鎖。
/// 這些型別確保任何變更都不會導致資料競爭，因此這些型別是 `Sync`。
/// 同樣，[`sync::Arc`][arc] 提供了 [`Rc`][rc] 的執行緒安全版本。
///
/// 任何具有內部可變性的型別也必須在可以通過共享引用改變的值周圍使用
/// [`cell::UnsafeCell`][unsafecell] 包裝器。不這樣做是[未定義行為][ub]。
/// 例如，從 `&T` [`transmute`][transmute] 到 `&mut T` 是無效的。
///
/// 更多關於 `Sync` 的詳情請參閱 [Nomicon][nomicon-send-and-sync]。
///
/// [box]: ../../std/boxed/struct.Box.html
/// [vec]: ../../std/vec/struct.Vec.html
/// [cell]: crate::cell::Cell
/// [refcell]: crate::cell::RefCell
/// [rc]: ../../std/rc/struct.Rc.html
/// [arc]: ../../std/sync/struct.Arc.html
/// [atomic data types]: crate::sync::atomic
/// [mutex]: ../../std/sync/struct.Mutex.html
/// [rwlock]: ../../std/sync/struct.RwLock.html
/// [unsafecell]: crate::cell::UnsafeCell
/// [ub]: ../../reference/behavior-considered-undefined.html
/// [transmute]: crate::mem::transmute
/// [nomicon-send-and-sync]: ../../nomicon/send-and-sync.html
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "Sync"]
#[lang = "sync"]
#[rustc_on_unimplemented(
    on(
        Self = "core::cell::once::OnceCell<T>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::OnceLock` instead"
    ),
    on(
        Self = "core::cell::Cell<u8>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU8` instead",
    ),
    on(
        Self = "core::cell::Cell<u16>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU16` instead",
    ),
    on(
        Self = "core::cell::Cell<u32>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU32` instead",
    ),
    on(
        Self = "core::cell::Cell<u64>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU64` instead",
    ),
    on(
        Self = "core::cell::Cell<usize>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicUsize` instead",
    ),
    on(
        Self = "core::cell::Cell<i8>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI8` instead",
    ),
    on(
        Self = "core::cell::Cell<i16>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI16` instead",
    ),
    on(
        Self = "core::cell::Cell<i32>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI32` instead",
    ),
    on(
        Self = "core::cell::Cell<i64>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI64` instead",
    ),
    on(
        Self = "core::cell::Cell<isize>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicIsize` instead",
    ),
    on(
        Self = "core::cell::Cell<bool>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicBool` instead",
    ),
    on(
        all(
            Self = "core::cell::Cell<T>",
            not(Self = "core::cell::Cell<u8>"),
            not(Self = "core::cell::Cell<u16>"),
            not(Self = "core::cell::Cell<u32>"),
            not(Self = "core::cell::Cell<u64>"),
            not(Self = "core::cell::Cell<usize>"),
            not(Self = "core::cell::Cell<i8>"),
            not(Self = "core::cell::Cell<i16>"),
            not(Self = "core::cell::Cell<i32>"),
            not(Self = "core::cell::Cell<i64>"),
            not(Self = "core::cell::Cell<isize>"),
            not(Self = "core::cell::Cell<bool>")
        ),
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock`",
    ),
    on(
        Self = "core::cell::RefCell<T>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead",
    ),
    message = "`{Self}` cannot be shared between threads safely",
    label = "`{Self}` cannot be shared between threads safely"
)]
pub unsafe auto trait Sync {
    // FIXME(estebank): once support to add notes in `rustc_on_unimplemented`
    // lands in beta, and it has been extended to check whether a closure is
    // anywhere in the requirement chain, extend it as such (#48534):
    // ```
    // on(
    //     closure,
    //     note="`{Self}` cannot be shared safely, consider marking the closure `move`"
    // ),
    // ```

    // Empty
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> !Sync for *const T {}
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> !Sync for *mut T {}

/// 用於標記「行為類似」擁有 `T` 的事物的零大小型別。
///
/// 在你的型別中添加 `PhantomData<T>` 欄位告訴編譯器你的型別表現得好像它儲存了型別 `T`
/// 的值，即使它實際上並沒有。此資訊在計算某些安全屬性時使用。
///
/// 有關如何使用 `PhantomData<T>` 的更深入說明，請參閱
/// [Nomicon](../../nomicon/phantom-data.html)。
///
/// # 一個鬼鬼祟祟的注意事項 👻👻👻
///
/// 雖然兩者都有嚇人的名字，但 `PhantomData` 和「幽靈型別」是相關但不完全相同的。
/// 幽靈型別參數只是一個從未使用的型別參數。在 Rust 中，這通常會導致編譯器發出警告，
/// 解決方案是通過 `PhantomData` 添加一個「虛擬」使用。
///
/// # Examples
///
/// ## 未使用的生命週期參數
///
/// `PhantomData` 最常見的使用案例也許是具有未使用生命週期參數的結構體，
/// 通常作為某些 unsafe 程式碼的一部分。例如，以下是一個具有兩個型別為 `*const T`
/// 的指標的結構體 `Slice`，據推測指向某個陣列：
///
/// ```compile_fail,E0392
/// struct Slice<'a, T> {
///     start: *const T,
///     end: *const T,
/// }
/// ```
///
/// 意圖是底層資料只在生命週期 `'a` 內有效，因此 `Slice` 不應超過 `'a` 的生命週期。
/// 然而，這個意圖在程式碼中沒有表達，因為沒有使用生命週期 `'a`，
/// 因此不清楚它適用於什麼資料。我們可以通過告訴編譯器*表現得好像* `Slice` 結構體
/// 包含引用 `&'a T` 來糾正這一點：
///
/// ```
/// use std::marker::PhantomData;
///
/// # #[allow(dead_code)]
/// struct Slice<'a, T> {
///     start: *const T,
///     end: *const T,
///     phantom: PhantomData<&'a T>,
/// }
/// ```
///
/// 這也隨之推斷出生命週期約束 `T: 'a`，表明 `T` 中的任何引用在生命週期 `'a` 內有效。
///
/// 初始化 `Slice` 時，只需為 `phantom` 欄位提供值 `PhantomData`：
///
/// ```
/// # #![allow(dead_code)]
/// # use std::marker::PhantomData;
/// # struct Slice<'a, T> {
/// #     start: *const T,
/// #     end: *const T,
/// #     phantom: PhantomData<&'a T>,
/// # }
/// fn borrow_vec<T>(vec: &Vec<T>) -> Slice<'_, T> {
///     let ptr = vec.as_ptr();
///     Slice {
///         start: ptr,
///         end: unsafe { ptr.add(vec.len()) },
///         phantom: PhantomData,
///     }
/// }
/// ```
///
/// ## 未使用的型別參數
///
/// 有時你有未使用的型別參數，表明結構體「綁定」到什麼類型的資料，即使該資料在結構體本身中
/// 實際上找不到。以下是 [FFI] 中出現此情況的範例。外部介面使用型別為 `*mut ()` 的控制碼
/// 來引用不同型別的 Rust 值。我們使用包裝控制碼的結構體 `ExternalResource` 上的幽靈型別
/// 參數來追蹤 Rust 型別。
///
/// [FFI]: ../../book/ch19-01-unsafe-rust.html#using-extern-functions-to-call-external-code
///
/// ```
/// # #![allow(dead_code)]
/// # trait ResType { }
/// # struct ParamType;
/// # mod foreign_lib {
/// #     pub fn new(_: usize) -> *mut () { 42 as *mut () }
/// #     pub fn do_stuff(_: *mut (), _: usize) {}
/// # }
/// # fn convert_params(_: ParamType) -> usize { 42 }
/// use std::marker::PhantomData;
///
/// struct ExternalResource<R> {
///    resource_handle: *mut (),
///    resource_type: PhantomData<R>,
/// }
///
/// impl<R: ResType> ExternalResource<R> {
///     fn new() -> Self {
///         let size_of_res = size_of::<R>();
///         Self {
///             resource_handle: foreign_lib::new(size_of_res),
///             resource_type: PhantomData,
///         }
///     }
///
///     fn do_stuff(&self, param: ParamType) {
///         let foreign_params = convert_params(param);
///         foreign_lib::do_stuff(self.resource_handle, foreign_params);
///     }
/// }
/// ```
///
/// ## 所有權和析構檢查
///
/// `PhantomData` 與析構檢查的確切互動**將來可能會改變**。
///
/// 目前，添加型別為 `PhantomData<T>` 的欄位表明你的型別在極少數情況下*擁有*型別 `T` 的資料。
/// 這反過來會影響 Rust 編譯器的[析構檢查][drop check]分析。確切規則請參閱
/// [析構檢查][drop check]文件。
///
/// ## 佈局
///
/// 對所有 `T`，以下保證成立：
/// * `size_of::<PhantomData<T>>() == 0`
/// * `align_of::<PhantomData<T>>() == 1`
///
/// [drop check]: Drop#drop-check
#[lang = "phantom_data"]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct PhantomData<T: PointeeSized>;

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> Hash for PhantomData<T> {
    #[inline]
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> cmp::PartialEq for PhantomData<T> {
    fn eq(&self, _other: &PhantomData<T>) -> bool {
        true
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> cmp::Eq for PhantomData<T> {}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> cmp::PartialOrd for PhantomData<T> {
    fn partial_cmp(&self, _other: &PhantomData<T>) -> Option<cmp::Ordering> {
        Option::Some(cmp::Ordering::Equal)
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> cmp::Ord for PhantomData<T> {
    fn cmp(&self, _other: &PhantomData<T>) -> cmp::Ordering {
        cmp::Ordering::Equal
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> Copy for PhantomData<T> {}

#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> Clone for PhantomData<T> {
    fn clone(&self) -> Self {
        Self
    }
}

#[doc(hidden)]
#[unstable(feature = "trivial_clone", issue = "none")]
unsafe impl<T: PointeeSized> TrivialClone for PhantomData<T> {}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_default", issue = "143894")]
impl<T: PointeeSized> const Default for PhantomData<T> {
    fn default() -> Self {
        Self
    }
}

#[unstable(feature = "structural_match", issue = "31434")]
impl<T: PointeeSized> StructuralPartialEq for PhantomData<T> {}

/// 編譯器內部特徵，用於表示列舉判別值的型別。
///
/// 此特徵對每個型別自動實作，並不為 [`mem::Discriminant`] 添加任何保證。
/// 在 `DiscriminantKind::Discriminant` 和 `mem::Discriminant` 之間進行 transmute
/// 是**未定義行為**。
///
/// [`mem::Discriminant`]: crate::mem::Discriminant
#[unstable(
    feature = "discriminant_kind",
    issue = "none",
    reason = "this trait is unlikely to ever be stabilized, use `mem::discriminant` instead"
)]
#[lang = "discriminant_kind"]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
pub trait DiscriminantKind {
    /// 判別值的型別，必須滿足 `mem::Discriminant` 所要求的特徵約束。
    #[lang = "discriminant_type"]
    type Discriminant: Clone + Copy + Debug + Eq + PartialEq + Hash + Send + Sync + Unpin;
}

/// 用於確定型別在內部（但不通過間接引用）是否包含任何 `UnsafeCell`。
/// 這會影響例如該型別的 `static` 是否放置在唯讀靜態記憶體或可寫靜態記憶體中。
/// 這可用於宣告具有泛型型別的常量不包含內部可變性，進而允許將常量放在引用後面。
///
/// # Safety
///
/// 此特徵是語言的核心部分，為了便利性只是在 libcore 中以特徵的形式表達。
/// *不要*為其他型別實作它。
// FIXME: Eventually this trait should become `#[rustc_deny_explicit_impl]`.
// That requires porting the impls below to native internal impls.
#[lang = "freeze"]
#[unstable(feature = "freeze", issue = "121675")]
pub unsafe auto trait Freeze {}

#[unstable(feature = "freeze", issue = "121675")]
impl<T: PointeeSized> !Freeze for UnsafeCell<T> {}
marker_impls! {
    #[unstable(feature = "freeze", issue = "121675")]
    unsafe Freeze for
        {T: PointeeSized} PhantomData<T>,
        {T: PointeeSized} *const T,
        {T: PointeeSized} *mut T,
        {T: PointeeSized} &T,
        {T: PointeeSized} &mut T,
}

/// 用於確定型別在內部（但不通過間接引用）是否包含任何 `UnsafePinned`（或 `PhantomPinned`）。
/// 這會影響例如我們是否為 `&mut T` 發出 `noalias` 元資料。
///
/// 這是 [RFC 3467](https://rust-lang.github.io/rfcs/3467-unsafe-pinned.html) 的一部分，
/// 由 [#125735](https://github.com/rust-lang/rust/issues/125735) 追蹤。
#[lang = "unsafe_unpin"]
pub(crate) unsafe auto trait UnsafeUnpin {}

impl<T: ?Sized> !UnsafeUnpin for UnsafePinned<T> {}
unsafe impl<T: ?Sized> UnsafeUnpin for PhantomData<T> {}
unsafe impl<T: ?Sized> UnsafeUnpin for *const T {}
unsafe impl<T: ?Sized> UnsafeUnpin for *mut T {}
unsafe impl<T: ?Sized> UnsafeUnpin for &T {}
unsafe impl<T: ?Sized> UnsafeUnpin for &mut T {}

/// 不需要任何釘住保證的型別。
///
/// 有關「釘住」是什麼的資訊，請參閱 [`pin` 模組][`pin` module] 文件。
///
/// 為 `T` 實作 `Unpin` 特徵表達了 `T` 對釘住無關緊要的事實：
/// 它不應暴露也不應依賴任何釘住保證。這反過來意味著指向此類型別的 `Pin` 包裝指標
/// 可以具有*完全不受限制*的 API。換句話說，如果 `T: Unpin`，型別 `T` 的值將*不*受
/// 釘住所提供的不變量約束，即使被指向它的 [`Pin<Ptr>`] 「釘住」時也是如此。
/// 當型別 `T` 的值被 [`Pin<Ptr>`] 指向時，[`Pin`] 不會像通常那樣限制對被指向值的訪問，
/// 從而允許使用者對該值做他們通常可以使用非 [`Pin`] 包裝的 `Ptr` 做的任何事情。
///
/// 此特徵的想法是減輕 API 的人體工程學問題——這些 API 對某些型別需要使用 [`Pin`] 來保證
/// 健全性，但也希望被不關心釘住的其他型別使用。此類 API 的主要範例是 [`Future::poll`]。
/// 有許多 [`Future`] 型別不關心釘住。這些 future 可以實作 `Unpin`，從而繞過 API 中與
/// 釘住相關的限制，同時仍允許*確實*需要釘住的 [`Future`] 子集得到健全實作。
///
/// 有關 [`Unpin`] 在更廣泛的釘住系統中的影響的更多討論，請參閱 [`pin` 模組][`pin` module]
/// 中的[關於 `Unpin` 的章節][section about `Unpin`]。
///
/// `Unpin` 對未釘住的資料完全沒有影響。特別是，[`mem::replace`] 可以移動 `!Unpin` 資料，
/// 這在釘住時是不可移動的（[`mem::replace`] 適用於任何 `&mut T`，不僅限於 `T: Unpin` 時）。
///
/// *然而*，你不能對通過 [`Pin<Ptr>`] 包裝並指向它而被*釘住*的 `!Unpin` 資料使用
/// [`mem::replace`]。這是因為你無法（安全地）使用 [`Pin<Ptr>`] 獲取指向其被指向值的
/// `&mut T`，而你需要這個來呼叫 [`mem::replace`]，而*這*正是使此系統工作的原因。
///
/// 因此，例如，以下操作只能在實作 `Unpin` 的型別上進行：
///
/// ```rust
/// # #![allow(unused_must_use)]
/// use std::mem;
/// use std::pin::Pin;
///
/// let mut string = "this".to_string();
/// let mut pinned_string = Pin::new(&mut string);
///
/// // We need a mutable reference to call `mem::replace`.
/// // We can obtain such a reference by (implicitly) invoking `Pin::deref_mut`,
/// // but that is only possible because `String` implements `Unpin`.
/// mem::replace(&mut *pinned_string, "other".to_string());
/// ```
///
/// 此特徵對幾乎所有型別自動實作。只要組成欄位的所有型別也是 [`Unpin`]，編譯器可以自由地
/// 採取保守立場，將型別標記為 [`Unpin`]。這是因為如果型別實作 [`Unpin`]，那麼該型別的
/// 實作依賴釘住相關保證來保證健全性是不健全的，*即使*通過「釘住」指標查看時也是如此！
/// 依賴釘住來保證健全性的型別的實作者有責任通過添加 [`PhantomPinned`] 欄位確保該型別
/// *不*被標記為 [`Unpin`]。更多詳情請參閱 [`pin` 模組][`pin` module] 文件。
///
/// [`mem::replace`]: crate::mem::replace "mem replace"
/// [`Future`]: crate::future::Future "Future"
/// [`Future::poll`]: crate::future::Future::poll "Future poll"
/// [`Pin`]: crate::pin::Pin "Pin"
/// [`Pin<Ptr>`]: crate::pin::Pin "Pin"
/// [`pin` module]: crate::pin "pin module"
/// [section about `Unpin`]: crate::pin#unpin "pin module docs about unpin"
/// [`unsafe`]: ../../std/keyword.unsafe.html "keyword unsafe"
#[stable(feature = "pin", since = "1.33.0")]
#[diagnostic::on_unimplemented(
    note = "consider using the `pin!` macro\nconsider using `Box::pin` if you need to access the pinned value outside of the current scope",
    message = "`{Self}` cannot be unpinned"
)]
#[lang = "unpin"]
pub auto trait Unpin {}

/// 不實作 `Unpin` 的標記型別。
///
/// 如果型別包含 `PhantomPinned`，它預設不會實作 `Unpin`。
//
// FIXME(unsafe_pinned): This is *not* a stable guarantee we want to make, at least not yet.
// Note that for backwards compatibility with the new [`UnsafePinned`] wrapper type, placing this
// marker in your struct acts as if you wrapped the entire struct in an `UnsafePinned`. This type
// will likely eventually be deprecated, and all new code should be using `UnsafePinned` instead.
#[stable(feature = "pin", since = "1.33.0")]
#[derive(Debug, Default, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PhantomPinned;

#[stable(feature = "pin", since = "1.33.0")]
impl !Unpin for PhantomPinned {}

// This is a small hack to allow existing code which uses PhantomPinned to opt-out of noalias to
// continue working. Ideally PhantomPinned could just wrap an `UnsafePinned<()>` to get the same
// effect, but we can't add a new field to an already stable unit struct -- that would be a breaking
// change.
impl !UnsafeUnpin for PhantomPinned {}

marker_impls! {
    #[stable(feature = "pin", since = "1.33.0")]
    Unpin for
        {T: PointeeSized} &T,
        {T: PointeeSized} &mut T,
}

marker_impls! {
    #[stable(feature = "pin_raw", since = "1.38.0")]
    Unpin for
        {T: PointeeSized} *const T,
        {T: PointeeSized} *mut T,
}

/// 可以析構的型別的標記。
///
/// 這應該用於 `[const]` 約束，因為非 const 約束對每個型別都成立。
#[unstable(feature = "const_destruct", issue = "133214")]
#[rustc_const_unstable(feature = "const_destruct", issue = "133214")]
#[lang = "destruct"]
#[rustc_on_unimplemented(message = "can't drop `{Self}`", append_const_msg)]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
pub const trait Destruct: PointeeSized {}

/// 元組型別的標記。
///
/// 此特徵的實作是內建的，不能為任何使用者型別實作。
#[unstable(feature = "tuple_trait", issue = "none")]
#[lang = "tuple_trait"]
#[diagnostic::on_unimplemented(message = "`{Self}` is not a tuple")]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
pub trait Tuple {}

/// 可用作 `const` 泛型參數型別的型別標記。
///
/// 這些型別必須具有適當的等價關係（`Eq`）並且必須自動派生（`StructuralPartialEq`）。
/// 編譯器中有一個硬編碼檢查，確保所有欄位也是 `ConstParamTy`，
/// 這意味著遞迴地，所有欄位都是 `StructuralPartialEq`。
#[lang = "const_param_ty"]
#[unstable(feature = "unsized_const_params", issue = "95174")]
#[diagnostic::on_unimplemented(message = "`{Self}` can't be used as a const parameter type")]
#[allow(multiple_supertrait_upcastable)]
// We name this differently than the derive macro so that the `adt_const_params` can
// be used independently of `unsized_const_params` without requiring a full path
// to the derive macro every time it is used. This should be renamed on stabilization.
pub trait ConstParamTy_: StructuralPartialEq + Eq {}

/// 產生 `ConstParamTy` 特徵 impl 的 derive 巨集。
#[rustc_builtin_macro]
#[allow_internal_unstable(unsized_const_params)]
#[unstable(feature = "adt_const_params", issue = "95174")]
pub macro ConstParamTy($item:item) {
    /* compiler built-in */
}

// FIXME(adt_const_params): handle `ty::FnDef`/`ty::Closure`
marker_impls! {
    #[unstable(feature = "adt_const_params", issue = "95174")]
    ConstParamTy_ for
        usize, u8, u16, u32, u64, u128,
        isize, i8, i16, i32, i64, i128,
        bool,
        char,
        (),
        {T: ConstParamTy_, const N: usize} [T; N],
}

marker_impls! {
    #[unstable(feature = "unsized_const_params", issue = "95174")]
    #[unstable_feature_bound(unsized_const_params)]
    ConstParamTy_ for
        str,
        {T: ConstParamTy_} [T],
        {T: ConstParamTy_ + ?Sized} &T,
}

/// 所有函式指標共同實作的特徵。
//
// Note that while the trait is internal and unstable it is nevertheless
// exposed as a public bound of the stable `core::ptr::fn_addr_eq` function.
#[unstable(
    feature = "fn_ptr_trait",
    issue = "none",
    reason = "internal trait for implementing various traits for all function pointers"
)]
#[lang = "fn_ptr_trait"]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
pub trait FnPtr: Copy + Clone {
    /// 回傳函式指標的位址。
    #[lang = "fn_ptr_addr"]
    fn addr(self) -> *const ();
}

/// 使智慧指標可與特徵物件一起使用的 derive 巨集。
///
/// # 此巨集的作用
///
/// 此巨集旨在與使用者定義的指標型別一起使用，並使得可以對使用者定義指標的被指向對象
/// 執行強制轉換。這有兩個方面：
///
/// ## 被指向對象的 unsizing 強制轉換
///
/// 通過使用此巨集，以下範例將可以編譯：
/// ```
/// #![feature(derive_coerce_pointee)]
/// use std::marker::CoercePointee;
/// use std::ops::Deref;
///
/// #[derive(CoercePointee)]
/// #[repr(transparent)]
/// struct MySmartPointer<T: ?Sized>(Box<T>);
///
/// impl<T: ?Sized> Deref for MySmartPointer<T> {
///     type Target = T;
///     fn deref(&self) -> &T {
///         &self.0
///     }
/// }
///
/// trait MyTrait {}
///
/// impl MyTrait for i32 {}
///
/// fn main() {
///     let ptr: MySmartPointer<i32> = MySmartPointer(Box::new(4));
///
///     // This coercion would be an error without the derive.
///     let ptr: MySmartPointer<dyn MyTrait> = ptr;
/// }
/// ```
/// 若沒有 `#[derive(CoercePointee)]` 巨集，此範例將因以下錯誤而失敗：
/// ```text
/// error[E0308]: mismatched types
///   --> src/main.rs:11:44
///    |
/// 11 |     let ptr: MySmartPointer<dyn MyTrait> = ptr;
///    |              ---------------------------   ^^^ expected `MySmartPointer<dyn MyTrait>`, found `MySmartPointer<i32>`
///    |              |
///    |              expected due to this
///    |
///    = note: expected struct `MySmartPointer<dyn MyTrait>`
///               found struct `MySmartPointer<i32>`
///    = help: `i32` implements `MyTrait` so you could box the found value and coerce it to the trait object `Box<dyn MyTrait>`, you will have to change the expected type as well
/// ```
///
/// ## Dyn 相容性
///
/// 此巨集允許你在使用者定義的指標型別上進行分發。也就是說，使用該型別作為接收者的特徵
/// 是 dyn 相容的。例如，以下程式碼可以編譯：
///
/// ```
/// #![feature(arbitrary_self_types, derive_coerce_pointee)]
/// use std::marker::CoercePointee;
/// use std::ops::Deref;
///
/// #[derive(CoercePointee)]
/// #[repr(transparent)]
/// struct MySmartPointer<T: ?Sized>(Box<T>);
///
/// impl<T: ?Sized> Deref for MySmartPointer<T> {
///     type Target = T;
///     fn deref(&self) -> &T {
///         &self.0
///     }
/// }
///
/// // You can always define this trait. (as long as you have #![feature(arbitrary_self_types)])
/// trait MyTrait {
///     fn func(self: MySmartPointer<Self>);
/// }
///
/// // But using `dyn MyTrait` requires #[derive(CoercePointee)].
/// fn call_func(value: MySmartPointer<dyn MyTrait>) {
///     value.func();
/// }
/// ```
/// 若從結構體中移除 `#[derive(CoercePointee)]` 標注，上述範例將因此錯誤訊息而失敗：
/// ```text
/// error[E0038]: the trait `MyTrait` is not dyn compatible
///   --> src/lib.rs:21:36
///    |
/// 17 |     fn func(self: MySmartPointer<Self>);
///    |                   -------------------- help: consider changing method `func`'s `self` parameter to be `&self`: `&Self`
/// ...
/// 21 | fn call_func(value: MySmartPointer<dyn MyTrait>) {
///    |                                    ^^^^^^^^^^^ `MyTrait` is not dyn compatible
///    |
/// note: for a trait to be dyn compatible it needs to allow building a vtable
///       for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#object-safety>
///   --> src/lib.rs:17:19
///    |
/// 16 | trait MyTrait {
///    |       ------- this trait is not dyn compatible...
/// 17 |     fn func(self: MySmartPointer<Self>);
///    |                   ^^^^^^^^^^^^^^^^^^^^ ...because method `func`'s `self` parameter cannot be dispatched on
/// ```
///
/// # 使用此巨集的要求
///
/// 此巨集只有在以下情況下才能使用：
/// * 型別是 `#[repr(transparent)]` 結構體。
/// * 其非零大小欄位的型別必須是標準庫指標型別
///   （引用、原始指標、`NonNull`、`Box`、`Rc`、`Arc` 等）或另一個也使用
///   `#[derive(CoercePointee)]` 巨集的使用者定義型別。
/// * 零大小欄位不得提及任何泛型參數，除非零大小欄位的型別為 [`PhantomData`]。
///
/// ## 多個型別參數
///
/// 如果型別有多個型別參數，則必須明確指定哪一個應用於動態分發。例如：
/// ```
/// # #![feature(derive_coerce_pointee)]
/// # use std::marker::{CoercePointee, PhantomData};
/// #[derive(CoercePointee)]
/// #[repr(transparent)]
/// struct MySmartPointer<#[pointee] T: ?Sized, U> {
///     ptr: Box<T>,
///     _phantom: PhantomData<U>,
/// }
/// ```
/// 當結構體只有一個型別參數時，指定 `#[pointee]` 是允許的，但不是必需的。
///
/// # Examples
///
/// `Rc` 型別的自訂實作：
/// ```
/// #![feature(derive_coerce_pointee)]
/// use std::marker::CoercePointee;
/// use std::ops::Deref;
/// use std::ptr::NonNull;
///
/// #[derive(CoercePointee)]
/// #[repr(transparent)]
/// pub struct Rc<T: ?Sized> {
///     inner: NonNull<RcInner<T>>,
/// }
///
/// struct RcInner<T: ?Sized> {
///     refcount: usize,
///     value: T,
/// }
///
/// impl<T: ?Sized> Deref for Rc<T> {
///     type Target = T;
///     fn deref(&self) -> &T {
///         let ptr = self.inner.as_ptr();
///         unsafe { &(*ptr).value }
///     }
/// }
///
/// impl<T> Rc<T> {
///     pub fn new(value: T) -> Self {
///         let inner = Box::new(RcInner {
///             refcount: 1,
///             value,
///         });
///         Self {
///             inner: NonNull::from(Box::leak(inner)),
///         }
///     }
/// }
///
/// impl<T: ?Sized> Clone for Rc<T> {
///     fn clone(&self) -> Self {
///         // A real implementation would handle overflow here.
///         unsafe { (*self.inner.as_ptr()).refcount += 1 };
///         Self { inner: self.inner }
///     }
/// }
///
/// impl<T: ?Sized> Drop for Rc<T> {
///     fn drop(&mut self) {
///         let ptr = self.inner.as_ptr();
///         unsafe { (*ptr).refcount -= 1 };
///         if unsafe { (*ptr).refcount } == 0 {
///             drop(unsafe { Box::from_raw(ptr) });
///         }
///     }
/// }
/// ```
#[rustc_builtin_macro(CoercePointee, attributes(pointee))]
#[allow_internal_unstable(dispatch_from_dyn, coerce_unsized, unsize, coerce_pointee_validated)]
#[rustc_diagnostic_item = "CoercePointee"]
#[unstable(feature = "derive_coerce_pointee", issue = "123430")]
pub macro CoercePointee($item:item) {
    /* compiler built-in */
}

/// 為具有 `derive(CoercePointee)` 的 ADT 實作的特徵，使得編譯器可以強制驗證
/// derive 的 impl 在展開後是有效的，因為 derive 比手寫 impl 有更嚴格的要求。
///
/// 此特徵不打算由使用者實作或用於驗證以外的用途，因此永遠不應穩定化。
#[lang = "coerce_pointee_validated"]
#[unstable(feature = "coerce_pointee_validated", issue = "none")]
#[doc(hidden)]
pub trait CoercePointeeValidated {
    /* compiler built-in */
}
