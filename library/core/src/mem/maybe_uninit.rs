use crate::any::type_name;
use crate::clone::TrivialClone;
use crate::marker::Destruct;
use crate::mem::ManuallyDrop;
use crate::{fmt, intrinsics, ptr, slice};

/// 用於建構 `T` 的未初始化實例的包裝型別。
///
/// # 初始化不變量
///
/// 編譯器通常假設變數是根據其型別的要求正確初始化的。例如，參考型別的變數
/// 必須是對齊且非 null 的。這是一個必須*始終*保持的不變量，即使在不安全程式
/// 碼中也是如此。因此，對參考型別的變數進行零初始化會立即造成[未定義行為][ub]，
/// 無論該參考是否曾被用來存取記憶體：
///
/// ```rust,no_run
/// # #![allow(invalid_value)]
/// use std::mem::{self, MaybeUninit};
///
/// let x: &i32 = unsafe { mem::zeroed() }; // undefined behavior! ⚠️
/// // The equivalent code with `MaybeUninit<&i32>`:
/// let x: &i32 = unsafe { MaybeUninit::zeroed().assume_init() }; // undefined behavior! ⚠️
/// ```
///
/// 編譯器利用這一點進行各種最佳化，例如省略執行時期檢查和最佳化 `enum` 的
/// 佈局。
///
/// 同樣，完全未初始化的記憶體可以具有任何內容，而 `bool` 必須始終是 `true`
/// 或 `false`。因此，建立一個未初始化的 `bool` 是未定義行為：
///
/// ```rust,no_run
/// # #![allow(invalid_value)]
/// use std::mem::{self, MaybeUninit};
///
/// let b: bool = unsafe { mem::uninitialized() }; // undefined behavior! ⚠️
/// // The equivalent code with `MaybeUninit<bool>`:
/// let b: bool = unsafe { MaybeUninit::uninit().assume_init() }; // undefined behavior! ⚠️
/// ```
///
/// 此外，未初始化記憶體是特殊的，因為它沒有固定值（「固定」意味著「沒有被
/// 寫入就不會改變」）。多次讀取同一個未初始化位元組可能給出不同的結果。這
/// 使得即使變數是整數型別（否則可以持有任何*固定*位元模式），在變數中擁有
/// 未初始化資料也是未定義行為：
///
/// ```rust,no_run
/// # #![allow(invalid_value)]
/// use std::mem::{self, MaybeUninit};
///
/// let x: i32 = unsafe { mem::uninitialized() }; // undefined behavior! ⚠️
/// // The equivalent code with `MaybeUninit<i32>`:
/// let x: i32 = unsafe { MaybeUninit::uninit().assume_init() }; // undefined behavior! ⚠️
/// ```
/// 除此之外，請記住，大多數型別除了在型別層面上被認為已初始化之外，還有額外
/// 的不變量。例如，`1` 初始化的 [`Vec<T>`] 被認為是已初始化的（在目前的實作
/// 下；這不構成穩定保證），因為編譯器知道的唯一要求是資料指標必須非 null。
/// 建立這樣的 `Vec<T>` 不會造成*立即*未定義行為，但會在大多數安全操作（包括
/// 丟棄它）中造成未定義行為。
///
/// [`Vec<T>`]: ../../std/vec/struct.Vec.html
///
/// # Examples
///
/// `MaybeUninit<T>` 用於讓不安全程式碼能夠處理未初始化的資料。它是向編譯器
/// 發出的信號，表明這裡的資料*可能*未被初始化：
///
/// ```rust
/// use std::mem::MaybeUninit;
///
/// // Create an explicitly uninitialized reference. The compiler knows that data inside
/// // a `MaybeUninit<T>` may be invalid, and hence this is not UB:
/// let mut x = MaybeUninit::<&i32>::uninit();
/// // Set it to a valid value.
/// x.write(&0);
/// // Extract the initialized data -- this is only allowed *after* properly
/// // initializing `x`!
/// let x = unsafe { x.assume_init() };
/// ```
///
/// 然後編譯器知道不對此程式碼做出任何不正確的假設或最佳化。
///
/// 你可以把 `MaybeUninit<T>` 想成有點像 `Option<T>`，但沒有任何執行時期追蹤
/// 和任何安全檢查。
///
/// ## out 指標
///
/// 你可以使用 `MaybeUninit<T>` 來實作「out 指標」：不是從函式回傳資料，而是
/// 傳入一個指標到某些（未初始化的）記憶體，用來放置結果。當呼叫者控制結果
/// 儲存的記憶體如何分配很重要，並且你想要避免不必要的移動時，這會很有用。
///
/// ```
/// use std::mem::MaybeUninit;
///
/// unsafe fn make_vec(out: *mut Vec<i32>) {
///     // `write` does not drop the old contents, which is important.
///     unsafe { out.write(vec![1, 2, 3]); }
/// }
///
/// let mut v = MaybeUninit::uninit();
/// unsafe { make_vec(v.as_mut_ptr()); }
/// // Now we know `v` is initialized! This also makes sure the vector gets
/// // properly dropped.
/// let v = unsafe { v.assume_init() };
/// assert_eq!(&v, &[1, 2, 3]);
/// ```
///
/// ## 逐元素初始化陣列
///
/// `MaybeUninit<T>` 可以用來逐元素初始化大型陣列：
///
/// ```
/// use std::mem::{self, MaybeUninit};
///
/// let data = {
///     // Create an uninitialized array of `MaybeUninit`.
///     let mut data: [MaybeUninit<Vec<u32>>; 1000] = [const { MaybeUninit::uninit() }; 1000];
///
///     // Dropping a `MaybeUninit` does nothing, so if there is a panic during this loop,
///     // we have a memory leak, but there is no memory safety issue.
///     for elem in &mut data[..] {
///         elem.write(vec![42]);
///     }
///
///     // Everything is initialized. Transmute the array to the
///     // initialized type.
///     unsafe { mem::transmute::<_, [Vec<u32>; 1000]>(data) }
/// };
///
/// assert_eq!(&data[0], &[42]);
/// ```
///
/// 你也可以使用部分初始化的陣列，這在底層資料結構中可能會用到。
///
/// ```
/// use std::mem::MaybeUninit;
///
/// // Create an uninitialized array of `MaybeUninit`.
/// let mut data: [MaybeUninit<String>; 1000] = [const { MaybeUninit::uninit() }; 1000];
/// // Count the number of elements we have assigned.
/// let mut data_len: usize = 0;
///
/// for elem in &mut data[0..500] {
///     elem.write(String::from("hello"));
///     data_len += 1;
/// }
///
/// // For each item in the array, drop if we allocated it.
/// for elem in &mut data[0..data_len] {
///     unsafe { elem.assume_init_drop(); }
/// }
/// ```
///
/// ## 逐欄位初始化結構體
///
/// 你可以使用 `MaybeUninit<T>` 和 [`&raw mut`] 語法來逐欄位初始化結構體：
///
/// ```rust
/// use std::mem::MaybeUninit;
///
/// #[derive(Debug, PartialEq)]
/// pub struct Foo {
///     name: String,
///     list: Vec<u8>,
/// }
///
/// let foo = {
///     let mut uninit: MaybeUninit<Foo> = MaybeUninit::uninit();
///     let ptr = uninit.as_mut_ptr();
///
///     // Initializing the `name` field
///     // Using `write` instead of assignment via `=` to not call `drop` on the
///     // old, uninitialized value.
///     unsafe { (&raw mut (*ptr).name).write("Bob".to_string()); }
///
///     // Initializing the `list` field
///     // If there is a panic here, then the `String` in the `name` field leaks.
///     unsafe { (&raw mut (*ptr).list).write(vec![0, 1, 2]); }
///
///     // All the fields are initialized, so we call `assume_init` to get an initialized Foo.
///     unsafe { uninit.assume_init() }
/// };
///
/// assert_eq!(
///     foo,
///     Foo {
///         name: "Bob".to_string(),
///         list: vec![0, 1, 2]
///     }
/// );
/// ```
/// [`&raw mut`]: https://doc.rust-lang.org/reference/types/pointer.html#r-type.pointer.raw.constructor
/// [ub]: ../../reference/behavior-considered-undefined.html
///
/// # 佈局
///
/// `MaybeUninit<T>` 保證與 `T` 具有相同的大小、對齊和 ABI：
///
/// ```rust
/// use std::mem::MaybeUninit;
/// assert_eq!(size_of::<MaybeUninit<u64>>(), size_of::<u64>());
/// assert_eq!(align_of::<MaybeUninit<u64>>(), align_of::<u64>());
/// ```
///
/// 但請記住，*包含* `MaybeUninit<T>` 的型別不一定有相同的佈局；Rust 通常不
/// 保證 `Foo<T>` 的欄位與 `Foo<U>` 的欄位順序相同，即使 `T` 和 `U` 具有相同
/// 的大小和對齊。此外，因為任何位元值對 `MaybeUninit<T>` 都有效，編譯器不能
/// 應用非零/niche 填充最佳化，可能導致更大的大小：
///
/// ```rust
/// # use std::mem::MaybeUninit;
/// assert_eq!(size_of::<Option<bool>>(), 1);
/// assert_eq!(size_of::<Option<MaybeUninit<bool>>>(), 2);
/// ```
///
/// 如果 `T` 是 FFI 安全的，那麼 `MaybeUninit<T>` 也是如此。
///
/// 雖然 `MaybeUninit` 是 `#[repr(transparent)]`（表明它保證與 `T` 具有相同的
/// 大小、對齊和 ABI），但這*不*改變任何之前的注意事項。`Option<T>` 和
/// `Option<MaybeUninit<T>>` 可能仍然有不同的大小，包含型別為 `T` 的欄位的
/// 型別的佈局（和大小）可能與該欄位為 `MaybeUninit<T>` 時不同。`MaybeUninit`
/// 是聯合體型別，聯合體上的 `#[repr(transparent)]` 是不穩定的（參見
/// [追蹤 issue](https://github.com/rust-lang/rust/issues/60405)）。隨著時間的
/// 推移，聯合體上 `#[repr(transparent)]` 的確切保證可能會演化，`MaybeUninit`
/// 可能會也可能不會保持 `#[repr(transparent)]`。也就是說，`MaybeUninit<T>`
/// 將*始終*保證它與 `T` 具有相同的大小、對齊和 ABI；只是 `MaybeUninit` 實作
/// 該保證的方式可能會演化。
///
/// 注意，即使 `T` 和 `MaybeUninit<T>` 在 ABI 上相容，將 `&mut T` 轉換
/// （transmute）為 `&mut MaybeUninit<T>` 並向安全程式碼暴露仍然是不健全的，
/// 因為這將允許安全程式碼存取未初始化的記憶體：
///
/// ```rust,no_run
/// use core::mem::MaybeUninit;
///
/// fn unsound_transmute<T>(val: &mut T) -> &mut MaybeUninit<T> {
///     unsafe { core::mem::transmute(val) }
/// }
///
/// fn main() {
///     let mut code = 0;
///     let code = &mut code;
///     let code2 = unsound_transmute(code);
///     *code2 = MaybeUninit::uninit();
///     std::process::exit(*code); // UB! Accessing uninitialized memory.
/// }
/// ```
///
/// # 有效性
///
/// `MaybeUninit<T>` 沒有有效性要求——任何適當長度的[位元組][bytes]序列，
/// 無論是已初始化還是未初始化，都是有效的表示。
///
/// 移動或複製 `MaybeUninit<T>` 型別的值（即執行「型別複製」）將精確地保留
/// 值表示中所有非填充位元組的內容，包括[來源][provenance]。
///
/// 因此，`MaybeUninit` 可以用來執行值從型別 `T` 到型別 `MaybeUninit<U>` 再
/// 回到型別 `T` 的往返，同時保留原始值，如果滿足兩個條件。第一，型別 `U`
/// 必須與型別 `T` 具有相同的大小。第二，對於型別 `U` 有填充的所有位元組
/// 偏移量，值表示中對應的位元組必須是未初始化的。
///
/// 例如，由於型別 `[u8; size_of::<T>]` 沒有填充，以下對任何型別 `T` 都是
/// 健全的，並且將回傳原始值：
///
/// ```rust,no_run
/// # use core::mem::{MaybeUninit, transmute};
/// # struct T;
/// fn identity(t: T) -> T {
///     unsafe {
///         let u: MaybeUninit<[u8; size_of::<T>()]> = transmute(t);
///         transmute(u) // OK.
///     }
/// }
/// ```
///
/// 注意：複製包含參考的值可能會隱式地重新借用它們，導致回傳值的來源與原始
/// 值不同。這同樣適用於瑣碎的恆等函式：
///
/// ```rust,no_run
/// fn trivial_identity<T>(t: T) -> T { t }
/// ```
///
/// 注意：移動或複製在填充位元組偏移量處具有已初始化位元組的值，可能會丟失
/// 那些位元組的值，所以雖然原始值將被保留，但值的原始*位元組表示*可能不會。
/// 再次，這同樣適用於 `trivial_identity`。
///
/// 注意：在型別 `U` 在原始值的表示具有已初始化位元組的位元組偏移量處有填充
/// 的情況下執行此往返，可能會產生未定義行為或不同的值。例如，以下是不健全的，
/// 因為 `T` 要求所有位元組都被初始化：
///
/// ```rust,no_run
/// # use core::mem::{MaybeUninit, transmute};
/// #[repr(C)] struct T([u8; 4]);
/// #[repr(C)] struct U(u8, u16);
/// fn unsound_identity(t: T) -> T {
///     unsafe {
///         let u: MaybeUninit<U> = transmute(t);
///         transmute(u) // UB.
///     }
/// }
/// ```
///
/// 相反，以下是健全的，因為 `T` 允許值的表示中有未初始化的位元組，但往返可
/// 能會改變值：
///
/// ```rust,no_run
/// # use core::mem::{MaybeUninit, transmute};
/// #[repr(C)] struct T(MaybeUninit<[u8; 4]>);
/// #[repr(C)] struct U(u8, u16);
/// fn non_identity(t: T) -> T {
///     unsafe {
///         // May lose an initialized byte.
///         let u: MaybeUninit<U> = transmute(t);
///         transmute(u)
///     }
/// }
/// ```
///
/// [bytes]: ../../reference/memory-model.html#bytes
/// [provenance]: crate::ptr#provenance
#[stable(feature = "maybe_uninit", since = "1.36.0")]
// Lang item so we can wrap other types in it. This is useful for coroutines.
#[lang = "maybe_uninit"]
#[derive(Copy)]
#[repr(transparent)]
#[rustc_pub_transparent]
pub union MaybeUninit<T> {
    uninit: (),
    value: ManuallyDrop<T>,
}

