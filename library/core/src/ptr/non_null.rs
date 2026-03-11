use crate::clone::TrivialClone;
use crate::cmp::Ordering;
use crate::marker::{Destruct, PointeeSized, Unsize};
use crate::mem::{MaybeUninit, SizedTypeProperties};
use crate::num::NonZero;
use crate::ops::{CoerceUnsized, DispatchFromDyn};
use crate::pin::PinCoerceUnsized;
use crate::ptr::Unique;
use crate::slice::{self, SliceIndex};
use crate::ub_checks::assert_unsafe_precondition;
use crate::{fmt, hash, intrinsics, mem, ptr};

/// `*mut T` 但非零且[協變（covariant）][covariant]。
///
/// 在使用原始指標建立資料結構時，這通常是正確的選擇，但由於其額外屬性，
/// 使用起來最終更加危險。如果您不確定是否應該使用 `NonNull<T>`，就使用 `*mut T`！
///
/// 與 `*mut T` 不同，指標必須始終非 null，即使指標從未被解參考。
/// 這樣列舉（enum）就可以使用這個禁止值作為判別子（discriminant）——
/// `Option<NonNull<T>>` 與 `*mut T` 具有相同的大小。
/// 然而，如果指標沒有被解參考，它仍然可能是懸垂指標（dangling pointer）。
///
/// 與 `*mut T` 不同，`NonNull<T>` 對 `T` 是協變（covariant）的。
/// 這通常是大多數資料結構和安全抽象的正確選擇，例如 `Box`、`Rc`、`Arc`、`Vec` 和 `LinkedList`。
///
/// 在少數情況下，如果您的型別公開了一種通過 `NonNull<T>` 修改 `T` 值的方式，
/// 並且您需要防止來自協變性的不健全性（例如，如果 `T` 可能是具有較短生命週期的參考），
/// 您應該添加一個欄位使您的型別不變（invariant），例如
/// `PhantomData<Cell<T>>` 或 `PhantomData<&'a mut T>`。
///
/// 必須是不變（invariant）的型別範例：
/// ```rust
/// use std::cell::Cell;
/// use std::marker::PhantomData;
/// struct Invariant<T> {
///     ptr: std::ptr::NonNull<T>,
///     _invariant: PhantomData<Cell<T>>,
/// }
/// ```
///
/// 請注意，`NonNull<T>` 有一個 `&T` 的 `From` 實作。然而，這不會改變以下事實：
/// 通過共享參考（或從共享參考衍生的指標）進行修改是未定義行為，
/// 除非修改發生在 [`UnsafeCell<T>`][UnsafeCell_T] 內部。
/// 從共享參考建立可變參考也是如此。在沒有 `UnsafeCell<T>` 的情況下使用此 `From` 實作時，
/// 您有責任確保永遠不呼叫 `as_mut`，且 `as_ptr` 永遠不用於修改。
///
/// # 表示形式（Representation）
///
/// 多虧了[空指標最佳化][null pointer optimization]，
/// `NonNull<T>` 和 `Option<NonNull<T>>`
/// 保證具有相同的大小和對齊方式：
///
/// ```
/// use std::ptr::NonNull;
///
/// assert_eq!(size_of::<NonNull<i16>>(), size_of::<Option<NonNull<i16>>>());
/// assert_eq!(align_of::<NonNull<i16>>(), align_of::<Option<NonNull<i16>>>());
///
/// assert_eq!(size_of::<NonNull<str>>(), size_of::<Option<NonNull<str>>>());
/// assert_eq!(align_of::<NonNull<str>>(), align_of::<Option<NonNull<str>>>());
/// ```
///
/// [covariant]: https://doc.rust-lang.org/reference/subtyping.html
/// [`PhantomData`]: crate::marker::PhantomData
/// [UnsafeCell_T]: crate::cell::UnsafeCell
/// [`UnsafeCell<T>`]: crate::cell::UnsafeCell
/// [null pointer optimization]: crate::option#representation
#[stable(feature = "nonnull", since = "1.25.0")]
#[repr(transparent)]
#[rustc_layout_scalar_valid_range_start(1)]
#[rustc_nonnull_optimization_guaranteed]
#[rustc_diagnostic_item = "NonNull"]
pub struct NonNull<T: PointeeSized> {
    // Remember to use `.as_ptr()` instead of `.pointer`, as field projecting to
    // this is banned by <https://github.com/rust-lang/compiler-team/issues/807>.
    pointer: *const T,
}

/// `NonNull` 指標不是 `Send`，因為它們所參考的資料可能被別名化。
// N.B., this impl is unnecessary, but should provide better error messages.
#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> !Send for NonNull<T> {}

/// `NonNull` 指標不是 `Sync`，因為它們所參考的資料可能被別名化。
// N.B., this impl is unnecessary, but should provide better error messages.
#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> !Sync for NonNull<T> {}

impl<T: Sized> NonNull<T> {
    /// 建立具有給定位址且沒有[來源資訊（provenance）][crate::ptr#provenance]的指標。
    ///
    /// 更多詳情，請參閱原始指標上的等效方法 [`ptr::without_provenance_mut`][crate::ptr::without_provenance_mut]。
    ///
    /// 這是一個[嚴格來源資訊][crate::ptr#strict-provenance] API。
    #[stable(feature = "nonnull_provenance", since = "1.89.0")]
    #[rustc_const_stable(feature = "nonnull_provenance", since = "1.89.0")]
    #[must_use]
    #[inline]
    pub const fn without_provenance(addr: NonZero<usize>) -> Self {
        let pointer = crate::ptr::without_provenance(addr.get());
        // SAFETY: we know `addr` is non-zero.
        unsafe { NonNull { pointer } }
    }

    /// 建立一個懸垂（dangling）但對齊良好的新 `NonNull`。
    ///
    /// 這對於初始化延遲配置的型別很有用，例如 `Vec::new` 所做的。
    ///
    /// 請注意，回傳指標的位址可能是有效指標的位址，
    /// 這意味著不能將其用作「尚未初始化」的哨兵值。
    /// 延遲配置的型別必須通過其他方式追蹤初始化。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let ptr = NonNull::<u32>::dangling();
    /// // Important: don't try to access the value of `ptr` without
    /// // initializing it first! The pointer is not null but isn't valid either!
    /// ```
    #[stable(feature = "nonnull", since = "1.25.0")]
    #[rustc_const_stable(feature = "const_nonnull_dangling", since = "1.36.0")]
    #[must_use]
    #[inline]
    pub const fn dangling() -> Self {
        let align = crate::ptr::Alignment::of::<T>();
        NonNull::without_provenance(align.as_nonzero())
    }

    /// 將位址轉換回可變指標，重新取得一些先前「已公開」的[來源資訊（provenance）][crate::ptr#provenance]。
    ///
    /// 更多詳情，請參閱原始指標上的等效方法 [`ptr::with_exposed_provenance_mut`][crate::ptr::with_exposed_provenance_mut]。
    ///
    /// 這是一個[已公開來源資訊][crate::ptr#exposed-provenance] API。
    #[stable(feature = "nonnull_provenance", since = "1.89.0")]
    #[inline]
    pub fn with_exposed_provenance(addr: NonZero<usize>) -> Self {
        // SAFETY: we know `addr` is non-zero.
        unsafe {
            let ptr = crate::ptr::with_exposed_provenance_mut(addr.get());
            NonNull::new_unchecked(ptr)
        }
    }

    /// 回傳值的共享參考。與 [`as_ref`][NonNull::as_ref] 不同，這不要求值必須已初始化。
    ///
    /// 對於可變對應項，請參閱 [`as_uninit_mut`][NonNull::as_uninit_mut]。
    ///
    /// [`as_ref`]: NonNull::as_ref
    /// [`as_uninit_mut`]: NonNull::as_uninit_mut
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保
    /// 指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)。
    /// 請注意，由於建立的參考是 `MaybeUninit<T>`，
    /// 來源指標可以指向未初始化的記憶體。
    #[inline]
    #[must_use]
    #[unstable(feature = "ptr_as_uninit", issue = "75402")]
    pub const unsafe fn as_uninit_ref<'a>(self) -> &'a MaybeUninit<T> {
        // SAFETY: the caller must guarantee that `self` meets all the
        // requirements for a reference.
        unsafe { &*self.cast().as_ptr() }
    }

