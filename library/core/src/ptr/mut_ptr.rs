use super::*;
use crate::cmp::Ordering::{Equal, Greater, Less};
use crate::intrinsics::const_eval_select;
use crate::marker::{Destruct, PointeeSized};
use crate::mem::{self, SizedTypeProperties};
use crate::slice::{self, SliceIndex};

impl<T: PointeeSized> *mut T {
    #[doc = include_str!("docs/is_null.md")]
    ///
    /// # Examples
    ///
    /// ```
    /// let mut s = [1, 2, 3];
    /// let ptr: *mut u32 = s.as_mut_ptr();
    /// assert!(!ptr.is_null());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_ptr_is_null", since = "1.84.0")]
    #[rustc_diagnostic_item = "ptr_is_null"]
    #[inline]
    pub const fn is_null(self) -> bool {
        self.cast_const().is_null()
    }

    /// 轉換為另一種型別的指標。
    #[stable(feature = "ptr_cast", since = "1.38.0")]
    #[rustc_const_stable(feature = "const_ptr_cast", since = "1.38.0")]
    #[rustc_diagnostic_item = "ptr_cast"]
    #[inline(always)]
    pub const fn cast<U>(self) -> *mut U {
        self as _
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
    ///
    /// let mut x = 0u64;
    ///
    /// let aligned: *mut u64 = &mut x;
    /// let unaligned = unsafe { aligned.byte_add(1) };
    ///
    /// assert!(aligned.try_cast_aligned::<u32>().is_some());
    /// assert!(unaligned.try_cast_aligned::<u32>().is_none());
    /// ```
    #[unstable(feature = "pointer_try_cast_aligned", issue = "141221")]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    pub fn try_cast_aligned<U>(self) -> Option<*mut U> {
        if self.is_aligned_to(align_of::<U>()) { Some(self.cast()) } else { None }
    }

    /// 使用位址值建立另一種型別的新指標。
    ///
    /// 此操作將忽略 `meta` 運算元的位址部分，並丟棄 `self` 現有的後設資料。
    /// 對於指向固定大小型別的指標（細指標），效果與簡單轉換相同。
    /// 對於指向非固定大小型別的指標（胖指標），此操作將位址與新的後設資料（例如切片長度或 `dyn`-vtable）重新組合。
    ///
    /// 結果指標將具有 `self` 的來源資訊（provenance）。此操作語義上等同於
    /// 以 `self` 的資料指標值但使用 `meta` 的後設資料建立新指標，
    /// 胖或細取決於 `meta` 運算元。
    ///
    /// # Examples
    ///
    /// 此函式主要用於對可能是胖指標的指標進行指標運算。
    /// 指標被轉換為固定大小的被指標型別以使用偏移操作，
    /// 然後再與其原始後設資料重新組合。
    ///
    /// ```
    /// #![feature(set_ptr_value)]
    /// # use core::fmt::Debug;
    /// let mut arr: [i32; 3] = [1, 2, 3];
    /// let mut ptr = arr.as_mut_ptr() as *mut dyn Debug;
    /// let thin = ptr as *mut u8;
    /// unsafe {
    ///     ptr = thin.add(8).with_metadata_of(ptr);
    ///     # assert_eq!(*(ptr as *mut i32), 3);
    ///     println!("{:?}", &*ptr); // will print "3"
    /// }
    /// ```
    ///
    /// # *不正確*的用法
    ///
    /// 指標的來源資訊（provenance）*不會*被合併。結果只能用於參照 `self` 允許的位址。
    ///
    /// ```rust,no_run
    /// #![feature(set_ptr_value)]
    /// let mut x = 0u32;
    /// let mut y = 1u32;
    ///
    /// let x = (&mut x) as *mut u32;
    /// let y = (&mut y) as *mut u32;
    ///
    /// let offset = (x as usize - y as usize) / 4;
    /// let bad = x.wrapping_add(offset).with_metadata_of(y);
    ///
    /// // This dereference is UB. The pointer only has provenance for `x` but points to `y`.
    /// println!("{:?}", unsafe { &*bad });
    /// ```
    #[unstable(feature = "set_ptr_value", issue = "75091")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[inline]
    pub const fn with_metadata_of<U>(self, meta: *const U) -> *mut U
    where
        U: PointeeSized,
    {
        from_raw_parts_mut::<U>(self as *mut (), metadata(meta))
    }

    /// 在不改變型別的情況下改變常數性。
    ///
    /// 這比 `as` 稍微安全一些，因為如果程式碼重構後也不會靜默地改變型別。
    ///
    /// 雖然並非嚴格必要（`*mut T` 可以強制轉換為 `*const T`），但此方法是為了與
    /// `*const T` 上的 [`cast_mut`][cast_mut] 對稱而提供，且如果用來替代隱式強制轉換可能具有文件說明價值。
    ///
    /// [`cast_mut`]: pointer::cast_mut
    #[stable(feature = "ptr_const_cast", since = "1.65.0")]
    #[rustc_const_stable(feature = "ptr_const_cast", since = "1.65.0")]
    #[rustc_diagnostic_item = "ptr_cast_const"]
    #[inline(always)]
    pub const fn cast_const(self) -> *const T {
        self as _
    }