#[stable(feature = "maybe_uninit", since = "1.36.0")]
impl<T: Copy> Clone for MaybeUninit<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        // Not calling `T::clone()`, we cannot know if we are initialized enough for that.
        *self
    }
}

// SAFETY: the clone implementation is a copy, see above.
#[doc(hidden)]
#[unstable(feature = "trivial_clone", issue = "none")]
unsafe impl<T> TrivialClone for MaybeUninit<T> where MaybeUninit<T>: Clone {}

#[stable(feature = "maybe_uninit_debug", since = "1.41.0")]
impl<T> fmt::Debug for MaybeUninit<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // NB: there is no `.pad_fmt` so we can't use a simpler `format_args!("MaybeUninit<{..}>").
        let full_name = type_name::<Self>();
        let prefix_len = full_name.find("MaybeUninit").unwrap();
        f.pad(&full_name[prefix_len..])
    }
}

impl<T> MaybeUninit<T> {
    /// 建立一個以給定值初始化的新 `MaybeUninit<T>`。
    /// 對此函式的回傳值呼叫 [`assume_init`] 是安全的。
    ///
    /// 注意，丟棄 `MaybeUninit<T>` 永遠不會呼叫 `T` 的丟棄程式碼。
    /// 你有責任確保如果 `T` 已被初始化，它會被丟棄。
    ///
    /// # Example
    ///
    /// ```
    /// use std::mem::MaybeUninit;
    ///
    /// let v: MaybeUninit<Vec<u8>> = MaybeUninit::new(vec![42]);
    /// # // Prevent leaks for Miri
    /// # unsafe { let _ = MaybeUninit::assume_init(v); }
    /// ```
    ///
    /// [`assume_init`]: MaybeUninit::assume_init
    #[stable(feature = "maybe_uninit", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit", since = "1.36.0")]
    #[must_use = "use `forget` to avoid running Drop code"]
    #[inline(always)]
    pub const fn new(val: T) -> MaybeUninit<T> {
        MaybeUninit { value: ManuallyDrop::new(val) }
    }