    /// 回傳值的唯一參考。與 [`as_mut`][NonNull::as_mut] 不同，這不要求值必須已初始化。
    ///
    /// 對於共享對應項，請參閱 [`as_uninit_ref`][NonNull::as_uninit_ref]。
    ///
    /// [`as_mut`]: NonNull::as_mut
    /// [`as_uninit_ref`]: NonNull::as_uninit_ref
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保
    /// 指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)。
    /// 請注意，由於建立的參考是 `MaybeUninit<T>`，
    /// 來源指標可以指向未初始化的記憶體。
    #[inline]
    #[must_use]
    #[unstable(feature = "ptr_as_uninit", issue = "75402")]
    pub const unsafe fn as_uninit_mut<'a>(self) -> &'a mut MaybeUninit<T> {
        // SAFETY: the caller must guarantee that `self` meets all the
        // requirements for a reference.
        unsafe { &mut *self.cast().as_ptr() }
    }

    /// 從 `T` 指標轉換為 `[T; N]` 指標。
    #[inline]
    #[unstable(feature = "ptr_cast_array", issue = "144514")]
    pub const fn cast_array<const N: usize>(self) -> NonNull<[T; N]> {
        self.cast()
    }
}

impl<T: PointeeSized> NonNull<T> {
    /// 建立新的 `NonNull`。
    ///
    /// # Safety
    ///
    /// `ptr` 必須非 null。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let mut x = 0u32;
    /// let ptr = unsafe { NonNull::new_unchecked(&mut x as *mut _) };
    /// ```
    ///
    /// 此函式的*不正確*用法：
    ///
    /// ```rust,no_run
    /// use std::ptr::NonNull;
    ///
    /// // NEVER DO THAT!!! This is undefined behavior. ⚠️
    /// let ptr = unsafe { NonNull::<u32>::new_unchecked(std::ptr::null_mut()) };
    /// ```
    #[stable(feature = "nonnull", since = "1.25.0")]
    #[rustc_const_stable(feature = "const_nonnull_new_unchecked", since = "1.25.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn new_unchecked(ptr: *mut T) -> Self {
        // SAFETY: the caller must guarantee that `ptr` is non-null.
        unsafe {
            assert_unsafe_precondition!(
                check_language_ub,
                "NonNull::new_unchecked requires that the pointer is non-null",
                (ptr: *mut () = ptr as *mut ()) => !ptr.is_null()
            );
            NonNull { pointer: ptr as _ }
        }
    }

    /// 如果 `ptr` 非 null，建立新的 `NonNull`。
    ///
    /// # 常數求值期間的恐慌
    ///
    /// 如果在常數求值期間無法確定指標是否為 null，此方法將發生恐慌。
    /// 請參閱 [`is_null`] 以獲取更多資訊。
    ///
    /// [`is_null`]: ../primitive.pointer.html#method.is_null-1
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let mut x = 0u32;
    /// let ptr = NonNull::<u32>::new(&mut x as *mut _).expect("ptr is null!");
    ///
    /// if let Some(ptr) = NonNull::<u32>::new(std::ptr::null_mut()) {
    ///     unreachable!();
    /// }
    /// ```
    #[stable(feature = "nonnull", since = "1.25.0")]
    #[rustc_const_stable(feature = "const_nonnull_new", since = "1.85.0")]
    #[inline]
    pub const fn new(ptr: *mut T) -> Option<Self> {
        if !ptr.is_null() {
            // SAFETY: The pointer is already checked and is not null
            Some(unsafe { Self::new_unchecked(ptr) })
        } else {
            None
        }
    }

    /// 將參考轉換為 `NonNull` 指標。
    #[stable(feature = "non_null_from_ref", since = "1.89.0")]
    #[rustc_const_stable(feature = "non_null_from_ref", since = "1.89.0")]
    #[inline]
    pub const fn from_ref(r: &T) -> Self {
        // SAFETY: A reference cannot be null.
        unsafe { NonNull { pointer: r as *const T } }
    }

    /// 將可變參考轉換為 `NonNull` 指標。
    #[stable(feature = "non_null_from_ref", since = "1.89.0")]
    #[rustc_const_stable(feature = "non_null_from_ref", since = "1.89.0")]
    #[inline]
    pub const fn from_mut(r: &mut T) -> Self {
        // SAFETY: A mutable reference cannot be null.
        unsafe { NonNull { pointer: r as *mut T } }
    }

    /// 執行與 [`std::ptr::from_raw_parts`][crate::ptr::from_raw_parts] 相同的功能，
    /// 不同之處在於回傳 `NonNull` 指標，而非原始 `*const` 指標。
    ///
    /// 更多詳情，請參閱 [`std::ptr::from_raw_parts`][crate::ptr::from_raw_parts] 的文件。
    ///
    /// [`std::ptr::from_raw_parts`]: crate::ptr::from_raw_parts
    #[unstable(feature = "ptr_metadata", issue = "81513")]
    #[inline]
    pub const fn from_raw_parts(
        data_pointer: NonNull<impl super::Thin>,
        metadata: <T as super::Pointee>::Metadata,
    ) -> NonNull<T> {
        // SAFETY: The result of `ptr::from::raw_parts_mut` is non-null because `data_pointer` is.
        unsafe {
            NonNull::new_unchecked(super::from_raw_parts_mut(data_pointer.as_ptr(), metadata))
        }
    }

    /// 將（可能是寬指標的）指標分解為其資料指標和後設資料元件。
    ///
    /// 之後可以使用 [`NonNull::from_raw_parts`][NonNull::from_raw_parts] 重新構建指標。
    #[unstable(feature = "ptr_metadata", issue = "81513")]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    pub const fn to_raw_parts(self) -> (NonNull<()>, <T as super::Pointee>::Metadata) {
        (self.cast(), super::metadata(self.as_ptr()))
    }

    /// 取得指標的「位址」部分。
    ///
    /// 更多詳情，請參閱原始指標上的等效方法 [`pointer::addr`][pointer::addr]。
    ///
    /// 這是一個[嚴格來源資訊][crate::ptr#strict-provenance] API。
    #[must_use]
    #[inline]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    pub fn addr(self) -> NonZero<usize> {
        // SAFETY: The pointer is guaranteed by the type to be non-null,
        // meaning that the address will be non-zero.
        unsafe { NonZero::new_unchecked(self.as_ptr().addr()) }
    }

    /// 公開指標的 ["provenance（來源資訊）"][crate::ptr#provenance] 部分，
    /// 以供將來在 [`with_exposed_provenance`][NonNull::with_exposed_provenance] 中使用，
    /// 並回傳「位址」部分。
    ///
    /// 更多詳情，請參閱原始指標上的等效方法 [`pointer::expose_provenance`][pointer::expose_provenance]。
    ///
    /// 這是一個[已公開來源資訊][crate::ptr#exposed-provenance] API。
    #[stable(feature = "nonnull_provenance", since = "1.89.0")]
    pub fn expose_provenance(self) -> NonZero<usize> {
        // SAFETY: The pointer is guaranteed by the type to be non-null,
        // meaning that the address will be non-zero.
        unsafe { NonZero::new_unchecked(self.as_ptr().expose_provenance()) }
    }

    /// 以給定的位址和 `self` 的[來源資訊（provenance）][crate::ptr#provenance]建立新指標。
    ///
    /// 更多詳情，請參閱原始指標上的等效方法 [`pointer::with_addr`][pointer::with_addr]。
    ///
    /// 這是一個[嚴格來源資訊][crate::ptr#strict-provenance] API。
    #[must_use]
    #[inline]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    pub fn with_addr(self, addr: NonZero<usize>) -> Self {
        // SAFETY: The result of `ptr::from::with_addr` is non-null because `addr` is guaranteed to be non-zero.
        unsafe { NonNull::new_unchecked(self.as_ptr().with_addr(addr.get()) as *mut _) }
    }

    /// 透過將 `self` 的位址映射到新位址來建立新指標，同時保留 `self` 的[來源資訊（provenance）][crate::ptr#provenance]。
    ///
    /// 更多詳情，請參閱原始指標上的等效方法 [`pointer::map_addr`][pointer::map_addr]。
    ///
    /// 這是一個[嚴格來源資訊][crate::ptr#strict-provenance] API。
    #[must_use]
    #[inline]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    pub fn map_addr(self, f: impl FnOnce(NonZero<usize>) -> NonZero<usize>) -> Self {
        self.with_addr(f(self.addr()))
    }

    /// 取得底層 `*mut` 指標。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let mut x = 0u32;
    /// let ptr = NonNull::new(&mut x).expect("ptr is null!");
    ///
    /// let x_value = unsafe { *ptr.as_ptr() };
    /// assert_eq!(x_value, 0);
    ///
    /// unsafe { *ptr.as_ptr() += 2; }
    /// let x_value = unsafe { *ptr.as_ptr() };
    /// assert_eq!(x_value, 2);
    /// ```
    #[stable(feature = "nonnull", since = "1.25.0")]
    #[rustc_const_stable(feature = "const_nonnull_as_ptr", since = "1.32.0")]
    #[rustc_never_returns_null_ptr]
    #[must_use]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut T {
        // This is a transmute for the same reasons as `NonZero::get`.

        // SAFETY: `NonNull` is `transparent` over a `*const T`, and `*const T`
        // and `*mut T` have the same layout, so transitively we can transmute
        // our `NonNull` to a `*mut T` directly.
        unsafe { mem::transmute::<Self, *mut T>(self) }
    }

    /// 回傳值的共享參考。如果值可能未初始化，則必須改用 [`as_uninit_ref`][NonNull::as_uninit_ref]。
    ///
    /// 對於可變對應項，請參閱 [`as_mut`][NonNull::as_mut]。
    ///
    /// [`as_uninit_ref`]: NonNull::as_uninit_ref
    /// [`as_mut`]: NonNull::as_mut
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保
    /// 指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let mut x = 0u32;
    /// let ptr = NonNull::new(&mut x as *mut _).expect("ptr is null!");
    ///
    /// let ref_x = unsafe { ptr.as_ref() };
    /// println!("{ref_x}");
    /// ```
    ///
    /// [the module documentation]: crate::ptr#safety
    #[stable(feature = "nonnull", since = "1.25.0")]
    #[rustc_const_stable(feature = "const_nonnull_as_ref", since = "1.73.0")]
    #[must_use]
    #[inline(always)]
    pub const unsafe fn as_ref<'a>(&self) -> &'a T {
        // SAFETY: the caller must guarantee that `self` meets all the
        // requirements for a reference.
        // `cast_const` avoids a mutable raw pointer deref.
        unsafe { &*self.as_ptr().cast_const() }
    }

    /// 回傳值的唯一參考。如果值可能未初始化，則必須改用 [`as_uninit_mut`][NonNull::as_uninit_mut]。
    ///
    /// 對於共享對應項，請參閱 [`as_ref`][NonNull::as_ref]。
    ///
    /// [`as_uninit_mut`]: NonNull::as_uninit_mut
    /// [`as_ref`]: NonNull::as_ref
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保
    /// 指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)。
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let mut x = 0u32;
    /// let mut ptr = NonNull::new(&mut x).expect("null pointer");
    ///
    /// let x_ref = unsafe { ptr.as_mut() };
    /// assert_eq!(*x_ref, 0);
    /// *x_ref += 2;
    /// assert_eq!(*x_ref, 2);
    /// ```
    ///
    /// [the module documentation]: crate::ptr#safety
    #[stable(feature = "nonnull", since = "1.25.0")]
    #[rustc_const_stable(feature = "const_ptr_as_ref", since = "1.83.0")]
    #[must_use]
    #[inline(always)]
    pub const unsafe fn as_mut<'a>(&mut self) -> &'a mut T {
        // SAFETY: the caller must guarantee that `self` meets all the
        // requirements for a mutable reference.
        unsafe { &mut *self.as_ptr() }
    }

    /// 轉換為另一種型別的指標。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let mut x = 0u32;
    /// let ptr = NonNull::new(&mut x as *mut _).expect("null pointer");
    ///
    /// let casted_ptr = ptr.cast::<i8>();
    /// let raw_ptr: *mut i8 = casted_ptr.as_ptr();
    /// ```
    #[stable(feature = "nonnull_cast", since = "1.27.0")]
    #[rustc_const_stable(feature = "const_nonnull_cast", since = "1.36.0")]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    pub const fn cast<U>(self) -> NonNull<U> {
        // SAFETY: `self` is a `NonNull` pointer which is necessarily non-null
        unsafe { NonNull { pointer: self.as_ptr() as *mut U } }
    }

    /// 嘗試透過檢查對齊方式將指標轉換為另一種型別。
    ///
    /// 如果指標對目標型別的對齊方式正確，則會將其轉換為目標型別。
    /// 否則，回傳 `None`。
    ///
    /// # Examples
    ///
    /// ```rust
    /// #![feature(pointer_try_cast_aligned)]
    /// use std::ptr::NonNull;
    ///
    /// let mut x = 0u64;
    ///
    /// let aligned = NonNull::from_mut(&mut x);
    /// let unaligned = unsafe { aligned.byte_add(1) };
    ///
    /// assert!(aligned.try_cast_aligned::<u32>().is_some());
    /// assert!(unaligned.try_cast_aligned::<u32>().is_none());
    /// ```
    #[unstable(feature = "pointer_try_cast_aligned", issue = "141221")]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    pub fn try_cast_aligned<U>(self) -> Option<NonNull<U>> {
        if self.is_aligned_to(align_of::<U>()) { Some(self.cast()) } else { None }
    }

    /// 將偏移量加到指標上。
    ///
    /// `count` 以 T 為單位；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # Safety
    ///
    /// 如果違反以下任何條件，結果是未定義行為（Undefined Behavior）：
    ///
    /// * 計算出的偏移量 `count * size_of::<T>()` 個位元組不得溢位 `isize`。
    ///
    /// * 如果計算出的偏移量為非零，則 `self` 必須衍生自某個[配置（allocation）][allocation]的指標，
    ///   且 `self` 和結果之間的整個記憶體範圍必須在該配置的邊界內。
    ///   特別是，此範圍不得「繞回」位址空間的邊緣。
    ///
    /// 配置永遠不能大於 `isize::MAX` 個位元組，因此如果計算出的偏移量保持在配置的邊界內，
    /// 保證滿足第一個要求。例如，這意味著 `vec.as_ptr().add(vec.len())`（對於 `vec: Vec<T>`）始終是安全的。
    ///
    /// [allocation]: crate::ptr#allocation
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let mut s = [1, 2, 3];
    /// let ptr: NonNull<u32> = NonNull::new(s.as_mut_ptr()).unwrap();
    ///
    /// unsafe {
    ///     println!("{}", ptr.offset(1).read());
    ///     println!("{}", ptr.offset(2).read());
    /// }
    /// ```
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn offset(self, count: isize) -> Self
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `offset`.
        // Additionally safety contract of `offset` guarantees that the resulting pointer is
        // pointing to an allocation, there can't be an allocation at null, thus it's safe to
        // construct `NonNull`.
        unsafe { NonNull { pointer: intrinsics::offset(self.as_ptr(), count) } }
    }

    /// 計算從指標開始的位元組偏移量。
    ///
    /// `count` 以**位元組**為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [offset][pointer::offset] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn byte_offset(self, count: isize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `offset` and `byte_offset` has
        // the same safety contract.
        // Additionally safety contract of `offset` guarantees that the resulting pointer is
        // pointing to an allocation, there can't be an allocation at null, thus it's safe to
        // construct `NonNull`.
        unsafe { NonNull { pointer: self.as_ptr().byte_offset(count) } }
    }

    /// 將偏移量加到指標上（`.offset(count as isize)` 的便利方法）。
    ///
    /// `count` 以 T 為單位；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # Safety
    ///
    /// 如果違反以下任何條件，結果是未定義行為（Undefined Behavior）：
    ///
    /// * 計算出的偏移量 `count * size_of::<T>()` 個位元組不得溢位 `isize`。
    ///
    /// * 如果計算出的偏移量為非零，則 `self` 必須衍生自某個[配置（allocation）][allocation]的指標，
    ///   且 `self` 和結果之間的整個記憶體範圍必須在該配置的邊界內。
    ///   特別是，此範圍不得「繞回」位址空間的邊緣。
    ///
    /// 配置永遠不能大於 `isize::MAX` 個位元組，因此如果計算出的偏移量保持在配置的邊界內，
    /// 保證滿足第一個要求。例如，這意味著 `vec.as_ptr().add(vec.len())`（對於 `vec: Vec<T>`）始終是安全的。
    ///
    /// [allocation]: crate::ptr#allocation
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let s: &str = "123";
    /// let ptr: NonNull<u8> = NonNull::new(s.as_ptr().cast_mut()).unwrap();
    ///
    /// unsafe {
    ///     println!("{}", ptr.add(1).read() as char);
    ///     println!("{}", ptr.add(2).read() as char);
    /// }
    /// ```
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn add(self, count: usize) -> Self
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `offset`.
        // Additionally safety contract of `offset` guarantees that the resulting pointer is
        // pointing to an allocation, there can't be an allocation at null, thus it's safe to
        // construct `NonNull`.
        unsafe { NonNull { pointer: intrinsics::offset(self.as_ptr(), count) } }
    }

    /// 計算從指標開始的位元組偏移量（`.byte_offset(count as isize)` 的便利方法）。
    ///
    /// `count` 以位元組為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [`add`][NonNull::add] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn byte_add(self, count: usize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `add` and `byte_add` has the same
        // safety contract.
        // Additionally safety contract of `add` guarantees that the resulting pointer is pointing
        // to an allocation, there can't be an allocation at null, thus it's safe to construct
        // `NonNull`.
        unsafe { NonNull { pointer: self.as_ptr().byte_add(count) } }
    }

    /// 從指標中減去偏移量（`.offset((count as isize).wrapping_neg())` 的便利方法）。
    ///
    /// `count` 以 T 為單位；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # Safety
    ///
    /// 如果違反以下任何條件，結果是未定義行為（Undefined Behavior）：
    ///
    /// * 計算出的偏移量 `count * size_of::<T>()` 個位元組不得溢位 `isize`。
    ///
    /// * 如果計算出的偏移量為非零，則 `self` 必須衍生自某個[配置（allocation）][allocation]的指標，
    ///   且 `self` 和結果之間的整個記憶體範圍必須在該配置的邊界內。
    ///   特別是，此範圍不得「繞回」位址空間的邊緣。
    ///
    /// 配置永遠不能大於 `isize::MAX` 個位元組，因此如果計算出的偏移量保持在配置的邊界內，
    /// 保證滿足第一個要求。例如，這意味著 `vec.as_ptr().add(vec.len())`（對於 `vec: Vec<T>`）始終是安全的。
    ///
    /// [allocation]: crate::ptr#allocation
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let s: &str = "123";
    ///
    /// unsafe {
    ///     let end: NonNull<u8> = NonNull::new(s.as_ptr().cast_mut()).unwrap().add(3);
    ///     println!("{}", end.sub(1).read() as char);
    ///     println!("{}", end.sub(2).read() as char);
    /// }
    /// ```
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn sub(self, count: usize) -> Self
    where
        T: Sized,
    {
        if T::IS_ZST {
            // Pointer arithmetic does nothing when the pointee is a ZST.
            self
        } else {
            // SAFETY: the caller must uphold the safety contract for `offset`.
            // Because the pointee is *not* a ZST, that means that `count` is
            // at most `isize::MAX`, and thus the negation cannot overflow.
            unsafe { self.offset((count as isize).unchecked_neg()) }
        }
    }

    /// 計算從指標開始的位元組偏移量（`.byte_offset((count as isize).wrapping_neg())` 的便利方法）。
    ///
    /// `count` 以位元組為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [`sub`][NonNull::sub] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn byte_sub(self, count: usize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `sub` and `byte_sub` has the same
        // safety contract.
        // Additionally safety contract of `sub` guarantees that the resulting pointer is pointing
        // to an allocation, there can't be an allocation at null, thus it's safe to construct
        // `NonNull`.
        unsafe { NonNull { pointer: self.as_ptr().byte_sub(count) } }
    }

    /// 計算同一配置（allocation）內兩個指標之間的距離。回傳值以 T 為單位：
    /// 位元組距離除以 `size_of::<T>()`。
    ///
    /// 這等同於 `(self as isize - origin as isize) / (size_of::<T>() as isize)`，
    /// 只是有更多產生未定義行為（UB）的可能，以換取編譯器更好地理解您的操作。
    ///
    /// 此方法的主要動機是計算您目前以「開始」和「結束」指標表示的
    /// `T` 陣列/切片的 `len`（「結束」是陣列的「末尾之後一個位置」）。
    /// 在這種情況下，`end.offset_from(start)` 可以得到陣列的長度。
    ///
    /// 以下所有安全要求對於此使用情境均可輕鬆滿足。
    ///
    /// [`offset`]: #method.offset
    ///
    /// # Safety
    ///
    /// 如果違反以下任何條件，結果是未定義行為（Undefined Behavior）：
    ///
    /// * `self` 和 `origin` 必須
    ///
    ///   * 指向相同的位址，或
    ///   * 兩者都*衍生自*指向同一[配置（allocation）][allocation]的指標，
    ///     且兩個指標之間的記憶體範圍必須在該物件的邊界內。（請參閱下面的範例。）
    ///
    /// * 兩個指標之間的距離（以位元組計）必須是 `T` 大小的精確倍數。
    ///
    /// 因此，以數學整數計算（不「繞回」）的指標之間的絕對距離（以位元組計）
    /// 不能溢位 `isize`。這由邊界內要求和沒有配置可以大於 `isize::MAX` 位元組的事實所隱含。
    ///
    /// 指標必須衍生自同一配置的要求主要是為了 `const` 相容性：
    /// 指向*不同*已配置物件的指標之間的距離在編譯期是未知的。
    /// 然而，此要求在執行期也存在，並可能被最佳化所利用。
    /// 如果您希望計算不保證來自同一配置的指標之間的差值，
    /// 請使用 `(self as isize - origin as isize) / size_of::<T>()`。
    // FIXME: recommend `addr()` instead of `as usize` once that is stable.
    ///
    /// [`add`]: #method.add
    /// [allocation]: crate::ptr#allocation
    ///
    /// # Panics
    ///
    /// 如果 `T` 是零大小型別（"ZST"），此函式會發生恐慌。
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let a = [0; 5];
    /// let ptr1: NonNull<u32> = NonNull::from(&a[1]);
    /// let ptr2: NonNull<u32> = NonNull::from(&a[3]);
    /// unsafe {
    ///     assert_eq!(ptr2.offset_from(ptr1), 2);
    ///     assert_eq!(ptr1.offset_from(ptr2), -2);
    ///     assert_eq!(ptr1.offset(2), ptr2);
    ///     assert_eq!(ptr2.offset(-2), ptr1);
    /// }
    /// ```
    ///
    /// *不正確*的用法：
    ///
    /// ```rust,no_run
    /// use std::ptr::NonNull;
    ///
    /// let ptr1 = NonNull::new(Box::into_raw(Box::new(0u8))).unwrap();
    /// let ptr2 = NonNull::new(Box::into_raw(Box::new(1u8))).unwrap();
    /// let diff = (ptr2.addr().get() as isize).wrapping_sub(ptr1.addr().get() as isize);
    /// // Make ptr2_other an "alias" of ptr2.add(1), but derived from ptr1.
    /// let diff_plus_1 = diff.wrapping_add(1);
    /// let ptr2_other = NonNull::new(ptr1.as_ptr().wrapping_byte_offset(diff_plus_1)).unwrap();
    /// assert_eq!(ptr2.addr(), ptr2_other.addr());
    /// // Since ptr2_other and ptr2 are derived from pointers to different objects,
    /// // computing their offset is undefined behavior, even though
    /// // they point to addresses that are in-bounds of the same object!
    ///
    /// let one = unsafe { ptr2_other.offset_from(ptr2) }; // Undefined Behavior! ⚠️
    /// ```
    #[inline]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn offset_from(self, origin: NonNull<T>) -> isize
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `offset_from`.
        unsafe { self.as_ptr().offset_from(origin.as_ptr()) }
    }

    /// 計算同一配置（allocation）內兩個指標之間的距離。回傳值以**位元組**為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [`offset_from`][NonNull::offset_from] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只考慮資料指標，忽略後設資料。
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn byte_offset_from<U: ?Sized>(self, origin: NonNull<U>) -> isize {
        // SAFETY: the caller must uphold the safety contract for `byte_offset_from`.
        unsafe { self.as_ptr().byte_offset_from(origin.as_ptr()) }
    }

    // N.B. `wrapping_offset``, `wrapping_add`, etc are not implemented because they can wrap to null

    /// 計算同一配置（allocation）內兩個指標之間的距離，*已知 `self` 等於或大於 `origin`*。
    /// 回傳值以 T 為單位：位元組距離除以 `size_of::<T>()`。
    ///
    /// 這計算與 [`offset_from`](#method.offset_from) 相同的值，
    /// 但添加了偏移量保證為非負數的前置條件。此方法等同於
    /// `usize::try_from(self.offset_from(origin)).unwrap_unchecked()`，
    /// 但向最佳化器提供稍多資訊，有時可以讓某些後端進行稍好的最佳化。
    ///
    /// 可以將此方法視為恢復傳遞給 [`add`](#method.add)（或者以相反的參數順序，
    /// 傳遞給 [`sub`](#method.sub)）的 `count`。假設安全前置條件均已滿足，以下所有內容都是等效的：
    /// ```rust
    /// # unsafe fn blah(ptr: std::ptr::NonNull<u32>, origin: std::ptr::NonNull<u32>, count: usize) -> bool { unsafe {
    /// ptr.offset_from_unsigned(origin) == count
    /// # &&
    /// origin.add(count) == ptr
    /// # &&
    /// ptr.sub(count) == origin
    /// # } }
    /// ```
    ///
    /// # Safety
    ///
    /// - 兩個指標之間的距離必須為非負數（`self >= origin`）
    ///
    /// - [`offset_from`](#method.offset_from) 的*所有*安全條件同樣適用於此方法；
    ///   請參閱其完整詳情。
    ///
    /// 重要的是，儘管此方法的回傳型別能夠表示更大的偏移量，
    /// 但傳遞相差超過 `isize::MAX` *位元組*的指標仍然*不允許*。
    /// 因此，此方法的結果將始終小於或等於 `isize::MAX as usize`。
    ///
    /// # Panics
    ///
    /// 如果 `T` 是零大小型別（"ZST"），此函式會發生恐慌。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// let a = [0; 5];
    /// let ptr1: NonNull<u32> = NonNull::from(&a[1]);
    /// let ptr2: NonNull<u32> = NonNull::from(&a[3]);
    /// unsafe {
    ///     assert_eq!(ptr2.offset_from_unsigned(ptr1), 2);
    ///     assert_eq!(ptr1.add(2), ptr2);
    ///     assert_eq!(ptr2.sub(2), ptr1);
    ///     assert_eq!(ptr2.offset_from_unsigned(ptr2), 0);
    /// }
    ///
    /// // This would be incorrect, as the pointers are not correctly ordered:
    /// // ptr1.offset_from_unsigned(ptr2)
    /// ```
    #[inline]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "ptr_sub_ptr", since = "1.87.0")]
    #[rustc_const_stable(feature = "const_ptr_sub_ptr", since = "1.87.0")]
    pub const unsafe fn offset_from_unsigned(self, subtracted: NonNull<T>) -> usize
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `offset_from_unsigned`.
        unsafe { self.as_ptr().offset_from_unsigned(subtracted.as_ptr()) }
    }

    /// 計算同一配置（allocation）內兩個指標之間的距離，*已知 `self` 等於或大於 `origin`*。
    /// 回傳值以**位元組**為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [`offset_from_unsigned`][NonNull::offset_from_unsigned] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只考慮資料指標，忽略後設資料。
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "ptr_sub_ptr", since = "1.87.0")]
    #[rustc_const_stable(feature = "const_ptr_sub_ptr", since = "1.87.0")]
    pub const unsafe fn byte_offset_from_unsigned<U: ?Sized>(self, origin: NonNull<U>) -> usize {
        // SAFETY: the caller must uphold the safety contract for `byte_offset_from_unsigned`.
        unsafe { self.as_ptr().byte_offset_from_unsigned(origin.as_ptr()) }
    }

    /// 從 `self` 讀取值而不移動它。這使 `self` 中的記憶體保持不變。
    ///
    /// 請參閱 [`ptr::read`][crate::ptr::read()] 的安全注意事項和範例。
    ///
    /// [`ptr::read`]: crate::ptr::read()
    #[inline]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn read(self) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `read`.
        unsafe { ptr::read(self.as_ptr()) }
    }

    /// 對 `self` 中的值進行揮發性讀取而不移動它。
    /// 這使 `self` 中的記憶體保持不變。
    ///
    /// 揮發性操作旨在對 I/O 記憶體進行操作，且保證編譯器不會在其他揮發性操作之間消除或重新排序它們。
    ///
    /// 請參閱 [`ptr::read_volatile`][crate::ptr::read_volatile()] 的安全注意事項和範例。
    ///
    /// [`ptr::read_volatile`]: crate::ptr::read_volatile()
    #[inline]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    pub unsafe fn read_volatile(self) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `read_volatile`.
        unsafe { ptr::read_volatile(self.as_ptr()) }
    }

    /// 從 `self` 讀取值而不移動它。這使 `self` 中的記憶體保持不變。
    ///
    /// 與 `read` 不同，指標可能是未對齊的。
    ///
    /// 請參閱 [`ptr::read_unaligned`][crate::ptr::read_unaligned()] 的安全注意事項和範例。
    ///
    /// [`ptr::read_unaligned`]: crate::ptr::read_unaligned()
    #[inline]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "non_null_convenience", since = "1.80.0")]
    pub const unsafe fn read_unaligned(self) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `read_unaligned`.
        unsafe { ptr::read_unaligned(self.as_ptr()) }
    }

    /// 從 `self` 複製 `count * size_of::<T>()` 個位元組到 `dest`。來源和目的地可能重疊。
    ///
    /// 注意：此方法的參數順序與 [`ptr::copy`][crate::ptr::copy()] *相同*。
    ///
    /// 請參閱 [`ptr::copy`][crate::ptr::copy()] 的安全注意事項和範例。
    ///
    /// [`ptr::copy`]: crate::ptr::copy()
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    pub const unsafe fn copy_to(self, dest: NonNull<T>, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy`.
        unsafe { ptr::copy(self.as_ptr(), dest.as_ptr(), count) }
    }

    /// 從 `self` 複製 `count * size_of::<T>()` 個位元組到 `dest`。來源和目的地*不得*重疊。
    ///
    /// 注意：此方法的參數順序與 [`ptr::copy_nonoverlapping`][crate::ptr::copy_nonoverlapping()] *相同*。
    ///
    /// 請參閱 [`ptr::copy_nonoverlapping`][crate::ptr::copy_nonoverlapping()] 的安全注意事項和範例。
    ///
    /// [`ptr::copy_nonoverlapping`]: crate::ptr::copy_nonoverlapping()
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    pub const unsafe fn copy_to_nonoverlapping(self, dest: NonNull<T>, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy_nonoverlapping`.
        unsafe { ptr::copy_nonoverlapping(self.as_ptr(), dest.as_ptr(), count) }
    }

    /// 從 `src` 複製 `count * size_of::<T>()` 個位元組到 `self`。來源和目的地可能重疊。
    ///
    /// 注意：此方法的參數順序與 [`ptr::copy`][crate::ptr::copy()] *相反*。
    ///
    /// 請參閱 [`ptr::copy`][crate::ptr::copy()] 的安全注意事項和範例。
    ///
    /// [`ptr::copy`]: crate::ptr::copy()
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    pub const unsafe fn copy_from(self, src: NonNull<T>, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy`.
        unsafe { ptr::copy(src.as_ptr(), self.as_ptr(), count) }
    }

    /// 從 `src` 複製 `count * size_of::<T>()` 個位元組到 `self`。來源和目的地*不得*重疊。
    ///
    /// 注意：此方法的參數順序與 [`ptr::copy_nonoverlapping`][crate::ptr::copy_nonoverlapping()] *相反*。
    ///
    /// 請參閱 [`ptr::copy_nonoverlapping`][crate::ptr::copy_nonoverlapping()] 的安全注意事項和範例。
    ///
    /// [`ptr::copy_nonoverlapping`]: crate::ptr::copy_nonoverlapping()
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    pub const unsafe fn copy_from_nonoverlapping(self, src: NonNull<T>, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy_nonoverlapping`.
        unsafe { ptr::copy_nonoverlapping(src.as_ptr(), self.as_ptr(), count) }
    }

    /// 執行被指標值的解構子（destructor）（如果有的話）。
    ///
    /// 請參閱 [`ptr::drop_in_place`][crate::ptr::drop_in_place()] 的安全注意事項和範例。
    ///
    /// [`ptr::drop_in_place`]: crate::ptr::drop_in_place()
    #[inline(always)]
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_unstable(feature = "const_drop_in_place", issue = "109342")]
    pub const unsafe fn drop_in_place(self)
    where
        T: [const] Destruct,
    {
        // SAFETY: the caller must uphold the safety contract for `drop_in_place`.
        unsafe { ptr::drop_in_place(self.as_ptr()) }
    }

    /// 用給定值覆寫記憶體位置，而不讀取或丟棄舊值。
    ///
    /// 請參閱 [`ptr::write`][crate::ptr::write()] 的安全注意事項和範例。
    ///
    /// [`ptr::write`]: crate::ptr::write()
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
    pub const unsafe fn write(self, val: T)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `write`.
        unsafe { ptr::write(self.as_ptr(), val) }
    }

    /// 在指定指標上呼叫 memset，將從 `self` 開始的 `count * size_of::<T>()` 個位元組記憶體設定為 `val`。
    ///
    /// 請參閱 [`ptr::write_bytes`][crate::ptr::write_bytes()] 的安全注意事項和範例。
    ///
    /// [`ptr::write_bytes`]: crate::ptr::write_bytes()
    #[inline(always)]
    #[doc(alias = "memset")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
    pub const unsafe fn write_bytes(self, val: u8, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `write_bytes`.
        unsafe { ptr::write_bytes(self.as_ptr(), val, count) }
    }

    /// 對記憶體位置執行揮發性寫入，使用給定值而不讀取或丟棄舊值。
    ///
    /// 揮發性操作旨在對 I/O 記憶體進行操作，且保證編譯器不會在其他揮發性操作之間消除或重新排序它們。
    ///
    /// 請參閱 [`ptr::write_volatile`][crate::ptr::write_volatile()] 的安全注意事項和範例。
    ///
    /// [`ptr::write_volatile`]: crate::ptr::write_volatile()
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    pub unsafe fn write_volatile(self, val: T)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `write_volatile`.
        unsafe { ptr::write_volatile(self.as_ptr(), val) }
    }

    /// 用給定值覆寫記憶體位置，而不讀取或丟棄舊值。
    ///
    /// 與 `write` 不同，指標可能是未對齊的。
    ///
    /// 請參閱 [`ptr::write_unaligned`][crate::ptr::write_unaligned()] 的安全注意事項和範例。
    ///
    /// [`ptr::write_unaligned`]: crate::ptr::write_unaligned()
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
    pub const unsafe fn write_unaligned(self, val: T)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `write_unaligned`.
        unsafe { ptr::write_unaligned(self.as_ptr(), val) }
    }

    /// 將 `self` 處的值替換為 `src`，回傳舊值，而不丟棄任何一個。
    ///
    /// 請參閱 [`ptr::replace`][crate::ptr::replace()] 的安全注意事項和範例。
    ///
    /// [`ptr::replace`]: crate::ptr::replace()
    #[inline(always)]
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_inherent_ptr_replace", since = "1.88.0")]
    pub const unsafe fn replace(self, src: T) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `replace`.
        unsafe { ptr::replace(self.as_ptr(), src) }
    }

    /// 交換相同型別的兩個可變位置的值，而不對任何一個去初始化。
    /// 它們可能重疊，而 `mem::swap` 本身是等效的但不允許重疊。
    ///
    /// 請參閱 [`ptr::swap`][crate::ptr::swap()] 的安全注意事項和範例。
    ///
    /// [`ptr::swap`]: crate::ptr::swap()
    #[inline(always)]
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    #[rustc_const_stable(feature = "const_swap", since = "1.85.0")]
    pub const unsafe fn swap(self, with: NonNull<T>)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `swap`.
        unsafe { ptr::swap(self.as_ptr(), with.as_ptr()) }
    }

    /// 計算需要對指標應用的偏移量，使其對齊至 `align`。
    ///
    /// 如果無法對齊指標，實作回傳 `usize::MAX`。
    ///
    /// 偏移量以 `T` 元素數量（而非位元組）表示。
    ///
    /// 不保證偏移指標不會溢位或超出指標所指向的配置。
    /// 呼叫者有責任確保回傳的偏移量在對齊之外的所有方面都是正確的。
    ///
    /// 在編譯期求值期間呼叫此方法時（這是不穩定的），在執行期永遠不會發生的情況下，
    /// 實作可能回傳 `usize::MAX`。這是因為在編譯期，指標的實際對齊方式尚未確定，
    /// 因此有時無法計算出具有保證對齊的偏移量。例如，宣告為 `[u8; N]` 的緩衝區
    /// 可能在奇數或偶數位址上分配，但在編譯期這還不知道，
    /// 因此執行必須對兩種選擇都正確。因此，不可能找到保證 2 對齊的偏移量。
    /// （此行為可能會改變，與不穩定 API 的通常情況一樣。）
    ///
    /// # Panics
    ///
    /// 如果 `align` 不是 2 的冪次，函式會發生恐慌。
    ///
    /// # Examples
    ///
    /// 將相鄰的 `u8` 作為 `u16` 存取
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// # unsafe {
    /// let x = [5_u8, 6, 7, 8, 9];
    /// let ptr = NonNull::new(x.as_ptr() as *mut u8).unwrap();
    /// let offset = ptr.align_offset(align_of::<u16>());
    ///
    /// if offset < x.len() - 1 {
    ///     let u16_ptr = ptr.add(offset).cast::<u16>();
    ///     assert!(u16_ptr.read() == u16::from_ne_bytes([5, 6]) || u16_ptr.read() == u16::from_ne_bytes([6, 7]));
    /// } else {
    ///     // while the pointer can be aligned via `offset`, it would point
    ///     // outside the allocation
    /// }
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[stable(feature = "non_null_convenience", since = "1.80.0")]
    pub fn align_offset(self, align: usize) -> usize
    where
        T: Sized,
    {
        if !align.is_power_of_two() {
            panic!("align_offset: align is not a power-of-two");
        }

        {
            // SAFETY: `align` has been checked to be a power of 2 above.
            unsafe { ptr::align_offset(self.as_ptr(), align) }
        }
    }

    /// 回傳指標對 `T` 的對齊方式是否正確。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr::NonNull;
    ///
    /// // On some platforms, the alignment of i32 is less than 4.
    /// #[repr(align(4))]
    /// struct AlignedI32(i32);
    ///
    /// let data = AlignedI32(42);
    /// let ptr = NonNull::<AlignedI32>::from(&data);
    ///
    /// assert!(ptr.is_aligned());
    /// assert!(!NonNull::new(ptr.as_ptr().wrapping_byte_add(1)).unwrap().is_aligned());
    /// ```
    #[inline]
    #[must_use]
    #[stable(feature = "pointer_is_aligned", since = "1.79.0")]
    pub fn is_aligned(self) -> bool
    where
        T: Sized,
    {
        self.as_ptr().is_aligned()
    }

    /// 回傳指標是否對齊至 `align`。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只考慮資料指標，忽略後設資料。
    ///
    /// # Panics
    ///
    /// 如果 `align` 不是 2 的冪次（包括 0），函式會發生恐慌。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(pointer_is_aligned_to)]
    ///
    /// // On some platforms, the alignment of i32 is less than 4.
    /// #[repr(align(4))]
    /// struct AlignedI32(i32);
    ///
    /// let data = AlignedI32(42);
    /// let ptr = &data as *const AlignedI32;
    ///
    /// assert!(ptr.is_aligned_to(1));
    /// assert!(ptr.is_aligned_to(2));
    /// assert!(ptr.is_aligned_to(4));
    ///
    /// assert!(ptr.wrapping_byte_add(2).is_aligned_to(2));
    /// assert!(!ptr.wrapping_byte_add(2).is_aligned_to(4));
    ///
    /// assert_ne!(ptr.is_aligned_to(8), ptr.wrapping_add(1).is_aligned_to(8));
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "pointer_is_aligned_to", issue = "96284")]
    pub fn is_aligned_to(self, align: usize) -> bool {
        self.as_ptr().is_aligned_to(align)
    }
}

