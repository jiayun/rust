#[doc = include_str!("panic.md")]
#[macro_export]
#[rustc_builtin_macro(core_panic)]
#[allow_internal_unstable(edition_panic)]
#[stable(feature = "core", since = "1.6.0")]
#[rustc_diagnostic_item = "core_panic_macro"]
macro_rules! panic {
    // Expands to either `$crate::panic::panic_2015` or `$crate::panic::panic_2021`
    // depending on the edition of the caller.
    ($($arg:tt)*) => {
        /* compiler built-in */
    };
}

/// 斷言兩個表達式彼此相等（使用 [`PartialEq`]）。
///
/// 斷言在偵錯和發布版本中都會被檢查，且無法停用。
/// 若要使用在發布版本中預設停用的斷言，請參閱 [`debug_assert_eq!`]。
///
/// [`debug_assert_eq!`]: crate::debug_assert_eq
///
/// 發生 panic 時，此巨集會以偵錯表示法印出表達式的值。
///
/// 與 [`assert!`] 相同，此巨集有第二種形式，可提供自訂 panic 訊息。
///
/// # Examples
///
/// ```
/// let a = 3;
/// let b = 1 + 2;
/// assert_eq!(a, b);
///
/// assert_eq!(a, b, "we are testing addition with {} and {}", a, b);
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "assert_eq_macro"]
#[allow_internal_unstable(panic_internals)]
macro_rules! assert_eq {
    ($left:expr, $right:expr $(,)?) => {
        match (&$left, &$right) {
            (left_val, right_val) => {
                if !(*left_val == *right_val) {
                    let kind = $crate::panicking::AssertKind::Eq;
                    // The reborrows below are intentional. Without them, the stack slot for the
                    // borrow is initialized even before the values are compared, leading to a
                    // noticeable slow down.
                    $crate::panicking::assert_failed(kind, &*left_val, &*right_val, $crate::option::Option::None);
                }
            }
        }
    };
    ($left:expr, $right:expr, $($arg:tt)+) => {
        match (&$left, &$right) {
            (left_val, right_val) => {
                if !(*left_val == *right_val) {
                    let kind = $crate::panicking::AssertKind::Eq;
                    // The reborrows below are intentional. Without them, the stack slot for the
                    // borrow is initialized even before the values are compared, leading to a
                    // noticeable slow down.
                    $crate::panicking::assert_failed(kind, &*left_val, &*right_val, $crate::option::Option::Some($crate::format_args!($($arg)+)));
                }
            }
        }
    };
}

/// 斷言兩個表達式彼此不相等（使用 [`PartialEq`]）。
///
/// 斷言在偵錯和發布版本中都會被檢查，且無法停用。
/// 若要使用在發布版本中預設停用的斷言，請參閱 [`debug_assert_ne!`]。
///
/// [`debug_assert_ne!`]: crate::debug_assert_ne
///
/// 發生 panic 時，此巨集會以偵錯表示法印出表達式的值。
///
/// 與 [`assert!`] 相同，此巨集有第二種形式，可提供自訂 panic 訊息。
///
/// # Examples
///
/// ```
/// let a = 3;
/// let b = 2;
/// assert_ne!(a, b);
///
/// assert_ne!(a, b, "we are testing that the values are not equal");
/// ```
#[macro_export]
#[stable(feature = "assert_ne", since = "1.13.0")]
#[rustc_diagnostic_item = "assert_ne_macro"]
#[allow_internal_unstable(panic_internals)]
macro_rules! assert_ne {
    ($left:expr, $right:expr $(,)?) => {
        match (&$left, &$right) {
            (left_val, right_val) => {
                if *left_val == *right_val {
                    let kind = $crate::panicking::AssertKind::Ne;
                    // The reborrows below are intentional. Without them, the stack slot for the
                    // borrow is initialized even before the values are compared, leading to a
                    // noticeable slow down.
                    $crate::panicking::assert_failed(kind, &*left_val, &*right_val, $crate::option::Option::None);
                }
            }
        }
    };
    ($left:expr, $right:expr, $($arg:tt)+) => {
        match (&($left), &($right)) {
            (left_val, right_val) => {
                if *left_val == *right_val {
                    let kind = $crate::panicking::AssertKind::Ne;
                    // The reborrows below are intentional. Without them, the stack slot for the
                    // borrow is initialized even before the values are compared, leading to a
                    // noticeable slow down.
                    $crate::panicking::assert_failed(kind, &*left_val, &*right_val, $crate::option::Option::Some($crate::format_args!($($arg)+)));
                }
            }
        }
    };
}

/// 斷言表達式符合所提供的模式。
///
/// 此巨集通常優於 `assert!(matches!(value, pattern))`，因為它可以印出
/// 不符合預期的實際值的偵錯表示法。相較之下，使用 [`assert!`] 只會印出
/// 不符合預期，但不會說明原因。
///
/// 模式語法與匹配分支和 `matches!` 巨集中的完全相同。可選的 if 守衛
/// 可用於新增對匹配值必須為真的額外檢查，否則此巨集會 panic。
///
/// 斷言在偵錯和發布版本中都會被檢查，且無法停用。
/// 若要使用在發布版本中預設停用的斷言，請參閱 [`debug_assert_matches!`]。
///
/// [`debug_assert_matches!`]: crate::assert_matches::debug_assert_matches
///
/// 發生 panic 時，此巨集會以偵錯表示法印出表達式的值。
///
/// 與 [`assert!`] 相同，此巨集有第二種形式，可提供自訂 panic 訊息。
///
/// # Examples
///
/// ```
/// #![feature(assert_matches)]
///
/// use std::assert_matches::assert_matches;
///
/// let a = Some(345);
/// let b = Some(56);
/// assert_matches!(a, Some(_));
/// assert_matches!(b, Some(_));
///
/// assert_matches!(a, Some(345));
/// assert_matches!(a, Some(345) | None);
///
/// // assert_matches!(a, None); // panics
/// // assert_matches!(b, Some(345)); // panics
/// // assert_matches!(b, Some(345) | None); // panics
///
/// assert_matches!(a, Some(x) if x > 100);
/// // assert_matches!(a, Some(x) if x < 100); // panics
/// ```
#[unstable(feature = "assert_matches", issue = "82775")]
#[allow_internal_unstable(panic_internals)]
#[rustc_macro_transparency = "semiopaque"]
pub macro assert_matches {
    ($left:expr, $(|)? $( $pattern:pat_param )|+ $( if $guard: expr )? $(,)?) => {
        match $left {
            $( $pattern )|+ $( if $guard )? => {}
            ref left_val => {
                $crate::panicking::assert_matches_failed(
                    left_val,
                    $crate::stringify!($($pattern)|+ $(if $guard)?),
                    $crate::option::Option::None
                );
            }
        }
    },
    ($left:expr, $(|)? $( $pattern:pat_param )|+ $( if $guard: expr )?, $($arg:tt)+) => {
        match $left {
            $( $pattern )|+ $( if $guard )? => {}
            ref left_val => {
                $crate::panicking::assert_matches_failed(
                    left_val,
                    $crate::stringify!($($pattern)|+ $(if $guard)?),
                    $crate::option::Option::Some($crate::format_args!($($arg)+))
                );
            }
        }
    },
}

/// 根據 `cfg` 謂詞在編譯時選取程式碼。
///
/// 此巨集在編譯時評估一系列 `cfg` 謂詞，選取第一個為真的謂詞，
/// 並輸出由該謂詞保護的程式碼。由其他謂詞保護的程式碼不會被輸出。
///
/// 可選的尾端 `_` 萬用字元可用於指定備選方案。若所有謂詞均不為真，
/// 則會輸出 [`compile_error`]。
///
/// # Example
///
/// ```
/// #![feature(cfg_select)]
///
/// cfg_select! {
///     unix => {
///         fn foo() { /* unix specific functionality */ }
///     }
///     target_pointer_width = "32" => {
///         fn foo() { /* non-unix, 32-bit functionality */ }
///     }
///     _ => {
///         fn foo() { /* fallback implementation */ }
///     }
/// }
/// ```
///
/// `cfg_select!` 巨集也可以在表達式位置使用，右手邊可帶或不帶大括號：
///
/// ```
/// #![feature(cfg_select)]
///
/// let _some_string = cfg_select! {
///     unix => "With great power comes great electricity bills",
///     _ => { "Behind every successful diet is an unwatched pizza" }
/// };
/// ```
#[unstable(feature = "cfg_select", issue = "115585")]
#[rustc_diagnostic_item = "cfg_select"]
#[rustc_builtin_macro]
pub macro cfg_select($($tt:tt)*) {
    /* compiler built-in */
}