    /// 建立一個處於未初始化狀態的新 `MaybeUninit<T>`。
    ///
    /// 注意，丟棄 `MaybeUninit<T>` 永遠不會呼叫 `T` 的丟棄程式碼。
    /// 你有責任確保如果 `T` 已被初始化，它會被丟棄。
    ///
    /// 請參閱[型別層面的說明文件][MaybeUninit]以取得一些範例。
    ///
    /// # Example
    ///
    /// ```
    /// use std::mem::MaybeUninit;
    ///
    /// let v: MaybeUninit<String> = MaybeUninit::uninit();
    /// ```
    #[stable(feature = "maybe_uninit", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit", since = "1.36.0")]
    #[must_use]
    #[inline(always)]
    #[rustc_diagnostic_item = "maybe_uninit_uninit"]
    pub const fn uninit() -> MaybeUninit<T> {
        MaybeUninit { uninit: () }
    }

    /// 建立一個處於未初始化狀態的新 `MaybeUninit<T>`，記憶體以 `0` 位元組填充。
    /// 這是否已構成正確的初始化取決於 `T`。例如，`MaybeUninit::<usize>::zeroed()`
    /// 是已初始化的，但 `MaybeUninit::<&'static i32>::zeroed()` 不是，因為
    /// 參考不能為 null。
    ///
    /// 注意，如果 `T` 有填充位元組，當從此函式回傳 `MaybeUninit<T>` 值時，
    /// 這些位元組*不會*被保留，所以這些位元組將*不*為零。
    ///
    /// 注意，丟棄 `MaybeUninit<T>` 永遠不會呼叫 `T` 的丟棄程式碼。
    /// 你有責任確保如果 `T` 已被初始化，它會被丟棄。
    ///
    /// # Example
    ///
    /// 此函式的正確用法：用零初始化結構體，其中結構體的所有欄位都可以將位元
    /// 模式 0 作為有效值。
    ///
    /// ```rust
    /// use std::mem::MaybeUninit;
    ///
    /// let x = MaybeUninit::<(u8, bool)>::zeroed();
    /// let x = unsafe { x.assume_init() };
    /// assert_eq!(x, (0, false));
    /// ```
    ///
    /// 這可以在 const 上下文中使用，例如用於表示插件注冊的靜態陣列的結尾。
    ///
    /// 此函式的*不正確*用法：當 `0` 不是型別的有效位元模式時呼叫
    /// `x.zeroed().assume_init()`：
    ///
    /// ```rust,no_run
    /// use std::mem::MaybeUninit;
    ///
    /// enum NotZero { One = 1, Two = 2 }
    ///
    /// let x = MaybeUninit::<(u8, NotZero)>::zeroed();
    /// let x = unsafe { x.assume_init() };
    /// // Inside a pair, we create a `NotZero` that does not have a valid discriminant.
    /// // This is undefined behavior. ⚠️
    /// ```
    #[inline]
    #[must_use]
    #[rustc_diagnostic_item = "maybe_uninit_zeroed"]
    #[stable(feature = "maybe_uninit", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit_zeroed", since = "1.75.0")]
    pub const fn zeroed() -> MaybeUninit<T> {
        let mut u = MaybeUninit::<T>::uninit();
        // SAFETY: `u.as_mut_ptr()` points to allocated memory.
        unsafe { u.as_mut_ptr().write_bytes(0u8, 1) };
        u
    }

    /// 設定 `MaybeUninit<T>` 的值。
    ///
    /// 這會覆蓋任何先前的值而不丟棄它，所以除非你想要跳過解構子的執行，
    /// 否則要小心不要使用兩次。為了方便起見，這也會回傳 `self` 的（現在
    /// 已安全初始化的）內容的可變參考。
    ///
    /// 由於內容儲存在 `ManuallyDrop` 中，如果 MaybeUninit 在沒有呼叫
    /// [`assume_init`]、[`assume_init_drop`] 或類似方法的情況下離開作用域，
    /// 內部資料的解構子不會被執行。接收此函式回傳的可變參考的程式碼需要
    /// 記住這一點。Rust 的安全模型將洩漏視為安全的，但它們通常仍然是不
    /// 希望的。話雖如此，可變參考的行為與任何其他可變參考相同，所以向它
    /// 賦新值將丟棄舊內容。
    ///
    /// [`assume_init`]: Self::assume_init
    /// [`assume_init_drop`]: Self::assume_init_drop
    ///
    /// # Examples
    ///
    /// 此方法的正確用法：
    ///
    /// ```rust
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<Vec<u8>>::uninit();
    ///
    /// {
    ///     let hello = x.write((&b"Hello, world!").to_vec());
    ///     // Setting hello does not leak prior allocations, but drops them
    ///     *hello = (&b"Hello").to_vec();
    ///     hello[0] = 'h' as u8;
    /// }
    /// // x is initialized now:
    /// let s = unsafe { x.assume_init() };
    /// assert_eq!(b"hello", s.as_slice());
    /// ```
    ///
    /// 此方法的用法導致洩漏：
    ///
    /// ```rust
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<String>::uninit();
    ///
    /// x.write("Hello".to_string());
    /// # // FIXME(https://github.com/rust-lang/miri/issues/3670):
    /// # // use -Zmiri-disable-leak-check instead of unleaking in tests meant to leak.
    /// # unsafe { MaybeUninit::assume_init_drop(&mut x); }
    /// // This leaks the contained string:
    /// x.write("hello".to_string());
    /// // x is initialized now:
    /// let s = unsafe { x.assume_init() };
    /// ```
    ///
    /// 在某些情況下，此方法可以用來避免不安全程式碼。下面的範例展示了固定
    /// 大小 arena 實作的一部分，該 arena 借出固定的參考。
    /// 使用 `write`，我們可以避免通過原始指標寫入的需要：
    ///
    /// ```rust
    /// use core::pin::Pin;
    /// use core::mem::MaybeUninit;
    ///
    /// struct PinArena<T> {
    ///     memory: Box<[MaybeUninit<T>]>,
    ///     len: usize,
    /// }
    ///
    /// impl <T> PinArena<T> {
    ///     pub fn capacity(&self) -> usize {
    ///         self.memory.len()
    ///     }
    ///     pub fn push(&mut self, val: T) -> Pin<&mut T> {
    ///         if self.len >= self.capacity() {
    ///             panic!("Attempted to push to a full pin arena!");
    ///         }
    ///         let ref_ = self.memory[self.len].write(val);
    ///         self.len += 1;
    ///         unsafe { Pin::new_unchecked(ref_) }
    ///     }
    /// }
    /// ```
    #[inline(always)]
    #[stable(feature = "maybe_uninit_write", since = "1.55.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit_write", since = "1.85.0")]
    pub const fn write(&mut self, val: T) -> &mut T {
        *self = MaybeUninit::new(val);
        // SAFETY: We just initialized this value.
        unsafe { self.assume_init_mut() }
    }

