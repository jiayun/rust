//! 標準函式庫巨集
//!
//! 本模組包含一組從標準函式庫匯出的巨集。連結標準函式庫時，
//! 每個巨集都可以使用。
// ignore-tidy-dbg

#[doc = include_str!("../../core/src/macros/panic.md")]
#[macro_export]
#[rustc_builtin_macro(std_panic)]
#[stable(feature = "rust1", since = "1.0.0")]
#[allow_internal_unstable(edition_panic)]
#[cfg_attr(not(test), rustc_diagnostic_item = "std_panic_macro")]
macro_rules! panic {
    // Expands to either `$crate::panic::panic_2015` or `$crate::panic::panic_2021`
    // depending on the edition of the caller.
    ($($arg:tt)*) => {
        /* compiler built-in */
    };
}

/// 列印到標準輸出。
///
/// 與 [`println!`] 巨集相同，但不會在訊息結尾列印換行符。
///
/// 請注意，stdout 預設通常是行緩衝的，因此可能需要使用
/// [`io::stdout().flush()`][flush] 來確保輸出立即發送。
///
/// `print!` 巨集每次呼叫都會鎖定標準輸出。如果你在高頻迴圈中呼叫 `print!`，
/// 此行為可能成為迴圈的瓶頸。若要避免此問題，請使用
/// [`io::stdout().lock()`][lock] 鎖定 stdout：
/// ```
/// use std::io::{stdout, Write};
///
/// let mut lock = stdout().lock();
/// write!(lock, "hello world").unwrap();
/// ```
///
/// `print!` 僅用於程式的主要輸出。列印錯誤和進度訊息請改用 [`eprint!`]。
///
/// 有關巨集引數語法的詳細資訊，請參閱 [`std::fmt`](crate::fmt) 中的格式化文件。
///
/// [flush]: crate::io::Write::flush
/// [`println!`]: crate::println
/// [`eprint!`]: crate::eprint
/// [lock]: crate::io::Stdout
///
/// # Panics
///
/// 如果寫入 `io::stdout()` 失敗則會 panic。
///
/// 寫入非阻塞的 stdout 可能會導致錯誤，進而使此巨集 panic。
///
/// # 範例
///
/// ```
/// use std::io::{self, Write};
///
/// print!("this ");
/// print!("will ");
/// print!("be ");
/// print!("on ");
/// print!("the ");
/// print!("same ");
/// print!("line ");
///
/// io::stdout().flush().unwrap();
///
/// print!("this string has a newline, why not choose println! instead?\n");
///
/// io::stdout().flush().unwrap();
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "print_macro")]
#[allow_internal_unstable(print_internals)]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::io::_print($crate::format_args!($($arg)*));
    }};
}

/// 列印到標準輸出，並附加換行符。
///
/// 在所有平台上，換行符僅為 LINE FEED 字元（`\n`/`U+000A`），
/// 不含額外的 CARRIAGE RETURN（`\r`/`U+000D`）。
///
/// 此巨集使用與 [`format!`] 相同的語法，但輸出到標準輸出。
/// 詳情請參閱 [`std::fmt`]。
///
/// `println!` 巨集每次呼叫都會鎖定標準輸出。如果你在高頻迴圈中呼叫 `println!`，
/// 此行為可能成為迴圈的瓶頸。若要避免此問題，請使用
/// [`io::stdout().lock()`][lock] 鎖定 stdout：
/// ```
/// use std::io::{stdout, Write};
///
/// let mut lock = stdout().lock();
/// writeln!(lock, "hello world").unwrap();
/// ```
///
/// `println!` 僅用於程式的主要輸出。列印錯誤和進度訊息請改用 [`eprintln!`]。
///
/// 有關巨集引數語法的詳細資訊，請參閱 [`std::fmt`](crate::fmt) 中的格式化文件。
///
/// [`std::fmt`]: crate::fmt
/// [`eprintln!`]: crate::eprintln
/// [lock]: crate::io::Stdout
///
/// # Panics
///
/// 如果寫入 [`io::stdout`] 失敗則會 panic。
///
/// 寫入非阻塞的 stdout 可能會導致錯誤，進而使此巨集 panic。
///
/// [`io::stdout`]: crate::io::stdout
///
/// # 範例
///
/// ```
/// println!(); // 僅列印一個換行符
/// println!("hello there!");
/// println!("format {} arguments", "some");
/// let local_variable = "some";
/// println!("format {local_variable} arguments");
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "println_macro")]
#[allow_internal_unstable(print_internals, format_args_nl)]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)*) => {{
        $crate::io::_print($crate::format_args_nl!($($arg)*));
    }};
}