/// 在執行時斷言布林表達式為 `true`。
///
/// 若提供的表達式在執行時無法被評估為 `true`，將會呼叫 [`panic!`] 巨集。
///
/// 與 [`assert!`] 相同，此巨集也有第二種版本，可提供自訂 panic 訊息。
///
/// # Uses
///
/// 與 [`assert!`] 不同，`debug_assert!` 陳述式預設僅在未最佳化的版本中啟用。
/// 最佳化版本不會執行 `debug_assert!` 陳述式，除非向編譯器傳入
/// `-C debug-assertions`。這使得 `debug_assert!` 適合用於代價過高而不適合
/// 出現在發布版本、但在開發期間可能有幫助的檢查。展開 `debug_assert!` 的結果
/// 永遠都會進行型別檢查。
///
/// 未檢查的斷言允許處於不一致狀態的程式繼續執行，這可能產生意外後果，
/// 但只要此情況僅發生在安全程式碼中，就不會引入不安全性。然而，斷言的效能
/// 成本通常無法量化。因此，只鼓勵在充分剖析效能後才以 `debug_assert!` 取代
/// [`assert!`]，更重要的是，僅限在安全程式碼中！
///
/// # Examples
///
/// ```
/// // the panic message for these assertions is the stringified value of the
/// // expression given.
/// debug_assert!(true);
///
/// fn some_expensive_computation() -> bool {
///     // Some expensive computation here
///     true
/// }
/// debug_assert!(some_expensive_computation());
///
/// // assert with a custom message
/// let x = true;
/// debug_assert!(x, "x wasn't true!");
///
/// let a = 3; let b = 27;
/// debug_assert!(a + b == 30, "a = {}, b = {}", a, b);
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "debug_assert_macro"]
#[allow_internal_unstable(edition_panic)]
macro_rules! debug_assert {
    ($($arg:tt)*) => {
        if $crate::cfg!(debug_assertions) {
            $crate::assert!($($arg)*);
        }
    };
}

/// 斷言兩個表達式彼此相等。
///
/// 發生 panic 時，此巨集會以偵錯表示法印出表達式的值。
///
/// 與 [`assert_eq!`] 不同，`debug_assert_eq!` 陳述式預設僅在未最佳化的版本中啟用。
/// 最佳化版本不會執行 `debug_assert_eq!` 陳述式，除非向編譯器傳入
/// `-C debug-assertions`。這使得 `debug_assert_eq!` 適合用於代價過高而不適合
/// 出現在發布版本、但在開發期間可能有幫助的檢查。展開 `debug_assert_eq!` 的結果
/// 永遠都會進行型別檢查。
///
/// # Examples
///
/// ```
/// let a = 3;
/// let b = 1 + 2;
/// debug_assert_eq!(a, b);
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "debug_assert_eq_macro"]
macro_rules! debug_assert_eq {
    ($($arg:tt)*) => {
        if $crate::cfg!(debug_assertions) {
            $crate::assert_eq!($($arg)*);
        }
    };
}

/// 斷言兩個表達式彼此不相等。
///
/// 發生 panic 時，此巨集會以偵錯表示法印出表達式的值。
///
/// 與 [`assert_ne!`] 不同，`debug_assert_ne!` 陳述式預設僅在未最佳化的版本中啟用。
/// 最佳化版本不會執行 `debug_assert_ne!` 陳述式，除非向編譯器傳入
/// `-C debug-assertions`。這使得 `debug_assert_ne!` 適合用於代價過高而不適合
/// 出現在發布版本、但在開發期間可能有幫助的檢查。展開 `debug_assert_ne!` 的結果
/// 永遠都會進行型別檢查。
///
/// # Examples
///
/// ```
/// let a = 3;
/// let b = 2;
/// debug_assert_ne!(a, b);
/// ```
#[macro_export]
#[stable(feature = "assert_ne", since = "1.13.0")]
#[rustc_diagnostic_item = "debug_assert_ne_macro"]
macro_rules! debug_assert_ne {
    ($($arg:tt)*) => {
        if $crate::cfg!(debug_assertions) {
            $crate::assert_ne!($($arg)*);
        }
    };
}

/// 斷言表達式符合所提供的模式。
///
/// 此巨集通常優於 `debug_assert!(matches!(value, pattern))`，因為它可以印出
/// 不符合預期的實際值的偵錯表示法。相較之下，使用 [`debug_assert!`] 只會印出
/// 不符合預期，但不會說明原因。
///
/// 模式語法與匹配分支和 `matches!` 巨集中的完全相同。可選的 if 守衛
/// 可用於新增對匹配值必須為真的額外檢查，否則此巨集會 panic。
///
/// 發生 panic 時，此巨集會以偵錯表示法印出表達式的值。
///
/// 與 [`assert!`] 相同，此巨集有第二種形式，可提供自訂 panic 訊息。
///
/// 與 [`assert_matches!`] 不同，`debug_assert_matches!` 陳述式預設僅在未最佳化的版本
/// 中啟用。最佳化版本不會執行 `debug_assert_matches!` 陳述式，除非向編譯器傳入
/// `-C debug-assertions`。這使得 `debug_assert_matches!` 適合用於代價過高而不適合
/// 出現在發布版本、但在開發期間可能有幫助的檢查。展開 `debug_assert_matches!` 的結果
/// 永遠都會進行型別檢查。
///
/// # Examples
///
/// ```
/// #![feature(assert_matches)]
///
/// use std::assert_matches::debug_assert_matches;
///
/// let a = Some(345);
/// let b = Some(56);
/// debug_assert_matches!(a, Some(_));
/// debug_assert_matches!(b, Some(_));
///
/// debug_assert_matches!(a, Some(345));
/// debug_assert_matches!(a, Some(345) | None);
///
/// // debug_assert_matches!(a, None); // panics
/// // debug_assert_matches!(b, Some(345)); // panics
/// // debug_assert_matches!(b, Some(345) | None); // panics
///
/// debug_assert_matches!(a, Some(x) if x > 100);
/// // debug_assert_matches!(a, Some(x) if x < 100); // panics
/// ```
#[unstable(feature = "assert_matches", issue = "82775")]
#[allow_internal_unstable(assert_matches)]
#[rustc_macro_transparency = "semiopaque"]
pub macro debug_assert_matches($($arg:tt)*) {
    if $crate::cfg!(debug_assertions) {
        $crate::assert_matches::assert_matches!($($arg)*);
    }
}

/// 回傳給定表達式是否符合所提供的模式。
///
/// 模式語法與匹配分支中的完全相同。可選的 if 守衛可用於新增對匹配值
/// 必須為真的額外檢查，否則此巨集將回傳 `false`。
///
/// 在測試值是否符合某個模式時，通常優先使用 [`assert_matches!`]，
/// 因為它會在斷言失敗時印出值的偵錯表示法。
///
/// # Examples
///
/// ```
/// let foo = 'f';
/// assert!(matches!(foo, 'A'..='Z' | 'a'..='z'));
///
/// let bar = Some(4);
/// assert!(matches!(bar, Some(x) if x > 2));
/// ```
#[macro_export]
#[stable(feature = "matches_macro", since = "1.42.0")]
#[rustc_diagnostic_item = "matches_macro"]
#[allow_internal_unstable(non_exhaustive_omitted_patterns_lint, stmt_expr_attributes)]
macro_rules! matches {
    ($expression:expr, $pattern:pat $(if $guard:expr)? $(,)?) => {
        #[allow(non_exhaustive_omitted_patterns)]
        match $expression {
            $pattern $(if $guard)? => true,
            _ => false
        }
    };
}

/// 解包一個結果，或傳播其錯誤。
///
/// [`?` 運算子][propagating-errors] 的新增是為了取代 `try!`，
/// 應優先使用之。此外，`try` 在 Rust 2018 中是保留字，
/// 若必須使用，需採用[原始識別碼語法][ris]：`r#try`。
///
/// [propagating-errors]: https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator
/// [ris]: https://doc.rust-lang.org/nightly/rust-by-example/compatibility/raw_identifiers.html
///
/// `try!` 匹配給定的 [`Result`]。若為 `Ok` 變體，表達式的值為
/// 被包裝的值。
///
/// 若為 `Err` 變體，則取出內部錯誤。`try!` 接著使用 `From` 進行轉換。
/// 這提供了從特定錯誤到更通用錯誤的自動轉換。產生的錯誤隨後立即被回傳。
///
/// 由於提前回傳，`try!` 只能在回傳 [`Result`] 的函式中使用。
///
/// # Examples
///
/// ```
/// use std::io;
/// use std::fs::File;
/// use std::io::prelude::*;
///
/// enum MyError {
///     FileWriteError
/// }
///
/// impl From<io::Error> for MyError {
///     fn from(e: io::Error) -> MyError {
///         MyError::FileWriteError
///     }
/// }
///
/// // The preferred method of quick returning Errors
/// fn write_to_file_question() -> Result<(), MyError> {
///     let mut file = File::create("my_best_friends.txt")?;
///     file.write_all(b"This is a list of my best friends.")?;
///     Ok(())
/// }
///
/// // The previous method of quick returning Errors
/// fn write_to_file_using_try() -> Result<(), MyError> {
///     let mut file = r#try!(File::create("my_best_friends.txt"));
///     r#try!(file.write_all(b"This is a list of my best friends."));
///     Ok(())
/// }
///
/// // This is equivalent to:
/// fn write_to_file_using_match() -> Result<(), MyError> {
///     let mut file = r#try!(File::create("my_best_friends.txt"));
///     match file.write_all(b"This is a list of my best friends.") {
///         Ok(v) => v,
///         Err(e) => return Err(From::from(e)),
///     }
///     Ok(())
/// }
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "1.39.0", note = "use the `?` operator instead")]
#[doc(alias = "?")]
macro_rules! r#try {
    ($expr:expr $(,)?) => {
        match $expr {
            $crate::result::Result::Ok(val) => val,
            $crate::result::Result::Err(err) => {
                return $crate::result::Result::Err($crate::convert::From::from(err));
            }
        }
    };
}

