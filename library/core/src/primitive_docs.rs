#[rustc_doc_primitive = "bool"]
#[doc(alias = "true")]
#[doc(alias = "false")]
/// 布林型別。
///
/// `bool` 代表一個只能是 [`true`] 或 [`false`] 的值。若您將 `bool` 轉型為整數，
/// [`true`] 將為 1，[`false`] 將為 0。
///
/// # 基本用法
///
/// `bool` 實作了各種特徵，如 [`BitAnd`]、[`BitOr`]、[`Not`] 等，
/// 允許我們使用 `&`、`|` 和 `!` 進行布林運算。
///
/// [`if`] 需要一個 `bool` 值作為條件。[`assert!`] 是測試中的重要巨集，
/// 它檢查表達式是否為 [`true`]，若不是則 panic。
///
/// ```
/// let bool_val = true & false | false;
/// assert!(!bool_val);
/// ```
///
/// [`true`]: ../std/keyword.true.html
/// [`false`]: ../std/keyword.false.html
/// [`BitAnd`]: ops::BitAnd
/// [`BitOr`]: ops::BitOr
/// [`Not`]: ops::Not
/// [`if`]: ../std/keyword.if.html
///
/// # Examples
///
/// `bool` 用法的簡單範例：
///
/// ```
/// let praise_the_borrow_checker = true;
///
/// // using the `if` conditional
/// if praise_the_borrow_checker {
///     println!("oh, yeah!");
/// } else {
///     println!("what?!!");
/// }
///
/// // ... or, a match pattern
/// match praise_the_borrow_checker {
///     true => println!("keep praising!"),
///     false => println!("you should praise!"),
/// }
/// ```
///
/// 另外，由於 `bool` 實作了 [`Copy`] 特徵，
/// 我們不必擔心移動語義（就像整數和浮點數基本型別一樣）。
///
/// 以下是 `bool` 轉型為整數型別的範例：
///
/// ```
/// assert_eq!(true as i32, 1);
/// assert_eq!(false as i32, 0);
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_bool {}

#[rustc_doc_primitive = "never"]
#[doc(alias = "!")]
//
/// `!` 型別，也稱為「never」。
///
/// `!` 代表永遠不會解析為任何值的計算型別。例如，
/// [`exit`] 函數 `fn exit(code: i32) -> !` 退出程式而不回傳，因此回傳型別為 `!`。
///
/// `break`、`continue` 和 `return` 表達式也具有 `!` 型別。例如我們可以這樣寫：
///
/// ```
/// #![feature(never_type)]
/// # fn foo() -> u32 {
/// let x: ! = {
///     return 123
/// };
/// # }
/// ```
///
/// 雖然這裡的 `let` 毫無意義，但它說明了 `!` 的含義。
/// 由於 `x` 永遠不會被賦值（因為 `return` 從整個函數回傳），`x` 可以被賦予型別 `!`。
/// 我們也可以用 `panic!` 或無限 `loop` 替換 `return 123`，程式碼仍然有效。
///
/// `!` 更現實的用途如下：
///
/// ```
/// # fn get_a_number() -> Option<u32> { None }
/// # loop {
/// let num: u32 = match get_a_number() {
///     Some(num) => num,
///     None => break,
/// };
/// # }
/// ```
///
/// 兩個匹配分支都必須產生 [`u32`] 型別的值，但由於 `break` 永遠不產生任何值，
/// 我們知道它永遠不會產生非 [`u32`] 的值。這說明了 `!` 型別的另一個行為：
/// 型別為 `!` 的表達式會強制轉型為任何其他型別。
///
/// [`u32`]: prim@u32
/// [`exit`]: ../std/process/fn.exit.html
///
/// # `!` 與泛型
///
/// ## 不可失敗的錯誤
///
/// 您最常看到 `!` 明確使用的地方是在泛型程式碼中。考慮 [`FromStr`] 特徵：
///
/// ```
/// trait FromStr: Sized {
///     type Err;
///     fn from_str(s: &str) -> Result<Self, Self::Err>;
/// }
/// ```
///
/// 當為 [`String`] 實作此特徵時，我們需要為 [`Err`] 選擇一個型別。
/// 由於將字串轉換為字串永遠不會導致錯誤，因此適合的型別是 `!`。
/// （目前實際使用的型別是一個無變體的列舉，但這只是因為 `!` 是後來才添加到 Rust 中的，
/// 未來可能會改變。）當 [`Err`] 型別為 `!` 時，若我們因某原因必須呼叫
/// [`String::from_str`]，結果將是 [`Result<String, !>`]，我們可以這樣解包：
///
/// ```
/// use std::str::FromStr;
/// let Ok(s) = String::from_str("hello");
/// ```
///
/// 由於 [`Err`] 變體包含 `!`，它永遠不會發生。這意味著我們只需取 [`Ok`] 變體，
/// 就能對 [`Result<T, !>`] 進行窮舉匹配。這說明了 `!` 的另一個行為：
/// 它可以用來「刪除」泛型型別（如 `Result`）中的某些列舉變體。
///
/// ## 無限迴圈
///
/// 雖然 [`Result<T, !>`] 對於移除錯誤非常有用，但 `!` 也可用於移除成功。
/// 若我們將 [`Result<T, !>`] 理解為「若此函數回傳，則它沒有出錯」，
/// 我們也能直觀地理解 [`Result<!, E>`]：若函數回傳，它*確實*出錯了。
///
/// 例如，考慮一個簡單 Web 伺服器的情況，可以簡化為：
///
/// ```ignore (hypothetical-example)
/// loop {
///     let (client, request) = get_request().expect("disconnected");
///     let response = request.process();
///     response.send(client);
/// }
/// ```
///
/// 目前這不理想，因為每當無法獲得新連線時，我們只是 panic。
/// 相反，我們希望追蹤此錯誤，如下所示：
///
/// ```ignore (hypothetical-example)
/// loop {
///     match get_request() {
///         Err(err) => break err,
///         Ok((client, request)) => {
///             let response = request.process();
///             response.send(client);
///         },
///     }
/// }
/// ```
///
/// 現在，當伺服器斷線時，我們以錯誤退出迴圈而不是 panic。
/// 雖然直觀上可能是直接回傳錯誤，但我們可能更希望將其包裝在 [`Result<!, E>`] 中：
///
/// ```ignore (hypothetical-example)
/// fn server_loop() -> Result<!, ConnectionError> {
///     loop {
///         let (client, request) = get_request()?;
///         let response = request.process();
///         response.send(client);
///     }
/// }
/// ```
///
/// 現在，我們可以使用 `?` 代替 `match`，回傳型別也更有意義：
/// 若迴圈停止，則表示發生了錯誤。我們甚至不必將迴圈包裝在 `Ok` 中，
/// 因為 `!` 會自動強制轉型為 `Result<!, ConnectionError>`。
///
/// [`String::from_str`]: str::FromStr::from_str
/// [`String`]: ../std/string/struct.String.html
/// [`FromStr`]: str::FromStr
///
/// # `!` 與特徵
///
/// 在編寫自己的特徵時，只要有一個明顯不會 `panic!` 的實作，`!` 就應該有對應的 `impl`。
/// 原因是，若 `!` 沒有 `Trait` 的 `impl`，回傳 `impl Trait` 的函數就無法以發散作為其唯一程式碼路徑。
/// 換句話說，它們無法從每條程式碼路徑回傳 `!`。例如，以下程式碼無法編譯：
///
/// ```compile_fail
/// use std::ops::Add;
///
/// fn foo() -> impl Add<u32> {
///     unimplemented!()
/// }
/// ```
///
/// 但以下程式碼可以：
///
/// ```
/// use std::ops::Add;
///
/// fn foo() -> impl Add<u32> {
///     if true {
///         unimplemented!()
///     } else {
///         0
///     }
/// }
/// ```
///
/// 原因是在第一個範例中，`!` 可以強制轉型為許多可能的型別，
/// 因為許多型別都實作了 `Add<u32>`。然而，在第二個範例中，
/// `else` 分支回傳 `0`，編譯器從回傳型別推斷其型別為 `u32`。
/// 由於 `u32` 是具體型別，`!` 可以且將會強制轉型為它。
/// 請參閱議題 [#36375] 以了解 `!` 這個特性的更多資訊。
///
/// [#36375]: https://github.com/rust-lang/rust/issues/36375
///
/// 事實證明，大多數特徵可以為 `!` 提供 `impl`。以 [`Debug`] 為例：
///
/// ```
/// #![feature(never_type)]
/// # use std::fmt;
/// # trait Debug {
/// #     fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result;
/// # }
/// impl Debug for ! {
///     fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
///         *self
///     }
/// }
/// ```
///
/// 我們再次使用 `!` 強制轉型為任何其他型別的能力，這裡是 [`fmt::Result`]。
/// 由於此方法接受 `&!` 作為參數，我們知道它永遠不會被呼叫
/// （因為沒有 `!` 型別的值可用於呼叫它）。寫 `*self` 本質上告訴編譯器：
/// 「我們知道這段程式碼永遠不會執行，所以只需將整個函數體視為具有 [`fmt::Result`] 型別」。
/// 這個模式在為 `!` 實作特徵時非常有用。通常，任何只有接受 `self` 參數方法的特徵都應有這樣的實作。
///
/// 另一方面，一個不適合實作的特徵是 [`Default`]：
///
/// ```
/// trait Default {
///     fn default() -> Self;
/// }
/// ```
///
/// 由於 `!` 沒有值，它也沒有預設值。我們確實可以寫一個簡單 panic 的 `impl`，
/// 但對任何型別都可以這樣做（例如，我們可以透過讓 [`default()`] panic 來為
/// [`File`] 實作 `Default`）。
///
/// [`File`]: ../std/fs/struct.File.html
/// [`Debug`]: fmt::Debug
/// [`default()`]: Default::default
///
/// # Never 型別回退
///
/// 當編譯器在[強制轉型位置][coercion site]看到 `!` 型別的值時，
/// 它會隱式插入強制轉型，以允許型別檢查器推斷任何型別：
///
// FIXME: use `core::convert::absurd` here instead, once it's merged
/// ```rust,ignore (illustrative-and-has-placeholders)
/// // this
/// let x: u8 = panic!();
///
/// // is (essentially) turned by the compiler into
/// let x: u8 = absurd(panic!());
///
/// // where absurd is a function with the following signature
/// // (it's sound, because `!` always marks unreachable code):
/// fn absurd<T>(_: !) -> T { ... }
/// ```
///
/// 如果無法推斷型別，這可能導致編譯錯誤：
///
/// ```compile_fail
/// // this
/// { panic!() };
///
/// // gets turned into this
/// { absurd(panic!()) }; // error: can't infer the type of `absurd`
/// ```
///
/// 為了防止此類錯誤，編譯器記住插入 `absurd` 呼叫的位置，
/// 若無法推斷型別，則改用回退型別：
/// ```rust, ignore
/// type Fallback = /* An arbitrarily selected type! */;
/// { absurd::<Fallback>(panic!()) }
/// ```
///
/// 這就是所謂的「never 型別回退」。
///
/// 從歷史上看，回退型別是 [`()`]，導致令人困惑的行為，`!` 會自發地強制轉型為 `()`，
/// 即使在沒有回退的情況下不會推斷為 `()`。回退在 [2024 版] 中被更改為 `!`，
/// 並將在稍後的日期在所有版本中更改。
///
/// [coercion site]: <https://doc.rust-lang.org/reference/type-coercions.html#coercion-sites>
/// [`()`]: prim@unit
/// [2024 版]: <https://doc.rust-lang.org/edition-guide/rust-2024/never-type-fallback.html>
///
#[unstable(feature = "never_type", issue = "35121")]
mod prim_never {}

