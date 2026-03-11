//! 處理借用資料的工具。

#![stable(feature = "rust1", since = "1.0.0")]

/// 用於借用資料的特徵。
///
/// 在 Rust 中，為同一型別在不同使用場景提供不同的表示方式是很常見的。
/// 例如，值的儲存位置和管理方式可以透過指標型別（如
/// [`Box<T>`] 或 [`Rc<T>`]）針對特定用途進行選擇。除了這些可用於任何型別的
/// 通用包裝器之外，某些型別還提供了可能代價高昂的可選功能。
/// [`String`] 就是此類型別的一個例子，它在基本的 [`str`] 之上
/// 新增了擴展字串的能力，這需要保留對於簡單、不可變字串而言不必要的額外資訊。
///
/// 這些型別透過對其資料型別的參考來提供對底層資料的存取。
/// 它們被稱為「借用為」該型別。
/// 例如，[`Box<T>`] 可以借用為 `T`，而 [`String`]
/// 可以借用為 `str`。
///
/// 型別透過實作 `Borrow<T>` 來表達它們可以借用為某個型別 `T`，
/// 在特徵的 [`borrow`] 方法中提供對 `T` 的參考。一個型別可以自由地
/// 借用為多種不同型別。
/// 若它希望以可變方式借用為該型別（允許修改底層資料），
/// 還可以額外實作 [`BorrowMut<T>`]。
///
/// 此外，在為額外特徵提供實作時，需要考慮它們是否應該
/// 與底層型別的行為相同（作為對底層型別的表示而言）。
/// 泛型程式碼在依賴這些額外特徵實作的相同行為時，通常使用 `Borrow<T>`。
/// 這些特徵很可能作為額外的特徵約束出現。
///
/// 特別地，`Eq`、`Ord` 和 `Hash` 對於借用值和擁有值必須是等效的：
/// `x.borrow() == y.borrow()` 的結果應與 `x == y` 相同。
///
/// 若泛型程式碼只需要對所有可以提供相關型別 `T` 參考的型別有效，
/// 使用 [`AsRef<T>`] 通常更好，因為更多型別可以安全地實作它。
///
/// [`Box<T>`]: ../../std/boxed/struct.Box.html
/// [`Mutex<T>`]: ../../std/sync/struct.Mutex.html
/// [`Rc<T>`]: ../../std/rc/struct.Rc.html
/// [`String`]: ../../std/string/struct.String.html
/// [`borrow`]: Borrow::borrow
///
/// # Examples
///
/// 作為資料集合，[`HashMap<K, V>`] 同時擁有鍵和值。若鍵的實際資料
/// 被某種管理型別包裝，仍然應該可以使用對鍵資料的參考來搜尋值。
/// 例如，若鍵是字串，它可能以 [`String`] 的形式儲存在雜湊映射中，
/// 但應該可以使用 [`&str`][`str`] 進行搜尋。因此，`insert` 需要
/// 操作 `String`，而 `get` 需要能夠使用 `&str`。
///
/// 以下是 `HashMap<K, V>` 相關部分的簡化版本：
///
/// ```
/// use std::borrow::Borrow;
/// use std::hash::Hash;
///
/// pub struct HashMap<K, V> {
///     # marker: ::std::marker::PhantomData<(K, V)>,
///     // fields omitted
/// }
///
/// impl<K, V> HashMap<K, V> {
///     pub fn insert(&self, key: K, value: V) -> Option<V>
///     where K: Hash + Eq
///     {
///         # unimplemented!()
///         // ...
///     }
///
///     pub fn get<Q>(&self, k: &Q) -> Option<&V>
///     where
///         K: Borrow<Q>,
///         Q: Hash + Eq + ?Sized
///     {
///         # unimplemented!()
///         // ...
///     }
/// }
/// ```
///
/// 整個雜湊映射對鍵型別 `K` 是泛型的。因為這些鍵儲存在雜湊映射中，
/// 此型別必須擁有鍵的資料。在插入鍵值對時，映射接收這樣的 `K`，
/// 並需要根據 `K` 找到正確的雜湊桶並檢查鍵是否已存在。
/// 因此它要求 `K: Hash + Eq`。
///
/// 然而，在映射中搜尋值時，若必須提供 `K` 的參考作為搜尋鍵，
/// 則每次都需要建立這樣一個擁有的值。對於字串鍵，這意味著
/// 在只有 `str` 可用的情況下，需要為了搜尋而建立一個 `String` 值。
///
/// 相反地，`get` 方法對底層鍵資料的型別（在上面方法簽名中稱為 `Q`）是泛型的。
/// 它透過要求 `K: Borrow<Q>` 來表明 `K` 可以借用為 `Q`。
/// 透過額外要求 `Q: Hash + Eq`，它表明 `K` 和 `Q`
/// 的 `Hash` 和 `Eq` 特徵實作產生相同的結果。
///
/// `get` 的實作特別依賴 `Hash` 的相同實作：
/// 它透過對 `Q` 值呼叫 `Hash::hash` 來確定鍵的雜湊桶，
/// 即使插入鍵時是基於從 `K` 值計算的雜湊值。
///
/// 因此，若包裝 `Q` 值的 `K` 產生的雜湊值與 `Q` 不同，
/// 雜湊映射就會出錯。例如，假設你有一個包裝字串但
/// 比較 ASCII 字母時忽略大小寫的型別：
///
/// ```
/// pub struct CaseInsensitiveString(String);
///
/// impl PartialEq for CaseInsensitiveString {
///     fn eq(&self, other: &Self) -> bool {
///         self.0.eq_ignore_ascii_case(&other.0)
///     }
/// }
///
/// impl Eq for CaseInsensitiveString { }
/// ```
///
/// 因為兩個相等的值需要產生相同的雜湊值，
/// `Hash` 的實作也需要忽略 ASCII 大小寫：
///
/// ```
/// # use std::hash::{Hash, Hasher};
/// # pub struct CaseInsensitiveString(String);
/// impl Hash for CaseInsensitiveString {
///     fn hash<H: Hasher>(&self, state: &mut H) {
///         for c in self.0.as_bytes() {
///             c.to_ascii_lowercase().hash(state)
///         }
///     }
/// }
/// ```
///
/// `CaseInsensitiveString` 可以實作 `Borrow<str>` 嗎？它確實可以
/// 透過其包含的擁有字串提供對字串切片的參考。
/// 但因為它的 `Hash` 實作不同，它的行為與 `str` 不同，
/// 因此實際上不得實作 `Borrow<str>`。
/// 若它想讓其他人存取底層的 `str`，可以透過
/// `AsRef<str>` 來實現，後者不帶任何額外要求。
///
/// [`Hash`]: crate::hash::Hash
/// [`HashMap<K, V>`]: ../../std/collections/struct.HashMap.html
/// [`String`]: ../../std/string/struct.String.html
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "Borrow"]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
pub const trait Borrow<Borrowed: ?Sized> {
    /// 從擁有的值進行不可變借用。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::borrow::Borrow;
    ///
    /// fn check<T: Borrow<str>>(s: T) {
    ///     assert_eq!("Hello", s.borrow());
    /// }
    ///
    /// let s = "Hello".to_string();
    ///
    /// check(s);
    ///
    /// let s = "Hello";
    ///
    /// check(s);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn borrow(&self) -> &Borrowed;
}

