use super::*;
use crate::cmp::Ordering::{Equal, Greater, Less};
use crate::intrinsics::const_eval_select;
use crate::mem::{self, SizedTypeProperties};
use crate::slice::{self, SliceIndex};

impl<T: PointeeSized> *const T {
    #[doc = include_str!("docs/is_null.md")]
    ///
    /// # Examples
    ///
    /// ```
    /// let s: &str = "Follow the rabbit";
    /// let ptr: *const u8 = s.as_ptr();
    /// assert!(!ptr.is_null());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_ptr_is_null", since = "1.84.0")]
    #[rustc_diagnostic_item = "ptr_const_is_null"]
    #[inline]
    #[rustc_allow_const_fn_unstable(const_eval_select)]
    pub const fn is_null(self) -> bool {
        // Compare via a cast to a thin pointer, so fat pointers are only
        // considering their "data" part for null-ness.
        let ptr = self as *const u8;
        const_eval_select!(
            @capture { ptr: *const u8 } -> bool:
            // This use of `const_raw_ptr_comparison` has been explicitly blessed by t-lang.
            if const #[rustc_allow_const_fn_unstable(const_raw_ptr_comparison)] {
                match (ptr).guaranteed_eq(null_mut()) {
                    Some(res) => res,
                    // To remain maximally conservative, we stop execution when we don't
                    // know whether the pointer is null or not.
                    // We can *not* return `false` here, that would be unsound in `NonNull::new`!
                    None => panic!("null-ness of this pointer cannot be determined in const context"),
                }
            } else {
                ptr.addr() == 0
            }
        )
    }

    /// 轉型為另一種型別的指標。
    #[stable(feature = "ptr_cast", since = "1.38.0")]
    #[rustc_const_stable(feature = "const_ptr_cast", since = "1.38.0")]
    #[rustc_diagnostic_item = "const_ptr_cast"]
    #[inline(always)]
    pub const fn cast<U>(self) -> *const U {
        self as _
    }

    /// 嘗試透過檢查對齊將指標轉型為另一種型別。
    ///
    /// 若指標對目標型別正確對齊，則會轉型為目標型別。
    /// 否則回傳 `None`。
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(pointer_try_cast_aligned)]
    ///
    /// let x = 0u64;
    ///
    /// let aligned: *const u64 = &x;
    /// let unaligned = unsafe { aligned.byte_add(1) };
    ///
    /// assert!(aligned.try_cast_aligned::<u32>().is_some());
    /// assert!(unaligned.try_cast_aligned::<u32>().is_none());
    /// ```
    #[unstable(feature = "pointer_try_cast_aligned", issue = "141221")]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    pub fn try_cast_aligned<U>(self) -> Option<*const U> {
        if self.is_aligned_to(align_of::<U>()) { Some(self.cast()) } else { None }
    }

    /// 在另一種型別的新指標中使用位址值。
    ///
    /// 此操作會忽略 `meta` 運算元的位址部分，並捨棄 `self` 現有的元資料。
    /// 對於有大小型別的指標（細指標），其效果與簡單轉型相同。
    /// 對於無大小型別的指標（胖指標），則會將位址與新的元資料（如切片長度或 `dyn` 虛擬表格）重新組合。
    ///
    /// 結果指標將具有 `self` 的來源。此操作在語義上等同於建立一個
    /// 具有 `self` 的資料指標值但具有 `meta` 的元資料的新指標，
    /// 根據 `meta` 運算元的不同而為胖或細指標。
    ///
    /// # 範例
    ///
    /// 此函式主要用於對可能是胖指標的指標執行指標算術。
    /// 將指標轉型為有大小的被指向型別以使用偏移操作，
    /// 然後與其原始元資料重新組合。
    ///
    /// ```
    /// #![feature(set_ptr_value)]
    /// # use core::fmt::Debug;
    /// let arr: [i32; 3] = [1, 2, 3];
    /// let mut ptr = arr.as_ptr() as *const dyn Debug;
    /// let thin = ptr as *const u8;
    /// unsafe {
    ///     ptr = thin.add(8).with_metadata_of(ptr);
    ///     # assert_eq!(*(ptr as *const i32), 3);
    ///     println!("{:?}", &*ptr); // will print "3"
    /// }
    /// ```
    ///
    /// # *不正確*的用法
    ///
    /// 來自指標的來源**不會**被合併。結果只能用於存取 `self` 所允許的位址。
    ///
    /// ```rust,no_run
    /// #![feature(set_ptr_value)]
    /// let x = 0u32;
    /// let y = 1u32;
    ///
    /// let x = (&x) as *const u32;
    /// let y = (&y) as *const u32;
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
    pub const fn with_metadata_of<U>(self, meta: *const U) -> *const U
    where
        U: PointeeSized,
    {
        from_raw_parts::<U>(self as *const (), metadata(meta))
    }

    /// 在不改變型別的情況下改變常數性。
    ///
    /// 這比 `as` 稍微安全一些，因為在重構程式碼時不會無聲地改變型別。
    #[stable(feature = "ptr_const_cast", since = "1.65.0")]
    #[rustc_const_stable(feature = "ptr_const_cast", since = "1.65.0")]
    #[rustc_diagnostic_item = "ptr_cast_mut"]
    #[inline(always)]
    pub const fn cast_mut(self) -> *mut T {
        self as _
    }

    #[doc = include_str!("./docs/addr.md")]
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

    /// 公開指標的[「來源」][crate::ptr#provenance]部分以供日後在
    /// [`with_exposed_provenance`] 中使用，並回傳「位址」部分。
    ///
    /// 此操作等同於 `self as usize`，在語義上會捨棄來源資訊。
    /// 此外，此操作（與 `as` 轉型一樣）具有將來源標記為「已公開」的隱性副作用，
    /// 因此在支援此功能的平台上，您可以稍後呼叫 [`with_exposed_provenance`]
    /// 來重建包含其來源的原始指標。
    ///
    /// 由於其固有的模糊性，[`with_exposed_provenance`] 可能不受幫助您
    /// 遵循 Rust 記憶體模型的工具支援。建議盡可能使用
    /// [嚴格來源][crate::ptr#strict-provenance] API，例如 [`with_addr`][pointer::with_addr]，
    /// 在這種情況下應使用 [`addr`][pointer::addr] 而非 `expose_provenance`。
    ///
    /// 在大多數平台上，這將產生與原始指標具有相同位元組的值，
    /// 因為所有位元組都專門用於描述位址。需要在指標中儲存額外資訊的平台
    /// 可能不支援此操作，因為 [`with_exposed_provenance`] 所需的「公開」副作用
    /// 通常不可用。
    ///
    /// 這是一個[公開來源][crate::ptr#exposed-provenance] API。
    ///
    /// [`with_exposed_provenance`]: with_exposed_provenance
    #[inline(always)]
    #[stable(feature = "exposed_provenance", since = "1.84.0")]
    pub fn expose_provenance(self) -> usize {
        self.cast::<()>() as usize
    }

    /// 建立一個具有給定位址以及 `self` 的[來源][crate::ptr#provenance]的新指標。
    ///
    /// 這類似於 `addr as *const T` 轉型，但會將 `self` 的*來源*複製到新指標。
    /// 這避免了一元轉型的固有模糊性。
    ///
    /// 這等同於使用 [`wrapping_offset`][pointer::wrapping_offset] 將 `self` 偏移到
    /// 給定位址，因此具有完全相同的功能和限制。
    ///
    /// 這是一個[嚴格來源][crate::ptr#strict-provenance] API。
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

    /// 透過將 `self` 的位址對應至新位址來建立新指標，並保留 `self` 的[來源][crate::ptr#provenance]。
    ///
    /// 這是 [`with_addr`][pointer::with_addr] 的便利方法，詳情請參閱該方法。
    ///
    /// 這是一個[嚴格來源][crate::ptr#strict-provenance] API。
    #[must_use]
    #[inline]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    pub fn map_addr(self, f: impl FnOnce(usize) -> usize) -> Self {
        self.with_addr(f(self.addr()))
    }

    /// 將（可能是寬）指標分解為其資料指標和元資料元件。
    ///
    /// 稍後可以使用 [`from_raw_parts`] 重建此指標。
    #[unstable(feature = "ptr_metadata", issue = "81513")]
    #[inline]
    pub const fn to_raw_parts(self) -> (*const (), <T as super::Pointee>::Metadata) {
        (self.cast(), metadata(self))
    }

    #[doc = include_str!("./docs/as_ref.md")]
    ///
    /// ```
    /// let ptr: *const u8 = &10u8 as *const u8;
    ///
    /// unsafe {
    ///     let val_back = &*ptr;
    ///     assert_eq!(val_back, &10);
    /// }
    /// ```
    ///
    /// # Examples
    ///
    /// ```
    /// let ptr: *const u8 = &10u8 as *const u8;
    ///
    /// unsafe {
    ///     if let Some(val_back) = ptr.as_ref() {
    ///         assert_eq!(val_back, &10);
    ///     }
    /// }
    /// ```
    ///
    ///
    /// [`is_null`]: #method.is_null
    /// [`as_uninit_ref`]: #method.as_uninit_ref
    #[stable(feature = "ptr_as_ref", since = "1.9.0")]
    #[rustc_const_stable(feature = "const_ptr_is_null", since = "1.84.0")]
    #[inline]
    pub const unsafe fn as_ref<'a>(self) -> Option<&'a T> {
        // SAFETY: the caller must guarantee that `self` is valid
        // for a reference if it isn't null.
        if self.is_null() { None } else { unsafe { Some(&*self) } }
    }

    /// 回傳指標後面值的共享參考。
    /// 若指標可能為空或值可能未初始化，則必須改用 [`as_uninit_ref`]。
    /// 若指標可能為空，但值已知已初始化，則必須改用 [`as_ref`]。
    ///
    /// [`as_ref`]: #method.as_ref
    /// [`as_uninit_ref`]: #method.as_uninit_ref
    ///
    /// # 安全性
    ///
    /// 呼叫此方法時，您必須確保
    /// 指標[可轉換為參考](crate::ptr#pointer-to-reference-conversion)。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(ptr_as_ref_unchecked)]
    /// let ptr: *const u8 = &10u8 as *const u8;
    ///
    /// unsafe {
    ///     assert_eq!(ptr.as_ref_unchecked(), &10);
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
    /// [`is_null`]: #method.is_null
    /// [`as_ref`]: #method.as_ref
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(ptr_as_uninit)]
    ///
    /// let ptr: *const u8 = &10u8 as *const u8;
    ///
    /// unsafe {
    ///     if let Some(val_back) = ptr.as_uninit_ref() {
    ///         assert_eq!(val_back.assume_init(), 10);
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
    /// let s: &str = "123";
    /// let ptr: *const u8 = s.as_ptr();
    ///
    /// unsafe {
    ///     assert_eq!(*ptr.offset(1) as char, '2');
    ///     assert_eq!(*ptr.offset(2) as char, '3');
    /// }
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn offset(self, count: isize) -> *const T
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
        unsafe { intrinsics::offset(self, count) }
    }

    /// 以位元組為單位為指標加上有符號偏移量。
    ///
    /// `count` 的單位是**位元組**。
    ///
    /// 這純粹是轉型為 `u8` 指標並對其使用 [offset][pointer::offset] 的便利方法。
    /// 請參閱該方法的說明文件和安全性要求。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只會改變資料指標，
    /// 元資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    #[track_caller]
    pub const unsafe fn byte_offset(self, count: isize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `offset`.
        unsafe { self.cast::<u8>().offset(count).with_metadata_of(self) }
    }

    /// 使用環繞算術對指標加上有符號偏移量。
    ///
    /// `count` 的單位是 T；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # 安全性
    ///
    /// 此操作本身永遠是安全的，但使用結果指標則不安全。
    ///
    /// 結果指標「記住」`self` 所指向的[配置][allocation]
    /// （這稱為「[來源](ptr/index.html#provenance)」）。
    /// 指標不得用於讀取或寫入其他配置。
    ///
    /// 換句話說，`let z = x.wrapping_offset((y as isize) - (x as isize))` **不會**使 `z`
    /// 等同於 `y`，即使我們假設 `T` 的大小為 `1` 且沒有溢位：`z` 仍然
    /// 與 `x` 所附屬的物件相關聯，除非 `x` 和 `y` 指向同一配置，
    /// 否則解參考它是未定義行為。
    ///
    /// 與 [`offset`] 相比，此方法基本上延遲了必須留在同一配置內的要求：
    /// [`offset`] 在越過物件邊界時立即產生未定義行為；
    /// `wrapping_offset` 會產生指標，但若指標超出其附屬物件的範圍時被解參考，
    /// 仍會導致未定義行為。[`offset`] 可以被更好地最佳化，
    /// 因此在效能敏感的程式碼中更為推薦。
    ///
    /// 延遲檢查只考慮被解參考的指標的值，而不考慮計算最終結果時所使用的中間值。
    /// 例如，`x.wrapping_offset(o).wrapping_offset(o.wrapping_neg())` 永遠與 `x` 相同。
    /// 換句話說，離開配置後再重新進入是允許的。
    ///
    /// [`offset`]: #method.offset
    /// [allocation]: crate::ptr#allocation
    ///
    /// # 範例
    ///
    /// ```
    /// # use std::fmt::Write;
    /// // Iterate using a raw pointer in increments of two elements
    /// let data = [1u8, 2, 3, 4, 5];
    /// let mut ptr: *const u8 = data.as_ptr();
    /// let step = 2;
    /// let end_rounded_up = ptr.wrapping_offset(6);
    ///
    /// let mut out = String::new();
    /// while ptr != end_rounded_up {
    ///     unsafe {
    ///         write!(&mut out, "{}, ", *ptr)?;
    ///     }
    ///     ptr = ptr.wrapping_offset(step);
    /// }
    /// assert_eq!(out.as_str(), "1, 3, 5, ");
    /// # std::fmt::Result::Ok(())
    /// ```
    #[stable(feature = "ptr_wrapping_offset", since = "1.16.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    pub const fn wrapping_offset(self, count: isize) -> *const T
    where
        T: Sized,
    {
        // SAFETY: the `arith_offset` intrinsic has no prerequisites to be called.
        unsafe { intrinsics::arith_offset(self, count) }
    }

    /// 使用環繞算術以位元組為單位為指標加上有符號偏移量。
    ///
    /// `count` 的單位是**位元組**。
    ///
    /// 這純粹是轉型為 `u8` 指標並對其使用 [wrapping_offset][pointer::wrapping_offset]
    /// 的便利方法。請參閱該方法的說明文件。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只會改變資料指標，
    /// 元資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    pub const fn wrapping_byte_offset(self, count: isize) -> Self {
        self.cast::<u8>().wrapping_offset(count).with_metadata_of(self)
    }

    /// 根據遮罩遮蔽指標的位元。
    ///
    /// 這是 `ptr.map_addr(|a| a & mask)` 的便利方法。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只會改變資料指標，
    /// 元資料保持不變。
    ///
    /// ## 範例
    ///
    /// ```
    /// #![feature(ptr_mask)]
    /// let v = 17_u32;
    /// let ptr: *const u32 = &v;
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
    /// // Note that `tagged_ptr` is unaligned, it's UB to read from it.
    /// // To get original pointer `mask` can be used:
    /// let masked_ptr = tagged_ptr.mask(ptr_mask);
    /// assert_eq!(unsafe { *masked_ptr }, 17);
    /// ```
    #[unstable(feature = "ptr_mask", issue = "98290")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[inline(always)]
    pub fn mask(self, mask: usize) -> *const T {
        intrinsics::ptr_mask(self.cast::<()>(), mask).with_metadata_of(self)
    }

    /// 計算同一配置內兩個指標之間的距離。回傳值以 T 為單位：
    /// 以位元組計算的距離除以 `size_of::<T>()`。
    ///
    /// 此方法等同於 `(self as isize - origin as isize) / (size_of::<T>() as isize)`，
    /// 只是它有更多產生未定義行為的機會，換取編譯器更好地理解您的意圖。
    ///
    /// 此方法的主要動機是計算目前以「起始」和「結束」指標表示的 `T` 陣列/切片的 `len`
    /// （「結束」是陣列的「最後一個元素之後」）。
    /// 在這種情況下，`end.offset_from(start)` 可以得到陣列的長度。
    ///
    /// 對於此用例，以下所有安全性要求都可以輕易滿足。
    ///
    /// [`offset`]: #method.offset
    ///
    /// # 安全性
    ///
    /// 若違反以下任何條件，結果為未定義行為：
    ///
    /// * `self` 和 `origin` 必須
    ///
    ///   * 指向相同位址，或
    ///   * 都[衍生自][crate::ptr#provenance]指向同一[配置][allocation]的指標，且
    ///     兩個指標之間的記憶體範圍必須在該物件的範圍內。（見下方範例。）
    ///
    /// * 兩個指標之間以位元組計算的距離必須是 `T` 大小的精確倍數。
    ///
    /// 因此，以數學整數計算（不「環繞」）的指標之間的絕對距離（位元組）
    /// 不能溢位 `isize`。這由範圍內要求和沒有配置可以大於 `isize::MAX` 位元組的事實所隱含。
    ///
    /// 指標必須衍生自同一配置的要求主要是出於 `const` 相容性需要：
    /// 指向*不同*已配置物件的指標之間的距離在編譯時是未知的。
    /// 但是，此要求在執行時也存在，可能被最佳化所利用。
    /// 若您希望計算不保證來自同一配置的指標之間的差異，
    /// 請使用 `(self as isize - origin as isize) / size_of::<T>()`。
    // FIXME: recommend `addr()` instead of `as usize` once that is stable.
    ///
    /// [`add`]: #method.add
    /// [allocation]: crate::ptr#allocation
    ///
    /// # 發生 Panic 的情況
    ///
    /// 若 `T` 是零大小型別（"ZST"），此函式會發生 panic。
    ///
    /// # 範例
    ///
    /// 基本用法：
    ///
    /// ```
    /// let a = [0; 5];
    /// let ptr1: *const i32 = &a[1];
    /// let ptr2: *const i32 = &a[3];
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
    /// let ptr1 = Box::into_raw(Box::new(0u8)) as *const u8;
    /// let ptr2 = Box::into_raw(Box::new(1u8)) as *const u8;
    /// let diff = (ptr2 as isize).wrapping_sub(ptr1 as isize);
    /// // Make ptr2_other an "alias" of ptr2.add(1), but derived from ptr1.
    /// let ptr2_other = (ptr1 as *const u8).wrapping_offset(diff).wrapping_offset(1);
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
    #[inline]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    pub const unsafe fn offset_from(self, origin: *const T) -> isize
    where
        T: Sized,
    {
        let pointee_size = size_of::<T>();
        assert!(0 < pointee_size && pointee_size <= isize::MAX as usize);
        // SAFETY: the caller must uphold the safety contract for `ptr_offset_from`.
        unsafe { intrinsics::ptr_offset_from(self, origin) }
    }

    /// 計算同一配置內兩個指標之間的距離。回傳值以**位元組**為單位。
    ///
    /// 這純粹是轉型為 `u8` 指標並對其使用 [`offset_from`][pointer::offset_from]
    /// 的便利方法。請參閱該方法的說明文件和安全性要求。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只考慮資料指標，
    /// 忽略元資料。
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    pub const unsafe fn byte_offset_from<U: ?Sized>(self, origin: *const U) -> isize {
        // SAFETY: the caller must uphold the safety contract for `offset_from`.
        unsafe { self.cast::<u8>().offset_from(origin.cast::<u8>()) }
    }

    /// 計算同一配置內兩個指標之間的距離，*已知 `self` 大於或等於 `origin`*。
    /// 回傳值以 T 為單位：以位元組計算的距離除以 `size_of::<T>()`。
    ///
    /// 此方法計算與 [`offset_from`](#method.offset_from) 相同的值，
    /// 但附加了偏移量保證為非負的前置條件。此方法等同於
    /// `usize::try_from(self.offset_from(origin)).unwrap_unchecked()`，
    /// 但它向最佳化器提供了稍多的資訊，有時可以讓它在某些後端進行稍好的最佳化。
    ///
    /// 此方法可以視為恢復傳遞給 [`add`](#method.add)（或以相反參數順序傳遞給
    /// [`sub`](#method.sub)）的 `count`。以下所有表達式在其安全性前置條件
    /// 得到滿足的前提下均等價：
    /// ```rust
    /// # unsafe fn blah(ptr: *const i32, origin: *const i32, count: usize) -> bool { unsafe {
    /// ptr.offset_from_unsigned(origin) == count
    /// # &&
    /// origin.add(count) == ptr
    /// # &&
    /// ptr.sub(count) == origin
    /// # } }
    /// ```
    ///
    /// # 安全性
    ///
    /// - 兩個指標之間的距離必須是非負的（`self >= origin`）
    ///
    /// - [`offset_from`](#method.offset_from) 的*所有*安全性條件也適用於此方法；
    ///   請參閱該方法以取得完整詳情。
    ///
    /// 重要的是，儘管此方法的回傳型別能夠表示更大的偏移量，
    /// 仍然*不允許*傳遞差異超過 `isize::MAX` *位元組*的指標。
    /// 因此，此方法的結果將始終小於或等於 `isize::MAX as usize`。
    ///
    /// # 發生 Panic 的情況
    ///
    /// 若 `T` 是零大小型別（"ZST"），此函式會發生 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// let a = [0; 5];
    /// let ptr1: *const i32 = &a[1];
    /// let ptr2: *const i32 = &a[3];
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
    #[stable(feature = "ptr_sub_ptr", since = "1.87.0")]
    #[rustc_const_stable(feature = "const_ptr_sub_ptr", since = "1.87.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn offset_from_unsigned(self, origin: *const T) -> usize
    where
        T: Sized,
    {
        #[rustc_allow_const_fn_unstable(const_eval_select)]
        const fn runtime_ptr_ge(this: *const (), origin: *const ()) -> bool {
            const_eval_select!(
                @capture { this: *const (), origin: *const () } -> bool:
                if const {
                    true
                } else {
                    this >= origin
                }
            )
        }

        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::offset_from_unsigned requires `self >= origin`",
            (
                this: *const () = self as *const (),
                origin: *const () = origin as *const (),
            ) => runtime_ptr_ge(this, origin)
        );

        let pointee_size = size_of::<T>();
        assert!(0 < pointee_size && pointee_size <= isize::MAX as usize);
        // SAFETY: the caller must uphold the safety contract for `ptr_offset_from_unsigned`.
        unsafe { intrinsics::ptr_offset_from_unsigned(self, origin) }
    }

    /// 計算同一配置內兩個指標之間的距離，*已知 `self` 大於或等於 `origin`*。
    /// 回傳值以**位元組**為單位。
    ///
    /// 這純粹是轉型為 `u8` 指標並對其使用 [`offset_from_unsigned`][pointer::offset_from_unsigned]
    /// 的便利方法。請參閱該方法的說明文件和安全性要求。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只考慮資料指標，
    /// 忽略元資料。
    #[stable(feature = "ptr_sub_ptr", since = "1.87.0")]
    #[rustc_const_stable(feature = "const_ptr_sub_ptr", since = "1.87.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn byte_offset_from_unsigned<U: ?Sized>(self, origin: *const U) -> usize {
        // SAFETY: the caller must uphold the safety contract for `offset_from_unsigned`.
        unsafe { self.cast::<u8>().offset_from_unsigned(origin.cast::<u8>()) }
    }

    /// 回傳兩個指標是否保證相等。
    ///
    /// 在執行時，此函式的行為類似 `Some(self == other)`。
    /// 但是，在某些情境中（例如編譯時求值），
    /// 不一定能確定兩個指標的相等性，因此此函式可能為
    /// 後來實際確定相等性的指標虛假地回傳 `None`。
    /// 但當它回傳 `Some` 時，指標的相等性保證是已知的。
    ///
    /// 回傳值可能根據編譯器版本從 `Some` 變為 `None` 或反之，
    /// unsafe 程式碼不得依賴此函式的結果來保證健全性。
    /// 建議僅將此函式用於效能最佳化，
    /// 其中此函式的虛假 `None` 回傳值不影響結果，只影響效能。
    /// 使用此方法使執行時和編譯時程式碼行為不同的後果尚未探討。
    /// 此方法不應用於引入此類差異，在我們對此問題有更好的理解之前
    /// 也不應被穩定化。
    #[unstable(feature = "const_raw_ptr_comparison", issue = "53020")]
    #[rustc_const_unstable(feature = "const_raw_ptr_comparison", issue = "53020")]
    #[inline]
    pub const fn guaranteed_eq(self, other: *const T) -> Option<bool>
    where
        T: Sized,
    {
        match intrinsics::ptr_guaranteed_cmp(self, other) {
            2 => None,
            other => Some(other == 1),
        }
    }

    /// 回傳兩個指標是否保證不相等。
    ///
    /// 在執行時，此函式的行為類似 `Some(self != other)`。
    /// 但是，在某些情境中（例如編譯時求值），
    /// 不一定能確定兩個指標的不相等性，因此此函式可能為
    /// 後來實際確定不相等性的指標虛假地回傳 `None`。
    /// 但當它回傳 `Some` 時，指標的不相等性保證是已知的。
    ///
    /// 回傳值可能根據編譯器版本從 `Some` 變為 `None` 或反之，
    /// unsafe 程式碼不得依賴此函式的結果來保證健全性。
    /// 建議僅將此函式用於效能最佳化，
    /// 其中此函式的虛假 `None` 回傳值不影響結果，只影響效能。
    /// 使用此方法使執行時和編譯時程式碼行為不同的後果尚未探討。
    /// 此方法不應用於引入此類差異，在我們對此問題有更好的理解之前
    /// 也不應被穩定化。
    #[unstable(feature = "const_raw_ptr_comparison", issue = "53020")]
    #[rustc_const_unstable(feature = "const_raw_ptr_comparison", issue = "53020")]
    #[inline]
    pub const fn guaranteed_ne(self, other: *const T) -> Option<bool>
    where
        T: Sized,
    {
        match self.guaranteed_eq(other) {
            None => None,
            Some(eq) => Some(!eq),
        }
    }

    #[doc = include_str!("./docs/add.md")]
    ///
    /// # Examples
    ///
    /// ```
    /// let s: &str = "123";
    /// let ptr: *const u8 = s.as_ptr();
    ///
    /// unsafe {
    ///     assert_eq!(*ptr.add(1), b'2');
    ///     assert_eq!(*ptr.add(2), b'3');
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

    /// 以位元組為單位為指標加上無符號偏移量。
    ///
    /// `count` 的單位是位元組。
    ///
    /// 這純粹是轉型為 `u8` 指標並對其使用 [add][pointer::add] 的便利方法。
    /// 請參閱該方法的說明文件和安全性要求。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只會改變資料指標，
    /// 元資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    #[track_caller]
    pub const unsafe fn byte_add(self, count: usize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `add`.
        unsafe { self.cast::<u8>().add(count).with_metadata_of(self) }
    }

    /// 從指標中減去無符號偏移量。
    ///
    /// 此操作只能向後移動指標（或不移動）。若您需要根據值向前或向後移動，
    /// 則可能需要使用接受有符號偏移量的 [`offset`](#method.offset)。
    ///
    /// `count` 的單位是 T；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # 安全性
    ///
    /// 若違反以下任何條件，結果為未定義行為：
    ///
    /// * 以數學整數計算（不「環繞」）的位元組偏移量 `count * size_of::<T>()` 必須能放入 `isize`。
    ///
    /// * 若計算的偏移量非零，則 `self` 必須[衍生自][crate::ptr#provenance]某個
    ///   [配置][allocation]的指標，且 `self` 與結果之間的整個記憶體範圍必須在
    ///   該配置的範圍內。特別是，此範圍不得「環繞」位址空間的邊緣。
    ///
    /// 配置永遠不能大於 `isize::MAX` 位元組，因此若計算的偏移量保持在配置的範圍內，
    /// 就保證滿足第一個要求。例如，這意味著 `vec.as_ptr().add(vec.len())`（對於 `vec: Vec<T>`）
    /// 永遠是安全的。
    ///
    /// 若這些限制難以滿足，請考慮使用 [`wrapping_sub`]。
    /// 此方法的唯一優勢是它能啟用更積極的編譯器最佳化。
    ///
    /// [`wrapping_sub`]: #method.wrapping_sub
    /// [allocation]: crate::ptr#allocation
    ///
    /// # 範例
    ///
    /// ```
    /// let s: &str = "123";
    ///
    /// unsafe {
    ///     let end: *const u8 = s.as_ptr().add(3);
    ///     assert_eq!(*end.sub(1), b'3');
    ///     assert_eq!(*end.sub(2), b'2');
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

    /// 以位元組為單位從指標中減去無符號偏移量。
    ///
    /// `count` 的單位是位元組。
    ///
    /// 這純粹是轉型為 `u8` 指標並對其使用 [sub][pointer::sub] 的便利方法。
    /// 請參閱該方法的說明文件和安全性要求。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只會改變資料指標，
    /// 元資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    #[track_caller]
    pub const unsafe fn byte_sub(self, count: usize) -> Self {
        // SAFETY: the caller must uphold the safety contract for `sub`.
        unsafe { self.cast::<u8>().sub(count).with_metadata_of(self) }
    }

    /// 使用環繞算術對指標加上無符號偏移量。
    ///
    /// `count` 的單位是 T；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # 安全性
    ///
    /// 此操作本身永遠是安全的，但使用結果指標則不安全。
    ///
    /// 結果指標「記住」`self` 所指向的[配置][allocation]；
    /// 它不得用於讀取或寫入其他配置。
    ///
    /// 換句話說，`let z = x.wrapping_add((y as usize) - (x as usize))` **不會**使 `z`
    /// 等同於 `y`，即使我們假設 `T` 的大小為 `1` 且沒有溢位：`z` 仍然
    /// 與 `x` 所附屬的物件相關聯，除非 `x` 和 `y` 指向同一配置，
    /// 否則解參考它是未定義行為。
    ///
    /// 與 [`add`] 相比，此方法基本上延遲了必須留在同一配置內的要求：
    /// [`add`] 在越過物件邊界時立即產生未定義行為；
    /// `wrapping_add` 會產生指標，但若指標超出其附屬物件的範圍時被解參考，
    /// 仍會導致未定義行為。[`add`] 可以被更好地最佳化，
    /// 因此在效能敏感的程式碼中更為推薦。
    ///
    /// 延遲檢查只考慮被解參考的指標的值，而不考慮計算最終結果時所使用的中間值。
    /// 例如，`x.wrapping_add(o).wrapping_sub(o)` 永遠與 `x` 相同。
    /// 換句話說，離開配置後再重新進入是允許的。
    ///
    /// [`add`]: #method.add
    /// [allocation]: crate::ptr#allocation
    ///
    /// # 範例
    ///
    /// ```
    /// # use std::fmt::Write;
    /// // Iterate using a raw pointer in increments of two elements
    /// let data = [1u8, 2, 3, 4, 5];
    /// let mut ptr: *const u8 = data.as_ptr();
    /// let step = 2;
    /// let end_rounded_up = ptr.wrapping_add(6);
    ///
    /// let mut out = String::new();
    /// while ptr != end_rounded_up {
    ///     unsafe {
    ///         write!(&mut out, "{}, ", *ptr)?;
    ///     }
    ///     ptr = ptr.wrapping_add(step);
    /// }
    /// assert_eq!(out, "1, 3, 5, ");
    /// # std::fmt::Result::Ok(())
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

    /// 使用環繞算術以位元組為單位為指標加上無符號偏移量。
    ///
    /// `count` 的單位是位元組。
    ///
    /// 這純粹是轉型為 `u8` 指標並對其使用 [wrapping_add][pointer::wrapping_add]
    /// 的便利方法。請參閱該方法的說明文件。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只會改變資料指標，
    /// 元資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    pub const fn wrapping_byte_add(self, count: usize) -> Self {
        self.cast::<u8>().wrapping_add(count).with_metadata_of(self)
    }

    /// 使用環繞算術從指標中減去無符號偏移量。
    ///
    /// `count` 的單位是 T；例如，`count` 為 3 代表指標偏移 `3 * size_of::<T>()` 個位元組。
    ///
    /// # 安全性
    ///
    /// 此操作本身永遠是安全的，但使用結果指標則不安全。
    ///
    /// 結果指標「記住」`self` 所指向的[配置][allocation]；
    /// 它不得用於讀取或寫入其他配置。
    ///
    /// 換句話說，`let z = x.wrapping_sub((x as usize) - (y as usize))` **不會**使 `z`
    /// 等同於 `y`，即使我們假設 `T` 的大小為 `1` 且沒有溢位：`z` 仍然
    /// 與 `x` 所附屬的物件相關聯，除非 `x` 和 `y` 指向同一配置，
    /// 否則解參考它是未定義行為。
    ///
    /// 與 [`sub`] 相比，此方法基本上延遲了必須留在同一配置內的要求：
    /// [`sub`] 在越過物件邊界時立即產生未定義行為；
    /// `wrapping_sub` 會產生指標，但若指標超出其附屬物件的範圍時被解參考，
    /// 仍會導致未定義行為。[`sub`] 可以被更好地最佳化，
    /// 因此在效能敏感的程式碼中更為推薦。
    ///
    /// 延遲檢查只考慮被解參考的指標的值，而不考慮計算最終結果時所使用的中間值。
    /// 例如，`x.wrapping_add(o).wrapping_sub(o)` 永遠與 `x` 相同。
    /// 換句話說，離開配置後再重新進入是允許的。
    ///
    /// [`sub`]: #method.sub
    /// [allocation]: crate::ptr#allocation
    ///
    /// # 範例
    ///
    /// ```
    /// # use std::fmt::Write;
    /// // Iterate using a raw pointer in increments of two elements (backwards)
    /// let data = [1u8, 2, 3, 4, 5];
    /// let mut ptr: *const u8 = data.as_ptr();
    /// let start_rounded_down = ptr.wrapping_sub(2);
    /// ptr = ptr.wrapping_add(4);
    /// let step = 2;
    /// let mut out = String::new();
    /// while ptr != start_rounded_down {
    ///     unsafe {
    ///         write!(&mut out, "{}, ", *ptr)?;
    ///     }
    ///     ptr = ptr.wrapping_sub(step);
    /// }
    /// assert_eq!(out, "5, 3, 1, ");
    /// # std::fmt::Result::Ok(())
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

    /// 使用環繞算術以位元組為單位從指標中減去無符號偏移量。
    ///
    /// `count` 的單位是位元組。
    ///
    /// 這純粹是轉型為 `u8` 指標並對其使用 [wrapping_sub][pointer::wrapping_sub]
    /// 的便利方法。請參閱該方法的說明文件。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只會改變資料指標，
    /// 元資料保持不變。
    #[must_use]
    #[inline(always)]
    #[stable(feature = "pointer_byte_offsets", since = "1.75.0")]
    #[rustc_const_stable(feature = "const_pointer_byte_offsets", since = "1.75.0")]
    pub const fn wrapping_byte_sub(self, count: usize) -> Self {
        self.cast::<u8>().wrapping_sub(count).with_metadata_of(self)
    }

    /// 從 `self` 讀取值而不移動它。這使 `self` 中的記憶體保持不變。
    ///
    /// 請參閱 [`ptr::read`] 以了解安全性問題和範例。
    ///
    /// [`ptr::read`]: crate::ptr::read()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_ptr_read", since = "1.71.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn read(self) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `read`.
        unsafe { read(self) }
    }

    /// 對 `self` 的值執行揮發性讀取而不移動它。這使 `self` 中的記憶體保持不變。
    ///
    /// 揮發性操作旨在對 I/O 記憶體進行操作，並保證不會被編譯器
    /// 在其他揮發性操作之間省略或重新排序。
    ///
    /// 請參閱 [`ptr::read_volatile`] 以了解安全性問題和範例。
    ///
    /// [`ptr::read_volatile`]: crate::ptr::read_volatile()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline]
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
    /// 與 `read` 不同，指標可以是未對齊的。
    ///
    /// 請參閱 [`ptr::read_unaligned`] 以了解安全性問題和範例。
    ///
    /// [`ptr::read_unaligned`]: crate::ptr::read_unaligned()
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[rustc_const_stable(feature = "const_ptr_read", since = "1.71.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn read_unaligned(self) -> T
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `read_unaligned`.
        unsafe { read_unaligned(self) }
    }

    /// 從 `self` 複製 `count * size_of::<T>()` 個位元組到 `dest`。
    /// 來源和目標可能重疊。
    ///
    /// 注意：此方法具有與 [`ptr::copy`] *相同*的參數順序。
    ///
    /// 請參閱 [`ptr::copy`] 以了解安全性問題和範例。
    ///
    /// [`ptr::copy`]: crate::ptr::copy()
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn copy_to(self, dest: *mut T, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy`.
        unsafe { copy(self, dest, count) }
    }

    /// 從 `self` 複製 `count * size_of::<T>()` 個位元組到 `dest`。
    /// 來源和目標**不得**重疊。
    ///
    /// 注意：此方法具有與 [`ptr::copy_nonoverlapping`] *相同*的參數順序。
    ///
    /// 請參閱 [`ptr::copy_nonoverlapping`] 以了解安全性問題和範例。
    ///
    /// [`ptr::copy_nonoverlapping`]: crate::ptr::copy_nonoverlapping()
    #[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[inline]
    #[track_caller]
    pub const unsafe fn copy_to_nonoverlapping(self, dest: *mut T, count: usize)
    where
        T: Sized,
    {
        // SAFETY: the caller must uphold the safety contract for `copy_nonoverlapping`.
        unsafe { copy_nonoverlapping(self, dest, count) }
    }

    /// 計算需要套用到指標以使其對齊 `align` 的偏移量。
    ///
    /// 若無法對齊指標，實作會回傳 `usize::MAX`。
    ///
    /// 偏移量以 `T` 元素的數量表示，而非位元組。回傳的值可以與 `wrapping_add` 方法一起使用。
    ///
    /// 完全不保證偏移指標不會溢位或超出指標所指向的配置。
    /// 呼叫者有責任確保回傳的偏移量在對齊以外的所有方面都是正確的。
    ///
    /// # 發生 Panic 的情況
    ///
    /// 若 `align` 不是 2 的冪次方，函式會發生 panic。
    ///
    /// # 範例
    ///
    /// 將相鄰的 `u8` 存取為 `u16`
    ///
    /// ```
    /// # unsafe {
    /// let x = [5_u8, 6, 7, 8, 9];
    /// let ptr = x.as_ptr();
    /// let offset = ptr.align_offset(align_of::<u16>());
    ///
    /// if offset < x.len() - 1 {
    ///     let u16_ptr = ptr.add(offset).cast::<u16>();
    ///     assert!(*u16_ptr == u16::from_ne_bytes([5, 6]) || *u16_ptr == u16::from_ne_bytes([6, 7]));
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
            intrinsics::miri_promise_symbolic_alignment(self.wrapping_add(ret).cast(), align);
        }

        ret
    }

    /// 回傳指標是否對 `T` 正確對齊。
    ///
    /// # 範例
    ///
    /// ```
    /// // On some platforms, the alignment of i32 is less than 4.
    /// #[repr(align(4))]
    /// struct AlignedI32(i32);
    ///
    /// let data = AlignedI32(42);
    /// let ptr = &data as *const AlignedI32;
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

    /// 回傳指標是否對齊到 `align`。
    ///
    /// 對於非 `Sized` 的被指向型別，此操作只考慮資料指標，
    /// 忽略元資料。
    ///
    /// # 發生 Panic 的情況
    ///
    /// 若 `align` 不是 2 的冪次方（包含 0），函式會發生 panic。
    ///
    /// # 範例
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

