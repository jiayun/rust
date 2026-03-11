//! 處理記憶體的基本函式。
//!
//! 此模組包含用於查詢型別大小和對齊的函式，以及初始化和操作記憶體的函式。

#![stable(feature = "rust1", since = "1.0.0")]

use crate::alloc::Layout;
use crate::clone::TrivialClone;
use crate::marker::{Destruct, DiscriminantKind};
use crate::panic::const_assert;
use crate::{clone, cmp, fmt, hash, intrinsics, ptr};

mod manually_drop;
#[stable(feature = "manually_drop", since = "1.20.0")]
pub use manually_drop::ManuallyDrop;

mod maybe_uninit;
#[stable(feature = "maybe_uninit", since = "1.36.0")]
pub use maybe_uninit::MaybeUninit;

mod maybe_dangling;
#[unstable(feature = "maybe_dangling", issue = "118166")]
pub use maybe_dangling::MaybeDangling;

mod transmutability;
#[unstable(feature = "transmutability", issue = "99571")]
pub use transmutability::{Assume, TransmuteFrom};

mod drop_guard;
#[unstable(feature = "drop_guard", issue = "144426")]
pub use drop_guard::DropGuard;

// This one has to be a re-export (rather than wrapping the underlying intrinsic) so that we can do
// the special magic "types have equal size" check at the call site.
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(inline)]
pub use crate::intrinsics::transmute;

#[unstable(feature = "type_info", issue = "146922")]
pub mod type_info;

/// 取得擁有權並**在不執行解構子的情況下**「忘記」此值。
///
/// 該值所管理的任何資源，例如堆積記憶體或檔案控制代碼，將永遠處於不可存取
/// 的狀態。然而，這並不保證指向此記憶體的指標將保持有效。
///
/// * 如果你想要洩漏記憶體，請參閱 [`Box::leak`]。
/// * 如果你想要取得記憶體的原始指標，請參閱 [`Box::into_raw`]。
/// * 如果你想要正確地丟棄一個值，執行其解構子，請參閱
///   [`mem::drop`]。
///
/// # Safety
///
/// `forget` 未被標記為 `unsafe`，因為 Rust 的安全保證不包含解構子必定執行的
/// 保證。例如，程式可以使用 [`Rc`][rc] 建立參考循環，或呼叫
/// [`process::exit`][exit] 在不執行解構子的情況下退出。因此，在安全程式碼中
/// 允許 `mem::forget` 並不從根本上改變 Rust 的安全保證。
///
/// 雖然如此，洩漏記憶體或 I/O 物件等資源通常是不希望的。這種需求出現在 FFI
/// 或不安全程式碼的某些特殊使用情境中，但即使如此，通常也建議使用
/// [`ManuallyDrop`]。
///
/// 因為遺忘一個值是被允許的，任何你編寫的 `unsafe` 程式碼都必須考慮到這種
/// 可能性。你不能回傳一個值並期望呼叫者必定會執行該值的解構子。
///
/// [rc]: ../../std/rc/struct.Rc.html
/// [exit]: ../../std/process/fn.exit.html
///
/// # Examples
///
/// `mem::forget` 的標準安全用法是繞過由 `Drop` 特徵實作的值的解構子。例如，
/// 這將洩漏一個 `File`，即回收變數佔用的空間，但永遠不關閉底層的系統資源：
///
/// ```no_run
/// use std::mem;
/// use std::fs::File;
///
/// let file = File::open("foo.txt").unwrap();
/// mem::forget(file);
/// ```
///
/// 當底層資源的擁有權先前已被傳遞給 Rust 以外的程式碼時，這非常有用，例如
/// 透過將原始檔案描述符傳輸給 C 程式碼。
///
/// # 與 `ManuallyDrop` 的關係
///
/// 雖然 `mem::forget` 也可以用來轉移*記憶體*擁有權，但這樣做容易出錯。
/// 應改用 [`ManuallyDrop`]。例如，請考慮以下程式碼：
///
/// ```
/// use std::mem;
///
/// let mut v = vec![65, 122];
/// // Build a `String` using the contents of `v`
/// let s = unsafe { String::from_raw_parts(v.as_mut_ptr(), v.len(), v.capacity()) };
/// // leak `v` because its memory is now managed by `s`
/// mem::forget(v);  // ERROR - v is invalid and must not be passed to a function
/// assert_eq!(s, "Az");
/// // `s` is implicitly dropped and its memory deallocated.
/// ```
///
/// 上面的範例有兩個問題：
///
/// * 如果在建構 `String` 和呼叫 `mem::forget()` 之間添加了更多程式碼，其中
///   發生的 panic 將造成 double free，因為同一塊記憶體由 `v` 和 `s` 共同管理。
/// * 在呼叫 `v.as_mut_ptr()` 並將資料擁有權傳輸給 `s` 之後，`v` 的值就無效
///   了。即使一個值只是被移入 `mem::forget`（它不會檢查值），某些型別對其值
///   有嚴格的要求，當懸空或不再被擁有時就會變為無效。以任何方式使用無效值，
///   包括將它們傳遞給函式或從函式回傳，都構成未定義行為，並可能破壞編譯器
///   所做的假設。
///
/// 切換到 `ManuallyDrop` 可以避免這兩個問題：
///
/// ```
/// use std::mem::ManuallyDrop;
///
/// let v = vec![65, 122];
/// // Before we disassemble `v` into its raw parts, make sure it
/// // does not get dropped!
/// let mut v = ManuallyDrop::new(v);
/// // Now disassemble `v`. These operations cannot panic, so there cannot be a leak.
/// let (ptr, len, cap) = (v.as_mut_ptr(), v.len(), v.capacity());
/// // Finally, build a `String`.
/// let s = unsafe { String::from_raw_parts(ptr, len, cap) };
/// assert_eq!(s, "Az");
/// // `s` is implicitly dropped and its memory deallocated.
/// ```
///
/// `ManuallyDrop` 能有力地防止 double free，因為我們在做任何其他事情之前先
/// 停用了 `v` 的解構子。`mem::forget()` 不允許這樣做，因為它消耗了其參數，
/// 迫使我們只有在從 `v` 中提取所需的一切之後才能呼叫它。即使在建構
/// `ManuallyDrop` 和建立字串之間引入了 panic（在如上所示的程式碼中不可能
/// 發生），也將導致洩漏而非 double free。換句話說，`ManuallyDrop` 選擇洩漏
/// 而非（double）丟棄。
///
/// 此外，`ManuallyDrop` 避免了在將擁有權轉移給 `s` 之後還需要「碰觸」`v`——
/// 處置 `v` 而不執行其解構子的最後一步完全避免了。
///
/// [`Box`]: ../../std/boxed/struct.Box.html
/// [`Box::leak`]: ../../std/boxed/struct.Box.html#method.leak
/// [`Box::into_raw`]: ../../std/boxed/struct.Box.html#method.into_raw
/// [`mem::drop`]: drop
/// [ub]: ../../reference/behavior-considered-undefined.html
#[inline]
#[rustc_const_stable(feature = "const_forget", since = "1.46.0")]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "mem_forget"]
pub const fn forget<T>(t: T) {
    let _ = ManuallyDrop::new(t);
}