/// 用於可變借用資料的特徵。
///
/// 作為 [`Borrow<T>`] 的配套，此特徵允許型別透過提供可變參考
/// 來借用為底層型別。關於借用為另一個型別的更多資訊，
/// 請參閱 [`Borrow<T>`]。
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "BorrowMut"]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
pub const trait BorrowMut<Borrowed: ?Sized>: [const] Borrow<Borrowed> {
    /// 從擁有的值進行可變借用。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::borrow::BorrowMut;
    ///
    /// fn check<T: BorrowMut<[i32]>>(mut v: T) {
    ///     assert_eq!(&mut [1, 2, 3], v.borrow_mut());
    /// }
    ///
    /// let v = vec![1, 2, 3];
    ///
    /// check(v);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    fn borrow_mut(&mut self) -> &mut Borrowed;
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: ?Sized> const Borrow<T> for T {
    #[rustc_diagnostic_item = "noop_method_borrow"]
    fn borrow(&self) -> &T {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: ?Sized> const BorrowMut<T> for T {
    fn borrow_mut(&mut self) -> &mut T {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: ?Sized> const Borrow<T> for &T {
    fn borrow(&self) -> &T {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: ?Sized> const Borrow<T> for &mut T {
    fn borrow(&self) -> &T {
        self
    }
}

#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: ?Sized> const BorrowMut<T> for &mut T {
    fn borrow_mut(&mut self) -> &mut T {
        self
    }
}