    /// 取得指向包含值的指標。從此指標讀取或將其轉換為參考是未定義行為，除非
    /// `MaybeUninit<T>` 已被初始化。向此指標（非遞移地）指向的記憶體寫入是
    /// 未定義行為（除非在 `UnsafeCell<T>` 內部）。
    ///
    /// # Examples
    ///
    /// 此方法的正確用法：
    ///
    /// ```rust
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<Vec<u32>>::uninit();
    /// x.write(vec![0, 1, 2]);
    /// // Create a reference into the `MaybeUninit<T>`. This is okay because we initialized it.
    /// let x_vec = unsafe { &*x.as_ptr() };
    /// assert_eq!(x_vec.len(), 3);
    /// # // Prevent leaks for Miri
    /// # unsafe { MaybeUninit::assume_init_drop(&mut x); }
    /// ```
    ///
    /// 此方法的*不正確*用法：
    ///
    /// ```rust,no_run
    /// use std::mem::MaybeUninit;
    ///
    /// let x = MaybeUninit::<Vec<u32>>::uninit();
    /// let x_vec = unsafe { &*x.as_ptr() };
    /// // We have created a reference to an uninitialized vector! This is undefined behavior. ⚠️
    /// ```
    ///
    /// （請注意，關於未初始化資料的參考的規則尚未最終確定，但在最終確定之前，
    /// 建議避免使用它們。）
    #[stable(feature = "maybe_uninit", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit_as_ptr", since = "1.59.0")]
    #[rustc_as_ptr]
    #[inline(always)]
    pub const fn as_ptr(&self) -> *const T {
        // `MaybeUninit` and `ManuallyDrop` are both `repr(transparent)` so we can cast the pointer.
        self as *const _ as *const T
    }

    /// 取得指向包含值的可變指標。從此指標讀取或將其轉換為參考是未定義行為，
    /// 除非 `MaybeUninit<T>` 已被初始化。
    ///
    /// # Examples
    ///
    /// 此方法的正確用法：
    ///
    /// ```rust
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<Vec<u32>>::uninit();
    /// x.write(vec![0, 1, 2]);
    /// // Create a reference into the `MaybeUninit<Vec<u32>>`.
    /// // This is okay because we initialized it.
    /// let x_vec = unsafe { &mut *x.as_mut_ptr() };
    /// x_vec.push(3);
    /// assert_eq!(x_vec.len(), 4);
    /// # // Prevent leaks for Miri
    /// # unsafe { MaybeUninit::assume_init_drop(&mut x); }
    /// ```
    ///
    /// 此方法的*不正確*用法：
    ///
    /// ```rust,no_run
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<Vec<u32>>::uninit();
    /// let x_vec = unsafe { &mut *x.as_mut_ptr() };
    /// // We have created a reference to an uninitialized vector! This is undefined behavior. ⚠️
    /// ```
    ///
    /// （請注意，關於未初始化資料的參考的規則尚未最終確定，但在最終確定之前，
    /// 建議避免使用它們。）
    #[stable(feature = "maybe_uninit", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit_as_mut_ptr", since = "1.83.0")]
    #[rustc_as_ptr]
    #[inline(always)]
    pub const fn as_mut_ptr(&mut self) -> *mut T {
        // `MaybeUninit` and `ManuallyDrop` are both `repr(transparent)` so we can cast the pointer.
        self as *mut _ as *mut T
    }

    /// 從 `MaybeUninit<T>` 容器中提取值。這是確保資料被丟棄的好方法，
    /// 因為結果 `T` 會受到正常的丟棄處理。
    ///
    /// # Safety
    ///
    /// 呼叫者有責任保證 `MaybeUninit<T>` 確實處於已初始化的狀態。當內容尚未
    /// 完全初始化時呼叫此方法會立即造成未定義行為。[型別層面的說明文件][inv]
    /// 包含關於此初始化不變量的更多資訊。
    ///
    /// [inv]: #initialization-invariant
    ///
    /// 除此之外，請記住，大多數型別除了在型別層面上被認為已初始化之外，還有
    /// 額外的不變量。例如，`1` 初始化的 [`Vec<T>`] 被認為是已初始化的（在目
    /// 前的實作下；這不構成穩定保證），因為編譯器知道的唯一要求是資料指標必
    /// 須非 null。建立這樣的 `Vec<T>` 不會造成*立即*未定義行為，但會在大多數
    /// 安全操作（包括丟棄它）中造成未定義行為。
    ///
    /// [`Vec<T>`]: ../../std/vec/struct.Vec.html
    ///
    /// # Examples
    ///
    /// 此方法的正確用法：
    ///
    /// ```rust
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<bool>::uninit();
    /// x.write(true);
    /// let x_init = unsafe { x.assume_init() };
    /// assert_eq!(x_init, true);
    /// ```
    ///
    /// 此方法的*不正確*用法：
    ///
    /// ```rust,no_run
    /// use std::mem::MaybeUninit;
    ///
    /// let x = MaybeUninit::<Vec<u32>>::uninit();
    /// let x_init = unsafe { x.assume_init() };
    /// // `x` had not been initialized yet, so this last line caused undefined behavior. ⚠️
    /// ```
    #[stable(feature = "maybe_uninit", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit_assume_init_by_value", since = "1.59.0")]
    #[inline(always)]
    #[rustc_diagnostic_item = "assume_init"]
    #[track_caller]
    pub const unsafe fn assume_init(self) -> T {
        // SAFETY: the caller must guarantee that `self` is initialized.
        // This also means that `self` must be a `value` variant.
        unsafe {
            intrinsics::assert_inhabited::<T>();
            // We do this via a raw ptr read instead of `ManuallyDrop::into_inner` so that there's
            // no trace of `ManuallyDrop` in Miri's error messages here.
            (&raw const self.value).cast::<T>().read()
        }
    }