    #[doc = include_str!("./docs/addr.md")]
    ///
    /// [without_provenance]: without_provenance_mut
    #[must_use]
    #[inline(always)]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    pub fn addr(self) -> usize {
        // A pointer-to-integer transmute currently has exactly the right semantics: it returns the
        // address without exposing the provenance. Note that this is *not* a stable guarantee about
        // transmute semantics, it relies on sysroot crates having special status.
        // SAFETY: Pointer-to-integer transmutes are valid (if you are okay with losing the
        // provenance).
        unsafe { mem::transmute(self.cast::<()>()) }
    }

    /// 公開指標的 ["provenance（來源資訊）"][crate::ptr#provenance] 部分，以供將來在
    /// [`with_exposed_provenance_mut`][with_exposed_provenance_mut] 中使用，並回傳「位址」部分。
    ///
    /// 這等同於 `self as usize`，語義上會丟棄來源資訊（provenance）。
    /// 此外，這（就像 `as` 轉換一樣）有將來源資訊標記為「已公開」的隱含副作用，
    /// 因此在支援的平台上，您可以稍後呼叫
    /// [`with_exposed_provenance_mut`][with_exposed_provenance_mut] 重新構建原始指標及其來源資訊。
    ///
    /// 由於其固有的歧義性，[`with_exposed_provenance_mut`][with_exposed_provenance_mut]
    /// 可能不受幫助您保持符合 Rust 記憶體模型的工具支援。建議盡可能使用
    /// [嚴格來源資訊][crate::ptr#strict-provenance] API，例如 [`with_addr`][pointer::with_addr]，
    /// 在這種情況下應使用 [`addr`][pointer::addr] 而不是 `expose_provenance`。
    ///
    /// 在大多數平台上，這將產生與原始指標位元組相同的值，
    /// 因為所有位元組都用於描述位址。需要在指標中儲存額外資訊的平台
    /// 可能不支援此操作，因為 [`with_exposed_provenance_mut`][with_exposed_provenance_mut]
    /// 工作所需的「公開」副作用通常不可用。
    ///
    /// 這是一個[已公開來源資訊][crate::ptr#exposed-provenance] API。
    ///
    /// [`with_exposed_provenance_mut`]: with_exposed_provenance_mut
    #[inline(always)]
    #[stable(feature = "exposed_provenance", since = "1.84.0")]
    pub fn expose_provenance(self) -> usize {
        self.cast::<()>() as usize
    }

    /// 以給定的位址和 `self` 的[來源資訊（provenance）][crate::ptr#provenance]建立新指標。
    ///
    /// 這類似於 `addr as *mut T` 轉換，但會將 `self` 的*來源資訊*複製到新指標。
    /// 這避免了一元轉換固有的歧義性。
    ///
    /// 這等同於使用 [`wrapping_offset`][pointer::wrapping_offset] 將 `self` 偏移到給定位址，
    /// 因此具有所有相同的能力和限制。
    ///
    /// 這是一個[嚴格來源資訊][crate::ptr#strict-provenance] API。
    #[must_use]
    #[inline]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    pub fn with_addr(self, addr: usize) -> Self {
        // This should probably be an intrinsic to avoid doing any sort of arithmetic, but
        // meanwhile, we can implement it with `wrapping_offset`, which preserves the pointer's
        // provenance.
        let self_addr = self.addr() as isize;
        let dest_addr = addr as isize;
        let offset = dest_addr.wrapping_sub(self_addr);
        self.wrapping_byte_offset(offset)
    }

    /// 透過將 `self` 的位址映射到新位址來建立新指標，同時保留原始指標的[來源資訊（provenance）][crate::ptr#provenance]。
    ///
    /// 這是 [`with_addr`][pointer::with_addr] 的便利方法，詳情請參閱該方法。
    ///
    /// 這是一個[嚴格來源資訊][crate::ptr#strict-provenance] API。
    #[must_use]
    #[inline]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    pub fn map_addr(self, f: impl FnOnce(usize) -> usize) -> Self {
        self.with_addr(f(self.addr()))
    }

    /// 將（可能是寬指標的）指標分解為其資料指標和後設資料元件。
    ///
    /// 之後可以使用 [`from_raw_parts_mut`][from_raw_parts_mut] 重新構建指標。
    #[unstable(feature = "ptr_metadata", issue = "81513")]
    #[inline]
    pub const fn to_raw_parts(self) -> (*mut (), <T as super::Pointee>::Metadata) {
        (self.cast(), super::metadata(self))
    }

    #[doc = include_str!("./docs/as_ref.md")]
    ///
    /// ```
    /// let ptr: *mut u8 = &mut 10u8 as *mut u8;
    ///
    /// unsafe {
    ///     let val_back = &*ptr;
    ///     println!("We got back the value: {val_back}!");
    /// }
    /// ```
    ///
    /// # Examples
    ///
    /// ```
    /// let ptr: *mut u8 = &mut 10u8 as *mut u8;
    ///
    /// unsafe {
    ///     if let Some(val_back) = ptr.as_ref() {
    ///         println!("We got back the value: {val_back}!");
    ///     }
    /// }
    /// ```
    ///
    /// # See Also
    ///
    /// For the mutable counterpart see [`as_mut`].
    ///
    /// [`is_null`]: #method.is_null-1
    /// [`as_uninit_ref`]: pointer#method.as_uninit_ref-1
    /// [`as_mut`]: #method.as_mut

    #[stable(feature = "ptr_as_ref", since = "1.9.0")]
    #[rustc_const_stable(feature = "const_ptr_is_null", since = "1.84.0")]
    #[inline]
    pub const unsafe fn as_ref<'a>(self) -> Option<&'a T> {
        // SAFETY: the caller must guarantee that `self` is valid for a
        // reference if it isn't null.
        if self.is_null() { None } else { unsafe { Some(&*self) } }
    }

    /// 回傳指標後面值的共享參考。
    /// 如果指標可能為 null 或值可能未初始化，則必須改用 [`as_uninit_ref`][as_uninit_ref]。
    /// 如果指標可能為 null，但值已知已初始化，則必須改用 [`as_ref`][as_ref]。
    ///
    /// 對於可變對應項，請參閱 [`as_mut_unchecked`][as_mut_unchecked]。
    ///
    /// [`as_ref`]: #method.as_ref
    /// [`as_uninit_ref`]: #method.as_uninit_ref
    /// [`as_mut_unchecked`]: #method.as_mut_unchecked
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(ptr_as_ref_unchecked)]
    /// let ptr: *mut u8 = &mut 10u8 as *mut u8;
    ///
    /// unsafe {
    ///     println!("We got back the value: {}!", ptr.as_ref_unchecked());
    /// }
    /// ```
    // FIXME: mention it in the docs for `as_ref` and `as_uninit_ref` once stabilized.
    #[unstable(feature = "ptr_as_ref_unchecked", issue = "122034")]
    #[inline]
    #[must_use]
    pub const unsafe fn as_ref_unchecked<'a>(self) -> &'a T {
        // SAFETY: the caller must guarantee that `self` is valid for a reference
        unsafe { &*self }
    }

    #[doc = include_str!("./docs/as_uninit_ref.md")]
    ///
    /// [`is_null`]: #method.is_null-1
    /// [`as_ref`]: pointer#method.as_ref-1
    ///
    /// # See Also
    /// For the mutable counterpart see [`as_uninit_mut`].
    ///
    /// [`as_uninit_mut`]: #method.as_uninit_mut
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(ptr_as_uninit)]
    ///
    /// let ptr: *mut u8 = &mut 10u8 as *mut u8;
    ///
    /// unsafe {
    ///     if let Some(val_back) = ptr.as_uninit_ref() {
    ///         println!("We got back the value: {}!", val_back.assume_init());
    ///     }
    /// }
    /// ```
    #[inline]
    #[unstable(feature = "ptr_as_uninit", issue = "75402")]
    pub const unsafe fn as_uninit_ref<'a>(self) -> Option<&'a MaybeUninit<T>>
    where
        T: Sized,
    {
        // SAFETY: the caller must guarantee that `self` meets all the
        // requirements for a reference.
        if self.is_null() { None } else { Some(unsafe { &*(self as *const MaybeUninit<T>) }) }
    }

    #[doc = include_str!("./docs/offset.md")]
    ///
    /// # Examples
    ///
    /// ```
    /// let mut s = [1, 2, 3];
    /// let ptr: *mut u32 = s.as_mut_ptr();
    ///
    /// unsafe {
    ///     assert_eq!(2, *ptr.offset(1));
    ///     assert_eq!(3, *ptr.offset(2));
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn offset(self, count: isize) -> *mut T
    where
        T: Sized,
    {
        #[inline]
        #[rustc_allow_const_fn_unstable(const_eval_select)]
        const fn runtime_offset_nowrap(this: *const (), count: isize, size: usize) -> bool {
            // We can use const_eval_select here because this is only for UB checks.
            const_eval_select!(
                @capture { this: *const (), count: isize, size: usize } -> bool:
                if const {
                    true
                } else {
                    // `size` is the size of a Rust type, so we know that
                    // `size <= isize::MAX` and thus `as` cast here is not lossy.
                    let Some(byte_offset) = count.checked_mul(size as isize) else {
                        return false;
                    };
                    let (_, overflow) = this.addr().overflowing_add_signed(byte_offset);
                    !overflow
                }
            )
        }

        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::offset requires the address calculation to not overflow",
            (
                this: *const () = self as *const (),
                count: isize = count,
                size: usize = size_of::<T>(),
            ) => runtime_offset_nowrap(this, count, size)
        );

        // SAFETY: the caller must uphold the safety contract for `offset`.
        // The obtained pointer is valid for writes since the caller must
        // guarantee that it points to the same allocation as `self`.
        unsafe { intrinsics::offset(self, count) }
    }

    /// 將帶號的位元組偏移量加到指標上。
    ///
    /// `count` 以**位元組**為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [offset][pointer::offset] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    #[track_caller]
    pub const unsafe fn byte_offset(self, count: isize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `offset`.
        unsafe { self.cast::<u8>().offset(count).with_metadata_of(self) }
    }

    /// 使用繞回算術將帶號的偏移量加到指標上。
    ///
    /// `count` 以 T 為單位；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # Safety
    ///
    /// 此操作本身始終是安全的，但使用結果指標則不然。
    ///
    /// 結果指標「記住」了 `self` 所指向的[配置（allocation）][allocation]
    /// （這稱為「[Provenance 來源資訊](ptr/index.html#provenance)」）。
    /// 不得使用該指標讀取或寫入其他配置。
    ///
    /// 換句話說，即使假設 `T` 的大小為 `1` 且沒有溢位，
    /// `let z = x.wrapping_offset((y as isize) - (x as isize))` 也*不會*使 `z` 與 `y` 相同：
    /// `z` 仍然附屬於 `x` 所附屬的物件，除非 `x` 和 `y` 指向同一個配置，
    /// 否則對其解參考是未定義行為（Undefined Behavior）。
    ///
    /// 與 [`offset`][offset] 相比，此方法基本上延遲了留在同一配置內的要求：
    /// [`offset`][offset] 在跨越物件邊界時是立即的未定義行為；
    /// `wrapping_offset` 會產生指標，但如果指標在其附屬物件的邊界之外被解參考，
    /// 仍然會導致未定義行為。[`offset`][offset] 可以更好地最佳化，因此在效能敏感的程式碼中更受推薦。
    ///
    /// 延遲檢查只考慮被解參考的指標值，而不考慮計算最終結果過程中使用的中間值。
    /// 例如，`x.wrapping_offset(o).wrapping_offset(o.wrapping_neg())` 總是與 `x` 相同。
    /// 換句話說，離開配置然後再次進入是被允許的。
    ///
    /// [`offset`]: #method.offset
    /// [allocation]: crate::ptr#allocation
    ///
    /// # Examples
    ///
    /// ```
    /// // Iterate using a raw pointer in increments of two elements
    /// let mut data = [1u8, 2, 3, 4, 5];
    /// let mut ptr: *mut u8 = data.as_mut_ptr();
    /// let step = 2;
    /// let end_rounded_up = ptr.wrapping_offset(6);
    ///
    /// while ptr != end_rounded_up {
    ///     unsafe {
    ///         *ptr = 0;
    ///     }
    ///     ptr = ptr.wrapping_offset(step);
    /// }
    /// assert_eq!(&data, &[0, 2, 0, 4, 0]);
    /// ```
    #[stable(feature = "ptr_wrapping_offset", since = "1.16.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    pub const fn wrapping_offset(self, count: isize) -> *mut T
    where
        T: Sized,
    {
        // SAFETY: the `arith_offset` intrinsic has no prerequisites to be called.
        unsafe { intrinsics::arith_offset(self, count) as *mut T }
    }

    /// 使用繞回算術將帶號的位元組偏移量加到指標上。
    ///
    /// `count` 以**位元組**為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [wrapping_offset][pointer::wrapping_offset] 的便利方法。
    /// 請參閱該方法的文件。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    pub const fn wrapping_byte_offset(self, count: isize) -> Self {
        self.cast::<u8>().wrapping_offset(count).with_metadata_of(self)
    }

    /// 根據遮罩屏蔽指標的位元。
    ///
    /// 這是 `ptr.map_addr(|a| a & mask)` 的便利方法。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    ///
    /// ## Examples
    ///
    /// ```
    /// #![feature(ptr_mask)]
    /// let mut v = 17_u32;
    /// let ptr: *mut u32 = &mut v;
    ///
    /// // `u32` is 4 bytes aligned,
    /// // which means that lower 2 bits are always 0.
    /// let tag_mask = 0b11;
    /// let ptr_mask = !tag_mask;
    ///
    /// // We can store something in these lower bits
    /// let tagged_ptr = ptr.map_addr(|a| a | 0b10);
    ///
    /// // Get the "tag" back
    /// let tag = tagged_ptr.addr() & tag_mask;
    /// assert_eq!(tag, 0b10);
    ///
    /// // Note that `tagged_ptr` is unaligned, it's UB to read from/write to it.
    /// // To get original pointer `mask` can be used:
    /// let masked_ptr = tagged_ptr.mask(ptr_mask);
    /// assert_eq!(unsafe { *masked_ptr }, 17);
    ///
    /// unsafe { *masked_ptr = 0 };
    /// assert_eq!(v, 0);
    /// ```
    #[unstable(feature = "ptr_mask", issue = "98290")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[inline(always)]
    pub fn mask(self, mask: usize) -> *mut T {
        intrinsics::ptr_mask(self.cast::<()>(), mask).cast_mut().with_metadata_of(self)
    }

    /// 如果指標為 null 則回傳 `None`，否則回傳包裝在 `Some` 中的值的唯一參考。
    /// 如果值可能未初始化，則必須改用 [`as_uninit_mut`][as_uninit_mut]。
    ///
    /// 對於共享對應項，請參閱 [`as_ref`][as_ref]。
    ///
    /// [`as_uninit_mut`]: #method.as_uninit_mut
    /// [`as_ref`]: pointer#method.as_ref-1
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保*指標為 null*或*指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)*之一成立。
    ///
    /// # 常數求值期間的恐慌
    ///
    /// 如果在常數求值期間無法確定指標是否為 null，此方法將發生恐慌。
    /// 請參閱 [`is_null`][is_null] 以獲取更多資訊。
    ///
    /// [`is_null`]: #method.is_null-1
    ///
    /// # Examples
    ///
    /// ```
    /// let mut s = [1, 2, 3];
    /// let ptr: *mut u32 = s.as_mut_ptr();
    /// let first_value = unsafe { ptr.as_mut().unwrap() };
    /// *first_value = 4;
    /// # assert_eq!(s, [4, 2, 3]);
    /// println!("{s:?}"); // It'll print: "[4, 2, 3]".
    /// ```
    ///
    /// # 未檢查 null 的版本
    ///
    /// 如果您確定指標永遠不為 null，並且正在尋找某種回傳 `&mut T` 而非 `Option<&mut T>` 的
    /// `as_mut_unchecked`，請注意您可以直接對指標解參考。
    ///
    /// ```
    /// let mut s = [1, 2, 3];
    /// let ptr: *mut u32 = s.as_mut_ptr();
    /// let first_value = unsafe { &mut *ptr };
    /// *first_value = 4;
    /// # assert_eq!(s, [4, 2, 3]);
    /// println!("{s:?}"); // It'll print: "[4, 2, 3]".
    /// ```
    #[stable(feature = "ptr_as_ref", since = "1.9.0")]
    #[rustc_const_stable(feature = "const_ptr_is_null", since = "1.84.0")]
    #[inline]
    pub const unsafe fn as_mut<'a>(self) -> Option<&'a mut T> {
        // SAFETY: the caller must guarantee that `self` is be valid for
        // a mutable reference if it isn't null.
        if self.is_null() { None } else { unsafe { Some(&mut *self) } }
    }

    /// 回傳指標後面值的唯一參考。
    /// 如果指標可能為 null 或值可能未初始化，則必須改用 [`as_uninit_mut`][as_uninit_mut]。
    /// 如果指標可能為 null，但值已知已初始化，則必須改用 [`as_mut`][as_mut]。
    ///
    /// 對於共享對應項，請參閱 [`as_ref_unchecked`][as_ref_unchecked]。
    ///
    /// [`as_mut`]: #method.as_mut
    /// [`as_uninit_mut`]: #method.as_uninit_mut
    /// [`as_ref_unchecked`]: #method.as_mut_unchecked
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(ptr_as_ref_unchecked)]
    /// let mut s = [1, 2, 3];
    /// let ptr: *mut u32 = s.as_mut_ptr();
    /// let first_value = unsafe { ptr.as_mut_unchecked() };
    /// *first_value = 4;
    /// # assert_eq!(s, [4, 2, 3]);
    /// println!("{s:?}"); // It'll print: "[4, 2, 3]".
    /// ```
    // FIXME: mention it in the docs for `as_mut` and `as_uninit_mut` once stabilized.
    #[unstable(feature = "ptr_as_ref_unchecked", issue = "122034")]
    #[inline]
    #[must_use]
    pub const unsafe fn as_mut_unchecked<'a>(self) -> &'a mut T {
        // SAFETY: the caller must guarantee that `self` is valid for a reference
        unsafe { &mut *self }
    }

    /// 如果指標為 null 則回傳 `None`，否則回傳包裝在 `Some` 中的值的唯一參考。
    /// 與 [`as_mut`][as_mut] 不同，這不要求值必須已初始化。
    ///
    /// 對於共享對應項，請參閱 [`as_uninit_ref`][as_uninit_ref]。
    ///
    /// [`as_mut`]: #method.as_mut
    /// [`as_uninit_ref`]: pointer#method.as_uninit_ref-1
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保*指標為 null* 或*指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)*之一成立。
    ///
    /// # 常數求值期間的恐慌
    ///
    /// 如果在常數求值期間無法確定指標是否為 null，此方法將發生恐慌。
    /// 請參閱 [`is_null`][is_null] 以獲取更多資訊。
    ///
    /// [`is_null`]: #method.is_null-1
    #[inline]
    #[unstable(feature = "ptr_as_uninit", issue = "75402")]
    pub const unsafe fn as_uninit_mut<'a>(self) -> Option<&'a mut MaybeUninit<T>>
    where
        T: Sized,
    {
        // SAFETY: the caller must guarantee that `self` meets all the
        // requirements for a reference.
        if self.is_null() { None } else { Some(unsafe { &mut *(self as *mut MaybeUninit<T>) }) }
    }

    /// 回傳兩個指標是否保證相等。
    ///
    /// 在執行期，此函式的行為類似於 `Some(self == other)`。
    /// 然而，在某些情境下（例如編譯期求值），
    /// 並不總是可以確定兩個指標的相等性，因此對於後來實際上確定相等性已知的指標，
    /// 此函式可能會虛假地回傳 `None`。
    /// 但當它回傳 `Some` 時，指標的相等性保證已知。
    ///
    /// 回傳值可能會根據編譯器版本從 `Some` 變為 `None`，反之亦然，
    /// 不安全程式碼不得依賴此函式的結果來保障健全性（soundness）。
    /// 建議僅將此函式用於效能最佳化，在這些情況下，此函式虛假的 `None` 回傳值
    /// 不影響結果，只影響效能。
    /// 使用此方法使執行期和編譯期程式碼表現不同的後果尚未被探索。
    /// 此方法不應用於引入這樣的差異，在我們對此問題有更好的理解之前，也不應被穩定化。
    #[unstable(feature = "const_raw_ptr_comparison", issue = "53020")]
    #[rustc_const_unstable(feature = "const_raw_ptr_comparison", issue = "53020")]
    #[inline]
    pub const fn guaranteed_eq(self, other: *mut T) -> Option<bool>
    where
        T: Sized,
    {
        (self as *const T).guaranteed_eq(other as _)
    }

    /// 回傳兩個指標是否保證不相等。
    ///
    /// 在執行期，此函式的行為類似於 `Some(self != other)`。
    /// 然而，在某些情境下（例如編譯期求值），
    /// 並不總是可以確定兩個指標的不相等性，因此對於後來實際上確定不相等性已知的指標，
    /// 此函式可能會虛假地回傳 `None`。
    /// 但當它回傳 `Some` 時，指標的不相等性保證已知。
    ///
    /// 回傳值可能會根據編譯器版本從 `Some` 變為 `None`，反之亦然，
    /// 不安全程式碼不得依賴此函式的結果來保障健全性（soundness）。
    /// 建議僅將此函式用於效能最佳化，在這些情況下，此函式虛假的 `None` 回傳值
    /// 不影響結果，只影響效能。
    /// 使用此方法使執行期和編譯期程式碼表現不同的後果尚未被探索。
    /// 此方法不應用於引入這樣的差異，在我們對此問題有更好的理解之前，也不應被穩定化。
    #[unstable(feature = "const_raw_ptr_comparison", issue = "53020")]
    #[rustc_const_unstable(feature = "const_raw_ptr_comparison", issue = "53020")]
    #[inline]
    pub const fn guaranteed_ne(self, other: *mut T) -> Option<bool>
    where
        T: Sized,
    {
        (self as *const T).guaranteed_ne(other as _)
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
    /// [`offset`]: pointer#method.offset-1
    ///
    /// # Safety
    ///
    /// 如果違反以下任何條件，結果是未定義行為（Undefined Behavior）：
    ///
    /// * `self` 和 `origin` 必須
    ///
    ///   * 指向相同的位址，或
    ///   * 兩者都[衍生自][crate::ptr#provenance]指向同一[配置（allocation）][allocation]的指標，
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
    /// let mut a = [0; 5];
    /// let ptr1: *mut i32 = &mut a[1];
    /// let ptr2: *mut i32 = &mut a[3];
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
    /// let ptr1 = Box::into_raw(Box::new(0u8));
    /// let ptr2 = Box::into_raw(Box::new(1u8));
    /// let diff = (ptr2 as isize).wrapping_sub(ptr1 as isize);
    /// // Make ptr2_other an "alias" of ptr2.add(1), but derived from ptr1.
    /// let ptr2_other = (ptr1 as *mut u8).wrapping_offset(diff).wrapping_offset(1);
    /// assert_eq!(ptr2 as usize, ptr2_other as usize);
    /// // Since ptr2_other and ptr2 are derived from pointers to different objects,
    /// // computing their offset is undefined behavior, even though
    /// // they point to addresses that are in-bounds of the same object!
    /// unsafe {
    ///     let one = ptr2_other.offset_from(ptr2); // Undefined Behavior! ⚠️
    /// }
    /// ```
    #[stable(feature = "ptr_offset_from", since = "1.47.0")]
    #[rustc_const_stable(feature = "const_ptr_offset_from", since = "1.65.0")]
    #[inline(always)]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    pub const unsafe fn offset_from(self, origin: *const T) -> isize
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `offset_from`.
        unsafe { (self as *const T).offset_from(origin) }
    }

    /// 計算同一配置（allocation）內兩個指標之間的距離。回傳值以**位元組**為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [`offset_from`][pointer::offset_from] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只考慮資料指標，忽略後設資料。
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    pub const unsafe fn byte_offset_from<U: ?Sized>(self, origin: *const U) -> isize {
        // SAFETY: the caller must uphold the safety contract for `offset_from`.
        unsafe { self.cast::<u8>().offset_from(origin.cast::<u8>()) }
    }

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
    /// # unsafe fn blah(ptr: *mut i32, origin: *mut i32, count: usize) -> bool { unsafe {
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
    /// let mut a = [0; 5];
    /// let p: *mut i32 = a.as_mut_ptr();
    /// unsafe {
    ///     let ptr1: *mut i32 = p.add(1);
    ///     let ptr2: *mut i32 = p.add(3);
    ///
    ///     assert_eq!(ptr2.offset_from_unsigned(ptr1), 2);
    ///     assert_eq!(ptr1.add(2), ptr2);
    ///     assert_eq!(ptr2.sub(2), ptr1);
    ///     assert_eq!(ptr2.offset_from_unsigned(ptr2), 0);
    /// }
    ///
    /// // This would be incorrect, as the pointers are not correctly ordered:
    /// // ptr1.offset_from(ptr2)
    /// ```
    #[stable(feature = "ptr_sub_ptr", since = "1.87.0")]
    #[rustc_const_stable(feature = "const_ptr_sub_ptr", since = "1.87.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn offset_from_unsigned(self, origin: *const T) -> usize
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `offset_from_unsigned`.
        unsafe { (self as *const T).offset_from_unsigned(origin) }
    }

    /// 計算同一配置（allocation）內兩個指標之間的距離，*已知 `self` 等於或大於 `origin`*。
    /// 回傳值以**位元組**為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [`offset_from_unsigned`][pointer::offset_from_unsigned] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只考慮資料指標，忽略後設資料。
    #[stable(feature = "ptr_sub_ptr", since = "1.87.0")]
    #[rustc_const_stable(feature = "const_ptr_sub_ptr", since = "1.87.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn byte_offset_from_unsigned<U: ?Sized>(self, origin: *mut U) -> usize {
        // SAFETY: the caller must uphold the safety contract for `byte_offset_from_unsigned`.
        unsafe { (self as *const T).byte_offset_from_unsigned(origin) }
    }

    #[doc = include_str!("./docs/add.md")]
    ///
    /// # Examples
    ///
    /// ```
    /// let mut s: String = "123".to_string();
    /// let ptr: *mut u8 = s.as_mut_ptr();
    ///
    /// unsafe {
    ///     assert_eq!('2', *ptr.add(1) as char);
    ///     assert_eq!('3', *ptr.add(2) as char);
    /// }
    /// ```
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn add(self, count: usize) -> Self
    where
        T: Sized,
    {
        #[cfg(debug_assertions)]
        #[inline]
        #[rustc_allow_const_fn_unstable(const_eval_select)]
        const fn runtime_add_nowrap(this: *const (), count: usize, size: usize) -> bool {
            const_eval_select!(
                @capture { this: *const (), count: usize, size: usize } -> bool:
                if const {
                    true
                } else {
                    let Some(byte_offset) = count.checked_mul(size) else {
                        return false;
                    };
                    let (_, overflow) = this.addr().overflowing_add(byte_offset);
                    byte_offset <= (isize::MAX as usize) && !overflow
                }
            )
        }

        #[cfg(debug_assertions)] // Expensive, and doesn't catch much in the wild.
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::add requires that the address calculation does not overflow",
            (
                this: *const () = self as *const (),
                count: usize = count,
                size: usize = size_of::<T>(),
            ) => runtime_add_nowrap(this, count, size)
        );

        // SAFETY: the caller must uphold the safety contract for `offset`.
        unsafe { intrinsics::offset(self, count) }
    }

    /// 將無號的位元組偏移量加到指標上。
    ///
    /// `count` 以位元組為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [add][pointer::add] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    #[track_caller]
    pub const unsafe fn byte_add(self, count: usize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `add`.
        unsafe { self.cast::<u8>().add(count).with_metadata_of(self) }
    }

    /// 從指標中減去無號偏移量。
    ///
    /// 這只能向後移動指標（或不移動）。如果您需要根據值向前或向後移動，
    /// 您可能需要 [`offset`](#method.offset)，它接受帶號偏移量。
    ///
    /// `count` 以 T 為單位；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # Safety
    ///
    /// 如果違反以下任何條件，結果是未定義行為（Undefined Behavior）：
    ///
    /// * 以數學整數計算（不「繞回」）的位元組偏移量 `count * size_of::<T>()` 必須能放入 `isize`。
    ///
    /// * 如果計算出的偏移量為非零，則 `self` 必須[衍生自][crate::ptr#provenance]某個[配置（allocation）][allocation]的指標，
    ///   且 `self` 和結果之間的整個記憶體範圍必須在該配置的邊界內。
    ///   特別是，此範圍不得「繞回」位址空間的邊緣。
    ///
    /// 配置永遠不能大於 `isize::MAX` 個位元組，因此如果計算出的偏移量保持在配置的邊界內，
    /// 保證滿足第一個要求。例如，這意味著 `vec.as_ptr().add(vec.len())`（對於 `vec: Vec<T>`）始終是安全的。
    ///
    /// 如果這些限制難以滿足，請考慮改用 [`wrapping_sub`][wrapping_sub]。
    /// 此方法的唯一優點是它能讓編譯器進行更積極的最佳化。
    ///
    /// [`wrapping_sub`]: #method.wrapping_sub
    /// [allocation]: crate::ptr#allocation
    ///
    /// # Examples
    ///
    /// ```
    /// let s: &str = "123";
    ///
    /// unsafe {
    ///     let end: *const u8 = s.as_ptr().add(3);
    ///     assert_eq!('3', *end.sub(1) as char);
    ///     assert_eq!('2', *end.sub(2) as char);
    /// }
    /// ```
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn sub(self, count: usize) -> Self
    where
        T: Sized,
    {
        #[cfg(debug_assertions)]
        #[inline]
        #[rustc_allow_const_fn_unstable(const_eval_select)]
        const fn runtime_sub_nowrap(this: *const (), count: usize, size: usize) -> bool {
            const_eval_select!(
                @capture { this: *const (), count: usize, size: usize } -> bool:
                if const {
                    true
                } else {
                    let Some(byte_offset) = count.checked_mul(size) else {
                        return false;
                    };
                    byte_offset <= (isize::MAX as usize) && this.addr() >= byte_offset
                }
            )
        }

        #[cfg(debug_assertions)] // Expensive, and doesn't catch much in the wild.
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::sub requires that the address calculation does not overflow",
            (
                this: *const () = self as *const (),
                count: usize = count,
                size: usize = size_of::<T>(),
            ) => runtime_sub_nowrap(this, count, size)
        );

        if T::IS_ZST {
            // Pointer arithmetic does nothing when the pointee is a ZST.
            self
        } else {
            // SAFETY: the caller must uphold the safety contract for `offset`.
            // Because the pointee is *not* a ZST, that means that `count` is
            // at most `isize::MAX`, and thus the negation cannot overflow.
            unsafe { intrinsics::offset(self, intrinsics::unchecked_sub(0, count as isize)) }
        }
    }

    /// 從指標中減去無號的位元組偏移量。
    ///
    /// `count` 以位元組為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [sub][pointer::sub] 的便利方法。
    /// 請參閱該方法的文件和安全要求。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    #[track_caller]
    pub const unsafe fn byte_sub(self, count: usize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `sub`.
        unsafe { self.cast::<u8>().sub(count).with_metadata_of(self) }
    }

    /// 使用繞回算術將無號偏移量加到指標上。
    ///
    /// `count` 以 T 為單位；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # Safety
    ///
    /// 此操作本身始終是安全的，但使用結果指標則不然。
    ///
    /// 結果指標「記住」了 `self` 所指向的[配置（allocation）][allocation]；
    /// 不得使用它來讀取或寫入其他配置。
    ///
    /// 換句話說，即使假設 `T` 的大小為 `1` 且沒有溢位，
    /// `let z = x.wrapping_add((y as usize) - (x as usize))` 也*不會*使 `z` 與 `y` 相同：
    /// `z` 仍然附屬於 `x` 所附屬的物件，除非 `x` 和 `y` 指向同一個配置，
    /// 否則對其解參考是未定義行為（Undefined Behavior）。
    ///
    /// 與 [`add`][add] 相比，此方法基本上延遲了留在同一配置內的要求：
    /// [`add`][add] 在跨越物件邊界時是立即的未定義行為；
    /// `wrapping_add` 會產生指標，但如果指標在其附屬物件的邊界之外被解參考，
    /// 仍然會導致未定義行為。[`add`][add] 可以更好地最佳化，因此在效能敏感的程式碼中更受推薦。
    ///
    /// 延遲檢查只考慮被解參考的指標值，而不考慮計算最終結果過程中使用的中間值。
    /// 例如，`x.wrapping_add(o).wrapping_sub(o)` 總是與 `x` 相同。
    /// 換句話說，離開配置然後再次進入是被允許的。
    ///
    /// [`add`]: #method.add
    /// [allocation]: crate::ptr#allocation
    ///
    /// # Examples
    ///
    /// ```
    /// // Iterate using a raw pointer in increments of two elements
    /// let data = [1u8, 2, 3, 4, 5];
    /// let mut ptr: *const u8 = data.as_ptr();
    /// let step = 2;
    /// let end_rounded_up = ptr.wrapping_add(6);
    ///
    /// // This loop prints "1, 3, 5, "
    /// while ptr != end_rounded_up {
    ///     unsafe {
    ///         print!("{}, ", *ptr);
    ///     }
    ///     ptr = ptr.wrapping_add(step);
    /// }
    /// ```
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    pub const fn wrapping_add(self, count: usize) -> Self
    where
        T: Sized,
    {
        self.wrapping_offset(count as isize)
    }

    /// 使用繞回算術將無號的位元組偏移量加到指標上。
    ///
    /// `count` 以位元組為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [wrapping_add][pointer::wrapping_add] 的便利方法。
    /// 請參閱該方法的文件。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    pub const fn wrapping_byte_add(self, count: usize) -> Self {
        self.cast::<u8>().wrapping_add(count).with_metadata_of(self)
    }

    /// 使用繞回算術從指標中減去無號偏移量。
    ///
    /// `count` 以 T 為單位；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # Safety
    ///
    /// 此操作本身始終是安全的，但使用結果指標則不然。
    ///
    /// 結果指標「記住」了 `self` 所指向的[配置（allocation）][allocation]；
    /// 不得使用它來讀取或寫入其他配置。
    ///
    /// 換句話說，即使假設 `T` 的大小為 `1` 且沒有溢位，
    /// `let z = x.wrapping_sub((x as usize) - (y as usize))` 也*不會*使 `z` 與 `y` 相同：
    /// `z` 仍然附屬於 `x` 所附屬的物件，除非 `x` 和 `y` 指向同一個配置，
    /// 否則對其解參考是未定義行為（Undefined Behavior）。
    ///
    /// 與 [`sub`][sub] 相比，此方法基本上延遲了留在同一配置內的要求：
    /// [`sub`][sub] 在跨越物件邊界時是立即的未定義行為；
    /// `wrapping_sub` 會產生指標，但如果指標在其附屬物件的邊界之外被解參考，
    /// 仍然會導致未定義行為。[`sub`][sub] 可以更好地最佳化，因此在效能敏感的程式碼中更受推薦。
    ///
    /// 延遲檢查只考慮被解參考的指標值，而不考慮計算最終結果過程中使用的中間值。
    /// 例如，`x.wrapping_add(o).wrapping_sub(o)` 總是與 `x` 相同。
    /// 換句話說，離開配置然後再次進入是被允許的。
    ///
    /// [`sub`]: #method.sub
    /// [allocation]: crate::ptr#allocation
    ///
    /// # Examples
    ///
    /// ```
    /// // Iterate using a raw pointer in increments of two elements (backwards)
    /// let data = [1u8, 2, 3, 4, 5];
    /// let mut ptr: *const u8 = data.as_ptr();
    /// let start_rounded_down = ptr.wrapping_sub(2);
    /// ptr = ptr.wrapping_add(4);
    /// let step = 2;
    /// // This loop prints "5, 3, 1, "
    /// while ptr != start_rounded_down {
    ///     unsafe {
    ///         print!("{}, ", *ptr);
    ///     }
    ///     ptr = ptr.wrapping_sub(step);
    /// }
    /// ```
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    pub const fn wrapping_sub(self, count: usize) -> Self
    where
        T: Sized,
    {
        self.wrapping_offset((count as isize).wrapping_neg())
    }

    /// 使用繞回算術從指標中減去無號的位元組偏移量。
    ///
    /// `count` 以位元組為單位。
    ///
    /// 這純粹是將指標轉換為 `u8` 指標並在其上使用 [wrapping_sub][pointer::wrapping_sub] 的便利方法。
    /// 請參閱該方法的文件。
    ///
    /// 對於非 `Sized` 被指標型別，此操作只改變資料指標，後設資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    pub const fn wrapping_byte_sub(self, count: usize) -> Self {
        self.cast::<u8>().wrapping_sub(count).with_metadata_of(self)
    }

    /// 從 `self` 讀取值而不移動它。這使 `self` 中的記憶體保持不變。
    ///
    /// 請參閱 [`ptr::read`][crate::ptr::read()] 的安全注意事項和範例。
    ///
    /// [`ptr::read`]: crate::ptr::read()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_ptr_read", since = "1.71.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn read(self) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for ``.
        unsafe { read(self) }
    }

    /// 對 `self` 中的值進行揮發性讀取而不移動它。
    /// 這使 `self` 中的記憶體保持不變。
    ///
    /// 揮發性操作旨在對 I/O 記憶體進行操作，且保證編譯器不會在其他揮發性操作之間消除或重新排序它們。
    ///
    /// 請參閱 [`ptr::read_volatile`][crate::ptr::read_volatile()] 的安全注意事項和範例。
    ///
    /// [`ptr::read_volatile`]: crate::ptr::read_volatile()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline(always)]
    #[track_caller]
    pub unsafe fn read_volatile(self) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `read_volatile`.
        unsafe { read_volatile(self) }
    }

    /// 從 `self` 讀取值而不移動它。這使 `self` 中的記憶體保持不變。
    ///
    /// 與 `read` 不同，指標可能是未對齊的。
    ///
    /// 請參閱 [`ptr::read_unaligned`][crate::ptr::read_unaligned()] 的安全注意事項和範例。
    ///
    /// [`ptr::read_unaligned`]: crate::ptr::read_unaligned()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_ptr_read", since = "1.71.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn read_unaligned(self) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `read_unaligned`.
        unsafe { read_unaligned(self) }
    }

    /// 從 `self` 複製 `count * size_of::<T>()` 個位元組到 `dest`。來源和目的地可能重疊。
    ///
    /// 注意：此方法的參數順序與 [`ptr::copy`][crate::ptr::copy()] *相同*。
    ///
    /// 請參閱 [`ptr::copy`][crate::ptr::copy()] 的安全注意事項和範例。
    ///
    /// [`ptr::copy`]: crate::ptr::copy()
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn copy_to(self, dest: *mut T, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy`.
        unsafe { copy(self, dest, count) }
    }

    /// 從 `self` 複製 `count * size_of::<T>()` 個位元組到 `dest`。來源和目的地*不得*重疊。
    ///
    /// 注意：此方法的參數順序與 [`ptr::copy_nonoverlapping`][crate::ptr::copy_nonoverlapping()] *相同*。
    ///
    /// 請參閱 [`ptr::copy_nonoverlapping`][crate::ptr::copy_nonoverlapping()] 的安全注意事項和範例。
    ///
    /// [`ptr::copy_nonoverlapping`]: crate::ptr::copy_nonoverlapping()
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn copy_to_nonoverlapping(self, dest: *mut T, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy_nonoverlapping`.
        unsafe { copy_nonoverlapping(self, dest, count) }
    }

    /// 從 `src` 複製 `count * size_of::<T>()` 個位元組到 `self`。來源和目的地可能重疊。
    ///
    /// 注意：此方法的參數順序與 [`ptr::copy`][crate::ptr::copy()] *相反*。
    ///
    /// 請參閱 [`ptr::copy`][crate::ptr::copy()] 的安全注意事項和範例。
    ///
    /// [`ptr::copy`]: crate::ptr::copy()
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn copy_from(self, src: *const T, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy`.
        unsafe { copy(src, self, count) }
    }

    /// 從 `src` 複製 `count * size_of::<T>()` 個位元組到 `self`。來源和目的地*不得*重疊。
    ///
    /// 注意：此方法的參數順序與 [`ptr::copy_nonoverlapping`][crate::ptr::copy_nonoverlapping()] *相反*。
    ///
    /// 請參閱 [`ptr::copy_nonoverlapping`][crate::ptr::copy_nonoverlapping()] 的安全注意事項和範例。
    ///
    /// [`ptr::copy_nonoverlapping`]: crate::ptr::copy_nonoverlapping()
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn copy_from_nonoverlapping(self, src: *const T, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy_nonoverlapping`.
        unsafe { copy_nonoverlapping(src, self, count) }
    }

    /// 執行被指標值的解構子（destructor）（如果有的話）。
    ///
    /// 請參閱 [`ptr::drop_in_place`][crate::ptr::drop_in_place()] 的安全注意事項和範例。
    ///
    /// [`ptr::drop_in_place`]: crate::ptr::drop_in_place()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_unstable(feature = "const_drop_in_place", issue = "109342")]
    #[inline(always)]
    pub const unsafe fn drop_in_place(self)
    where
        T: [const] Destruct,
    {
        // SAFETY: the caller must uphold the safety contract for `drop_in_place`.
        unsafe { drop_in_place(self) }
    }

    /// 用給定值覆寫記憶體位置，而不讀取或丟棄舊值。
    ///
    /// 請參閱 [`ptr::write`][crate::ptr::write()] 的安全注意事項和範例。
    ///
    /// [`ptr::write`]: crate::ptr::write()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn write(self, val: T)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `write`.
        unsafe { write(self, val) }
    }

    /// 在指定指標上呼叫 memset，將從 `self` 開始的 `count * size_of::<T>()` 個位元組記憶體設定為 `val`。
    ///
    /// 請參閱 [`ptr::write_bytes`][crate::ptr::write_bytes()] 的安全注意事項和範例。
    ///
    /// [`ptr::write_bytes`]: crate::ptr::write_bytes()
    #[doc(alias = "memset")]
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn write_bytes(self, val: u8, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `write_bytes`.
        unsafe { write_bytes(self, val, count) }
    }

    /// 對記憶體位置執行揮發性寫入，使用給定值而不讀取或丟棄舊值。
    ///
    /// 揮發性操作旨在對 I/O 記憶體進行操作，且保證編譯器不會在其他揮發性操作之間消除或重新排序它們。
    ///
    /// 請參閱 [`ptr::write_volatile`][crate::ptr::write_volatile()] 的安全注意事項和範例。
    ///
    /// [`ptr::write_volatile`]: crate::ptr::write_volatile()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline(always)]
    #[track_caller]
    pub unsafe fn write_volatile(self, val: T)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `write_volatile`.
        unsafe { write_volatile(self, val) }
    }

    /// 用給定值覆寫記憶體位置，而不讀取或丟棄舊值。
    ///
    /// 與 `write` 不同，指標可能是未對齊的。
    ///
    /// 請參閱 [`ptr::write_unaligned`][crate::ptr::write_unaligned()] 的安全注意事項和範例。
    ///
    /// [`ptr::write_unaligned`]: crate::ptr::write_unaligned()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn write_unaligned(self, val: T)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `write_unaligned`.
        unsafe { write_unaligned(self, val) }
    }

    /// 將 `self` 處的值替換為 `src`，回傳舊值，而不丟棄任何一個。
    ///
    /// 請參閱 [`ptr::replace`][crate::ptr::replace()] 的安全注意事項和範例。
    ///
    /// [`ptr::replace`]: crate::ptr::replace()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_inherent_ptr_replace", since = "1.88.0")]
    #[inline(always)]
    pub const unsafe fn replace(self, src: T) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `replace`.
        unsafe { replace(self, src) }
    }

    /// 交換相同型別的兩個可變位置的值，而不對任何一個去初始化。
    /// 它們可能重疊，而 `mem::swap` 本身是等效的但不允許重疊。
    ///
    /// 請參閱 [`ptr::swap`][crate::ptr::swap()] 的安全注意事項和範例。
    ///
    /// [`ptr::swap`]: crate::ptr::swap()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_swap", since = "1.85.0")]
    #[inline(always)]
    pub const unsafe fn swap(self, with: *mut T)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `swap`.
        unsafe { swap(self, with) }
    }

    /// 計算需要對指標應用的偏移量，使其對齊至 `align`。
    ///
    /// 如果無法對齊指標，實作回傳 `usize::MAX`。
    ///
    /// 偏移量以 `T` 元素數量（而非位元組）表示。回傳的值可以與 `wrapping_add` 方法一起使用。
    ///
    /// 不保證偏移指標不會溢位或超出指標所指向的配置。
    /// 呼叫者有責任確保回傳的偏移量在對齊之外的所有方面都是正確的。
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
    /// # unsafe {
    /// let mut x = [5_u8, 6, 7, 8, 9];
    /// let ptr = x.as_mut_ptr();
    /// let offset = ptr.align_offset(align_of::<u16>());
    ///
    /// if offset < x.len() - 1 {
    ///     let u16_ptr = ptr.add(offset).cast::<u16>();
    ///     *u16_ptr = 0;
    ///
    ///     assert!(x == [0, 0, 7, 8, 9] || x == [5, 0, 0, 8, 9]);
    /// } else {
    ///     // while the pointer can be aligned via `offset`, it would point
    ///     // outside the allocation
    /// }
    /// # }
    /// ```
    #[must_use]
    #[inline]
    #[stable(feature = "align_offset", since = "1.36.0")]
    pub fn align_offset(self, align: usize) -> usize
    where
        T: Sized,
    {
        if !align.is_power_of_two() {
            panic!("align_offset: align is not a power-of-two");
        }

        // SAFETY: `align` has been checked to be a power of 2 above
        let ret = unsafe { align_offset(self, align) };

        // Inform Miri that we want to consider the resulting pointer to be suitably aligned.
        #[cfg(miri)]
        if ret != usize::MAX {
            intrinsics::miri_promise_symbolic_alignment(
                self.wrapping_add(ret).cast_const().cast(),
                align,
            );
        }

        ret
    }

    /// 回傳指標對 `T` 的對齊方式是否正確。
    ///
    /// # Examples
    ///
    /// ```
    /// // On some platforms, the alignment of i32 is less than 4.
    /// #[repr(align(4))]
    /// struct AlignedI32(i32);
    ///
    /// let mut data = AlignedI32(42);
    /// let ptr = &mut data as *mut AlignedI32;
    ///
    /// assert!(ptr.is_aligned());
    /// assert!(!ptr.wrapping_byte_add(1).is_aligned());
    /// ```
    #[must_use]
    #[inline]
    #[stable(feature = "pointer_is_aligned", since = "1.79.0")]
    pub fn is_aligned(self) -> bool
    where
        T: Sized,
    {
        self.is_aligned_to(align_of::<T>())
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
    /// let mut data = AlignedI32(42);
    /// let ptr = &mut data as *mut AlignedI32;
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
    #[must_use]
    #[inline]
    #[unstable(feature = "pointer_is_aligned_to", issue = "96284")]
    pub fn is_aligned_to(self, align: usize) -> bool {
        if !align.is_power_of_two() {
            panic!("is_aligned_to: align is not a power-of-two");
        }

        self.addr() & (align - 1) == 0
    }
}

