use crate::clone::TrivialClone;
use crate::fmt;
use crate::marker::{PhantomData, PointeeSized, Unsize};
use crate::ops::{CoerceUnsized, DispatchFromDyn};
use crate::pin::PinCoerceUnsized;
use crate::ptr::NonNull;

/// 一個包裹非空 `*mut T` 原始指標的封裝型別，表示此封裝的持有者擁有所指的值。
/// 適合用於建立如 `Box<T>`、`Vec<T>`、`String` 和 `HashMap<K, V>` 等抽象型別。
///
/// 與 `*mut T` 不同，`Unique<T>` 的行為「如同」它是 `T` 的一個實例。
/// 若 `T` 實作了 `Send`/`Sync`，它也會實作 `Send`/`Sync`。它同時隱含了
/// `T` 實例所期望的那種強別名保證：指標所指的值不應在未經由其所有者 Unique 的
/// 唯一路徑的情況下被修改。
///
/// 若您不確定對您的用途使用 `Unique` 是否正確，
/// 請考慮使用語義較弱的 `NonNull`。
///
/// 與 `*mut T` 不同，即使指標從未被解參考，它也必須永遠是非空的。
/// 這是為了讓列舉可以使用此禁止值作為判別式 —— `Option<Unique<T>>` 與
/// `Unique<T>` 具有相同的大小。
/// 然而，若指標未被解參考，它仍可能是懸垂指標。
///
/// 與 `*mut T` 不同，`Unique<T>` 對 `T` 是協變的。對於任何符合 Unique
/// 別名要求的型別來說，這應該永遠是正確的。
#[unstable(
    feature = "ptr_internals",
    issue = "none",
    reason = "use `NonNull` instead and consider `PhantomData<T>` \
              (if you also use `#[may_dangle]`), `Send`, and/or `Sync`"
)]
#[doc(hidden)]
#[repr(transparent)]
pub struct Unique<T: PointeeSized> {
    pointer: NonNull<T>,
    // NOTE: this marker has no consequences for variance, but is necessary
    // for dropck to understand that we logically own a `T`.
    //
    // For details, see:
    // https://github.com/rust-lang/rfcs/blob/master/text/0769-sound-generic-drop.md#phantom-data
    _marker: PhantomData<T>,
}

/// 若 `T` 是 `Send`，`Unique` 指標也是 `Send`，
/// 因為它們所指的資料是未別名化的。請注意，此別名不變式
/// 不由型別系統強制執行；使用 `Unique` 的抽象層必須自行強制執行。
#[unstable(feature = "ptr_internals", issue = "none")]
unsafe impl<T: Send + PointeeSized> Send for Unique<T> {}

/// 若 `T` 是 `Sync`，`Unique` 指標也是 `Sync`，
/// 因為它們所指的資料是未別名化的。請注意，此別名不變式
/// 不由型別系統強制執行；使用 `Unique` 的抽象層必須自行強制執行。
#[unstable(feature = "ptr_internals", issue = "none")]
unsafe impl<T: Sync + PointeeSized> Sync for Unique<T> {}

#[unstable(feature = "ptr_internals", issue = "none")]
impl<T: Sized> Unique<T> {
    /// 建立一個懸垂但對齊良好的新 `Unique`。
    ///
    /// 這適合用於初始化惰性配置的型別，例如 `Vec::new` 所做的事。
    ///
    /// 請注意，回傳指標的位址可能恰好是某個有效指標的位址，
    /// 這意味著它不應被用作「尚未初始化」的哨兵值。
    /// 惰性配置的型別必須透過其他方式追蹤初始化狀態。
    #[must_use]
    #[inline]
    pub const fn dangling() -> Self {
        // FIXME(const-hack) replace with `From`
        Unique { pointer: NonNull::dangling(), _marker: PhantomData }
    }
}

#[unstable(feature = "ptr_internals", issue = "none")]
impl<T: PointeeSized> Unique<T> {
    /// 建立一個新的 `Unique`。
    ///
    /// # 安全性
    ///
    /// `ptr` 必須是非空的。
    #[inline]
    pub const unsafe fn new_unchecked(ptr: *mut T) -> Self {
        // SAFETY: the caller must guarantee that `ptr` is non-null.
        unsafe { Unique { pointer: NonNull::new_unchecked(ptr), _marker: PhantomData } }
    }

