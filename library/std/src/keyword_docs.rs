#[doc(keyword = "as")]
//
/// 在型別之間轉型、重新命名匯入，或限定關聯項目的路徑。
///
/// # 型別轉型
///
/// `as` 最常用於將基本型別轉換為其他基本型別，但它還有其他用途，包括將指標轉換為位址、將位址轉換為指標，以及將指標轉換為其他指標。
///
/// ```rust
/// let thing1: u8 = 89.0 as u8;
/// assert_eq!('B' as u32, 66);
/// assert_eq!(thing1 as char, 'Y');
/// let thing2: f32 = thing1 as f32 + 10.5;
/// assert_eq!(true as u8 + thing2 as u8, 100);
/// ```
///
/// 一般而言，任何可以透過標記型別來執行的轉型，也都可以使用 `as` 來完成。因此，除了寫 `let x: u32 = 123`，你也可以寫 `let x = 123 as u32`（注意：在那種情況下，`let x: u32 = 123` 會是最佳寫法）。然而反過來則不然；明確使用 `as` 允許一些隱式不允許的強制轉換，例如改變原始指標的型別或將閉包轉換為原始指標。
///
/// `as` 可以被視為 `From` 和 `Into` 的基本原語：`as` 只適用於基本型別（`u8`、`bool`、`str`、指標等），而 `From` 和 `Into` 也適用於 `String` 或 `Vec` 等型別。
///
/// `as` 也可以與 `_` 佔位符一起使用，當目標型別可以被推斷時。請注意，這可能會導致推斷失敗，通常此類程式碼應使用明確的型別以求清晰和穩定。這在使用 `as *const _` 或 `as *mut _` 轉換指標時最為有用，不過建議使用 [`cast`][const-cast] 方法而非 `as *const _`，對於 `as *mut _` 也是[一樣的][mut-cast]：那些方法讓意圖更加清晰。
///
/// # 重新命名匯入
///
/// `as` 也用於在 [`use`] 和 [`extern crate`][`crate`] 陳述句中重新命名匯入：
///
/// ```
/// # #[allow(unused_imports)]
/// use std::{mem as memory, net as network};
/// // Now you can use the names `memory` and `network` to refer to `std::mem` and `std::net`.
/// ```
///
/// # 限定路徑
///
/// 你也會發現在 `From` 和 `Into`，乃至所有 trait 中，`as` 被用於_完全限定路徑_，這是一種消除關聯項目歧義的方式，即函式、常數和型別。例如，如果你有一個型別實作了兩個具有相同方法名稱的 trait（例如 `Into::<u32>::into` 和 `Into::<u64>::into`），你可以用 `<MyThing as Into<u32>>::into(my_thing)`[^as-use-from] 來說明你要使用哪個方法。這相當冗長，但幸運的是，Rust 的型別推斷通常能讓你不需要這樣做，雖然偶爾還是必要的，特別是對於回傳泛型型別如 `Into::into` 的方法，或不接受 `self` 的方法。在巨集中使用更為常見，因為它可以提供必要的衛生性。
///
/// [^as-use-from]: 你可能永遠不應該對 `Into` 使用此語法，而應改寫 `T::from(my_thing)`。只是剛好在標準函式庫中沒有很好的例子來說明這個語法。另外，在撰寫本文時，編譯器傾向於建議使用完全限定路徑來修正有歧義的 `Into::into` 呼叫，所以這個範例應該讓人感到熟悉。
///
/// # 延伸閱讀
///
/// 關於 `as` 的更多功能，請參閱 Reference 中的[型別轉型表達式][type cast expressions]、[重新命名已匯入的實體][renaming imported entities]、[重新命名 `extern` crate][renaming `extern` crates] 以及[限定路徑][qualified paths]。
///
/// [type cast expressions]: ../reference/expressions/operator-expr.html#type-cast-expressions
/// [renaming imported entities]: https://doc.rust-lang.org/reference/items/use-declarations.html#as-renames
/// [renaming `extern` crates]: https://doc.rust-lang.org/reference/items/extern-crates.html#r-items.extern-crate.as
/// [qualified paths]: ../reference/paths.html#qualified-paths
/// [`crate`]: keyword.crate.html
/// [`use`]: keyword.use.html
/// [const-cast]: pointer::cast
/// [mut-cast]: primitive.pointer.html#method.cast-1
mod as_keyword {}

#[doc(keyword = "break")]
//
/// 從迴圈或有標籤的區塊提前退出。
///
/// 當遇到 `break` 時，相關迴圈主體的執行會立即終止。
///
/// ```rust
/// let mut last = 0;
///
/// for x in 1..100 {
///     if x > 12 {
///         break;
///     }
///     last = x;
/// }
///
/// assert_eq!(last, 12);
/// println!("{last}");
/// ```
///
/// break 表達式通常與包含 `break` 的最內層迴圈關聯，但可以使用標籤來指定受影響的外層迴圈。
///
/// ```rust
/// 'outer: for i in 1..=5 {
///     println!("outer iteration (i): {i}");
///
///     '_inner: for j in 1..=200 {
///         println!("    inner iteration (j): {j}");
///         if j >= 3 {
///             // breaks from inner loop, lets outer loop continue.
///             break;
///         }
///         if i >= 2 {
///             // breaks from outer loop, and directly to "Bye".
///             break 'outer;
///         }
///     }
/// }
/// println!("Bye.");
/// ```
///
/// 當與 `loop` 關聯時，break 表達式可用於從該迴圈回傳一個值。這只對 `loop` 有效，對其他任何類型的迴圈無效。如果 `break;` 未指定值，則回傳 `()`。迴圈中的每個 `break` 必須回傳相同的型別。
///
/// ```rust
/// let (mut a, mut b) = (1, 1);
/// let result = loop {
///     if b > 10 {
///         break b;
///     }
///     let c = a + b;
///     a = b;
///     b = c;
/// };
/// // first number in Fibonacci sequence over 10:
/// assert_eq!(result, 13);
/// println!("{result}");
/// ```
///
/// 也可以從任何*有標籤的*區塊提前退出並回傳值。如果 `break;` 未指定值，則回傳 `()`。
///
/// ```rust
/// let inputs = vec!["Cow", "Cat", "Dog", "Snake", "Cod"];
///
/// let mut results = vec![];
/// for input in inputs {
///     let result = 'filter: {
///         if input.len() > 3 {
///             break 'filter Err("Too long");
///         };
///
///         if !input.contains("C") {
///             break 'filter Err("No Cs");
///         };
///
///         Ok(input.to_uppercase())
///     };
///
///     results.push(result);
/// }
///
/// // [Ok("COW"), Ok("CAT"), Err("No Cs"), Err("Too long"), Ok("COD")]
/// println!("{:?}", results)
/// ```
///
/// 如需更多細節，請參閱 [Reference 中的「break 表達式」][Reference on "break expression"] 和 [Reference 中的「break 與迴圈值」][Reference on "break and loop values"]。
///
/// [Reference on "break expression"]: ../reference/expressions/loop-expr.html#break-expressions
/// [Reference on "break and loop values"]:
/// ../reference/expressions/loop-expr.html#break-and-loop-values
mod break_keyword {}

#[doc(keyword = "const")]
//
/// 編譯期常數、編譯期區塊、可在編譯期求值的函式，以及原始指標。
///
/// ## 編譯期常數
///
/// 有時某個值在程式中被多次使用，反覆複製會變得不方便。更何況，將它設為一個傳遞給每個需要它的函式的變數，並不總是可行或合適的。在這些情況下，`const` 關鍵字提供了一個方便的替代方案，避免程式碼重複：
///
/// ```rust
/// const THING: u32 = 0xABAD1DEA;
///
/// let foo = 123 + THING;
/// ```
///
/// 常數必須明確標注型別；與 `let` 不同，你不能忽略其型別並讓編譯器推斷。任何常數值都可以定義在 `const` 中，實際上這涵蓋了大多數在常數中合理存在的值（除了 `const fn` 外）。例如，你不能將 [`File`] 作為 `const`。
///
/// [`File`]: crate::fs::File
///
/// 常數中唯一允許的生命週期是 `'static`，它涵蓋了 Rust 程式中的所有其他生命週期。例如，如果你想定義一個常數字串，會像這樣：
///
/// ```rust
/// const WORDS: &'static str = "hello rust!";
/// ```
///
/// 由於靜態生命週期省略，通常不需要明確使用 `'static`：
///
/// ```rust
/// const WORDS: &str = "hello convenience!";
/// ```
///
/// `const` 項目看起來與 `static` 項目非常相似，這讓人對何時應使用哪個感到困惑。簡單來說，常數會在其被使用的地方內聯，使得使用它們等同於直接用 `const` 的值替換其名稱。另一方面，靜態變數指向記憶體中的單一位置，所有存取都共享該位置。這意味著，與常數不同，它們不能有解構子，並且在整個程式碼庫中充當單一值。
///
/// 常數和靜態項目一樣，應始終使用 `SCREAMING_SNAKE_CASE` 命名。
///
/// 關於 `const` 的更多細節，請參閱 [Rust Book] 或 [Reference]。
///
/// ## 編譯期區塊
///
/// `const` 關鍵字也可用於定義在編譯期求值的程式碼區塊。這對於確保某些計算在最佳化發生之前以及在執行期之前完成很有用。如需更多細節，請參閱 [Reference][const-blocks]。
///
/// ## 可在編譯期求值的函式
///
/// `const` 關鍵字的另一個主要用途是在 `const fn` 中。這將函式標記為可在 `const` 或 `static` 項目的主體以及陣列初始化器（通常稱為「const 上下文」）中呼叫。`const fn` 在可執行的操作集合上受到限制，以確保它們能在編譯期求值。請參閱 [Reference][const-eval] 以了解更多細節。
///
/// 將 `fn` 轉換為 `const fn` 對該函式在執行期的使用沒有任何影響。
///
/// ## `const` 的其他用途
///
/// `const` 關鍵字也與 `mut` 結合用於原始指標，如 `*const T` 和 `*mut T` 所示。關於 `const` 在原始指標中的更多用法，可以閱讀 Rust 文件中關於[指標基本型別][pointer primitive]的說明。
///
/// [pointer primitive]: pointer
/// [Rust Book]: ../book/ch03-01-variables-and-mutability.html#constants
/// [Reference]: ../reference/items/constant-items.html
/// [const-blocks]: ../reference/expressions/block-expr.html#const-blocks
/// [const-eval]: ../reference/const_eval.html
mod const_keyword {}

#[doc(keyword = "continue")]
//
/// 跳至迴圈的下一次疊代。
///
/// 當遇到 `continue` 時，目前的疊代會終止，將控制權交還給迴圈頭，通常繼續進行下一次疊代。
///
/// ```rust
/// // Printing odd numbers by skipping even ones
/// for number in 1..=10 {
///     if number % 2 == 0 {
///         continue;
///     }
///     println!("{number}");
/// }
/// ```
///
/// 與 `break` 一樣，`continue` 通常與最內層的外圍迴圈關聯，但可以使用標籤來指定受影響的迴圈。
///
/// ```rust
/// // Print Odd numbers under 30 with unit <= 5
/// 'tens: for ten in 0..3 {
///     '_units: for unit in 0..=9 {
///         if unit % 2 == 0 {
///             continue;
///         }
///         if unit > 5 {
///             continue 'tens;
///         }
///         println!("{}", ten * 10 + unit);
///     }
/// }
/// ```
///
/// 如需更多細節，請參閱 reference 中的 [continue 表達式][continue expressions]。
///
/// [continue expressions]: ../reference/expressions/loop-expr.html#continue-expressions
mod continue_keyword {}