impl<T> *mut T {
    /// 從型別轉換為其可能未初始化的版本。
    ///
    /// 這始終是安全的，因為 UB 只有在指標在初始化之前被讀取時才會發生。
    #[must_use]
    #[inline(always)]
    #[unstable(feature = "cast_maybe_uninit", issue = "145036")]
    pub const fn cast_uninit(self) -> *mut MaybeUninit<T> {
        self as _
    }
}
impl<T> *mut MaybeUninit<T> {
    /// 從可能未初始化的型別轉換為其已初始化的版本。
    ///
    /// 這始終是安全的，因為 UB 只有在指標在初始化之前被讀取時才會發生。
    #[must_use]
    #[inline(always)]
    #[unstable(feature = "cast_maybe_uninit", issue = "145036")]
    pub const fn cast_init(self) -> *mut T {
        self as _
    }
}

impl<T> *mut [T] {
    /// 回傳原始切片的長度。
    ///
    /// 回傳值是**元素**的數量，而不是位元組數。
    ///
    /// 此函式是安全的，即使當原始切片因指標為 null 或未對齊而無法轉換為切片參考時也是如此。
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::ptr;
    ///
    /// let slice: *mut [i8] = ptr::slice_from_raw_parts_mut(ptr::null_mut(), 3);
    /// assert_eq!(slice.len(), 3);
    /// ```
    #[inline(always)]
    #[stable(feature = "slice_ptr_len", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_ptr_len", since = "1.79.0")]
    pub const fn len(self) -> usize {
        metadata(self)
    }