// Required to make auto trait impls render.
// See src/librustdoc/passes/collect_trait_impls.rs:collect_trait_impls
#[doc(hidden)]
impl ! {}

#[rustc_doc_primitive = "char"]
#[allow(rustdoc::invalid_rust_codeblocks)]
/// 字元型別。
///
/// `char` 型別代表單一字元。更具體地說，由於「字元」在 Unicode 中不是一個定義明確的概念，
/// `char` 是「[Unicode 純量值][Unicode scalar value]」。
///
/// 本文件描述了 `char` 型別上的若干方法和特徵實作。由於技術原因，
/// 在 [`std::char` 模組](char/index.html) 中也有額外的獨立文件。
///
/// # 有效性與佈局
///
/// `char` 是「[Unicode 純量值][Unicode scalar value]」，即除[代理碼位][surrogate code point]以外的任何
/// 「[Unicode 碼位][Unicode code point]」。這有固定的數值定義：
/// 碼位的範圍是 0 到 0x10FFFF（含）。UTF-16 使用的代理碼位範圍是 0xD800 到 0xDFFF。
///
/// 無論是字面值還是在執行期，都不能建構非 Unicode 純量值的 `char`。
/// 違反此規則會導致未定義行為。
///
/// ```compile_fail
/// // Each of these is a compiler error
/// ['\u{D800}', '\u{DFFF}', '\u{110000}'];
/// ```
///
/// ```should_panic
/// // Panics; from_u32 returns None.
/// char::from_u32(0xDE01).unwrap();
/// ```
///
/// ```no_run
/// // Undefined behavior
/// let _ = unsafe { char::from_u32_unchecked(0x110000) };
/// ```
///
/// Unicode 純量值也恰好是可以用 UTF-8 編碼的值集合。
/// 由於 `char` 值是 Unicode 純量值，且函數可以假設[傳入的 `str` 值是有效的 UTF-8](primitive.str.html#invariant)，
/// 因此將任何 `char` 儲存在 `str` 中，或從 `str` 中讀取任何字元為 `char`，都是安全的。
///
/// 編譯器理解有效 `char` 值中的空缺，因此在以下範例中，
/// 兩個範圍被理解為涵蓋所有可能的 `char` 值，並且[非窮舉匹配][non-exhaustive match]不會出錯。
///
/// ```
/// let c: char = 'a';
/// match c {
///     '\0' ..= '\u{D7FF}' => false,
///     '\u{E000}' ..= '\u{10FFFF}' => true,
/// };
/// ```
///
/// 所有 Unicode 純量值都是有效的 `char` 值，但並非所有值都代表真實字元。
/// 許多 Unicode 純量值目前未分配給字元，但將來可能會（「保留」）；
/// 有些永遠不會成為字元（「非字元」）；有些可能被不同使用者賦予不同含義（「私用」）。
///
/// 在所有平台上，`char` 保證與 `u32` 具有相同的大小、對齊和函數呼叫 ABI。
/// ```
/// use std::alloc::Layout;
/// assert_eq!(Layout::new::<char>(), Layout::new::<u32>());
/// ```
///
/// [Unicode code point]: https://www.unicode.org/glossary/#code_point
/// [Unicode scalar value]: https://www.unicode.org/glossary/#unicode_scalar_value
/// [non-exhaustive match]: ../book/ch06-02-match.html#matches-are-exhaustive
/// [surrogate code point]: https://www.unicode.org/glossary/#surrogate_code_point
///
/// # 表示方式
///
/// `char` 的大小始終為四個位元組。這與給定字元作為 [`String`] 一部分時的表示方式不同。
/// 例如：
///
/// ```
/// let v = vec!['h', 'e', 'l', 'l', 'o'];
///
/// // five elements times four bytes for each element
/// assert_eq!(20, v.len() * size_of::<char>());
///
/// let s = String::from("hello");
///
/// // five elements times one byte per element
/// assert_eq!(5, s.len() * size_of::<u8>());
/// ```
///
/// [`String`]: ../std/string/struct.String.html
///
/// 請記住，人類對「字元」的直覺可能無法對映到 Unicode 的定義。
/// 例如，儘管看起來相似，'é' 字元是一個 Unicode 碼位，而 'é' 是兩個 Unicode 碼位：
///
/// ```
/// let mut chars = "é".chars();
/// // U+00e9: 'latin small letter e with acute'
/// assert_eq!(Some('\u{00e9}'), chars.next());
/// assert_eq!(None, chars.next());
///
/// let mut chars = "é".chars();
/// // U+0065: 'latin small letter e'
/// assert_eq!(Some('\u{0065}'), chars.next());
/// // U+0301: 'combining acute accent'
/// assert_eq!(Some('\u{0301}'), chars.next());
/// assert_eq!(None, chars.next());
/// ```
///
/// 這意味著上面第一個字串的內容*可以*放入 `char` 中，
/// 而第二個字串的內容*則不能*。嘗試以第二個字串的內容建立 `char` 字面值會給出錯誤：
///
/// ```text
/// error: character literal may only contain one codepoint: 'é'
/// let c = 'é';
///         ^^^
/// ```
///
/// `char` 固定為 4 位元組大小的另一個含義是，按 `char` 處理可能會使用更多記憶體：
///
/// ```
/// let s = String::from("love: ❤️");
/// let v: Vec<char> = s.chars().collect();
///
/// assert_eq!(12, size_of_val(&s[..]));
/// assert_eq!(32, size_of_val(&v[..]));
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_char {}

#[rustc_doc_primitive = "unit"]
#[doc(alias = "(")]
#[doc(alias = ")")]
#[doc(alias = "()")]
//
/// `()` 型別，也稱為「unit」。
///
/// `()` 型別只有一個值 `()`，在沒有其他有意義的回傳值時使用。
/// `()` 最常隱式出現：沒有 `-> ...` 的函數隱式具有回傳型別 `()`，即以下兩者等價：
///
/// ```rust
/// fn long() -> () {}
///
/// fn short() {}
/// ```
///
/// 分號 `;` 可用於丟棄區塊末尾表達式的結果，使表達式（以及區塊）求值為 `()`。
/// 例如：
///
/// ```rust
/// fn returns_i64() -> i64 {
///     1i64
/// }
/// fn returns_unit() {
///     1i64;
/// }
///
/// let is_i64 = {
///     returns_i64()
/// };
/// let is_unit = {
///     returns_i64();
/// };
/// ```
///
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_unit {}

// Required to make auto trait impls render.
// See src/librustdoc/passes/collect_trait_impls.rs:collect_trait_impls
#[doc(hidden)]
impl () {}