#[doc(keyword = "crate")]
//
/// 一個 Rust 二進位檔或函式庫。
///
/// `crate` 關鍵字的主要用途是作為 `extern crate` 宣告的一部分，用於指定對宣告所在 crate 外部 crate 的依賴。Crate 是 Rust 程式碼的基本編譯單位，可以視為函式庫或專案。關於 crate 的更多資訊可以在 [Reference] 中找到。
///
/// ```rust ignore
/// extern crate rand;
/// extern crate my_crate as thing;
/// extern crate std; // implicitly added to the root of every Rust project
/// ```
///
/// `as` 關鍵字可用於更改在你的專案中如何引用這個 crate。如果 crate 名稱包含連字號，它會隱式地以底線替換連字號的方式匯入。
///
/// `crate` 也可以與 `pub` 結合使用，表示附加的項目只對同一 crate 中的其他成員公開。
///
/// ```rust
/// # #[allow(unused_imports)]
/// pub(crate) use std::io::Error as IoError;
/// pub(crate) enum CoolMarkerType { }
/// pub struct PublicThing {
///     pub(crate) semi_secret_thing: bool,
/// }
/// ```
///
/// `crate` 也用於表示模組的絕對路徑，其中 `crate` 指向目前 crate 的根。例如，`crate::foo::bar` 在同一 crate 中的任何地方都指的是模組 `foo` 中名為 `bar` 的名稱。
///
/// [Reference]: ../reference/items/extern-crates.html
mod crate_keyword {}

#[doc(keyword = "else")]
//
/// 當 [`if`] 條件求值為 [`false`] 時要求值的表達式。
///
/// `else` 表達式是可選的。當沒有提供 else 表達式時，假設其求值為單元型別 `()`。
///
/// `else` 區塊求值的型別必須與 `if` 區塊求值的型別相容。
///
/// 如下所示，`else` 後面必須跟著：`if`、`if let` 或一個區塊 `{}`，並且它將回傳該表達式的值。
///
/// ```rust
/// let result = if true == false {
///     "oh no"
/// } else if "something" == "other thing" {
///     "oh dear"
/// } else if let Some(200) = "blarg".parse::<i32>().ok() {
///     "uh oh"
/// } else {
///     println!("Sneaky side effect.");
///     "phew, nothing's broken"
/// };
/// ```
///
/// 這是另一個範例，但在這裡我們不嘗試回傳表達式：
///
/// ```rust
/// if true == false {
///     println!("oh no");
/// } else if "something" == "other thing" {
///     println!("oh dear");
/// } else if let Some(200) = "blarg".parse::<i32>().ok() {
///     println!("uh oh");
/// } else {
///     println!("phew, nothing's broken");
/// }
/// ```
///
/// 上述程式碼_仍然_是一個表達式，但它總是求值為 `()`。
///
/// 跟在 `if` 表達式後面的 `else` 區塊數量可能沒有限制，但如果你有多個，使用 [`match`] 表達式可能更合適。
///
/// 在 [Rust Book] 中閱讀更多關於控制流程的資訊。
///
/// [Rust Book]: ../book/ch03-05-control-flow.html#handling-multiple-conditions-with-else-if
/// [`match`]: keyword.match.html
/// [`false`]: keyword.false.html
/// [`if`]: keyword.if.html
mod else_keyword {}

#[doc(keyword = "enum")]
//
/// 一種可以是多個變體之一的型別。
///
/// Rust 中的列舉與 C 等其他編譯型語言的列舉相似，但有重要的差異，使其更加強大。如果你有函數式程式設計背景，Rust 所稱的列舉更常被稱為[代數資料型別][ADT]。重要的是，每個列舉變體都可以附帶資料。
///
/// ```rust
/// # struct Coord;
/// enum SimpleEnum {
///     FirstVariant,
///     SecondVariant,
///     ThirdVariant,
/// }
///
/// enum Location {
///     Unknown,
///     Anonymous,
///     Known(Coord),
/// }
///
/// enum ComplexEnum {
///     Nothing,
///     Something(u32),
///     LotsOfThings {
///         usual_struct_stuff: bool,
///         blah: String,
///     }
/// }
///
/// enum EmptyEnum { }
/// ```
///
/// 第一個列舉是你在 C 風格語言中會看到的那種列舉。第二個展示了一個儲存位置資料的假設性範例，其中 `Coord` 是任何其他需要的型別，例如一個結構體。第三個範例展示了變體可以儲存的資料種類，從無到元組，再到匿名結構體。
///
/// 實例化列舉變體需要明確使用列舉名稱作為命名空間，後接其中一個變體。以上範例中 `SimpleEnum::SecondVariant` 就是一個例子。當資料伴隨著變體出現時，例如 Rust 內建的 [`Option`] 型別，資料會按型別描述的方式添加，例如 `Option::Some(123)`。結構體類型的變體也是如此，看起來像 `ComplexEnum::LotsOfThings { usual_struct_stuff: true, blah: "hello!".to_string(), }`。空列舉與 [`!`] 類似，完全無法實例化，主要用於以有趣的方式與型別系統互動。
///
/// 如需更多資訊，請參閱 [Rust Book] 或 [Reference]
///
/// [ADT]: https://en.wikipedia.org/wiki/Algebraic_data_type
/// [Rust Book]: ../book/ch06-01-defining-an-enum.html
/// [Reference]: ../reference/items/enumerations.html
mod enum_keyword {}

#[doc(keyword = "extern")]
//
/// 連結或匯入外部程式碼。
///
/// `extern` 關鍵字在 Rust 中有兩個用途。一是與 [`crate`] 關鍵字結合，讓你的 Rust 程式碼能感知專案中的其他 Rust crate，即 `extern crate lazy_static;`。另一個用途是在外部函式介面（FFI）中。
///
/// `extern` 在 FFI 中有兩種不同的使用情境。第一種是以外部區塊的形式，用於宣告 Rust 程式碼可以呼叫外部程式碼的函式介面。這種 `extern` 的使用是不安全的，因為我們在向編譯器斷言所有函式宣告都是正確的。如果不正確，使用這些項目可能會導致未定義行為。
///
/// ```rust ignore
/// // SAFETY: The function declarations given below are in
/// // line with the header files of `my_c_library`.
/// #[link(name = "my_c_library")]
/// unsafe extern "C" {
///     fn my_c_function(x: i32) -> bool;
/// }
/// ```
///
/// 這段程式碼在 Unix 類系統上會嘗試與 `libmy_c_library.so` 連結，在 Windows 上則是 `my_c_library.dll`，如果找不到可連結的目標則會 panic。然後 Rust 程式碼可以像使用任何其他不安全 Rust 函式一樣使用 `my_c_function`。使用非 Rust 語言和 FFI 本質上是不安全的，所以通常會在 C API 外面建立包裝器。
///
/// FFI 的鏡像用例也是透過 `extern` 關鍵字完成的：
///
/// ```rust
/// #[unsafe(no_mangle)]
/// pub extern "C" fn callable_from_c(x: i32) -> bool {
///     x % 3 == 0
/// }
/// ```
///
/// 如果編譯為動態函式庫，產生的 .so 就可以從 C 函式庫連結，函式可以像來自任何其他函式庫一樣使用。
///
/// 關於 FFI 的更多資訊，請參閱 [Rust book] 或 [Reference]。
///
/// [Rust book]:
/// ../book/ch19-01-unsafe-rust.html#using-extern-functions-to-call-external-code
/// [Reference]: ../reference/items/external-blocks.html
/// [`crate`]: keyword.crate.html
mod extern_keyword {}

#[doc(keyword = "false")]
//
/// 一個型別為 [`bool`] 的值，代表邏輯上的**假**。
///
/// `false` 是 [`true`] 的邏輯相反。
///
/// 如需更多資訊，請參閱 [`true`] 的文件。
///
/// [`true`]: keyword.true.html
mod false_keyword {}

#[doc(keyword = "fn")]
//
/// 一個函式或函式指標。
///
/// 函式是 Rust 中執行程式碼的主要方式。函式區塊，通常直接稱為函式，可以在各種不同的地方定義，並被賦予許多不同的屬性和修飾符。
///
/// 單獨存在於模組中、未附加到任何其他東西的獨立函式很常見，但大多數函式最終會位於 [`impl`] 區塊中，要麼在另一個型別本身上，要麼作為該型別的 trait 實作。
///
/// ```rust
/// fn standalone_function() {
///     // code
/// }
///
/// pub fn public_thing(argument: bool) -> String {
///     // code
///     # "".to_string()
/// }
///
/// struct Thing {
///     foo: i32,
/// }
///
/// impl Thing {
///     pub fn new() -> Self {
///         Self {
///             foo: 42,
///         }
///     }
/// }
/// ```
///
/// 除了以 `fn name(arg: type, ..) -> return_type` 的形式呈現固定型別外，函式也可以宣告一系列型別參數以及它們所符合的 trait 約束。
///
/// ```rust
/// fn generic_function<T: Clone>(x: T) -> (T, T, T) {
///     (x.clone(), x.clone(), x.clone())
/// }
///
/// fn generic_where<T>(x: T) -> T
///     where T: std::ops::Add<Output = T> + Copy
/// {
///     x + x + x
/// }
/// ```
///
/// 在角括號中宣告 trait 約束與使用 `where` 子句在功能上完全相同。由程式設計師決定在每種情況下哪種方式更好，但當內容超過一行時，`where` 往往更好。
///
/// 除了透過 `pub` 公開之外，`fn` 也可以加上 [`extern`] 以用於 FFI。
///
/// 關於各種類型的函式及其用途的更多資訊，請參閱 [Rust book] 或 [Reference]。
///
/// [`impl`]: keyword.impl.html
/// [`extern`]: keyword.extern.html
/// [Rust book]: ../book/ch03-03-how-functions-work.html
/// [Reference]: ../reference/items/functions.html
mod fn_keyword {}

#[doc(keyword = "for")]
//
/// 使用 [`in`] 疊代、使用 [`impl`] 實作 trait，或使用[高階 trait 約束][higher-ranked trait bounds]（`for<'a>`）。
///
/// `for` 關鍵字在許多語法位置中使用：
///
/// * `for` 用於 for-in 迴圈（見下文）。
/// * `for` 用於實作 trait，如 `impl Trait for Type`（關於更多資訊請參閱 [`impl`]）。
/// * `for` 也用於[高階 trait 約束][higher-ranked trait bounds]，如 `for<'a> &'a T: PartialEq<i32>`。
///
/// for-in 迴圈，或更精確地說，疊代器迴圈，是 Rust 中一種常見做法的簡單語法糖：對任何實作 [`IntoIterator`] 的東西進行迴圈，直到 `.into_iter()` 回傳的疊代器回傳 `None`（或迴圈主體使用 `break`）。
///
/// ```rust
/// for i in 0..5 {
///     println!("{}", i * 2);
/// }
///
/// for i in std::iter::repeat(5) {
///     println!("turns out {i} never stops being 5");
///     break; // would loop forever otherwise
/// }
///
/// 'outer: for x in 5..50 {
///     for y in 0..10 {
///         if x == y {
///             break 'outer;
///         }
///     }
/// }
/// ```
///
/// 如上例所示，`for` 迴圈（以及所有其他迴圈）可以被標記，使用與生命週期類似的語法（僅視覺上相似，實際上完全不同）。對 `break` 使用相同的標籤會中斷被標記的迴圈，這對內層迴圈很有用。它絕對不是 goto。
///
/// `for` 迴圈展開如下所示：
///
/// ```rust
/// # fn code() { }
/// # let iterator = 0..2;
/// for loop_variable in iterator {
///     code()
/// }
/// ```
///
/// ```rust
/// # fn code() { }
/// # let iterator = 0..2;
/// {
///     let result = match IntoIterator::into_iter(iterator) {
///         mut iter => loop {
///             match iter.next() {
///                 None => break,
///                 Some(loop_variable) => { code(); },
///             };
///         },
///     };
///     result
/// }
/// ```
///
/// 關於所示功能的更多細節，請參閱 [`IntoIterator`] 文件。
///
/// 關於 for 迴圈的更多資訊，請參閱 [Rust book] 或 [Reference]。
///
/// 另請參閱 [`loop`]、[`while`]。
///
/// [`in`]: keyword.in.html
/// [`impl`]: keyword.impl.html
/// [`loop`]: keyword.loop.html
/// [`while`]: keyword.while.html
/// [higher-ranked trait bounds]: ../reference/trait-bounds.html#higher-ranked-trait-bounds
/// [Rust book]:
/// ../book/ch03-05-control-flow.html#looping-through-a-collection-with-for
/// [Reference]: ../reference/expressions/loop-expr.html#iterator-loops
mod for_keyword {}

