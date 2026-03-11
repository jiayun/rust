use crate::cell::UnsafeCell;
use crate::marker::Unpin;
use crate::ops::{CoerceUnsized, DispatchFromDyn};
use crate::pin::Pin;
use crate::{fmt, ptr};

/// 此型別提供了一種完全脫離典型別名規則的方式；
/// 具體來說，`&mut UnsafePinned<T>` 不保證是唯一指標。
/// 這也包含了 `UnsafeCell` 的效果，即 `&UnsafePinned<T>` 可能指向正在被修改的資料。
///
/// 然而，即使你將型別定義為 `pub struct Wrapper(UnsafePinned<...>)`，擁有一個
/// 與其他任何東西別名的 `&mut Wrapper` 仍然非常危險。許多泛型操作 `&mut T`
/// 的函式假設儲存 `T` 的記憶體是唯一擁有的（例如 `mem::swap`）。換句話說，
/// 雖然 `&mut Wrapper` 有別名不是立即的未定義行為，但將這樣的可變參考暴露給
/// 你無法控制的程式碼仍然是不健全的！需要使用如透過 [`Pin`] 釘選等技術來確保健全性。
///
/// 與 [`UnsafeCell`](crate::cell::UnsafeCell) 類似，`UnsafePinned` 通常不會出現在
/// 函式庫的公開 API 中。它是需要支援別名可變參考的函式庫的內部實作細節。
///
/// 此型別以與 `UnsafeCell` 相同的方式封鎖利基（niche）。
#[lang = "unsafe_pinned"]
#[repr(transparent)]
#[unstable(feature = "unsafe_pinned", issue = "125735")]
pub struct UnsafePinned<T: ?Sized> {
    value: UnsafeCell<T>,
}

// Override the manual `!Sync` in `UnsafeCell`.
#[unstable(feature = "unsafe_pinned", issue = "125735")]
unsafe impl<T: ?Sized + Sync> Sync for UnsafePinned<T> {}

/// 當使用此型別時，幾乎可以肯定安全的 API 需要使用釘選來避免別名失效。
/// 因此，我們將此標記為 `!Unpin`。只要你的 API 在未釘選時仍然是健全的，
/// 你隨時可以透過 `impl` 區塊重新選擇加入 `Unpin`。
#[unstable(feature = "unsafe_pinned", issue = "125735")]
impl<T: ?Sized> !Unpin for UnsafePinned<T> {}

// `Send` and `Sync` are inherited from `T`. This is similar to `SyncUnsafeCell`, since
// we eventually concluded that `UnsafeCell` implicitly making things `!Sync` is sometimes
// unergonomic. A type that needs to be `!Send`/`!Sync` should really have an explicit
// opt-out itself, e.g. via an `PhantomData<*mut T>` or (one day) via `impl !Send`/`impl !Sync`.

impl<T> UnsafePinned<T> {
    /// 建構一個新的 `UnsafePinned` 實例，它將包裝指定的值。
    ///
    /// 所有透過 `&UnsafePinned<T>`、`&mut UnsafePinned<T>` 或
    /// `Pin<&mut UnsafePinned<T>>` 對內部值的存取都需要 `unsafe` 程式碼。
    #[inline(always)]
    #[must_use]
    #[unstable(feature = "unsafe_pinned", issue = "125735")]
    pub const fn new(value: T) -> Self {
        UnsafePinned { value: UnsafeCell::new(value) }
    }

    /// 解包該值，消耗此 `UnsafePinned`。
    #[inline(always)]
    #[must_use]
    #[unstable(feature = "unsafe_pinned", issue = "125735")]
    #[rustc_allow_const_fn_unstable(const_precise_live_drops)]
    pub const fn into_inner(self) -> T {
        self.value.into_inner()
    }
}

impl<T: ?Sized> UnsafePinned<T> {
    /// 取得已釘選的 `UnsafePinned` 內容的讀寫存取權。
    #[inline(always)]
    #[must_use]
    #[unstable(feature = "unsafe_pinned", issue = "125735")]
    pub const fn get_mut_pinned(self: Pin<&mut Self>) -> *mut T {
        // SAFETY: we're not using `get_unchecked_mut` to unpin anything
        unsafe { self.get_unchecked_mut() }.get_mut_unchecked()
    }

