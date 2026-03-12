//! 格式化和列印 `String` 的工具函式。
//!
//! 此模組包含 [`format!`] 語法擴充的執行時期支援。
//! 此巨集由編譯器實作，在執行時期將引數格式化為字串時
//! 會發出對此模組的呼叫。
//!
//! # 用法
//!
//! [`format!`] 巨集的設計旨在讓熟悉 C 的 `printf`/`fprintf` 函式
//! 或 Python 的 `str.format` 函式的人感到親切。
//!
//! 以下是一些 [`format!`] 擴充的範例：
//!
//! ```
//! # #![allow(unused_must_use)]
//! format!("Hello");                 // => "Hello"
//! format!("Hello, {}!", "world");   // => "Hello, world!"
//! format!("The number is {}", 1);   // => "The number is 1"
//! format!("{:?}", (3, 4));          // => "(3, 4)"
//! format!("{value}", value=4);      // => "4"
//! let people = "Rustaceans";
//! format!("Hello {people}!");       // => "Hello Rustaceans!"
//! format!("{} {}", 1, 2);           // => "1 2"
//! format!("{:04}", 42);             // => "0042" with leading zeros
//! format!("{:#?}", (100, 200));     // => "(
//!                                   //       100,
//!                                   //       200,
//!                                   //     )"
//! ```
//!
//! 從這些範例可以看出，第一個引數是格式字串。
//! 編譯器要求此引數必須是字串字面值；不能是傳入的變數
//! （以便進行有效性檢查）。編譯器將解析格式字串並確認
//! 提供的引數列表是否適合傳遞給此格式字串。
//!
//! 若要將單一值轉換為字串，請使用 [`to_string`] 方法。
//! 這將使用 [`Display`] 格式化特徵。
//!
//! ## 位置參數
//!
//! 每個格式化引數都可以指定它參照的值引數，
//! 若省略則假設為「下一個引數」。例如，格式字串 `{} {} {}`
//! 會接受三個參數，並按給定順序格式化。
//! 但格式字串 `{2} {1} {0}` 則會以反序格式化引數。
//!
//! 一旦開始混用兩種位置指定符，情況會變得有些複雜。
//! 「下一個引數」指定符可以視為對引數的迭代器。
//! 每次看到「下一個引數」指定符時，迭代器就前進一步。
//! 這導致了以下行為：
//!
//! ```
//! # #![allow(unused_must_use)]
//! format!("{1} {} {0} {}", 1, 2); // => "2 1 1 2"
//! ```
//!
//! 看到第一個 `{}` 時，對引數的內部迭代器尚未前進，
//! 因此列印第一個引數。然後看到第二個 `{}` 時，
//! 迭代器已前進到第二個引數。
//! 本質上，明確命名其引數的參數不影響
//! 未命名引數的位置計數。
//!
//! 格式字串必須使用所有引數，否則為編譯時期錯誤。
//! 你可以在格式字串中多次參照同一個引數。
//!
//! ## 具名參數
//!
//! Rust 本身沒有類似 Python 的函式具名參數，
//! 但 [`format!`] 巨集是一個語法擴充，允許它利用具名參數。
//! 具名參數列在引數列表的末尾，語法為：
//!
//! ```text
//! identifier '=' expression
//! ```
//!
//! 例如，以下 [`format!`] 表達式都使用具名引數：
//!
//! ```
//! # #![allow(unused_must_use)]
//! format!("{argument}", argument = "test");   // => "test"
//! format!("{name} {}", 1, name = 2);          // => "2 1"
//! format!("{a} {c} {b}", a="a", b='b', c=3);  // => "a 3 b"
//! ```
//!
//! 若具名參數未出現在引數列表中，`format!` 將參照當前作用域中
//! 同名的變數。
//!
//! ```
//! # #![allow(unused_must_use)]
//! let argument = 2 + 2;
//! format!("{argument}");   // => "4"
//!
//! fn make_string(a: u32, b: &str) -> String {
//!     format!("{b} {a}")
//! }
//! make_string(927, "label"); // => "label 927"
//! ```
//!
//! 在具名引數之後放置位置參數（沒有名稱的參數）是無效的。
//! 與位置參數一樣，提供格式字串未使用的具名參數也是無效的。
//!
//! # 格式化參數
//!
//! 每個被格式化的引數都可以透過許多格式化參數進行轉換
//! （對應於[語法](#syntax)中的 `format_spec`）。
//! 這些參數影響被格式化內容的字串表示。
//!
//! 格式語法中的冒號 `:` 分隔輸入資料的識別符和格式化選項，
//! 冒號本身不改變任何東西，只是引入選項。
//!
//! ```
//! let a = 5;
//! let b = &a;
//! println!("{a:e} {b:p}"); // => 5e0 0x7ffe37b7273c
//! ```
//!
//! ## 寬度
//!
//! ```
//! // All of these print "Hello x    !"
//! println!("Hello {:5}!", "x");
//! println!("Hello {:1$}!", "x", 5);
//! println!("Hello {1:0$}!", 5, "x");
//! println!("Hello {:width$}!", "x", width = 5);
//! let width = 5;
//! println!("Hello {:width$}!", "x");
//! ```
//!
//! 這是格式應佔用的「最小寬度」參數。
//! 若值的字串未填滿這麼多字元，則會使用填充/對齊指定的
//! 填充來佔用所需空間（見下文）。
//!
//! 寬度值也可以透過在參數列表中加入後綴 `$` 的 [`usize`] 提供，
//! 表示第二個引數是指定寬度的 [`usize`]。
//!
//! 使用 dollar 語法參照引數不影響「下一個引數」計數器，
//! 因此通常最好透過位置或使用具名引數來參照引數。
//!
//! ## 填充/對齊
//!
//! ```
//! assert_eq!(format!("Hello {:<5}!", "x"),  "Hello x    !");
//! assert_eq!(format!("Hello {:-<5}!", "x"), "Hello x----!");
//! assert_eq!(format!("Hello {:^5}!", "x"),  "Hello   x  !");
//! assert_eq!(format!("Hello {:>5}!", "x"),  "Hello     x!");
//! ```
//!
//! 可選的填充字元和對齊通常與 [`width`](#width) 參數一起提供。
//! 必須在 `width` 之前、緊接 `:` 之後定義。
//! 這表示若被格式化的值小於 `width`，
//! 則會在其周圍列印一些額外字元。
//! 填充有以下幾種對齊變體：
//!
//! * `[fill]<` - 引數在 `width` 欄中靠左對齊
//! * `[fill]^` - 引數在 `width` 欄中置中對齊
//! * `[fill]>` - 引數在 `width` 欄中靠右對齊
//!
//! 非數值的預設[填充/對齊](#fillalignment)為空格且靠左對齊。
//! 數值格式化的預設也是空格字元，但靠右對齊。若為數值指定了 `0` 旗標
//! （見下文），則隱含的填充字元為 `0`。
//!
//! 注意，某些型別可能未實作對齊。特別是，`Debug` 特徵通常未實作對齊。
//! 確保套用填充的一個好方法是先格式化你的輸入，
//! 然後填充結果字串以取得輸出：
//!
//! ```
//! println!("Hello {:^15}!", format!("{:?}", Some("hi"))); // => "Hello   Some("hi")   !"
//! ```
//!
//! ## 符號/`#`/`0`
//!
//! ```
//! assert_eq!(format!("Hello {:+}!", 5), "Hello +5!");
//! assert_eq!(format!("{:#x}!", 27), "0x1b!");
//! assert_eq!(format!("Hello {:05}!", 5),  "Hello 00005!");
//! assert_eq!(format!("Hello {:05}!", -5), "Hello -0005!");
//! assert_eq!(format!("{:#010x}!", 27), "0x0000001b!");
//! ```
//!
//! 這些都是改變格式化器行為的旗標。
//!
//! * `+` - 這用於數值型別，表示應始終列印符號。預設情況下，
//!         有號值只列印負號，正數或無號值的符號省略。
//!         此旗標表示應始終列印正確的符號（`+` 或 `-`）。
//! * `-` - 目前未使用
//! * `#` - 此旗標表示應使用「替代」形式列印。替代形式為：
//!     * `#?` - 美化列印 [`Debug`] 格式（加入換行和縮排）
//!     * `#x` - 在引數前加上 `0x`
//!     * `#X` - 在引數前加上 `0x`
//!     * `#b` - 在引數前加上 `0b`
//!     * `#o` - 在引數前加上 `0o`
//!
//!   有關 `?`、`x`、`X`、`b` 和 `o` 旗標的說明，
//!   請見[格式化特徵](#formatting-traits)。
//!
//! * `0` - 這用於整數格式，表示填充到 `width` 時應使用 `0` 字元，
//!         且要感知符號。例如，格式 `{:08}` 對整數 `1` 產生 `00000001`，
//!         而同樣的格式對整數 `-1` 產生 `-0000001`。注意負數版本
//!         比正數版本少一個零。注意填充零始終置於符號（若有）之後、
//!         數字之前。當與 `#` 旗標一起使用時，類似的規則適用：
//!         填充零插入在前綴之後、數字之前。前綴計入總寬度。
//!         此旗標覆蓋[填充字元和對齊旗標](#fillalignment)。
//!
//! ## 精度
//!
//! 對於非數值型別，這可以視為「最大寬度」。若結果字串超過此寬度，
//! 則截斷為這麼多字元，截斷後的值在設定了 `fill`、`alignment` 和 `width`
//! 參數的情況下正確輸出。
//!
//! 對於整數型別，此參數被忽略。
//!
//! 對於浮點數型別，這表示小數點後應列印多少位。
//!
//! 有三種方式可以指定所需的 `precision`：
//!
//! 1. 整數 `.N`：
//!
//!    整數 `N` 本身即為精度。
//!
//! 2. 整數或名稱後接 dollar 符號 `.N$`：
//!
//!    使用格式*引數* `N`（必須是 `usize`）作為精度。
//!
//! 3. 星號 `.*`：
//!
//!    `.*` 表示此 `{...}` 與*兩個*格式輸入相關聯而非一個：
//!    - 若使用 `{:<spec>.*}` 形式的格式字串，則第一個輸入持有 `usize` 精度，
//!      第二個持有要列印的值。
//!    - 若使用 `{<arg>:<spec>.*}` 形式的格式字串，則 `<arg>` 部分參照要列印的值，
//!      精度的取用方式如同以省略的位置參數指定（`{}` 而非 `{<arg>:}`）。
//!
//! 例如，以下呼叫全都列印相同的內容 `Hello x is 0.01000`：
//!
//! ```
//! // Hello {arg 0 ("x")} is {arg 1 (0.01) with precision specified inline (5)}
//! println!("Hello {0} is {1:.5}", "x", 0.01);
//!
//! // Hello {arg 1 ("x")} is {arg 2 (0.01) with precision specified in arg 0 (5)}
//! println!("Hello {1} is {2:.0$}", 5, "x", 0.01);
//!
//! // Hello {arg 0 ("x")} is {arg 2 (0.01) with precision specified in arg 1 (5)}
//! println!("Hello {0} is {2:.1$}", "x", 5, 0.01);
//!
//! // Hello {next arg -> arg 0 ("x")} is {second of next two args -> arg 2 (0.01) with precision
//! //                          specified in first of next two args -> arg 1 (5)}
//! println!("Hello {} is {:.*}",    "x", 5, 0.01);
//!
//! // Hello {arg 1 ("x")} is {arg 2 (0.01) with precision
//! //                          specified in next arg -> arg 0 (5)}
//! println!("Hello {1} is {2:.*}",  5, "x", 0.01);
//!
//! // Hello {next arg -> arg 0 ("x")} is {arg 2 (0.01) with precision
//! //                          specified in next arg -> arg 1 (5)}
//! println!("Hello {} is {2:.*}",   "x", 5, 0.01);
//!
//! // Hello {next arg -> arg 0 ("x")} is {arg "number" (0.01) with precision specified
//! //                          in arg "prec" (5)}
//! println!("Hello {} is {number:.prec$}", "x", prec = 5, number = 0.01);
//! ```
//!
//! 而以下：
//!
//! ```
//! println!("{}, `{name:.*}` has 3 fractional digits", "Hello", 3, name=1234.56);
//! println!("{}, `{name:.*}` has 3 characters", "Hello", 3, name="1234.56");
//! println!("{}, `{name:>8.*}` has 3 right-aligned characters", "Hello", 3, name="1234.56");
//! ```
//!
//! 列印三個截然不同的結果：
//!
//! ```text
//! Hello, `1234.560` has 3 fractional digits
//! Hello, `123` has 3 characters
//! Hello, `     123` has 3 right-aligned characters
//! ```
//!
//! 截斷這些值時，Rust 使用[四捨六入五成雙](https://en.wikipedia.org/wiki/Rounding#Rounding_half_to_even)，
//! 這是 IEEE 754 的預設捨入模式。
//! 例如：
//!
//! ```
//! print!("{0:.1$e}", 12345, 3);
//! print!("{0:.1$e}", 12355, 3);
//! ```
//!
//! 將回傳：
//!
//! ```text
//! 1.234e4
//! 1.236e4
//! ```
//!
//! ## 本地化
//!
//! 在某些程式語言中，字串格式化函式的行為取決於作業系統的地區設定。
//! Rust 標準函式庫提供的格式化函式沒有任何地區設定概念，
//! 無論使用者設定如何，在所有系統上都會產生相同的結果。
//!
//! 例如，即使系統地區設定使用非點號的小數分隔符，
//! 以下程式碼也始終列印 `1.5`。
//!
//! ```
//! println!("The value is {}", 1.5);
//! ```
//!
//! # 跳脫
//!
//! 字面字元 `{` 和 `}` 可以在字串中透過在其前面加上相同字元來包含。
//! 例如，`{` 字元以 `{{` 跳脫，`}` 字元以 `}}` 跳脫。
//!
//! ```
//! assert_eq!(format!("Hello {{}}"), "Hello {}");
//! assert_eq!(format!("{{ Hello"), "{ Hello");
//! ```
//!
//! # 語法
//!
//! 綜上所述，以下是格式字串的完整文法。
//! 所用格式化語言的語法借鑒自其他語言，因此不應過於陌生。
//! 引數以類似 Python 的語法格式化，意味著引數以 `{}` 括起而非 C 風格的 `%`。
//! 格式化語法的實際文法為：
//!
//! ```text
//! format_string := text [ maybe_format text ] *
//! maybe_format := '{' '{' | '}' '}' | format
//! format := '{' [ argument ] [ ':' format_spec ] [ ws ] * '}'
//! argument := integer | identifier
//!
//! format_spec := [[fill]align][sign]['#']['0'][width]['.' precision][type]
//! fill := character
//! align := '<' | '^' | '>'
//! sign := '+' | '-'
//! width := count
//! precision := count | '*'
//! type := '?' | 'x?' | 'X?' | 'o' | 'x' | 'X' | 'p' | 'b' | 'e' | 'E'
//! count := parameter | integer
//! parameter := argument '$'
//! ```
//! 在上述文法中，
//! - `text` 不得包含任何 `'{'` 或 `'}'` 字元，
//! - `ws` 是任何 [`char::is_whitespace`] 回傳 `true` 的字元，沒有語意意義且完全可選，
//! - `integer` 是可能包含前導零的十進位整數，且必須符合 `usize`，以及
//! - `identifier` 是[Rust 語言參考](https://doc.rust-lang.org/reference/identifiers.html)定義的 `IDENTIFIER_OR_KEYWORD`（而非 `IDENTIFIER`）。
//!
//! # 格式化特徵
//!
//! 當要求以特定型別格式化引數時，
//! 實際上是要求引數符合特定特徵。
//! 這允許多種實際型別透過 `{:x}` 格式化（如 [`i8`] 和 [`isize`]）。
//! 目前型別到特徵的映射為：
//!
//! * *無* ⇒ [`Display`]
//! * `?` ⇒ [`Debug`]
//! * `x?` ⇒ [`Debug`] 附帶小寫十六進位整數
//! * `X?` ⇒ [`Debug`] 附帶大寫十六進位整數
//! * `o` ⇒ [`Octal`]
//! * `x` ⇒ [`LowerHex`]
//! * `X` ⇒ [`UpperHex`]
//! * `p` ⇒ [`Pointer`]
//! * `b` ⇒ [`Binary`]
//! * `e` ⇒ [`LowerExp`]
//! * `E` ⇒ [`UpperExp`]
//!
//! 這意味著任何實作了 [`fmt::Binary`][`Binary`] 特徵的引數型別
//! 都可以用 `{:b}` 格式化。標準函式庫也為許多基本型別提供了這些特徵的實作。
//! 若未指定格式（如 `{}` 或 `{:6}`），
//! 則使用的格式化特徵為 [`Display`] 特徵。
//!
//! 為自己的型別實作格式化特徵時，你需要實作以下簽名的方法：
//!
//! ```
//! # #![allow(dead_code)]
//! # use std::fmt;
//! # struct Foo; // our custom type
//! # impl fmt::Display for Foo {
//! fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//! # write!(f, "testing, testing")
//! # } }
//! ```
//!
//! 你的型別將以參考 `self` 的形式傳入，然後函式
//! 應將輸出發送到實作了 `fmt::Write` 的 Formatter `f` 中。
//! 每個格式化特徵的實作都要正確遵守請求的格式化參數。
//! 這些參數的值可以透過 [`Formatter`] 結構體的方法存取。
//! 為了協助完成此工作，[`Formatter`] 結構體也提供了一些輔助方法。
//!
//! 此外，此函式的回傳值為 [`fmt::Result`]，它是 <code>[Result]<(), [std::fmt::Error]></code> 的型別別名。
//! 格式化實作應確保它們傳播來自 [`Formatter`] 的錯誤
//! （例如，呼叫 [`write!`] 時）。但它們永遠不應無故回傳錯誤。
//! 也就是說，格式化實作只有在傳入的 [`Formatter`] 回傳錯誤時才可以回傳錯誤。
//! 這是因為，與函式簽名所暗示的相反，字串格式化是一個不可失敗的操作。
//! 此函式僅因底層串流的寫入可能失敗而回傳 [`Result`]，
//! 必須提供一種方式將錯誤發生的事實傳播回呼叫堆疊。
//!
//! 實作格式化特徵的範例如下：
//!
//! ```
//! use std::fmt;
//!
//! #[derive(Debug)]
//! struct Vector2D {
//!     x: isize,
//!     y: isize,
//! }
//!
//! impl fmt::Display for Vector2D {
//!     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//!         // The `f` value implements the `Write` trait, which is what the
//!         // write! macro is expecting. Note that this formatting ignores the
//!         // various flags provided to format strings.
//!         write!(f, "({}, {})", self.x, self.y)
//!     }
//! }
//!
//! // Different traits allow different forms of output of a type. The meaning
//! // of this format is to print the magnitude of a vector.
//! impl fmt::Binary for Vector2D {
//!     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//!         let magnitude = (self.x * self.x + self.y * self.y) as f64;
//!         let magnitude = magnitude.sqrt();
//!
//!         // Respect the formatting flags by using the helper method
//!         // `pad_integral` on the Formatter object. See the method
//!         // documentation for details, and the function `pad` can be used
//!         // to pad strings.
//!         let decimals = f.precision().unwrap_or(3);
//!         let string = format!("{magnitude:.decimals$}");
//!         f.pad_integral(true, "", &string)
//!     }
//! }
//!
//! fn main() {
//!     let myvector = Vector2D { x: 3, y: 4 };
//!
//!     println!("{myvector}");       // => "(3, 4)"
//!     println!("{myvector:?}");     // => "Vector2D {x: 3, y:4}"
//!     println!("{myvector:10.3b}"); // => "     5.000"
//! }
//! ```
//!
//! ### `fmt::Display` 與 `fmt::Debug`
//!
//! 這兩個格式化特徵有不同的目的：
//!
//! - [`fmt::Display`][`Display`] 的實作斷言型別在任何時候都能忠實地表示為 UTF-8 字串。
//!   **不**期望所有型別都實作 [`Display`] 特徵。
//! - [`fmt::Debug`][`Debug`] 的實作應為**所有**公開型別實作。
//!   輸出通常盡可能忠實地表示內部狀態。
//!   [`Debug`] 特徵的目的是協助除錯 Rust 程式碼。
//!   在大多數情況下，使用 `#[derive(Debug)]` 就已足夠且推薦。
//!
//! 兩種特徵輸出的範例：
//!
//! ```
//! assert_eq!(format!("{} {:?}", 3, 4), "3 4");
//! assert_eq!(format!("{} {:?}", 'a', 'b'), "a 'b'");
//! assert_eq!(format!("{} {:?}", "foo\n", "bar\n"), "foo\n \"bar\\n\"");
//! ```
//!
//! # 相關巨集
//!
//! [`format!`] 家族中有許多相關巨集。目前已實作的有：
//!
//! ```ignore (only-for-syntax-highlight)
//! format!      // described above
//! write!       // first argument is either a &mut io::Write or a &mut fmt::Write, the destination
//! writeln!     // same as write but appends a newline
//! print!       // the format string is printed to the standard output
//! println!     // same as print but appends a newline
//! eprint!      // the format string is printed to the standard error
//! eprintln!    // same as eprint but appends a newline
//! format_args! // described below.
//! ```
//!
//! ### `write!`
//!
//! [`write!`] 和 [`writeln!`] 是兩個用於將格式字串發送到指定串流的巨集。
//! 這用於防止格式字串的中間配置，而是直接寫入輸出。
//! 在底層，此函式實際上調用定義在
//! [`std::io::Write`] 和 [`std::fmt::Write`] 特徵上的 [`write_fmt`] 函式。
//! 用法範例：
//!
//! ```
//! # #![allow(unused_must_use)]
//! use std::io::Write;
//! let mut w = Vec::new();
//! write!(&mut w, "Hello {}!", "world");
//! ```
//!
//! ### `print!`
//!
//! 此巨集和 [`println!`] 將輸出發送到標準輸出。與 [`write!`] 巨集類似，
//! 這些巨集的目標是在列印輸出時避免中間配置。用法範例：
//!
//! ```
//! print!("Hello {}!", "world");
//! println!("I have a newline {}", "character at the end");
//! ```
//! ### `eprint!`
//!
//! [`eprint!`] 和 [`eprintln!`] 巨集與
//! [`print!`] 和 [`println!`] 完全相同，
//! 差別在於它們將輸出發送到標準錯誤輸出。
//!
//! ### `format_args!`
//!
//! [`format_args!`] 是一個有趣的巨集，用於安全地傳遞
//! 描述格式字串的不透明物件。此物件不需要任何堆積配置即可建立，
//! 且只參照堆疊上的資訊。在底層，所有相關巨集都根據此實作。
//! 首先，一些用法範例：
//!
//! ```
//! # #![allow(unused_must_use)]
//! use std::fmt;
//! use std::io::{self, Write};
//!
//! let mut some_writer = io::stdout();
//! write!(&mut some_writer, "{}", format_args!("print with a {}", "macro"));
//!
//! fn my_fmt_fn(args: fmt::Arguments<'_>) {
//!     write!(&mut io::stdout(), "{args}");
//! }
//! my_fmt_fn(format_args!(", or a {} too", "function"));
//! ```
//!
//! [`format_args!`] 巨集的結果是 [`fmt::Arguments`] 型別的值。
//! 此結構體隨後可傳遞給此模組中的 [`write`] 和 [`format`] 函式，
//! 以便處理格式字串。
//! 此巨集的目標是在處理格式字串時進一步防止中間配置。
//!
//! 例如，日誌函式庫可以使用標準格式化語法，
//! 但在內部傳遞此結構體，直到確定輸出應去向何處。
//!
//! [`fmt::Result`]: Result "fmt::Result"
//! [Result]: core::result::Result "std::result::Result"
//! [std::fmt::Error]: Error "fmt::Error"
//! [`write`]: write() "fmt::write"
//! [`to_string`]: crate::string::ToString::to_string "ToString::to_string"
//! [`write_fmt`]: ../../std/io/trait.Write.html#method.write_fmt
//! [`std::io::Write`]: ../../std/io/trait.Write.html
//! [`std::fmt::Write`]: ../../std/fmt/trait.Write.html
//! [`print!`]: ../../std/macro.print.html "print!"
//! [`println!`]: ../../std/macro.println.html "println!"
//! [`eprint!`]: ../../std/macro.eprint.html "eprint!"
//! [`eprintln!`]: ../../std/macro.eprintln.html "eprintln!"
//! [`format_args!`]: ../../std/macro.format_args.html "format_args!"
//! [`fmt::Arguments`]: Arguments "fmt::Arguments"
//! [`format`]: format() "fmt::format"