    /// 如果原始切片的長度為 0，回傳 `true`。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ptr;
    ///
    /// let slice: *mut [i8] = ptr::slice_from_raw_parts_mut(ptr::null_mut(), 3);
    /// assert!(!slice.is_empty());
    /// ```
    #[inline(always)]
    #[stable(feature = "slice_ptr_len", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_ptr_len", since = "1.79.0")]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// 取得底層陣列的原始可變指標。
    ///
    /// 如果 `N` 不恰好等於 `self` 的長度，則此方法回傳 `None`。
    #[stable(feature = "core_slice_as_array", since = "1.93.0")]
    #[rustc_const_stable(feature = "core_slice_as_array", since = "1.93.0")]
    #[inline]
    #[must_use]
    pub const fn as_mut_array<const N: usize>(self) -> Option<*mut [T; N]> {
        if self.len() == N {
            let me = self.as_mut_ptr() as *mut [T; N];
            Some(me)
        } else {
            None
        }
    }

    /// 在索引處將一個可變原始切片分成兩個。
    ///
    /// 第一個將包含 `[0, mid)` 的所有索引（不包括索引 `mid` 本身），
    /// 第二個將包含 `[mid, len)` 的所有索引（不包括索引 `len` 本身）。
    ///
    /// # Panics
    ///
    /// 如果 `mid > len`，會發生恐慌。
    ///
    /// # Safety
    ///
    /// `mid` 必須在底層[配置（allocation）][allocation]的[邊界內][in-bounds]。
    /// 這意味著 `self` 必須是可解參考的，並且跨越至少 `mid * size_of::<T>()` 位元組長的單個配置。
    /// 不滿足這些要求是*[未定義行為][undefined behavior]*，即使結果指標未被使用也是如此。
    ///
    /// 由於 `len` 在邊界內不是 `*mut [T]` 的安全不變量，
    /// 此方法的安全要求與 [`split_at_mut_unchecked`][split_at_mut_unchecked] 相同。
    /// 顯式邊界檢查只在 `len` 正確時才有用。
    ///
    /// [`split_at_mut_unchecked`]: #method.split_at_mut_unchecked
    /// [in-bounds]: #method.add
    /// [allocation]: crate::ptr#allocation
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(raw_slice_split)]
    /// #![feature(slice_ptr_get)]
    ///
    /// let mut v = [1, 0, 3, 0, 5, 6];
    /// let ptr = &mut v as *mut [_];
    /// unsafe {
    ///     let (left, right) = ptr.split_at_mut(2);
    ///     assert_eq!(&*left, [1, 0]);
    ///     assert_eq!(&*right, [3, 0, 5, 6]);
    /// }
    /// ```
    #[inline(always)]
    #[track_caller]
    #[unstable(feature = "raw_slice_split", issue = "95595")]
    pub unsafe fn split_at_mut(self, mid: usize) -> (*mut [T], *mut [T]) {
        assert!(mid <= self.len());
        // SAFETY: The assert above is only a safety-net as long as `self.len()` is correct
        // The actual safety requirements of this function are the same as for `split_at_mut_unchecked`
        unsafe { self.split_at_mut_unchecked(mid) }
    }

    /// 在索引處將一個可變原始切片分成兩個，不進行邊界檢查。
    ///
    /// 第一個將包含 `[0, mid)` 的所有索引（不包括索引 `mid` 本身），
    /// 第二個將包含 `[mid, len)` 的所有索引（不包括索引 `len` 本身）。
    ///
    /// # Safety
    ///
    /// `mid` 必須在底層[配置（allocation）][allocation]的[邊界內][in-bounds]。
    /// 這意味著 `self` 必須是可解參考的，並且跨越至少 `mid * size_of::<T>()` 位元組長的單個配置。
    /// 不滿足這些要求是*[未定義行為][undefined behavior]*，即使結果指標未被使用也是如此。
    ///
    /// [in-bounds]: #method.add
    /// [out-of-bounds index]: #method.add
    /// [allocation]: crate::ptr#allocation
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(raw_slice_split)]
    ///
    /// let mut v = [1, 0, 3, 0, 5, 6];
    /// // scoped to restrict the lifetime of the borrows
    /// unsafe {
    ///     let ptr = &mut v as *mut [_];
    ///     let (left, right) = ptr.split_at_mut_unchecked(2);
    ///     assert_eq!(&*left, [1, 0]);
    ///     assert_eq!(&*right, [3, 0, 5, 6]);
    ///     (&mut *left)[1] = 2;
    ///     (&mut *right)[1] = 4;
    /// }
    /// assert_eq!(v, [1, 2, 3, 4, 5, 6]);
    /// ```
    #[inline(always)]
    #[unstable(feature = "raw_slice_split", issue = "95595")]
    pub unsafe fn split_at_mut_unchecked(self, mid: usize) -> (*mut [T], *mut [T]) {
        let len = self.len();
        let ptr = self.as_mut_ptr();

        // SAFETY: Caller must pass a valid pointer and an index that is in-bounds.
        let tail = unsafe { ptr.add(mid) };
        (
            crate::ptr::slice_from_raw_parts_mut(ptr, mid),
            crate::ptr::slice_from_raw_parts_mut(tail, len - mid),
        )
    }

    /// 回傳切片緩衝區的原始指標。
    ///
    /// 這等同於將 `self` 轉換為 `*mut T`，但更具型別安全性。
    ///
    /// # Examples
    ///
    /// ```rust
    /// #![feature(slice_ptr_get)]
    /// use std::ptr;
    ///
    /// let slice: *mut [i8] = ptr::slice_from_raw_parts_mut(ptr::null_mut(), 3);
    /// assert_eq!(slice.as_mut_ptr(), ptr::null_mut());
    /// ```
    #[inline(always)]
    #[unstable(feature = "slice_ptr_get", issue = "74265")]
    pub const fn as_mut_ptr(self) -> *mut T {
        self as *mut T
    }

    /// 回傳元素或子切片的原始指標，不進行邊界檢查。
    ///
    /// 使用[越界索引][out-of-bounds index]或當 `self` 不可解參考時呼叫此方法
    /// 是*[未定義行為][undefined behavior]*，即使結果指標未被使用也是如此。
    ///
    /// [out-of-bounds index]: #method.add
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(slice_ptr_get)]
    ///
    /// let x = &mut [1, 2, 4] as *mut [i32];
    ///
    /// unsafe {
    ///     assert_eq!(x.get_unchecked_mut(1), x.as_mut_ptr().add(1));
    /// }
    /// ```
    #[unstable(feature = "slice_ptr_get", issue = "74265")]
    #[rustc_const_unstable(feature = "const_index", issue = "143775")]
    #[inline(always)]
    pub const unsafe fn get_unchecked_mut<I>(self, index: I) -> *mut I::Output
    where
        I: [const] SliceIndex<[T]>,
    {
        // SAFETY: the caller ensures that `self` is dereferenceable and `index` in-bounds.
        unsafe { index.get_unchecked_mut(self) }
    }

    #[doc = include_str!("docs/as_uninit_slice.md")]
    ///
    /// # See Also
    /// For the mutable counterpart see [`as_uninit_slice_mut`](pointer::as_uninit_slice_mut).
    #[inline]
    #[unstable(feature = "ptr_as_uninit", issue = "75402")]
    pub const unsafe fn as_uninit_slice<'a>(self) -> Option<&'a [MaybeUninit<T>]> {
        if self.is_null() {
            None
        } else {
            // SAFETY: the caller must uphold the safety contract for `as_uninit_slice`.
            Some(unsafe { slice::from_raw_parts(self as *const MaybeUninit<T>, self.len()) })
        }
    }

    /// 如果指標為 null 則回傳 `None`，否則回傳包裝在 `Some` 中的值的唯一切片。
    /// 與 [`as_mut`][as_mut] 不同，這不要求值必須已初始化。
    ///
    /// 對於共享對應項，請參閱 [`as_uninit_slice`][as_uninit_slice]。
    ///
    /// [`as_mut`]: #method.as_mut
    /// [`as_uninit_slice`]: #method.as_uninit_slice-1
    ///
    /// # Safety
    ///
    /// 呼叫此方法時，您必須確保*指標為 null* 或以下所有條件均為真：
    ///
    /// * 指標必須對 `ptr.len() * size_of::<T>()` 個位元組的讀取和寫入[有效][valid]，
    ///   且必須正確對齊。這特別意味著：
    ///
    ///     * 此切片的整個記憶體範圍必須包含在單個[配置（allocation）][allocation]內！
    ///       切片永遠不能跨越多個配置。
    ///
    ///     * 即使對於零長度切片，指標也必須對齊。其中一個原因是
    ///       列舉（enum）佈局最佳化可能依賴於參考（包括任意長度的切片）
    ///       對齊且非 null 來區分它們與其他資料。
    ///       您可以使用 [`NonNull::dangling()`] 獲得可用作零長度切片 `data` 的指標。
    ///
    /// * 切片的總大小 `ptr.len() * size_of::<T>()` 不得大於 `isize::MAX`。
    ///   請參閱 [`pointer::offset`] 的安全文件。
    ///
    /// * 您必須執行 Rust 的別名規則，因為回傳的生命週期 `'a` 是任意選擇的，
    ///   不一定反映資料的實際生命週期。特別是，在此參考存在期間，
    ///   指標指向的記憶體不得通過任何其他指標被存取（讀取或寫入）。
    ///
    /// 即使此方法的結果未被使用，這也適用！
    ///
    /// 另請參閱 [`slice::from_raw_parts_mut`][]。
    ///
    /// [valid]: crate::ptr#safety
    /// [allocation]: crate::ptr#allocation
    ///
    /// # 常數求值期間的恐慌
    ///
    /// 如果在常數求值期間無法確定指標是否為 null，此方法將發生恐慌。
    /// 請參閱 [`is_null`][is_null] 以獲取更多資訊。
    ///
    /// [`is_null`]: #method.is_null-1
    #[inline]
    #[unstable(feature = "ptr_as_uninit", issue = "75402")]
    pub const unsafe fn as_uninit_slice_mut<'a>(self) -> Option<&'a mut [MaybeUninit<T>]> {
        if self.is_null() {
            None
        } else {
            // SAFETY: the caller must uphold the safety contract for `as_uninit_slice_mut`.
            Some(unsafe { slice::from_raw_parts_mut(self as *mut MaybeUninit<T>, self.len()) })
        }
    }
}