/// 類似 [`forget`]，但也接受未定大小的值。
///
/// 雖然 Rust 在 [#111942] 中移除了未定大小的區域變數，但仍然可以從函式參數
/// 或位置表達式呼叫具有未定大小值的函式。
///
/// ```rust
/// #![feature(unsized_fn_params, forget_unsized)]
/// #![allow(internal_features)]
///
/// use std::mem::forget_unsized;
///
/// pub fn in_place() {
///     forget_unsized(*Box::<str>::from("str"));
/// }
///
/// pub fn param(x: str) {
///     forget_unsized(x);
/// }
/// ```
///
/// 這之所以有效，是因為編譯器會修改這些函式以通過參考傳遞參數。這個技巧是
/// 支援 `Box<dyn FnOnce()>: FnOnce()` 所必需的。請參閱 [#68304] 和 [#71170]
/// 以獲取更多資訊。
///
/// [#111942]: https://github.com/rust-lang/rust/issues/111942
/// [#68304]: https://github.com/rust-lang/rust/issues/68304
/// [#71170]: https://github.com/rust-lang/rust/pull/71170
#[inline]
#[unstable(feature = "forget_unsized", issue = "none")]
pub fn forget_unsized<T: ?Sized>(t: T) {
    intrinsics::forget(t)
}

/// 回傳型別的大小（以位元組為單位）。
///
/// 更具體地說，這是在具有該項目型別的陣列中，包含對齊填充的連續元素之間的
/// 位元組偏移量。因此，對於任何型別 `T` 和長度 `n`，`[T; n]` 的大小為
/// `n * size_of::<T>()`。
///
/// 一般而言，型別的大小在不同編譯之間不穩定，但某些特定型別（例如基本型別）
/// 是穩定的。
///
/// 下表列出了基本型別的大小。
///
/// Type | `size_of::<Type>()`
/// ---- | ---------------
/// () | 0
/// bool | 1
/// u8 | 1
/// u16 | 2
/// u32 | 4
/// u64 | 8
/// u128 | 16
/// i8 | 1
/// i16 | 2
/// i32 | 4
/// i64 | 8
/// i128 | 16
/// f32 | 4
/// f64 | 8
/// char | 4
///
/// 此外，`usize` 和 `isize` 具有相同的大小。
///
/// 型別 [`*const T`]、`&T`、[`Box<T>`]、[`Option<&T>`] 和 `Option<Box<T>>` 都
/// 具有相同的大小。如果 `T` 是 `Sized`，則這些型別都與 `usize` 具有相同的
/// 大小。
///
/// 指標的可變性不會改變其大小。因此，`&T` 和 `&mut T` 具有相同的大小。
/// `*const T` 和 `*mut T` 同理。
///
/// # `#[repr(C)]` 項目的大小
///
/// `C` 表示法的項目有一個已定義的佈局。使用此佈局，只要所有欄位都具有穩定
/// 的大小，項目的大小也是穩定的。
///
/// ## 結構體的大小
///
/// 對於 `struct`，大小由以下演算法決定。
///
/// 對於結構體中按宣告順序排列的每個欄位：
///
/// 1. 加上欄位的大小。
/// 2. 將目前大小向上取整到下一個欄位的[對齊][alignment]的最近倍數。
///
/// 最後，將結構體的大小取整到其[對齊][alignment]的最近倍數。結構體的對齊
/// 通常是其所有欄位中最大的對齊；這可以使用 `repr(align(N))` 來改變。
///
/// 與 `C` 不同，零大小的結構體不會向上取整到一個位元組大小。
///
/// ## 列舉的大小
///
/// 不攜帶除判別值以外任何資料的列舉，其大小與其編譯平台上的 C 列舉相同。
///
/// ## 聯合體的大小
///
/// 聯合體的大小是其最大欄位的大小。
///
/// 與 `C` 不同，零大小的聯合體不會向上取整到一個位元組大小。
///
/// # Examples
///
/// ```
/// // Some primitives
/// assert_eq!(4, size_of::<i32>());
/// assert_eq!(8, size_of::<f64>());
/// assert_eq!(0, size_of::<()>());
///
/// // Some arrays
/// assert_eq!(8, size_of::<[i32; 2]>());
/// assert_eq!(12, size_of::<[i32; 3]>());
/// assert_eq!(0, size_of::<[i32; 0]>());
///
///
/// // Pointer size equality
/// assert_eq!(size_of::<&i32>(), size_of::<*const i32>());
/// assert_eq!(size_of::<&i32>(), size_of::<Box<i32>>());
/// assert_eq!(size_of::<&i32>(), size_of::<Option<&i32>>());
/// assert_eq!(size_of::<Box<i32>>(), size_of::<Option<Box<i32>>>());
/// ```
///
/// 使用 `#[repr(C)]`。
///
/// ```
/// #[repr(C)]
/// struct FieldStruct {
///     first: u8,
///     second: u16,
///     third: u8
/// }
///
/// // The size of the first field is 1, so add 1 to the size. Size is 1.
/// // The alignment of the second field is 2, so add 1 to the size for padding. Size is 2.
/// // The size of the second field is 2, so add 2 to the size. Size is 4.
/// // The alignment of the third field is 1, so add 0 to the size for padding. Size is 4.
/// // The size of the third field is 1, so add 1 to the size. Size is 5.
/// // Finally, the alignment of the struct is 2 (because the largest alignment amongst its
/// // fields is 2), so add 1 to the size for padding. Size is 6.
/// assert_eq!(6, size_of::<FieldStruct>());
///
/// #[repr(C)]
/// struct TupleStruct(u8, u16, u8);
///
/// // Tuple structs follow the same rules.
/// assert_eq!(6, size_of::<TupleStruct>());
///
/// // Note that reordering the fields can lower the size. We can remove both padding bytes
/// // by putting `third` before `second`.
/// #[repr(C)]
/// struct FieldStructOptimized {
///     first: u8,
///     third: u8,
///     second: u16
/// }
///
/// assert_eq!(4, size_of::<FieldStructOptimized>());
///
/// // Union size is the size of the largest field.
/// #[repr(C)]
/// union ExampleUnion {
///     smaller: u8,
///     larger: u16
/// }
///
/// assert_eq!(2, size_of::<ExampleUnion>());
/// ```
///
/// [alignment]: align_of
/// [`*const T`]: primitive@pointer
/// [`Box<T>`]: ../../std/boxed/struct.Box.html
/// [`Option<&T>`]: crate::option::Option
///
#[inline(always)]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_promotable]
#[rustc_const_stable(feature = "const_mem_size_of", since = "1.24.0")]
#[rustc_diagnostic_item = "mem_size_of"]
pub const fn size_of<T>() -> usize {
    <T as SizedTypeProperties>::SIZE
}

/// 回傳指向的值的大小（以位元組為單位）。
///
/// 這通常與 [`size_of::<T>()`] 相同。然而，當 `T` *沒有*靜態已知的大小時，
/// 例如切片 [`[T]`][slice] 或[特徵物件][trait object]，可以使用
/// `size_of_val` 來取得動態已知的大小。
///
/// [trait object]: ../../book/ch17-02-trait-objects.html
///
/// # Examples
///
/// ```
/// assert_eq!(4, size_of_val(&5i32));
///
/// let x: [u8; 13] = [0; 13];
/// let y: &[u8] = &x;
/// assert_eq!(13, size_of_val(y));
/// ```
///
/// [`size_of::<T>()`]: size_of
#[inline]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_size_of_val", since = "1.85.0")]
#[rustc_diagnostic_item = "mem_size_of_val"]
pub const fn size_of_val<T: ?Sized>(val: &T) -> usize {
    // SAFETY: `val` is a reference, so it's a valid raw pointer
    unsafe { intrinsics::size_of_val(val) }
}