#[doc(keyword = "if")]
//
/// 當條件成立時對一個區塊求值。
///
/// `if` 是大多數程式設計師熟悉的構造，也是你在程式碼中最常用來實作邏輯的主要方式。然而，與大多數語言不同，`if` 區塊也可以作為表達式使用。
///
/// ```rust
/// # let rude = true;
/// if 1 == 2 {
///     println!("whoops, mathematics broke");
/// } else {
///     println!("everything's fine!");
/// }
///
/// let greeting = if rude {
///     "sup nerd."
/// } else {
///     "hello, friend!"
/// };
///
/// if let Ok(x) = "123".parse::<i32>() {
///     println!("{} double that and you get {}!", greeting, x * 2);
/// }
/// ```
///
/// 上面展示了 `if` 區塊的三種典型形式。第一種是你在許多語言中會看到的那種，帶有可選的 `else` 區塊。第二種將 `if` 用作表達式，只有當所有分支回傳相同型別時才可能。`if` 表達式可以在你預期的任何地方使用。第三種 `if` 區塊是 `if let` 區塊，其行為與使用 `match` 表達式相似：
///
/// ```rust
/// if let Some(x) = Some(123) {
///     // code
///     # let _ = x;
/// } else {
///     // something else
/// }
///
/// match Some(123) {
///     Some(x) => {
///         // code
///         # let _ = x;
///     },
///     _ => {
///         // something else
///     },
/// }
/// ```
///
/// 每種 `if` 表達式都可以根據需要混合搭配使用。
///
/// ```rust
/// if true == false {
///     println!("oh no");
/// } else if "something" == "other thing" {
///     println!("oh dear");
/// } else if let Some(200) = "blarg".parse::<i32>().ok() {
///     println!("uh oh");
/// } else {
///     println!("phew, nothing's broken");
/// }
/// ```
///
/// `if` 關鍵字在 Rust 中還有另一個用途，即作為模式配對本身的一部分，允許使用如 `Some(x) if x > 200` 這樣的模式。
///
/// 關於 `if` 表達式的更多資訊，請參閱 [Rust book] 或 [Reference]。
///
/// [Rust book]: ../book/ch03-05-control-flow.html#if-expressions
/// [Reference]: ../reference/expressions/if-expr.html
mod if_keyword {}

#[doc(keyword = "impl")]
//
/// 為型別實作功能，或一個型別實作某些功能。
///
/// `impl` 關鍵字有兩種用途：
///  * `impl` 區塊是用於為型別實作某些功能的項目。
///  * 在型別位置的 `impl Trait` 可用於指定一個實作了名為 `Trait` 的 trait 的型別。
///
/// # 為型別實作功能
///
/// `impl` 關鍵字主要用於在型別上定義實作。固有實作是獨立的，而 trait 實作用於為型別或其他 trait 實作 trait。
///
/// 實作由函式和常數的定義組成。在 `impl` 區塊中定義的函式可以是獨立的，意味著它會像 `Vec::new()` 一樣被呼叫。如果函式的第一個參數為 `self`、`&self` 或 `&mut self`，它也可以使用方法呼叫語法，這對任何物件導向程式設計師來說都是熟悉的功能，例如 `vec.len()`。
///
/// ## 固有實作
///
/// ```rust
/// struct Example {
///     number: i32,
/// }
///
/// impl Example {
///     fn boo() {
///         println!("boo! Example::boo() was called!");
///     }
///
///     fn answer(&mut self) {
///         self.number += 42;
///     }
///
///     fn get_number(&self) -> i32 {
///         self.number
///     }
/// }
/// ```
///
/// 固有實作定義在哪裡並不重要；其功能在實作型別所在的任何地方都在作用域內。
///
/// ## Trait 實作
///
/// ```rust
/// struct Example {
///     number: i32,
/// }
///
/// trait Thingy {
///     fn do_thingy(&self);
/// }
///
/// impl Thingy for Example {
///     fn do_thingy(&self) {
///         println!("doing a thing! also, number is {}!", self.number);
///     }
/// }
/// ```
///
/// Trait 實作定義在哪裡並不重要；透過匯入它所實作的 trait，其功能可以被引入作用域。
///
/// 關於實作的更多資訊，請參閱 [Rust book][book1] 或 [Reference]。
///
/// # 指定實作某些功能的型別
///
/// `impl` 關鍵字的另一個用途是在 `impl Trait` 語法中，可以理解為「任何（或某個）實作了 Trait 的具體型別」。它可以用作變數宣告的型別，在[參數位置](https://rust-lang.github.io/rfcs/1951-expand-impl-trait.html)或在[回傳位置](https://rust-lang.github.io/rfcs/3425-return-position-impl-trait-in-traits.html)使用。一個相關的使用案例是在處理閉包時，閉包具有無法命名的型別。
///
/// ```rust
/// fn thing_returning_closure() -> impl Fn(i32) -> bool {
///     println!("here's a closure for you!");
///     |x: i32| x % 3 == 0
/// }
/// ```
///
/// 關於 `impl Trait` 語法的更多資訊，請參閱 [Rust book][book2]。
///
/// [book1]: ../book/ch05-03-method-syntax.html
/// [Reference]: ../reference/items/implementations.html
/// [book2]: ../book/ch10-02-traits.html#returning-types-that-implement-traits
mod impl_keyword {}

#[doc(keyword = "in")]
//
/// 使用 [`for`] 疊代一系列值。
///
/// 緊跟在 `in` 後面的表達式必須實作 [`IntoIterator`] trait。
///
/// ## 字面範例：
///
///    * `for _ in 1..3 {}` - 疊代一個不含上界 3 的半開區間。
///    * `for _ in 1..=3 {}` - 疊代一個包含上界 3 的閉合區間。
///
/// （閱讀更多關於[範圍模式][range patterns]的資訊）
///
/// [`IntoIterator`]: ../book/ch13-04-performance.html
/// [range patterns]: ../reference/patterns.html?highlight=range#range-patterns
/// [`for`]: keyword.for.html
///
/// `in` 的另一個用途是與 `pub` 關鍵字結合使用。它允許使用者將項目宣告為只在特定作用域內可見。
///
/// ## 字面範例：
///
///    * `pub(in crate::outer_mod) fn outer_mod_visible_fn() {}` - fn 在 `outer_mod` 中可見
///
/// 從 2018 版本開始，`pub(in path)` 的路徑必須以 `crate`、`self` 或 `super` 開頭。2015 版本也可以使用以 `::` 開頭的路徑或來自 crate 根的模組。
///
/// 如需更多資訊，請參閱 [Reference]。
///
/// [Reference]: ../reference/visibility-and-privacy.html#pubin-path-pubcrate-pubsuper-and-pubself
mod in_keyword {}

#[doc(keyword = "let")]
//
/// 將值綁定到變數。
///
/// `let` 關鍵字的主要用途是在 `let` 陳述句中，用於根據模式將一組新變數引入當前作用域。
///
/// ```rust
/// # #![allow(unused_assignments)]
/// let thing1: i32 = 100;
/// let thing2 = 200 + thing1;
///
/// let mut changing_thing = true;
/// changing_thing = false;
///
/// let (part1, part2) = ("first", "second");
///
/// struct Example {
///     a: bool,
///     b: u64,
/// }
///
/// let Example { a, b: _ } = Example {
///     a: true,
///     b: 10004,
/// };
/// assert!(a);
/// ```
///
/// 模式最常見的是單一變數，這意味著不進行模式配對，給定的表達式被綁定到變數。除此之外，在 `let` 綁定中使用的模式可以根據需要變得複雜，只要模式是窮盡的。關於模式配對的更多資訊，請參閱 [Rust book][book1]。模式的型別可以在之後選擇性地給出，如果留空，則在可能的情況下由編譯器自動推斷。
///
/// Rust 中的變數預設是不可變的，需要 `mut` 關鍵字才能使其可變。
///
/// 可以用相同名稱定義多個變數，這稱為遮蔽（shadowing）。這對原始變數沒有任何影響，除了在遮蔽點之後無法直接存取它。它繼續留在作用域中，只有當它超出作用域時才會被丟棄。被遮蔽的變數不需要與遮蔽它們的變數具有相同的型別。
///
/// ```rust
/// let shadowing_example = true;
/// let shadowing_example = 123.4;
/// let shadowing_example = shadowing_example as u32;
/// let mut shadowing_example = format!("cool! {shadowing_example}");
/// shadowing_example += " something else!"; // not shadowing
/// ```
///
/// `let` 關鍵字的其他使用場合包括與 [`if`] 結合，以 `if let` 表達式的形式。當被配對的模式不是窮盡的時，它們很有用，例如列舉。`while let` 也存在，它以模式配對的值執行迴圈，直到該模式無法配對為止。
///
/// 關於 `let` 關鍵字的更多資訊，請參閱 [Rust book][book2] 或 [Reference]
///
/// [book1]: ../book/ch06-02-match.html
/// [`if`]: keyword.if.html
/// [book2]: ../book/ch18-01-all-the-places-for-patterns.html#let-statements
/// [Reference]: ../reference/statements.html#let-statements
mod let_keyword {}

#[doc(keyword = "loop")]
//
/// 無限迴圈。
///
/// `loop` 用於定義 Rust 支援的最簡單的迴圈類型。它會執行其中的程式碼，直到程式碼使用 `break` 或程式退出為止。
///
/// ```rust
/// loop {
///     println!("hello world forever!");
///     # break;
/// }
///
/// let mut i = 1;
/// loop {
///     println!("i is {i}");
///     if i > 100 {
///         break;
///     }
///     i *= 2;
/// }
/// assert_eq!(i, 128);
/// ```
///
/// 與 Rust 中其他類型的迴圈（`while`、`while let` 和 `for`）不同，迴圈可以作為透過 `break` 回傳值的表達式使用。
///
/// ```rust
/// let mut i = 1;
/// let something = loop {
///     i *= 2;
///     if i > 100 {
///         break i;
///     }
/// };
/// assert_eq!(something, 128);
/// ```
///
/// 迴圈中的每個 `break` 必須具有相同的型別。當沒有明確給出值時，`break;` 回傳 `()`。
///
/// 關於 `loop` 和迴圈的更多資訊，請參閱 [Reference]。
///
/// 另請參閱 [`for`]、[`while`]。
///
/// [`for`]: keyword.for.html
/// [`while`]: keyword.while.html
/// [Reference]: ../reference/expressions/loop-expr.html
mod loop_keyword {}

#[doc(keyword = "match")]
//
/// 基於模式配對的控制流程。
///
/// `match` 可用於條件性地執行程式碼。每個模式必須被窮盡地處理，要麼明確地列出，要麼在 `match` 中使用像 `_` 這樣的萬用字元。由於 `match` 是一個表達式，值也可以被回傳。
///
/// ```rust
/// let opt = Option::None::<usize>;
/// let x = match opt {
///     Some(int) => int,
///     None => 10,
/// };
/// assert_eq!(x, 10);
///
/// let a_number = Option::Some(10);
/// match a_number {
///     Some(x) if x <= 5 => println!("0 to 5 num = {x}"),
///     Some(x @ 6..=10) => println!("6 to 10 num = {x}"),
///     None => panic!(),
///     // all other numbers
///     _ => panic!(),
/// }
/// ```
///
/// `match` 可用於存取列舉的內部成員並直接使用它們。
///
/// ```rust
/// enum Outer {
///     Double(Option<u8>, Option<String>),
///     Single(Option<u8>),
///     Empty
/// }
///
/// let get_inner = Outer::Double(None, Some(String::new()));
/// match get_inner {
///     Outer::Double(None, Some(st)) => println!("{st}"),
///     Outer::Single(opt) => println!("{opt:?}"),
///     _ => panic!(),
/// }
/// ```
///
/// 關於 `match` 和配對的更多資訊，請參閱 [Reference]。
///
/// [Reference]: ../reference/expressions/match-expr.html
mod match_keyword {}

