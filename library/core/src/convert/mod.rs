//! 型別之間轉換的特徵。
//!
//! 本模組中的特徵提供了從一種型別轉換為另一種型別的方法。
//! 每個特徵的用途各不相同：
//!
//! - 實作 [`AsRef`] 特徵用於低成本的參考到參考轉換
//! - 實作 [`AsMut`] 特徵用於低成本的可變到可變轉換
//! - 實作 [`From`] 特徵用於消耗值的值到值轉換
//! - 實作 [`Into`] 特徵用於消耗值的值到值轉換，目標型別位於當前 crate 之外
//! - [`TryFrom`] 和 [`TryInto`] 特徵的行為類似於 [`From`] 和 [`Into`]，
//!   但應在轉換可能失敗時實作。
//!
//! 本模組中的特徵通常用作泛型函式的特徵限制，以便支援多種型別的參數。
//! 請參閱各特徵的文件以了解範例。
//!
//! 身為函式庫作者，您應始終優先實作 [`From<T>`][`From`] 或
//! [`TryFrom<T>`][`TryFrom`]，而非 [`Into<U>`][`Into`] 或 [`TryInto<U>`][`TryInto`]，
//! 因為 [`From`] 和 [`TryFrom`] 提供更大的靈活性，並且透過標準函式庫中的
//! 毯式實作免費提供等效的 [`Into`] 或 [`TryInto`] 實作。當目標版本早於 Rust 1.41 時，
//! 在轉換為當前 crate 之外的型別時，可能需要直接實作 [`Into`] 或 [`TryInto`]。
//!
//! # 泛型實作
//!
//! - [`AsRef`] 和 [`AsMut`] 在內部型別為參考時會自動解參考
//!   （但一般不適用於所有[可解參考型別][core::ops::Deref]）
//! - [`From`]`<U> for T` 隱含 [`Into`]`<T> for U`
//! - [`TryFrom`]`<U> for T` 隱含 [`TryInto`]`<T> for U`
//! - [`From`] 和 [`Into`] 具有自反性，意味著所有型別都可以
//!   `into` 自身以及 `from` 自身
//!
//! 請參閱每個特徵的使用範例。

#![stable(feature = "rust1", since = "1.0.0")]

use crate::error::Error;
use crate::fmt;
use crate::hash::{Hash, Hasher};
use crate::marker::PointeeSized;

mod num;

#[unstable(feature = "convert_float_to_int", issue = "67057")]
pub use num::FloatToInt;

/// 恆等函式。
///
/// 關於此函式有兩點需要注意：
///
/// - 它並不總是等效於像 `|x| x` 這樣的閉包，因為
///   閉包可能會將 `x` 強制轉換為不同的型別。
///
/// - 它會移動傳遞給函式的輸入 `x`。
///
/// 雖然擁有一個僅回傳輸入的函式看起來很奇怪，
/// 但它有一些有趣的用途。
///
/// # Examples
///
/// 在一系列其他有趣函式中使用 `identity` 什麼都不做：
///
/// ```rust
/// use std::convert::identity;
///
/// fn manipulation(x: u32) -> u32 {
///     // Let's pretend that adding one is an interesting function.
///     x + 1
/// }
///
/// let _arr = &[identity, manipulation];
/// ```
///
/// 在條件式中使用 `identity` 作為「什麼都不做」的基本情況：
///
/// ```rust
/// use std::convert::identity;
///
/// # let condition = true;
/// #
/// # fn manipulation(x: u32) -> u32 { x + 1 }
/// #
/// let do_stuff = if condition { manipulation } else { identity };
///
/// // Do more interesting stuff...
///
/// let _results = do_stuff(42);
/// ```
///
/// 使用 `identity` 保留 `Option<T>` 迭代器中的 `Some` 變體：
///
/// ```rust
/// use std::convert::identity;
///
/// let iter = [Some(1), None, Some(3)].into_iter();
/// let filtered = iter.filter_map(identity).collect::<Vec<_>>();
/// assert_eq!(vec![1, 3], filtered);
/// ```
#[stable(feature = "convert_id", since = "1.33.0")]
#[rustc_const_stable(feature = "const_identity", since = "1.33.0")]
#[inline(always)]
#[rustc_diagnostic_item = "convert_identity"]
pub const fn identity<T>(x: T) -> T {
    x
}