    /// 從 `MaybeUninit<T>` 容器讀取值。結果 `T` 會受到正常的丟棄處理。
    ///
    /// 在可能的情況下，最好使用 [`assume_init`]，它可以防止複製
    /// `MaybeUninit<T>` 的內容。
    ///
    /// # Safety
    ///
    /// 呼叫者有責任保證 `MaybeUninit<T>` 確實處於已初始化的狀態。當內容尚未
    /// 完全初始化時呼叫此方法會造成未定義行為。[型別層面的說明文件][inv]包含
    /// 關於此初始化不變量的更多資訊。
    ///
    /// 此外，類似於 [`ptr::read`] 函式，此函式建立內容的逐位元複本，無論包含
    /// 的型別是否實作 [`Copy`] 特徵。當使用資料的多個複本時（通過多次呼叫
    /// `assume_init_read`，或先呼叫 `assume_init_read` 再呼叫 [`assume_init`]），
    /// 你有責任確保資料確實可以被複製。
    ///
    /// [inv]: #initialization-invariant
    /// [`assume_init`]: MaybeUninit::assume_init
    ///
    /// # Examples
    ///
    /// 此方法的正確用法：
    ///
    /// ```rust
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<u32>::uninit();
    /// x.write(13);
    /// let x1 = unsafe { x.assume_init_read() };
    /// // `u32` is `Copy`, so we may read multiple times.
    /// let x2 = unsafe { x.assume_init_read() };
    /// assert_eq!(x1, x2);
    ///
    /// let mut x = MaybeUninit::<Option<Vec<u32>>>::uninit();
    /// x.write(None);
    /// let x1 = unsafe { x.assume_init_read() };
    /// // Duplicating a `None` value is okay, so we may read multiple times.
    /// let x2 = unsafe { x.assume_init_read() };
    /// assert_eq!(x1, x2);
    /// ```
    ///
    /// 此方法的*不正確*用法：
    ///
    /// ```rust,no_run
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<Option<Vec<u32>>>::uninit();
    /// x.write(Some(vec![0, 1, 2]));
    /// let x1 = unsafe { x.assume_init_read() };
    /// let x2 = unsafe { x.assume_init_read() };
    /// // We now created two copies of the same vector, leading to a double-free ⚠️ when
    /// // they both get dropped!
    /// ```
    #[stable(feature = "maybe_uninit_extra", since = "1.60.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit_assume_init_read", since = "1.75.0")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn assume_init_read(&self) -> T {
        // SAFETY: the caller must guarantee that `self` is initialized.
        // Reading from `self.as_ptr()` is safe since `self` should be initialized.
        unsafe {
            intrinsics::assert_inhabited::<T>();
            self.as_ptr().read()
        }
    }

    /// 就地丟棄包含的值。
    ///
    /// 如果你擁有 `MaybeUninit` 的擁有權，也可以使用 [`assume_init`] 作為
    /// 替代方案。
    ///
    /// # Safety
    ///
    /// 呼叫者有責任保證 `MaybeUninit<T>` 確實處於已初始化的狀態。當內容尚未
    /// 完全初始化時呼叫此方法會造成未定義行為。
    ///
    /// 除此之外，型別 `T` 的所有額外不變量也必須被滿足，因為 `T`（或其成員）
    /// 的 `Drop` 實作可能依賴於此。例如，將 `Vec<T>` 設為無效但非 null 的地址
    /// 使其被認為是已初始化的（在目前的實作下；這不構成穩定保證），因為編譯
    /// 器知道的唯一要求是資料指標必須非 null。然而，丟棄這樣的 `Vec<T>` 將
    /// 造成未定義行為。
    ///
    /// [`assume_init`]: MaybeUninit::assume_init
    #[stable(feature = "maybe_uninit_extra", since = "1.60.0")]
    #[rustc_const_unstable(feature = "const_drop_in_place", issue = "109342")]
    pub const unsafe fn assume_init_drop(&mut self)
    where
        T: [const] Destruct,
    {
        // SAFETY: the caller must guarantee that `self` is initialized and
        // satisfies all invariants of `T`.
        // Dropping the value in place is safe if that is the case.
        unsafe { ptr::drop_in_place(self.as_mut_ptr()) }
    }

    /// 取得包含值的共享參考。
    ///
    /// 當我們想要存取已被初始化的 `MaybeUninit` 但沒有其擁有權（防止使用
    /// `.assume_init()`）時，這可能非常有用。
    ///
    /// # Safety
    ///
    /// 當內容尚未完全初始化時呼叫此方法會造成未定義行為：呼叫者有責任保證
    /// `MaybeUninit<T>` 確實處於已初始化的狀態。
    ///
    /// # Examples
    ///
    /// ### 此方法的正確用法：
    ///
    /// ```rust
    /// use std::mem::MaybeUninit;
    ///
    /// let mut x = MaybeUninit::<Vec<u32>>::uninit();
    /// # let mut x_mu = x;
    /// # let mut x = &mut x_mu;
    /// // Initialize `x`:
    /// x.write(vec![1, 2, 3]);
    /// // Now that our `MaybeUninit<_>` is known to be initialized, it is okay to
    /// // create a shared reference to it:
    /// let x: &Vec<u32> = unsafe {
    ///     // SAFETY: `x` has been initialized.
    ///     x.assume_init_ref()
    /// };
    /// assert_eq!(x, &vec![1, 2, 3]);
    /// # // Prevent leaks for Miri
    /// # unsafe { MaybeUninit::assume_init_drop(&mut x_mu); }
    /// ```
    ///
    /// ### 此方法的*不正確*用法：
    ///
    /// ```rust,no_run
    /// use std::mem::MaybeUninit;
    ///
    /// let x = MaybeUninit::<Vec<u32>>::uninit();
    /// let x_vec: &Vec<u32> = unsafe { x.assume_init_ref() };
    /// // We have created a reference to an uninitialized vector! This is undefined behavior. ⚠️
    /// ```
    ///
    /// ```rust,no_run
    /// use std::{cell::Cell, mem::MaybeUninit};
    ///
    /// let b = MaybeUninit::<Cell<bool>>::uninit();
    /// // Initialize the `MaybeUninit` using `Cell::set`:
    /// unsafe {
    ///     b.assume_init_ref().set(true);
    ///     //^^^^^^^^^^^^^^^ Reference to an uninitialized `Cell<bool>`: UB!
    /// }
    /// ```
    #[stable(feature = "maybe_uninit_ref", since = "1.55.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit_assume_init_ref", since = "1.59.0")]
    #[inline(always)]
    pub const unsafe fn assume_init_ref(&self) -> &T {
        // SAFETY: the caller must guarantee that `self` is initialized.
        // This also means that `self` must be a `value` variant.
        unsafe {
            intrinsics::assert_inhabited::<T>();
            &*self.as_ptr()
        }
    }

    /// 取得包含值的可變（唯一）參考。
    ///
    /// 當我們想要存取已被初始化的 `MaybeUninit` 但沒有其擁有權（防止使用
    /// `.assume_init()`）時，這可能非常有用。
    ///
    /// # Safety
    ///
    /// 當內容尚未完全初始化時呼叫此方法會造成未定義行為：呼叫者有責任保證
    /// `MaybeUninit<T>` 確實處於已初始化的狀態。例如，`.assume_init_mut()`
    /// 不能用來初始化 `MaybeUninit`。
    ///
    /// # Examples
    ///
    /// ### 此方法的正確用法：
    ///
    /// ```rust
    /// # #![allow(unexpected_cfgs)]
    /// use std::mem::MaybeUninit;
    ///
    /// # unsafe extern "C" fn initialize_buffer(buf: *mut [u8; 1024]) { unsafe { *buf = [0; 1024] } }
    /// # #[cfg(FALSE)]
    /// extern "C" {
    ///     /// Initializes *all* the bytes of the input buffer.
    ///     fn initialize_buffer(buf: *mut [u8; 1024]);
    /// }
    ///
    /// let mut buf = MaybeUninit::<[u8; 1024]>::uninit();
    ///
    /// // Initialize `buf`:
    /// unsafe { initialize_buffer(buf.as_mut_ptr()); }
    /// // Now we know that `buf` has been initialized, so we could `.assume_init()` it.
    /// // However, using `.assume_init()` may trigger a `memcpy` of the 1024 bytes.
    /// // To assert our buffer has been initialized without copying it, we upgrade
    /// // the `&mut MaybeUninit<[u8; 1024]>` to a `&mut [u8; 1024]`:
    /// let buf: &mut [u8; 1024] = unsafe {
    ///     // SAFETY: `buf` has been initialized.
    ///     buf.assume_init_mut()
    /// };
    ///
    /// // Now we can use `buf` as a normal slice:
    /// buf.sort_unstable();
    /// assert!(
    ///     buf.windows(2).all(|pair| pair[0] <= pair[1]),
    ///     "buffer is sorted",
    /// );
    /// ```
    ///
    /// ### 此方法的*不正確*用法：
    ///
    /// 你不能使用 `.assume_init_mut()` 來初始化值：
    ///
    /// ```rust,no_run
    /// use std::mem::MaybeUninit;
    ///
    /// let mut b = MaybeUninit::<bool>::uninit();
    /// unsafe {
    ///     *b.assume_init_mut() = true;
    ///     // We have created a (mutable) reference to an uninitialized `bool`!
    ///     // This is undefined behavior. ⚠️
    /// }
    /// ```
    ///
    /// 例如，你不能[`Read`][Read]到未初始化的緩衝區：
    ///
    /// [`Read`]: ../../std/io/trait.Read.html
    ///
    /// ```rust,no_run
    /// use std::{io, mem::MaybeUninit};
    ///
    /// fn read_chunk (reader: &'_ mut dyn io::Read) -> io::Result<[u8; 64]>
    /// {
    ///     let mut buffer = MaybeUninit::<[u8; 64]>::uninit();
    ///     reader.read_exact(unsafe { buffer.assume_init_mut() })?;
    ///     //                         ^^^^^^^^^^^^^^^^^^^^^^^^
    ///     // (mutable) reference to uninitialized memory!
    ///     // This is undefined behavior.
    ///     Ok(unsafe { buffer.assume_init() })
    /// }
    /// ```
    ///
    /// 也不能使用直接欄位存取來逐欄位漸進初始化：
    ///
    /// ```rust,no_run
    /// use std::{mem::MaybeUninit, ptr};
    ///
    /// struct Foo {
    ///     a: u32,
    ///     b: u8,
    /// }
    ///
    /// let foo: Foo = unsafe {
    ///     let mut foo = MaybeUninit::<Foo>::uninit();
    ///     ptr::write(&mut foo.assume_init_mut().a as *mut u32, 1337);
    ///     //              ^^^^^^^^^^^^^^^^^^^^^
    ///     // (mutable) reference to uninitialized memory!
    ///     // This is undefined behavior.
    ///     ptr::write(&mut foo.assume_init_mut().b as *mut u8, 42);
    ///     //              ^^^^^^^^^^^^^^^^^^^^^
    ///     // (mutable) reference to uninitialized memory!
    ///     // This is undefined behavior.
    ///     foo.assume_init()
    /// };
    /// ```
    #[stable(feature = "maybe_uninit_ref", since = "1.55.0")]
    #[rustc_const_stable(feature = "const_maybe_uninit_assume_init", since = "1.84.0")]
    #[inline(always)]
    pub const unsafe fn assume_init_mut(&mut self) -> &mut T {
        // SAFETY: the caller must guarantee that `self` is initialized.
        // This also means that `self` must be a `value` variant.
        unsafe {
            intrinsics::assert_inhabited::<T>();
            &mut *self.as_mut_ptr()
        }
    }

    /// 從 `MaybeUninit` 容器的陣列中提取值。
    ///
    /// # Safety
    ///
    /// 呼叫者有責任保證陣列的所有元素都處於已初始化的狀態。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_array_assume_init)]
    /// use std::mem::MaybeUninit;
    ///
    /// let mut array: [MaybeUninit<i32>; 3] = [MaybeUninit::uninit(); 3];
    /// array[0].write(0);
    /// array[1].write(1);
    /// array[2].write(2);
    ///
    /// // SAFETY: Now safe as we initialised all elements
    /// let array = unsafe {
    ///     MaybeUninit::array_assume_init(array)
    /// };
    ///
    /// assert_eq!(array, [0, 1, 2]);
    /// ```
    #[unstable(feature = "maybe_uninit_array_assume_init", issue = "96097")]
    #[inline(always)]
    #[track_caller]
    pub const unsafe fn array_assume_init<const N: usize>(array: [Self; N]) -> [T; N] {
        // SAFETY:
        // * The caller guarantees that all elements of the array are initialized
        // * `MaybeUninit<T>` and T are guaranteed to have the same layout
        // * `MaybeUninit` does not drop, so there are no double-frees
        // And thus the conversion is safe
        unsafe {
            intrinsics::assert_inhabited::<[T; N]>();
            intrinsics::transmute_unchecked(array)
        }
    }

    /// 回傳此 `MaybeUninit` 的內容作為可能未初始化位元組的切片。
    ///
    /// 注意，即使 `MaybeUninit` 的內容已被初始化，值仍可能包含未被初始化的
    /// 填充位元組。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_as_bytes)]
    /// use std::mem::MaybeUninit;
    ///
    /// let val = 0x12345678_i32;
    /// let uninit = MaybeUninit::new(val);
    /// let uninit_bytes = uninit.as_bytes();
    /// let bytes = unsafe { uninit_bytes.assume_init_ref() };
    /// assert_eq!(bytes, val.to_ne_bytes());
    /// ```
    #[unstable(feature = "maybe_uninit_as_bytes", issue = "93092")]
    pub const fn as_bytes(&self) -> &[MaybeUninit<u8>] {
        // SAFETY: MaybeUninit<u8> is always valid, even for padding bytes
        unsafe {
            slice::from_raw_parts(self.as_ptr().cast::<MaybeUninit<u8>>(), super::size_of::<T>())
        }
    }

    /// 回傳此 `MaybeUninit` 的內容作為可能未初始化位元組的可變切片。
    ///
    /// 注意，即使 `MaybeUninit` 的內容已被初始化，值仍可能包含未被初始化的
    /// 填充位元組。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_as_bytes)]
    /// use std::mem::MaybeUninit;
    ///
    /// let val = 0x12345678_i32;
    /// let mut uninit = MaybeUninit::new(val);
    /// let uninit_bytes = uninit.as_bytes_mut();
    /// if cfg!(target_endian = "little") {
    ///     uninit_bytes[0].write(0xcd);
    /// } else {
    ///     uninit_bytes[3].write(0xcd);
    /// }
    /// let val2 = unsafe { uninit.assume_init() };
    /// assert_eq!(val2, 0x123456cd);
    /// ```
    #[unstable(feature = "maybe_uninit_as_bytes", issue = "93092")]
    pub const fn as_bytes_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        // SAFETY: MaybeUninit<u8> is always valid, even for padding bytes
        unsafe {
            slice::from_raw_parts_mut(
                self.as_mut_ptr().cast::<MaybeUninit<u8>>(),
                super::size_of::<T>(),
            )
        }
    }
}