#[doc(keyword = "mod")]
//
/// 將程式碼組織成[模組][modules]。
///
/// 使用 `mod` 建立新的[模組][modules]來封裝程式碼，包括其他模組：
///
/// ```
/// mod foo {
///     mod bar {
///         type MyType = (u8, u8);
///         fn baz() {}
///     }
/// }
/// ```
///
/// 與 [`struct`] 和 [`enum`] 一樣，模組及其內容預設是私有的，模組外部的程式碼無法存取。
///
/// 要了解更多關於允許存取的資訊，請參閱 [`pub`] 關鍵字的文件。
///
/// [`enum`]: keyword.enum.html
/// [`pub`]: keyword.pub.html
/// [`struct`]: keyword.struct.html
/// [modules]: ../reference/items/modules.html
mod mod_keyword {}

#[doc(keyword = "move")]
//
/// 以值捕獲[閉包][closure]的環境。
///
/// `move` 將任何以參照或可變參照捕獲的變數轉換為以值捕獲的變數。
///
/// ```rust
/// let data = vec![1, 2, 3];
/// let closure = move || println!("captured {data:?} by value");
///
/// // data is no longer available, it is owned by the closure
/// ```
///
/// 注意：`move` 閉包仍然可以實作 [`Fn`] 或 [`FnMut`]，即使它們透過 `move` 捕獲變數。這是因為閉包型別所實作的 trait 是由閉包對捕獲值*做了什麼*決定的，而不是由*如何*捕獲它們決定的：
///
/// ```rust
/// fn create_fn() -> impl Fn() {
///     let text = "Fn".to_owned();
///     move || println!("This is a: {text}")
/// }
///
/// let fn_plain = create_fn();
/// fn_plain();
/// ```
///
/// `move` 在涉及[執行緒][threads]時經常使用。
///
/// ```rust
/// let data = vec![1, 2, 3];
///
/// std::thread::spawn(move || {
///     println!("captured {data:?} by value")
/// }).join().unwrap();
///
/// // data was moved to the spawned thread, so we cannot use it here
/// ```
///
/// `move` 也可以在 async 區塊前使用。
///
/// ```rust
/// let capture = "hello".to_owned();
/// let block = async move {
///     println!("rust says {capture} from async block");
/// };
/// ```
///
/// 關於 `move` 關鍵字的更多資訊，請參閱 Rust book 的[閉包][closure]章節或[執行緒][threads]章節。
///
/// [closure]: ../book/ch13-01-closures.html
/// [threads]: ../book/ch16-01-threads.html#using-move-closures-with-threads
mod move_keyword {}

#[doc(keyword = "mut")]
//
/// 可變的變數、參照或指標。
///
/// `mut` 可以在幾種情況下使用。第一種是可變變數，可以在任何可以將值綁定到變數名的地方使用。一些範例：
///
/// ```rust
/// // A mutable variable in the parameter list of a function.
/// fn foo(mut x: u8, y: u8) -> u8 {
///     x += y;
///     x
/// }
///
/// // Modifying a mutable variable.
/// # #[allow(unused_assignments)]
/// let mut a = 5;
/// a = 6;
///
/// assert_eq!(foo(3, 4), 7);
/// assert_eq!(a, 6);
/// ```
///
/// 第二種是可變參照。它們可以從 `mut` 變數建立，且必須是唯一的：沒有其他變數可以持有可變參照，也不能持有共享參照。
///
/// ```rust
/// // Taking a mutable reference.
/// fn push_two(v: &mut Vec<u8>) {
///     v.push(2);
/// }
///
/// // A mutable reference cannot be taken to a non-mutable variable.
/// let mut v = vec![0, 1];
/// // Passing a mutable reference.
/// push_two(&mut v);
///
/// assert_eq!(v, vec![0, 1, 2]);
/// ```
///
/// ```rust,compile_fail,E0502
/// let mut v = vec![0, 1];
/// let mut_ref_v = &mut v;
/// # #[allow(unused)]
/// let ref_v = &v;
/// mut_ref_v.push(2);
/// ```
///
/// 可變原始指標的工作方式與可變參照非常相似，但增加了可能不指向有效物件的可能性。語法是 `*mut Type`。
///
/// 關於可變參照和指標的更多資訊，可以在 [Reference] 中找到。
///
/// [Reference]: ../reference/types/pointer.html#mutable-references-mut
mod mut_keyword {}

#[doc(keyword = "pub")]
//
/// 讓項目對外可見。
///
/// `pub` 關鍵字讓任何模組、函式或資料結構可以從外部模組的內部存取。`pub` 關鍵字也可以在 `use` 宣告中使用，以從命名空間重新匯出識別符號。
///
/// 關於 `pub` 關鍵字的更多資訊，請參閱 [reference] 的可見性章節，以及一些範例，請參閱 [Rust by Example]。
///
/// [reference]:../reference/visibility-and-privacy.html?highlight=pub#visibility-and-privacy
/// [Rust by Example]:../rust-by-example/mod/visibility.html
mod pub_keyword {}

#[doc(keyword = "ref")]
//
/// 在模式配對期間以參照方式綁定。
///
/// `ref` 標注模式綁定，使其借用而非移動。就配對而言，它**不是**模式的一部分：它不影響值是否被配對，只影響*如何*被配對。
///
/// 預設情況下，[`match`] 陳述句會盡可能地消耗值，當你實際上不需要值被移動和擁有時，這有時會是個問題：
///
/// ```compile_fail,E0382
/// let maybe_name = Some(String::from("Alice"));
/// // The variable 'maybe_name' is consumed here ...
/// match maybe_name {
///     Some(n) => println!("Hello, {n}"),
///     _ => println!("Hello, world"),
/// }
/// // ... and is now unavailable.
/// println!("Hello again, {}", maybe_name.unwrap_or("world".into()));
/// ```
///
/// 使用 `ref` 關鍵字，值只會被借用而非移動，使其在 [`match`] 陳述句之後仍可使用：
///
/// ```
/// let maybe_name = Some(String::from("Alice"));
/// // Using `ref`, the value is borrowed, not moved ...
/// match maybe_name {
///     Some(ref n) => println!("Hello, {n}"),
///     _ => println!("Hello, world"),
/// }
/// // ... so it's available here!
/// println!("Hello again, {}", maybe_name.unwrap_or("world".into()));
/// ```
///
/// # `&` vs `ref`
///
/// - `&` 表示你的模式期望一個物件的參照。因此 `&` 是該模式的一部分：`&Foo` 配對與 `Foo` 不同的物件。
///
/// - `ref` 表示你想要一個未打包值的參照。它不用於配對：`Foo(ref foo)` 配對與 `Foo(foo)` 相同的物件。
///
/// 如需更多資訊，請參閱 [Reference]。
///
/// [`match`]: keyword.match.html
/// [Reference]: ../reference/patterns.html#identifier-patterns
mod ref_keyword {}

#[doc(keyword = "return")]
//
/// 從函式回傳一個值。
///
/// `return` 標記函式中執行路徑的結束：
///
/// ```
/// fn foo() -> i32 {
///     return 3;
/// }
/// assert_eq!(foo(), 3);
/// ```
///
/// 當回傳的值是函式中的最後一個表達式時，不需要 `return`。在這種情況下，省略 `;`：
///
/// ```
/// fn foo() -> i32 {
///     3
/// }
/// assert_eq!(foo(), 3);
/// ```
///
/// `return` 立即從函式回傳（「提前回傳」）：
///
/// ```no_run
/// use std::fs::File;
/// use std::io::{Error, ErrorKind, Read, Result};
///
/// fn main() -> Result<()> {
///     let mut file = match File::open("foo.txt") {
///         Ok(f) => f,
///         Err(e) => return Err(e),
///     };
///
///     let mut contents = String::new();
///     let size = match file.read_to_string(&mut contents) {
///         Ok(s) => s,
///         Err(e) => return Err(e),
///     };
///
///     if contents.contains("impossible!") {
///         return Err(Error::new(ErrorKind::Other, "oh no!"));
///     }
///
///     if size > 9000 {
///         return Err(Error::new(ErrorKind::Other, "over 9000!"));
///     }
///
///     assert_eq!(contents, "Hello, world!");
///     Ok(())
/// }
/// ```
///
/// 在[閉包][closures]和 [`async`] 區塊中，`return` 從閉包或 `async` 區塊內回傳值，而不是從父函式回傳：
///
/// ```rust
/// fn foo() -> i32 {
///     let closure = || {
///         return 5;
///     };
///
///     let future = async {
///         return 10;
///     };
///
///     return 15;
/// }
///
/// assert_eq!(foo(), 15);
/// ```
///
/// [closures]: ../book/ch13-01-closures.html
/// [`async`]: ../std/keyword.async.html
mod return_keyword {}

#[doc(keyword = "become")]
//
/// 執行函式的尾呼叫。
///
/// <div class="warning">
///
/// `feature(explicit_tail_calls)` 目前尚未完整，可能無法正常運作。
/// </div>
///
/// 當尾呼叫一個函式時，被呼叫者的堆疊框架不會被加入堆疊，而是直接取代呼叫者的堆疊框架。這意味著，只要呼叫圖中的迴圈只使用尾呼叫，堆疊增長就會是有界的。
///
/// 這對於撰寫函數式風格的程式碼很有用（因為它防止遞迴耗盡資源），或用於程式碼最佳化（因為尾呼叫*可能*比普通呼叫更廉價，尾呼叫可以以類似計算跳轉的方式使用）。
///
/// 使用 `become` 實作函數式風格 `fold` 的範例：
/// ```
/// #![feature(explicit_tail_calls)]
/// #![expect(incomplete_features)]
///
/// fn fold<T: Copy, S>(slice: &[T], init: S, f: impl Fn(S, T) -> S) -> S {
///     match slice {
///         // without `become`, on big inputs this could easily overflow the
///         // stack. using a tail call guarantees that the stack will not grow unboundedly
///         [first, rest @ ..] => become fold(rest, f(init, *first), f),
///         [] => init,
///     }
/// }
/// ```
///
/// 編譯器已經可以執行「尾呼叫最佳化」（TCO）-- 它們可以用尾呼叫替換普通呼叫，雖然不保證一定會這樣做。然而，為了執行 TCO，呼叫需要是函式中最後發生的事情，並從中回傳。這個要求經常被局部變數的解構程式碼打破，解構程式碼在計算回傳表達式後執行：
///
/// ```
/// fn example() {
///     let string = "meow".to_owned();
///     println!("{string}");
///     return help(); // this is *not* the last thing that happens in `example`...
/// }
///
/// // ... because it is desugared to this:
/// fn example_desugared() {
///     let string = "meow".to_owned();
///     println!("{string}");
///     let tmp = help();
///     drop(string);
///     return tmp;
/// }
///
/// fn help() {}
/// ```
///
/// 因此，`become` 也改變了解構順序，使得局部變數在求值呼叫*之前*被解構。
///
/// 為了保證編譯器可以執行尾呼叫，`become` 目前有以下要求：
/// 1. 被呼叫者和呼叫者必須具有相同的 ABI、參數和回傳型別
/// 2. 被呼叫者和呼叫者不能有可變參數
/// 3. 呼叫者不能標記 `#[track_caller]`
///    - 允許被呼叫者標記 `#[track_caller]`，因為否則添加 `#[track_caller]` 會是破壞性變更。如果被呼叫者標記了 `#[track_caller]`，則不保證尾呼叫。
/// 4. 被呼叫者和呼叫者不能是閉包
///    （除非它被強制轉換為函式指標）
///
/// 可以對函式指標進行尾呼叫：
/// ```
/// #![feature(explicit_tail_calls)]
/// #![expect(incomplete_features)]
///
/// #[derive(Copy, Clone)]
/// enum Inst { Inc, Dec }
///
/// fn dispatch(stream: &[Inst], state: u32) -> u32 {
///     const TABLE: &[fn(&[Inst], u32) -> u32] = &[increment, decrement];
///     match stream {
///         [inst, rest @ ..] => become TABLE[*inst as usize](rest, state),
///         [] => state,
///     }
/// }
///
/// fn increment(stream: &[Inst], state: u32) -> u32 {
///     become dispatch(stream, state + 1)
/// }
///
/// fn decrement(stream: &[Inst], state: u32) -> u32 {
///     become dispatch(stream, state - 1)
/// }
///
/// let program = &[Inst::Inc, Inst::Inc, Inst::Dec, Inst::Inc];
/// assert_eq!(dispatch(program, 0), 2);
/// ```
mod become_keyword {}

