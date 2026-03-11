#![allow(unused)]

use fortanix_sgx_abi::*;

use super::super::mem::{is_enclave_range, is_user_range};
use crate::arch::asm;
use crate::cell::UnsafeCell;
use crate::convert::TryInto;
use crate::mem::{self, ManuallyDrop, MaybeUninit};
use crate::ops::{CoerceUnsized, Deref, DerefMut, Index, IndexMut};
use crate::pin::PinCoerceUnsized;
use crate::ptr::{self, NonNull};
use crate::slice::SliceIndex;
use crate::{cmp, intrinsics, slice};

/// 可以安全地從使用者空間讀取或寫入的型別。
///
/// 關於讀取和寫入的具體要求（非完整列表）：
/// * **型別為 `Copy`**（因此也不實作 `Drop`）。從使用者空間複製資料時會建立副本，
///   解構子不會被呼叫。
/// * **沒有參照或 Rust 風格的擁有指標**（`Vec`、`Arc` 等）。從使用者空間讀取時，
///   不得建立指向 enclave 記憶體的參照。此外，只有 enclave 記憶體才被 Rust
///   編譯器的靜態分析所管理。從使用者空間讀取時，無法保證值正確符合型別的期望。
///   寫入使用者空間時，出於機密性考量，不得洩漏 enclave 記憶體中資料的記憶體位址。
///   基於相同原因，`User` 和 `UserRef` 也不允許使用。
/// * **沒有胖指標。** 從使用者空間讀取時，大小或虛表指標可能被程式碼自動解讀並使用。
///   寫入使用者空間時，出於機密性考量，不得洩漏 enclave 記憶體中資料的記憶體位址
///   （例如虛表指標）。
///
/// 關於從使用者空間讀取的具體要求（非完整列表）：
/// * **此型別的任何位元模式均有效**（沒有 `enum`）。無法保證值正確符合型別的期望，
///   因此此型別的任何值都必須有效。
///
/// 關於寫入使用者空間的具體要求（非完整列表）：
/// * **沒有指向 enclave 記憶體的指標。** 出於機密性考量，不得洩漏 enclave
///   記憶體中資料的記憶體位址。
/// * **沒有內部填充。** 填充位元組可能包含先前初始化的、儲存在該記憶體位置的機密資料，
///   出於機密性考量不得洩漏。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub unsafe trait UserSafeSized: Copy + Sized {}

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl UserSafeSized for u8 {}
#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T> UserSafeSized for FifoDescriptor<T> {}
#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl UserSafeSized for ByteBuffer {}
#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl UserSafeSized for Usercall {}
#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl UserSafeSized for Return {}
#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl UserSafeSized for Cancel {}
#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T: UserSafeSized> UserSafeSized for [T; 2] {}