/// 將格式化資料寫入緩衝區。
///
/// 此巨集接受一個「writer」、一個格式字串以及一串參數。參數將根據
/// 指定的格式字串進行格式化，結果將傳遞給 writer。writer 可以是任何
/// 具有 `write_fmt` 方法的值；通常來自 [`fmt::Write`] 或 [`io::Write`]
/// 特徵的實作。此巨集回傳 `write_fmt` 方法所回傳的任何值；通常是
/// [`fmt::Result`] 或 [`io::Result`]。
///
/// 有關格式字串語法的更多資訊，請參閱 [`std::fmt`]。
///
/// [`std::fmt`]: ../std/fmt/index.html
/// [`fmt::Write`]: crate::fmt::Write
/// [`io::Write`]: ../std/io/trait.Write.html
/// [`fmt::Result`]: crate::fmt::Result
/// [`io::Result`]: ../std/io/type.Result.html
///
/// # Examples
///
/// ```
/// use std::io::Write;
///
/// fn main() -> std::io::Result<()> {
///     let mut w = Vec::new();
///     write!(&mut w, "test")?;
///     write!(&mut w, "formatted {}", "arguments")?;
///
///     assert_eq!(w, b"testformatted arguments");
///     Ok(())
/// }
/// ```
///
/// 模組可以同時匯入 `std::fmt::Write` 和 `std::io::Write`，並在實作
/// 任一特徵的物件上呼叫 `write!`，因為物件通常不會同時實作兩者。
/// 但模組必須避免特徵名稱衝突，例如將它們匯入為 `_` 或重新命名：
///
/// ```
/// use std::fmt::Write as _;
/// use std::io::Write as _;
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let mut s = String::new();
///     let mut v = Vec::new();
///
///     write!(&mut s, "{} {}", "abc", 123)?; // uses fmt::Write::write_fmt
///     write!(&mut v, "s = {:?}", s)?; // uses io::Write::write_fmt
///     assert_eq!(v, b"s = \"abc 123\"");
///     Ok(())
/// }
/// ```
///
/// 若還需要特徵名稱本身，例如在型別上實作一個或兩個特徵，
/// 請匯入包含的模組，然後加上前綴來命名它們：
///
/// ```
/// # #![allow(unused_imports)]
/// use std::fmt::{self, Write as _};
/// use std::io::{self, Write as _};
///
/// struct Example;
///
/// impl fmt::Write for Example {
///     fn write_str(&mut self, _s: &str) -> core::fmt::Result {
///          unimplemented!();
///     }
/// }
/// ```
///
/// 注意：此巨集也可以在 `no_std` 環境中使用。
/// 在 `no_std` 環境中，您需要負責元件的實作細節。
///
/// ```no_run
/// use core::fmt::Write;
///
/// struct Example;
///
/// impl Write for Example {
///     fn write_str(&mut self, _s: &str) -> core::fmt::Result {
///          unimplemented!();
///     }
/// }
///
/// let mut m = Example{};
/// write!(&mut m, "Hello World").expect("Not written");
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "write_macro"]
macro_rules! write {
    ($dst:expr, $($arg:tt)*) => {
        $dst.write_fmt($crate::format_args!($($arg)*))
    };
}

/// 將格式化資料寫入緩衝區，並在末尾附加換行符。
///
/// 在所有平台上，換行符僅為換行字元（`\n`/`U+000A`）
/// （不包含額外的歸位字元（`\r`/`U+000D`））。
///
/// 更多資訊請參閱 [`write!`]。有關格式字串語法的資訊，請參閱
/// [`std::fmt`]。
///
/// [`std::fmt`]: ../std/fmt/index.html
///
/// # Examples
///
/// ```
/// use std::io::{Write, Result};
///
/// fn main() -> Result<()> {
///     let mut w = Vec::new();
///     writeln!(&mut w)?;
///     writeln!(&mut w, "test")?;
///     writeln!(&mut w, "formatted {}", "arguments")?;
///
///     assert_eq!(&w[..], "\ntest\nformatted arguments\n".as_bytes());
///     Ok(())
/// }
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "writeln_macro"]
#[allow_internal_unstable(format_args_nl)]
macro_rules! writeln {
    ($dst:expr $(,)?) => {
        $crate::write!($dst, "\n")
    };
    ($dst:expr, $($arg:tt)*) => {
        $dst.write_fmt($crate::format_args_nl!($($arg)*))
    };
}

/// 表示不可到達的程式碼。
///
/// 這在編譯器無法確定某些程式碼不可到達時非常有用。例如：
///
/// * 含有守衛條件的匹配分支。
/// * 動態終止的迴圈。
/// * 動態終止的迭代器。
///
/// 若「程式碼不可到達」的判斷被證明是錯誤的，程式將立即以 [`panic!`] 終止。
///
/// 此巨集的不安全版本是 [`unreachable_unchecked`] 函式，若程式碼被到達，
/// 將導致未定義行為。
///
/// [`unreachable_unchecked`]: crate::hint::unreachable_unchecked
///
/// # Panics
///
/// 此巨集總是會 [`panic!`]，因為 `unreachable!` 只是 `panic!` 的簡寫，
/// 帶有固定的特定訊息。
///
/// 與 `panic!` 相同，此巨集有第二種形式可顯示自訂值。
///
/// # Examples
///
/// 匹配分支：
///
/// ```
/// # #[allow(dead_code)]
/// fn foo(x: Option<i32>) {
///     match x {
///         Some(n) if n >= 0 => println!("Some(Non-negative)"),
///         Some(n) if n <  0 => println!("Some(Negative)"),
///         Some(_)           => unreachable!(), // compile error if commented out
///         None              => println!("None")
///     }
/// }
/// ```
///
/// 迭代器：
///
/// ```
/// # #[allow(dead_code)]
/// fn divide_by_three(x: u32) -> u32 { // one of the poorest implementations of x/3
///     for i in 0.. {
///         if 3*i < i { panic!("u32 overflow"); }
///         if x < 3*i { return i-1; }
///     }
///     unreachable!("The loop should always return");
/// }
/// ```
#[macro_export]
#[rustc_builtin_macro(unreachable)]
#[allow_internal_unstable(edition_panic)]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "unreachable_macro"]
macro_rules! unreachable {
    // Expands to either `$crate::panic::unreachable_2015` or `$crate::panic::unreachable_2021`
    // depending on the edition of the caller.
    ($($arg:tt)*) => {
        /* compiler built-in */
    };
}

