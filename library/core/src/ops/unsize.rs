use crate::marker::{PointeeSized, Unsize};

/// 表示此為指標或其包裝型別的特徵，
/// 其中可對被指向的型別執行大小調整（unsizing）。
///
/// 詳情請參閱 [DST 強制轉換 RFC][dst-coerce] 和
/// [Nomicon 中關於強制轉換的條目][nomicon-coerce]。
///
/// 對於內建指標型別，若 `T: Unsize<U>`，則指向 `T` 的指標將
/// 透過從細指標轉換為胖指標，強制轉換為指向 `U` 的指標。
///
/// 對於自訂型別，此處的強制轉換透過將 `Foo<T>` 強制轉換為 `Foo<U>` 來運作，
/// 前提是存在 `CoerceUnsized<Foo<U>> for Foo<T>` 的實作。
/// 只有在 `Foo<T>` 中只有單一個涉及 `T` 的非 phantomdata 欄位時，
/// 才能撰寫這樣的實作。若該欄位的型別為 `Bar<T>`，則必須存在
/// `CoerceUnsized<Bar<U>> for Bar<T>` 的實作。強制轉換將透過把
/// `Bar<T>` 欄位強制轉換為 `Bar<U>` 並從 `Foo<T>` 填入其餘欄位
/// 來建立 `Foo<U>`。這將有效地向下鑽取至指標欄位並執行強制轉換。
///
/// 通常，對於智慧指標，您將實作
/// `CoerceUnsized<Ptr<U>> for Ptr<T> where T: Unsize<U>, U: ?Sized`，
/// 並可選擇在 `T` 本身上加上 `?Sized` 界限。對於直接嵌入 `T` 的包裝型別，
/// 如 `Cell<T>` 和 `RefCell<T>`，您可以直接實作
/// `CoerceUnsized<Wrap<U>> for Wrap<T> where T: CoerceUnsized<U>`。
/// 這將使 `Cell<Box<T>>` 等型別的強制轉換得以運作。
///
/// [`Unsize`][unsize] 用於標記可在指標後方強制轉換為 DST 的型別。
/// 它由編譯器自動實作。
///
/// [dst-coerce]: https://github.com/rust-lang/rfcs/blob/master/text/0982-dst-coercion.md
/// [unsize]: crate::marker::Unsize
/// [nomicon-coerce]: ../../nomicon/coercions.html
#[unstable(feature = "coerce_unsized", issue = "18598")]
#[lang = "coerce_unsized"]
pub trait CoerceUnsized<T: PointeeSized> {
    // Empty.
}

// &mut T -> &mut U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<'a, T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<&'a mut U> for &'a mut T {}
// &mut T -> &U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<'a, 'b: 'a, T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<&'a U> for &'b mut T {}
// &mut T -> *mut U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<'a, T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<*mut U> for &'a mut T {}
// &mut T -> *const U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<'a, T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<*const U> for &'a mut T {}

// &T -> &U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<'a, 'b: 'a, T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<&'a U> for &'b T {}
// &T -> *const U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<'a, T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<*const U> for &'a T {}

// *mut T -> *mut U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<*mut U> for *mut T {}
// *mut T -> *const U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<*const U> for *mut T {}

// *const T -> *const U
#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<T: PointeeSized + Unsize<U>, U: PointeeSized> CoerceUnsized<*const U> for *const T {}

/// `DispatchFromDyn` 用於 dyn 相容性[^1]檢查的實作（特別是允許任意 self 型別），
/// 以保證方法的接收器型別可被分派。
///
/// 注意：`DispatchFromDyn` 曾短暫命名為 `CoerceSized`（且有略微不同的解釋）。
///
/// 想像我們有一個型別為 `&dyn Tr` 的特徵物件 `t`，其中 `Tr` 是某個具有方法 `m`
/// 定義為 `fn m(&self);` 的特徵。當呼叫 `t.m()` 時，接收器 `t` 是寬指標，但
/// `m` 的實作預期 `&self` 為窄指標（對具體型別的參考）。編譯器必須生成從
/// 特徵物件／寬指標到具體參考／窄指標的隱式轉換。實作 `DispatchFromDyn` 表示
/// 此轉換是允許的，因此實作 `DispatchFromDyn` 的型別可安全地作為 dyn 相容方法
/// 的 self 型別使用。（在上述範例中，編譯器將要求為 `&'a U` 實作 `DispatchFromDyn`）。
///
/// `DispatchFromDyn` 不指定從寬指標到窄指標的轉換；該轉換已內建於編譯器中。
/// 為使轉換能夠運作，必須滿足以下屬性（即，只有具備這些屬性的型別才能安全地
/// 實作 `DispatchFromDyn`，這些也由編譯器檢查）：
///
/// * `Self` 和 `T` 都是參考或都是原始指標；在任何情況下，具有相同的可變性。
/// * 或者，以下所有條件都成立
///   - `Self` 和 `T` 必須具有相同的型別建構子，且只在單一型別參數形式上有所不同
///     （*被強制轉換的型別*，例如 `impl DispatchFromDyn<Rc<T>> for Rc<U>` 是允許的，
///     單一型別參數（以 `T` 或 `U` 實例化）就是被強制轉換的型別，
///     `impl DispatchFromDyn<Arc<T>> for Rc<U>` 則不允許）。
///   - `Self` 的定義必須是結構體。
///   - `Self` 的定義不得為 `#[repr(packed)]` 或 `#[repr(C)]`。
///   - 除了對齊為 1、大小為零的欄位外，`Self` 的定義必須只有一個欄位，
///     且該欄位的型別必須是被強制轉換的型別。此外，`Self` 的欄位型別必須
///     實作 `DispatchFromDyn<F>`，其中 `F` 是 `T` 的欄位型別。
///
/// 以下為特徵的實作範例：
///
/// ```
/// # #![feature(dispatch_from_dyn, unsize)]
/// # use std::{ops::DispatchFromDyn, marker::Unsize};
/// # struct Rc<T: ?Sized>(std::rc::Rc<T>);
/// impl<T: ?Sized, U: ?Sized> DispatchFromDyn<Rc<U>> for Rc<T>
/// where
///     T: Unsize<U>,
/// {}
/// ```
///
/// [^1]: 前稱*物件安全性（object safety）*。
#[unstable(feature = "dispatch_from_dyn", issue = "none")]
#[lang = "dispatch_from_dyn"]
pub trait DispatchFromDyn<T> {
    // Empty.
}

// &T -> &U
#[unstable(feature = "dispatch_from_dyn", issue = "none")]
impl<'a, T: PointeeSized + Unsize<U>, U: PointeeSized> DispatchFromDyn<&'a U> for &'a T {}
// &mut T -> &mut U
#[unstable(feature = "dispatch_from_dyn", issue = "none")]
impl<'a, T: PointeeSized + Unsize<U>, U: PointeeSized> DispatchFromDyn<&'a mut U> for &'a mut T {}
// *const T -> *const U
#[unstable(feature = "dispatch_from_dyn", issue = "none")]
impl<T: PointeeSized + Unsize<U>, U: PointeeSized> DispatchFromDyn<*const U> for *const T {}
// *mut T -> *mut U
#[unstable(feature = "dispatch_from_dyn", issue = "none")]
impl<T: PointeeSized + Unsize<U>, U: PointeeSized> DispatchFromDyn<*mut U> for *mut T {}