#[rustc_doc_primitive = "pointer"]
#[doc(alias = "ptr")]
#[doc(alias = "*")]
#[doc(alias = "*const")]
#[doc(alias = "*mut")]
//
/// 原始不安全指標，`*const T` 和 `*mut T`。
///
/// *[另請參閱 `std::ptr` 模組](ptr)。*
///
/// 在 Rust 中使用原始指標並不常見，通常僅限於少數模式。
/// 原始指標可以越界、未對齊或為 [`null`]。
/// 但是，在從原始指標載入或儲存時，它必須對給定的存取[有效][valid]且已對齊。
/// 在原始指標上使用欄位表達式、元組索引表達式或陣列/切片索引表達式時，
/// 遵循[界內指標運算][`offset`]的規則。
///
/// 使用 `*ptr = data` 透過原始指標儲存時，會對舊值呼叫 `drop`，
/// 因此若型別有解構子膠水且記憶體尚未初始化，必須使用 [`write`]——
/// 否則將在未初始化的記憶體上呼叫 `drop`。
///
/// 使用 [`null`] 和 [`null_mut`] 函數建立空指標，
/// 使用 `*const T` 和 `*mut T` 型別的 [`is_null`] 方法檢查是否為空。
/// `*const T` 和 `*mut T` 型別也定義了用於指標運算的 [`offset`] 方法。
///
/// # 建立原始指標的常用方式
///
/// ## 1. 強制轉型參考（`&T`）或可變參考（`&mut T`）。
///
/// ```
/// let my_num: i32 = 10;
/// let my_num_ptr: *const i32 = &my_num;
/// let mut my_speed: i32 = 88;
/// let my_speed_ptr: *mut i32 = &mut my_speed;
/// ```
///
/// 若要獲取指向 box 值的指標，請解引用該 box：
///
/// ```
/// let my_num: Box<i32> = Box::new(10);
/// let my_num_ptr: *const i32 = &*my_num;
/// let mut my_speed: Box<i32> = Box::new(88);
/// let my_speed_ptr: *mut i32 = &mut *my_speed;
/// ```
///
/// 這不會取得原始分配的擁有權，也不需要後續的資源管理，
/// 但您不得在指標的生命週期結束後使用它。
///
/// ## 2. 消耗一個 box（`Box<T>`）。
///
/// [`into_raw`] 函數消耗一個 box 並回傳原始指標。它不會銷毀 `T` 或釋放任何記憶體。
///
/// ```
/// let my_speed: Box<i32> = Box::new(88);
/// let my_speed: *mut i32 = Box::into_raw(my_speed);
///
/// // By taking ownership of the original `Box<T>` though
/// // we are obligated to put it together later to be destroyed.
/// unsafe {
///     drop(Box::from_raw(my_speed));
/// }
/// ```
///
/// 請注意，這裡呼叫 [`drop`] 是為了清晰起見——它表明我們已完成對給定值的操作，
/// 它應該被銷毀。
///
/// ## 3. 使用 `&raw` 建立
///
/// 除了將參考強制轉型為原始指標，您還可以使用原始借用運算子
/// `&raw const`（用於 `*const T`）和 `&raw mut`（用於 `*mut T`）。
/// 這些運算子允許您為無法建立參考的欄位建立原始指標（否則會導致未定義行為），
/// 例如未對齊的欄位。若涉及緊湊結構體或未初始化的記憶體，這可能是必要的。
///
/// ```
/// #[derive(Debug, Default, Copy, Clone)]
/// #[repr(C, packed)]
/// struct S {
///     aligned: u8,
///     unaligned: u32,
/// }
/// let s = S::default();
/// let p = &raw const s.unaligned; // not allowed with coercion
/// ```
///
/// ## 4. 從 C 獲取。
///
/// ```
/// # mod libc {
/// # pub unsafe fn malloc(_size: usize) -> *mut core::ffi::c_void { core::ptr::NonNull::dangling().as_ptr() }
/// # pub unsafe fn free(_ptr: *mut core::ffi::c_void) {}
/// # }
/// # #[cfg(false)]
/// #[allow(unused_extern_crates)]
/// extern crate libc;
///
/// unsafe {
///     let my_num: *mut i32 = libc::malloc(size_of::<i32>()) as *mut i32;
///     if my_num.is_null() {
///         panic!("failed to allocate memory");
///     }
///     libc::free(my_num as *mut core::ffi::c_void);
/// }
/// ```
///
/// 通常您不會在 Rust 中直接使用 `malloc` 和 `free`，
/// 但 C API 通常會給出大量指標，因此是 Rust 中原始指標的常見來源。
///
/// [`null`]: ptr::null
/// [`null_mut`]: ptr::null_mut
/// [`is_null`]: pointer::is_null
/// [`offset`]: pointer::offset
/// [`into_raw`]: ../std/boxed/struct.Box.html#method.into_raw
/// [`write`]: ptr::write
/// [valid]: ptr#safety
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_pointer {}

#[rustc_doc_primitive = "array"]
#[doc(alias = "[]")]
#[doc(alias = "[T;N]")] // unfortunately, rustdoc doesn't have fuzzy search for aliases
#[doc(alias = "[T; N]")]
/// 固定大小的陣列，以 `[T; N]` 表示，其中 `T` 為元素型別，`N` 為非負的編譯期常數大小。
///
/// 建立陣列有兩種語法形式：
///
/// * 列出每個元素，即 `[x, y, z]`。
/// * 重複表達式 `[expr; N]`，其中 `N` 是 `expr` 在陣列中重複的次數。`expr` 必須是：
///
///   * 實作 [`Copy`] 特徵的型別的值
///   * 一個 `const` 值
///
/// 請注意，允許 `[expr; 0]`，並產生空陣列。但這仍然會求值 `expr`，
/// 並立即丟棄結果值，因此請注意副作用。
///
/// 若元素型別允許，*任意*大小的陣列都實作以下特徵：
///
/// - [`Copy`]
/// - [`Clone`]
/// - [`Debug`]
/// - [`IntoIterator`]（為 `[T; N]`、`&[T; N]` 和 `&mut [T; N]` 實作）
/// - [`PartialEq`]、[`PartialOrd`]、[`Eq`]、[`Ord`]
/// - [`Hash`]
/// - [`AsRef`]、[`AsMut`]
/// - [`Borrow`]、[`BorrowMut`]
///
/// 若元素型別允許，大小從 0 到 32（含）的陣列實作 [`Default`] 特徵。
/// 作為臨時措施，特徵實作靜態生成至大小 32。
///
/// 大小從 1 到 12（含）的陣列實作 [`From<Tuple>`]，其中 `Tuple` 是適當長度的同質 [prim@tuple]。
///
/// 陣列強制轉型為[切片（`[T]`）][slice]，因此可以在陣列上呼叫切片方法。
/// 實際上，這提供了大多數操作陣列的 API。
///
/// 切片具有動態大小，不能強制轉型為陣列。請改用
/// `slice.try_into().unwrap()` 或 `<ArrayType>::try_from(slice).unwrap()`。
///
/// 若輸入切片長度與結果陣列長度相同，
/// 陣列的 `try_from(slice)` 實作（以及對應的 `slice.try_into()` 陣列實作）會成功。
/// 當最佳化器可以輕鬆確定切片長度時，它們的最佳化效果尤其好，
/// 例如 `<[u8; 4]>::try_from(&slice[4..8]).unwrap()`。
/// 陣列實作 [TryFrom](crate::convert::TryFrom) 回傳：
///
/// - `[T; N]` 從切片的元素複製
/// - `&[T; N]` 參考原始切片的元素
/// - `&mut [T; N]` 參考原始切片的元素
///
/// 您可以使用[切片模式][slice pattern]從陣列中移出元素。
/// 若您只需要一個元素，請參閱 [`mem::replace`]。
///
/// # Examples
///
/// ```
/// let mut array: [i32; 3] = [0; 3];
///
/// array[1] = 1;
/// array[2] = 2;
///
/// assert_eq!([1, 2], &array[1..]);
///
/// // This loop prints: 0 1 2
/// for x in array {
///     print!("{x} ");
/// }
/// ```
///
/// 您也可以迭代對陣列元素的參考：
///
/// ```
/// let array: [i32; 3] = [0; 3];
///
/// for x in &array { }
/// ```
///
/// 您可以使用 `<ArrayType>::try_from(slice)` 或 `slice.try_into()` 從切片獲取陣列：
///
/// ```
/// let bytes: [u8; 3] = [1, 0, 2];
/// assert_eq!(1, u16::from_le_bytes(<[u8; 2]>::try_from(&bytes[0..2]).unwrap()));
/// assert_eq!(512, u16::from_le_bytes(bytes[1..3].try_into().unwrap()));
/// ```
///
/// 您可以使用[切片模式][slice pattern]從陣列中移出元素：
///
/// ```
/// fn move_away(_: String) { /* Do interesting things. */ }
///
/// let [john, roa] = ["John".to_string(), "Roa".to_string()];
/// move_away(john);
/// move_away(roa);
/// ```
///
/// 可以從適當長度的同質元組建立陣列：
///
/// ```
/// let tuple: (u32, u32, u32) = (1, 2, 3);
/// let array: [u32; 3] = tuple.into();
/// ```
///
/// # 版本
///
/// 在 Rust 1.53 之前，陣列未按值實作 [`IntoIterator`]，
/// 因此方法呼叫 `array.into_iter()` 會自動參考為[切片迭代器](slice::iter)。
/// 目前，舊行為在 Rust 的 2015 和 2018 版本中保留以保持相容性，
/// 忽略按值的 [`IntoIterator`]。未來，2015 和 2018 版本的行為可能會與後續版本一致。
///
/// ```rust,edition2018
/// // Rust 2015 and 2018:
///
/// # #![allow(array_into_iter)] // override our `deny(warnings)`
/// let array: [i32; 3] = [0; 3];
///
/// // This creates a slice iterator, producing references to each value.
/// for item in array.into_iter().enumerate() {
///     let (i, x): (usize, &i32) = item;
///     println!("array[{i}] = {x}");
/// }
///
/// // The `array_into_iter` lint suggests this change for future compatibility:
/// for item in array.iter().enumerate() {
///     let (i, x): (usize, &i32) = item;
///     println!("array[{i}] = {x}");
/// }
///
/// // You can explicitly iterate an array by value using `IntoIterator::into_iter`
/// for item in IntoIterator::into_iter(array).enumerate() {
///     let (i, x): (usize, i32) = item;
///     println!("array[{i}] = {x}");
/// }
/// ```
///
/// 從 2021 版本開始，`array.into_iter()` 正常使用 `IntoIterator` 按值迭代，
/// 應使用 `iter()` 按參考迭代，就像以前的版本一樣。
///
/// ```rust,edition2021
/// // Rust 2021:
///
/// let array: [i32; 3] = [0; 3];
///
/// // This iterates by reference:
/// for item in array.iter().enumerate() {
///     let (i, x): (usize, &i32) = item;
///     println!("array[{i}] = {x}");
/// }
///
/// // This iterates by value:
/// for item in array.into_iter().enumerate() {
///     let (i, x): (usize, i32) = item;
///     println!("array[{i}] = {x}");
/// }
/// ```
///
/// 未來的語言版本可能會開始將 2015 和 2018 版本上的 `array.into_iter()` 語法
/// 視為與 2021 版本相同。因此，使用這些較舊版本的程式碼仍應考慮到此變更，
/// 以防止未來的破壞性變更。最安全的方法是在這些版本上避免使用 `into_iter` 語法。
/// 若版本升級不可行/不需要，有多種替代方案：
/// * 使用 `iter`，等同於舊行為，建立參考
/// * 使用 [`IntoIterator::into_iter`]，等同於 2021 後的行為（Rust 1.53+）
/// * 將 `for ... in array.into_iter() {` 替換為 `for ... in array {`，
///   等同於 2021 後的行為（Rust 1.53+）
///
/// ```rust,edition2018
/// // Rust 2015 and 2018:
///
/// let array: [i32; 3] = [0; 3];
///
/// // This iterates by reference:
/// for item in array.iter() {
///     let x: &i32 = item;
///     println!("{x}");
/// }
///
/// // This iterates by value:
/// for item in IntoIterator::into_iter(array) {
///     let x: i32 = item;
///     println!("{x}");
/// }
///
/// // This iterates by value:
/// for item in array {
///     let x: i32 = item;
///     println!("{x}");
/// }
///
/// // IntoIter can also start a chain.
/// // This iterates by value:
/// for item in IntoIterator::into_iter(array).enumerate() {
///     let (i, x): (usize, i32) = item;
///     println!("array[{i}] = {x}");
/// }
/// ```
///
/// [slice]: prim@slice
/// [`Debug`]: fmt::Debug
/// [`Hash`]: hash::Hash
/// [`Borrow`]: borrow::Borrow
/// [`BorrowMut`]: borrow::BorrowMut
/// [slice pattern]: ../reference/patterns.html#slice-patterns
/// [`From<Tuple>`]: convert::From
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_array {}