#[doc(keyword = "self")]
//
/// 方法的接收者，或目前的模組。
///
/// `self` 在兩種情況下使用：引用目前的模組和標記方法的接收者。
///
/// 在路徑中，`self` 可以用於引用目前的模組，無論是在 [`use`] 陳述句中還是在存取元素的路徑中：
///
/// ```
/// # #![allow(unused_imports)]
/// use std::io::{self, Read};
/// ```
///
/// 功能上等同於：
///
/// ```
/// # #![allow(unused_imports)]
/// use std::io;
/// use std::io::Read;
/// ```
///
/// 使用 `self` 存取目前模組中的元素：
///
/// ```
/// # #![allow(dead_code)]
/// # fn main() {}
/// fn foo() {}
/// fn bar() {
///     self::foo()
/// }
/// ```
///
/// `self` 作為方法的目前接收者，大多數時候允許省略參數型別。除了這個特殊性之外，`self` 的使用方式與任何其他參數非常相似：
///
/// ```
/// struct Foo(i32);
///
/// impl Foo {
///     // No `self`.
///     fn new() -> Self {
///         Self(0)
///     }
///
///     // Consuming `self`.
///     fn consume(self) -> Self {
///         Self(self.0 + 1)
///     }
///
///     // Borrowing `self`.
///     fn borrow(&self) -> &i32 {
///         &self.0
///     }
///
///     // Borrowing `self` mutably.
///     fn borrow_mut(&mut self) -> &mut i32 {
///         &mut self.0
///     }
/// }
///
/// // This method must be called with a `Type::` prefix.
/// let foo = Foo::new();
/// assert_eq!(foo.0, 0);
///
/// // Those two calls produces the same result.
/// let foo = Foo::consume(foo);
/// assert_eq!(foo.0, 1);
/// let foo = foo.consume();
/// assert_eq!(foo.0, 2);
///
/// // Borrowing is handled automatically with the second syntax.
/// let borrow_1 = Foo::borrow(&foo);
/// let borrow_2 = foo.borrow();
/// assert_eq!(borrow_1, borrow_2);
///
/// // Borrowing mutably is handled automatically too with the second syntax.
/// let mut foo = Foo::new();
/// *Foo::borrow_mut(&mut foo) += 1;
/// assert_eq!(foo.0, 1);
/// *foo.borrow_mut() += 1;
/// assert_eq!(foo.0, 2);
/// ```
///
/// 請注意，呼叫 `foo.method()` 時的這種自動轉換不限於上述範例。如需更多資訊，請參閱 [Reference]。
///
/// [`use`]: keyword.use.html
/// [Reference]: ../reference/items/associated-items.html#methods
mod self_keyword {}

// FIXME: Once rustdoc can handle URL conflicts on case insensitive file systems, we can replace
// these two lines with `#[doc(keyword = "Self")]` and update `is_doc_keyword` in
// `CheckAttrVisitor`.
#[doc(alias = "Self")]
#[doc(keyword = "SelfTy")]
//
/// [`trait`] 或 [`impl`] 區塊中的實作型別，或型別定義中的目前型別。
///
/// 在型別定義中：
///
/// ```
/// # #![allow(dead_code)]
/// struct Node {
///     elem: i32,
///     // `Self` is a `Node` here.
///     next: Option<Box<Self>>,
/// }
/// ```
///
/// 在 [`impl`] 區塊中：
///
/// ```
/// struct Foo(i32);
///
/// impl Foo {
///     fn new() -> Self {
///         Self(0)
///     }
/// }
///
/// assert_eq!(Foo::new().0, Foo(0).0);
/// ```
///
/// 泛型參數在 `Self` 中是隱式的：
///
/// ```
/// # #![allow(dead_code)]
/// struct Wrap<T> {
///     elem: T,
/// }
///
/// impl<T> Wrap<T> {
///     fn new(elem: T) -> Self {
///         Self { elem }
///     }
/// }
/// ```
///
/// 在 [`trait`] 定義和相關的 [`impl`] 區塊中：
///
/// ```
/// trait Example {
///     fn example() -> Self;
/// }
///
/// struct Foo(i32);
///
/// impl Example for Foo {
///     fn example() -> Self {
///         Self(42)
///     }
/// }
///
/// assert_eq!(Foo::example().0, Foo(42).0);
/// ```
///
/// [`impl`]: keyword.impl.html
/// [`trait`]: keyword.trait.html
mod self_upper_keyword {}

#[doc(keyword = "static")]
//
/// 靜態項目是在程式整個執行期間有效的值（`'static` 生命週期）。
///
/// 表面上，`static` 項目看起來與 [`const`] 非常相似：兩者都包含一個值，都需要型別標注，都只能用常數函式和值初始化。然而，`static` 的顯著不同之處在於它們代表記憶體中的一個位置。這意味著你可以持有對 `static` 項目的參照，甚至可能修改它們，使它們本質上成為全域變數。
///
/// 靜態項目在程式結束時不會呼叫 [`drop`]。
///
/// `static` 項目有兩種類型：與 [`mut`] 關鍵字一起宣告的和沒有的。
///
/// 靜態項目不能被移動：
///
/// ```rust,compile_fail,E0507
/// static VEC: Vec<u32> = vec![];
///
/// fn move_vec(v: Vec<u32>) -> Vec<u32> {
///     v
/// }
///
/// // This line causes an error
/// move_vec(VEC);
/// ```
///
/// # 簡單的 `static`
///
/// 存取非 [`mut`] 的 `static` 項目被認為是安全的，但有一些限制。最值得注意的是，`static` 值的型別需要實作 [`Sync`] trait，這排除了像 [`RefCell`] 這樣的內部可變性容器。如需更多資訊，請參閱 [Reference]。
///
/// ```rust
/// static FOO: [i32; 5] = [1, 2, 3, 4, 5];
///
/// let r1 = &FOO as *const _;
/// let r2 = &FOO as *const _;
/// // With a strictly read-only static, references will have the same address
/// assert_eq!(r1, r2);
/// // A static item can be used just like a variable in many cases
/// println!("{FOO:?}");
/// ```
///
/// # 可變的 `static`
///
/// 如果 `static` 項目以 [`mut`] 關鍵字宣告，則允許程式修改它。然而，存取可變 `static` 可能在多種情況下造成未定義行為，例如在多執行緒環境中的資料競爭。因此，所有對可變 `static` 的存取都需要一個 [`unsafe`] 區塊。
///
/// 在可能的情況下，使用帶有內部可變型別（如 [`Mutex`]、[`OnceLock`] 或[原子類型][atomic]）的非可變 `static` 通常更好。
///
/// 儘管它們不安全，可變 `static` 在許多情境中是必要的：它們可用於表示整個程式共享的全域狀態，或在 [`extern`] 區塊中綁定到 C 函式庫的變數。
///
/// 在 [`extern`] 區塊中：
///
/// ```rust,no_run
/// # #![allow(dead_code)]
/// unsafe extern "C" {
///     static mut ERROR_MESSAGE: *mut std::os::raw::c_char;
/// }
/// ```
///
/// 可變 `static` 就像簡單的 `static` 一樣，有一些適用的限制。如需更多資訊，請參閱 [Reference]。
///
/// [`const`]: keyword.const.html
/// [`extern`]: keyword.extern.html
/// [`mut`]: keyword.mut.html
/// [`unsafe`]: keyword.unsafe.html
/// [`Mutex`]: sync::Mutex
/// [`OnceLock`]: sync::OnceLock
/// [`RefCell`]: cell::RefCell
/// [atomic]: sync::atomic
/// [Reference]: ../reference/items/static-items.html
mod static_keyword {}

#[doc(keyword = "struct")]
//
/// 一種由其他型別組成的型別。
///
/// Rust 中的結構體有三種形式：具名欄位的結構體、元組結構體和單元結構體。
///
/// ```rust
/// struct Regular {
///     field1: f32,
///     field2: String,
///     pub field3: bool
/// }
///
/// struct Tuple(u32, String);
///
/// struct Unit;
/// ```
///
/// 一般結構體是最常用的。其中定義的每個欄位都有名稱和型別，定義後可以使用 `example_struct.field` 語法存取。結構體的欄位共享其可變性，所以 `foo.bar = 2;` 只有在 `foo` 是可變的情況下才有效。對欄位加上 `pub` 使其對其他模組中的程式碼可見，同時允許直接存取和修改。
///
/// 元組結構體與一般結構體相似，但其欄位沒有名稱。它們像元組一樣使用，可以透過 `let TupleStruct(x, y) = foo;` 語法解構。存取個別變數時，使用與一般元組相同的語法，即從零開始的 `foo.0`、`foo.1` 等。
///
/// 單元結構體最常用作標記。它們的大小為零位元組，但與空列舉不同，它們可以被實例化，使它們與單元型別 `()` 同構。當你需要在某些東西上實作 trait，但不需要在其中儲存任何資料時，單元結構體很有用。
///
/// # 實例化
///
/// 結構體可以以不同方式實例化，所有這些方式都可以根據需要混合搭配。建立新結構體最常見的方式是透過建構方法如 `new()`，但當這不可用時（或你正在撰寫建構函式本身），會使用結構體字面值語法：
///
/// ```rust
/// # struct Foo { field1: f32, field2: String, etc: bool }
/// let example = Foo {
///     field1: 42.0,
///     field2: "blah".to_string(),
///     etc: true,
/// };
/// ```
///
/// 只有當所有欄位對你可見時，才能使用結構體字面值語法直接實例化結構體。
///
/// 有一些快捷方式可以讓撰寫建構函式更方便，最常見的是欄位初始化簡寫。當有一個變數和一個同名的欄位時，賦值可以從 `field: field` 簡化為僅 `field`。以下假設的建構函式範例示範了這一點：
///
/// ```rust
/// struct User {
///     name: String,
///     admin: bool,
/// }
///
/// impl User {
///     pub fn new(name: String) -> Self {
///         Self {
///             name,
///             admin: false,
///         }
///     }
/// }
/// ```
///
/// 另一個結構體實例化的快捷方式是結構體更新語法，當你需要建立一個與同型別的前一個結構體大部分值相同的新結構體時使用：
///
/// ```rust
/// # struct Foo { field1: String, field2: () }
/// # let thing = Foo { field1: "".to_string(), field2: () };
/// let updated_thing = Foo {
///     field1: "a new value".to_string(),
///     ..thing
/// };
/// ```
///
/// 元組結構體的實例化方式與元組本身相同，除了使用結構體名稱作為前綴：`Foo(123, false, 0.1)`。
///
/// 空結構體只用名稱實例化，不需要其他任何東西。`let thing = EmptyStruct;`
///
/// # 風格慣例
///
/// 結構體始終以 UpperCamelCase 書寫，少數例外。雖然結構體欄位清單末尾的逗號可以省略，但通常保留它以便以後方便添加和移除欄位。
///
/// 關於結構體的更多資訊，請參閱 [Rust Book][book] 或 [Reference][reference]。
///
/// [`PhantomData`]: marker::PhantomData
/// [book]: ../book/ch05-01-defining-structs.html
/// [reference]: ../reference/items/structs.html
mod struct_keyword {}