impl<T> *mut T {
    /// 從 `T` 指標轉換為 `[T; N]` 指標。
    #[inline]
    #[unstable(feature = "ptr_cast_array", issue = "144514")]
    pub const fn cast_array<const N: usize>(self) -> *mut [T; N] {
        self.cast()
    }
}

impl<T, const N: usize> *mut [T; N] {
    /// 回傳陣列緩衝區的原始指標。
    ///
    /// 這等同於將 `self` 轉換為 `*mut T`，但更具型別安全性。
    ///
    /// # Examples
    ///
    /// ```rust
    /// #![feature(array_ptr_get)]
    /// use std::ptr;
    ///
    /// let arr: *mut [i8; 3] = ptr::null_mut();
    /// assert_eq!(arr.as_mut_ptr(), ptr::null_mut());
    /// ```
    #[inline]
    #[unstable(feature = "array_ptr_get", issue = "119834")]
    pub const fn as_mut_ptr(self) -> *mut T {
        self as *mut T
    }

    /// 回傳包含整個陣列的可變切片的原始指標。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(array_ptr_get)]
    ///
    /// let mut arr = [1, 2, 5];
    /// let ptr: *mut [i32; 3] = &mut arr;
    /// unsafe {
    ///     (&mut *ptr.as_mut_slice())[..2].copy_from_slice(&[3, 4]);
    /// }
    /// assert_eq!(arr, [3, 4, 5]);
    /// ```
    #[inline]
    #[unstable(feature = "array_ptr_get", issue = "119834")]
    pub const fn as_mut_slice(self) -> *mut [T] {
        self
    }
}