#[rustc_doc_primitive = "slice"]
#[doc(alias = "[")]
#[doc(alias = "]")]
#[doc(alias = "[]")]
/// 連續序列的動態大小視圖，`[T]`。
///
/// 連續指元素的排列方式使每個元素與其鄰居的距離相同。
///
/// *[另請參閱 `std::slice` 模組](crate::slice)。*
///
/// 切片是以指標和長度表示的記憶體塊的視圖。
///
/// ```
/// // slicing a Vec
/// let vec = vec![1, 2, 3];
/// let int_slice = &vec[..];
/// // coercing an array to a slice
/// let str_slice: &[&str] = &["one", "two", "three"];
/// ```
///
/// 切片可以是可變的或共用的。共用切片型別是 `&[T]`，
/// 可變切片型別是 `&mut [T]`，其中 `T` 代表元素型別。
/// 例如，您可以修改可變切片所指向的記憶體塊：
///
/// ```
/// let mut x = [1, 2, 3];
/// let x = &mut x[..]; // Take a full slice of `x`.
/// x[1] = 7;
/// assert_eq!(x, &[1, 7, 3]);
/// ```
///
/// 可以透過使用空範圍（包括 `slice.len()..slice.len()`）切片空子範圍：
/// ```
/// let x = [1, 2, 3];
/// let empty = &x[0..0];   // subslice before the first element
/// assert_eq!(empty, &[]);
/// let empty = &x[..0];    // same as &x[0..0]
/// assert_eq!(empty, &[]);
/// let empty = &x[1..1];   // empty subslice in the middle
/// assert_eq!(empty, &[]);
/// let empty = &x[3..3];   // subslice after the last element
/// assert_eq!(empty, &[]);
/// let empty = &x[3..];    // same as &x[3..3]
/// assert_eq!(empty, &[]);
/// ```
///
/// 不允許使用下界大於 `slice.len()` 的子範圍：
/// ```should_panic
/// let x = vec![1, 2, 3];
/// let _ = &x[4..4];
/// ```
///
/// 由於切片儲存它們所參考的序列的長度，它們的大小是指向 [`Sized`](marker/trait.Sized.html)
/// 型別的指標的兩倍。另請參閱關於[動態大小型別](../reference/dynamically-sized-types.html)的參考。
///
/// ```
/// # use std::rc::Rc;
/// let pointer_size = size_of::<&u8>();
/// assert_eq!(2 * pointer_size, size_of::<&[u8]>());
/// assert_eq!(2 * pointer_size, size_of::<*const [u8]>());
/// assert_eq!(2 * pointer_size, size_of::<Box<[u8]>>());
/// assert_eq!(2 * pointer_size, size_of::<Rc<[u8]>>());
/// ```
///
/// ## 特徵實作
///
/// 若元素型別實作了某特徵，則切片也會實作該特徵。包括 [`Eq`]、[`Hash`] 和 [`Ord`]。
///
/// ## 迭代
///
/// 切片實作了 `IntoIterator`。迭代器產生對切片元素的參考。
///
/// ```
/// let numbers: &[i32] = &[0, 1, 2];
/// for n in numbers {
///     println!("{n} is a number!");
/// }
/// ```
///
/// 可變切片產生對元素的可變參考：
///
/// ```
/// let mut scores: &mut [i32] = &mut [7, 8, 9];
/// for score in scores {
///     *score += 1;
/// }
/// ```
///
/// 此迭代器產生對切片元素的可變參考，因此雖然切片的元素型別是 `i32`，
/// 迭代器的元素型別是 `&mut i32`。
///
/// * [`.iter`] 和 [`.iter_mut`] 是回傳預設迭代器的明確方法。
/// * 回傳迭代器的其他方法有 [`.split`]、[`.splitn`]、[`.chunks`]、[`.windows`] 等。
///
/// [`Hash`]: core::hash::Hash
/// [`.iter`]: slice::iter
/// [`.iter_mut`]: slice::iter_mut
/// [`.split`]: slice::split
/// [`.splitn`]: slice::splitn
/// [`.chunks`]: slice::chunks
/// [`.windows`]: slice::windows
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_slice {}

#[rustc_doc_primitive = "str"]
/// 字串切片。
///
/// *[另請參閱 `std::str` 模組](crate::str)。*
///
/// `str` 型別，也稱為「字串切片」，是最基本的字串型別。
/// 它通常以借用形式 `&str` 出現，也是字串字面值的型別 `&'static str`。
///
/// # 基本用法
///
/// 字串字面值是字串切片：
///
/// ```
/// let hello_world = "Hello, World!";
/// ```
///
/// 這裡我們宣告了一個用字串字面值初始化的字串切片。
/// 字串字面值具有靜態生命週期，這意味著字串 `hello_world` 保證在整個程式期間有效。
/// 我們也可以明確指定 `hello_world` 的生命週期：
///
/// ```
/// let hello_world: &'static str = "Hello, world!";
/// ```
///
/// # 表示方式
///
/// `&str` 由兩個組件組成：指向某些位元組的指標和長度。
/// 您可以使用 [`as_ptr`] 和 [`len`] 方法查看它們：
///
/// ```
/// use std::slice;
/// use std::str;
///
/// let story = "Once upon a time...";
///
/// let ptr = story.as_ptr();
/// let len = story.len();
///
/// // story has nineteen bytes
/// assert_eq!(19, len);
///
/// // We can re-build a str out of ptr and len. This is all unsafe because
/// // we are responsible for making sure the two components are valid:
/// let s = unsafe {
///     // First, we build a &[u8]...
///     let slice = slice::from_raw_parts(ptr, len);
///
///     // ... and then convert that slice into a string slice
///     str::from_utf8(slice)
/// };
///
/// assert_eq!(s, Ok(story));
/// ```
///
/// [`as_ptr`]: str::as_ptr
/// [`len`]: str::len
///
/// 注意：此範例顯示了 `&str` 的內部機制。在正常情況下，不應使用 `unsafe` 獲取字串切片。
/// 請改用 `as_str`。
///
/// # 不變性
///
/// Rust 函式庫可以假設字串切片始終是有效的 UTF-8。
///
/// 建立非 UTF-8 字串切片並不是立即的未定義行為，但在字串切片上呼叫的任何函式都可以假設它是有效的 UTF-8，
/// 這意味著非 UTF-8 字串切片可能在之後導致未定義行為。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_str {}

#[rustc_doc_primitive = "tuple"]
#[doc(alias = "(")]
#[doc(alias = ")")]
#[doc(alias = "()")]
//
/// 有限的異質序列，`(T, U, ..)`。
///
/// 讓我們逐一說明這些特性：
///
/// 元組是*有限的*。換句話說，元組有長度。以下是一個長度為 `3` 的元組：
///
/// ```
/// ("hello", 5, 'c');
/// ```
///
/// 「長度」在此有時也稱為「元數」（arity）；每個不同長度的元組都是不同的獨立型別。
///
/// 元組是*異質的*。這表示元組的每個元素可以有不同的型別。上面那個元組的型別是：
///
/// ```
/// # let _:
/// (&'static str, i32, char)
/// # = ("hello", 5, 'c');
/// ```
///
/// 元組是*序列*。這表示可以透過位置存取元組中的元素；
/// 這稱為「元組索引」，看起來像這樣：
///
/// ```rust
/// let tuple = ("hello", 5, 'c');
///
/// assert_eq!(tuple.0, "hello");
/// assert_eq!(tuple.1, 5);
/// assert_eq!(tuple.2, 'c');
/// ```
///
/// 元組的序列特性也反映在各種特徵的實作上。例如，在 [`PartialOrd`] 和 [`Ord`] 中，
/// 元素會依序比較，直到找到第一個不相等的一組為止。
///
/// 關於元組的更多資訊，請參閱[書籍](../book/ch03-02-data-types.html#the-tuple-type)。
///
// Hardcoded anchor in src/librustdoc/html/format.rs
// linked to as `#trait-implementations-1`
/// # 特徵實作
///
/// 在本文件中，簡寫 `(T₁, T₂, …, Tₙ)` 用來表示不同長度的元組。
/// 在使用時，對 `T` 表達的任何特徵約束都獨立地適用於元組的每個元素。
/// 請注意，這是為了避免重複文件的方便記號，並非有效的 Rust 語法。
///
/// 由於 Rust 型別系統的暫時限制，以下特徵只對元數 12 以下的元組實作。未來這可能會改變：
///
/// * [`PartialEq`]
/// * [`Eq`]
/// * [`PartialOrd`]
/// * [`Ord`]
/// * [`Debug`]
/// * [`Default`]
/// * [`Hash`]
/// * [`From<[T; N]>`][from]
///
/// [from]: convert::From
/// [`Debug`]: fmt::Debug
/// [`Hash`]: hash::Hash
///
/// 以下特徵對任意長度的元組都有實作。這些特徵的實作由編譯器自動產生，因此不受缺少語言特性的限制。
///
/// * [`Clone`]
/// * [`Copy`]
/// * [`Send`]
/// * [`Sync`]
/// * [`Unpin`]
/// * [`UnwindSafe`]
/// * [`RefUnwindSafe`]
///
/// [`UnwindSafe`]: panic::UnwindSafe
/// [`RefUnwindSafe`]: panic::RefUnwindSafe
///
/// # Examples
///
/// 基本用法：
///
/// ```
/// let tuple = ("hello", 5, 'c');
///
/// assert_eq!(tuple.0, "hello");
/// ```
///
/// 當你想回傳多個值時，元組常作為回傳型別使用：
///
/// ```
/// fn calculate_point() -> (i32, i32) {
///     // Don't do a calculation, that's not the point of the example
///     (4, 5)
/// }
///
/// let point = calculate_point();
///
/// assert_eq!(point.0, 4);
/// assert_eq!(point.1, 5);
///
/// // Combining this with patterns can be nicer.
///
/// let (x, y) = calculate_point();
///
/// assert_eq!(x, 4);
/// assert_eq!(y, 5);
/// ```
///
/// 同質元組可以從適當長度的陣列建立：
///
/// ```
/// let array: [u32; 3] = [1, 2, 3];
/// let tuple: (u32, u32, u32) = array.into();
/// ```
///
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_tuple {}