impl<T> *const T {
    /// 從某型別轉型為其可能未初始化的版本。
    #[must_use]
    #[inline(always)]
    #[unstable(feature = "cast_maybe_uninit", issue = "145036")]
    pub const fn cast_uninit(self) -> *const MaybeUninit<T> {
        self as _
    }
}
impl<T> *const MaybeUninit<T> {
    /// 從可能未初始化的型別轉型為其已初始化的版本。
    ///
    /// 此操作永遠是安全的，因為未定義行為只有在指標在初始化前被讀取時才會發生。
    #[must_use]
    #[inline(always)]
    #[unstable(feature = "cast_maybe_uninit", issue = "145036")]
    pub const fn cast_init(self) -> *const T {
        self as _
    }
}

impl<T> *const [T] {
    /// 回傳原始切片的長度。
    ///
    /// 回傳值是**元素**的數量，而非位元組數量。
    ///
    /// 此函式是安全的，即使由於指標為空或未對齊而無法將原始切片轉型為切片參考時也是如此。
    ///
    /// # 範例
    ///
    /// ```rust
    /// use std::ptr;
    ///
    /// let slice: *const [i8] = ptr::slice_from_raw_parts(ptr::null(), 3);
    /// assert_eq!(slice.len(), 3);
    /// ```
    #[inline]
    #[stable(feature = "slice_ptr_len", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_ptr_len", since = "1.79.0")]
    pub const fn len(self) -> usize {
        metadata(self)
    }