/// 回傳指向的值的大小（以位元組為單位）。
///
/// 這通常與 [`size_of::<T>()`] 相同。然而，當 `T` *沒有*靜態已知的大小時，
/// 例如切片 [`[T]`][slice] 或[特徵物件][trait object]，可以使用
/// `size_of_val_raw` 來取得動態已知的大小。
///
/// # Safety
///
/// 此函式只有在以下條件成立時才能安全呼叫：
///
/// - 如果 `T` 是 `Sized`，則此函式始終可以安全呼叫。
/// - 如果 `T` 的未定大小尾部是：
///     - 一個[切片][slice]，則切片尾部的長度必須是已初始化的整數，且*整個
///       值*的大小（動態尾部長度 + 靜態大小的前綴）必須能放入 `isize`。
///       對於動態尾部長度為 0 的特殊情況，此函式可以安全呼叫。
//        NOTE: the reason this is safe is that if an overflow were to occur already with size 0,
//        then we would stop compilation as even the "statically known" part of the type would
//        already be too big (or the call may be in dead code and optimized away, but then it
//        doesn't matter).
///     - 一個[特徵物件][trait object]，則指標的虛函式表部分必須指向通過
///       unsizing 強制轉換取得的有效虛函式表，且*整個值*的大小（動態尾部
///       長度 + 靜態大小的前綴）必須能放入 `isize`。
///     - 一個（不穩定的）[extern 型別][extern type]，則此函式始終可以安全
///       呼叫，但可能會 panic 或回傳錯誤的值，因為 extern 型別的佈局是未知
///       的。這與在具有 extern 型別尾部的型別的參考上呼叫 [`size_of_val`]
///       的行為相同。
///     - 否則，保守地不允許呼叫此函式。
///
/// [`size_of::<T>()`]: size_of
/// [trait object]: ../../book/ch17-02-trait-objects.html
/// [extern type]: ../../unstable-book/language-features/extern-types.html
///
/// # Examples
///
/// ```
/// #![feature(layout_for_ptr)]
/// use std::mem;
///
/// assert_eq!(4, size_of_val(&5i32));
///
/// let x: [u8; 13] = [0; 13];
/// let y: &[u8] = &x;
/// assert_eq!(13, unsafe { mem::size_of_val_raw(y) });
/// ```
#[inline]
#[must_use]
#[unstable(feature = "layout_for_ptr", issue = "69835")]
pub const unsafe fn size_of_val_raw<T: ?Sized>(val: *const T) -> usize {
    // SAFETY: the caller must provide a valid raw pointer
    unsafe { intrinsics::size_of_val(val) }
}

/// 回傳型別的 [ABI] 要求的最小對齊（以位元組為單位）。
///
/// 對型別 `T` 的值的每個參考都必須是此數字的倍數。
///
/// 這是用於結構體欄位的對齊。它可能小於建議的對齊。
///
/// [ABI]: https://en.wikipedia.org/wiki/Application_binary_interface
///
/// # Examples
///
/// ```
/// # #![allow(deprecated)]
/// use std::mem;
///
/// assert_eq!(4, mem::min_align_of::<i32>());
/// ```
#[inline]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(note = "use `align_of` instead", since = "1.2.0", suggestion = "align_of")]
pub fn min_align_of<T>() -> usize {
    <T as SizedTypeProperties>::ALIGN
}

/// 回傳 `val` 所指向的值的型別的 [ABI] 要求的最小對齊（以位元組為單位）。
///
/// 對型別 `T` 的值的每個參考都必須是此數字的倍數。
///
/// [ABI]: https://en.wikipedia.org/wiki/Application_binary_interface
///
/// # Examples
///
/// ```
/// # #![allow(deprecated)]
/// use std::mem;
///
/// assert_eq!(4, mem::min_align_of_val(&5i32));
/// ```
#[inline]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(note = "use `align_of_val` instead", since = "1.2.0", suggestion = "align_of_val")]
pub fn min_align_of_val<T: ?Sized>(val: &T) -> usize {
    // SAFETY: val is a reference, so it's a valid raw pointer
    unsafe { intrinsics::align_of_val(val) }
}

/// 回傳型別的 [ABI] 要求的最小對齊（以位元組為單位）。
///
/// 對型別 `T` 的值的每個參考都必須是此數字的倍數。
///
/// 這是用於結構體欄位的對齊。它可能小於建議的對齊。
///
/// [ABI]: https://en.wikipedia.org/wiki/Application_binary_interface
///
/// # Examples
///
/// ```
/// assert_eq!(4, align_of::<i32>());
/// ```
#[inline(always)]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_promotable]
#[rustc_const_stable(feature = "const_align_of", since = "1.24.0")]
#[rustc_diagnostic_item = "mem_align_of"]
pub const fn align_of<T>() -> usize {
    <T as SizedTypeProperties>::ALIGN
}

/// 回傳 `val` 所指向的值的型別的 [ABI] 要求的最小對齊（以位元組為單位）。
///
/// 對型別 `T` 的值的每個參考都必須是此數字的倍數。
///
/// [ABI]: https://en.wikipedia.org/wiki/Application_binary_interface
///
/// # Examples
///
/// ```
/// assert_eq!(4, align_of_val(&5i32));
/// ```
#[inline]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_align_of_val", since = "1.85.0")]
pub const fn align_of_val<T: ?Sized>(val: &T) -> usize {
    // SAFETY: val is a reference, so it's a valid raw pointer
    unsafe { intrinsics::align_of_val(val) }
}

/// 回傳 `val` 所指向的值的型別的 [ABI] 要求的最小對齊（以位元組為單位）。
///
/// 對型別 `T` 的值的每個參考都必須是此數字的倍數。
///
/// [ABI]: https://en.wikipedia.org/wiki/Application_binary_interface
///
/// # Safety
///
/// 此函式只有在以下條件成立時才能安全呼叫：
///
/// - 如果 `T` 是 `Sized`，則此函式始終可以安全呼叫。
/// - 如果 `T` 的未定大小尾部是：
///     - 一個[切片][slice]，則切片尾部的長度必須是已初始化的整數，且*整個
///       值*的大小（動態尾部長度 + 靜態大小的前綴）必須能放入 `isize`。
///       對於動態尾部長度為 0 的特殊情況，此函式可以安全呼叫。
///     - 一個[特徵物件][trait object]，則指標的虛函式表部分必須指向通過
///       unsizing 強制轉換取得的有效虛函式表，且*整個值*的大小（動態尾部
///       長度 + 靜態大小的前綴）必須能放入 `isize`。
///     - 一個（不穩定的）[extern 型別][extern type]，則此函式始終可以安全
///       呼叫，但可能會 panic 或回傳錯誤的值，因為 extern 型別的佈局是未知
///       的。這與在具有 extern 型別尾部的型別的參考上呼叫 [`align_of_val`]
///       的行為相同。
///     - 否則，保守地不允許呼叫此函式。
///
/// [trait object]: ../../book/ch17-02-trait-objects.html
/// [extern type]: ../../unstable-book/language-features/extern-types.html
///
/// # Examples
///
/// ```
/// #![feature(layout_for_ptr)]
/// use std::mem;
///
/// assert_eq!(4, unsafe { mem::align_of_val_raw(&5i32) });
/// ```
#[inline]
#[must_use]
#[unstable(feature = "layout_for_ptr", issue = "69835")]
pub const unsafe fn align_of_val_raw<T: ?Sized>(val: *const T) -> usize {
    // SAFETY: the caller must provide a valid raw pointer
    unsafe { intrinsics::align_of_val(val) }
}