#[doc(keyword = "super")]
//
/// 目前[模組][module]的父模組。
///
/// ```rust
/// # #![allow(dead_code)]
/// # fn main() {}
/// mod a {
///     pub fn foo() {}
/// }
/// mod b {
///     pub fn foo() {
///         super::a::foo(); // call a's foo function
///     }
/// }
/// ```
///
/// 也可以多次使用 `super`：`super::super::foo`，沿祖先鏈向上。
///
/// 如需更多資訊，請參閱 [Reference]。
///
/// [module]: ../reference/items/modules.html
/// [Reference]: ../reference/paths.html#super
mod super_keyword {}

#[doc(keyword = "trait")]
//
/// 一組型別的共同介面。
///
/// `trait` 就像一個資料型別可以實作的介面。當一個型別實作了 trait，就可以使用泛型或 trait 物件將其抽象地視為該 trait。
///
/// Trait 可以由三種關聯項目組成：
///
/// - 函式和方法
/// - 型別
/// - 常數
///
/// Trait 也可以包含額外的型別參數。這些型別參數或 trait 本身可以被其他 trait 約束。
///
/// Trait 可以作為標記或攜帶其他未透過其項目表達的邏輯語義。當一個型別實作該 trait 時，它承諾遵守其契約。[`Send`] 和 [`Sync`] 是標準函式庫中兩個這樣的標記 trait。
///
/// 有關 trait 的更多資訊，請參閱 [Reference][Ref-Traits]。
///
/// # 範例
///
/// Trait 使用 `trait` 關鍵字宣告。型別可以使用 [`impl`] `Trait` [`for`] `Type` 實作它們：
///
/// ```rust
/// trait Zero {
///     const ZERO: Self;
///     fn is_zero(&self) -> bool;
/// }
///
/// impl Zero for i32 {
///     const ZERO: Self = 0;
///
///     fn is_zero(&self) -> bool {
///         *self == Self::ZERO
///     }
/// }
///
/// assert_eq!(i32::ZERO, 0);
/// assert!(i32::ZERO.is_zero());
/// assert!(!4.is_zero());
/// ```
///
/// 帶有關聯型別：
///
/// ```rust
/// trait Builder {
///     type Built;
///
///     fn build(&self) -> Self::Built;
/// }
/// ```
///
/// Trait 可以是泛型的，帶有或不帶有約束：
///
/// ```rust
/// trait MaybeFrom<T> {
///     fn maybe_from(value: T) -> Option<Self>
///     where
///         Self: Sized;
/// }
/// ```
///
/// Trait 可以建立在其他 trait 的要求之上。在下面的範例中，`Iterator` 是**超 trait**，`ThreeIterator` 是**子 trait**：
///
/// ```rust
/// trait ThreeIterator: Iterator {
///     fn next_three(&mut self) -> Option<[Self::Item; 3]>;
/// }
/// ```
///
/// Trait 可以用於函式中作為參數：
///
/// ```rust
/// # #![allow(dead_code)]
/// fn debug_iter<I: Iterator>(it: I) where I::Item: std::fmt::Debug {
///     for elem in it {
///         println!("{elem:#?}");
///     }
/// }
///
/// // u8_len_1, u8_len_2 and u8_len_3 are equivalent
///
/// fn u8_len_1(val: impl Into<Vec<u8>>) -> usize {
///     val.into().len()
/// }
///
/// fn u8_len_2<T: Into<Vec<u8>>>(val: T) -> usize {
///     val.into().len()
/// }
///
/// fn u8_len_3<T>(val: T) -> usize
/// where
///     T: Into<Vec<u8>>,
/// {
///     val.into().len()
/// }
/// ```
///
/// 或作為回傳型別：
///
/// ```rust
/// # #![allow(dead_code)]
/// fn from_zero_to(v: u8) -> impl Iterator<Item = u8> {
///     (0..v).into_iter()
/// }
/// ```
///
/// 在這個位置使用 [`impl`] 關鍵字允許函式撰寫者將具體型別隱藏為實作細節，這樣可以在不破壞使用者程式碼的情況下更改。
///
/// # Trait 物件
///
/// *trait 物件*是另一個型別的不透明值，該型別實作了一組 trait。Trait 物件實作了所有指定的 trait 以及它們的超 trait（如果有的話）。
///
/// 語法如下：`dyn BaseTrait + AutoTrait1 + ... AutoTraitN`。只能使用一個 `BaseTrait`，所以這將無法編譯：
///
/// ```rust,compile_fail,E0225
/// trait A {}
/// trait B {}
///
/// let _: Box<dyn A + B>;
/// ```
///
/// 這也不行，這是一個語法錯誤：
///
/// ```rust,compile_fail
/// trait A {}
/// trait B {}
///
/// let _: Box<dyn A + dyn B>;
/// ```
///
/// 另一方面，這是正確的：
///
/// ```rust
/// trait A {}
///
/// let _: Box<dyn A + Send + Sync>;
/// ```
///
/// [Reference][Ref-Trait-Objects] 有更多關於 trait 物件的資訊，包括其限制和版本之間的差異。
///
/// # 不安全 trait
///
/// 有些 trait 實作起來可能是不安全的。在 trait 宣告前使用 [`unsafe`] 關鍵字來標記這一點：
///
/// ```rust
/// unsafe trait UnsafeTrait {}
///
/// unsafe impl UnsafeTrait for i32 {}
/// ```
///
/// # 2015 和 2018 版本之間的差異
///
/// 在 2015 版本中，trait 不需要參數模式：
///
/// ```rust,edition2015
/// # #![allow(anonymous_parameters)]
/// trait Tr {
///     fn f(i32);
/// }
/// ```
///
/// 這種行為在 2018 版本中不再有效。
///
/// [`for`]: keyword.for.html
/// [`impl`]: keyword.impl.html
/// [`unsafe`]: keyword.unsafe.html
/// [Ref-Traits]: ../reference/items/traits.html
/// [Ref-Trait-Objects]: ../reference/types/trait-object.html
mod trait_keyword {}

#[doc(keyword = "true")]
//
/// 一個型別為 [`bool`] 的值，代表邏輯上的**真**。
///
/// 邏輯上，`true` 不等於 [`false`]。
///
/// ## 檢查**真**的控制結構
///
/// Rust 的幾個控制結構會檢查求值為**真**的 `bool` 條件。
///
///   * [`if`] 表達式中的條件必須是 `bool` 型別。每當該條件求值為**真**時，`if` 表達式取第一個區塊的值。但如果條件求值為 `false`，如果存在 `else` 區塊，表達式則取 `else` 區塊的值。
///
///   * [`while`] 是另一個期望 `bool` 型別條件的控制流程構造。只要條件求值為**真**，`while` 迴圈就會持續求值其相關的區塊。
///
///   * [`match`] 的分支可以有守衛子句。
///
/// [`if`]: keyword.if.html
/// [`while`]: keyword.while.html
/// [`match`]: ../reference/expressions/match-expr.html#match-guards
/// [`false`]: keyword.false.html
mod true_keyword {}

#[doc(keyword = "type")]
//
/// 為現有型別定義[別名][alias]。
///
/// 語法是 `type Name = ExistingType;`。
///
/// # 範例
///
/// `type` **不**建立新型別：
///
/// ```rust
/// type Meters = u32;
/// type Kilograms = u32;
///
/// let m: Meters = 3;
/// let k: Kilograms = 3;
///
/// assert_eq!(m, k);
/// ```
///
/// 型別可以是泛型的：
///
/// ```rust
/// # use std::sync::{Arc, Mutex};
/// type ArcMutex<T> = Arc<Mutex<T>>;
/// ```
///
/// 在 trait 中，`type` 用於宣告[關聯型別][associated type]：
///
/// ```rust
/// trait Iterator {
///     // associated type declaration
///     type Item;
///     fn next(&mut self) -> Option<Self::Item>;
/// }
///
/// struct Once<T>(Option<T>);
///
/// impl<T> Iterator for Once<T> {
///     // associated type definition
///     type Item = T;
///     fn next(&mut self) -> Option<Self::Item> {
///         self.0.take()
///     }
/// }
/// ```
///
/// [`trait`]: keyword.trait.html
/// [associated type]: ../reference/items/associated-items.html#associated-types
/// [alias]: ../reference/items/type-aliases.html
mod type_keyword {}

