//! 對 ASCII 字串和字元的操作。
//!
//! Rust 中大多數字串操作作用於 UTF-8 字串。然而，有時針對特定操作
//! 只考慮 ASCII 字元集更為合理。
//!
//! [`AsciiExt`] trait 提供了僅作用於 ASCII 子集的字元操作方法，
//! 對非 ASCII 字元保持不變。
//!
//! [`escape_default`] 函式提供一個迭代器，用於遍歷給定字元的
//! 跳脫版本的位元組。

#![stable(feature = "rust1", since = "1.0.0")]

#[unstable(feature = "ascii_char", issue = "110998")]
pub use core::ascii::Char;
#[stable(feature = "rust1", since = "1.0.0")]
pub use core::ascii::{EscapeDefault, escape_default};

/// 僅限 ASCII 子集操作的擴充方法。
///
/// 請注意，對看似非 ASCII 字元的操作有時可能會產生意外結果。
/// 請考慮以下範例：
///
/// ```
/// use std::ascii::AsciiExt;
///
/// assert_eq!(AsciiExt::to_ascii_uppercase("café"), "CAFÉ");
/// assert_eq!(AsciiExt::to_ascii_uppercase("café"), "CAFé");
/// ```
///
/// 在第一個範例中，小寫字串以 `"cafe\u{301}"` 表示
/// （最後一個字元是急音符號[組合字元][combining character]）。與字串中的其他字元不同，
/// 此組合字元不會被映射到大寫變體，結果為 `"CAFE\u{301}"`。
/// 在第二個範例中，小寫字串以 `"caf\u{e9}"` 表示
/// （最後一個字元是代表帶急音符號 'e' 的單一 Unicode 字元）。
/// 由於最後一個字元定義在 ASCII 範圍之外，它不會被映射到大寫變體，
/// 結果為 `"CAF\u{e9}"`。
///
/// [combining character]: https://en.wikipedia.org/wiki/Combining_character
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "1.26.0", note = "use inherent methods instead")]
pub trait AsciiExt {
    /// 用於複製的 ASCII 字元的容器型別。
    #[stable(feature = "rust1", since = "1.0.0")]
    type Owned;

    /// 檢查值是否在 ASCII 範圍內。
    ///
    /// # 注意
    ///
    /// 此方法已棄用，請改用 `u8`、`char`、`[u8]` 和 `str` 上
    /// 同名的固有方法。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn is_ascii(&self) -> bool;

    /// 製作值的 ASCII 大寫等效副本。
    ///
    /// ASCII 字母 'a' 到 'z' 映射為 'A' 到 'Z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要原地轉換為大寫，請使用 [`make_ascii_uppercase`]。
    ///
    /// 若要同時將 ASCII 和非 ASCII 字元轉換為大寫，
    /// 請使用 [`str::to_uppercase`]。
    ///
    /// # 注意
    ///
    /// 此方法已棄用，請改用 `u8`、`char`、`[u8]` 和 `str` 上
    /// 同名的固有方法。
    ///
    /// [`make_ascii_uppercase`]: AsciiExt::make_ascii_uppercase
    #[stable(feature = "rust1", since = "1.0.0")]
    #[allow(deprecated)]
    fn to_ascii_uppercase(&self) -> Self::Owned;

    /// 製作值的 ASCII 小寫等效副本。
    ///
    /// ASCII 字母 'A' 到 'Z' 映射為 'a' 到 'z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要原地轉換為小寫，請使用 [`make_ascii_lowercase`]。
    ///
    /// 若要同時將 ASCII 和非 ASCII 字元轉換為小寫，
    /// 請使用 [`str::to_lowercase`]。
    ///
    /// # 注意
    ///
    /// 此方法已棄用，請改用 `u8`、`char`、`[u8]` 和 `str` 上
    /// 同名的固有方法。
    ///
    /// [`make_ascii_lowercase`]: AsciiExt::make_ascii_lowercase
    #[stable(feature = "rust1", since = "1.0.0")]
    #[allow(deprecated)]
    fn to_ascii_lowercase(&self) -> Self::Owned;

    /// 檢查兩個值是否為 ASCII 大小寫不敏感的匹配。
    ///
    /// 等同於 `to_ascii_lowercase(a) == to_ascii_lowercase(b)`，
    /// 但無需分配和複製臨時值。
    ///
    /// # 注意
    ///
    /// 此方法已棄用，請改用 `u8`、`char`、`[u8]` 和 `str` 上
    /// 同名的固有方法。
    #[stable(feature = "rust1", since = "1.0.0")]
    fn eq_ignore_ascii_case(&self, other: &Self) -> bool;

    /// 原地將此型別轉換為其 ASCII 大寫等效形式。
    ///
    /// ASCII 字母 'a' 到 'z' 映射為 'A' 到 'Z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要回傳新的大寫值而不修改既有值，
    /// 請使用 [`to_ascii_uppercase`]。
    ///
    /// # 注意
    ///
    /// 此方法已棄用，請改用 `u8`、`char`、`[u8]` 和 `str` 上
    /// 同名的固有方法。
    ///
    /// [`to_ascii_uppercase`]: AsciiExt::to_ascii_uppercase
    #[stable(feature = "ascii", since = "1.9.0")]
    fn make_ascii_uppercase(&mut self);

    /// 原地將此型別轉換為其 ASCII 小寫等效形式。
    ///
    /// ASCII 字母 'A' 到 'Z' 映射為 'a' 到 'z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要回傳新的小寫值而不修改既有值，
    /// 請使用 [`to_ascii_lowercase`]。
    ///
    /// # 注意
    ///
    /// 此方法已棄用，請改用 `u8`、`char`、`[u8]` 和 `str` 上
    /// 同名的固有方法。
    ///
    /// [`to_ascii_lowercase`]: AsciiExt::to_ascii_lowercase
    #[stable(feature = "ascii", since = "1.9.0")]
    fn make_ascii_lowercase(&mut self);
}

macro_rules! delegating_ascii_methods {
    () => {
        #[inline]
        fn is_ascii(&self) -> bool {
            self.is_ascii()
        }

        #[inline]
        fn to_ascii_uppercase(&self) -> Self::Owned {
            self.to_ascii_uppercase()
        }

        #[inline]
        fn to_ascii_lowercase(&self) -> Self::Owned {
            self.to_ascii_lowercase()
        }

        #[inline]
        fn eq_ignore_ascii_case(&self, o: &Self) -> bool {
            self.eq_ignore_ascii_case(o)
        }

        #[inline]
        fn make_ascii_uppercase(&mut self) {
            self.make_ascii_uppercase();
        }

        #[inline]
        fn make_ascii_lowercase(&mut self) {
            self.make_ascii_lowercase();
        }
    };
}

#[stable(feature = "rust1", since = "1.0.0")]
#[allow(deprecated)]
impl AsciiExt for u8 {
    type Owned = u8;

    delegating_ascii_methods!();
}

#[stable(feature = "rust1", since = "1.0.0")]
#[allow(deprecated)]
impl AsciiExt for char {
    type Owned = char;

    delegating_ascii_methods!();
}

#[stable(feature = "rust1", since = "1.0.0")]
#[allow(deprecated)]
impl AsciiExt for [u8] {
    type Owned = Vec<u8>;

    delegating_ascii_methods!();
}

#[stable(feature = "rust1", since = "1.0.0")]
#[allow(deprecated)]
impl AsciiExt for str {
    type Owned = String;

    delegating_ascii_methods!();
}