/// 列印到標準錯誤輸出。
///
/// 與 [`print!`] 巨集相同，但輸出到 [`io::stderr`] 而非 [`io::stdout`]。
/// 使用範例請參閱 [`print!`]。
///
/// `eprint!` 僅用於錯誤和進度訊息。程式的主要輸出請改用 `print!`。
///
/// [`io::stderr`]: crate::io::stderr
/// [`io::stdout`]: crate::io::stdout
///
/// 有關巨集引數語法的詳細資訊，請參閱 [`std::fmt`](crate::fmt) 中的格式化文件。
///
/// # Panics
///
/// 如果寫入 `io::stderr` 失敗則會 panic。
///
/// 寫入非阻塞的 stderr 可能會導致錯誤，進而使此巨集 panic。
///
/// # 範例
///
/// ```
/// eprint!("Error: Could not complete task");
/// ```
#[macro_export]
#[stable(feature = "eprint", since = "1.19.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "eprint_macro")]
#[allow_internal_unstable(print_internals)]
macro_rules! eprint {
    ($($arg:tt)*) => {{
        $crate::io::_eprint($crate::format_args!($($arg)*));
    }};
}

/// 列印到標準錯誤輸出，並附加換行符。
///
/// 與 [`println!`] 巨集相同，但輸出到 [`io::stderr`] 而非 [`io::stdout`]。
/// 使用範例請參閱 [`println!`]。
///
/// `eprintln!` 僅用於錯誤和進度訊息。程式的主要輸出請改用 `println!`。
///
/// 有關巨集引數語法的詳細資訊，請參閱 [`std::fmt`](crate::fmt) 中的格式化文件。
///
/// [`io::stderr`]: crate::io::stderr
/// [`io::stdout`]: crate::io::stdout
/// [`println!`]: crate::println
///
/// # Panics
///
/// 如果寫入 `io::stderr` 失敗則會 panic。
///
/// 寫入非阻塞的 stderr 可能會導致錯誤，進而使此巨集 panic。
///
/// # 範例
///
/// ```
/// eprintln!("Error: Could not complete task");
/// ```
#[macro_export]
#[stable(feature = "eprint", since = "1.19.0")]
#[cfg_attr(not(test), rustc_diagnostic_item = "eprintln_macro")]
#[allow_internal_unstable(print_internals, format_args_nl)]
macro_rules! eprintln {
    () => {
        $crate::eprint!("\n")
    };
    ($($arg:tt)*) => {{
        $crate::io::_eprint($crate::format_args_nl!($($arg)*));
    }};
}