    /// 若原始切片的長度為 0 則回傳 `true`。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::ptr;
    ///
    /// let slice: *const [i8] = ptr::slice_from_raw_parts(ptr::null(), 3);
    /// assert!(!slice.is_empty());
    /// ```
    #[inline(always)]
    #[stable(feature = "slice_ptr_len", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_ptr_len", since = "1.79.0")]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// 回傳指向切片緩衝區的原始指標。
    ///
    /// 這等同於將 `self` 轉型為 `*const T`，但更具型別安全性。
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(slice_ptr_get)]
    /// use std::ptr;
    ///
    /// let slice: *const [i8] = ptr::slice_from_raw_parts(ptr::null(), 3);
    /// assert_eq!(slice.as_ptr(), ptr::null());
    /// ```
    #[inline]
    #[unstable(feature = "slice_ptr_get", issue = "74265")]
    pub const fn as_ptr(self) -> *const T {
        self as *const T
    }

    /// 取得指向底層陣列的原始指標。
    ///
    /// 若 `N` 不完全等於 `self` 的長度，則此方法回傳 `None`。
    #[stable(feature = "core_slice_as_array", since = "1.93.0")]
    #[rustc_const_stable(feature = "core_slice_as_array", since = "1.93.0")]
    #[inline]
    #[must_use]
    pub const fn as_array<const N: usize>(self) -> Option<*const [T; N]> {
        if self.len() == N {
            let me = self.as_ptr() as *const [T; N];
            Some(me)
        } else {
            None
        }
    }

    /// 回傳指向元素或子切片的原始指標，不進行邊界檢查。
    ///
    /// 以超出邊界的索引呼叫此方法，或當 `self` 不可解參考時，
    /// 即使不使用結果指標，也是*[未定義行為][undefined behavior]*。
    ///
    /// [undefined behavior]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(slice_ptr_get)]
    ///
    /// let x = &[1, 2, 4] as *const [i32];
    ///
    /// unsafe {
    ///     assert_eq!(x.get_unchecked(1), x.as_ptr().add(1));
    /// }
    /// ```
    #[unstable(feature = "slice_ptr_get", issue = "74265")]
    #[rustc_const_unstable(feature = "const_index", issue = "143775")]
    #[inline]
    pub const unsafe fn get_unchecked<I>(self, index: I) -> *const I::Output
    where
        I: [const] SliceIndex<[T]>,
    {
        // SAFETY: the caller ensures that `self` is dereferenceable and `index` in-bounds.
        unsafe { index.get_unchecked(self) }
    }

    #[doc = include_str!("docs/as_uninit_slice.md")]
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
}