// Required to make auto trait impls render.
// See src/librustdoc/passes/collect_trait_impls.rs:collect_trait_impls
#[doc(hidden)]
impl<T> (T,) {}

#[rustc_doc_primitive = "f16"]
#[doc(alias = "half")]
/// 16 位元浮點數型別（具體而言，是 IEEE 754-2008 中定義的「binary16」型別）。
///
/// 此型別與 [`prim@f32`] 非常相似，但由於使用的位元數只有一半，精確度較低。
/// 請參閱 [`f32` 的文件](prim@f32) 或 [Wikipedia 關於半精度值的說明][wikipedia] 以取得更多資訊。
///
/// 請注意，大多數常見平台在不啟用額外目標特性的情況下不支援硬體 `f16`，
/// 值得注意的例外是 Apple Silicon（即 M1、M2 等）處理器。
/// x86/x86-64 的硬體支援需要 avx512fp16 或 avx10.1 特性，RISC-V 需要 Zfh，
/// Arm/AArch64 需要 FEAT_FP16。通常的後備實作方式是使用 `f32` 硬體（如果存在），
/// 並在進行數學運算時在 `f16` 和 `f32` 之間轉換。
///
/// *[另請參閱 `std::f16::consts` 模組](crate::f16::consts)。*
///
/// [wikipedia]: https://en.wikipedia.org/wiki/Half-precision_floating-point_format
#[unstable(feature = "f16", issue = "116909")]
mod prim_f16 {}

#[rustc_doc_primitive = "f32"]
#[doc(alias = "single")]
/// 32 位元浮點數型別（具體而言，是 IEEE 754-2008 中定義的「binary32」型別）。
///
/// 此型別可以表示廣泛範圍的十進位數字，例如 `3.5`、`27`、
/// `-113.75`、`0.0078125`、`34359738368`、`0`、`-1`。因此，與整數型別
///（如 `i32`）不同，浮點數型別也可以表示非整數的數字。
///
/// 然而，能夠表示這麼廣泛的數字是以精確度為代價的：浮點數只能表示部分實數，
/// 浮點數的計算結果會捨入到附近可表示的數字。例如，`5.0` 和 `1.0` 可以精確表示為 `f32`，
/// 但 `1.0 / 5.0` 的結果是 `0.20000000298023223876953125`，因為 `0.2` 無法精確表示為 `f32`。
/// 但請注意，用 `println` 等函式列印浮點數時，通常會捨去不重要的位數：
/// `println!("{}", 1.0f32 / 5.0f32)` 會列印 `0.2`。
///
/// 此外，`f32` 可以表示一些特殊值：
///
/// - −0.0：IEEE 754 浮點數有一個位元表示符號，因此 −0.0 是一個可能的值。
///   在比較時 −0.0 = +0.0，但浮點數運算可以在算術運算中傳遞符號位元。
///   這表示 −0.0 × +0.0 產生 −0.0，而四捨五入到浮點數無法表示的值的負數也會產生 −0.0。
/// - [∞](#associatedconstant.INFINITY) 和
///   [−∞](#associatedconstant.NEG_INFINITY)：這些來自如 `1.0 / 0.0` 的計算。
/// - [NaN（非數字）](#associatedconstant.NAN)：此值來自如 `(-1.0).sqrt()` 的計算。
///   NaN 有一些可能出乎意料的行為：
///   - 它不等於任何浮點數，包括它自身！這就是 `f32` 不實作 `Eq` 特徵的原因。
///   - 它也既不小於也不大於任何浮點數，使得無法透過預設比較運算排序，
///     這就是 `f32` 不實作 `Ord` 特徵的原因。
///   - 它也被認為是*感染性的*，因為幾乎所有其中一個運算元是 NaN 的計算也會產生 NaN。
///     本頁的說明只在偏離此預設行為時才明確記錄 NaN 運算元的行為。
///   - 最後，有多種位元模式被視為 NaN。Rust 目前不保證 NaN 的位元模式在算術運算後保持不變，
///     也不保證它們是可攜帶的，甚至是完全確定的！這表示在檢查位元模式時可能會有一些意外結果，
///     因為相同的計算可能產生具有不同位元模式的 NaN。
///     這也影響 NaN 的符號：在 NaN 上呼叫 `is_sign_positive` 或 `is_sign_negative`
///     是遇到這些意外結果最常見的方式。
///     （改用 `x >= 0.0` 或 `x <= 0.0` 可以避免這些意外，但也會影響如何處理負零/正零。）
///     請參閱下方章節，了解關於 NaN 位元模式的確切保證。
///
/// 當對此型別執行基本運算（加法、減法、乘法或除法）時，結果會根據 IEEE 754-2008 中定義的
/// roundTiesToEven 方向進行捨入。這表示：
///
/// - 若存在唯一最近的可表示值，結果就是最接近真實值的可表示值。
/// - 若真實值恰好在兩個可表示值的中間，結果是最低有效二進位位元為偶數的那個。
/// - 若真實值的量級 ≥ `f32::MAX` + 2<sup>(`f32::MAX_EXP` −
///   `f32::MANTISSA_DIGITS` − 1)</sup>，結果為 ∞ 或 −∞（保留真實值的符號）。
/// - 若加總結果恰好等於零，結果為 +0.0，除非兩個引數都是負數，則為 -0.0。
///   減法 `a - b` 視為加總 `a + (-b)`。
///
/// 關於浮點數的更多資訊，請參閱 [Wikipedia][wikipedia]。
///
/// *[另請參閱 `std::f32::consts` 模組](crate::f32::consts)。*
///
/// [wikipedia]: https://en.wikipedia.org/wiki/Single-precision_floating-point_format
///
/// # NaN 位元模式
///
/// 本節定義浮點數運算回傳的可能 NaN 位元模式。
///
/// 浮點數 NaN 值的位元模式由以下部分定義：
/// - 符號位元。
/// - 靜默/信號位元。Rust 假設靜默/信號位元設定為 `1` 表示靜默 NaN（QNaN），
///   值為 `0` 表示信號 NaN（SNaN）。以下我們簡稱其為「靜默位元」。
/// - 酬載，構成有效位數（即尾數）中除靜默位元外的其餘部分。
///
/// NaN 值的規則在*算術*運算和*非算術*（或「位元」）運算之間有所不同。
/// 非算術運算是一元 `-`、`abs`、`copysign`、`signum`、
/// `{to,from}_bits`、`{to,from}_{be,le,ne}_bytes` 和 `is_sign_{positive,negative}`。
/// 這些運算保證完全保留其輸入的位元模式，除了可能改變符號位元。
///
/// 當算術運算回傳 NaN 值時，適用以下規則：
/// - 結果有不確定的符號。
/// - 靜默位元和酬載從以下選項集合中不確定地選擇：
///
///   - **優選 NaN**：靜默位元被設定，酬載全為零。
///   - **靜默 NaN 傳播**：靜默位元被設定，酬載從任何作為 NaN 的輸入運算元複製。
///     若輸入和輸出的酬載大小不同（即對於 `as` 轉換），則：
///     - 若輸出小於輸入，酬載的低位位元會被捨棄。
///     - 若輸出大於輸入，酬載的低位位元會填補 0。
///   - **不變 NaN 傳播**：靜默位元和酬載從任何作為 NaN 的輸入運算元複製。
///     若輸入和輸出的大小不同（即對於 `as` 轉換），適用與「靜默 NaN 傳播」相同的規則，
///     但有一個注意事項：若輸出小於輸入，捨棄低位位元可能導致酬載為 0；
///     信號 NaN 不可能有值為 0 的酬載（全 0 的有效位數編碼無限大），
///     因此不變 NaN 傳播對某些輸入不可能發生。
///   - **目標特定 NaN**：靜默位元被設定，酬載從目標特定的「額外」可能 NaN 酬載集合中選取。
///     該集合可能取決於輸入運算元的值。
///     請參閱下表，了解各目標上此集合包含的具體 NaN。
///
/// 特別是，若所有輸入 NaN 都是靜默的（或者沒有輸入 NaN），則輸出 NaN 肯定是靜默的。
/// 信號 NaN 輸出只有在作為輸入值提供時才會發生。同樣地，若所有輸入 NaN 都是優選的
///（或沒有輸入 NaN）且目標沒有任何「額外」NaN 酬載，則輸出 NaN 保證是優選的。
///
/// 不確定的選擇發生在運算執行時；即產生 NaN 的浮點運算的結果是穩定的位元模式
///（多次查看這些位元會產生一致的結果），但以相同的輸入執行相同運算兩次可能產生不同的結果。
///
/// 這些保證既不比 IEEE 754 的保證強，也不比其弱：IEEE 754 保證運算永不回傳信號 NaN，
/// 而在 Rust 中，像 `SNAN * 1.0` 這樣的運算可能回傳信號 NaN。相反地，IEEE 754 對
/// 回傳哪個靜默 NaN 完全不作任何說明，而 Rust 將可能的結果集合限制在上面列出的那些。
///
/// 除非另有說明，相同的規則也適用於其他函式庫函式回傳的 NaN
///（例如 `min`、`minimum`、`max`、`maximum`）；
/// 其語義的其他方面以及它們對應的 IEEE 754 運算會在各自的函式中記錄。
///
/// 當在 `const` 上下文中執行算術浮點運算時，適用相同的規則：不保證上述 NaN 位元模式中的哪一個
/// 會被回傳。結果不必與在執行期執行相同程式碼時的結果相符，結果可能因編譯器版本和旗標等因素而異。
///
/// ### 目標特定的「額外」NaN 值
// FIXME: Is there a better place to put this?
///
/// | `target_arch` | Extra payloads possible on this platform |
/// |---------------|------------------------------------------|
// Sorted alphabetically
/// | `aarch64`, `arm`, `arm64ec`, `loongarch64`, `powerpc` (except when `target_abi = "spe"`), `powerpc64`, `riscv32`, `riscv64`, `s390x`, `x86`, `x86_64` | None |
/// | `nvptx64` | All payloads |
/// | `sparc`, `sparc64` | The all-one payload |
/// | `wasm32`, `wasm64` | If all input NaNs are quiet with all-zero payload: None.<br> Otherwise: all payloads. |
///
/// 對於不在此表中的目標，所有酬載都是可能的。
///
/// # 代數運算子
///
/// 形如 `a.algebraic_*(b)` 的代數運算子允許編譯器使用實數的所有常見代數性質來優化浮點運算——
/// 儘管這些性質對浮點數*不*成立。這可以帶來顯著的效能提升，因為它可能解鎖向量化。
///
/// 確切的優化集合未指定，但通常允許合併運算、根據數學性質重新排列運算序列、
/// 在除法和倒數乘法之間轉換，以及忽略零的符號。這表示基本運算的結果精確度可能不確定，
/// 而 NaN、+/-Inf 或 -0.0 等「非數學」值可能以意想不到的方式行為，但這些運算永遠不會造成未定義行為。
///
/// 由於編譯器優化的不可預測性，即使在單次程式執行中，相同的輸入也可能產生不同的結果。
/// **不安全程式碼不得依賴回傳值的任何性質來確保健全性。**
/// 然而，實作通常會盡力在效能和結果準確性之間做出合理的權衡。
///
/// 例如：
///
/// ```
/// # #![feature(float_algebraic)]
/// # #![allow(unused_assignments)]
/// # let mut x: f32 = 0.0;
/// # let a: f32 = 1.0;
/// # let b: f32 = 2.0;
/// # let c: f32 = 3.0;
/// # let d: f32 = 4.0;
/// x = a.algebraic_add(b).algebraic_add(c).algebraic_add(d);
/// ```
///
/// 可以被重寫為：
///
/// ```
/// # #![allow(unused_assignments)]
/// # let mut x: f32 = 0.0;
/// # let a: f32 = 1.0;
/// # let b: f32 = 2.0;
/// # let c: f32 = 3.0;
/// # let d: f32 = 4.0;
/// x = a + b + c + d; // As written
/// x = (a + c) + (b + d); // Reordered to shorten critical path and enable vectorization
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_f32 {}