/// 以「not implemented」訊息 panic 來表示未實作的程式碼。
///
/// 這允許您的程式碼通過型別檢查，當您在原型開發或實作一個需要多個方法
/// 但並非全部都打算使用的特徵時非常有用。
///
/// `unimplemented!` 與 [`todo!`] 的差異在於：`todo!` 傳達了稍後實作
/// 此功能的意圖，訊息為「not yet implemented」；而 `unimplemented!`
/// 不作此宣稱，其訊息為「not implemented」。
///
/// 此外，某些 IDE 會標記 `todo!`。
///
/// # Panics
///
/// 此巨集總是會 [`panic!`]，因為 `unimplemented!` 只是 `panic!` 的簡寫，
/// 帶有固定的特定訊息。
///
/// 與 `panic!` 相同，此巨集有第二種形式可顯示自訂值。
///
/// [`todo!`]: crate::todo
///
/// # Examples
///
/// 假設我們有一個特徵 `Foo`：
///
/// ```
/// trait Foo {
///     fn bar(&self) -> u8;
///     fn baz(&self);
///     fn qux(&self) -> Result<u64, ()>;
/// }
/// ```
///
/// 我們想為 'MyStruct' 實作 `Foo`，但由於某些原因，只有實作 `bar()` 函式
/// 才有意義。`baz()` 和 `qux()` 仍然需要在我們的 `Foo` 實作中定義，
/// 但我們可以在其定義中使用 `unimplemented!` 以允許程式碼編譯。
///
/// 若到達未實作的方法，我們仍然希望程式停止執行。
///
/// ```
/// # trait Foo {
/// #     fn bar(&self) -> u8;
/// #     fn baz(&self);
/// #     fn qux(&self) -> Result<u64, ()>;
/// # }
/// struct MyStruct;
///
/// impl Foo for MyStruct {
///     fn bar(&self) -> u8 {
///         1 + 1
///     }
///
///     fn baz(&self) {
///         // It makes no sense to `baz` a `MyStruct`, so we have no logic here
///         // at all.
///         // This will display "thread 'main' panicked at 'not implemented'".
///         unimplemented!();
///     }
///
///     fn qux(&self) -> Result<u64, ()> {
///         // We have some logic here,
///         // We can add a message to unimplemented! to display our omission.
///         // This will display:
///         // "thread 'main' panicked at 'not implemented: MyStruct isn't quxable'".
///         unimplemented!("MyStruct isn't quxable");
///     }
/// }
///
/// fn main() {
///     let s = MyStruct;
///     s.bar();
/// }
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "unimplemented_macro"]
#[allow_internal_unstable(panic_internals)]
macro_rules! unimplemented {
    () => {
        $crate::panicking::panic("not implemented")
    };
    ($($arg:tt)+) => {
        $crate::panic!("not implemented: {}", $crate::format_args!($($arg)+))
    };
}

/// 表示未完成的程式碼。
///
/// 當您在原型開發並只需要一個佔位符讓程式碼通過型別分析時，這非常有用。
///
/// [`unimplemented!`] 與 `todo!` 的差異在於：`todo!` 傳達了稍後實作
/// 此功能的意圖，訊息為「not yet implemented」；而 `unimplemented!`
/// 不作此宣稱，其訊息為「not implemented」。
///
/// 此外，某些 IDE 會標記 `todo!`。
///
/// # Panics
///
/// 此巨集總是會 [`panic!`]，因為 `todo!` 只是 `panic!` 的簡寫，
/// 帶有固定的特定訊息。
///
/// 與 `panic!` 相同，此巨集有第二種形式可顯示自訂值。
///
/// # Examples
///
/// 以下是一個正在開發中的程式碼範例。我們有一個特徵 `Foo`：
///
/// ```
/// trait Foo {
///     fn bar(&self) -> u8;
///     fn baz(&self);
///     fn qux(&self) -> Result<u64, ()>;
/// }
/// ```
///
/// 我們想在某個型別上實作 `Foo`，但也想先只處理 `bar()`。為了讓程式碼能夠
/// 編譯，我們需要實作 `baz()` 和 `qux()`，所以可以使用 `todo!`：
///
/// ```
/// # trait Foo {
/// #     fn bar(&self) -> u8;
/// #     fn baz(&self);
/// #     fn qux(&self) -> Result<u64, ()>;
/// # }
/// struct MyStruct;
///
/// impl Foo for MyStruct {
///     fn bar(&self) -> u8 {
///         1 + 1
///     }
///
///     fn baz(&self) {
///         // Let's not worry about implementing baz() for now
///         todo!();
///     }
///
///     fn qux(&self) -> Result<u64, ()> {
///         // We can add a message to todo! to display our omission.
///         // This will display:
///         // "thread 'main' panicked at 'not yet implemented: MyStruct is not yet quxable'".
///         todo!("MyStruct is not yet quxable");
///     }
/// }
///
/// fn main() {
///     let s = MyStruct;
///     s.bar();
///
///     // We aren't even using baz() or qux(), so this is fine.
/// }
/// ```
#[macro_export]
#[stable(feature = "todo_macro", since = "1.40.0")]
#[rustc_diagnostic_item = "todo_macro"]
#[allow_internal_unstable(panic_internals)]
macro_rules! todo {
    () => {
        $crate::panicking::panic("not yet implemented")
    };
    ($($arg:tt)+) => {
        $crate::panic!("not yet implemented: {}", $crate::format_args!($($arg)+))
    };
}

/// 內建巨集的定義。
///
/// 大多數巨集屬性（穩定性、可見性等）取自這裡的原始碼，
/// 但將巨集輸入轉換為輸出的展開函式除外，
/// 那些函式由編譯器提供。
pub(crate) mod builtin {