/// 用於低成本的參考到參考轉換。
///
/// 此特徵類似於 [`AsMut`]，後者用於在可變參考之間進行轉換。
/// 如果需要進行高成本的轉換，最好以型別 `&T` 實作 [`From`]
/// 或撰寫自訂函式。
///
/// # 與 `Borrow` 的關係
///
/// `AsRef` 與 [`Borrow`] 具有相同的簽名，但 [`Borrow`] 在幾個方面有所不同：
///
/// - 與 `AsRef` 不同，[`Borrow`] 對任意 `T` 都有毯式實作，並且可以用於接受
///   參考或值。（另請參閱下方關於 `AsRef` 自反性的說明。）
/// - [`Borrow`] 還要求借用值的 [`Hash`]、[`Eq`] 和 [`Ord`] 與
///   擁有值的等效。因此，如果您只想借用結構體的單個欄位，
///   可以實作 `AsRef`，但不能實作 [`Borrow`]。
///
/// **注意：此特徵不得失敗**。如果轉換可能失敗，請使用
/// 回傳 [`Option<T>`] 或 [`Result<T, E>`] 的專用方法。
///
/// # 泛型實作
///
/// 如果內部型別是參考或可變參考，`AsRef` 會自動解參考
/// （例如：如果 `foo` 的型別為 `&mut Foo` 或 `&&mut Foo`，`foo.as_ref()` 的工作方式相同）。
///
/// 注意，由於歷史原因，上述情況目前並不普遍適用於所有
/// [可解參考型別][dereferenceable types]，例如 `foo.as_ref()` 的工作方式將*不*與
/// `Box::new(foo).as_ref()` 相同。相反，許多智慧型指標提供 `as_ref` 實作，
/// 它僅回傳指向[被指向值][pointed-to value]的參考（但不對該值執行低成本的
/// 參考到參考轉換）。但是，[`AsRef::as_ref`] 不應僅用於解參考目的；
/// 請改用 ['`Deref` 強制轉換'][`'Deref` coercion']：
///
/// [dereferenceable types]: core::ops::Deref
/// [pointed-to value]: core::ops::Deref::Target
/// ['`Deref` coercion']: core::ops::Deref#deref-coercion
///
/// ```
/// let x = Box::new(5i32);
/// // Avoid this:
/// // let y: &i32 = x.as_ref();
/// // Better just write:
/// let y: &i32 = &x;
/// ```
///
/// 實作 [`Deref`] 的型別應考慮如下實作 `AsRef<T>`：
///
/// [`Deref`]: core::ops::Deref
///
/// ```
/// # use core::ops::Deref;
/// # struct SomeType;
/// # impl Deref for SomeType {
/// #     type Target = [u8];
/// #     fn deref(&self) -> &[u8] {
/// #         &[]
/// #     }
/// # }
/// impl<T> AsRef<T> for SomeType
/// where
///     T: ?Sized,
///     <SomeType as Deref>::Target: AsRef<T>,
/// {
///     fn as_ref(&self) -> &T {
///         self.deref().as_ref()
///     }
/// }
/// ```
///
/// # 自反性
///
/// 理想情況下，`AsRef` 應具有自反性，即存在 `impl<T: ?Sized> AsRef<T> for T`，
/// 其中 [`as_ref`] 僅回傳其參數而不做任何更改。
/// 由於 Rust 型別系統的技術限制，目前*不*提供此類毯式實作
/// （它會與允許 `AsRef` 自動解參考的 `&T where T: AsRef<U>` 的現有毯式實作重疊，
/// 請參閱上方「泛型實作」）。
///
/// [`as_ref`]: AsRef::as_ref
///
/// 需要時，必須為特定型別 `T` 明確新增 `AsRef<T> for T` 的簡單實作。
/// 但請注意，並非 `std` 中的所有型別都包含此類實作，
/// 而且由於孤兒規則，外部程式碼無法新增這些實作。
///
/// # Examples
///
/// 透過使用特徵限制，我們可以接受不同型別的參數，只要它們可以
/// 轉換為指定的型別 `T`。
///
/// 例如：透過建立接受 `AsRef<str>` 的泛型函式，我們表示
/// 希望接受所有可以轉換為 [`&str`] 的參考作為參數。
/// 由於 [`String`] 和 [`&str`] 都實作了 `AsRef<str>`，我們可以接受兩者作為輸入參數。
///
/// [`&str`]: primitive@str
/// [`Borrow`]: crate::borrow::Borrow
/// [`Eq`]: crate::cmp::Eq
/// [`Ord`]: crate::cmp::Ord
/// [`String`]: ../../std/string/struct.String.html
///
/// ```
/// fn is_hello<T: AsRef<str>>(s: T) {
///    assert_eq!("hello", s.as_ref());
/// }
///
/// let s = "hello";
/// is_hello(s);
///
/// let s = "hello".to_string();
/// is_hello(s);
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "AsRef"]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
pub const trait AsRef<T: PointeeSized>: PointeeSized {
    /// 將此型別轉換為（通常是推斷出的）輸入型別的共享參考。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn as_ref(&self) -> &T;
}