#[rustc_doc_primitive = "f64"]
#[doc(alias = "double")]
/// 64 位元浮點數型別（具體而言，是 IEEE 754-2008 中定義的「binary64」型別）。
///
/// 此型別與 [`prim@f32`] 非常相似，但使用兩倍的位元數來提高精確度。
/// 請參閱 [`f32` 的文件](prim@f32) 或 [Wikipedia 關於雙精度值的說明][wikipedia] 以取得更多資訊。
///
/// *[另請參閱 `std::f64::consts` 模組](crate::f64::consts)。*
///
/// [wikipedia]: https://en.wikipedia.org/wiki/Double-precision_floating-point_format
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_f64 {}

#[rustc_doc_primitive = "f128"]
#[doc(alias = "quad")]
/// 128 位元浮點數型別（具體而言，是 IEEE 754-2008 中定義的「binary128」型別）。
///
/// 此型別與 [`prim@f32`] 和 [`prim@f64`] 非常相似，但使用兩倍於 `f64` 的位元數來提高精確度。
/// 請參閱 [`f32` 的文件](prim@f32) 或 [Wikipedia 關於四倍精度值的說明][wikipedia] 以取得更多資訊。
///
/// 請注意，所有平台在不啟用目標特定特性的情況下都沒有 `f128` 的硬體支援，
/// 因為對所有指令集架構而言，`f128` 都被視為可選特性。只有 Power ISA（「PowerPC」）
/// 和 RISC-V（透過 Q 擴充）指定了它，且只有特定微架構實際實作它。
/// 對於 x86-64 和 AArch64，甚至沒有指定 ISA 支援，因此它始終是比 `f64` 慢得多的軟體實作。
///
/// _注意：`f128` 支援尚不完整。許多平台將無法連結數學函式。特別是在 x86 上，
/// 這些函式確實可以連結，但其結果始終不正確。_
///
/// *[另請參閱 `std::f128::consts` 模組](crate::f128::consts)。*
///
/// [wikipedia]: https://en.wikipedia.org/wiki/Quadruple-precision_floating-point_format
#[unstable(feature = "f128", issue = "116909")]
mod prim_f128 {}

#[rustc_doc_primitive = "i8"]
//
/// 8 位元有號整數型別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_i8 {}

#[rustc_doc_primitive = "i16"]
//
/// 16 位元有號整數型別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_i16 {}

#[rustc_doc_primitive = "i32"]
//
/// 32 位元有號整數型別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_i32 {}

#[rustc_doc_primitive = "i64"]
//
/// 64 位元有號整數型別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_i64 {}

#[rustc_doc_primitive = "i128"]
//
/// 128 位元有號整數型別。
///
/// # ABI 相容性
///
/// Rust 的 `i128` 預期在有此型別的平台上與 C 的 `__int128` 具有 ABI 相容性，
/// 這包括大多數 64 位元架構。如果任何未指定 `__int128` 的平台更新以引入它，
/// 相關目標上 Rust `i128` 的 ABI 將會更改以匹配。
///
/// 重要的是要注意，在 C 中，`__int128` 與 `_BitInt(128)` _不_相同，
/// 這兩種型別允許有不同的 ABI。特別是在 x86 上，`__int128` 和 `_BitInt(128)`
/// 使用不同的對齊方式。`i128` 旨在始終匹配 `__int128`，在沒有 `__int128` 的平台上，
/// 不嘗試匹配 `_BitInt(128)`。
#[stable(feature = "i128", since = "1.26.0")]
mod prim_i128 {}

#[rustc_doc_primitive = "u8"]
//
/// 8 位元無號整數型別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_u8 {}

#[rustc_doc_primitive = "u16"]
//
/// 16 位元無號整數型別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_u16 {}

#[rustc_doc_primitive = "u32"]
//
/// 32 位元無號整數型別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_u32 {}

#[rustc_doc_primitive = "u64"]
//
/// 64 位元無號整數型別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_u64 {}

#[rustc_doc_primitive = "u128"]
//
/// 128 位元無號整數型別。
///
/// 關於 ABI 相容性的資訊，請參閱 [`i128` 的文件](prim@i128)。
#[stable(feature = "i128", since = "1.26.0")]
mod prim_u128 {}

#[rustc_doc_primitive = "isize"]
//
/// 指標大小的有號整數型別。
///
/// 此基本型別的大小是在記憶體中參考任何位置所需的位元組數。
/// 例如，在 32 位元目標上，這是 4 個位元組；在 64 位元目標上，這是 8 個位元組。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_isize {}

#[rustc_doc_primitive = "usize"]
//
/// 指標大小的無號整數型別。
///
/// 此基本型別的大小是在記憶體中參考任何位置所需的位元組數。
/// 例如，在 32 位元目標上，這是 4 個位元組；在 64 位元目標上，這是 8 個位元組。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_usize {}