impl<T> *const T {
    /// 從指向 `T` 的指標轉型為指向 `[T; N]` 的指標。
    #[inline]
    #[unstable(feature = "ptr_cast_array", issue = "144514")]
    pub const fn cast_array<const N: usize>(self) -> *const [T; N] {
        self.cast()
    }
}

impl<T, const N: usize> *const [T; N] {
    /// 回傳指向陣列緩衝區的原始指標。
    ///
    /// 這等同於將 `self` 轉型為 `*const T`，但更具型別安全性。
    ///
    /// # 範例
    ///
    /// ```rust
    /// #![feature(array_ptr_get)]
    /// use std::ptr;
    ///
    /// let arr: *const [i8; 3] = ptr::null();
    /// assert_eq!(arr.as_ptr(), ptr::null());
    /// ```
    #[inline]
    #[unstable(feature = "array_ptr_get", issue = "119834")]
    pub const fn as_ptr(self) -> *const T {
        self as *const T
    }

    /// 回傳包含整個陣列的切片的原始指標。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(array_ptr_get)]
    ///
    /// let arr: *const [i32; 3] = &[1, 2, 4] as *const [i32; 3];
    /// let slice: *const [i32] = arr.as_slice();
    /// assert_eq!(slice.len(), 3);
    /// ```
    #[inline]
    #[unstable(feature = "array_ptr_get", issue = "119834")]
    pub const fn as_slice(self) -> *const [T] {
        self
    }
}

