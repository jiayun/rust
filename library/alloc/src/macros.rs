/// 建立包含引數的 [`Vec`]。
///
/// `vec!` 允許以與陣列表達式相同的語法定義 `Vec`。
/// 此巨集有兩種形式：
///
/// - 建立包含給定元素列表的 [`Vec`]：
///
/// ```
/// let v = vec![1, 2, 3];
/// assert_eq!(v[0], 1);
/// assert_eq!(v[1], 2);
/// assert_eq!(v[2], 3);
/// ```
///
/// - 從給定元素和大小建立 [`Vec`]：
///
/// ```
/// let v = vec![1; 3];
/// assert_eq!(v, [1, 1, 1]);
/// ```
///
/// 注意，與陣列表達式不同，此語法支援所有實作了 [`Clone`] 的元素，
/// 且元素數量不必是常數。
///
/// 這將使用 `clone` 來複製表達式，因此對於具有非標準 `Clone` 實作的型別應謹慎使用。
/// 例如，`vec![Rc::new(1); 5]` 將建立一個包含五個指向同一個
/// boxed 整數值的參考的向量，而不是五個指向各自獨立 boxed 整數的參考。
///
/// 另外，注意 `vec![expr; 0]` 是允許的，並產生一個空向量。
/// 這仍然會對 `expr` 求值，但會立即丟棄結果值，
/// 因此請注意副作用。
///
/// [`Vec`]: crate::vec::Vec
#[cfg(not(no_global_oom_handling))]
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "vec_macro"]
#[allow_internal_unstable(rustc_attrs, liballoc_internals)]
macro_rules! vec {
    () => (
        $crate::vec::Vec::new()
    );
    ($elem:expr; $n:expr) => (
        $crate::vec::from_elem($elem, $n)
    );
    ($($x:expr),+ $(,)?) => (
        <[_]>::into_vec(
            // Using the intrinsic produces a dramatic improvement in stack usage for
            // unoptimized programs using this code path to construct large Vecs.
            $crate::boxed::box_new([$($x),+])
        )
    );
}

/// 使用執行時期表達式的插值建立 `String`。
///
/// `format!` 接收的第一個引數是格式字串。這必須是字串字面值。
/// 格式字串的強大之處在於其中包含的 `{}`。
/// 傳遞給 `format!` 的其他參數將按給定順序替換格式字串中的 `{}`，
/// 除非使用了具名或位置參數。
///
/// 有關詳情，請參閱[`std::fmt` 中的格式化語法文件](../std/fmt/index.html)。
///
/// `format!` 的常見用途是字串的串接和插值。
/// 相同的慣例用於 [`print!`] 和 [`write!`] 巨集，
/// 取決於字串的目標位置；所有這些巨集內部都使用 [`format_args!`]。
///
/// 若要將單一值轉換為字串，請使用 [`to_string`] 方法。
/// 這將使用 [`Display`] 格式化特徵。
///
/// 若要將字面值串接為 `&'static str`，請使用 [`concat!`] 巨集。
///
/// [`print!`]: ../std/macro.print.html
/// [`write!`]: core::write
/// [`format_args!`]: core::format_args
/// [`to_string`]: crate::string::ToString
/// [`Display`]: core::fmt::Display
/// [`concat!`]: core::concat
///
/// # Panics
///
/// 若格式化特徵實作回傳錯誤，`format!` 會 panic。
/// 這表示實作有誤，
/// 因為 `fmt::Write for String` 本身從不回傳錯誤。
///
/// # 範例
///
/// ```
/// # #![allow(unused_must_use)]
/// format!("test");                             // => "test"
/// format!("hello {}", "world!");               // => "hello world!"
/// format!("x = {}, y = {val}", 10, val = 30);  // => "x = 10, y = 30"
/// let (x, y) = (1, 2);
/// format!("{x} + {y} = 3");                    // => "1 + 2 = 3"
/// ```
#[macro_export]
#[stable(feature = "rust1", since = "1.0.0")]
#[allow_internal_unstable(hint_must_use, liballoc_internals)]
#[rustc_diagnostic_item = "format_macro"]
macro_rules! format {
    ($($arg:tt)*) => {
        $crate::__export::must_use({
            $crate::fmt::format($crate::__export::format_args!($($arg)*))
        })
    }
}