    /// 取得 `UnsafePinned` 內容的讀寫存取權。
    ///
    /// 通常應改用 `get_mut_pinned`，以明確追蹤此記憶體因存在別名而「已釘選」的事實。
    #[inline(always)]
    #[must_use]
    #[unstable(feature = "unsafe_pinned", issue = "125735")]
    pub const fn get_mut_unchecked(&mut self) -> *mut T {
        ptr::from_mut(self) as *mut T
    }

    /// 取得共享 `UnsafePinned` 內容的可變存取權。
    ///
    /// 這可以轉型為任何種類的指標。建立參考時，你必須遵守別名規則；
    /// 詳見 [`UnsafeCell`] 以了解更多討論和注意事項。
    ///
    /// [`UnsafeCell`]: crate::cell::UnsafeCell#aliasing-rules
    ///
    /// ```rust,no_run
    /// #![feature(unsafe_pinned)]
    /// use std::pin::UnsafePinned;
    ///
    /// unsafe {
    ///     let mut x = UnsafePinned::new(0);
    ///     let ptr = x.get();
    ///     x.get_mut_unchecked().write(1);
    ///     assert_eq!(ptr.read(), 1);
    /// }
    /// ```
    #[inline(always)]
    #[must_use]
    #[unstable(feature = "unsafe_pinned", issue = "125735")]
    pub const fn get(&self) -> *mut T {
        self.value.get()
    }

    /// 取得指向包裝值的不可變指標。
    ///
    /// 與 [`get`][UnsafePinned::get] 的差異在於此函式接受原始指標，這對於
    /// 避免建立臨時參考很有用。
    ///
    /// [`get`]: UnsafePinned::get
    #[inline(always)]
    #[must_use]
    #[unstable(feature = "unsafe_pinned", issue = "125735")]
    pub const fn raw_get(this: *const Self) -> *mut T {
        this as *const T as *mut T
    }

    /// 取得指向包裝值的可變指標。
    ///
    /// 與 [`get_mut_pinned`][UnsafePinned::get_mut_pinned] 和
    /// [`get_mut_unchecked`][UnsafePinned::get_mut_unchecked] 的差異在於此函式接受原始指標，
    /// 這對於避免建立臨時參考很有用。
    ///
    /// [`get_mut_pinned`]: UnsafePinned::get_mut_pinned
    /// [`get_mut_unchecked`]: UnsafePinned::get_mut_unchecked
    #[inline(always)]
    #[must_use]
    #[unstable(feature = "unsafe_pinned", issue = "125735")]
    pub const fn raw_get_mut(this: *mut Self) -> *mut T {
        this as *mut T
    }
}

#[unstable(feature = "unsafe_pinned", issue = "125735")]
impl<T: Default> Default for UnsafePinned<T> {
    /// 建立一個 `UnsafePinned`，使用 T 的 `Default` 值。
    fn default() -> Self {
        UnsafePinned::new(T::default())
    }
}

#[unstable(feature = "unsafe_pinned", issue = "125735")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<T> const From<T> for UnsafePinned<T> {
    /// 建立一個包含給定值的新 `UnsafePinned<T>`。
    fn from(value: T) -> Self {
        UnsafePinned::new(value)
    }
}

#[unstable(feature = "unsafe_pinned", issue = "125735")]
impl<T: ?Sized> fmt::Debug for UnsafePinned<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnsafePinned").finish_non_exhaustive()
    }
}

#[unstable(feature = "coerce_unsized", issue = "18598")]
// #[unstable(feature = "unsafe_pinned", issue = "125735")]
impl<T: CoerceUnsized<U>, U> CoerceUnsized<UnsafePinned<U>> for UnsafePinned<T> {}

// Allow types that wrap `UnsafePinned` to also implement `DispatchFromDyn`
// and become dyn-compatible method receivers.
// Note that currently `UnsafePinned` itself cannot be a method receiver
// because it does not implement Deref.
// In other words:
// `self: UnsafePinned<&Self>` won't work
// `self: UnsafePinned<Self>` becomes possible
// FIXME(unsafe_pinned) this logic is copied from UnsafeCell, is it still sound?
#[unstable(feature = "dispatch_from_dyn", issue = "none")]
// #[unstable(feature = "unsafe_pinned", issue = "125735")]
impl<T: DispatchFromDyn<U>, U> DispatchFromDyn<UnsafePinned<U>> for UnsafePinned<T> {}

// FIXME(unsafe_pinned): impl PinCoerceUnsized for UnsafePinned<T>?