/// 回傳是否需要丟棄型別 `T` 的值。
///
/// 這純粹是一個最佳化提示，實作上可以保守地執行：它可能對實際上不需要丟棄的
/// 型別回傳 `true`。因此，始終回傳 `true` 將是此函式的有效實作。然而，如果
/// 此函式實際上回傳 `false`，則你可以確定丟棄 `T` 沒有任何副作用。
///
/// 集合等底層實作在被銷毀時需要手動丟棄其資料，應使用此函式來避免不必要地
/// 嘗試丟棄所有內容。這在發布版本中可能不會有所不同（其中沒有副作用的迴圈
/// 很容易被偵測並消除），但對於除錯版本通常是一個很大的提升。
///
/// 注意 [`drop_in_place`] 已經執行此檢查，因此如果你的工作量可以縮減為少量
/// [`drop_in_place`] 呼叫，則不必要使用此函式。特別要注意的是，你可以對切片
/// 呼叫 [`drop_in_place`]，這將對所有值進行一次 needs_drop 檢查。
///
/// 因此，像 Vec 這樣的型別只需 `drop_in_place(&mut self[..])` 而無需明確
/// 使用 `needs_drop`。而像 [`HashMap`] 這樣的型別必須逐一丟棄值，應使用
/// 此 API。
///
/// [`drop_in_place`]: crate::ptr::drop_in_place
/// [`HashMap`]: ../../std/collections/struct.HashMap.html
///
/// # Examples
///
/// 以下是集合如何使用 `needs_drop` 的範例：
///
/// ```
/// use std::{mem, ptr};
///
/// pub struct MyCollection<T> {
/// #   data: [T; 1],
///     /* ... */
/// }
/// # impl<T> MyCollection<T> {
/// #   fn iter_mut(&mut self) -> &mut [T] { &mut self.data }
/// #   fn free_buffer(&mut self) {}
/// # }
///
/// impl<T> Drop for MyCollection<T> {
///     fn drop(&mut self) {
///         unsafe {
///             // drop the data
///             if mem::needs_drop::<T>() {
///                 for x in self.iter_mut() {
///                     ptr::drop_in_place(x);
///                 }
///             }
///             self.free_buffer();
///         }
///     }
/// }
/// ```
#[inline]
#[must_use]
#[stable(feature = "needs_drop", since = "1.21.0")]
#[rustc_const_stable(feature = "const_mem_needs_drop", since = "1.36.0")]
#[rustc_diagnostic_item = "needs_drop"]
pub const fn needs_drop<T: ?Sized>() -> bool {
    const { intrinsics::needs_drop::<T>() }
}

/// 回傳型別 `T` 由全零位元組模式表示的值。
///
/// 這意味著，例如，`(u8, u16)` 中的填充位元組不一定是零。
///
/// 不能保證全零位元組模式代表某個型別 `T` 的有效值。例如，全零位元組模式
/// 對於參考型別（`&T`、`&mut T`）和函式指標不是有效值。對這些型別使用
/// `zeroed` 會立即造成[未定義行為][ub]，因為 [Rust 編譯器假設][inv]其認為
/// 已初始化的變數中始終有一個有效值。
///
/// 這與 [`MaybeUninit::zeroed().assume_init()`][zeroed] 效果相同。
/// 有時對 FFI 有用，但通常應避免使用。
///
/// [zeroed]: MaybeUninit::zeroed
/// [ub]: ../../reference/behavior-considered-undefined.html
/// [inv]: MaybeUninit#initialization-invariant
///
/// # Examples
///
/// 此函式的正確用法：用零初始化整數。
///
/// ```
/// use std::mem;
///
/// let x: i32 = unsafe { mem::zeroed() };
/// assert_eq!(0, x);
/// ```
///
/// 此函式的*不正確*用法：用零初始化參考。
///
/// ```rust,no_run
/// # #![allow(invalid_value)]
/// use std::mem;
///
/// let _x: &i32 = unsafe { mem::zeroed() }; // Undefined behavior!
/// let _y: fn() = unsafe { mem::zeroed() }; // And again!
/// ```
#[inline(always)]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "mem_zeroed"]
#[track_caller]
#[rustc_const_stable(feature = "const_mem_zeroed", since = "1.75.0")]
pub const unsafe fn zeroed<T>() -> T {
    // SAFETY: the caller must guarantee that an all-zero value is valid for `T`.
    unsafe {
        intrinsics::assert_zero_valid::<T>();
        MaybeUninit::zeroed().assume_init()
    }
}

/// 通過假裝產生型別 `T` 的值來繞過 Rust 正常的記憶體初始化檢查，
/// 實際上什麼都不做。
///
/// **此函式已棄用。** 請改用 [`MaybeUninit<T>`]。
/// 由於為了限制在遺留程式碼中不正確使用此函式可能造成的潛在危害而採取的
/// 緩解措施，它也可能比使用 `MaybeUninit<T>` 慢。
///
/// 棄用的原因是這個函式基本上無法正確使用：它與
/// [`MaybeUninit::uninit().assume_init()`][uninit] 效果相同。
/// 如 [`assume_init` 說明文件][assume_init] 所解釋，
/// [Rust 編譯器假設][inv]值是正確初始化的。
///
/// 此處回傳的真正未初始化記憶體是特殊的，因為編譯器知道它沒有固定值。
/// 這使得即使是整數型別，在變數中擁有未初始化資料也是未定義行為。
///
/// 因此，對幾乎所有型別（包括整數型別和整數型別的陣列）呼叫此函式是立即
/// 未定義行為，即使結果未被使用也是如此。
///
/// [uninit]: MaybeUninit::uninit
/// [assume_init]: MaybeUninit::assume_init
/// [inv]: MaybeUninit#initialization-invariant
#[inline(always)]
#[must_use]
#[deprecated(since = "1.39.0", note = "use `mem::MaybeUninit` instead")]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "mem_uninitialized"]
#[track_caller]
pub unsafe fn uninitialized<T>() -> T {
    // SAFETY: the caller must guarantee that an uninitialized value is valid for `T`.
    unsafe {
        intrinsics::assert_mem_uninitialized_valid::<T>();
        let mut val = MaybeUninit::<T>::uninit();

        // Fill memory with 0x01, as an imperfect mitigation for old code that uses this function on
        // bool, nonnull, and noundef types. But don't do this if we actively want to detect UB.
        if !cfg!(any(miri, sanitize = "memory")) {
            val.as_mut_ptr().write_bytes(0x01, 1);
        }

        val.assume_init()
    }
}