    /// 若 `ptr` 非空則建立一個新的 `Unique`。
    #[inline]
    pub const fn new(ptr: *mut T) -> Option<Self> {
        if let Some(pointer) = NonNull::new(ptr) {
            Some(Unique { pointer, _marker: PhantomData })
        } else {
            None
        }
    }

    /// 在 const 情境中從 `NonNull` 建立新的 `Unique`。
    #[inline]
    pub const fn from_non_null(pointer: NonNull<T>) -> Self {
        Unique { pointer, _marker: PhantomData }
    }

    /// 取得底層的 `*mut` 指標。
    #[must_use = "`self` will be dropped if the result is not used"]
    #[inline]
    pub const fn as_ptr(self) -> *mut T {
        self.pointer.as_ptr()
    }

    /// 取得底層的 `*mut` 指標。
    #[must_use = "`self` will be dropped if the result is not used"]
    #[inline]
    pub const fn as_non_null_ptr(self) -> NonNull<T> {
        self.pointer
    }

    /// 解參考其內容。
    ///
    /// 所產生的生命週期與 self 綁定，因此其行為「如同」它實際上是一個正在被借用的 T 實例。
    /// 若需要更長（未綁定）的生命週期，請使用 `&*my_ptr.as_ptr()`。
    #[must_use]
    #[inline]
    pub const unsafe fn as_ref(&self) -> &T {
        // SAFETY: the caller must guarantee that `self` meets all the
        // requirements for a reference.
        unsafe { self.pointer.as_ref() }
    }

    /// 可變地解參考其內容。
    ///
    /// 所產生的生命週期與 self 綁定，因此其行為「如同」它實際上是一個正在被借用的 T 實例。
    /// 若需要更長（未綁定）的生命週期，請使用 `&mut *my_ptr.as_ptr()`。
    #[must_use]
    #[inline]
    pub const unsafe fn as_mut(&mut self) -> &mut T {
        // SAFETY: the caller must guarantee that `self` meets all the
        // requirements for a mutable reference.
        unsafe { self.pointer.as_mut() }
    }

    /// 轉型為另一種型別的指標。
    #[must_use = "`self` will be dropped if the result is not used"]
    #[inline]
    pub const fn cast<U>(self) -> Unique<U> {
        // FIXME(const-hack): replace with `From`
        // SAFETY: is `NonNull`
        Unique { pointer: self.pointer.cast(), _marker: PhantomData }
    }
}

#[unstable(feature = "ptr_internals", issue = "none")]
impl<T: PointeeSized> Clone for Unique<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

#[unstable(feature = "ptr_internals", issue = "none")]
impl<T: PointeeSized> Copy for Unique<T> {}

#[doc(hidden)]
#[unstable(feature = "trivial_clone", issue = "none")]
unsafe impl<T: PointeeSized> TrivialClone for Unique<T> {}

#[unstable(feature = "ptr_internals", issue = "none")]
impl<T: PointeeSized, U: PointeeSized> CoerceUnsized<Unique<U>> for Unique<T> where T: Unsize<U> {}

#[unstable(feature = "ptr_internals", issue = "none")]
impl<T: PointeeSized, U: PointeeSized> DispatchFromDyn<Unique<U>> for Unique<T> where T: Unsize<U> {}

#[unstable(feature = "pin_coerce_unsized_trait", issue = "150112")]
unsafe impl<T: PointeeSized> PinCoerceUnsized for Unique<T> {}

#[unstable(feature = "ptr_internals", issue = "none")]
impl<T: PointeeSized> fmt::Debug for Unique<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(&self.as_ptr(), f)
    }
}

#[unstable(feature = "ptr_internals", issue = "none")]
impl<T: PointeeSized> fmt::Pointer for Unique<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(&self.as_ptr(), f)
    }
}

#[unstable(feature = "ptr_internals", issue = "none")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: PointeeSized> const From<&mut T> for Unique<T> {
    /// 將 `&mut T` 轉換為 `Unique<T>`。
    ///
    /// 此轉換不會失敗，因為參考不可能是空的。
    #[inline]
    fn from(reference: &mut T) -> Self {
        Self::from(NonNull::from(reference))
    }
}

#[unstable(feature = "ptr_internals", issue = "none")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: PointeeSized> const From<NonNull<T>> for Unique<T> {
    /// 將 `NonNull<T>` 轉換為 `Unique<T>`。
    ///
    /// 此轉換不會失敗，因為 `NonNull` 不可能是空的。
    #[inline]
    fn from(pointer: NonNull<T>) -> Self {
        Unique::from_non_null(pointer)
    }
}