#[doc(keyword = "unsafe")]
//
/// 型別系統無法驗證其[記憶體安全][memory safety]的程式碼或介面。
///
/// `unsafe` 關鍵字有兩種用途：
/// - 宣告編譯器無法檢查的契約的存在（`unsafe fn` 和 `unsafe trait`），
/// - 以及宣告程式設計師已檢查這些契約已被遵守（`unsafe {}` 和 `unsafe impl`，但也包括 `unsafe fn` -- 見下文）。
///
/// # 不安全的能力
///
/// **無論如何，安全 Rust 不能導致未定義行為**。這稱為[健全性][soundness]：一個型別正確的程式實際上具有所期望的屬性。[Nomicon][nomicon-soundness] 對這個主題有更詳細的解釋。
///
/// 為了確保健全性，安全 Rust 受到足夠的限制，可以自動檢查。然而，有時需要撰寫出於編譯器太聰明而無法理解的原因而正確的程式碼。在這些情況下，你需要使用不安全 Rust。
///
/// 以下是不安全 Rust 相較於安全 Rust 額外具備的能力：
///
/// - 解參照[原始指標][raw pointers]
/// - 實作 `unsafe` [`trait`]
/// - 呼叫 `unsafe` 函式
/// - 修改 [`static`]（包括 [`extern`] 的）
/// - 存取 [`union`] 的欄位
///
/// 然而，這種額外的能力伴隨著額外的責任：現在由你來確保健全性。`unsafe` 關鍵字透過清楚地標記需要注意這一點的程式碼部分來提供幫助。
///
/// ## `unsafe` 的不同含義
///
/// 並非所有 `unsafe` 的使用都是等價的：有些是為了標記程式設計師必須檢查的契約的存在，其他的是說「我已經檢查了契約，可以繼續這樣做」。以下關於 [Rust Internals 的討論][discussion on Rust Internals]對此有更深入的解釋，但以下是要點摘要：
///
/// - `unsafe fn`：呼叫這個函式意味著遵守編譯器無法強制執行的契約。
/// - `unsafe trait`：實作 [`trait`] 意味著遵守編譯器無法強制執行的契約。
/// - `unsafe {}`：程式設計師已檢查呼叫區塊內操作所需的契約，並保證予以遵守。
/// - `unsafe impl`：程式設計師已檢查實作 trait 所需的契約，並保證予以遵守。
///
/// 如需更多資訊，請參閱 [Rustonomicon] 和 [Reference]。
///
/// # 範例
///
/// ## 將元素標記為 `unsafe`
///
/// `unsafe` 可以用於函式。請注意，在 [`extern`] 區塊中宣告的函式和靜態項目隱式標記為 `unsafe`（但不包括宣告為 `extern "something" fn ...` 的函式）。可變靜態項目無論在哪裡宣告都是不安全的。方法也可以宣告為 `unsafe`：
///
/// ```rust
/// # #![allow(dead_code)]
/// static mut FOO: &str = "hello";
///
/// unsafe fn unsafe_fn() {}
///
/// unsafe extern "C" {
///     fn unsafe_extern_fn();
///     static BAR: *mut u32;
/// }
///
/// trait SafeTraitWithUnsafeMethod {
///     unsafe fn unsafe_method(&self);
/// }
///
/// struct S;
///
/// impl S {
///     unsafe fn unsafe_method_on_struct() {}
/// }
/// ```
///
/// Trait 也可以宣告為 `unsafe`：
///
/// ```rust
/// unsafe trait UnsafeTrait {}
/// ```
///
/// 由於 `unsafe fn` 和 `unsafe trait` 表示存在編譯器無法強制執行的安全契約，因此記錄它很重要。標準函式庫有許多這樣的例子，就像以下從 [`Vec::set_len`] 擷取的片段。`# 安全性` 章節解釋了安全呼叫該函式必須滿足的契約。
///
/// ```rust,ignore (stub-to-show-doc-example)
/// /// Forces the length of the vector to `new_len`.
/// ///
/// /// This is a low-level operation that maintains none of the normal
/// /// invariants of the type. Normally changing the length of a vector
/// /// is done using one of the safe operations instead, such as
/// /// `truncate`, `resize`, `extend`, or `clear`.
/// ///
/// /// # Safety
/// ///
/// /// - `new_len` must be less than or equal to `capacity()`.
/// /// - The elements at `old_len..new_len` must be initialized.
/// pub unsafe fn set_len(&mut self, new_len: usize)
/// ```
///
/// ## 使用 `unsafe {}` 區塊和 `impl`
///
/// 執行 `unsafe` 操作需要一個 `unsafe {}` 區塊：
///
/// ```rust
/// # #![allow(dead_code)]
/// #![deny(unsafe_op_in_unsafe_fn)]
///
/// /// Dereference the given pointer.
/// ///
/// /// # Safety
/// ///
/// /// `ptr` must be aligned and must not be dangling.
/// unsafe fn deref_unchecked(ptr: *const i32) -> i32 {
///     // SAFETY: the caller is required to ensure that `ptr` is aligned and dereferenceable.
///     unsafe { *ptr }
/// }
///
/// let a = 3;
/// let b = &a as *const _;
/// // SAFETY: `a` has not been dropped and references are always aligned,
/// // so `b` is a valid address.
/// unsafe { assert_eq!(*b, deref_unchecked(b)); };
/// ```
///
/// ## `unsafe` 和 trait
///
/// `unsafe` 和 trait 的互動可能出乎意料，所以讓我們用兩個例子來對比 `unsafe trait` 中的安全 `fn` 和安全 trait 中的 `unsafe fn` 這兩種組合：
///
/// ```rust
/// /// # Safety
/// ///
/// /// `make_even` must return an even number.
/// unsafe trait MakeEven {
///     fn make_even(&self) -> i32;
/// }
///
/// // SAFETY: Our `make_even` always returns something even.
/// unsafe impl MakeEven for i32 {
///     fn make_even(&self) -> i32 {
///         self << 1
///     }
/// }
///
/// fn use_make_even(x: impl MakeEven) {
///     if x.make_even() % 2 == 1 {
///         // SAFETY: this can never happen, because all `MakeEven` implementations
///         // ensure that `make_even` returns something even.
///         unsafe { std::hint::unreachable_unchecked() };
///     }
/// }
/// ```
///
/// 請注意，trait 的安全契約是如何由實作來遵守的，並且本身也被用於遵守 `use_make_even` 呼叫的不安全函式 `unreachable_unchecked` 的安全契約。`make_even` 本身是一個安全函式，因為其*呼叫者*不必擔心任何契約，只有 `MakeEven` 的*實作*需要遵守特定的契約。`use_make_even` 是安全的，因為它可以使用 `MakeEven` 實作所做的承諾來遵守它呼叫的 `unsafe fn unreachable_unchecked` 的安全契約。
///
/// 也可以在常規安全 `trait` 中擁有 `unsafe fn`：
///
/// ```rust
/// # #![feature(never_type)]
/// #![deny(unsafe_op_in_unsafe_fn)]
///
/// trait Indexable {
///     const LEN: usize;
///
///     /// # Safety
///     ///
///     /// The caller must ensure that `idx < LEN`.
///     unsafe fn idx_unchecked(&self, idx: usize) -> i32;
/// }
///
/// // The implementation for `i32` doesn't need to do any contract reasoning.
/// impl Indexable for i32 {
///     const LEN: usize = 1;
///
///     /// See `Indexable` for the safety contract.
///     unsafe fn idx_unchecked(&self, idx: usize) -> i32 {
///         debug_assert_eq!(idx, 0);
///         *self
///     }
/// }
///
/// // The implementation for arrays exploits the function contract to
/// // make use of `get_unchecked` on slices and avoid a run-time check.
/// impl Indexable for [i32; 42] {
///     const LEN: usize = 42;
///
///     /// See `Indexable` for the safety contract.
///     unsafe fn idx_unchecked(&self, idx: usize) -> i32 {
///         // SAFETY: As per this trait's documentation, the caller ensures
///         // that `idx < 42`.
///         unsafe { *self.get_unchecked(idx) }
///     }
/// }
///
/// // The implementation for the never type declares a length of 0,
/// // which means `idx_unchecked` can never be called.
/// impl Indexable for ! {
///     const LEN: usize = 0;
///
///     /// See `Indexable` for the safety contract.
///     unsafe fn idx_unchecked(&self, idx: usize) -> i32 {
///         // SAFETY: As per this trait's documentation, the caller ensures
///         // that `idx < 0`, which is impossible, so this is dead code.
///         unsafe { std::hint::unreachable_unchecked() }
///     }
/// }
///
/// fn use_indexable<I: Indexable>(x: I, idx: usize) -> i32 {
///     if idx < I::LEN {
///         // SAFETY: We have checked that `idx < I::LEN`.
///         unsafe { x.idx_unchecked(idx) }
///     } else {
///         panic!("index out-of-bounds")
///     }
/// }
/// ```
///
/// 這次，`use_indexable` 是安全的，因為它使用執行期檢查來履行 `idx_unchecked` 的安全契約。實作 `Indexable` 是安全的，因為在撰寫 `idx_unchecked` 時，我們不需要擔心：我們的*呼叫者*需要履行一個證明義務（就像 `use_indexable` 所做的那樣），但 `get_unchecked` 的*實作*沒有需要應對的證明義務。當然，實作可以選擇呼叫其他不安全操作，這時它需要一個 `unsafe` *區塊*來表明它履行了其被呼叫者的證明義務。為此，它可以使用所有呼叫者必須遵守的契約——即 `idx < LEN` 這個事實。
///
/// 請注意，與普通的 `unsafe fn` 不同，trait 實作中的 `unsafe fn` 不能只選擇任意的安全契約！它*必須*使用 trait 定義的安全契約（或具有較弱前提條件的契約）。
///
/// 從形式上說，trait 中的 `unsafe fn` 是一個具有超越參數型別所編碼的*前提條件*的函式（如 `idx < LEN`），而 `unsafe trait` 可以宣告其某些函式具有超越回傳型別所編碼的*後置條件*（如回傳偶數整數）。如果 trait 需要一個既有額外前提條件又有額外後置條件的函式，那麼它需要在 `unsafe trait` 中使用 `unsafe fn`。
///
/// [`extern`]: keyword.extern.html
/// [`trait`]: keyword.trait.html
/// [`static`]: keyword.static.html
/// [`union`]: keyword.union.html
/// [`impl`]: keyword.impl.html
/// [raw pointers]: ../reference/types/pointer.html
/// [memory safety]: ../book/ch19-01-unsafe-rust.html
/// [Rustonomicon]: ../nomicon/index.html
/// [nomicon-soundness]: ../nomicon/safe-unsafe-meaning.html
/// [soundness]: https://rust-lang.github.io/unsafe-code-guidelines/glossary.html#soundness-of-code--of-a-library
/// [Reference]: ../reference/unsafety.html
/// [discussion on Rust Internals]: https://internals.rust-lang.org/t/what-does-unsafe-mean/6696
mod unsafe_keyword {}

#[doc(keyword = "use")]
//
/// 從其他 crate 或模組匯入或重新命名項目，在符合人體工程學的複製語義下使用值，或使用 `use<..>` 指定精確捕獲。
///
/// ## 匯入項目
///
/// `use` 關鍵字用於縮短引用模組項目所需的路徑。該關鍵字可以出現在模組、區塊甚至函式中，通常在頂部。
///
/// 關鍵字最基本的用法是 `use path::to::item;`，但支援許多便捷的快捷方式：
///
///   * 使用類似 glob 的大括號語法 `use a::b::{c, d, e::f, g::h::i};` 同時綁定具有公共前綴的路徑清單
///   * 使用 [`self`] 關鍵字同時綁定具有公共前綴的路徑清單及其公共父模組，例如 `use a::b::{self, c, d::e};`
///   * 使用語法 `use p::q::r as x;` 將目標名稱重新綁定為新的本地名稱。這也可以與前兩個功能結合使用：`use a::b::{self as ab, c as abc}`。
///   * 使用星號萬用字元語法 `use a::b::*;` 綁定所有與給定前綴匹配的路徑。
///   * 多次巢狀上述功能的群組，例如 `use a::b::{self as ab, c, d::{*, e::f}};`
///   * 使用可見性修飾符重新匯出，例如 `pub use a::b;`
///   * 使用 `_` 匯入以只匯入 trait 的方法而不將其綁定到名稱（例如為了避免衝突）：`use ::std::io::Read as _;`。
///
/// 支援使用路徑限定符如 [`crate`]、[`super`] 或 [`self`]：`use crate::a::b;`。
///
/// 請注意，當萬用字元 `*` 用於型別時，它不會匯入其方法（但對於 `enum`，它會匯入變體，如下例所示）。
///
/// ```compile_fail,edition2018
/// enum ExampleEnum {
///     VariantA,
///     VariantB,
/// }
///
/// impl ExampleEnum {
///     fn new() -> Self {
///         Self::VariantA
///     }
/// }
///
/// use ExampleEnum::*;
///
/// // Compiles.
/// let _ = VariantA;
///
/// // Does not compile!
/// let n = new();
/// ```
///
/// 關於 `use` 和路徑的更多資訊，請參閱 [Reference][ref-use-decls]。
///
/// 2015 和 2018 版本之間關於路徑和 `use` 關鍵字的差異，也可以在 [Reference][ref-use-decls] 中找到。
///
/// ## 精確捕獲
///
/// `use<..>` 語法用於某些 `impl Trait` 約束中，以控制哪些泛型參數被捕獲。這對於回傳位置的 `impl Trait`（RPIT）型別很重要，因為它透過控制哪些泛型參數可以在隱藏型別中使用來影響借用檢查。
///
/// 例如，以下函式在 Rust 2021 和更早版本中示範了一個沒有精確捕獲的錯誤：
///
/// ```rust,compile_fail,edition2021
/// fn f(x: &()) -> impl Sized { x }
/// ```
///
/// 透過使用 `use<'_>` 進行精確捕獲，可以解決這個問題：
///
/// ```rust
/// fn f(x: &()) -> impl Sized + use<'_> { x }
/// ```
///
/// 這個語法指定省略的生命週期被捕獲，因此可以在隱藏型別中使用。
///
/// 在 Rust 2024 中，不透明型別自動捕獲作用域中的所有生命週期參數。`use<..>` 語法是選擇退出該預設的重要方式。
///
/// 關於精確捕獲的更多細節，請參閱 [Reference][ref-impl-trait]。
///
/// ## 符合人體工程學的複製
///
/// 使用一個值，如果該值實作了 `Copy` 則複製其內容，如果實作了 `UseCloned` 則複製內容，否則移動它。
///
/// [`crate`]: keyword.crate.html
/// [`self`]: keyword.self.html
/// [`super`]: keyword.super.html
/// [ref-use-decls]: ../reference/items/use-declarations.html
/// [ref-impl-trait]: ../reference/types/impl-trait.html
mod use_keyword {}