impl<T> [MaybeUninit<T>] {
    /// 將元素從 `src` 複製到 `self`，
    /// 回傳 `self` 現在已初始化內容的可變參考。
    ///
    /// 如果 `T` 未實作 `Copy`，請改用 [`write_clone_of_slice`]。
    ///
    /// 這類似於 [`slice::copy_from_slice`]。
    ///
    /// # Panics
    ///
    /// 如果兩個切片的長度不同，此函式將會 panic。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::mem::MaybeUninit;
    ///
    /// let mut dst = [MaybeUninit::uninit(); 32];
    /// let src = [0; 32];
    ///
    /// let init = dst.write_copy_of_slice(&src);
    ///
    /// assert_eq!(init, src);
    /// ```
    ///
    /// ```
    /// let mut vec = Vec::with_capacity(32);
    /// let src = [0; 16];
    ///
    /// vec.spare_capacity_mut()[..src.len()].write_copy_of_slice(&src);
    ///
    /// // SAFETY: we have just copied all the elements of len into the spare capacity
    /// // the first src.len() elements of the vec are valid now.
    /// unsafe {
    ///     vec.set_len(src.len());
    /// }
    ///
    /// assert_eq!(vec, src);
    /// ```
    ///
    /// [`write_clone_of_slice`]: slice::write_clone_of_slice
    #[stable(feature = "maybe_uninit_write_slice", since = "1.93.0")]
    #[rustc_const_stable(feature = "maybe_uninit_write_slice", since = "1.93.0")]
    pub const fn write_copy_of_slice(&mut self, src: &[T]) -> &mut [T]
    where
        T: Copy,
    {
        // SAFETY: &[T] and &[MaybeUninit<T>] have the same layout
        let uninit_src: &[MaybeUninit<T>] = unsafe { super::transmute(src) };

        self.copy_from_slice(uninit_src);

        // SAFETY: Valid elements have just been copied into `self` so it is initialized
        unsafe { self.assume_init_mut() }
    }