/// 指標相等性是依位址比較，由 [`<*const T>::addr`](pointer::addr) 方法產生。
#[stable(feature = "rust1", since = "1.0.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<T: PointeeSized> PartialEq for *const T {
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn eq(&self, other: &*const T) -> bool {
        *self == *other
    }
}

/// 指標相等性是一種等價關係。
#[stable(feature = "rust1", since = "1.0.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<T: PointeeSized> Eq for *const T {}

/// 指標比較是依位址比較，由 `[`<*const T>::addr`](pointer::addr)` 方法產生。
#[stable(feature = "rust1", since = "1.0.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<T: PointeeSized> Ord for *const T {
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn cmp(&self, other: &*const T) -> Ordering {
        if self < other {
            Less
        } else if self == other {
            Equal
        } else {
            Greater
        }
    }
}

/// 指標比較是依位址比較，由 `[`<*const T>::addr`](pointer::addr)` 方法產生。
#[stable(feature = "rust1", since = "1.0.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<T: PointeeSized> PartialOrd for *const T {
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn partial_cmp(&self, other: &*const T) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn lt(&self, other: &*const T) -> bool {
        *self < *other
    }

    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn le(&self, other: &*const T) -> bool {
        *self <= *other
    }

    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn gt(&self, other: &*const T) -> bool {
        *self > *other
    }

    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    fn ge(&self, other: &*const T) -> bool {
        *self >= *other
    }
}

#[stable(feature = "raw_ptr_default", since = "1.88.0")]
impl<T: ?Sized + Thin> Default for *const T {
    /// 回傳 [`null()`][crate::ptr::null] 的預設值。
    fn default() -> Self {
        crate::ptr::null()
    }
}