/// 指標相等性是按位址比較，由 [`<*mut T>::addr`](pointer::addr) 方法產生。
#[stable(feature = "rust1", since = "1.0.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<T: PointeeSized> PartialEq for *mut T {
    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn eq(&self, other: &*mut T) -> bool {
        *self == *other
    }
}

/// 指標相等性是一種等價關係。
#[stable(feature = "rust1", since = "1.0.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<T: PointeeSized> Eq for *mut T {}

/// 指標比較是按位址比較，由 [`<*mut T>::addr`](pointer::addr) 方法產生。
#[stable(feature = "rust1", since = "1.0.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<T: PointeeSized> Ord for *mut T {
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn cmp(&self, other: &*mut T) -> Ordering {
        if self < other {
            Less
        } else if self == other {
            Equal
        } else {
            Greater
        }
    }
}

/// 指標比較是按位址比較，由 [`<*mut T>::addr`](pointer::addr) 方法產生。
#[stable(feature = "rust1", since = "1.0.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<T: PointeeSized> PartialOrd for *mut T {
    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn partial_cmp(&self, other: &*mut T) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn lt(&self, other: &*mut T) -> bool {
        *self < *other
    }

    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn le(&self, other: &*mut T) -> bool {
        *self <= *other
    }

    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn gt(&self, other: &*mut T) -> bool {
        *self > *other
    }

    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn ge(&self, other: &*mut T) -> bool {
        *self >= *other
    }
}

#[stable(feature = "raw_ptr_default", since = "1.88.0")]
impl<T: ?Sized + Thin> Default for *mut T {
    /// 回傳 [`null_mut()`][crate::ptr::null_mut] 的預設值。
    fn default() -> Self {
        crate::ptr::null_mut()
    }
}