    /// 在遇到時使編譯失敗，並顯示給定的錯誤訊息。
    ///
    /// 當 crate 使用條件式編譯策略，以便為錯誤條件提供更好的錯誤訊息時，
    /// 應使用此巨集。它是 [`panic!`] 的編譯器層級形式，但在*編譯*時而非
    /// *執行時*輸出錯誤。
    ///
    /// # Examples
    ///
    /// 以下是兩個這樣的範例：巨集和 `#[cfg]` 環境。
    ///
    /// 若巨集傳入無效值，則輸出更好的編譯器錯誤。若沒有最後的分支，
    /// 編譯器仍然會輸出錯誤，但錯誤訊息不會提及兩個有效值。
    ///
    /// ```compile_fail
    /// macro_rules! give_me_foo_or_bar {
    ///     (foo) => {};
    ///     (bar) => {};
    ///     ($x:ident) => {
    ///         compile_error!("This macro only accepts `foo` or `bar`");
    ///     }
    /// }
    ///
    /// give_me_foo_or_bar!(neither);
    /// // ^ will fail at compile time with message "This macro only accepts `foo` or `bar`"
    /// ```
    ///
    /// 若某些功能不可用，則輸出編譯器錯誤。
    ///
    /// ```compile_fail
    /// #[cfg(not(any(feature = "foo", feature = "bar")))]
    /// compile_error!("Either feature \"foo\" or \"bar\" must be enabled for this crate.");
    /// ```
    #[stable(feature = "compile_error_macro", since = "1.20.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! compile_error {
        ($msg:expr $(,)?) => {{ /* compiler built-in */ }};
    }

    /// 為其他字串格式化巨集建構參數。
    ///
    /// 此巨集透過取得一個包含 `{}` 的格式字串字面量（每個額外參數對應一個）
    /// 來運作。`format_args!` 準備額外的參數以確保輸出可以被解讀為字串，
    /// 並將參數規範化為單一型別。任何實作 [`Display`] 特徵的值都可以傳入
    /// `format_args!`，任何 [`Debug`] 實作也可以傳入格式字串中的 `{:?}`。
    ///
    /// 此巨集產生一個 [`fmt::Arguments`] 型別的值。此值可以傳遞給 [`std::fmt`]
    /// 中的巨集以執行有用的重定向。所有其他格式化巨集（[`format!`]、
    /// [`write!`]、[`println!`] 等）都透過此巨集代理。`format_args!` 與其衍生
    /// 巨集不同，它避免了堆積記憶體分配。
    ///
    /// 您可以在 `Debug` 和 `Display` 上下文中使用 `format_args!` 回傳的
    /// [`fmt::Arguments`] 值，如下所示。範例也展示了 `Debug` 和 `Display` 的
    /// 格式化結果相同：即 `format_args!` 中插值的格式字串。
    ///
    /// ```rust
    /// let args = format_args!("{} foo {:?}", 1, 2);
    /// let debug = format!("{args:?}");
    /// let display = format!("{args}");
    /// assert_eq!("1 foo 2", display);
    /// assert_eq!(display, debug);
    /// ```
    ///
    /// 有關巨集參數語法和進一步資訊，請參閱
    /// [`std::fmt` 中的格式化文件](../std/fmt/index.html)。
    ///
    /// [`Display`]: crate::fmt::Display
    /// [`Debug`]: crate::fmt::Debug
    /// [`fmt::Arguments`]: crate::fmt::Arguments
    /// [`std::fmt`]: ../std/fmt/index.html
    /// [`format!`]: ../std/macro.format.html
    /// [`println!`]: ../std/macro.println.html
    ///
    /// # Examples
    ///
    /// ```
    /// use std::fmt;
    ///
    /// let s = fmt::format(format_args!("hello {}", "world"));
    /// assert_eq!(s, format!("hello {}", "world"));
    /// ```
    ///
    /// # Argument lifetimes
    ///
    /// 除非未使用任何格式化參數，否則產生的 `fmt::Arguments` 值會借用臨時值。
    /// 為了允許儲存以供後續使用，當 `format_args!` 出現在 `let` 陳述式的初始化
    /// 表達式中時，參數的生命週期以及它們借用的臨時值的生命週期可以[延長][extended]。
    /// 用於確定臨時值生命週期何時延長的語法規則記錄在[參考手冊][Reference]中。
    ///
    /// [extended]: ../reference/destructors.html#temporary-lifetime-extension
    /// [Reference]: ../reference/destructors.html#extending-based-on-expressions
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "format_args_macro"]
    #[allow_internal_unsafe]
    #[allow_internal_unstable(fmt_internals, fmt_arguments_from_str)]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! format_args {
        ($fmt:expr) => {{ /* compiler built-in */ }};
        ($fmt:expr, $($args:tt)*) => {{ /* compiler built-in */ }};
    }

    /// 與 [`format_args`] 相同，但可在某些 const 上下文中使用。
    ///
    /// 此巨集由 `const_panic` 功能的 panic 巨集使用。
    ///
    /// 一旦 `format_args` 被允許在 const 上下文中使用，此巨集將被移除。
    #[unstable(feature = "const_format_args", issue = "none")]
    #[allow_internal_unstable(fmt_internals, fmt_arguments_from_str)]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! const_format_args {
        ($fmt:expr) => {{ /* compiler built-in */ }};
        ($fmt:expr, $($args:tt)*) => {{ /* compiler built-in */ }};
    }

    /// 與 [`format_args`] 相同，但在末尾加上換行符。
    #[unstable(
        feature = "format_args_nl",
        issue = "none",
        reason = "`format_args_nl` is only for internal \
                  language use and is subject to change"
    )]
    #[allow_internal_unstable(fmt_internals, fmt_arguments_from_str)]
    #[rustc_builtin_macro]
    #[doc(hidden)]
    #[macro_export]
    macro_rules! format_args_nl {
        ($fmt:expr) => {{ /* compiler built-in */ }};
        ($fmt:expr, $($args:tt)*) => {{ /* compiler built-in */ }};
    }

    /// 在編譯時檢視環境變數。
    ///
    /// 此巨集將展開為在編譯時所指定環境變數的值，產生一個 `&'static str`
    /// 型別的表達式。若想在執行時讀取值，請使用 [`std::env::var`]。
    ///
    /// [`std::env::var`]: ../std/env/fn.var.html
    ///
    /// 若環境變數未定義，將輸出編譯錯誤。若不想輸出編譯錯誤，
    /// 請改用 [`option_env!`] 巨集。若環境變數不是有效的 Unicode 字串，
    /// 也會輸出編譯錯誤。
    ///
    /// # Examples
    ///
    /// ```
    /// let path: &'static str = env!("PATH");
    /// println!("the $PATH variable at the time of compiling was: {path}");
    /// ```
    ///
    /// 您可以透過傳入字串作為第二個參數來自訂錯誤訊息：
    ///
    /// ```compile_fail
    /// let doc: &'static str = env!("documentation", "what's that?!");
    /// ```
    ///
    /// 若 `documentation` 環境變數未定義，您將收到以下錯誤：
    ///
    /// ```text
    /// error: what's that?!
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    #[rustc_diagnostic_item = "env_macro"] // useful for external lints
    macro_rules! env {
        ($name:expr $(,)?) => {{ /* compiler built-in */ }};
        ($name:expr, $error_msg:expr $(,)?) => {{ /* compiler built-in */ }};
    }

    /// 在編譯時可選地檢視環境變數。
    ///
    /// 若在編譯時存在指定的環境變數，此巨集將展開為 `Option<&'static str>` 型別
    /// 的表達式，其值為環境變數值的 `Some`（若環境變數不是有效的 Unicode 字串，
    /// 將輸出編譯錯誤）。若環境變數不存在，則展開為 `None`。有關此型別的更多
    /// 資訊，請參閱 [`Option<T>`][Option]。若想在執行時讀取值，請使用
    /// [`std::env::var`]。
    ///
    /// [`std::env::var`]: ../std/env/fn.var.html
    ///
    /// 使用此巨集時，只有在環境變數存在且不是有效的 Unicode 字串時才會輸出
    /// 編譯時錯誤。若還要在環境變數不存在時輸出編譯錯誤，請改用 [`env!`] 巨集。
    ///
    /// # Examples
    ///
    /// ```
    /// let key: Option<&'static str> = option_env!("SECRET_KEY");
    /// println!("the secret key might be: {key:?}");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    #[rustc_diagnostic_item = "option_env_macro"] // useful for external lints
    macro_rules! option_env {
        ($name:expr $(,)?) => {{ /* compiler built-in */ }};
    }

    /// 將字面量串接成位元組切片。
    ///
    /// 此巨集取得任意數量的以逗號分隔的字面量，並將它們全部串接成一個，
    /// 產生 `&[u8; _]` 型別的表達式，代表所有字面量從左到右串接的結果。
    /// 傳入的字面量可以是以下任意組合：
    ///
    /// - 位元組字面量（`b'r'`）
    /// - 位元組字串（`b"Rust"`）
    /// - 位元組/數字陣列（`[b'A', 66, b'C']`）
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(concat_bytes)]
    ///
    /// # fn main() {
    /// let s: &[u8; 6] = concat_bytes!(b'A', b"BC", [68, b'E', 70]);
    /// assert_eq!(s, b"ABCDEF");
    /// # }
    /// ```
    #[unstable(feature = "concat_bytes", issue = "87555")]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! concat_bytes {
        ($($e:literal),+ $(,)?) => {{ /* compiler built-in */ }};
    }

    /// 將字面量串接成靜態字串切片。
    ///
    /// 此巨集取得任意數量的以逗號分隔的字面量，產生 `&'static str` 型別的
    /// 表達式，代表所有字面量從左到右串接的結果。
    ///
    /// 整數和浮點數字面量會被[字串化](core::stringify)後才進行串接。
    ///
    /// # Examples
    ///
    /// ```
    /// let s = concat!("test", 10, 'b', true);
    /// assert_eq!(s, "test10btrue");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[rustc_diagnostic_item = "macro_concat"]
    #[macro_export]
    macro_rules! concat {
        ($($e:expr),* $(,)?) => {{ /* compiler built-in */ }};
    }

    /// 展開為呼叫它的行號。
    ///
    /// 與 [`column!`] 和 [`file!`] 一起，這些巨集為開發者提供關於原始碼中
    /// 位置的偵錯資訊。
    ///
    /// 展開的表達式型別為 `u32`，從 1 開始計數，因此每個檔案中的第一行
    /// 評估為 1，第二行為 2，以此類推。這與常見編譯器或流行編輯器的錯誤訊息一致。
    /// 回傳的行號*不一定*是 `line!` 呼叫本身的行，而是最終呼叫 `line!` 巨集的
    /// 第一個巨集呼叫所在的行。
    ///
    /// # Examples
    ///
    /// ```
    /// let current_line = line!();
    /// println!("defined on line: {current_line}");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! line {
        () => {
            /* compiler built-in */
        };
    }

    /// 展開為呼叫它的欄號。
    ///
    /// 與 [`line!`] 和 [`file!`] 一起，這些巨集為開發者提供關於原始碼中
    /// 位置的偵錯資訊。
    ///
    /// 展開的表達式型別為 `u32`，從 1 開始計數，因此每行的第一欄評估為 1，
    /// 第二欄為 2，以此類推。這與常見編譯器或流行編輯器的錯誤訊息一致。
    /// 回傳的欄號*不一定*是 `column!` 呼叫本身的欄，而是最終呼叫 `column!`
    /// 巨集的第一個巨集呼叫所在的欄。
    ///
    /// # Examples
    ///
    /// ```
    /// let current_col = column!();
    /// println!("defined on column: {current_col}");
    /// ```
    ///
    /// `column!` 計算 Unicode 碼位，而非位元組或字素。因此，前兩次呼叫
    /// 回傳相同的值，但第三次不同。
    ///
    /// ```
    /// let a = ("foobar", column!()).1;
    /// let b = ("人之初性本善", column!()).1;
    /// let c = ("f̅o̅o̅b̅a̅r̅", column!()).1; // Uses combining overline (U+0305)
    ///
    /// assert_eq!(a, b);
    /// assert_ne!(b, c);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! column {
        () => {
            /* compiler built-in */
        };
    }

    /// 展開為呼叫它的檔案名稱。
    ///
    /// 與 [`line!`] 和 [`column!`] 一起，這些巨集為開發者提供關於原始碼中
    /// 位置的偵錯資訊。
    ///
    /// 展開的表達式型別為 `&'static str`，回傳的檔案不是 `file!` 巨集本身的
    /// 呼叫位置，而是最終呼叫 `file!` 巨集的第一個巨集呼叫所在位置。
    ///
    /// 檔案名稱由傳入 Rust 編譯器的 crate 根目錄原始碼路徑衍生而來，以及
    /// 編譯器從 crate 根目錄到包含 `file!` 的模組所經過的路徑序列，並受傳入
    /// Rust 編譯器的任何旗標影響（例如 `--remap-path-prefix`）。若 crate 的
    /// 原始碼路徑是相對路徑，初始基礎目錄將是 Rust 編譯器的工作目錄。例如，
    /// 若傳入編譯器的原始碼路徑是 `./src/lib.rs`，其中有一個 `mod foo;`，
    /// 原始碼路徑為 `src/foo/mod.rs`，則在 `mod foo;` 中呼叫 `file!` 將
    /// 回傳 `./src/foo/mod.rs`。
    ///
    /// 未來的編譯器選項可能會進一步改變 `file!` 的行為，包括可能使其完全為空。
    /// 依賴 `file!` 產生可開啟檔案路徑的程式碼（例如測試函式庫）將與此類選項
    /// 不相容，可能需要建議不使用這些選項。
    ///
    /// # Examples
    ///
    /// ```
    /// let this_file = file!();
    /// println!("defined in file: {this_file}");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! file {
        () => {
            /* compiler built-in */
        };
    }

    /// 將其參數字串化。
    ///
    /// 此巨集將產生 `&'static str` 型別的表達式，代表傳入巨集的所有記號
    /// 的字串化結果。對巨集呼叫本身的語法沒有任何限制。
    ///
    /// 注意，輸入記號的展開結果在未來可能會改變。若您依賴此輸出，請謹慎行事。
    ///
    /// # Examples
    ///
    /// ```
    /// let one_plus_one = stringify!(1 + 1);
    /// assert_eq!(one_plus_one, "1 + 1");
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! stringify {
        ($($t:tt)*) => {
            /* compiler built-in */
        };
    }

    /// 以字串形式包含 UTF-8 編碼的檔案。
    ///
    /// 檔案相對於當前檔案的位置尋找（類似模組的查找方式）。提供的路徑在
    /// 編譯時以平台特定的方式解讀。因此，例如，使用包含反斜線 `\` 的
    /// Windows 路徑的呼叫在 Unix 上無法正確編譯。
    ///
    /// 此巨集將產生 `&'static str` 型別的表達式，代表檔案的內容。
    ///
    /// # Examples
    ///
    /// Assume there are two files in the same directory with the following
    /// contents:
    ///
    /// File 'spanish.in':
    ///
    /// ```text
    /// adiós
    /// ```
    ///
    /// File 'main.rs':
    ///
    /// ```ignore (cannot-doctest-external-file-dependency)
    /// fn main() {
    ///     let my_str = include_str!("spanish.in");
    ///     assert_eq!(my_str, "adiós\n");
    ///     print!("{my_str}");
    /// }
    /// ```
    ///
    /// Compiling 'main.rs' and running the resulting binary will print "adiós".
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    #[rustc_diagnostic_item = "include_str_macro"]
    macro_rules! include_str {
        ($file:expr $(,)?) => {{ /* compiler built-in */ }};
    }

    /// 以位元組陣列的參考形式包含檔案。
    ///
    /// 檔案相對於當前檔案的位置尋找（類似模組的查找方式）。提供的路徑在
    /// 編譯時以平台特定的方式解讀。因此，例如，使用包含反斜線 `\` 的
    /// Windows 路徑的呼叫在 Unix 上無法正確編譯。
    ///
    /// 此巨集將產生 `&'static [u8; N]` 型別的表達式，代表檔案的內容。
    ///
    /// # Examples
    ///
    /// Assume there are two files in the same directory with the following
    /// contents:
    ///
    /// File 'spanish.in':
    ///
    /// ```text
    /// adiós
    /// ```
    ///
    /// File 'main.rs':
    ///
    /// ```ignore (cannot-doctest-external-file-dependency)
    /// fn main() {
    ///     let bytes = include_bytes!("spanish.in");
    ///     assert_eq!(bytes, b"adi\xc3\xb3s\n");
    ///     print!("{}", String::from_utf8_lossy(bytes));
    /// }
    /// ```
    ///
    /// Compiling 'main.rs' and running the resulting binary will print "adiós".
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    #[rustc_diagnostic_item = "include_bytes_macro"]
    macro_rules! include_bytes {
        ($file:expr $(,)?) => {{ /* compiler built-in */ }};
    }

    /// 展開為代表當前模組路徑的字串。
    ///
    /// 當前模組路徑可以視為從當前模組一路回到 crate 根目錄的模組層次結構。
    /// 回傳路徑的第一個元件是當前正在編譯的 crate 名稱。
    ///
    /// # Examples
    ///
    /// ```
    /// mod test {
    ///     pub fn foo() {
    ///         assert!(module_path!().ends_with("test"));
    ///     }
    /// }
    ///
    /// test::foo();
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! module_path {
        () => {
            /* compiler built-in */
        };
    }

    /// 在編譯時評估設定旗標的布林組合。
    ///
    /// 除了 `#[cfg]` 屬性之外，提供此巨集以允許對設定旗標進行布林表達式評估。
    /// 這通常能減少重複的程式碼。
    ///
    /// 傳入此巨集的語法與 [`cfg`] 屬性的語法相同。
    ///
    /// `cfg!` 與 `#[cfg]` 不同，它不會移除任何程式碼，僅評估為 true 或 false。
    /// 例如，當 `cfg!` 用於條件時，if/else 表達式中的所有區塊都需要是有效的，
    /// 無論 `cfg!` 評估什麼。
    ///
    /// [`cfg`]: ../reference/conditional-compilation.html#the-cfg-attribute
    ///
    /// # Examples
    ///
    /// ```
    /// let my_directory = if cfg!(windows) {
    ///     "windows-specific-directory"
    /// } else {
    ///     "unix-directory"
    /// };
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! cfg {
        ($($cfg:tt)*) => {
            /* compiler built-in */
        };
    }

    /// 根據上下文將檔案解析為表達式或項目。
    ///
    /// **警告**：對於多檔案 Rust 專案，`include!` 巨集可能不是您想要的。
    /// 通常，多檔案 Rust 專案使用
    /// [模組](https://doc.rust-lang.org/reference/items/modules.html)。
    /// 多檔案專案和模組在 Rust-by-Example 書籍
    /// [此處](https://doc.rust-lang.org/rust-by-example/mod/split.html)有說明，
    /// 模組系統在 Rust 書籍
    /// [此處](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html)有說明。
    ///
    /// 包含的檔案以
    /// [非衛生方式](https://doc.rust-lang.org/reference/macros-by-example.html#hygiene)
    /// 放置在周圍的程式碼中。若包含的檔案被解析為表達式，且兩個檔案中的
    /// 變數或函式共用名稱，可能會導致變數或函式與包含檔案所預期的不同。
    ///
    /// 包含的檔案相對於當前檔案的位置尋找（類似模組的查找方式）。提供的路徑
    /// 在編譯時以平台特定的方式解讀。因此，例如，使用包含反斜線 `\` 的
    /// Windows 路徑的呼叫在 Unix 上無法正確編譯。
    ///
    /// # Uses
    ///
    /// `include!` 巨集主要用於兩個目的。它用於包含寫在獨立檔案中的文件，
    /// 以及用於包含[通常作為 `build.rs` 腳本結果的建置成品
    /// ](https://doc.rust-lang.org/cargo/reference/build-scripts.html#outputs-of-the-build-script)。
    ///
    /// 當使用 `include` 巨集包含大段文件時，請記住包含的檔案仍然需要是有效的
    /// Rust 語法。也可以使用 [`include_str`] 巨集作為
    /// `#![doc = include_str!("...")]`（模組層級）或
    /// `#[doc = include_str!("...")]`（項目層級）來從純文字或 markdown 檔案
    /// 包含文件。
    ///
    /// # Examples
    ///
    /// Assume there are two files in the same directory with the following contents:
    ///
    /// File 'monkeys.in':
    ///
    /// ```ignore (only-for-syntax-highlight)
    /// ['🙈', '🙊', '🙉']
    ///     .iter()
    ///     .cycle()
    ///     .take(6)
    ///     .collect::<String>()
    /// ```
    ///
    /// File 'main.rs':
    ///
    /// ```ignore (cannot-doctest-external-file-dependency)
    /// fn main() {
    ///     let my_string = include!("monkeys.in");
    ///     assert_eq!("🙈🙊🙉🙈🙊🙉", my_string);
    ///     println!("{my_string}");
    /// }
    /// ```
    ///
    /// Compiling 'main.rs' and running the resulting binary will print
    /// "🙈🙊🙉🙈🙊🙉".
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    #[rustc_diagnostic_item = "include_macro"] // useful for external lints
    macro_rules! include {
        ($file:expr $(,)?) => {{ /* compiler built-in */ }};
    }

    /// 此巨集使用前向模式自動微分來產生新函式。它只能應用於函式。
    /// 新函式將計算所應用函式的導數。
    ///
    /// 預期的使用語法為：
    /// `#[autodiff_forward(NAME, INPUT_ACTIVITIES, OUTPUT_ACTIVITY)]`
    ///
    /// - `NAME`：代表有效函式名稱的字串。
    /// - `INPUT_ACTIVITIES`：為每個輸入參數指定一個有效的活動類型。
    /// - `OUTPUT_ACTIVITY`：若函式隱式地不回傳任何值（或明確地回傳 `-> ()`），
    ///   則不必設定。否則，必須設定為允許的活動類型之一。
    ///
    /// ACTIVITIES 可以是 `Dual` 或 `Const`，稍後將公開更多選項。
    ///
    /// `Const` 應用於非浮點數參數，或作為最佳化用於不需要計算其導數的
    /// 浮點數參數。
    ///
    /// `Dual` 可用於浮點數純量值或參考、原始指標或其他間接輸入參數。
    /// 也可用於純量浮點數回傳值。若用於回傳值，產生的函式將回傳兩個浮點數
    /// 純量的元組。若用於輸入參數，將建立相同型別的新影子參數，緊跟在原始
    /// 參數之後。
    ///
    /// ### Usage examples:
    ///
    /// ```rust,ignore (autodiff requires a -Z flag as well as fat-lto for testing)
    /// #![feature(autodiff)]
    /// use std::autodiff::*;
    /// #[autodiff_forward(rb_fwd1, Dual, Const, Dual)]
    /// #[autodiff_forward(rb_fwd2, Const, Dual, Dual)]
    /// #[autodiff_forward(rb_fwd3, Dual, Dual, Dual)]
    /// fn rosenbrock(x: f64, y: f64) -> f64 {
    ///     (1.0 - x).powi(2) + 100.0 * (y - x.powi(2)).powi(2)
    /// }
    /// #[autodiff_forward(rb_inp_fwd, Dual, Dual, Dual)]
    /// fn rosenbrock_inp(x: f64, y: f64, out: &mut f64) {
    ///     *out = (1.0 - x).powi(2) + 100.0 * (y - x.powi(2)).powi(2);
    /// }
    ///
    /// fn main() {
    ///   let x0 = rosenbrock(1.0, 3.0); // 400.0
    ///   let (x1, dx1) = rb_fwd1(1.0, 1.0, 3.0); // (400.0, -800.0)
    ///   let (x2, dy1) = rb_fwd2(1.0, 3.0, 1.0); // (400.0, 400.0)
    ///   // When seeding both arguments at once the tangent return is the sum of both.
    ///   let (x3, dxy) = rb_fwd3(1.0, 1.0, 3.0, 1.0); // (400.0, -400.0)
    ///
    ///   let mut out = 0.0;
    ///   let mut dout = 0.0;
    ///   rb_inp_fwd(1.0, 1.0, 3.0, 1.0, &mut out, &mut dout);
    ///   // (out, dout) == (400.0, -400.0)
    /// }
    /// ```
    ///
    /// 我們可能想追蹤一個輸入浮點數如何影響一個或多個輸出浮點數。在此情況下，
    /// 一個輸入的影子應初始化為 `1.0`，而其他輸入的影子應初始化為 `0.0`。
    /// 輸出的影子應初始化為 `0.0`。呼叫產生的函式後，輸入的影子將被清零，
    /// 而輸出的影子將包含導數。當標記為 `Dual` 的輸出浮點數多於輸入浮點數時，
    /// 前向模式通常更有效率。相關資訊也可在「向量-雅可比積」（VJP）這一術語下找到。
    #[unstable(feature = "autodiff", issue = "124509")]
    #[allow_internal_unstable(rustc_attrs)]
    #[allow_internal_unstable(core_intrinsics)]
    #[rustc_builtin_macro]
    pub macro autodiff_forward($item:item) {
        /* compiler built-in */
    }

    /// 此巨集使用反向模式自動微分來產生新函式。它只能應用於函式。
    /// 新函式將計算所應用函式的導數。
    ///
    /// 預期的使用語法為：
    /// `#[autodiff_reverse(NAME, INPUT_ACTIVITIES, OUTPUT_ACTIVITY)]`
    ///
    /// - `NAME`：代表有效函式名稱的字串。
    /// - `INPUT_ACTIVITIES`：為每個輸入參數指定一個有效的活動類型。
    /// - `OUTPUT_ACTIVITY`：若函式隱式地不回傳任何值（或明確地回傳 `-> ()`），
    ///   則不必設定。否則，必須設定為允許的活動類型之一。
    ///
    /// ACTIVITIES 可以是 `Active`、`Duplicated` 或 `Const`，稍後將公開更多選項。
    ///
    /// `Active` 可用於浮點數純量值。若用於輸入，一個新的浮點數將被附加到
    /// 產生函式的回傳元組中。若函式回傳浮點數純量，`Active` 也可用於回傳值。
    /// 在此情況下，一個浮點數純量將被附加到參數列表，作為種子值。
    ///
    /// `Duplicated` 可用於參考、原始指標或其他間接輸入參數。它建立相同型別
    /// 的新影子參數，緊跟在原始參數之後。const 參考或指標參數將收到可變參考
    /// 或指標作為影子。
    ///
    /// `Const` 應用於非浮點數參數，或作為最佳化用於不需要計算其導數的
    /// 浮點數參數。
    ///
    /// ### Usage examples:
    ///
    /// ```rust,ignore (autodiff requires a -Z flag as well as fat-lto for testing)
    /// #![feature(autodiff)]
    /// use std::autodiff::*;
    /// #[autodiff_reverse(rb_rev, Active, Active, Active)]
    /// fn rosenbrock(x: f64, y: f64) -> f64 {
    ///     (1.0 - x).powi(2) + 100.0 * (y - x.powi(2)).powi(2)
    /// }
    /// #[autodiff_reverse(rb_inp_rev, Active, Active, Duplicated)]
    /// fn rosenbrock_inp(x: f64, y: f64, out: &mut f64) {
    ///     *out = (1.0 - x).powi(2) + 100.0 * (y - x.powi(2)).powi(2);
    /// }
    ///
    /// fn main() {
    ///     let (output1, dx1, dy1) = rb_rev(1.0, 3.0, 1.0);
    ///     dbg!(output1, dx1, dy1); // (400.0, -800.0, 400.0)
    ///     let mut output2 = 0.0;
    ///     let mut seed = 1.0;
    ///     let (dx2, dy2) = rb_inp_rev(1.0, 3.0, &mut output2, &mut seed);
    ///     // (dx2, dy2, output2, seed) == (-800.0, 400.0, 400.0, 0.0)
    /// }
    /// ```
    ///
    ///
    /// 我們通常想追蹤一個或多個輸入浮點數如何影響一個輸出浮點數。此輸出可以是
    /// 純量回傳值，或可變參考或指標參數。在後一種情況下，可變輸入應標記為
    /// duplicated，其影子初始化為 `0.0`。輸出的影子應標記為 active 或
    /// duplicated，並初始化為 `1.0`。呼叫產生的函式後，輸入的影子將包含導數。
    /// 輸出的影子（「種子」）將被重置為零。
    /// 若函式有多個標記為 active 或 duplicated 的輸出浮點數，使用者可能想要
    /// 將其中一個設為 `1.0`，其他設為 `0.0`，以計算偏導數。
    /// 與前向模式不同，呼叫產生的函式不會重置輸入的影子。
    /// 當活躍/重複的輸入浮點數多於輸出浮點數時，反向模式通常更有效率。
    ///
    /// 相關資訊也可在「雅可比-向量積」（JVP）這一術語下找到。
    #[unstable(feature = "autodiff", issue = "124509")]
    #[allow_internal_unstable(rustc_attrs)]
    #[allow_internal_unstable(core_intrinsics)]
    #[rustc_builtin_macro]
    pub macro autodiff_reverse($item:item) {
        /* compiler built-in */
    }

    /// 在執行時斷言布林表達式為 `true`。
    ///
    /// 若提供的表達式在執行時無法被評估為 `true`，將會呼叫 [`panic!`] 巨集。
    ///
    /// # Uses
    ///
    /// 斷言在偵錯和發布版本中都會被檢查，且無法停用。若要使用在發布版本中
    /// 預設未啟用的斷言，請參閱 [`debug_assert!`]。
    ///
    /// 不安全程式碼可能依賴 `assert!` 來強制執行時不變量，若違反這些不變量
    /// 可能導致不安全性。
    ///
    /// `assert!` 的其他使用場景包括在安全程式碼中進行測試和強制執行時不變量
    /// （違反這些不變量不會導致不安全性）。
    ///
    /// # Custom Messages
    ///
    /// 此巨集有第二種形式，可以提供帶或不帶格式化參數的自訂 panic 訊息。
    /// 有關此形式的語法，請參閱 [`std::fmt`]。用作格式化參數的表達式只有在
    /// 斷言失敗時才會被評估。
    ///
    /// [`std::fmt`]: ../std/fmt/index.html
    ///
    /// # Examples
    ///
    /// ```
    /// // the panic message for these assertions is the stringified value of the
    /// // expression given.
    /// assert!(true);
    ///
    /// fn some_computation() -> bool {
    ///     // Some expensive computation here
    ///     true
    /// }
    ///
    /// assert!(some_computation());
    ///
    /// // assert with a custom message
    /// let x = true;
    /// assert!(x, "x wasn't true!");
    ///
    /// let a = 3; let b = 27;
    /// assert!(a + b == 30, "a = {}, b = {}", a, b);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    #[macro_export]
    #[rustc_diagnostic_item = "assert_macro"]
    #[allow_internal_unstable(
        core_intrinsics,
        panic_internals,
        edition_panic,
        generic_assert_internals
    )]
    macro_rules! assert {
        ($cond:expr $(,)?) => {{ /* compiler built-in */ }};
        ($cond:expr, $($arg:tt)+) => {{ /* compiler built-in */ }};
    }

    /// 將傳入的記號印到標準輸出。
    #[unstable(
        feature = "log_syntax",
        issue = "29598",
        reason = "`log_syntax!` is not stable enough for use and is subject to change"
    )]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! log_syntax {
        ($($arg:tt)*) => {
            /* compiler built-in */
        };
    }

    /// 啟用或停用用於偵錯其他巨集的追蹤功能。
    #[unstable(
        feature = "trace_macros",
        issue = "29598",
        reason = "`trace_macros` is not stable enough for use and is subject to change"
    )]
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! trace_macros {
        (true) => {{ /* compiler built-in */ }};
        (false) => {{ /* compiler built-in */ }};
    }

    /// 用於套用 derive 巨集的屬性巨集。
    ///
    /// 更多資訊請參閱[參考手冊][the reference]。
    ///
    /// [the reference]: ../../../reference/attributes/derive.html
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_builtin_macro]
    pub macro derive($item:item) {
        /* compiler built-in */
    }

    /// 用於在 const 上下文中套用 derive 巨集以實作特徵的屬性巨集。
    ///
    /// 更多資訊請參閱[參考手冊][the reference]。
    ///
    /// [the reference]: ../../../reference/attributes/derive.html
    #[unstable(feature = "derive_const", issue = "118304")]
    #[rustc_builtin_macro]
    pub macro derive_const($item:item) {
        /* compiler built-in */
    }

    /// 套用於函式以將其轉換為單元測試的屬性巨集。
    ///
    /// 更多資訊請參閱[參考手冊][the reference]。
    ///
    /// [the reference]: ../../../reference/attributes/testing.html#the-test-attribute
    #[stable(feature = "rust1", since = "1.0.0")]
    #[allow_internal_unstable(test, rustc_attrs, coverage_attribute)]
    #[rustc_builtin_macro]
    pub macro test($item:item) {
        /* compiler built-in */
    }

    /// 套用於函式以將其轉換為基準測試的屬性巨集。
    #[unstable(
        feature = "test",
        issue = "50297",
        reason = "`bench` is a part of custom test frameworks which are unstable"
    )]
    #[allow_internal_unstable(test, rustc_attrs, coverage_attribute)]
    #[rustc_builtin_macro]
    pub macro bench($item:item) {
        /* compiler built-in */
    }

    /// `#[test]` 和 `#[bench]` 巨集的實作細節。
    #[unstable(
        feature = "custom_test_frameworks",
        issue = "50297",
        reason = "custom test frameworks are an unstable feature"
    )]
    #[allow_internal_unstable(test, rustc_attrs)]
    #[rustc_builtin_macro]
    pub macro test_case($item:item) {
        /* compiler built-in */
    }

    /// 套用於靜態變數以將其登記為全域分配器的屬性巨集。
    ///
    /// 另請參閱 [`std::alloc::GlobalAlloc`](../../../std/alloc/trait.GlobalAlloc.html)。
    #[stable(feature = "global_allocator", since = "1.28.0")]
    #[allow_internal_unstable(rustc_attrs)]
    #[rustc_builtin_macro]
    pub macro global_allocator($item:item) {
        /* compiler built-in */
    }

    /// 套用於函式以為其提供後置條件的屬性巨集。
    ///
    /// 此屬性帶有一個參數記號樹，最終被解析為一元閉包表達式，
    /// 並在回傳值的參考上被呼叫。
    #[unstable(feature = "contracts", issue = "128044")]
    #[allow_internal_unstable(contracts_internals)]
    #[rustc_builtin_macro]
    pub macro contracts_ensures($item:item) {
        /* compiler built-in */
    }

    /// 套用於函式以為其提供前置條件的屬性巨集。
    ///
    /// 此屬性帶有一個參數記號樹，最終被解析為能存取函式形式參數的
    /// 布林表達式。
    #[unstable(feature = "contracts", issue = "128044")]
    #[allow_internal_unstable(contracts_internals)]
    #[rustc_builtin_macro]
    pub macro contracts_requires($item:item) {
        /* compiler built-in */
    }

    /// 套用於函式以將其登記為記憶體分配失敗處理器的屬性巨集。
    ///
    /// 另請參閱 [`std::alloc::handle_alloc_error`](../../../std/alloc/fn.handle_alloc_error.html)。
    #[unstable(feature = "alloc_error_handler", issue = "51540")]
    #[allow_internal_unstable(rustc_attrs)]
    #[rustc_builtin_macro]
    pub macro alloc_error_handler($item:item) {
        /* compiler built-in */
    }

    /// 若傳入的路徑可存取，則保留所套用的項目；否則移除它。
    #[unstable(
        feature = "cfg_accessible",
        issue = "64797",
        reason = "`cfg_accessible` is not fully implemented"
    )]
    #[rustc_builtin_macro]
    pub macro cfg_accessible($item:item) {
        /* compiler built-in */
    }

    /// 展開所套用的程式碼片段中的所有 `#[cfg]` 和 `#[cfg_attr]` 屬性。
    #[unstable(
        feature = "cfg_eval",
        issue = "82679",
        reason = "`cfg_eval` is a recently implemented feature"
    )]
    #[rustc_builtin_macro]
    pub macro cfg_eval($($tt:tt)*) {
        /* compiler built-in */
    }

    /// 向帶有主體的項目提供型別別名和其他包含不透明型別的型別定義列表。
    /// 此列表將用於該主體中以定義不透明型別的隱藏型別。
    /// 只能應用於有主體的項目。
    #[unstable(
        feature = "type_alias_impl_trait",
        issue = "63063",
        reason = "`type_alias_impl_trait` has open design concerns"
    )]
    #[rustc_builtin_macro]
    pub macro define_opaque($($tt:tt)*) {
        /* compiler built-in */
    }

    /// 型別標注的不穩定佔位符。
    #[allow_internal_unstable(builtin_syntax)]
    #[unstable(
        feature = "type_ascription",
        issue = "23416",
        reason = "placeholder syntax for type ascription"
    )]
    #[rustfmt::skip]
    pub macro type_ascribe($expr:expr, $ty:ty) {
        builtin # type_ascribe($expr, $ty)
    }

    /// 解參考模式的不穩定佔位符。
    #[allow_internal_unstable(builtin_syntax)]
    #[unstable(
        feature = "deref_patterns",
        issue = "87121",
        reason = "placeholder syntax for deref patterns"
    )]
    pub macro deref($pat:pat) {
        builtin # deref($pat)
    }

    /// 產生 `From` 特徵實作的 derive 巨集。
    /// 目前只能用於單欄位結構體。
    // Note that the macro is in a different module than the `From` trait,
    // to avoid triggering an unstable feature being used if someone imports
    // `std::convert::From`.
    #[rustc_builtin_macro]
    #[unstable(feature = "derive_from", issue = "144889")]
    pub macro From($item: item) {
        /* compiler built-in */
    }

    /// 外部可實作項目：定義一個屬性巨集，可覆寫所套用的項目。
    #[unstable(feature = "extern_item_impls", issue = "125418")]
    #[rustc_builtin_macro]
    #[allow_internal_unstable(eii_internals, decl_macro, rustc_attrs)]
    pub macro eii($item:item) {
        /* compiler built-in */
    }

    /// 不安全外部可實作項目：定義一個不安全的屬性巨集，可覆寫所套用的項目。
    #[unstable(feature = "extern_item_impls", issue = "125418")]
    #[rustc_builtin_macro]
    #[allow_internal_unstable(eii_internals, decl_macro, rustc_attrs)]
    pub macro unsafe_eii($item:item) {
        /* compiler built-in */
    }

    /// EII 的實作細節
    #[unstable(feature = "eii_internals", issue = "none")]
    #[rustc_builtin_macro]
    pub macro eii_declaration($item:item) {
        /* compiler built-in */
    }
}