/// 用於低成本的可變到可變參考轉換。
///
/// 此特徵類似於 [`AsRef`]，但用於在可變參考之間進行轉換。
/// 如果需要進行高成本的轉換，最好以型別 `&mut T` 實作 [`From`]
/// 或撰寫自訂函式。
///
/// **注意：此特徵不得失敗**。如果轉換可能失敗，請使用
/// 回傳 [`Option<T>`] 或 [`Result<T, E>`] 的專用方法。
///
/// # 泛型實作
///
/// 如果內部型別是可變參考，`AsMut` 會自動解參考
/// （例如：如果 `foo` 的型別為 `&mut Foo` 或 `&mut &mut Foo`，`foo.as_mut()` 的工作方式相同）。
///
/// 注意，由於歷史原因，上述情況目前並不普遍適用於所有
/// [可變解參考型別][mutably dereferenceable types]，例如 `foo.as_mut()` 的工作方式將*不*與
/// `Box::new(foo).as_mut()` 相同。相反，許多智慧型指標提供 `as_mut` 實作，
/// 它僅回傳指向[被指向值][pointed-to value]的參考（但不對該值執行低成本的
/// 參考到參考轉換）。但是，[`AsMut::as_mut`] 不應僅用於可變解參考目的；
/// 請改用 ['`Deref` 強制轉換'][`'Deref` coercion']：
///
/// [mutably dereferenceable types]: core::ops::DerefMut
/// [pointed-to value]: core::ops::Deref::Target
/// ['`Deref` coercion']: core::ops::DerefMut#mutable-deref-coercion
///
/// ```
/// let mut x = Box::new(5i32);
/// // Avoid this:
/// // let y: &mut i32 = x.as_mut();
/// // Better just write:
/// let y: &mut i32 = &mut x;
/// ```
///
/// 實作 [`DerefMut`] 的型別應考慮如下新增 `AsMut<T>` 的實作：
///
/// [`DerefMut`]: core::ops::DerefMut
///
/// ```
/// # use core::ops::{Deref, DerefMut};
/// # struct SomeType;
/// # impl Deref for SomeType {
/// #     type Target = [u8];
/// #     fn deref(&self) -> &[u8] {
/// #         &[]
/// #     }
/// # }
/// # impl DerefMut for SomeType {
/// #     fn deref_mut(&mut self) -> &mut [u8] {
/// #         &mut []
/// #     }
/// # }
/// impl<T> AsMut<T> for SomeType
/// where
///     <SomeType as Deref>::Target: AsMut<T>,
/// {
///     fn as_mut(&mut self) -> &mut T {
///         self.deref_mut().as_mut()
///     }
/// }
/// ```
///
/// # 自反性
///
/// 理想情況下，`AsMut` 應具有自反性，即存在 `impl<T: ?Sized> AsMut<T> for T`，
/// 其中 [`as_mut`] 僅回傳其參數而不做任何更改。
/// 由於 Rust 型別系統的技術限制，目前*不*提供此類毯式實作
/// （它會與允許 `AsMut` 自動解參考的 `&mut T where T: AsMut<U>` 的現有毯式實作重疊，
/// 請參閱上方「泛型實作」）。
///
/// [`as_mut`]: AsMut::as_mut
///
/// 需要時，必須為特定型別 `T` 明確新增 `AsMut<T> for T` 的簡單實作。
/// 但請注意，並非 `std` 中的所有型別都包含此類實作，
/// 而且由於孤兒規則，外部程式碼無法新增這些實作。
///
/// # Examples
///
/// 使用 `AsMut` 作為泛型函式的特徵限制，我們可以接受所有可以
/// 轉換為型別 `&mut T` 的可變參考。與只有單一[目標型別][target type]的
/// [解參考][dereference]不同，一個型別可以有多個 `AsMut` 實作。
/// 特別是，`Vec<T>` 同時實作了 `AsMut<Vec<T>>` 和 `AsMut<[T]>`。
///
/// 在下面的範例中，範例函式 `caesar` 和 `null_terminate` 提供了泛型介面，
/// 分別適用於任何可以透過低成本的可變到可變轉換轉換為位元組切片（`[u8]`）
/// 或位元組向量（`Vec<u8>`）的型別。
///
/// [dereference]: core::ops::DerefMut
/// [target type]: core::ops::Deref::Target
///
/// ```
/// struct Document {
///     info: String,
///     content: Vec<u8>,
/// }
///
/// impl<T: ?Sized> AsMut<T> for Document
/// where
///     Vec<u8>: AsMut<T>,
/// {
///     fn as_mut(&mut self) -> &mut T {
///         self.content.as_mut()
///     }
/// }
///
/// fn caesar<T: AsMut<[u8]>>(data: &mut T, key: u8) {
///     for byte in data.as_mut() {
///         *byte = byte.wrapping_add(key);
///     }
/// }
///
/// fn null_terminate<T: AsMut<Vec<u8>>>(data: &mut T) {
///     // Using a non-generic inner function, which contains most of the
///     // functionality, helps to minimize monomorphization overhead.
///     fn doit(data: &mut Vec<u8>) {
///         let len = data.len();
///         if len == 0 || data[len-1] != 0 {
///             data.push(0);
///         }
///     }
///     doit(data.as_mut());
/// }
///
/// fn main() {
///     let mut v: Vec<u8> = vec![1, 2, 3];
///     caesar(&mut v, 5);
///     assert_eq!(v, [6, 7, 8]);
///     null_terminate(&mut v);
///     assert_eq!(v, [6, 7, 8, 0]);
///     let mut doc = Document {
///         info: String::from("Example"),
///         content: vec![17, 19, 8],
///     };
///     caesar(&mut doc, 1);
///     assert_eq!(doc.content, [18, 20, 9]);
///     null_terminate(&mut doc);
///     assert_eq!(doc.content, [18, 20, 9, 0]);
/// }
/// ```
///
/// 但請注意，API 不一定需要是泛型的。在許多情況下，接受 `&mut [u8]` 或
/// `&mut Vec<u8>` 是更好的選擇（呼叫者需要傳遞正確的型別）。
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "AsMut"]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
pub const trait AsMut<T: PointeeSized>: PointeeSized {
    /// 將此型別轉換為（通常是推斷出的）輸入型別的可變參考。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn as_mut(&mut self) -> &mut T;
}