#[rustc_doc_primitive = "reference"]
#[doc(alias = "&")]
#[doc(alias = "&mut")]
//
/// 參考，`&T` 和 `&mut T`。
///
/// 參考代表對某個擁有值的借用。你可以透過對值使用 `&` 或 `&mut` 運算子，
/// 或使用 [`ref`](../std/keyword.ref.html) 或
/// <code>[ref](../std/keyword.ref.html) [mut](../std/keyword.mut.html)</code> 模式來取得參考。
///
/// 對於熟悉指標的人來說，參考只是一個假定為對齊、非空且指向包含有效 `T` 值的記憶體的指標——
/// 例如，<code>&[bool]</code> 只能指向包含整數值 `1`
///（[`true`](../std/keyword.true.html)）或 `0`（[`false`](../std/keyword.false.html)）的配置，
/// 但建立一個指向包含值 `3` 的配置的 <code>&[bool]</code> 會造成未定義行為。
/// 事實上，<code>[Option]\<&T></code> 與可為 null 但對齊的指標具有相同的記憶體表示，
/// 並且可以作為這樣的指標跨越 FFI 邊界傳遞。
///
/// 在大多數情況下，參考可以像原始值一樣使用。欄位存取、方法呼叫和索引的工作方式相同
///（當然，除了可變性規則）。此外，比較運算子會透明地委派給被參考對象的實作，
/// 允許參考像擁有值一樣進行比較。
///
/// 參考有附加的生命週期，代表借用有效的範圍。若一個生命週期的代表範圍與另一個相同或更長，
/// 則稱其「比另一個存活更久」。`'static` 生命週期是最長的生命週期，代表程式的整個生命期。
/// 例如，字串字面值有 `'static` 生命週期，因為文字資料被嵌入到程式的二進位檔中，
/// 而不是在需要動態管理的配置中。
///
/// `&mut T` 參考可以自由強制轉換為具有相同被參考型別的 `&T` 參考，
/// 具有較長生命週期的參考可以自由強制轉換為具有較短生命週期的參考。
///
/// [`PartialEq`] 將比較被參考的值。可以透過參考轉指標強制轉換和 [`ptr::eq`] 的原始指標相等性
/// 來比較參考地址。
///
/// ```
/// use std::ptr;
///
/// let five = 5;
/// let other_five = 5;
/// let five_ref = &five;
/// let same_five_ref = &five;
/// let other_five_ref = &other_five;
///
/// assert!(five_ref == same_five_ref);
/// assert!(five_ref == other_five_ref);
///
/// assert!(ptr::eq(five_ref, same_five_ref));
/// assert!(!ptr::eq(five_ref, other_five_ref));
/// ```
///
/// 關於如何使用參考的更多資訊，請參閱[書籍中關於「參考與借用」的章節][book-refs]。
///
/// [book-refs]: ../book/ch04-02-references-and-borrowing.html
///
/// # 特徵實作
///
/// 以下特徵對所有 `&T` 都有實作，無論其被參考型別為何：
///
/// * [`Copy`]
/// * [`Clone`] \（注意，即使 `T` 存在 `Clone` 實作，這也不會委派給它！）
/// * [`Deref`]
/// * [`Borrow`]
/// * [`fmt::Pointer`]
///
/// [`Deref`]: ops::Deref
/// [`Borrow`]: borrow::Borrow
///
/// `&mut T` 參考獲得上述所有特徵，除了 `Copy` 和 `Clone`（以防止建立多個同時的可變借用），
/// 此外無論其被參考型別為何，還有以下特徵：
///
/// * [`DerefMut`]
/// * [`BorrowMut`]
///
/// [`DerefMut`]: ops::DerefMut
/// [`BorrowMut`]: borrow::BorrowMut
/// [bool]: prim@bool
///
/// 若底層 `T` 也實作了以下特徵，則 `&T` 參考也實作這些特徵：
///
/// * [`std::fmt`] 中的所有特徵，除了 [`fmt::Pointer`]（無論被參考型別為何都有實作）和 [`fmt::Write`]
/// * [`PartialOrd`]
/// * [`Ord`]
/// * [`PartialEq`]
/// * [`Eq`]
/// * [`AsRef`]
/// * [`Fn`] \（此外，若 `T: Fn`，`&T` 參考也獲得 [`FnMut`] 和 [`FnOnce`]）
/// * [`Hash`]
/// * [`ToSocketAddrs`]
/// * [`Sync`]
///
/// [`std::fmt`]: fmt
/// [`Hash`]: hash::Hash
/// [`ToSocketAddrs`]: ../std/net/trait.ToSocketAddrs.html
///
/// `&mut T` 參考獲得上述所有特徵（除了 `ToSocketAddrs`），此外若 `T` 實作了以下特徵，
/// 則也有：
///
/// * [`AsMut`]
/// * [`FnMut`] \（此外，若 `T: FnMut`，`&mut T` 參考也獲得 [`FnOnce`]）
/// * [`fmt::Write`]
/// * [`Iterator`]
/// * [`DoubleEndedIterator`]
/// * [`ExactSizeIterator`]
/// * [`FusedIterator`]
/// * [`TrustedLen`]
/// * [`Send`]
/// * [`io::Write`]
/// * [`Read`]
/// * [`Seek`]
/// * [`BufRead`]
///
/// [`FusedIterator`]: iter::FusedIterator
/// [`TrustedLen`]: iter::TrustedLen
/// [`Seek`]: ../std/io/trait.Seek.html
/// [`BufRead`]: ../std/io/trait.BufRead.html
/// [`Read`]: ../std/io/trait.Read.html
/// [`io::Write`]: ../std/io/trait.Write.html
///
/// 此外，當且僅當 `T` 實作 [`Sync`] 時，`&T` 參考才實作 [`Send`]。
///
/// 請注意，由於方法呼叫的解引用強制轉換，直接呼叫特徵方法的行為就像它們對參考和擁有值都有效！
/// 這裡描述的實作是針對泛型上下文的，其中最終型別 `T` 是型別參數或未在本地已知。
///
/// # Safety
///
/// 對所有型別 `T: ?Sized`，以及所有 `t: &T` 或 `t: &mut T`，當此類值跨越 API 邊界時，
/// 通常必須維持以下不變性：
///
/// * `t` 非空
/// * `t` 對齊到 `align_of_val(t)`
/// * 若 `size_of_val(t) > 0`，則 `t` 對 `size_of_val(t)` 個位元組是可解引用的
///
/// 若 `t` 指向地址 `a`，對 N 個位元組「可解引用」意味著記憶體範圍 `[a, a + N)` 全部包含在
/// 單一[配置][allocation]中。
///
/// 例如，這意味著安全函式中的不安全程式碼可以假設呼叫者傳遞的引數保證了這些不變性，
/// 並且可以假設它呼叫的任何安全函式的回傳值都保證了這些不變性。
///
/// 對於另一個方向，情況更為複雜：當不安全程式碼將引數傳遞給安全函式或從安全函式回傳值時，
/// 它們通常*至少*不得違反這些不變性。完整的要求更嚴格，因為參考通常必須指向可以安全用作
/// 型別 `T` 的資料。
///
/// 尚未決定不安全程式碼是否可以暫時對內部資料違反這些不變性。因此，暫時對內部資料違反這些
/// 不變性的不安全程式碼可能是不健全的，或者根據此問題的決定方式，在未來版本的 Rust 中變為不健全。
///
/// [allocation]: ptr#allocation
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_ref {}