impl<T> NonNull<T> {
    /// 從型別轉換為其可能未初始化的版本。
    #[must_use]
    #[inline(always)]
    #[unstable(feature = "cast_maybe_uninit", issue = "145036")]
    pub const fn cast_uninit(self) -> NonNull<MaybeUninit<T>> {
        self.cast()
    }
}
impl<T> NonNull<MaybeUninit<T>> {
    /// 從可能未初始化的型別轉換為其已初始化的版本。
    ///
    /// 這始終是安全的，因為 UB 只有在指標在初始化之前被讀取時才會發生。
    #[must_use]
    #[inline(always)]
    #[unstable(feature = "cast_maybe_uninit", issue = "145036")]
    pub const fn cast_init(self) -> NonNull<T> {
        self.cast()
    }
}

impl<T> NonNull<[T]> {
    /// 從細指標和長度建立非 null 原始切片。
    ///
    /// `len` 參數是**元素**的數量，而不是位元組數。
    ///
    /// 此函式是安全的，但對回傳值解參考是不安全的。
    /// 請參閱 [`slice::from_raw_parts`][crate::slice::from_raw_parts] 的文件了解切片安全要求。
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::ptr::NonNull;
    ///
    /// // create a slice pointer when starting out with a pointer to the first element
    /// let mut x = [5, 6, 7];
    /// let nonnull_pointer = NonNull::new(x.as_mut_ptr()).unwrap();
    /// let slice = NonNull::slice_from_raw_parts(nonnull_pointer, 3);
    /// assert_eq!(unsafe { slice.as_ref()[2] }, 7);
    /// ```
    ///
    /// （請注意，此範例人為地演示了此方法的用途，
    /// 但 `let slice = NonNull::from(&x[..]);` 是撰寫此類程式碼的更好方式。）
    #[stable(feature = "nonnull_slice_from_raw_parts", since = "1.70.0")]
    #[rustc_const_stable(feature = "const_slice_from_raw_parts_mut", since = "1.83.0")]
    #[must_use]
    #[inline]
    pub const fn slice_from_raw_parts(data: NonNull<T>, len: usize) -> Self {
        // SAFETY: `data` is a `NonNull` pointer which is necessarily non-null
        unsafe { Self::new_unchecked(super::slice_from_raw_parts_mut(data.as_ptr(), len)) }
    }