/// 消耗輸入值的值到值轉換。是 [`From`] 的反向操作。
///
/// 應避免實作 [`Into`]，而應改為實作 [`From`]。
/// 實作 [`From`] 會透過標準函式庫中的毯式實作自動提供 [`Into`] 的實作。
///
/// 在為泛型函式指定特徵限制時，優先使用 [`Into`] 而非 [`From`]，
/// 以確保只實作了 [`Into`] 的型別也可以使用。
///
/// **注意：此特徵不得失敗**。如果轉換可能失敗，請使用 [`TryInto`]。
///
/// # 泛型實作
///
/// - [`From`]`<T> for U` 隱含 `Into<U> for T`
/// - [`Into`] 具有自反性，意味著 `Into<T> for T` 已被實作
///
/// # 在舊版 Rust 中為外部型別轉換實作 [`Into`]
///
/// 在 Rust 1.41 之前，如果目標型別不是當前 crate 的一部分，
/// 則無法直接實作 [`From`]。
/// 例如，以下程式碼：
///
/// ```
/// # #![allow(non_local_definitions)]
/// struct Wrapper<T>(Vec<T>);
/// impl<T> From<Wrapper<T>> for Vec<T> {
///     fn from(w: Wrapper<T>) -> Vec<T> {
///         w.0
///     }
/// }
/// ```
/// 在舊版語言中會編譯失敗，因為 Rust 的孤兒規則過去稍微更嚴格。
/// 為了繞過這個問題，您可以直接實作 [`Into`]：
///
/// ```
/// struct Wrapper<T>(Vec<T>);
/// impl<T> Into<Vec<T>> for Wrapper<T> {
///     fn into(self) -> Vec<T> {
///         self.0
///     }
/// }
/// ```
///
/// 重要的是要理解 [`Into`] 不提供 [`From`] 的實作
/// （而 [`From`] 則提供 [`Into`] 的實作）。因此，您應始終嘗試實作 [`From`]，
/// 如果無法實作 [`From`]，再退而求其次使用 [`Into`]。
///
/// # Examples
///
/// [`String`] 實作了 [`Into`]`<`[`Vec`]`<`[`u8`]`>>`：
///
/// 為了表達我們希望泛型函式接受所有可以轉換為指定型別 `T` 的參數，
/// 我們可以使用 [`Into`]`<T>` 的特徵限制。
/// 例如：函式 `is_hello` 接受所有可以轉換為 [`Vec`]`<`[`u8`]`>` 的參數。
///
/// ```
/// fn is_hello<T: Into<Vec<u8>>>(s: T) {
///    let bytes = b"hello".to_vec();
///    assert_eq!(bytes, s.into());
/// }
///
/// let s = "hello".to_string();
/// is_hello(s);
/// ```
///
/// [`String`]: ../../std/string/struct.String.html
/// [`Vec`]: ../../std/vec/struct.Vec.html
#[rustc_diagnostic_item = "Into"]
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(search_unbox)]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
pub const trait Into<T>: Sized {
    /// 將此型別轉換為（通常是推斷出的）輸入型別。
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn into(self) -> T;
}