/// 列印並回傳給定表達式的值，用於快速簡易的除錯。
///
/// 範例：
///
/// ```rust
/// let a = 2;
/// let b = dbg!(a * 2) + 1;
/// //      ^-- 列印：[src/main.rs:2:9] a * 2 = 4
/// assert_eq!(b, 5);
/// ```
///
/// 此巨集使用給定表達式型別的 `Debug` 實作，將值連同巨集呼叫的原始碼位置
/// 以及表達式的原始碼一起列印到 [stderr]。
///
/// 對表達式呼叫此巨集會移動並取得其所有權，然後原封不動地回傳求值後的表達式。
/// 如果表達式的型別未實作 `Copy` 且你不想放棄所有權，
/// 可以改用 `dbg!(&expr)` 來借用。
///
/// `dbg!` 巨集在 release 建構中的行為完全相同。
/// 這在除錯僅在 release 建構中出現的問題，或在 release 模式下除錯速度
/// 明顯更快時很有用。
///
/// 請注意，此巨集旨在作為除錯工具，因此你應避免在版本控制中長期保留它的使用
/// （測試和類似情況除外）。正式程式碼的除錯輸出最好使用其他工具，
/// 例如 [`log`] crate 的 [`debug!`] 巨集。
///
/// # 穩定性
///
/// 此巨集列印的確切輸出不應被依賴，且可能在未來變更。
///
/// # Panics
///
/// 如果寫入 `io::stderr` 失敗則會 panic。
///
/// # 更多範例
///
/// 搭配方法呼叫：
///
/// ```rust
/// fn foo(n: usize) {
///     if let Some(_) = dbg!(n.checked_sub(4)) {
///         // ...
///     }
/// }
///
/// foo(3)
/// ```
///
/// 這會列印到 [stderr]：
///
/// ```text,ignore
/// [src/main.rs:2:22] n.checked_sub(4) = None
/// ```
///
/// 簡單的階乘實作：
///
/// ```rust
/// fn factorial(n: u32) -> u32 {
///     if dbg!(n <= 1) {
///         dbg!(1)
///     } else {
///         dbg!(n * factorial(n - 1))
///     }
/// }
///
/// dbg!(factorial(4));
/// ```
///
/// 這會列印到 [stderr]：
///
/// ```text,ignore
/// [src/main.rs:2:8] n <= 1 = false
/// [src/main.rs:2:8] n <= 1 = false
/// [src/main.rs:2:8] n <= 1 = false
/// [src/main.rs:2:8] n <= 1 = true
/// [src/main.rs:3:9] 1 = 1
/// [src/main.rs:7:9] n * factorial(n - 1) = 2
/// [src/main.rs:7:9] n * factorial(n - 1) = 6
/// [src/main.rs:7:9] n * factorial(n - 1) = 24
/// [src/main.rs:9:1] factorial(4) = 24
/// ```
///
/// `dbg!(..)` 巨集會移動輸入：
///
/// ```compile_fail
/// /// 一個包裝 `usize` 的結構體，重點是它不可 Copy。
/// #[derive(Debug)]
/// struct NoCopy(usize);
///
/// let a = NoCopy(42);
/// let _ = dbg!(a); // <-- `a` 在此被移動。
/// let _ = dbg!(a); // <-- `a` 再次被移動；錯誤！
/// ```
///
/// 你也可以不帶值使用 `dbg!()`，僅在到達時列印檔案和行號。
///
/// 最後，如果你想 `dbg!(..)` 多個值，它會將它們視為元組（並回傳元組）：
///
/// ```
/// assert_eq!(dbg!(1usize, 2u32), (1, 2));
/// ```
///
/// 然而，帶有尾隨逗號的單一引數仍不會被視為元組，
/// 這遵循了巨集呼叫中忽略尾隨逗號的慣例。如果你需要 1 元組，請直接使用：
///
/// ```
/// assert_eq!(1, dbg!(1u32,)); // 尾隨逗號被忽略
/// assert_eq!((1,), dbg!((1u32,))); // 1 元組
/// ```
///
/// [stderr]: https://en.wikipedia.org/wiki/Standard_streams#Standard_error_(stderr)
/// [`debug!`]: https://docs.rs/log/*/log/macro.debug.html
/// [`log`]: https://crates.io/crates/log
#[macro_export]
#[cfg_attr(not(test), rustc_diagnostic_item = "dbg_macro")]
#[stable(feature = "dbg_macro", since = "1.32.0")]
macro_rules! dbg {
    // NOTE: We cannot use `concat!` to make a static string as a format argument
    // of `eprintln!` because `file!` could contain a `{` or
    // `$val` expression could be a block (`{ .. }`), in which case the `eprintln!`
    // will be malformed.
    () => {
        $crate::eprintln!("[{}:{}:{}]", $crate::file!(), $crate::line!(), $crate::column!())
    };
    ($val:expr $(,)?) => {
        // Use of `match` here is intentional because it affects the lifetimes
        // of temporaries - https://stackoverflow.com/a/48732525/1063961
        match $val {
            tmp => {
                $crate::eprintln!("[{}:{}:{}] {} = {:#?}",
                    $crate::file!(),
                    $crate::line!(),
                    $crate::column!(),
                    $crate::stringify!($val),
                    // The `&T: Debug` check happens here (not in the format literal desugaring)
                    // to avoid format literal related messages and suggestions.
                    &&tmp as &dyn $crate::fmt::Debug,
                );
                tmp
            }
        }
    };
    ($($val:expr),+ $(,)?) => {
        ($($crate::dbg!($val)),+,)
    };
}