    /// 回傳非 null 原始切片的長度。
    ///
    /// 回傳值是**元素**的數量，而不是位元組數。
    ///
    /// 此函式是安全的，即使當非 null 原始切片因指標沒有有效位址而無法解參考為切片時亦然。
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::ptr::NonNull;
    ///
    /// let slice: NonNull<[i8]> = NonNull::slice_from_raw_parts(NonNull::dangling(), 3);
    /// assert_eq!(slice.len(), 3);
    /// ```
    #[stable(feature = "slice_ptr_len_nonnull", since = "1.63.0")]
    #[rustc_const_stable(feature = "const_slice_ptr_len_nonnull", since = "1.63.0")]
    #[must_use]
    #[inline]
    pub const fn len(self) -> usize {
        self.as_ptr().len()
    }

    /// 若非 null 原始切片的長度為 0，則回傳 `true`。
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::ptr::NonNull;
    ///
    /// let slice: NonNull<[i8]> = NonNull::slice_from_raw_parts(NonNull::dangling(), 3);
    /// assert!(!slice.is_empty());
    /// ```
    #[stable(feature = "slice_ptr_is_empty_nonnull", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_ptr_is_empty_nonnull", since = "1.79.0")]
    #[must_use]
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// 回傳指向切片緩衝區的非 null 指標。
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(slice_ptr_get)]
    /// use std::ptr::NonNull;
    ///
    /// let slice: NonNull<[i8]> = NonNull::slice_from_raw_parts(NonNull::dangling(), 3);
    /// assert_eq!(slice.as_non_null_ptr(), NonNull::<i8>::dangling());
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "slice_ptr_get", issue = "74265")]
    pub const fn as_non_null_ptr(self) -> NonNull<T> {
        self.cast()
    }

    /// 回傳指向切片緩衝區的原始指標。
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(slice_ptr_get)]
    /// use std::ptr::NonNull;
    ///
    /// let slice: NonNull<[i8]> = NonNull::slice_from_raw_parts(NonNull::dangling(), 3);
    /// assert_eq!(slice.as_mut_ptr(), NonNull::<i8>::dangling().as_ptr());
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "slice_ptr_get", issue = "74265")]
    #[rustc_never_returns_null_ptr]
    pub const fn as_mut_ptr(self) -> *mut T {
        self.as_non_null_ptr().as_ptr()
    }

    /// 回傳對可能未初始化值切片的共享參考。與 [`as_ref`][NonNull::as_ref] 不同，
    /// 此方法不要求值必須已初始化。
    ///
    /// 關於可變版本，請參閱 [`as_uninit_slice_mut`][NonNull::as_uninit_slice_mut]。
    ///
    /// # 安全性
    ///
    /// 呼叫此方法時，您必須確保以下所有條件均為真：
    ///
    /// * 指標對 `ptr.len() * size_of::<T>()` 個位元組的讀取必須是[有效的][valid]，
    ///   且必須正確對齊。這特別意味著：
    ///
    ///     * 此切片的整個記憶體範圍必須包含在單一配置（allocation）中！
    ///       切片永遠不能跨越多個配置。
    ///
    ///     * 即使是零長度切片，指標也必須對齊。原因之一是列舉（enum）佈局優化
    ///       可能依賴參考（包含任意長度的切片）對齊且非 null 來與其他資料區分。
    ///       您可以使用 [`NonNull::dangling()`] 獲取可用作零長度切片 `data` 的指標。
    ///
    /// * 切片的總大小 `ptr.len() * size_of::<T>()` 不得超過 `isize::MAX`。
    ///   請參閱 [`pointer::offset`] 的安全性文件。
    ///
    /// * 您必須遵守 Rust 的別名規則，因為回傳的生命週期 `'a` 是任意選擇的，
    ///   不一定反映資料的實際生命週期。特別是，在此參考存在期間，
    ///   指標所指向的記憶體不得被修改（除了 `UnsafeCell` 內部）。
    ///
    /// 即使此方法的結果未被使用，上述條件也適用！
    ///
    /// 另請參閱 [`slice::from_raw_parts`]。
    ///
    /// [valid]: crate::ptr#safety
    #[inline]
    #[must_use]
    #[unstable(feature = "ptr_as_uninit", issue = "75402")]
    pub const unsafe fn as_uninit_slice<'a>(self) -> &'a [MaybeUninit<T>] {
        // SAFETY: the caller must uphold the safety contract for `as_uninit_slice`.
        unsafe { slice::from_raw_parts(self.cast().as_ptr(), self.len()) }
    }

    /// 回傳對可能未初始化值切片的唯一參考。與 [`as_mut`][NonNull::as_mut] 不同，
    /// 此方法不要求值必須已初始化。
    ///
    /// 關於共享版本，請參閱 [`as_uninit_slice`][NonNull::as_uninit_slice]。
    ///
    /// # 安全性
    ///
    /// 呼叫此方法時，您必須確保以下所有條件均為真：
    ///
    /// * 指標對 `ptr.len() * size_of::<T>()` 個位元組的讀取和寫入必須是[有效的][valid]，
    ///   且必須正確對齊。這特別意味著：
    ///
    ///     * 此切片的整個記憶體範圍必須包含在單一配置（allocation）中！
    ///       切片永遠不能跨越多個配置。
    ///
    ///     * 即使是零長度切片，指標也必須對齊。原因之一是列舉（enum）佈局優化
    ///       可能依賴參考（包含任意長度的切片）對齊且非 null 來與其他資料區分。
    ///       您可以使用 [`NonNull::dangling()`] 獲取可用作零長度切片 `data` 的指標。
    ///
    /// * 切片的總大小 `ptr.len() * size_of::<T>()` 不得超過 `isize::MAX`。
    ///   請參閱 [`pointer::offset`] 的安全性文件。
    ///
    /// * 您必須遵守 Rust 的別名規則，因為回傳的生命週期 `'a` 是任意選擇的，
    ///   不一定反映資料的實際生命週期。特別是，在此參考存在期間，
    ///   指標所指向的記憶體不得透過任何其他指標被存取（讀取或寫入）。
    ///
    /// 即使此方法的結果未被使用，上述條件也適用！
    ///
    /// 另請參閱 [`slice::from_raw_parts_mut`]。
    ///
    /// [valid]: crate::ptr#safety
    ///
    /// # Examples
    ///
    /// ```rust
    /// #![feature(allocator_api, ptr_as_uninit)]
    ///
    /// use std::alloc::{Allocator, Layout, Global};
    /// use std::mem::MaybeUninit;
    /// use std::ptr::NonNull;
    ///
    /// let memory: NonNull<[u8]> = Global.allocate(Layout::new::<[u8; 32]>())?;
    /// // This is safe as `memory` is valid for reads and writes for `memory.len()` many bytes.
    /// // Note that calling `memory.as_mut()` is not allowed here as the content may be uninitialized.
    /// # #[allow(unused_variables)]
    /// let slice: &mut [MaybeUninit<u8>] = unsafe { memory.as_uninit_slice_mut() };
    /// # // Prevent leaks for Miri.
    /// # unsafe { Global.deallocate(memory.cast(), Layout::new::<[u8; 32]>()); }
    /// # Ok::<_, std::alloc::AllocError>(())
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "ptr_as_uninit", issue = "75402")]
    pub const unsafe fn as_uninit_slice_mut<'a>(self) -> &'a mut [MaybeUninit<T>] {
        // SAFETY: the caller must uphold the safety contract for `as_uninit_slice_mut`.
        unsafe { slice::from_raw_parts_mut(self.cast().as_ptr(), self.len()) }
    }

    /// 回傳指向元素或子切片的原始指標，不進行邊界檢查。
    ///
    /// 使用超出邊界的索引呼叫此方法，或當 `self` 無法解參考時，
    /// 即使最終的指標未被使用，也是*[未定義行為（undefined behavior）][undefined behavior]*。
    ///
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(slice_ptr_get)]
    /// use std::ptr::NonNull;
    ///
    /// let x = &mut [1, 2, 4];
    /// let x = NonNull::slice_from_raw_parts(NonNull::new(x.as_mut_ptr()).unwrap(), x.len());
    ///
    /// unsafe {
    ///     assert_eq!(x.get_unchecked_mut(1).as_ptr(), x.as_non_null_ptr().as_ptr().add(1));
    /// }
    /// ```
    #[unstable(feature = "slice_ptr_get", issue = "74265")]
    #[rustc_const_unstable(feature = "const_index", issue = "143775")]
    #[inline]
    pub const unsafe fn get_unchecked_mut<I>(self, index: I) -> NonNull<I::Output>
    where
        I: [const] SliceIndex<[T]>,
    {
        // SAFETY: the caller ensures that `self` is dereferenceable and `index` in-bounds.
        // As a consequence, the resulting pointer cannot be null.
        unsafe { NonNull::new_unchecked(self.as_ptr().get_unchecked_mut(index)) }
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> Clone for NonNull<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> Copy for NonNull<T> {}

#[doc(hidden)]
#[unstable(feature = "trivial_clone", issue = "none")]
unsafe impl<T: PointeeSized> TrivialClone for NonNull<T> {}

#[unstable(feature = "coerce_unsized", issue = "18598")]
impl<T: PointeeSized, U: PointeeSized> CoerceUnsized<NonNull<U>> for NonNull<T> where T: Unsize<U> {}

#[unstable(feature = "dispatch_from_dyn", issue = "none")]
impl<T: PointeeSized, U: PointeeSized> DispatchFromDyn<NonNull<U>> for NonNull<T> where T: Unsize<U> {}

#[stable(feature = "pin", since = "1.33.0")]
unsafe impl<T: PointeeSized> PinCoerceUnsized for NonNull<T> {}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> fmt::Debug for NonNull<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(&self.as_ptr(), f)
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> fmt::Pointer for NonNull<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(&self.as_ptr(), f)
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> Eq for NonNull<T> {}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> PartialEq for NonNull<T> {
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn eq(&self, other: &Self) -> bool {
        self.as_ptr() == other.as_ptr()
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> Ord for NonNull<T> {
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_ptr().cmp(&other.as_ptr())
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> PartialOrd for NonNull<T> {
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.as_ptr().partial_cmp(&other.as_ptr())
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
impl<T: PointeeSized> hash::Hash for NonNull<T> {
    #[inline]
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.as_ptr().hash(state)
    }
}

#[unstable(feature = "ptr_internals", issue = "none")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: PointeeSized> const From<Unique<T>> for NonNull<T> {
    #[inline]
    fn from(unique: Unique<T>) -> Self {
        unique.as_non_null_ptr()
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: PointeeSized> const From<&mut T> for NonNull<T> {
    /// 將 `&mut T` 轉換為 `NonNull<T>`。
    ///
    /// 此轉換是安全且不可失敗的，因為參考不能為 null。
    #[inline]
    fn from(r: &mut T) -> Self {
        NonNull::from_mut(r)
    }
}

#[stable(feature = "nonnull", since = "1.25.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T: PointeeSized> const From<&T> for NonNull<T> {
    /// 將 `&T` 轉換為 `NonNull<T>`。
    ///
    /// 此轉換是安全且不可失敗的，因為參考不能為 null。
    #[inline]
    fn from(r: &T) -> Self {
        NonNull::from_ref(r)
    }
}