/// 在消耗輸入值的同時執行值到值轉換。是 [`Into`] 的倒數關係。
///
/// 應始終優先實作 `From` 而非 [`Into`]，
/// 因為實作 `From` 會透過標準函式庫中的毯式實作自動提供 [`Into`] 的實作。
///
/// 僅在目標版本早於 Rust 1.41 且轉換到當前 crate 之外的型別時才實作 [`Into`]。
/// 由於 Rust 的孤兒規則，`From` 在早期版本中無法進行這些型別的轉換。
/// 請參閱 [`Into`] 以了解更多詳情。
///
/// 在為泛型函式指定特徵限制時，優先使用 [`Into`] 而非 [`From`]，
/// 以確保只實作了 [`Into`] 的型別也可以使用。
///
/// `From` 特徵在執行錯誤處理時也非常有用。在建構可能失敗的函式時，
/// 回傳型別通常為 `Result<T, E>` 的形式。
/// `From` 透過允許函式回傳一個封裝多種錯誤型別的單一錯誤型別，
/// 簡化了錯誤處理。請參閱「範例」部分和[書籍][book]以了解更多詳情。
///
/// **注意：此特徵不得失敗**。`From` 特徵用於完美轉換。
/// 如果轉換可能失敗或不完美，請使用 [`TryFrom`]。
///
/// # 泛型實作
///
/// - `From<T> for U` 隱含 [`Into`]`<U> for T`
/// - `From` 具有自反性，意味著 `From<T> for T` 已被實作
///
/// # 何時實作 `From`
///
/// 雖然對使用 `From` 實作可以進行哪些轉換沒有技術限制，
/// 但一般期望轉換通常應限制如下：
///
/// * 轉換是*不可失敗的*：如果轉換可能失敗，請改用 [`TryFrom`]；
///   不要提供會 panic 的 `From` 實作。
///
/// * 轉換是*無損的*：從語義上講，它不應丟失或捨棄資訊。
///   例如，`i32: From<u16>` 存在，其中原始值可以使用 `u16: TryFrom<i32>` 恢復。
///   `String: From<&str>` 存在，其中您可以透過 `Deref` 獲得等效於原始值的東西。
///   但 `From` 無法用於從 `u32` 轉換為 `u16`，因為這種轉換無法以無損的方式成功。
///   （對於不被認為在語義上相關的資訊，這裡有一些彈性空間。例如，
///   `Box<[T]>: From<Vec<T>>` 存在，儘管它可能不保留容量，
///   就像兩個向量儘管容量不同但可以相等一樣。）
///
/// * 轉換是*保值的*：結果值的概念種類和含義是相同的，
///   即使 Rust 型別和技術表示可能不同。例如 `-1_i8 as u8` 是*無損的*，
///   因為透過 `as` 轉換回去可以恢復原始值，但該轉換*不*透過 `From` 提供，
///   因為 `-1` 和 `255` 在概念上是不同的值（儘管在技術上位元模式相同）。
///   但 `f32: From<i16>` *是*可用的，因為 `1_i16` 和 `1.0_f32` 在概念上
///   是相同的實數（儘管在技術上位元模式非常不同）。
///   `String: From<char>` 可用，因為它們都是*文字*，但
///   `String: From<u32>` *不*可用，因為 `1`（數字）和 `"1"`
///   （文字）差異太大。（將值轉換為文字改由
///   [`Display`](crate::fmt::Display) 特徵負責。）
///
/// * 轉換是*顯而易見的*：它是兩種型別之間唯一合理的轉換。
///   否則最好將其作為具名方法或建構子，就像 [`str::as_bytes`] 是一個方法，
///   以及整數具有 [`u32::from_ne_bytes`]、[`u32::from_le_bytes`] 和
///   [`u32::from_be_bytes`] 等方法，這些都不是 `From` 實作。
///   而將 [`Ipv6Addr`](crate::net::Ipv6Addr) 包裝到 [`IpAddr`](crate::net::IpAddr)
///   中只有一種合理的方式，因此 `IpAddr: From<Ipv6Addr>` 存在。
///
/// # Examples
///
/// [`String`] 實作了 `From<&str>`：
///
/// 從 `&str` 到 String 的明確轉換如下進行：
///
/// ```
/// let string = "hello".to_string();
/// let other_string = String::from("hello");
///
/// assert_eq!(string, other_string);
/// ```
///
/// 在執行錯誤處理時，為自己的錯誤型別實作 `From` 通常很有用。
/// 透過將底層錯誤型別轉換為封裝底層錯誤型別的自訂錯誤型別，
/// 我們可以回傳單一錯誤型別而不丟失底層原因的資訊。
/// '?' 運算子透過 `From::from` 自動將底層錯誤型別轉換為自訂錯誤型別。
///
/// ```
/// use std::fs;
/// use std::io;
/// use std::num;
///
/// enum CliError {
///     IoError(io::Error),
///     ParseError(num::ParseIntError),
/// }
///
/// impl From<io::Error> for CliError {
///     fn from(error: io::Error) -> Self {
///         CliError::IoError(error)
///     }
/// }
///
/// impl From<num::ParseIntError> for CliError {
///     fn from(error: num::ParseIntError) -> Self {
///         CliError::ParseError(error)
///     }
/// }
///
/// fn open_and_parse_file(file_name: &str) -> Result<i32, CliError> {
///     let mut contents = fs::read_to_string(&file_name)?;
///     let num: i32 = contents.trim().parse()?;
///     Ok(num)
/// }
/// ```
///
/// [`String`]: ../../std/string/struct.String.html
/// [`from`]: From::from
/// [book]: ../../book/ch09-00-error-handling.html
#[rustc_diagnostic_item = "From"]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_on_unimplemented(on(
    all(Self = "&str", T = "alloc::string::String"),
    note = "to coerce a `{T}` into a `{Self}`, use `&*` as a prefix",
))]
#[doc(search_unbox)]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
pub const trait From<T>: Sized {
    /// 從輸入型別轉換為此型別。
    #[rustc_diagnostic_item = "from_fn"]
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn from(value: T) -> Self;
}