/// 交換兩個可變位置的值，而不對任何一個去初始化。
///
/// * 如果你想要以預設值或虛值進行交換，請參閱 [`take`]。
/// * 如果你想要以傳入的值進行交換並回傳舊值，請參閱 [`replace`]。
///
/// # Examples
///
/// ```
/// use std::mem;
///
/// let mut x = 5;
/// let mut y = 42;
///
/// mem::swap(&mut x, &mut y);
///
/// assert_eq!(42, x);
/// assert_eq!(5, y);
/// ```
#[inline]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_swap", since = "1.85.0")]
#[rustc_diagnostic_item = "mem_swap"]
pub const fn swap<T>(x: &mut T, y: &mut T) {
    // SAFETY: `&mut` guarantees these are typed readable and writable
    // as well as non-overlapping.
    unsafe { intrinsics::typed_swap_nonoverlapping(x, y) }
}

/// 以 `T` 的預設值替換 `dest`，回傳先前的 `dest` 值。
///
/// * 如果你想要交換兩個變數的值，請參閱 [`swap`]。
/// * 如果你想要以傳入的值而非預設值進行替換，請參閱 [`replace`]。
///
/// # Examples
///
/// 簡單範例：
///
/// ```
/// use std::mem;
///
/// let mut v: Vec<i32> = vec![1, 2];
///
/// let old_v = mem::take(&mut v);
/// assert_eq!(vec![1, 2], old_v);
/// assert!(v.is_empty());
/// ```
///
/// `take` 允許通過以「空」值替換來取得結構體欄位的擁有權。
/// 如果沒有 `take`，你可能會遇到以下問題：
///
/// ```compile_fail,E0507
/// struct Buffer<T> { buf: Vec<T> }
///
/// impl<T> Buffer<T> {
///     fn get_and_reset(&mut self) -> Vec<T> {
///         // error: cannot move out of dereference of `&mut`-pointer
///         let buf = self.buf;
///         self.buf = Vec::new();
///         buf
///     }
/// }
/// ```
///
/// 注意 `T` 不一定實作 [`Clone`]，所以甚至無法複製和重置 `self.buf`。
/// 但 `take` 可以用來將 `self.buf` 的原始值與 `self` 解除關聯，
/// 使其可以被回傳：
///
/// ```
/// use std::mem;
///
/// # struct Buffer<T> { buf: Vec<T> }
/// impl<T> Buffer<T> {
///     fn get_and_reset(&mut self) -> Vec<T> {
///         mem::take(&mut self.buf)
///     }
/// }
///
/// let mut buffer = Buffer { buf: vec![0, 1] };
/// assert_eq!(buffer.buf.len(), 2);
///
/// assert_eq!(buffer.get_and_reset(), vec![0, 1]);
/// assert_eq!(buffer.buf.len(), 0);
/// ```
#[inline]
#[stable(feature = "mem_take", since = "1.40.0")]
#[rustc_const_unstable(feature = "const_default", issue = "143894")]
pub const fn take<T: [const] Default>(dest: &mut T) -> T {
    replace(dest, T::default())
}

/// 將 `src` 移入被參考的 `dest`，回傳先前的 `dest` 值。
///
/// 兩個值都不會被丟棄。
///
/// * 如果你想要交換兩個變數的值，請參閱 [`swap`]。
/// * 如果你想要以預設值進行替換，請參閱 [`take`]。
///
/// # Examples
///
/// 簡單範例：
///
/// ```
/// use std::mem;
///
/// let mut v: Vec<i32> = vec![1, 2];
///
/// let old_v = mem::replace(&mut v, vec![3, 4, 5]);
/// assert_eq!(vec![1, 2], old_v);
/// assert_eq!(vec![3, 4, 5], v);
/// ```
///
/// `replace` 允許通過以另一個值替換來消耗結構體欄位。
/// 如果沒有 `replace`，你可能會遇到以下問題：
///
/// ```compile_fail,E0507
/// struct Buffer<T> { buf: Vec<T> }
///
/// impl<T> Buffer<T> {
///     fn replace_index(&mut self, i: usize, v: T) -> T {
///         // error: cannot move out of dereference of `&mut`-pointer
///         let t = self.buf[i];
///         self.buf[i] = v;
///         t
///     }
/// }
/// ```
///
/// 注意 `T` 不一定實作 [`Clone`]，所以甚至無法複製 `self.buf[i]` 來避免
/// 移動。但 `replace` 可以用來將該索引處的原始值與 `self` 解除關聯，
/// 使其可以被回傳：
///
/// ```
/// # #![allow(dead_code)]
/// use std::mem;
///
/// # struct Buffer<T> { buf: Vec<T> }
/// impl<T> Buffer<T> {
///     fn replace_index(&mut self, i: usize, v: T) -> T {
///         mem::replace(&mut self.buf[i], v)
///     }
/// }
///
/// let mut buffer = Buffer { buf: vec![0, 1] };
/// assert_eq!(buffer.buf[0], 0);
///
/// assert_eq!(buffer.replace_index(0, 2), 0);
/// assert_eq!(buffer.buf[0], 2);
/// ```
#[inline]
#[stable(feature = "rust1", since = "1.0.0")]
#[must_use = "if you don't need the old value, you can just assign the new value directly"]
#[rustc_const_stable(feature = "const_replace", since = "1.83.0")]
#[rustc_diagnostic_item = "mem_replace"]
pub const fn replace<T>(dest: &mut T, src: T) -> T {
    // It may be tempting to use `swap` to avoid `unsafe` here. Don't!
    // The compiler optimizes the implementation below to two `memcpy`s
    // while `swap` would require at least three. See PR#83022 for details.

    // SAFETY: We read from `dest` but directly write `src` into it afterwards,
    // such that the old value is not duplicated. Nothing is dropped and
    // nothing here can panic.
    unsafe {
        // Ideally we wouldn't use the intrinsics here, but going through the
        // `ptr` methods introduces two unnecessary UbChecks, so until we can
        // remove those for pointers that come from references, this uses the
        // intrinsics instead so this stays very cheap in MIR (and debug).

        let result = crate::intrinsics::read_via_copy(dest);
        crate::intrinsics::write_via_move(dest, src);
        result
    }
}

/// 丟棄一個值。
///
/// 對於實作 `Copy` 的型別（例如整數），這實際上什麼都不做。這些值會被複製，
/// *然後*才被移入函式，所以在此函式呼叫後值仍然存在。
///
/// 此函式並不神奇；它的字面定義如下
///
/// ```
/// pub fn drop<T>(_x: T) {}
/// ```
///
/// 因為 `_x` 被移入函式，它會在函式回傳前自動[被丟棄][drop]。
///
/// [drop]: Drop
///
/// # Examples
///
/// 基本用法：
///
/// ```
/// let v = vec![1, 2, 3];
///
/// drop(v); // explicitly drop the vector
/// ```
///
/// 由於 [`RefCell`] 在執行時強制執行借用規則，`drop` 可以釋放
/// [`RefCell`] 的借用：
///
/// ```
/// use std::cell::RefCell;
///
/// let x = RefCell::new(1);
///
/// let mut mutable_borrow = x.borrow_mut();
/// *mutable_borrow = 1;
///
/// drop(mutable_borrow); // relinquish the mutable borrow on this slot
///
/// let borrow = x.borrow();
/// println!("{}", *borrow);
/// ```
///
/// 整數和其他實作 [`Copy`] 的型別不受 `drop` 影響。
///
/// ```
/// # #![allow(dropping_copy_types)]
/// #[derive(Copy, Clone)]
/// struct Foo(u8);
///
/// let x = 1;
/// let y = Foo(2);
/// drop(x); // a copy of `x` is moved and dropped
/// drop(y); // a copy of `y` is moved and dropped
///
/// println!("x: {}, y: {}", x, y.0); // still available
/// ```
///
/// [`RefCell`]: crate::cell::RefCell
#[inline]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_destruct", issue = "133214")]
#[rustc_diagnostic_item = "mem_drop"]
pub const fn drop<T>(_x: T)
where
    T: [const] Destruct,
{
}