#![stable(feature = "rust1", since = "1.0.0")]

#[stable(feature = "fmt_flags_align", since = "1.28.0")]
pub use core::fmt::Alignment;
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::fmt::Error;
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::fmt::{Arguments, write};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::fmt::{Binary, Octal};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::fmt::{Debug, Display};
#[unstable(feature = "formatting_options", issue = "118117")]
pub use core::fmt::{DebugAsHex, FormattingOptions, Sign};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::fmt::{DebugList, DebugMap, DebugSet, DebugStruct, DebugTuple};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::fmt::{Formatter, Result, Write};
#[stable(feature = "fmt_from_fn", since = "1.93.0")]
pub use core::fmt::{FromFn, from_fn};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::fmt::{LowerExp, UpperExp};
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::fmt::{LowerHex, Pointer, UpperHex};

#[cfg(not(no_global_oom_handling))]
use crate::string;

/// 接受一個 [`Arguments`] 結構體並回傳格式化後的字串。
///
/// [`Arguments`] 實例可以用 [`format_args!`] 巨集建立。
///
/// # 範例
///
/// 基本用法：
///
/// ```
/// use std::fmt;
///
/// let s = fmt::format(format_args!("Hello, {}!", "world"));
/// assert_eq!(s, "Hello, world!");
/// ```
///
/// 請注意，使用 [`format!`] 可能更為簡便。
/// 範例：
///
/// ```
/// let s = format!("Hello, {}!", "world");
/// assert_eq!(s, "Hello, world!");
/// ```
///
/// [`format_args!`]: core::format_args
/// [`format!`]: crate::format
#[cfg(not(no_global_oom_handling))]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[inline]
pub fn format(args: Arguments<'_>) -> string::String {
    fn format_inner(args: Arguments<'_>) -> string::String {
        let capacity = args.estimated_capacity();
        let mut output = string::String::with_capacity(capacity);
        output
            .write_fmt(args)
            .expect("a formatting trait implementation returned an error when the underlying stream did not");
        output
    }

    args.as_str().map_or_else(|| format_inner(args), crate::borrow::ToOwned::to_owned)
}