    /// 將元素從 `src` 複製（clone）到 `self`，
    /// 回傳 `self` 現在已初始化內容的可變參考。
    /// 任何已初始化的元素不會被丟棄。
    ///
    /// 如果 `T` 實作 `Copy`，請改用 [`write_copy_of_slice`]。
    ///
    /// 這類似於 [`slice::clone_from_slice`]，但不丟棄既有元素。
    ///
    /// # Panics
    ///
    /// 如果兩個切片的長度不同，或者 `Clone` 的實作 panic，此函式將會 panic。
    ///
    /// 如果發生 panic，已複製的元素將被丟棄。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::mem::MaybeUninit;
    ///
    /// let mut dst = [const { MaybeUninit::uninit() }; 5];
    /// let src = ["wibbly", "wobbly", "timey", "wimey", "stuff"].map(|s| s.to_string());
    ///
    /// let init = dst.write_clone_of_slice(&src);
    ///
    /// assert_eq!(init, src);
    ///
    /// # // Prevent leaks for Miri
    /// # unsafe { std::ptr::drop_in_place(init); }
    /// ```
    ///
    /// ```
    /// let mut vec = Vec::with_capacity(32);
    /// let src = ["rust", "is", "a", "pretty", "cool", "language"].map(|s| s.to_string());
    ///
    /// vec.spare_capacity_mut()[..src.len()].write_clone_of_slice(&src);
    ///
    /// // SAFETY: we have just cloned all the elements of len into the spare capacity
    /// // the first src.len() elements of the vec are valid now.
    /// unsafe {
    ///     vec.set_len(src.len());
    /// }
    ///
    /// assert_eq!(vec, src);
    /// ```
    ///
    /// [`write_copy_of_slice`]: slice::write_copy_of_slice
    #[stable(feature = "maybe_uninit_write_slice", since = "1.93.0")]
    pub fn write_clone_of_slice(&mut self, src: &[T]) -> &mut [T]
    where
        T: Clone,
    {
        // unlike copy_from_slice this does not call clone_from_slice on the slice
        // this is because `MaybeUninit<T: Clone>` does not implement Clone.

        assert_eq!(self.len(), src.len(), "destination and source slices have different lengths");

        // NOTE: We need to explicitly slice them to the same length
        // for bounds checking to be elided, and the optimizer will
        // generate memcpy for simple cases (for example T = u8).
        let len = self.len();
        let src = &src[..len];

        // guard is needed b/c panic might happen during a clone
        let mut guard = Guard { slice: self, initialized: 0 };

        for i in 0..len {
            guard.slice[i].write(src[i].clone());
            guard.initialized += 1;
        }

        super::forget(guard);

        // SAFETY: Valid elements have just been written into `self` so it is initialized
        unsafe { self.assume_init_mut() }
    }

    /// 用 `value` 的複製（clone）填充切片，回傳現在已初始化的切片內容的可變
    /// 參考。任何先前已初始化的元素不會被丟棄。
    ///
    /// 這類似於 [`slice::fill`]。
    ///
    /// # Panics
    ///
    /// 如果任何 `Clone` 呼叫 panic，此函式將會 panic。
    ///
    /// 如果發生 panic，此操作期間先前已初始化的任何元素將被丟棄。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_fill)]
    /// use std::mem::MaybeUninit;
    ///
    /// let mut buf = [const { MaybeUninit::uninit() }; 10];
    /// let initialized = buf.write_filled(1);
    /// assert_eq!(initialized, &mut [1; 10]);
    /// ```
    #[doc(alias = "memset")]
    #[unstable(feature = "maybe_uninit_fill", issue = "117428")]
    pub fn write_filled(&mut self, value: T) -> &mut [T]
    where
        T: Clone,
    {
        SpecFill::spec_fill(self, value);
        // SAFETY: Valid elements have just been filled into `self` so it is initialized
        unsafe { self.assume_init_mut() }
    }

    /// 用閉包為每個索引回傳的元素填充切片。
    ///
    /// 此方法使用閉包建立新值。如果你想要複製（`Clone`）給定的值，請使用
    /// [slice::write_filled]。如果你想要使用 `Default` 特徵生成值，可以傳入
    /// [`|_| Default::default()`][Default::default] 作為參數。
    ///
    /// # Panics
    ///
    /// 如果提供的閉包的任何呼叫 panic，此函式將會 panic。
    ///
    /// 如果發生 panic，此操作期間先前已初始化的任何元素將被丟棄。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_fill)]
    /// use std::mem::MaybeUninit;
    ///
    /// let mut buf = [const { MaybeUninit::<usize>::uninit() }; 5];
    /// let initialized = buf.write_with(|idx| idx + 1);
    /// assert_eq!(initialized, &mut [1, 2, 3, 4, 5]);
    /// ```
    #[unstable(feature = "maybe_uninit_fill", issue = "117428")]
    pub fn write_with<F>(&mut self, mut f: F) -> &mut [T]
    where
        F: FnMut(usize) -> T,
    {
        let mut guard = Guard { slice: self, initialized: 0 };

        for (idx, element) in guard.slice.iter_mut().enumerate() {
            element.write(f(idx));
            guard.initialized += 1;
        }

        super::forget(guard);

        // SAFETY: Valid elements have just been written into `this` so it is initialized
        unsafe { self.assume_init_mut() }
    }

    /// 用迭代器產生的元素填充切片，直到所有元素都被初始化或迭代器耗盡為止。
    ///
    /// 回傳兩個切片。第一個切片包含原始切片的已初始化部分。第二個切片是原始
    /// 切片中仍然未初始化的剩餘部分。
    ///
    /// # Panics
    ///
    /// 如果迭代器的 `next` 函式 panic，此函式將會 panic。
    ///
    /// 如果發生 panic，此操作期間先前已初始化的任何元素將被丟棄。
    ///
    /// # Examples
    ///
    /// 完全填充切片：
    ///
    /// ```
    /// #![feature(maybe_uninit_fill)]
    /// use std::mem::MaybeUninit;
    ///
    /// let mut buf = [const { MaybeUninit::uninit() }; 5];
    ///
    /// let iter = [1, 2, 3].into_iter().cycle();
    /// let (initialized, remainder) = buf.write_iter(iter);
    ///
    /// assert_eq!(initialized, &mut [1, 2, 3, 1, 2]);
    /// assert_eq!(remainder.len(), 0);
    /// ```
    ///
    /// 部分填充切片：
    ///
    /// ```
    /// #![feature(maybe_uninit_fill)]
    /// use std::mem::MaybeUninit;
    ///
    /// let mut buf = [const { MaybeUninit::uninit() }; 5];
    /// let iter = [1, 2];
    /// let (initialized, remainder) = buf.write_iter(iter);
    ///
    /// assert_eq!(initialized, &mut [1, 2]);
    /// assert_eq!(remainder.len(), 3);
    /// ```
    ///
    /// 填充切片後檢查迭代器：
    ///
    /// ```
    /// #![feature(maybe_uninit_fill)]
    /// use std::mem::MaybeUninit;
    ///
    /// let mut buf = [const { MaybeUninit::uninit() }; 3];
    /// let mut iter = [1, 2, 3, 4, 5].into_iter();
    /// let (initialized, remainder) = buf.write_iter(iter.by_ref());
    ///
    /// assert_eq!(initialized, &mut [1, 2, 3]);
    /// assert_eq!(remainder.len(), 0);
    /// assert_eq!(iter.as_slice(), &[4, 5]);
    /// ```
    #[unstable(feature = "maybe_uninit_fill", issue = "117428")]
    pub fn write_iter<I>(&mut self, it: I) -> (&mut [T], &mut [MaybeUninit<T>])
    where
        I: IntoIterator<Item = T>,
    {
        let iter = it.into_iter();
        let mut guard = Guard { slice: self, initialized: 0 };

        for (element, val) in guard.slice.iter_mut().zip(iter) {
            element.write(val);
            guard.initialized += 1;
        }

        let initialized_len = guard.initialized;
        super::forget(guard);

        // SAFETY: guard.initialized <= self.len()
        let (initted, remainder) = unsafe { self.split_at_mut_unchecked(initialized_len) };

        // SAFETY: Valid elements have just been written into `init`, so that portion
        // of `this` is initialized.
        (unsafe { initted.assume_init_mut() }, remainder)
    }

    /// 回傳此 `MaybeUninit` 的內容作為可能未初始化位元組的切片。
    ///
    /// 注意，即使 `MaybeUninit` 的內容已被初始化，值仍可能包含未被初始化的
    /// 填充位元組。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_as_bytes)]
    /// use std::mem::MaybeUninit;
    ///
    /// let uninit = [MaybeUninit::new(0x1234u16), MaybeUninit::new(0x5678u16)];
    /// let uninit_bytes = uninit.as_bytes();
    /// let bytes = unsafe { uninit_bytes.assume_init_ref() };
    /// let val1 = u16::from_ne_bytes(bytes[0..2].try_into().unwrap());
    /// let val2 = u16::from_ne_bytes(bytes[2..4].try_into().unwrap());
    /// assert_eq!(&[val1, val2], &[0x1234u16, 0x5678u16]);
    /// ```
    #[unstable(feature = "maybe_uninit_as_bytes", issue = "93092")]
    pub const fn as_bytes(&self) -> &[MaybeUninit<u8>] {
        // SAFETY: MaybeUninit<u8> is always valid, even for padding bytes
        unsafe {
            slice::from_raw_parts(self.as_ptr().cast::<MaybeUninit<u8>>(), super::size_of_val(self))
        }
    }