/// 逐位元複製一個值。
///
/// 此函式並不神奇；它的字面定義如下
/// ```
/// pub const fn copy<T: Copy>(x: &T) -> T { *x }
/// ```
///
/// 當你想要將函式指標傳遞給組合子而非定義新閉包時，它非常有用。
///
/// Example:
/// ```
/// #![feature(mem_copy_fn)]
/// use core::mem::copy;
/// let result_from_ffi_function: Result<(), &i32> = Err(&1);
/// let result_copied: Result<(), i32> = result_from_ffi_function.map_err(copy);
/// ```
#[inline]
#[unstable(feature = "mem_copy_fn", issue = "98262")]
pub const fn copy<T: Copy>(x: &T) -> T {
    *x
}

/// 將 `src` 解釋為具有型別 `&Dst`，然後在不移動其中包含的值的情況下讀取 `src`。
///
/// 此函式將不安全地假設指標 `src` 對於
/// [`size_of::<Dst>`][size_of] 個位元組是有效的，通過將 `&Src` 轉換（transmute）
/// 為 `&Dst` 然後讀取 `&Dst`（除了即使 `&Dst` 比 `&Src` 有更嚴格的對齊要求，
/// 這樣做也是正確的）。它還將不安全地建立包含值的複本，而不是從 `src` 移出。
///
/// 如果 `Src` 和 `Dst` 大小不同，這不是編譯時錯誤，但強烈建議只在 `Src` 和
/// `Dst` 大小相同時呼叫此函式。如果 `Dst` 大於 `Src`，此函式會觸發
/// [未定義行為][ub]。
///
/// [ub]: ../../reference/behavior-considered-undefined.html
///
/// # Examples
///
/// ```
/// use std::mem;
///
/// #[repr(packed)]
/// struct Foo {
///     bar: u8,
/// }
///
/// let foo_array = [10u8];
///
/// unsafe {
///     // Copy the data from 'foo_array' and treat it as a 'Foo'
///     let mut foo_struct: Foo = mem::transmute_copy(&foo_array);
///     assert_eq!(foo_struct.bar, 10);
///
///     // Modify the copied data
///     foo_struct.bar = 20;
///     assert_eq!(foo_struct.bar, 20);
/// }
///
/// // The contents of 'foo_array' should not have changed
/// assert_eq!(foo_array, [10]);
/// ```
#[inline]
#[must_use]
#[track_caller]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_transmute_copy", since = "1.74.0")]
pub const unsafe fn transmute_copy<Src, Dst>(src: &Src) -> Dst {
    assert!(
        size_of::<Src>() >= size_of::<Dst>(),
        "cannot transmute_copy if Dst is larger than Src"
    );

    // If Dst has a higher alignment requirement, src might not be suitably aligned.
    if align_of::<Dst>() > align_of::<Src>() {
        // SAFETY: `src` is a reference which is guaranteed to be valid for reads.
        // The caller must guarantee that the actual transmutation is safe.
        unsafe { ptr::read_unaligned(src as *const Src as *const Dst) }
    } else {
        // SAFETY: `src` is a reference which is guaranteed to be valid for reads.
        // We just checked that `src as *const Dst` was properly aligned.
        // The caller must guarantee that the actual transmutation is safe.
        unsafe { ptr::read(src as *const Src as *const Dst) }
    }
}

/// 表示列舉判別值的不透明型別。
///
/// 請參閱此模組中的 [`discriminant`] 函式以取得更多資訊。
#[stable(feature = "discriminant_value", since = "1.21.0")]
pub struct Discriminant<T>(<T as DiscriminantKind>::Discriminant);

// N.B. These trait implementations cannot be derived because we don't want any bounds on T.

#[stable(feature = "discriminant_value", since = "1.21.0")]
impl<T> Copy for Discriminant<T> {}

#[stable(feature = "discriminant_value", since = "1.21.0")]
impl<T> clone::Clone for Discriminant<T> {
    fn clone(&self) -> Self {
        *self
    }
}

#[doc(hidden)]
#[unstable(feature = "trivial_clone", issue = "none")]
unsafe impl<T> TrivialClone for Discriminant<T> {}

#[stable(feature = "discriminant_value", since = "1.21.0")]
impl<T> cmp::PartialEq for Discriminant<T> {
    fn eq(&self, rhs: &Self) -> bool {
        self.0 == rhs.0
    }
}

#[stable(feature = "discriminant_value", since = "1.21.0")]
impl<T> cmp::Eq for Discriminant<T> {}

#[stable(feature = "discriminant_value", since = "1.21.0")]
impl<T> hash::Hash for Discriminant<T> {
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

#[stable(feature = "discriminant_value", since = "1.21.0")]
impl<T> fmt::Debug for Discriminant<T> {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt.debug_tuple("Discriminant").field(&self.0).finish()
    }
}