/// 可在記憶體中以一個或多個 `UserSafeSized` 表示的型別。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub unsafe trait UserSafe {
    /// 等同於 `align_of::<Self>`。
    fn align_of() -> usize;

    /// 根據使用者空間中的記憶體範圍建構一個指向 `Self` 的指標。
    ///
    /// 注意：此函式接受的是大小（size），而非長度（length）！
    ///
    /// # 安全性
    ///
    /// 呼叫者必須確保記憶體範圍在使用者記憶體中、大小正確、對齊正確，
    /// 且指向正確的型別。
    unsafe fn from_raw_sized_unchecked(ptr: *mut u8, size: usize) -> *mut Self;

    /// 根據記憶體範圍建構一個指向 `Self` 的指標。
    ///
    /// 注意：此函式接受的是大小（size），而非長度（length）！
    ///
    /// # 安全性
    ///
    /// 呼叫者必須確保記憶體範圍指向正確的型別。
    ///
    /// # Panics
    ///
    /// 在以下情況下此函式會 panic：
    ///
    /// * 指標未對齊。
    /// * 指標為 null。
    /// * 所指向的範圍不在位址空間內。
    /// * 所指向的範圍不在使用者記憶體中。
    unsafe fn from_raw_sized(ptr: *mut u8, size: usize) -> NonNull<Self> {
        assert!(ptr.wrapping_add(size) >= ptr);
        // SAFETY: The caller has guaranteed the pointer is valid
        let ret = unsafe { Self::from_raw_sized_unchecked(ptr, size) };
        unsafe {
            Self::check_ptr(ret);
            NonNull::new_unchecked(ret as _)
        }
    }

    /// 檢查指標是否可能指向使用者記憶體中的 `Self`。
    ///
    /// # 安全性
    ///
    /// 呼叫者必須確保記憶體範圍指向正確的型別以及正確的長度（若為切片）。
    ///
    /// # Panics
    ///
    /// 在以下情況下此函式會 panic：
    ///
    /// * 指標未對齊。
    /// * 指標為 null。
    /// * 所指向的範圍不在使用者記憶體中。
    unsafe fn check_ptr(ptr: *const Self) {
        let is_aligned = |p: *const u8| -> bool { p.is_aligned_to(Self::align_of()) };

        assert!(is_aligned(ptr as *const u8));
        assert!(is_user_range(ptr as _, size_of_val(unsafe { &*ptr })));
        assert!(!ptr.is_null());
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T: UserSafeSized> UserSafe for T {
    fn align_of() -> usize {
        align_of::<T>()
    }

    unsafe fn from_raw_sized_unchecked(ptr: *mut u8, size: usize) -> *mut Self {
        assert_eq!(size, size_of::<T>());
        ptr as _
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T: UserSafeSized> UserSafe for [T] {
    fn align_of() -> usize {
        align_of::<T>()
    }

    /// # Panics
    ///
    /// 在以下情況下此函式會 panic：
    ///
    /// * 元素大小不是 size 的因數
    unsafe fn from_raw_sized_unchecked(ptr: *mut u8, size: usize) -> *mut Self {
        let elem_size = size_of::<T>();
        assert_eq!(size % elem_size, 0);
        let len = size / elem_size;
        ptr::slice_from_raw_parts_mut(ptr as _, len)
    }
}

/// 對使用者空間記憶體中某型別的參照。`&UserRef<T>` 等同於 enclave 記憶體中的 `&T`。
/// 對記憶體的存取只允許透過複製來進行，以避免 TOCTTOU 問題。複製後，程式碼應確保在
/// 使用前完整檢查該值。
///
/// 也可以取得可變參照 `&mut UserRef<T>`。與一般的可變參照不同，這些參照並非獨佔的。
/// 使用者空間可以隨時寫入底層記憶體，因此無法假設所指向的記憶體是唯一借用的。
/// 兩種不同的參照型別僅用於表示意圖：可變參照用於寫入使用者記憶體，
/// 不可變參照用於從使用者記憶體讀取。
#[unstable(feature = "sgx_platform", issue = "56975")]
#[repr(transparent)]
pub struct UserRef<T: ?Sized>(UnsafeCell<T>);
/// 使用者空間記憶體中的擁有型別。`User<T>` 等同於 enclave 記憶體中的 `Box<T>`。
/// 對記憶體的存取只允許透過複製來進行，以避免 TOCTTOU 問題。當值被丟棄時，
/// 使用者記憶體將被釋放。複製後，程式碼應確保在使用前完整檢查該值。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub struct User<T: UserSafe + ?Sized>(NonNull<UserRef<T>>);

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T: UserSafeSized> Send for User<T> {}

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T: UserSafeSized> Send for User<[T]> {}

trait NewUserRef<T: ?Sized> {
    unsafe fn new_userref(v: T) -> Self;
}

impl<T: ?Sized> NewUserRef<*mut T> for NonNull<UserRef<T>> {
    unsafe fn new_userref(v: *mut T) -> Self {
        // SAFETY: The caller has guaranteed the pointer is valid
        unsafe { NonNull::new_unchecked(v as _) }
    }
}

impl<T: ?Sized> NewUserRef<NonNull<T>> for NonNull<UserRef<T>> {
    unsafe fn new_userref(v: NonNull<T>) -> Self {
        // SAFETY: The caller has guaranteed the pointer is valid
        unsafe { NonNull::new_userref(v.as_ptr()) }
    }
}

/// 可作為從使用者空間安全複製目的地的型別。
///
/// # 安全性
///
/// 要求 `T` 和 `Self` 具有相同的記憶體佈局。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub unsafe trait UserSafeCopyDestination<T: ?Sized> {
    /// 回傳用於寫入值的指標。
    fn as_mut_ptr(&mut self) -> *mut T;
}

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T> UserSafeCopyDestination<T> for T {
    fn as_mut_ptr(&mut self) -> *mut T {
        self as _
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T> UserSafeCopyDestination<[T]> for [T] {
    fn as_mut_ptr(&mut self) -> *mut [T] {
        self as _
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T> UserSafeCopyDestination<T> for MaybeUninit<T> {
    fn as_mut_ptr(&mut self) -> *mut T {
        self as *mut Self as _
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
unsafe impl<T> UserSafeCopyDestination<[T]> for [MaybeUninit<T>] {
    fn as_mut_ptr(&mut self) -> *mut [T] {
        self as *mut Self as _
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T: ?Sized> User<T>
where
    T: UserSafe,
{
    // This function returns memory that is practically uninitialized, but is
    // not considered "unspecified" or "undefined" for purposes of an
    // optimizing compiler. This is achieved by returning a pointer from
    // from outside as obtained by `super::alloc`.
    fn new_uninit_bytes(size: usize) -> Self {
        unsafe {
            // Mustn't call alloc with size 0.
            let ptr = if size > 0 {
                // `copy_to_userspace` is more efficient when data is 8-byte aligned
                let alignment = cmp::max(T::align_of(), 8);
                rtunwrap!(Ok, super::alloc(size, alignment)) as _
            } else {
                T::align_of() as _ // dangling pointer ok for size 0
            };
            if let Ok(v) = crate::panic::catch_unwind(|| T::from_raw_sized(ptr, size)) {
                User(NonNull::new_userref(v))
            } else {
                rtabort!("Got invalid pointer from alloc() usercall")
            }
        }
    }

    /// 將 `val` 複製到使用者記憶體中新配置的空間。
    pub fn new_from_enclave(val: &T) -> Self {
        unsafe {
            let mut user = Self::new_uninit_bytes(size_of_val(val));
            user.copy_from_enclave(val);
            user
        }
    }

    /// 從原始指標建立擁有的 `User<T>`。
    ///
    /// # 安全性
    /// 呼叫者必須確保 `ptr` 指向 `T`，可以用 `free` usercall 和 `T` 的對齊方式釋放，
    /// 且是唯一擁有的。
    ///
    /// # Panics
    /// 在以下情況下此函式會 panic：
    ///
    /// * 指標未對齊
    /// * 指標為 null
    /// * 所指向的範圍不在使用者記憶體中
    pub unsafe fn from_raw(ptr: *mut T) -> Self {
        // SAFETY: the caller must uphold the safety contract for `from_raw`.
        unsafe { T::check_ptr(ptr) };
        User(unsafe { NonNull::new_userref(ptr) })
    }

    /// 將此值轉換為原始指標。該值將不再自動被釋放。
    pub fn into_raw(self) -> *mut T {
        ManuallyDrop::new(self).0.as_ptr() as _
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T> User<T>
where
    T: UserSafe,
{
    /// 在使用者記憶體中配置 `T` 的空間。
    pub fn uninitialized() -> Self {
        Self::new_uninit_bytes(size_of::<T>())
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T> User<[T]>
where
    [T]: UserSafe,
{
    /// 在使用者記憶體中配置包含 `n` 個元素的 `[T]` 的空間。
    pub fn uninitialized(n: usize) -> Self {
        Self::new_uninit_bytes(n * size_of::<T>())
    }

    /// 從原始瘦指標和切片長度建立擁有的 `User<[T]>`。
    ///
    /// # 安全性
    /// 呼叫者必須確保 `ptr` 指向 `len` 個 `T` 元素，可以用 `free` usercall 和 `T`
    /// 的對齊方式釋放，且是唯一擁有的。
    ///
    /// # Panics
    /// 在以下情況下此函式會 panic：
    ///
    /// * 指標未對齊
    /// * 指標為 null
    /// * 所指向的範圍不在位址空間內
    /// * 所指向的範圍不在使用者記憶體中
    pub unsafe fn from_raw_parts(ptr: *mut T, len: usize) -> Self {
        User(unsafe { NonNull::new_userref(<[T]>::from_raw_sized(ptr as _, len * size_of::<T>())) })
    }
}

/// 將切片 `(ptr, len)` 分割為三個部分，其中中間部分對齊到 `u64`。
///
/// 回傳值 `(prefix_len, mid_len, suffix_len)` 加起來等於 `len`。
/// 回傳值使得記憶體區域 `(ptr + prefix_len, mid_len)` 是最大可能的區域，
/// 其中 `ptr + prefix_len` 對齊到 `u64`，且 `mid_len` 是 `u64` 位元組大小的倍數。
/// 這表示 `prefix_len` 和 `suffix_len` 保證小於 `u64` 的位元組大小，
/// 且 `(ptr, prefix_len)` 和 `(ptr + prefix_len + mid_len, suffix_len)` 不跨越對齊邊界。
// Standard Rust functions such as `<[u8]>::align_to::<u64>` and
// `<*const u8>::align_offset` aren't _guaranteed_ to compute the largest
// possible middle region, and as such can't be used.
fn u64_align_to_guaranteed(ptr: *const u8, mut len: usize) -> (usize, usize, usize) {
    const QWORD_SIZE: usize = size_of::<u64>();

    let offset = ptr as usize % QWORD_SIZE;

    let prefix_len = if intrinsics::unlikely(offset > 0) { QWORD_SIZE - offset } else { 0 };

    len = match len.checked_sub(prefix_len) {
        Some(remaining_len) => remaining_len,
        None => return (len, 0, 0),
    };

    let suffix_len = len % QWORD_SIZE;
    len -= suffix_len;

    (prefix_len, len, suffix_len)
}

unsafe fn copy_quadwords(src: *const u8, dst: *mut u8, len: usize) {
    unsafe {
        asm!(
            "rep movsq (%rsi), (%rdi)",
            inout("rcx") len / 8 => _,
            inout("rdi") dst => _,
            inout("rsi") src => _,
            options(att_syntax, nostack, preserves_flags)
        );
    }
}

/// 將 `len` 個位元組的資料從 enclave 指標 `src` 複製到使用者空間 `dst`
///
/// 此函式透過確保所有對不可信記憶體的寫入滿足以下條件之一來緩解過時資料漏洞：
///  - 在 VERW 指令之前，並在 MFENCE; LFENCE 指令序列之後
///  - 或是以 8 位元組的倍數進行，且對齊到 8 位元組邊界
///
/// # Panics
/// 在以下情況下此函式會 panic：
///
/// * `src` 指標為 null
/// * `dst` 指標為 null
/// * `src` 記憶體範圍不在 enclave 記憶體中
/// * `dst` 記憶體範圍不在使用者記憶體中
///
/// # References
///  - https://www.intel.com/content/www/us/en/security-center/advisory/intel-sa-00615.html
///  - https://www.intel.com/content/www/us/en/developer/articles/technical/software-security-guidance/technical-documentation/processor-mmio-stale-data-vulnerabilities.html#inpage-nav-3-2-2
pub(crate) unsafe fn copy_to_userspace(src: *const u8, dst: *mut u8, len: usize) {
    /// 類似 `ptr::copy(src, dst, len)`，但使用 Intel 建議的非對齊寫入指令序列。
    unsafe fn write_bytewise_to_userspace(src: *const u8, dst: *mut u8, len: usize) {
        if intrinsics::likely(len == 0) {
            return;
        }

        unsafe {
            let mut seg_sel: u16 = 0;
            for off in 0..len {
                asm!("
                    mov %ds, ({seg_sel})
                    verw ({seg_sel})
                    movb {val}, ({dst})
                    mfence
                    lfence
                    ",
                    val = in(reg_byte) *src.add(off),
                    dst = in(reg) dst.add(off),
                    seg_sel = in(reg) &mut seg_sel,
                    options(nostack, att_syntax)
                );
            }
        }
    }

    assert!(!src.is_null());
    assert!(!dst.is_null());
    assert!(is_enclave_range(src, len));
    assert!(is_user_range(dst, len));
    assert!(len < isize::MAX as usize);
    assert!(!src.addr().overflowing_add(len).1);
    assert!(!dst.addr().overflowing_add(len).1);

    unsafe {
        let (len1, len2, len3) = u64_align_to_guaranteed(dst, len);
        let (src1, dst1) = (src, dst);
        let (src2, dst2) = (src1.add(len1), dst1.add(len1));
        let (src3, dst3) = (src2.add(len2), dst2.add(len2));

        write_bytewise_to_userspace(src1, dst1, len1);
        copy_quadwords(src2, dst2, len2);
        write_bytewise_to_userspace(src3, dst3, len3);
    }
}

/// 將 `len` 個位元組的資料從使用者空間指標 `src` 複製到 enclave 指標 `dst`
///
/// 此函式透過確保所有從不可信記憶體的讀取都是 8 位元組對齊來緩解 AEPIC 洩漏漏洞
///
/// # Panics
/// 在以下情況下此函式會 panic：
///
/// * `src` 指標為 null
/// * `dst` 指標為 null
/// * `src` 記憶體範圍不在使用者記憶體中
/// * `dst` 記憶體範圍不在 enclave 記憶體中
///
/// # References
///  - https://www.intel.com/content/www/us/en/security-center/advisory/intel-sa-00657.html
///  - https://www.intel.com/content/www/us/en/developer/articles/technical/software-security-guidance/advisory-guidance/stale-data-read-from-xapic.html
pub(crate) unsafe fn copy_from_userspace(src: *const u8, dst: *mut u8, len: usize) {
    /// 類似 `ptr::copy(src, dst, len)`，但只使用 u64 對齊的讀取。
    ///
    /// # 安全性
    /// 來源記憶體區域不得跨越對齊邊界。
    unsafe fn read_misaligned_from_userspace(src: *const u8, dst: *mut u8, len: usize) {
        if intrinsics::likely(len == 0) {
            return;
        }

        unsafe {
            let offset: usize;
            let data: u64;
            // doing a memory read that's potentially out of bounds for `src`,
            // this isn't supported by Rust, so have to use assembly
            asm!("
                movl {src:e}, {offset:e}
                andl $7, {offset:e}
                andq $-8, {src}
                movq ({src}), {dst}
                ",
                src = inout(reg) src => _,
                offset = out(reg) offset,
                dst = out(reg) data,
                options(nostack, att_syntax, readonly, pure)
            );
            let data = data.to_le_bytes();
            ptr::copy_nonoverlapping(data.as_ptr().add(offset), dst, len);
        }
    }

    assert!(!src.is_null());
    assert!(!dst.is_null());
    assert!(is_user_range(src, len));
    assert!(is_enclave_range(dst, len));
    assert!(len < isize::MAX as usize);
    assert!(!(src as usize).overflowing_add(len).1);
    assert!(!(dst as usize).overflowing_add(len).1);

    unsafe {
        let (len1, len2, len3) = u64_align_to_guaranteed(src, len);
        let (src1, dst1) = (src, dst);
        let (src2, dst2) = (src1.add(len1), dst1.add(len1));
        let (src3, dst3) = (src2.add(len2), dst2.add(len2));

        read_misaligned_from_userspace(src1, dst1, len1);
        copy_quadwords(src2, dst2, len2);
        read_misaligned_from_userspace(src3, dst3, len3);
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T: ?Sized> UserRef<T>
where
    T: UserSafe,
{
    /// 從原始指標建立 `&UserRef<[T]>`。
    ///
    /// # 安全性
    /// 呼叫者必須確保 `ptr` 指向 `T`。
    ///
    /// # Panics
    /// 在以下情況下此函式會 panic：
    ///
    /// * 指標未對齊
    /// * 指標為 null
    /// * 所指向的範圍不在使用者記憶體中
    pub unsafe fn from_ptr<'a>(ptr: *const T) -> &'a Self {
        // SAFETY: The caller must uphold the safety contract for `from_ptr`.
        unsafe { T::check_ptr(ptr) };
        unsafe { &*(ptr as *const Self) }
    }

    /// 從原始指標建立 `&mut UserRef<[T]>`。關於 `&mut UserRef<T>` 的細節，
    /// 請參閱結構體文件。
    ///
    /// # 安全性
    /// 呼叫者必須確保 `ptr` 指向 `T`。
    ///
    /// # Panics
    /// 在以下情況下此函式會 panic：
    ///
    /// * 指標未對齊
    /// * 指標為 null
    /// * 所指向的範圍不在使用者記憶體中
    pub unsafe fn from_mut_ptr<'a>(ptr: *mut T) -> &'a mut Self {
        // SAFETY: The caller must uphold the safety contract for `from_mut_ptr`.
        unsafe { T::check_ptr(ptr) };
        unsafe { &mut *(ptr as *mut Self) }
    }

    /// 將 `val` 複製到使用者記憶體。
    ///
    /// # Panics
    /// 如果目的地與來源大小不同，此函式會 panic。這可能發生在動態大小型別（如切片）中。
    pub fn copy_from_enclave(&mut self, val: &T) {
        unsafe {
            assert_eq!(size_of_val(val), size_of_val(&*self.0.get()));
            copy_to_userspace(
                val as *const T as *const u8,
                self.0.get() as *mut T as *mut u8,
                size_of_val(val),
            );
        }
    }

    /// 從使用者記憶體複製值並放入 `dest`。
    ///
    /// # Panics
    /// 如果目的地與來源大小不同，此函式會 panic。這可能發生在動態大小型別（如切片）中。
    pub fn copy_to_enclave<U: ?Sized + UserSafeCopyDestination<T>>(&self, dest: &mut U) {
        unsafe {
            assert_eq!(size_of_val(dest), size_of_val(&*self.0.get()));
            copy_from_userspace(
                self.0.get() as *const T as *const u8,
                dest.as_mut_ptr() as *mut u8,
                size_of_val(dest),
            );
        }
    }

    /// 從此參照取得原始指標。
    pub fn as_raw_ptr(&self) -> *const T {
        self as *const _ as _
    }

    /// 從此參照取得原始指標。
    pub fn as_raw_mut_ptr(&mut self) -> *mut T {
        self as *mut _ as _
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T> UserRef<T>
where
    T: UserSafe,
{
    /// 將使用者記憶體中的值複製到 enclave 記憶體。
    pub fn to_enclave(&self) -> T {
        unsafe {
            let mut data = mem::MaybeUninit::uninit();
            copy_from_userspace(self.0.get() as _, data.as_mut_ptr() as _, size_of::<T>());
            data.assume_init()
        }
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T> UserRef<[T]>
where
    [T]: UserSafe,
{
    /// 從原始瘦指標和切片長度建立 `&UserRef<[T]>`。
    ///
    /// # 安全性
    /// 呼叫者必須確保 `ptr` 指向 `n` 個 `T` 元素。
    ///
    /// # Panics
    /// 在以下情況下此函式會 panic：
    ///
    /// * 指標未對齊
    /// * 指標為 null
    /// * 所指向的範圍不在位址空間內
    /// * 所指向的範圍不在使用者記憶體中
    pub unsafe fn from_raw_parts<'a>(ptr: *const T, len: usize) -> &'a Self {
        // SAFETY: The caller must uphold the safety contract for `from_raw_parts`.
        unsafe { &*(<[T]>::from_raw_sized(ptr as _, len * size_of::<T>()).as_ptr() as *const Self) }
    }

    /// 從原始瘦指標和切片長度建立 `&mut UserRef<[T]>`。關於 `&mut UserRef<T>` 的細節，
    /// 請參閱結構體文件。
    ///
    /// # 安全性
    /// 呼叫者必須確保 `ptr` 指向 `n` 個 `T` 元素。
    ///
    /// # Panics
    /// 在以下情況下此函式會 panic：
    ///
    /// * 指標未對齊
    /// * 指標為 null
    /// * 所指向的範圍不在位址空間內
    /// * 所指向的範圍不在使用者記憶體中
    pub unsafe fn from_raw_parts_mut<'a>(ptr: *mut T, len: usize) -> &'a mut Self {
        // SAFETY: The caller must uphold the safety contract for `from_raw_parts_mut`.
        unsafe {
            &mut *(<[T]>::from_raw_sized(ptr as _, len * size_of::<T>()).as_ptr() as *mut Self)
        }
    }

    /// 取得指向此使用者切片第一個元素的原始指標。
    pub fn as_ptr(&self) -> *const T {
        self.0.get() as _
    }

    /// 取得指向此使用者切片第一個元素的原始指標。
    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.0.get() as _
    }

    /// 取得此使用者切片的元素數量。
    pub fn len(&self) -> usize {
        unsafe { self.0.get().len() }
    }

    /// 從使用者記憶體複製值並附加到 `dest`。
    pub fn append_to_enclave_vec(&self, dest: &mut Vec<T>) {
        dest.reserve(self.len());
        self.copy_to_enclave(&mut dest.spare_capacity_mut()[..self.len()]);
        // SAFETY: We reserve enough space above.
        unsafe { dest.set_len(dest.len() + self.len()) };
    }

    /// 從使用者記憶體複製值到 enclave 記憶體中的向量。
    pub fn to_enclave(&self) -> Vec<T> {
        let mut ret = Vec::with_capacity(self.len());
        self.append_to_enclave_vec(&mut ret);
        ret
    }

    /// 回傳對切片的迭代器。
    pub fn iter(&self) -> Iter<'_, T>
    where
        T: UserSafe, // FIXME: should be implied by [T]: UserSafe?
    {
        unsafe { Iter((&*self.as_raw_ptr()).iter()) }
    }

    /// 回傳允許修改每個值的迭代器。
    pub fn iter_mut(&mut self) -> IterMut<'_, T>
    where
        T: UserSafe, // FIXME: should be implied by [T]: UserSafe?
    {
        unsafe { IterMut((&mut *self.as_raw_mut_ptr()).iter_mut()) }
    }
}

/// 不可變使用者切片迭代器
///
/// 此結構體由 `UserRef<[T]>` 上的 `iter` 方法建立。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub struct Iter<'a, T: 'a + UserSafe>(slice::Iter<'a, T>);

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<'a, T: UserSafe> Iterator for Iter<'a, T> {
    type Item = &'a UserRef<T>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        unsafe { self.0.next().map(|e| UserRef::from_ptr(e)) }
    }
}

/// 可變使用者切片迭代器
///
/// 此結構體由 `UserRef<[T]>` 上的 `iter_mut` 方法建立。
#[unstable(feature = "sgx_platform", issue = "56975")]
pub struct IterMut<'a, T: 'a + UserSafe>(slice::IterMut<'a, T>);

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<'a, T: UserSafe> Iterator for IterMut<'a, T> {
    type Item = &'a mut UserRef<T>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        unsafe { self.0.next().map(|e| UserRef::from_mut_ptr(e)) }
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T: ?Sized> Deref for User<T>
where
    T: UserSafe,
{
    type Target = UserRef<T>;

    fn deref(&self) -> &Self::Target {
        unsafe { &*self.0.as_ptr() }
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T: ?Sized> DerefMut for User<T>
where
    T: UserSafe,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.0.as_ptr() }
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T: ?Sized> Drop for User<T>
where
    T: UserSafe,
{
    fn drop(&mut self) {
        unsafe {
            let ptr = (*self.0.as_ptr()).0.get();
            super::free(ptr as _, size_of_val(&mut *ptr), T::align_of());
        }
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T: CoerceUnsized<U>, U> CoerceUnsized<UserRef<U>> for UserRef<T> {}

#[unstable(feature = "pin_coerce_unsized_trait", issue = "150112")]
unsafe impl<T: ?Sized> PinCoerceUnsized for UserRef<T> {}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T, I> Index<I> for UserRef<[T]>
where
    [T]: UserSafe,
    I: SliceIndex<[T]>,
    I::Output: UserSafe,
{
    type Output = UserRef<I::Output>;

    #[inline]
    fn index(&self, index: I) -> &UserRef<I::Output> {
        unsafe {
            if let Some(slice) = index.get(&*self.as_raw_ptr()) {
                UserRef::from_ptr(slice)
            } else {
                rtabort!("index out of range for user slice");
            }
        }
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl<T, I> IndexMut<I> for UserRef<[T]>
where
    [T]: UserSafe,
    I: SliceIndex<[T]>,
    I::Output: UserSafe,
{
    #[inline]
    fn index_mut(&mut self, index: I) -> &mut UserRef<I::Output> {
        unsafe {
            if let Some(slice) = index.get_mut(&mut *self.as_raw_mut_ptr()) {
                UserRef::from_mut_ptr(slice)
            } else {
                rtabort!("index out of range for user slice");
            }
        }
    }
}

#[unstable(feature = "sgx_platform", issue = "56975")]
impl UserRef<super::raw::ByteBuffer> {
    /// 將使用者 `ByteBuffer` 所指向的使用者記憶體範圍複製到 enclave 記憶體。
    ///
    /// # Panics
    /// 如果在使用者 `ByteBuffer` 中：
    ///
    /// * 指標為 null
    /// * 所指向的範圍不在位址空間內
    /// * 所指向的範圍不在使用者記憶體中
    pub fn copy_user_buffer(&self) -> Vec<u8> {
        unsafe {
            let buf = self.to_enclave();
            if buf.len > 0 {
                User::from_raw_parts(buf.data as _, buf.len).to_enclave()
            } else {
                // Mustn't look at `data` or call `free` if `len` is `0`.
                Vec::with_capacity(0)
            }
        }
    }
}