    /// 回傳此 `MaybeUninit` 切片的內容作為可能未初始化位元組的可變切片。
    ///
    /// 注意，即使 `MaybeUninit` 的內容已被初始化，值仍可能包含未被初始化的
    /// 填充位元組。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_as_bytes)]
    /// use std::mem::MaybeUninit;
    ///
    /// let mut uninit = [MaybeUninit::<u16>::uninit(), MaybeUninit::<u16>::uninit()];
    /// let uninit_bytes = uninit.as_bytes_mut();
    /// uninit_bytes.write_copy_of_slice(&[0x12, 0x34, 0x56, 0x78]);
    /// let vals = unsafe { uninit.assume_init_ref() };
    /// if cfg!(target_endian = "little") {
    ///     assert_eq!(vals, &[0x3412u16, 0x7856u16]);
    /// } else {
    ///     assert_eq!(vals, &[0x1234u16, 0x5678u16]);
    /// }
    /// ```
    #[unstable(feature = "maybe_uninit_as_bytes", issue = "93092")]
    pub const fn as_bytes_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        // SAFETY: MaybeUninit<u8> is always valid, even for padding bytes
        unsafe {
            slice::from_raw_parts_mut(
                self.as_mut_ptr() as *mut MaybeUninit<u8>,
                super::size_of_val(self),
            )
        }
    }

    /// 就地丟棄包含的值。
    ///
    /// # Safety
    ///
    /// 呼叫者有責任保證切片中的每個 `MaybeUninit<T>` 都確實處於已初始化的
    /// 狀態。當內容尚未完全初始化時呼叫此方法會造成未定義行為。
    ///
    /// 除此之外，型別 `T` 的所有額外不變量也必須被滿足，因為 `T`（或其成員）
    /// 的 `Drop` 實作可能依賴於此。例如，將 `Vec<T>` 設為無效但非 null 的地
    /// 址使其被認為是已初始化的（在目前的實作下；這不構成穩定保證），因為編
    /// 譯器知道的唯一要求是資料指標必須非 null。然而，丟棄這樣的 `Vec<T>`
    /// 將造成未定義行為。
    #[stable(feature = "maybe_uninit_slice", since = "1.93.0")]
    #[inline(always)]
    #[rustc_const_unstable(feature = "const_drop_in_place", issue = "109342")]
    pub const unsafe fn assume_init_drop(&mut self)
    where
        T: [const] Destruct,
    {
        if !self.is_empty() {
            // SAFETY: the caller must guarantee that every element of `self`
            // is initialized and satisfies all invariants of `T`.
            // Dropping the value in place is safe if that is the case.
            unsafe { ptr::drop_in_place(self as *mut [MaybeUninit<T>] as *mut [T]) }
        }
    }

    /// 取得包含值的共享參考。
    ///
    /// # Safety
    ///
    /// 當內容尚未完全初始化時呼叫此方法會造成未定義行為：呼叫者有責任保證
    /// 切片中的每個 `MaybeUninit<T>` 都確實處於已初始化的狀態。
    #[stable(feature = "maybe_uninit_slice", since = "1.93.0")]
    #[rustc_const_stable(feature = "maybe_uninit_slice", since = "1.93.0")]
    #[inline(always)]
    pub const unsafe fn assume_init_ref(&self) -> &[T] {
        // SAFETY: casting `slice` to a `*const [T]` is safe since the caller guarantees that
        // `slice` is initialized, and `MaybeUninit` is guaranteed to have the same layout as `T`.
        // The pointer obtained is valid since it refers to memory owned by `slice` which is a
        // reference and thus guaranteed to be valid for reads.
        unsafe { &*(self as *const Self as *const [T]) }
    }

    /// 取得包含值的可變（唯一）參考。
    ///
    /// # Safety
    ///
    /// 當內容尚未完全初始化時呼叫此方法會造成未定義行為：呼叫者有責任保證
    /// 切片中的每個 `MaybeUninit<T>` 都確實處於已初始化的狀態。例如，
    /// `.assume_init_mut()` 不能用來初始化 `MaybeUninit` 切片。
    #[stable(feature = "maybe_uninit_slice", since = "1.93.0")]
    #[rustc_const_stable(feature = "maybe_uninit_slice", since = "1.93.0")]
    #[inline(always)]
    pub const unsafe fn assume_init_mut(&mut self) -> &mut [T] {
        // SAFETY: similar to safety notes for `slice_get_ref`, but we have a
        // mutable reference which is also guaranteed to be valid for writes.
        unsafe { &mut *(self as *mut Self as *mut [T]) }
    }
}

impl<T, const N: usize> MaybeUninit<[T; N]> {
    /// 將 `MaybeUninit<[T; N]>` 轉置為 `[MaybeUninit<T>; N]`。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_uninit_array_transpose)]
    /// # use std::mem::MaybeUninit;
    ///
    /// let data: [MaybeUninit<u8>; 1000] = MaybeUninit::uninit().transpose();
    /// ```
    #[unstable(feature = "maybe_uninit_uninit_array_transpose", issue = "96097")]
    #[inline]
    pub const fn transpose(self) -> [MaybeUninit<T>; N] {
        // SAFETY: T and MaybeUninit<T> have the same layout
        unsafe { intrinsics::transmute_unchecked(self) }
    }
}

impl<T, const N: usize> [MaybeUninit<T>; N] {
    /// 將 `[MaybeUninit<T>; N]` 轉置為 `MaybeUninit<[T; N]>`。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(maybe_uninit_uninit_array_transpose)]
    /// # use std::mem::MaybeUninit;
    ///
    /// let data = [MaybeUninit::<u8>::uninit(); 1000];
    /// let data: MaybeUninit<[u8; 1000]> = data.transpose();
    /// ```
    #[unstable(feature = "maybe_uninit_uninit_array_transpose", issue = "96097")]
    #[inline]
    pub const fn transpose(self) -> MaybeUninit<[T; N]> {
        // SAFETY: T and MaybeUninit<T> have the same layout
        unsafe { intrinsics::transmute_unchecked(self) }
    }
}

struct Guard<'a, T> {
    slice: &'a mut [MaybeUninit<T>],
    initialized: usize,
}

impl<'a, T> Drop for Guard<'a, T> {
    fn drop(&mut self) {
        let initialized_part = &mut self.slice[..self.initialized];
        // SAFETY: this raw sub-slice will contain only initialized objects.
        unsafe {
            initialized_part.assume_init_drop();
        }
    }
}

trait SpecFill<T> {
    fn spec_fill(&mut self, value: T);
}

impl<T: Clone> SpecFill<T> for [MaybeUninit<T>] {
    default fn spec_fill(&mut self, value: T) {
        let mut guard = Guard { slice: self, initialized: 0 };

        if let Some((last, elems)) = guard.slice.split_last_mut() {
            for el in elems {
                el.write(value.clone());
                guard.initialized += 1;
            }

            last.write(value);
        }
        super::forget(guard);
    }
}

impl<T: TrivialClone> SpecFill<T> for [MaybeUninit<T>] {
    fn spec_fill(&mut self, value: T) {
        // SAFETY: because `T` is `TrivialClone`, this is equivalent to calling
        // `T::clone` for every element. Notably, `TrivialClone` also implies
        // that the `clone` implementation will not panic, so we can avoid
        // initialization guards and such.
        self.fill_with(|| MaybeUninit::new(unsafe { ptr::read(&value) }));
    }
}