/// 回傳唯一識別 `v` 中列舉變體的值。
///
/// 如果 `T` 不是列舉，呼叫此函式不會產生未定義行為，但回傳值是未指定的。
///
/// # Stability
///
/// 如果列舉定義改變，列舉變體的判別值可能會改變。某個變體的判別值在使用相同
/// 編譯器的編譯之間不會改變。請參閱[參考手冊][Reference]以取得更多資訊。
///
/// [Reference]: ../../reference/items/enumerations.html#custom-discriminant-values-for-fieldless-enumerations
///
/// [`Discriminant<T>`] 的值與 `T` 中任何*自由生命週期*無關。因此，將
/// `Discriminant<Foo<'a>>` 讀取或寫入為 `Discriminant<Foo<'b>>`（無論是透過
/// [`transmute`] 還是其他方式）始終是健全的。注意，對於其他種類的泛型參數
/// 和高階生命週期，這**不**成立；`Discriminant<Foo<A>>` 和
/// `Discriminant<Foo<B>>` 以及 `Discriminant<Bar<dyn for<'a> Trait<'a>>>` 和
/// `Discriminant<Bar<dyn Trait<'static>>>` 可能是不相容的。
///
/// # Examples
///
/// 這可以用來比較帶有資料的列舉，同時忽略實際資料：
///
/// ```
/// use std::mem;
///
/// enum Foo { A(&'static str), B(i32), C(i32) }
///
/// assert_eq!(mem::discriminant(&Foo::A("bar")), mem::discriminant(&Foo::A("baz")));
/// assert_eq!(mem::discriminant(&Foo::B(1)), mem::discriminant(&Foo::B(2)));
/// assert_ne!(mem::discriminant(&Foo::B(3)), mem::discriminant(&Foo::C(3)));
/// ```
///
/// ## 存取判別值的數字值
///
/// 注意，從 [`Discriminant`] [`transmute`] 到基本型別是*未定義行為*！
///
/// 如果列舉只有單元變體，則判別值的數字值可以使用 [`as`] 強制轉換來存取：
///
/// ```
/// enum Enum {
///     Foo,
///     Bar,
///     Baz,
/// }
///
/// assert_eq!(0, Enum::Foo as isize);
/// assert_eq!(1, Enum::Bar as isize);
/// assert_eq!(2, Enum::Baz as isize);
/// ```
///
/// 如果列舉選擇使用[基本型別表示][primitive representation]來存放其判別值，
/// 則可以使用指標讀取儲存判別值的記憶體位置。然而，對於使用[預設表示][default
/// representation]的列舉，**不能**這樣做，因為判別值的佈局和儲存位置是未定義
/// 的——它甚至可能根本不被儲存！
///
/// [`as`]: ../../std/keyword.as.html
/// [primitive representation]: ../../reference/type-layout.html#primitive-representations
/// [default representation]: ../../reference/type-layout.html#the-default-representation
/// ```
/// #[repr(u8)]
/// enum Enum {
///     Unit,
///     Tuple(bool),
///     Struct { a: bool },
/// }
///
/// impl Enum {
///     fn discriminant(&self) -> u8 {
///         // SAFETY: Because `Self` is marked `repr(u8)`, its layout is a `repr(C)` `union`
///         // between `repr(C)` structs, each of which has the `u8` discriminant as its first
///         // field, so we can read the discriminant without offsetting the pointer.
///         unsafe { *<*const _>::from(self).cast::<u8>() }
///     }
/// }
///
/// let unit_like = Enum::Unit;
/// let tuple_like = Enum::Tuple(true);
/// let struct_like = Enum::Struct { a: false };
/// assert_eq!(0, unit_like.discriminant());
/// assert_eq!(1, tuple_like.discriminant());
/// assert_eq!(2, struct_like.discriminant());
///
/// // ⚠️ This is undefined behavior. Don't do this. ⚠️
/// // assert_eq!(0, unsafe { std::mem::transmute::<_, u8>(std::mem::discriminant(&unit_like)) });
/// ```
#[stable(feature = "discriminant_value", since = "1.21.0")]
#[rustc_const_stable(feature = "const_discriminant", since = "1.75.0")]
#[rustc_diagnostic_item = "mem_discriminant"]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
pub const fn discriminant<T>(v: &T) -> Discriminant<T> {
    Discriminant(intrinsics::discriminant_value(v))
}

/// 回傳列舉型別 `T` 中的變體數量。
///
/// 如果 `T` 不是列舉，呼叫此函式不會產生未定義行為，但回傳值是未指定的。
/// 同樣，如果 `T` 是一個變體數量超過 `usize::MAX` 的列舉，回傳值也是未指定的。
/// 無人居住的變體也會被計入。
///
/// 注意，列舉未來可能以非破壞性更改的方式擴展額外的變體，例如如果它被標記為
/// `#[non_exhaustive]`，這將改變此函式的結果。
///
/// # Examples
///
/// ```
/// # #![feature(never_type)]
/// # #![feature(variant_count)]
///
/// use std::mem;
///
/// enum Void {}
/// enum Foo { A(&'static str), B(i32), C(i32) }
///
/// assert_eq!(mem::variant_count::<Void>(), 0);
/// assert_eq!(mem::variant_count::<Foo>(), 3);
///
/// assert_eq!(mem::variant_count::<Option<!>>(), 2);
/// assert_eq!(mem::variant_count::<Result<!, !>>(), 2);
/// ```
#[inline(always)]
#[must_use]
#[unstable(feature = "variant_count", issue = "73662")]
#[rustc_const_unstable(feature = "variant_count", issue = "73662")]
#[rustc_diagnostic_item = "mem_variant_count"]
pub const fn variant_count<T>() -> usize {
    const { intrinsics::variant_count::<T>() }
}

/// 為型別的各種有用屬性提供關聯常數，以便在我們的程式碼中給予它們規範化的形式
/// 並使其更易讀。
///
/// 這裡的存在只是為了簡化程式庫中所需的所有 ZST 檢查。
/// 目前不在穩定化的軌道上。
#[doc(hidden)]
#[unstable(feature = "sized_type_properties", issue = "none")]
pub trait SizedTypeProperties: Sized {
    #[doc(hidden)]
    #[unstable(feature = "sized_type_properties", issue = "none")]
    #[lang = "mem_size_const"]
    const SIZE: usize = intrinsics::size_of::<Self>();

    #[doc(hidden)]
    #[unstable(feature = "sized_type_properties", issue = "none")]
    #[lang = "mem_align_const"]
    const ALIGN: usize = intrinsics::align_of::<Self>();

    /// 如果此型別不需要儲存，則為 `true`。
    /// 如果其[大小](size_of)大於零，則為 `false`。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(sized_type_properties)]
    /// use core::mem::SizedTypeProperties;
    ///
    /// fn do_something_with<T>() {
    ///     if T::IS_ZST {
    ///         // ... special approach ...
    ///     } else {
    ///         // ... the normal thing ...
    ///     }
    /// }
    ///
    /// struct MyUnit;
    /// assert!(MyUnit::IS_ZST);
    ///
    /// // For negative checks, consider using UFCS to emphasize the negation
    /// assert!(!<i32>::IS_ZST);
    /// // As it can sometimes hide in the type otherwise
    /// assert!(!String::IS_ZST);
    /// ```
    #[doc(hidden)]
    #[unstable(feature = "sized_type_properties", issue = "none")]
    const IS_ZST: bool = Self::SIZE == 0;

    #[doc(hidden)]
    #[unstable(feature = "sized_type_properties", issue = "none")]
    const LAYOUT: Layout = {
        // SAFETY: if the type is instantiated, rustc already ensures that its
        // layout is valid. Use the unchecked constructor to avoid inserting a
        // panicking codepath that needs to be optimized out.
        unsafe { Layout::from_size_align_unchecked(Self::SIZE, Self::ALIGN) }
    };

    /// `[Self]` 最大的安全長度。
    ///
    /// 任何比這大的值都會使 `size_of_val` 溢位 `isize::MAX`，
    /// 這對單一物件是永遠不允許的。
    #[doc(hidden)]
    #[unstable(feature = "sized_type_properties", issue = "none")]
    const MAX_SLICE_LEN: usize = match Self::SIZE {
        0 => usize::MAX,
        n => (isize::MAX as usize) / n,
    };
}
#[doc(hidden)]
#[unstable(feature = "sized_type_properties", issue = "none")]
impl<T> SizedTypeProperties for T {}