/// 消耗 `self` 的嘗試性轉換，可能昂貴也可能不昂貴。
///
/// 函式庫作者通常不應直接實作此特徵，
/// 而應優先實作 [`TryFrom`] 特徵，後者提供更大的靈活性，
/// 並透過標準函式庫中的毯式實作免費提供等效的 `TryInto` 實作。
/// 有關詳細資訊，請參閱 [`Into`] 的文件。
///
/// 在為泛型函式指定特徵限制時，優先使用 [`TryInto`] 而非 [`TryFrom`]，
/// 以確保只實作了 [`TryInto`] 的型別也可以使用。
///
/// # 實作 `TryInto`
///
/// 這與實作 [`Into`] 面臨相同的限制和理由，詳情請參閱那裡。
#[rustc_diagnostic_item = "TryInto"]
#[stable(feature = "try_from", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
pub const trait TryInto<T>: Sized {
    /// 轉換錯誤時回傳的型別。
    #[stable(feature = "try_from", since = "1.34.0")]
    type Error;

    /// 執行轉換。
    #[stable(feature = "try_from", since = "1.34.0")]
    fn try_into(self) -> Result<T, Self::Error>;
}

/// 在某些情況下可能以受控方式失敗的簡單且安全的型別轉換。
/// 是 [`TryInto`] 的倒數關係。
///
/// 當您進行可能輕易成功但也可能需要特殊處理的型別轉換時，這很有用。
/// 例如，沒有辦法使用 [`From`] 特徵將 [`i64`] 轉換為 [`i32`]，
/// 因為 [`i64`] 可能包含 [`i32`] 無法表示的值，因此轉換會丟失資料。
/// 這可以透過截斷 [`i64`] 為 [`i32`] 或直接回傳 [`i32::MAX`] 或其他方法來處理。
/// [`From`] 特徵用於完美轉換，因此 `TryFrom` 特徵會在型別轉換可能出錯時
/// 通知程式設計師，讓他們決定如何處理。
///
/// # 泛型實作
///
/// - `TryFrom<T> for U` 隱含 [`TryInto`]`<U> for T`
/// - [`try_from`] 具有自反性，意味著 `TryFrom<T> for T` 已被實作且不能失敗——
///   對型別 `T` 的值呼叫 `T::try_from()` 的關聯 `Error` 型別是 [`Infallible`]。
///   當 [`!`] 型別穩定時，[`Infallible`] 和 [`!`] 將是等效的。
///
/// 在為泛型函式指定特徵限制時，優先使用 [`TryInto`] 而非 [`TryFrom`]，
/// 以確保只實作了 [`TryInto`] 的型別也可以使用。
///
/// `TryFrom<T>` 可以如下實作：
///
/// ```
/// struct GreaterThanZero(i32);
///
/// impl TryFrom<i32> for GreaterThanZero {
///     type Error = &'static str;
///
///     fn try_from(value: i32) -> Result<Self, Self::Error> {
///         if value <= 0 {
///             Err("GreaterThanZero only accepts values greater than zero!")
///         } else {
///             Ok(GreaterThanZero(value))
///         }
///     }
/// }
/// ```
///
/// # Examples
///
/// 如上所述，[`i32`] 實作了 `TryFrom<`[`i64`]`>`：
///
/// ```
/// let big_number = 1_000_000_000_000i64;
/// // Silently truncates `big_number`, requires detecting
/// // and handling the truncation after the fact.
/// let smaller_number = big_number as i32;
/// assert_eq!(smaller_number, -727379968);
///
/// // Returns an error because `big_number` is too big to
/// // fit in an `i32`.
/// let try_smaller_number = i32::try_from(big_number);
/// assert!(try_smaller_number.is_err());
///
/// // Returns `Ok(3)`.
/// let try_successful_smaller_number = i32::try_from(3);
/// assert!(try_successful_smaller_number.is_ok());
/// ```
///
/// [`try_from`]: TryFrom::try_from
#[rustc_diagnostic_item = "TryFrom"]
#[stable(feature = "try_from", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
pub const trait TryFrom<T>: Sized {
    /// 轉換錯誤時回傳的型別。
    #[stable(feature = "try_from", since = "1.34.0")]
    type Error;

    /// 執行轉換。
    #[stable(feature = "try_from", since = "1.34.0")]
    #[rustc_diagnostic_item = "try_from_fn"]
    fn try_from(value: T) -> Result<Self, Self::Error>;
}