#[rustc_doc_primitive = "fn"]
//
/// 函式指標，例如 `fn(usize) -> bool`。
///
/// *另請參閱特徵 [`Fn`]、[`FnMut`] 和 [`FnOnce`]。*
///
/// 函式指標是指向*程式碼*而非資料的指標。它們可以像函式一樣被呼叫。
/// 像參考一樣，函式指標在許多方面被假定為非空，因此如果你想透過 FFI 傳遞函式指標並能夠
/// 容納空指標，請將你的型別設為 [`Option<fn()>`](core::option#options-and-pointers-nullable-pointers)
/// 並附上你所需的簽名。
///
/// 請注意，FFI 需要額外注意以確保呼叫兩側的 ABI 匹配。確切的要求目前尚未記錄。
///
/// ### Safety
///
/// 普通的函式指標是透過轉換普通函式或不捕獲環境的閉包來獲得的：
///
/// ```
/// fn add_one(x: usize) -> usize {
///     x + 1
/// }
///
/// let ptr: fn(usize) -> usize = add_one;
/// assert_eq!(ptr(5), 6);
///
/// let clos: fn(usize) -> usize = |x| x + 5;
/// assert_eq!(clos(5), 10);
/// ```
///
/// 除了因簽名而有所不同之外，函式指標有兩種類型：安全和不安全。
/// 普通的 `fn()` 函式指標只能指向安全函式，而 `unsafe fn()` 函式指標可以指向安全或不安全的函式。
///
/// ```
/// fn add_one(x: usize) -> usize {
///     x + 1
/// }
///
/// unsafe fn add_one_unsafely(x: usize) -> usize {
///     x + 1
/// }
///
/// let safe_ptr: fn(usize) -> usize = add_one;
///
/// //ERROR: mismatched types: expected normal fn, found unsafe fn
/// //let bad_ptr: fn(usize) -> usize = add_one_unsafely;
///
/// let unsafe_ptr: unsafe fn(usize) -> usize = add_one_unsafely;
/// let really_safe_ptr: unsafe fn(usize) -> usize = add_one;
/// ```
///
/// ### ABI
///
/// 除此之外，函式指標還可以根據使用的 ABI 而有所不同。這是透過在型別前加上 `extern` 關鍵字，
/// 後跟相關的 ABI 來實現的。預設的 ABI 是 "Rust"，即 `fn()` 與 `extern "Rust" fn()` 是完全相同的型別。
/// 指向具有 C ABI 函式的指標型別為 `extern "C" fn()`。
///
/// `extern "ABI" { ... }` 區塊宣告具有 ABI "ABI" 的函式。這裡的預設值是 "C"，
/// 即在 `extern {...}` 區塊中宣告的函式具有 "C" ABI。
///
/// 關於更多資訊和支援的 ABI 列表，請參閱 [nomicon 中關於外部呼叫慣例的章節][nomicon-abi]。
///
/// [nomicon-abi]: ../nomicon/ffi.html#foreign-calling-conventions
///
/// ### 可變參數函式
///
/// 具有 "C" 或 "cdecl" ABI 的外部函式宣告也可以是*可變參數的*，允許以可變數量的引數呼叫它們。
/// 普通的 Rust 函式，即使具有 `extern "ABI"`，也不能是可變參數的。
/// 關於更多資訊，請參閱 [nomicon 中關於可變參數函式的章節][nomicon-variadic]。
///
/// [nomicon-variadic]: ../nomicon/ffi.html#variadic-functions
///
/// ### 建立函式指標
///
/// 當 `bar` 是函式的名稱時，表達式 `bar` *不是*函式指標。而是，它表示一個無法命名的型別的值，
/// 唯一標識函式 `bar`。該值是零大小的，因為型別已經標識了函式。這樣做的好處是
/// 「呼叫」該值（它實作了 `Fn*` 特徵）不需要動態分派。
///
/// 這個零大小型別*強制轉換*為普通的函式指標。例如：
///
/// ```rust
/// fn bar(x: i32) {}
///
/// let not_bar_ptr = bar; // `not_bar_ptr` is zero-sized, uniquely identifying `bar`
/// assert_eq!(size_of_val(&not_bar_ptr), 0);
///
/// let bar_ptr: fn(i32) = not_bar_ptr; // force coercion to function pointer
/// assert_eq!(size_of_val(&bar_ptr), size_of::<usize>());
///
/// let footgun = &bar; // this is a shared reference to the zero-sized type identifying `bar`
/// ```
///
/// 最後一行顯示 `&bar` 也不是函式指標。而是，它是對標識 `bar` 的函式特定 ZST 的參考。
/// 當 `bar` 是函式時，`&bar` 基本上永遠不是你想要的。
///
/// ### 與整數之間的轉換
///
/// 你可以直接將函式指標轉換為整數：
///
/// ```rust
/// let fnptr: fn(i32) -> i32 = |x| x+2;
/// let fnptr_addr = fnptr as usize;
/// ```
///
/// 然而，直接轉換回來是不可能的。你需要使用 `transmute`：
///
/// ```rust
/// # #[cfg(not(miri))] { // FIXME: use strict provenance APIs once they are stable, then remove this `cfg`
/// # let fnptr: fn(i32) -> i32 = |x| x+2;
/// # let fnptr_addr = fnptr as usize;
/// let fnptr = fnptr_addr as *const ();
/// let fnptr: fn(i32) -> i32 = unsafe { std::mem::transmute(fnptr) };
/// assert_eq!(fnptr(40), 42);
/// # }
/// ```
///
/// 關鍵是，我們在 `transmute` 為函式指標之前先 `as` 轉換為原始指標。
/// 這避免了整數到指標的 `transmute`，這可能會有問題。
/// 在原始指標和函式指標之間（即兩種指標型別）進行轉換是可以的。
///
/// 請注意，所有這些都不能移植到函式指標和資料指標大小不同的平台。
///
/// ### ABI 相容性
///
/// 一般而言，當一個函式以某個簽名宣告，但透過具有不同簽名的函式指標呼叫時，
/// 兩個簽名必須*ABI 相容*，否則透過該函式指標呼叫函式是未定義行為。
/// ABI 相容性比僅有相同的記憶體佈局嚴格得多；例如，即使 `i32` 和 `f32` 有相同的大小和對齊方式，
/// 它們可能在不同的暫存器中傳遞，因此不具 ABI 相容性。
///
/// ABI 相容性問題只出現在更改函式指標型別的程式碼，以及透過 `extern` 區塊匯入函式的程式碼中。
/// 更改函式指標的型別非常不安全（比 [`transmute_copy`][mem::transmute_copy] 還要不安全得多），
/// 應該只在最特殊的情況下發生。大多數 Rust 程式碼只是透過 `use` 匯入函式。
/// 因此，你很可能不必擔心 ABI 相容性。
///
/// 但假設有這樣的情況，規則是什麼？對於本節，我們只考慮直接的 Rust 到 Rust 呼叫的 ABI
///（定義和呼叫位置都對 Rust 編譯器可見），而不是一般的連結——一旦函式透過 `extern` 區塊匯入，
/// 就有更多需要考慮的事情，這裡不展開。請注意，這也適用於透過函式指標跨語言邊界傳遞/呼叫函式。
///
/// **本節中的任何內容都不應被視為非 Rust 到 Rust 呼叫的保證，即使使用了 `core::ffi` 或 `libc` 的型別。**
///
/// 要使兩個簽名被視為*ABI 相容*，它們必須使用相容的 ABI 字串，必須接受相同數量的引數，
/// 且各個引數型別和回傳型別必須 ABI 相容。ABI 字串透過 `extern "ABI" fn(...) -> ...` 宣告；
/// 請注意，`fn name(...) -> ...` 隱式使用 `"Rust"` ABI 字串，
/// 而 `extern fn name(...) -> ...` 隱式使用 `"C"` ABI 字串。
///
/// 若 ABI 字串相同，或者呼叫者的 ABI 字串是 `$X-unwind` 而被呼叫者的 ABI 字串是 `$X`，
/// 則保證 ABI 字串相容，其中 `$X` 是以下之一：
/// "C"、"aapcs"、"fastcall"、"stdcall"、"system"、"sysv64"、"thiscall"、"vectorcall"、"win64"。
///
/// 以下型別保證 ABI 相容：
///
/// - `*const T`、`*mut T`、`&T`、`&mut T`、`Box<T>`（具體而言，只有 `Box<T, Global>`）和
///   `NonNull<T>` 對所有 `T` 相互之間都具 ABI 相容性。若不同的 `T` 具有相同的元資料型別
///   （`<T as Pointee>::Metadata`），它們也相互具 ABI 相容性。
/// - `usize` 與相同大小的 `uN` 整數型別具 ABI 相容性，同樣地 `isize` 與相同大小的 `iN` 整數型別具 ABI 相容性。
/// - `char` 與 `u32` 具 ABI 相容性。
/// - 任何兩種 `fn`（函式指標）型別若具有相同的 ABI 字串或 ABI 字串只在尾部的 `-unwind` 不同，
///   則相互之間具 ABI 相容性，與其餘簽名無關。（這表示你可以將 `fn()` 傳遞給期望 `fn(i32)` 的函式，
///   呼叫在 ABI 上是有效的。被呼叫者接收到將函式指標從 `fn()` 轉換為 `fn(i32)` 的結果；
///   那個轉換本身是定義良好的操作，只是之後呼叫那個函式指標幾乎肯定是未定義行為。）
/// - 任何兩種大小為 0 且對齊為 1 的型別具 ABI 相容性。
/// - `repr(transparent)` 型別 `T` 與其唯一的非平凡欄位具 ABI 相容性，
///   即唯一大小不為 0 且對齊不為 1 的欄位（如果有這樣的欄位的話）。
/// - `i32` 與 `NonZero<i32>` 具 ABI 相容性，所有其他整數型別類似。
/// - 若 `T` 保證受到[空指標優化](option/index.html#representation)的影響，且 `E` 是滿足以下要求的列舉，
///   則 `T` 和 `E` 具 ABI 相容性。這樣的列舉 `E` 稱為「類 option」。
///   - 列舉 `E` 使用 [`Rust` 表示方式]，且不被 `align` 或 `packed` 表示方式修飾符修改。
///   - 列舉 `E` 恰好有兩個變體。
///   - 一個變體恰好有一個欄位，型別為 `T`。
///   - 另一個變體的所有欄位大小為零且對齊為 1 個位元組。
///
/// 此外，ABI 相容性滿足以下一般性質：
///
/// - 每種型別與自身具 ABI 相容性。
/// - 若 `T1` 和 `T2` 具 ABI 相容性，且 `T2` 和 `T3` 具 ABI 相容性，則 `T1` 和 `T3` 也具 ABI 相容性
///   （即 ABI 相容性是傳遞的）。
/// - 若 `T1` 和 `T2` 具 ABI 相容性，則 `T2` 和 `T1` 也具 ABI 相容性（即 ABI 相容性是對稱的）。
///
/// 在特定目標上可能有更多簽名具 ABI 相容性，但不應依賴這一點，因為它不可移植且不是穩定的保證。
///
/// 一般而言型別*不*具 ABI 相容性的值得注意的情況：
/// * `bool` vs `u8`、`i32` vs `u32`、`char` vs `i32`：在某些目標上，這些型別的呼叫慣例
///   在對暫存器中值未使用的剩餘位元的保證上有所不同。
/// * `i32` vs `f32` 也不相容，如前所述。
/// * `struct Foo(u32)` 和 `u32` 不相容（沒有 `repr(transparent)`），因為結構體是聚合型別，
///   通常以與 `i32` 等基本型別不同的方式傳遞。
///
/// 請注意，這些規則描述了兩種完全已知型別何時具 ABI 相容性。在考慮在另一個 crate（包括標準函式庫）
/// 中宣告的型別的 ABI 相容性時，要考慮任何具有私有欄位或 `#[non_exhaustive]` 屬性的型別
/// 可能會作為非破壞性更新改變其佈局，除非另有記錄——因此，例如，即使這樣的型別目前是 1-ZST 或
/// `repr(transparent)`，這也可能隨任何函式庫版本更新而改變。
///
/// 若宣告的簽名和函式指標的簽名具 ABI 相容性，則函式呼叫的行為就像每個引數都從函式指標中的型別
/// [`transmute`d][mem::transmute] 到函式宣告中的型別，且回傳值從宣告中的型別
/// [`transmute`d][mem::transmute] 到指標中的型別。所有關於轉換的常規注意事項和考量都適用；
/// 例如，若函式期望 `NonZero<i32>` 而函式指標使用 ABI 相容型別 `Option<NonZero<i32>>`，
/// 且用於引數的值是 `None`，則此呼叫是未定義行為，因為將 `None::<NonZero<i32>>` 轉換為
/// `NonZero<i32>` 違反了非零要求。
///
/// ### 特徵實作
///
/// 在本文件中，簡寫 `fn(T₁, T₂, …, Tₙ)` 用來表示不同長度的非可變參數函式指標。
/// 請注意，這是為了避免重複文件的方便記號，並非有效的 Rust 語法。
///
/// 以下特徵對具有任意數量引數和任何 ABI 的函式指標都有實作。
///
/// * [`PartialEq`]
/// * [`Eq`]
/// * [`PartialOrd`]
/// * [`Ord`]
/// * [`Hash`]
/// * [`Pointer`]
/// * [`Debug`]
/// * [`Clone`]
/// * [`Copy`]
/// * [`Send`]
/// * [`Sync`]
/// * [`Unpin`]
/// * [`UnwindSafe`]
/// * [`RefUnwindSafe`]
///
/// 請注意，雖然此型別實作了 `PartialEq`，但比較函式指標是不可靠的：
/// 指向相同函式的指標可能比較為不相等（因為函式在多個程式碼生成單元中可能重複），
/// 而指向*不同*函式的指標可能比較為相等（因為相同的函式可以在程式碼生成單元中去重）。
///
/// [`Hash`]: hash::Hash
/// [`Pointer`]: fmt::Pointer
/// [`UnwindSafe`]: panic::UnwindSafe
/// [`RefUnwindSafe`]: panic::RefUnwindSafe
/// [`Rust` 表示方式]: <https://doc.rust-lang.org/reference/type-layout.html#the-rust-representation>
///
/// 此外，所有*安全*函式指標都實作了 [`Fn`]、[`FnMut`] 和 [`FnOnce`]，
/// 因為這些特徵被編譯器特別識別。
#[stable(feature = "rust1", since = "1.0.0")]
mod prim_fn {}

// Required to make auto trait impls render.
// See src/librustdoc/passes/collect_trait_impls.rs:collect_trait_impls
#[doc(hidden)]
impl<Ret, T> fn(T) -> Ret {}