#[doc(keyword = "where")]
//
/// 添加使用某個項目時必須遵守的約束。
///
/// `where` 允許指定對生命週期和泛型參數的約束。引入 `where` 的 [RFC] 包含關於該關鍵字的詳細資訊。
///
/// # 範例
///
/// `where` 可用於 trait 的約束：
///
/// ```rust
/// fn new<T: Default>() -> T {
///     T::default()
/// }
///
/// fn new_where<T>() -> T
/// where
///     T: Default,
/// {
///     T::default()
/// }
///
/// assert_eq!(0.0, new());
/// assert_eq!(0.0, new_where());
///
/// assert_eq!(0, new());
/// assert_eq!(0, new_where());
/// ```
///
/// `where` 也可以用於生命週期。
///
/// 這可以編譯，因為 `longer` 的存活時間比 `shorter` 長，因此約束得到遵守：
///
/// ```rust
/// fn select<'short, 'long>(s1: &'short str, s2: &'long str, second: bool) -> &'short str
/// where
///     'long: 'short,
/// {
///     if second { s2 } else { s1 }
/// }
///
/// let outer = String::from("Long living ref");
/// let longer = &outer;
/// {
///     let inner = String::from("Short living ref");
///     let shorter = &inner;
///
///     assert_eq!(select(shorter, longer, false), shorter);
///     assert_eq!(select(shorter, longer, true), longer);
/// }
/// ```
///
/// 另一方面，這將無法編譯，因為缺少 `where 'b: 'a` 子句：`'b` 生命週期不知道至少與 `'a` 一樣長，這意味著此函式無法確保它總是回傳有效的參照：
///
/// ```rust,compile_fail
/// fn select<'a, 'b>(s1: &'a str, s2: &'b str, second: bool) -> &'a str
/// {
///     if second { s2 } else { s1 }
/// }
/// ```
///
/// `where` 也可以用於表達無法用 `<T: Trait>` 語法撰寫的更複雜約束：
///
/// ```rust
/// fn first_or_default<I>(mut i: I) -> I::Item
/// where
///     I: Iterator,
///     I::Item: Default,
/// {
///     i.next().unwrap_or_else(I::Item::default)
/// }
///
/// assert_eq!(first_or_default([1, 2, 3].into_iter()), 1);
/// assert_eq!(first_or_default(Vec::<i32>::new().into_iter()), 0);
/// ```
///
/// `where` 在任何泛型和生命週期參數可用的地方都可以使用，如標準函式庫中的 [`Cow`](crate::borrow::Cow) 型別所示：
///
/// ```rust
/// # #![allow(dead_code)]
/// pub enum Cow<'a, B>
/// where
///     B: ToOwned + ?Sized,
/// {
///     Borrowed(&'a B),
///     Owned(<B as ToOwned>::Owned),
/// }
/// ```
///
/// [RFC]: https://github.com/rust-lang/rfcs/blob/master/text/0135-where.md
mod where_keyword {}

#[doc(keyword = "while")]
//
/// 在條件成立時持續迴圈。
///
/// `while` 表達式用於謂詞迴圈。`while` 表達式在執行迴圈主體之前執行條件表達式，如果條件表達式求值為 `true` 則執行迴圈主體，否則退出迴圈。
///
/// ```rust
/// let mut counter = 0;
///
/// while counter < 10 {
///     println!("{counter}");
///     counter += 1;
/// }
/// ```
///
/// 與 [`for`] 表達式一樣，我們可以使用 `break` 和 `continue`。與 [`loop`] 不同，`while` 表達式不能以值中斷，且總是求值為 `()`。
///
/// ```rust
/// let mut i = 1;
///
/// while i < 100 {
///     i *= 2;
///     if i == 64 {
///         break; // Exit when `i` is 64.
///     }
/// }
/// ```
///
/// 正如 `if` 表達式在 `if let` 中有其模式配對變體，`while` 表達式也有 `while let`。`while let` 表達式將模式與表達式進行配對，如果模式配對成功則執行迴圈主體，否則退出迴圈。我們可以在 `while let` 表達式中使用 `break` 和 `continue`，就像在 `while` 中一樣。
///
/// ```rust
/// let mut counter = Some(0);
///
/// while let Some(i) = counter {
///     if i == 10 {
///         counter = None;
///     } else {
///         println!("{i}");
///         counter = Some (i + 1);
///     }
/// }
/// ```
///
/// 關於 `while` 和迴圈的更多資訊，請參閱 [reference]。
///
/// 另請參閱 [`for`]、[`loop`]。
///
/// [`for`]: keyword.for.html
/// [`loop`]: keyword.loop.html
/// [reference]: ../reference/expressions/loop-expr.html#predicate-loops
mod while_keyword {}

// 2018 Edition keywords

#[doc(alias = "promise")]
#[doc(keyword = "async")]
//
/// 回傳一個 [`Future`] 而不是阻塞目前的執行緒。
///
/// 在 `fn`、`closure` 或 `block` 前面使用 `async`，將標記的程式碼轉換為 `Future`。因此，程式碼不會立即執行，只有在回傳的 future 被 [`.await`] 時才會求值。
///
/// 我們撰寫了一本[非同步書][async book]，詳細介紹了 `async`/`await` 以及與使用執行緒相比的取捨。
///
/// ## 控制流程
/// `async` 區塊中的 [`return`] 陳述句和 [`?`][try operator] 運算符不會導致從父函式回傳；而是導致區塊回傳的 `Future` 以該值回傳。
///
/// 例如，以下 Rust 函式將回傳 `5`，導致 `x` 取得 [`!` 型別][never type]：
/// ```rust
/// #[expect(unused_variables)]
/// fn example() -> i32 {
///     let x = {
///         return 5;
///     };
/// }
/// ```
/// 相比之下，以下非同步函式將 `Future<Output = i32>` 賦值給 `x`，並且只有在 `x` 被 `.await` 時才回傳 `5`：
/// ```rust
/// async fn example() -> i32 {
///     let x = async {
///         return 5;
///     };
///
///     x.await
/// }
/// ```
/// 使用 `?` 的程式碼行為類似——它導致 `async` 區塊回傳一個 [`Result`] 而不影響父函式。
///
/// 請注意，你不能從 `async` 區塊內使用 `break` 或 `continue` 來影響父函式中迴圈的控制流程。
///
/// `async` 區塊中的控制流程在[非同步書][async book blocks]中有進一步說明。
///
/// ## 版本
///
/// `async` 是從 2018 版本開始的關鍵字。
///
/// 它從 1.39 版本起在穩定版 Rust 中可用。
///
/// [`Future`]: future::Future
/// [`.await`]: ../std/keyword.await.html
/// [async book]: https://rust-lang.github.io/async-book/
/// [`return`]: ../std/keyword.return.html
/// [try operator]: ../reference/expressions/operator-expr.html#r-expr.try
/// [never type]: ../reference/types/never.html
/// [`Result`]: result::Result
/// [async book blocks]: https://rust-lang.github.io/async-book/part-guide/more-async-await.html#async-blocks
mod async_keyword {}

#[doc(keyword = "await")]
//
/// 暫停執行直到 [`Future`] 的結果準備就緒。
///
/// 對一個 future 使用 `.await` 會暫停目前函式的執行，直到執行器將 future 運行至完成。
///
/// 閱讀[非同步書][async book]以了解 [`async`]/`await` 和執行器如何運作的詳情。
///
/// ## 版本
///
/// `await` 是從 2018 版本開始的關鍵字。
///
/// 它從 1.39 版本起在穩定版 Rust 中可用。
///
/// [`Future`]: future::Future
/// [async book]: https://rust-lang.github.io/async-book/
/// [`async`]: ../std/keyword.async.html
mod await_keyword {}

#[doc(keyword = "dyn")]
//
/// `dyn` 是 [trait 物件][trait object]型別的前綴。
///
/// `dyn` 關鍵字用於強調對相關 `Trait` 上方法的呼叫是[動態分派的][dynamically dispatched]。要以這種方式使用 trait，它必須是 *dyn 相容的*[^1]。
///
/// 與泛型參數或 `impl Trait` 不同，編譯器不知道正在傳遞的具體型別。也就是說，型別已被[抹除][erased]。因此，一個 `dyn Trait` 參照包含_兩個_指標。一個指標指向資料（例如，一個結構體的實例）。另一個指標指向方法呼叫名稱到函式指標的映射（稱為虛擬方法表或 vtable）。
///
/// 在執行期，當需要在 `dyn Trait` 上呼叫方法時，會查詢 vtable 以獲取函式指標，然後呼叫該函式指標。
///
/// 關於 [trait 物件][ref-trait-obj]和 [dyn 相容性][ref-dyn-compat]的更多資訊，請參閱 Reference。
///
/// ## 取捨
///
/// 上述間接層是在 `dyn Trait` 上呼叫函式的額外執行期成本。透過動態分派呼叫的方法通常無法被編譯器內聯。
///
/// 然而，`dyn Trait` 可能比 `impl Trait` / 泛型參數產生更小的程式碼，因為每個具體型別的方法不會被重複。
///
/// [trait object]: ../book/ch17-02-trait-objects.html
/// [dynamically dispatched]: https://en.wikipedia.org/wiki/Dynamic_dispatch
/// [ref-trait-obj]: ../reference/types/trait-object.html
/// [ref-dyn-compat]: ../reference/items/traits.html#dyn-compatibility
/// [erased]: https://en.wikipedia.org/wiki/Type_erasure
/// [^1]: 前稱為 *object safe*。
mod dyn_keyword {}

#[doc(keyword = "union")]
//
/// [C 風格聯合在 Rust 中的等價物][union]。
///
/// `union` 在宣告方面看起來像 [`struct`]，但其所有欄位都存在於相同的記憶體中，互相疊加。例如，如果我們想要記憶體中的一些位元，有時解釋為 `u32`，有時解釋為 `f32`，我們可以寫：
///
/// ```rust
/// union IntOrFloat {
///     i: u32,
///     f: f32,
/// }
///
/// let mut u = IntOrFloat { f: 1.0 };
/// // Reading the fields of a union is always unsafe
/// assert_eq!(unsafe { u.i }, 1065353216);
/// // Updating through any of the field will modify all of them
/// u.i = 1073741824;
/// assert_eq!(unsafe { u.f }, 2.0);
/// ```
///
/// # 對聯合進行配對
///
/// 可以對 `union` 使用模式配對。必須使用單個欄位名稱，且必須與 `union` 某個欄位的名稱相符。與讀取 `union` 一樣，對 `union` 進行模式配對需要 `unsafe`。
///
/// ```rust
/// union IntOrFloat {
///     i: u32,
///     f: f32,
/// }
///
/// let u = IntOrFloat { f: 1.0 };
///
/// unsafe {
///     match u {
///         IntOrFloat { i: 10 } => println!("Found exactly ten!"),
///         // Matching the field `f` provides an `f32`.
///         IntOrFloat { f } => println!("Found f = {f} !"),
///     }
/// }
/// ```
///
/// # 對聯合欄位的參照
///
/// `union` 中的所有欄位都位於記憶體中的相同位置，這意味著借用一個欄位就借用了整個 `union`，具有相同的生命週期：
///
/// ```rust,compile_fail,E0502
/// union IntOrFloat {
///     i: u32,
///     f: f32,
/// }
///
/// let mut u = IntOrFloat { f: 1.0 };
///
/// let f = unsafe { &u.f };
/// // This will not compile because the field has already been borrowed, even
/// // if only immutably
/// let i = unsafe { &mut u.i };
///
/// *i = 10;
/// println!("f = {f} and i = {i}");
/// ```
///
/// 關於 `union` 的更多資訊，請參閱 [Reference][union]。
///
/// [`struct`]: keyword.struct.html
/// [union]: ../reference/items/unions.html
mod union_keyword {}