////////////////////////////////////////////////////////////////////////////////
// GENERIC IMPLS
////////////////////////////////////////////////////////////////////////////////

// As lifts over &
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: PointeeSized, U: PointeeSized> const AsRef<U> for &T
where
    T: [const] AsRef<U>,
{
    #[inline]
    fn as_ref(&self) -> &U {
        <T as AsRef<U>>::as_ref(*self)
    }
}

// As lifts over &mut
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: PointeeSized, U: PointeeSized> const AsRef<U> for &mut T
where
    T: [const] AsRef<U>,
{
    #[inline]
    fn as_ref(&self) -> &U {
        <T as AsRef<U>>::as_ref(*self)
    }
}

// FIXME (#45742): replace the above impls for &/&mut with the following more general one:
// // As lifts over Deref
// impl<D: ?Sized + Deref<Target: AsRef<U>>, U: ?Sized> AsRef<U> for D {
//     fn as_ref(&self) -> &U {
//         self.deref().as_ref()
//     }
// }

// AsMut lifts over &mut
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: PointeeSized, U: PointeeSized> const AsMut<U> for &mut T
where
    T: [const] AsMut<U>,
{
    #[inline]
    fn as_mut(&mut self) -> &mut U {
        (*self).as_mut()
    }
}

// FIXME (#45742): replace the above impl for &mut with the following more general one:
// // AsMut lifts over DerefMut
// impl<D: ?Sized + Deref<Target: AsMut<U>>, U: ?Sized> AsMut<U> for D {
//     fn as_mut(&mut self) -> &mut U {
//         self.deref_mut().as_mut()
//     }
// }

// From implies Into
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T, U> const Into<U> for T
where
    U: [const] From<T>,
{
    /// 呼叫 `U::from(self)`。
    ///
    /// 也就是說，此轉換是 <code>[From]&lt;T&gt; for U</code> 的實作所選擇執行的任何操作。
    #[inline]
    #[track_caller]
    fn into(self) -> U {
        U::from(self)
    }
}

// From (and thus Into) is reflexive
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T> const From<T> for T {
    /// 回傳參數本身，不做任何更改。
    #[inline(always)]
    fn from(t: T) -> T {
        t
    }
}

/// **穩定性說明：** 此實作尚不存在，但我們正在
/// 「預留空間」以便在未來新增它。詳情請參閱
/// [rust-lang/rust#64715][#64715]。
///
/// [#64715]: https://github.com/rust-lang/rust/issues/64715
#[stable(feature = "convert_infallible", since = "1.34.0")]
#[rustc_reservation_impl = "permitting this impl would forbid us from adding \
                            `impl<T> From<!> for T` later; see rust-lang/rust#64715 for details"]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T> const From<!> for T {
    fn from(t: !) -> T {
        t
    }
}

// TryFrom implies TryInto
#[stable(feature = "try_from", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T, U> const TryInto<U> for T
where
    U: [const] TryFrom<T>,
{
    type Error = U::Error;

    #[inline]
    fn try_into(self) -> Result<U, U::Error> {
        U::try_from(self)
    }
}