/// 展開為從給定型別開頭到欄位的位元組偏移量。
///
/// 型別可以是 `struct`、`enum`、`union` 或元組。
///
/// 欄位可以是巢狀欄位（`field1.field2`），但不能是陣列索引。
/// 欄位在呼叫點必須是可見的。
///
/// 偏移量以 [`usize`] 回傳。
///
/// # 動態大小型別中的偏移量
///
/// 欄位的型別必須是 [`Sized`]，但它可以位於[動態大小][dynamically sized]的
/// 容器中。如果欄位型別是動態大小的，則無法使用 `offset_of!`（因為欄位的
/// 對齊，以及因此欄位的偏移量，也可能是動態的），必須從容器的具體指標或
/// 參考取得偏移量。
///
/// ```
/// # use core::mem;
/// # use core::fmt::Debug;
/// #[repr(C)]
/// pub struct Struct<T: ?Sized> {
///     a: u8,
///     b: T,
/// }
///
/// #[derive(Debug)]
/// #[repr(C, align(4))]
/// struct Align4(u32);
///
/// assert_eq!(mem::offset_of!(Struct<dyn Debug>, a), 0); // OK — Sized field
/// assert_eq!(mem::offset_of!(Struct<Align4>, b), 4); // OK — not DST
///
/// // assert_eq!(mem::offset_of!(Struct<dyn Debug>, b), 1);
/// // ^^^ error[E0277]: ... cannot be known at compilation time
///
/// // To obtain the offset of a !Sized field, examine a concrete value
/// // instead of using offset_of!.
/// let value: Struct<Align4> = Struct { a: 1, b: Align4(2) };
/// let ref_unsized: &Struct<dyn Debug> = &value;
/// let offset_of_b = unsafe {
///     (&raw const ref_unsized.b).byte_offset_from_unsigned(ref_unsized)
/// };
/// assert_eq!(offset_of_b, 4);
/// ```
///
/// 如果你需要取得 `!Sized` 型別的欄位的偏移量，由於偏移量可能取決於儲存的
/// 特定值（特別是 `dyn Trait` 值具有動態決定的對齊），你必須從特定的參考
/// 或指標取得偏移量，因此無法在沒有參考的情況下使用 `offset_of!`。
///
/// # 佈局可能會改變
///
/// 注意，型別佈局在一般情況下[可能改變且與平台相關](https://doc.rust-lang.org/reference/type-layout.html)。
/// 如果需要佈局穩定性，請考慮使用[明確的 `repr` 屬性][explicit `repr` attribute]。
///
/// Rust 保證給定型別中給定欄位的偏移量在程式的生命週期內不會改變。然而，同一
/// 程式的兩個不同編譯可能導致不同的佈局。而且，即使在單一程式執行中，對於
/// *相似*但不*相同*的型別也不做任何保證，例如：
///
/// ```
/// struct Wrapper<T, U>(T, U);
///
/// type A = Wrapper<u8, u8>;
/// type B = Wrapper<u8, i8>;
///
/// // Not necessarily identical even though `u8` and `i8` have the same layout!
/// // assert_eq!(mem::offset_of!(A, 1), mem::offset_of!(B, 1));
///
/// #[repr(transparent)]
/// struct U8(u8);
///
/// type C = Wrapper<u8, U8>;
///
/// // Not necessarily identical even though `u8` and `U8` have the same layout!
/// // assert_eq!(mem::offset_of!(A, 1), mem::offset_of!(C, 1));
///
/// struct Empty<T>(core::marker::PhantomData<T>);
///
/// // Not necessarily identical even though `PhantomData` always has the same layout!
/// // assert_eq!(mem::offset_of!(Empty<u8>, 0), mem::offset_of!(Empty<i8>, 0));
/// ```
///
/// [explicit `repr` attribute]: https://doc.rust-lang.org/reference/type-layout.html#representations
///
/// # 不穩定功能
///
/// 以下不穩定功能擴展了 `offset_of!` 的功能：
///
/// * [`offset_of_enum`] — 允許將 `enum` 變體作為欄位進行遍歷。
/// * [`offset_of_slice`] — 允許取得型別為 `[T]` 的欄位的偏移量。
///
/// # Examples
///
/// ```
/// use std::mem;
/// #[repr(C)]
/// struct FieldStruct {
///     first: u8,
///     second: u16,
///     third: u8
/// }
///
/// assert_eq!(mem::offset_of!(FieldStruct, first), 0);
/// assert_eq!(mem::offset_of!(FieldStruct, second), 2);
/// assert_eq!(mem::offset_of!(FieldStruct, third), 4);
///
/// #[repr(C)]
/// struct NestedA {
///     b: NestedB
/// }
///
/// #[repr(C)]
/// struct NestedB(u8);
///
/// assert_eq!(mem::offset_of!(NestedA, b.0), 0);
/// ```
///
/// [dynamically sized]: https://doc.rust-lang.org/reference/dynamically-sized-types.html
/// [`offset_of_enum`]: https://doc.rust-lang.org/nightly/unstable-book/language-features/offset-of-enum.html
/// [`offset_of_slice`]: https://doc.rust-lang.org/nightly/unstable-book/language-features/offset-of-slice.html
#[stable(feature = "offset_of", since = "1.77.0")]
#[allow_internal_unstable(builtin_syntax, core_intrinsics)]
pub macro offset_of($Container:ty, $($fields:expr)+ $(,)?) {
    // The `{}` is for better error messages
    const {builtin # offset_of($Container, $($fields)+)}
}

/// 建立已居住的 ZST 型別 `T` 的新鮮實例。
///
/// 在你知道 `T` 是零大小但沒有（例如 [`Default`]）允許你用安全程式碼實例化
/// 它的邊界時，建議優先使用此函式而非 [`zeroed`]、[`uninitialized`] 或
/// [`transmute_copy`]。
///
/// 如果你不確定 `T` 是否為已居住的 ZST，應使用 [`MaybeUninit`] 而非此函式。
///
/// # Panics
///
/// 如果 `size_of::<T>() != 0`。
///
/// # Safety
///
/// - `T` 必須是*[已居住的][inhabited]*，即可以被建構。這意味著零變體列舉和
///   [`!`] 等型別是不健全的。
/// - 你必須只以不違反任何型別*安全性*不變量的方式使用值。
///
/// 雖然建立一個已居住的 ZST 的*有效*實例很容易，因為其表示中沒有位元意味著
/// 只有一個可能的值，但這不意味著這樣做始終是*健全的*。
///
/// 例如，一個程式庫可以設計零大小的令牌，這些令牌是 `!Default + !Clone`，
/// 將其建立限制在初始化某些狀態或建立範圍的函式中。變出這樣的令牌可能破壞
/// 不變量並導致不健全。
///
/// # Examples
///
/// ```
/// #![feature(mem_conjure_zst)]
/// use std::mem::conjure_zst;
///
/// assert_eq!(unsafe { conjure_zst::<()>() }, ());
/// assert_eq!(unsafe { conjure_zst::<[i32; 0]>() }, []);
/// ```
///
/// [inhabited]: https://doc.rust-lang.org/reference/glossary.html#inhabited
#[unstable(feature = "mem_conjure_zst", issue = "95383")]
pub const unsafe fn conjure_zst<T>() -> T {
    const_assert!(
        size_of::<T>() == 0,
        "mem::conjure_zst invoked on a nonzero-sized type",
        "mem::conjure_zst invoked on type {t}, which is not zero-sized",
        t: &str = stringify!(T)
    );

    // SAFETY: because the caller must guarantee that it's inhabited and zero-sized,
    // there's nothing in the representation that needs to be set.
    // `assume_init` calls `assert_inhabited`, so we don't need to here.
    unsafe {
        #[allow(clippy::uninit_assumed_init)]
        MaybeUninit::uninit().assume_init()
    }
}