// Infallible conversions are semantically equivalent to fallible conversions
// with an uninhabited error type.
#[stable(feature = "try_from", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T, U> const TryFrom<U> for T
where
    U: [const] Into<T>,
{
    type Error = Infallible;

    #[inline]
    fn try_from(value: U) -> Result<Self, Self::Error> {
        Ok(U::into(value))
    }
}

////////////////////////////////////////////////////////////////////////////////
// CONCRETE IMPLS
////////////////////////////////////////////////////////////////////////////////

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T> const AsRef<[T]> for [T] {
    #[inline(always)]
    fn as_ref(&self) -> &[T] {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T> const AsMut<[T]> for [T] {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut [T] {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl const AsRef<str> for str {
    #[inline(always)]
    fn as_ref(&self) -> &str {
        self
    }
}

#[stable(feature = "as_mut_str_for_str", since = "1.51.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl const AsMut<str> for str {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut str {
        self
    }
}

////////////////////////////////////////////////////////////////////////////////
// THE NO-ERROR ERROR TYPE
////////////////////////////////////////////////////////////////////////////////

/// 永遠不會發生的錯誤的錯誤型別。
///
/// 由於此列舉沒有變體，此型別的值實際上永遠不會存在。
/// 這對於使用 [`Result`] 並參數化錯誤型別的泛型 API 很有用，
/// 用於表示結果始終是 [`Ok`]。
///
/// 例如，[`TryFrom`] 特徵（回傳 [`Result`] 的轉換）
/// 對所有存在反向 [`Into`] 實作的型別都有毯式實作。
///
/// ```ignore (illustrates std code, duplicating the impl in a doctest would be an error)
/// impl<T, U> TryFrom<U> for T where U: Into<T> {
///     type Error = Infallible;
///
///     fn try_from(value: U) -> Result<Self, Infallible> {
///         Ok(U::into(value))  // Never returns `Err`
///     }
/// }
/// ```
///
/// # 未來相容性
///
/// 此列舉與[`!` 「never」型別][never]具有相同的角色，
/// 後者在此版本的 Rust 中是不穩定的。
/// 當 `!` 穩定後，我們計劃將 `Infallible` 改為其型別別名：
///
/// ```ignore (illustrates future std change)
/// pub type Infallible = !;
/// ```
///
/// ……並最終棄用 `Infallible`。
///
/// 但是，有一種情況下在 `!` 作為成熟型別穩定之前可以使用 `!` 語法：
/// 在函式回傳型別的位置。具體來說，可以為兩種不同的函式指標型別提供實作：
///
/// ```
/// trait MyTrait {}
/// impl MyTrait for fn() -> ! {}
/// impl MyTrait for fn() -> std::convert::Infallible {}
/// ```
///
/// 由於 `Infallible` 是列舉，此程式碼是有效的。
/// 但是當 `Infallible` 成為 never 型別的別名時，
/// 兩個 `impl` 將開始重疊，
/// 因此將被語言的特徵一致性規則所禁止。
#[stable(feature = "convert_infallible", since = "1.34.0")]
#[derive(Copy)]
pub enum Infallible {}

#[stable(feature = "convert_infallible", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
impl const Clone for Infallible {
    fn clone(&self) -> Infallible {
        match *self {}
    }
}

#[stable(feature = "convert_infallible", since = "1.34.0")]
impl fmt::Debug for Infallible {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

#[stable(feature = "convert_infallible", since = "1.34.0")]
impl fmt::Display for Infallible {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

#[stable(feature = "str_parse_error2", since = "1.8.0")]
impl Error for Infallible {}

#[stable(feature = "convert_infallible", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
impl const PartialEq for Infallible {
    fn eq(&self, _: &Infallible) -> bool {
        match *self {}
    }
}

#[stable(feature = "convert_infallible", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
impl const Eq for Infallible {}

#[stable(feature = "convert_infallible", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
impl const PartialOrd for Infallible {
    fn partial_cmp(&self, _other: &Self) -> Option<crate::cmp::Ordering> {
        match *self {}
    }
}

#[stable(feature = "convert_infallible", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
impl const Ord for Infallible {
    fn cmp(&self, _other: &Self) -> crate::cmp::Ordering {
        match *self {}
    }
}

#[stable(feature = "convert_infallible", since = "1.34.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl const From<!> for Infallible {
    #[inline]
    fn from(x: !) -> Self {
        x
    }
}

#[stable(feature = "convert_infallible_hash", since = "1.44.0")]
impl Hash for Infallible {
    fn hash<H: Hasher>(&self, _: &mut H) {
        match *self {}
    }
}
