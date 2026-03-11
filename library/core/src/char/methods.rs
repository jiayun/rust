//! impl char {}

use super::*;
use crate::panic::const_panic;
use crate::slice;
use crate::str::from_utf8_unchecked_mut;
use crate::ub_checks::assert_unsafe_precondition;
use crate::unicode::printable::is_printable;
use crate::unicode::{self, conversions};

impl char {
    /// `char` 可擁有的最低有效碼點，`'\0'`。
    ///
    /// 與整數型別不同，`char` 在中間實際上有一個空缺，
    /// 這意味著可能的 `char` 範圍比你預期的要小。`char` 的範圍會自動
    /// 跳過這個空缺：
    ///
    /// ```
    /// let dist = u32::from(char::MAX) - u32::from(char::MIN);
    /// let size = (char::MIN..=char::MAX).count() as u32;
    /// assert!(size < dist);
    /// ```
    ///
    /// 儘管有此空缺，`MIN` 和 [`MAX`] 值仍可作為所有 `char` 值的邊界使用。
    ///
    /// [`MAX`]: char::MAX
    ///
    /// # Examples
    ///
    /// ```
    /// # fn something_which_returns_char() -> char { 'a' }
    /// let c: char = something_which_returns_char();
    /// assert!(char::MIN <= c);
    ///
    /// let value_at_min = u32::from(char::MIN);
    /// assert_eq!(char::from_u32(value_at_min), Some('\0'));
    /// ```
    #[stable(feature = "char_min", since = "1.83.0")]
    pub const MIN: char = '\0';

    /// `char` 可擁有的最高有效碼點，`'\u{10FFFF}'`。
    ///
    /// 與整數型別不同，`char` 在中間實際上有一個空缺，
    /// 這意味著可能的 `char` 範圍比你預期的要小。`char` 的範圍會自動
    /// 跳過這個空缺：
    ///
    /// ```
    /// let dist = u32::from(char::MAX) - u32::from(char::MIN);
    /// let size = (char::MIN..=char::MAX).count() as u32;
    /// assert!(size < dist);
    /// ```
    ///
    /// 儘管有此空缺，[`MIN`] 和 `MAX` 值仍可作為所有 `char` 值的邊界使用。
    ///
    /// [`MIN`]: char::MIN
    ///
    /// # Examples
    ///
    /// ```
    /// # fn something_which_returns_char() -> char { 'a' }
    /// let c: char = something_which_returns_char();
    /// assert!(c <= char::MAX);
    ///
    /// let value_at_max = u32::from(char::MAX);
    /// assert_eq!(char::from_u32(value_at_max), Some('\u{10FFFF}'));
    /// assert_eq!(char::from_u32(value_at_max + 1), None);
    /// ```
    #[stable(feature = "assoc_char_consts", since = "1.52.0")]
    pub const MAX: char = '\u{10FFFF}';

    /// 將 `char` [編碼](char::encode_utf8)為 UTF-8 所需的最大位元組數。
    #[stable(feature = "char_max_len_assoc", since = "1.93.0")]
    pub const MAX_LEN_UTF8: usize = 4;

    /// 將 `char` [編碼](char::encode_utf16)為 UTF-16 所需的最大雙位元組單元數。
    #[stable(feature = "char_max_len_assoc", since = "1.93.0")]
    pub const MAX_LEN_UTF16: usize = 2;

    /// `U+FFFD REPLACEMENT CHARACTER`（�）在 Unicode 中用於表示解碼錯誤。
    ///
    /// 例如，當向
    /// [`String::from_utf8_lossy`](../std/string/struct.String.html#method.from_utf8_lossy)
    /// 傳入格式不正確的 UTF-8 位元組時可能發生此情況。
    #[stable(feature = "assoc_char_consts", since = "1.52.0")]
    pub const REPLACEMENT_CHARACTER: char = '\u{FFFD}';

    /// `char` 和 `str` 方法中 Unicode 相關部分所基於的 [Unicode](https://www.unicode.org/) 版本。
    ///
    /// Unicode 定期發布新版本，標準函式庫中所有依賴 Unicode 的方法會隨之更新。
    /// 因此，某些 `char` 和 `str` 方法的行為以及此常數的值會隨時間變化。
    /// 這*不*被視為重大變更（breaking change）。
    ///
    /// 版本編號方案說明於
    /// [Unicode 11.0 或更新版本，第 3.1 節「Unicode 標準的版本」](https://www.unicode.org/versions/Unicode11.0.0/ch03.pdf#page=4)。
    #[stable(feature = "assoc_char_consts", since = "1.52.0")]
    pub const UNICODE_VERSION: (u8, u8, u8) = crate::unicode::UNICODE_VERSION;

    /// 建立一個迭代器，對 `iter` 中的原生位元組序 UTF-16 編碼碼點進行迭代，
    /// 並將未配對的代理對作為 `Err` 回傳。
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// // 𝄞mus<invalid>ic<invalid>
    /// let v = [
    ///     0xD834, 0xDD1E, 0x006d, 0x0075, 0x0073, 0xDD1E, 0x0069, 0x0063, 0xD834,
    /// ];
    ///
    /// assert_eq!(
    ///     char::decode_utf16(v)
    ///         .map(|r| r.map_err(|e| e.unpaired_surrogate()))
    ///         .collect::<Vec<_>>(),
    ///     vec![
    ///         Ok('𝄞'),
    ///         Ok('m'), Ok('u'), Ok('s'),
    ///         Err(0xDD1E),
    ///         Ok('i'), Ok('c'),
    ///         Err(0xD834)
    ///     ]
    /// );
    /// ```
    ///
    /// 可透過將 `Err` 結果替換為替代字元來獲得容錯解碼器：
    ///
    /// ```
    /// // 𝄞mus<invalid>ic<invalid>
    /// let v = [
    ///     0xD834, 0xDD1E, 0x006d, 0x0075, 0x0073, 0xDD1E, 0x0069, 0x0063, 0xD834,
    /// ];
    ///
    /// assert_eq!(
    ///     char::decode_utf16(v)
    ///        .map(|r| r.unwrap_or(char::REPLACEMENT_CHARACTER))
    ///        .collect::<String>(),
    ///     "𝄞mus�ic�"
    /// );
    /// ```
    #[stable(feature = "assoc_char_funcs", since = "1.52.0")]
    #[inline]
    pub fn decode_utf16<I: IntoIterator<Item = u16>>(iter: I) -> DecodeUtf16<I::IntoIter> {
        super::decode::decode_utf16(iter)
    }

    /// 將 `u32` 轉換為 `char`。
    ///
    /// 注意，所有 `char` 都是有效的 [`u32`]，可以使用
    /// [`as`](../std/keyword.as.html) 進行轉換：
    ///
    /// ```
    /// let c = '💯';
    /// let i = c as u32;
    ///
    /// assert_eq!(128175, i);
    /// ```
    ///
    /// 然而，反過來則不成立：並非所有有效的 [`u32`] 都是有效的 `char`。
    /// 若輸入對 `char` 來說不是有效值，`from_u32()` 將回傳 `None`。
    ///
    /// 若需要忽略這些檢查的不安全版本，請參閱 [`from_u32_unchecked`]。
    ///
    /// [`from_u32_unchecked`]: #method.from_u32_unchecked
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// let c = char::from_u32(0x2764);
    ///
    /// assert_eq!(Some('❤'), c);
    /// ```
    ///
    /// 當輸入不是有效 `char` 時回傳 `None`：
    ///
    /// ```
    /// let c = char::from_u32(0x110000);
    ///
    /// assert_eq!(None, c);
    /// ```
    #[stable(feature = "assoc_char_funcs", since = "1.52.0")]
    #[rustc_const_stable(feature = "const_char_convert", since = "1.67.0")]
    #[must_use]
    #[inline]
    pub const fn from_u32(i: u32) -> Option<char> {
        super::convert::from_u32(i)
    }

    /// 將 `u32` 轉換為 `char`，忽略有效性檢查。
    ///
    /// 注意，所有 `char` 都是有效的 [`u32`]，可以使用 `as` 進行轉換：
    ///
    /// ```
    /// let c = '💯';
    /// let i = c as u32;
    ///
    /// assert_eq!(128175, i);
    /// ```
    ///
    /// 然而，反過來則不成立：並非所有有效的 [`u32`] 都是有效的 `char`。
    /// `from_u32_unchecked()` 會忽略此點，直接轉換為 `char`，可能建立無效的 `char`。
    ///
    /// # Safety
    ///
    /// 此函式是不安全的，因為它可能建構無效的 `char` 值。
    ///
    /// 若需要此函式的安全版本，請參閱 [`from_u32`] 函式。
    ///
    /// [`from_u32`]: #method.from_u32
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// let c = unsafe { char::from_u32_unchecked(0x2764) };
    ///
    /// assert_eq!('❤', c);
    /// ```
    #[stable(feature = "assoc_char_funcs", since = "1.52.0")]
    #[rustc_const_stable(feature = "const_char_from_u32_unchecked", since = "1.81.0")]
    #[must_use]
    #[inline]
    pub const unsafe fn from_u32_unchecked(i: u32) -> char {
        // SAFETY: the safety contract must be upheld by the caller.
        unsafe { super::convert::from_u32_unchecked(i) }
    }

    /// 將給定進位制中的數字轉換為 `char`。
    ///
    /// 這裡的「進位制」有時也稱為「基數」。進位制為 2 表示二進位數，
    /// 10 表示十進位，16 表示十六進位，以上只是一些常見值。任意進位制均受支援。
    ///
    /// 若輸入在給定進位制中不是有效數字，`from_digit()` 將回傳 `None`。
    ///
    /// # Panics
    ///
    /// 若給定的進位制大於 36，則發生 panic。
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// let c = char::from_digit(4, 10);
    ///
    /// assert_eq!(Some('4'), c);
    ///
    /// // 十進位的 11 在十六進位中是單個數字
    /// let c = char::from_digit(11, 16);
    ///
    /// assert_eq!(Some('b'), c);
    /// ```
    ///
    /// 當輸入不是數字時回傳 `None`：
    ///
    /// ```
    /// let c = char::from_digit(20, 10);
    ///
    /// assert_eq!(None, c);
    /// ```
    ///
    /// 傳入過大的進位制，導致 panic：
    ///
    /// ```should_panic
    /// // 這會發生 panic
    /// let _c = char::from_digit(1, 37);
    /// ```
    #[stable(feature = "assoc_char_funcs", since = "1.52.0")]
    #[rustc_const_stable(feature = "const_char_convert", since = "1.67.0")]
    #[must_use]
    #[inline]
    pub const fn from_digit(num: u32, radix: u32) -> Option<char> {
        super::convert::from_digit(num, radix)
    }

    /// 檢查 `char` 是否是給定進位制中的數字。
    ///
    /// 這裡的「進位制」有時也稱為「基數」。進位制為 2 表示二進位數，
    /// 10 表示十進位，16 表示十六進位，以上只是一些常見值。任意進位制均受支援。
    ///
    /// 與 [`is_numeric()`] 相比，此函式只識別字元 `0-9`、`a-z` 和 `A-Z`。
    ///
    /// 「數字」僅定義為以下字元：
    ///
    /// * `0-9`
    /// * `a-z`
    /// * `A-Z`
    ///
    /// 若需要對「數字」有更全面的理解，請參閱 [`is_numeric()`]。
    ///
    /// [`is_numeric()`]: #method.is_numeric
    ///
    /// # Panics
    ///
    /// 若給定的進位制小於 2 或大於 36，則發生 panic。
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// assert!('1'.is_digit(10));
    /// assert!('f'.is_digit(16));
    /// assert!(!'f'.is_digit(10));
    /// ```
    ///
    /// 傳入過大的進位制，導致 panic：
    ///
    /// ```should_panic
    /// // 這會發生 panic
    /// '1'.is_digit(37);
    /// ```
    ///
    /// 傳入過小的進位制，導致 panic：
    ///
    /// ```should_panic
    /// // 這會發生 panic
    /// '1'.is_digit(1);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_char_classify", since = "1.87.0")]
    #[inline]
    pub const fn is_digit(self, radix: u32) -> bool {
        self.to_digit(radix).is_some()
    }

    /// 將 `char` 轉換為給定進位制中的數字。
    ///
    /// 這裡的「進位制」有時也稱為「基數」。進位制為 2 表示二進位數，
    /// 10 表示十進位，16 表示十六進位，以上只是一些常見值。任意進位制均受支援。
    ///
    /// 「數字」僅定義為以下字元：
    ///
    /// * `0-9`
    /// * `a-z`
    /// * `A-Z`
    ///
    /// # Errors
    ///
    /// 若 `char` 在給定進位制中不是數字，則回傳 `None`。
    ///
    /// # Panics
    ///
    /// 若給定的進位制小於 2 或大於 36，則發生 panic。
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// assert_eq!('1'.to_digit(10), Some(1));
    /// assert_eq!('f'.to_digit(16), Some(15));
    /// ```
    ///
    /// 傳入非數字字元會失敗：
    ///
    /// ```
    /// assert_eq!('f'.to_digit(10), None);
    /// assert_eq!('z'.to_digit(16), None);
    /// ```
    ///
    /// 傳入過大的進位制，導致 panic：
    ///
    /// ```should_panic
    /// // 這會發生 panic
    /// let _ = '1'.to_digit(37);
    /// ```
    /// 傳入過小的進位制，導致 panic：
    ///
    /// ```should_panic
    /// // 這會發生 panic
    /// let _ = '1'.to_digit(1);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_char_convert", since = "1.67.0")]
    #[rustc_diagnostic_item = "char_to_digit"]
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[inline]
    pub const fn to_digit(self, radix: u32) -> Option<u32> {
        assert!(
            radix >= 2 && radix <= 36,
            "to_digit: invalid radix -- radix must be in the range 2 to 36 inclusive"
        );
        // check radix to remove letter handling code when radix is a known constant
        let value = if self > '9' && radix > 10 {
            // mask to convert ASCII letters to uppercase
            const TO_UPPERCASE_MASK: u32 = !0b0010_0000;
            // Converts an ASCII letter to its corresponding integer value:
            // A-Z => 10-35, a-z => 10-35. Other characters produce values >= 36.
            //
            // Add Overflow Safety:
            // By applying the mask after the subtraction, the first addendum is
            // constrained such that it never exceeds u32::MAX - 0x20.
            ((self as u32).wrapping_sub('A' as u32) & TO_UPPERCASE_MASK) + 10
        } else {
            // convert digit to value, non-digits wrap to values > 36
            (self as u32).wrapping_sub('0' as u32)
        };
        // FIXME(const-hack): once then_some is const fn, use it here
        if value < radix { Some(value) } else { None }
    }

    /// 回傳一個迭代器，以 `char` 的形式產生字元的十六進位 Unicode 跳脫序列。
    ///
    /// 這將使用 `\u{NNNNNN}` 形式的 Rust 語法跳脫字元，
    /// 其中 `NNNNNN` 是十六進位表示。
    ///
    /// # Examples
    ///
    /// 作為迭代器使用：
    ///
    /// ```
    /// for c in '❤'.escape_unicode() {
    ///     print!("{c}");
    /// }
    /// println!();
    /// ```
    ///
    /// 直接使用 `println!`：
    ///
    /// ```
    /// println!("{}", '❤'.escape_unicode());
    /// ```
    ///
    /// 兩者等效於：
    ///
    /// ```
    /// println!("\\u{{2764}}");
    /// ```
    ///
    /// 使用 [`to_string`](../std/string/trait.ToString.html#tymethod.to_string)：
    ///
    /// ```
    /// assert_eq!('❤'.escape_unicode().to_string(), "\\u{2764}");
    /// ```
    #[must_use = "this returns the escaped char as an iterator, \
                  without modifying the original"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn escape_unicode(self) -> EscapeUnicode {
        EscapeUnicode::new(self)
    }

    /// `escape_debug` 的擴充版本，可選擇性地跳脫擴充字形叢集碼點、
    /// 單引號和雙引號。這使得我們在格式化字串開頭的非間距標記等字元時，
    /// 能獲得更好的效果，並允許在字元中跳脫單引號，在字串中跳脫雙引號。
    #[inline]
    pub(crate) fn escape_debug_ext(self, args: EscapeDebugExtArgs) -> EscapeDebug {
        match self {
            '\0' => EscapeDebug::backslash(ascii::Char::Digit0),
            '\t' => EscapeDebug::backslash(ascii::Char::SmallT),
            '\r' => EscapeDebug::backslash(ascii::Char::SmallR),
            '\n' => EscapeDebug::backslash(ascii::Char::SmallN),
            '\\' => EscapeDebug::backslash(ascii::Char::ReverseSolidus),
            '\"' if args.escape_double_quote => EscapeDebug::backslash(ascii::Char::QuotationMark),
            '\'' if args.escape_single_quote => EscapeDebug::backslash(ascii::Char::Apostrophe),
            _ if args.escape_grapheme_extended && self.is_grapheme_extended() => {
                EscapeDebug::unicode(self)
            }
            _ if is_printable(self) => EscapeDebug::printable(self),
            _ => EscapeDebug::unicode(self),
        }
    }

    /// 回傳一個迭代器，以 `char` 的形式產生字元的字面跳脫碼。
    ///
    /// 這將以類似 `str` 或 `char` 的 [`Debug`](core::fmt::Debug) 實作的方式跳脫字元。
    ///
    /// # Examples
    ///
    /// 作為迭代器使用：
    ///
    /// ```
    /// for c in '\n'.escape_debug() {
    ///     print!("{c}");
    /// }
    /// println!();
    /// ```
    ///
    /// 直接使用 `println!`：
    ///
    /// ```
    /// println!("{}", '\n'.escape_debug());
    /// ```
    ///
    /// 兩者等效於：
    ///
    /// ```
    /// println!("\\n");
    /// ```
    ///
    /// 使用 [`to_string`](../std/string/trait.ToString.html#tymethod.to_string)：
    ///
    /// ```
    /// assert_eq!('\n'.escape_debug().to_string(), "\\n");
    /// ```
    #[must_use = "this returns the escaped char as an iterator, \
                  without modifying the original"]
    #[stable(feature = "char_escape_debug", since = "1.20.0")]
    #[inline]
    pub fn escape_debug(self) -> EscapeDebug {
        self.escape_debug_ext(EscapeDebugExtArgs::ESCAPE_ALL)
    }

    /// 回傳一個迭代器，以 `char` 的形式產生字元的字面跳脫碼。
    ///
    /// 預設選擇偏向於產生在多種語言（包括 C++11 和類似 C 系列語言）中合法的字面值。
    /// 確切規則如下：
    ///
    /// * Tab 跳脫為 `\t`。
    /// * 回車符跳脫為 `\r`。
    /// * 換行符跳脫為 `\n`。
    /// * 單引號跳脫為 `\'`。
    /// * 雙引號跳脫為 `\"`.
    /// * 反斜線跳脫為 `\\`。
    /// * 「可列印 ASCII」範圍 `0x20` .. `0x7e`（含）內的字元不進行跳脫。
    /// * 所有其他字元使用十六進位 Unicode 跳脫；請參閱 [`escape_unicode`]。
    ///
    /// [`escape_unicode`]: #method.escape_unicode
    ///
    /// # Examples
    ///
    /// 作為迭代器使用：
    ///
    /// ```
    /// for c in '"'.escape_default() {
    ///     print!("{c}");
    /// }
    /// println!();
    /// ```
    ///
    /// 直接使用 `println!`：
    ///
    /// ```
    /// println!("{}", '"'.escape_default());
    /// ```
    ///
    /// 兩者等效於：
    ///
    /// ```
    /// println!("\\\"");
    /// ```
    ///
    /// 使用 [`to_string`](../std/string/trait.ToString.html#tymethod.to_string)：
    ///
    /// ```
    /// assert_eq!('"'.escape_default().to_string(), "\\\"");
    /// ```
    #[must_use = "this returns the escaped char as an iterator, \
                  without modifying the original"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn escape_default(self) -> EscapeDefault {
        match self {
            '\t' => EscapeDefault::backslash(ascii::Char::SmallT),
            '\r' => EscapeDefault::backslash(ascii::Char::SmallR),
            '\n' => EscapeDefault::backslash(ascii::Char::SmallN),
            '\\' | '\'' | '\"' => EscapeDefault::backslash(self.as_ascii().unwrap()),
            '\x20'..='\x7e' => EscapeDefault::printable(self.as_ascii().unwrap()),
            _ => EscapeDefault::unicode(self),
        }
    }

    /// 回傳此 `char` 在 UTF-8 編碼時所需的位元組數。
    ///
    /// 該位元組數始終在 1 到 4 之間（含）。
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// let len = 'A'.len_utf8();
    /// assert_eq!(len, 1);
    ///
    /// let len = 'ß'.len_utf8();
    /// assert_eq!(len, 2);
    ///
    /// let len = 'ℝ'.len_utf8();
    /// assert_eq!(len, 3);
    ///
    /// let len = '💣'.len_utf8();
    /// assert_eq!(len, 4);
    /// ```
    ///
    /// `&str` 型別保證其內容為 UTF-8，因此我們可以比較每個碼點以 `char` 表示
    /// 與在 `&str` 本身中所佔的長度：
    ///
    /// ```
    /// // 作為 char
    /// let eastern = '東';
    /// let capital = '京';
    ///
    /// // 兩者都可以用三個位元組表示
    /// assert_eq!(3, eastern.len_utf8());
    /// assert_eq!(3, capital.len_utf8());
    ///
    /// // 作為 &str，這兩個字以 UTF-8 編碼
    /// let tokyo = "東京";
    ///
    /// let len = eastern.len_utf8() + capital.len_utf8();
    ///
    /// // 可以看到它們總共佔用六個位元組...
    /// assert_eq!(6, tokyo.len());
    ///
    /// // ...與 &str 相同
    /// assert_eq!(len, tokyo.len());
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_char_len_utf", since = "1.52.0")]
    #[inline]
    #[must_use]
    pub const fn len_utf8(self) -> usize {
        len_utf8(self as u32)
    }

    /// 回傳此 `char` 在 UTF-16 編碼時所需的 16 位元碼元數。
    ///
    /// 該碼元數始終為 1 或 2，分別對應[基本多文種平面][basic multilingual plane]
    /// 和[補充平面][supplementary planes]中的 Unicode 純量值。
    ///
    /// 有關此概念的詳細說明，請參閱 [`len_utf8()`] 的文件。此函式是其鏡像，
    /// 但針對 UTF-16 而非 UTF-8。
    ///
    /// [basic multilingual plane]: http://www.unicode.org/glossary/#basic_multilingual_plane
    /// [supplementary planes]: http://www.unicode.org/glossary/#supplementary_planes
    /// [`len_utf8()`]: #method.len_utf8
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// let n = 'ß'.len_utf16();
    /// assert_eq!(n, 1);
    ///
    /// let len = '💣'.len_utf16();
    /// assert_eq!(len, 2);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_char_len_utf", since = "1.52.0")]
    #[inline]
    #[must_use]
    pub const fn len_utf16(self) -> usize {
        len_utf16(self as u32)
    }

    /// 將此字元編碼為 UTF-8 寫入提供的位元組緩衝區，
    /// 然後回傳包含已編碼字元的緩衝區子切片。
    ///
    /// # Panics
    ///
    /// 若緩衝區不夠大則發生 panic。長度為四的緩衝區足以編碼任何 `char`。
    ///
    /// # Examples
    ///
    /// 在以下兩個範例中，'ß' 需要兩個位元組來編碼。
    ///
    /// ```
    /// let mut b = [0; 2];
    ///
    /// let result = 'ß'.encode_utf8(&mut b);
    ///
    /// assert_eq!(result, "ß");
    ///
    /// assert_eq!(result.len(), 2);
    /// ```
    ///
    /// 緩衝區太小時：
    ///
    /// ```should_panic
    /// let mut b = [0; 1];
    ///
    /// // 這會發生 panic
    /// 'ß'.encode_utf8(&mut b);
    /// ```
    #[stable(feature = "unicode_encode_char", since = "1.15.0")]
    #[rustc_const_stable(feature = "const_char_encode_utf8", since = "1.83.0")]
    #[inline]
    pub const fn encode_utf8(self, dst: &mut [u8]) -> &mut str {
        // SAFETY: `char` is not a surrogate, so this is valid UTF-8.
        unsafe { from_utf8_unchecked_mut(encode_utf8_raw(self as u32, dst)) }
    }

    /// 將此字元編碼為原生位元組序 UTF-16 寫入提供的 `u16` 緩衝區，
    /// 然後回傳包含已編碼字元的緩衝區子切片。
    ///
    /// # Panics
    ///
    /// 若緩衝區不夠大則發生 panic。長度為 2 的緩衝區足以編碼任何 `char`。
    ///
    /// # Examples
    ///
    /// 在以下兩個範例中，'𝕊' 需要兩個 `u16` 來編碼。
    ///
    /// ```
    /// let mut b = [0; 2];
    ///
    /// let result = '𝕊'.encode_utf16(&mut b);
    ///
    /// assert_eq!(result.len(), 2);
    /// ```
    ///
    /// 緩衝區太小時：
    ///
    /// ```should_panic
    /// let mut b = [0; 1];
    ///
    /// // 這會發生 panic
    /// '𝕊'.encode_utf16(&mut b);
    /// ```
    #[stable(feature = "unicode_encode_char", since = "1.15.0")]
    #[rustc_const_stable(feature = "const_char_encode_utf16", since = "1.84.0")]
    #[inline]
    pub const fn encode_utf16(self, dst: &mut [u16]) -> &mut [u16] {
        encode_utf16_raw(self as u32, dst)
    }

    /// 若此 `char` 具有 `Alphabetic` 屬性則回傳 `true`。
    ///
    /// `Alphabetic` 描述於 [Unicode 標準][Unicode Standard]第 4 章（字元屬性），
    /// 並在 [Unicode 字元資料庫][ucd] 的 [`DerivedCoreProperties.txt`] 中規定。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`DerivedCoreProperties.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// assert!('a'.is_alphabetic());
    /// assert!('京'.is_alphabetic());
    ///
    /// let c = '💝';
    /// // 愛有很多種形式，但它不是字母
    /// assert!(!c.is_alphabetic());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn is_alphabetic(self) -> bool {
        match self {
            'a'..='z' | 'A'..='Z' => true,
            c => c > '\x7f' && unicode::Alphabetic(c),
        }
    }

    /// 若此 `char` 具有 `Lowercase` 屬性則回傳 `true`。
    ///
    /// `Lowercase` 描述於 [Unicode 標準][Unicode Standard]第 4 章（字元屬性），
    /// 並在 [Unicode 字元資料庫][ucd] 的 [`DerivedCoreProperties.txt`] 中規定。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`DerivedCoreProperties.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// assert!('a'.is_lowercase());
    /// assert!('δ'.is_lowercase());
    /// assert!(!'A'.is_lowercase());
    /// assert!(!'Δ'.is_lowercase());
    ///
    /// // 各種中文文字和標點符號沒有大小寫之分，因此：
    /// assert!(!'中'.is_lowercase());
    /// assert!(!' '.is_lowercase());
    /// ```
    ///
    /// 在常數上下文中：
    ///
    /// ```
    /// const CAPITAL_DELTA_IS_LOWERCASE: bool = 'Δ'.is_lowercase();
    /// assert!(!CAPITAL_DELTA_IS_LOWERCASE);
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_unicode_case_lookup", since = "1.84.0")]
    #[inline]
    pub const fn is_lowercase(self) -> bool {
        match self {
            'a'..='z' => true,
            c => c > '\x7f' && unicode::Lowercase(c),
        }
    }

    /// 若此 `char` 具有 `Uppercase` 屬性則回傳 `true`。
    ///
    /// `Uppercase` 描述於 [Unicode 標準][Unicode Standard]第 4 章（字元屬性），
    /// 並在 [Unicode 字元資料庫][ucd] 的 [`DerivedCoreProperties.txt`] 中規定。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`DerivedCoreProperties.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// assert!(!'a'.is_uppercase());
    /// assert!(!'δ'.is_uppercase());
    /// assert!('A'.is_uppercase());
    /// assert!('Δ'.is_uppercase());
    ///
    /// // 各種中文文字和標點符號沒有大小寫之分，因此：
    /// assert!(!'中'.is_uppercase());
    /// assert!(!' '.is_uppercase());
    /// ```
    ///
    /// 在常數上下文中：
    ///
    /// ```
    /// const CAPITAL_DELTA_IS_UPPERCASE: bool = 'Δ'.is_uppercase();
    /// assert!(CAPITAL_DELTA_IS_UPPERCASE);
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_unicode_case_lookup", since = "1.84.0")]
    #[inline]
    pub const fn is_uppercase(self) -> bool {
        match self {
            'A'..='Z' => true,
            c => c > '\x7f' && unicode::Uppercase(c),
        }
    }

    /// 若此 `char` 具有 `White_Space` 屬性則回傳 `true`。
    ///
    /// `White_Space` 在 [Unicode 字元資料庫][ucd] 的 [`PropList.txt`] 中規定。
    ///
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`PropList.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/PropList.txt
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// assert!(' '.is_whitespace());
    ///
    /// // 換行符
    /// assert!('\n'.is_whitespace());
    ///
    /// // 不間斷空格
    /// assert!('\u{A0}'.is_whitespace());
    ///
    /// assert!(!'越'.is_whitespace());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_char_classify", since = "1.87.0")]
    #[inline]
    pub const fn is_whitespace(self) -> bool {
        match self {
            ' ' | '\x09'..='\x0d' => true,
            c => c > '\x7f' && unicode::White_Space(c),
        }
    }

    /// 若此 `char` 滿足 [`is_alphabetic()`] 或 [`is_numeric()`] 其中之一則回傳 `true`。
    ///
    /// [`is_alphabetic()`]: #method.is_alphabetic
    /// [`is_numeric()`]: #method.is_numeric
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// assert!('٣'.is_alphanumeric());
    /// assert!('7'.is_alphanumeric());
    /// assert!('৬'.is_alphanumeric());
    /// assert!('¾'.is_alphanumeric());
    /// assert!('①'.is_alphanumeric());
    /// assert!('K'.is_alphanumeric());
    /// assert!('و'.is_alphanumeric());
    /// assert!('藏'.is_alphanumeric());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn is_alphanumeric(self) -> bool {
        if self.is_ascii() {
            self.is_ascii_alphanumeric()
        } else {
            unicode::Alphabetic(self) || unicode::N(self)
        }
    }

    /// 若此 `char` 具有控制碼的一般類別則回傳 `true`。
    ///
    /// 控制碼（一般類別為 `Cc` 的碼點）描述於 [Unicode 標準][Unicode Standard]
    /// 第 4 章（字元屬性），並在 [Unicode 字元資料庫][ucd] 的 [`UnicodeData.txt`] 中規定。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`UnicodeData.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/UnicodeData.txt
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// // U+009C，字串終止符
    /// assert!(''.is_control());
    /// assert!(!'q'.is_control());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn is_control(self) -> bool {
        // According to
        // https://www.unicode.org/policies/stability_policy.html#Property_Value,
        // the set of codepoints in `Cc` will never change.
        // So we can just hard-code the patterns to match against instead of using a table.
        matches!(self, '\0'..='\x1f' | '\x7f'..='\u{9f}')
    }

    /// 若此 `char` 具有 `Grapheme_Extend` 屬性則回傳 `true`。
    ///
    /// `Grapheme_Extend` 描述於 [Unicode 標準附錄 #29（Unicode 文字分割）][uax29]，
    /// 並在 [Unicode 字元資料庫][ucd] 的 [`DerivedCoreProperties.txt`] 中規定。
    ///
    /// [uax29]: https://www.unicode.org/reports/tr29/
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`DerivedCoreProperties.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt
    #[must_use]
    #[inline]
    pub(crate) fn is_grapheme_extended(self) -> bool {
        !self.is_ascii() && unicode::Grapheme_Extend(self)
    }

    /// 若此 `char` 具有 `Cased` 屬性則回傳 `true`。
    ///
    /// `Cased` 描述於 [Unicode 標準][Unicode Standard]第 4 章（字元屬性），
    /// 並在 [Unicode 字元資料庫][ucd] 的 [`DerivedCoreProperties.txt`] 中規定。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`DerivedCoreProperties.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt
    #[must_use]
    #[inline]
    #[doc(hidden)]
    #[unstable(feature = "char_internals", reason = "exposed only for libstd", issue = "none")]
    pub fn is_cased(self) -> bool {
        if self.is_ascii() { self.is_ascii_alphabetic() } else { unicode::Cased(self) }
    }

    /// 若此 `char` 具有 `Case_Ignorable` 屬性則回傳 `true`。
    ///
    /// `Case_Ignorable` 描述於 [Unicode 標準][Unicode Standard]第 4 章（字元屬性），
    /// 並在 [Unicode 字元資料庫][ucd] 的 [`DerivedCoreProperties.txt`] 中規定。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`DerivedCoreProperties.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt
    #[must_use]
    #[inline]
    #[doc(hidden)]
    #[unstable(feature = "char_internals", reason = "exposed only for libstd", issue = "none")]
    pub fn is_case_ignorable(self) -> bool {
        if self.is_ascii() {
            matches!(self, '\'' | '.' | ':' | '^' | '`')
        } else {
            unicode::Case_Ignorable(self)
        }
    }

    /// 若此 `char` 具有數字的一般類別之一則回傳 `true`。
    ///
    /// 數字的一般類別（`Nd` 代表十進位數字，`Nl` 代表字母型數字字元，
    /// `No` 代表其他數字字元）在 [Unicode 字元資料庫][ucd] 的 [`UnicodeData.txt`] 中規定。
    ///
    /// 此方法不涵蓋所有可能被視為數字的字元，例如表意數字如「三」。
    /// 若需要包含具有重疊用途的字元，您可能需要使用能公開適當字元屬性的
    /// Unicode 或語言處理函式庫，而非查看 Unicode 類別。
    ///
    /// 若要解析 ASCII 十進位數字（0-9）或 ASCII N 進位數，
    /// 請改用 `is_ascii_digit` 或 `is_digit`。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`UnicodeData.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/UnicodeData.txt
    ///
    /// # Examples
    ///
    /// 基本用法：
    ///
    /// ```
    /// assert!('٣'.is_numeric());
    /// assert!('7'.is_numeric());
    /// assert!('৬'.is_numeric());
    /// assert!('¾'.is_numeric());
    /// assert!('①'.is_numeric());
    /// assert!(!'K'.is_numeric());
    /// assert!(!'و'.is_numeric());
    /// assert!(!'藏'.is_numeric());
    /// assert!(!'三'.is_numeric());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn is_numeric(self) -> bool {
        match self {
            '0'..='9' => true,
            c => c > '\x7f' && unicode::N(c),
        }
    }

    /// 回傳一個迭代器，產生此 `char` 的小寫對應字元（一個或多個 `char`）。
    ///
    /// 若此 `char` 沒有小寫對應，迭代器則產生相同的 `char`。
    ///
    /// 若此 `char` 具有 [Unicode 字元資料庫][ucd] [`UnicodeData.txt`] 中給定的
    /// 一對一小寫對應，迭代器則產生該 `char`。
    ///
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`UnicodeData.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/UnicodeData.txt
    ///
    /// 若此 `char` 需要特殊處理（例如多個 `char`），迭代器則產生
    /// [`SpecialCasing.txt`] 中給定的 `char`。
    ///
    /// [`SpecialCasing.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/SpecialCasing.txt
    ///
    /// 此操作對所有字元執行無條件的映射，不進行定制化調整。
    /// 亦即，轉換與上下文和語言無關。
    ///
    /// 在 [Unicode 標準][Unicode Standard]中，第 4 章（字元屬性）討論大小寫映射
    /// 的一般情況，第 3 章（一致性）討論大小寫轉換的預設演算法。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    ///
    /// # Examples
    ///
    /// 作為迭代器使用：
    ///
    /// ```
    /// for c in 'İ'.to_lowercase() {
    ///     print!("{c}");
    /// }
    /// println!();
    /// ```
    ///
    /// 直接使用 `println!`：
    ///
    /// ```
    /// println!("{}", 'İ'.to_lowercase());
    /// ```
    ///
    /// 兩者等效於：
    ///
    /// ```
    /// println!("i\u{307}");
    /// ```
    ///
    /// 使用 [`to_string`](../std/string/trait.ToString.html#tymethod.to_string)：
    ///
    /// ```
    /// assert_eq!('C'.to_lowercase().to_string(), "c");
    ///
    /// // 有時結果不止一個字元：
    /// assert_eq!('İ'.to_lowercase().to_string(), "i\u{307}");
    ///
    /// // 沒有同時具有大寫和小寫的字元
    /// // 會轉換為它自身。
    /// assert_eq!('山'.to_lowercase().to_string(), "山");
    /// ```
    #[must_use = "this returns the lowercase character as a new iterator, \
                  without modifying the original"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn to_lowercase(self) -> ToLowercase {
        ToLowercase(CaseMappingIter::new(conversions::to_lower(self)))
    }

    /// 回傳一個迭代器，產生此 `char` 的大寫對應字元（一個或多個 `char`）。
    ///
    /// 若此 `char` 沒有大寫對應，迭代器則產生相同的 `char`。
    ///
    /// 若此 `char` 具有 [Unicode 字元資料庫][ucd] [`UnicodeData.txt`] 中給定的
    /// 一對一大寫對應，迭代器則產生該 `char`。
    ///
    /// [ucd]: https://www.unicode.org/reports/tr44/
    /// [`UnicodeData.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/UnicodeData.txt
    ///
    /// 若此 `char` 需要特殊處理（例如多個 `char`），迭代器則產生
    /// [`SpecialCasing.txt`] 中給定的 `char`。
    ///
    /// [`SpecialCasing.txt`]: https://www.unicode.org/Public/UCD/latest/ucd/SpecialCasing.txt
    ///
    /// 此操作對所有字元執行無條件的映射，不進行定制化調整。
    /// 亦即，轉換與上下文和語言無關。
    ///
    /// 在 [Unicode 標準][Unicode Standard]中，第 4 章（字元屬性）討論大小寫映射
    /// 的一般情況，第 3 章（一致性）討論大小寫轉換的預設演算法。
    ///
    /// [Unicode Standard]: https://www.unicode.org/versions/latest/
    ///
    /// # Examples
    /// `'ﬅ'`（U+FB05）是一個 Unicode 碼點（合字），在大寫時映射為 "ST"。
    ///
    /// 作為迭代器使用：
    ///
    /// ```
    /// for c in 'ﬅ'.to_uppercase() {
    ///     print!("{c}");
    /// }
    /// println!();
    /// ```
    ///
    /// 直接使用 `println!`：
    ///
    /// ```
    /// println!("{}", 'ﬅ'.to_uppercase());
    /// ```
    ///
    /// 兩者等效於：
    ///
    /// ```
    /// println!("ST");
    /// ```
    ///
    /// 使用 [`to_string`](../std/string/trait.ToString.html#tymethod.to_string)：
    ///
    /// ```
    /// assert_eq!('c'.to_uppercase().to_string(), "C");
    ///
    /// // 有時結果不止一個字元：
    /// assert_eq!('ﬅ'.to_uppercase().to_string(), "ST");
    ///
    /// // 沒有同時具有大寫和小寫的字元
    /// // 會轉換為它自身。
    /// assert_eq!('山'.to_uppercase().to_string(), "山");
    /// ```
    ///
    /// # 語言區域注意事項
    ///
    /// 在土耳其語中，拉丁字母 'i' 的等效字有五种形式，而非兩種：
    ///
    /// * '無點型': I / ı，有時寫作 ï
    /// * '有點型': İ / i
    ///
    /// 注意，小寫有點的 'i' 與拉丁字母相同。因此：
    ///
    /// ```
    /// let upper_i = 'i'.to_uppercase().to_string();
    /// ```
    ///
    /// `upper_i` 的値取決於文字的語言：如果我們使用 `en-US`，應為 `"I"`，
    /// 但如果使用 `tr_TR`，應為 `"İ"`。`to_uppercase()` 不考慮這點，因此：
    ///
    /// ```
    /// let upper_i = 'i'.to_uppercase().to_string();
    ///
    /// assert_eq!(upper_i, "I");
    /// ```
    ///
    /// 這在所有語言中均成立。
    #[must_use = "this returns the uppercase character as a new iterator, \
                  without modifying the original"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn to_uppercase(self) -> ToUppercase {
        ToUppercase(CaseMappingIter::new(conversions::to_upper(self)))
    }

    /// 檢查字元值是否在 ASCII 範圍內。
    ///
    /// # Examples
    ///
    /// ```
    /// let ascii = 'a';
    /// let non_ascii = '❤';
    ///
    /// assert!(ascii.is_ascii());
    /// assert!(!non_ascii.is_ascii());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_methods_on_intrinsics", since = "1.23.0")]
    #[rustc_const_stable(feature = "const_char_is_ascii", since = "1.32.0")]
    #[rustc_diagnostic_item = "char_is_ascii"]
    #[inline]
    pub const fn is_ascii(&self) -> bool {
        *self as u32 <= 0x7F
    }

    /// 若字元在 ASCII 範圍內則回傳 `Some`，否則回傳 `None`。
    ///
    /// 當您要將字元小傳給可接受 [`ascii::Char`] 的地方時，
    /// 應優先使用此方法而非 [`Self::is_ascii`]，
    /// 這樣就不需要在小傳後再次自行檢查是否為 ASCII。
    #[must_use]
    #[unstable(feature = "ascii_char", issue = "110998")]
    #[inline]
    pub const fn as_ascii(&self) -> Option<ascii::Char> {
        if self.is_ascii() {
            // SAFETY: Just checked that this is ASCII.
            Some(unsafe { ascii::Char::from_u8_unchecked(*self as u8) })
        } else {
            None
        }
    }

    /// 將此 char 轉換為 [ASCII 字元](`ascii::Char`)，不檢查是否有效。
    ///
    /// # Safety
    ///
    /// 此 char 必須在 ASCII 範圍內，否則為未定義行為（UB）。
    #[must_use]
    #[unstable(feature = "ascii_char", issue = "110998")]
    #[inline]
    pub const unsafe fn as_ascii_unchecked(&self) -> ascii::Char {
        assert_unsafe_precondition!(
            check_library_ub,
            "as_ascii_unchecked requires that the char is valid ASCII",
            (it: &char = self) => it.is_ascii()
        );

        // SAFETY: the caller promised that this char is ASCII.
        unsafe { ascii::Char::from_u8_unchecked(*self as u8) }
    }

    /// 返回字元對應的 ASCII 大寫副本。
    ///
    /// ASCII 字母 'a' 到 'z' 映射為 'A' 到 'Z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要就地將字元轉為大寫，請使用 [`make_ascii_uppercase()`]。
    ///
    /// 若要除 ASCII 字元外還要轉換非 ASCII 字元，請使用 [`to_uppercase()`]。
    ///
    /// # Examples
    ///
    /// ```
    /// let ascii = 'a';
    /// let non_ascii = '❤';
    ///
    /// assert_eq!('A', ascii.to_ascii_uppercase());
    /// assert_eq!('❤', non_ascii.to_ascii_uppercase());
    /// ```
    ///
    /// [`make_ascii_uppercase()`]: #method.make_ascii_uppercase
    /// [`to_uppercase()`]: #method.to_uppercase
    #[must_use = "to uppercase the value in-place, use `make_ascii_uppercase()`"]
    #[stable(feature = "ascii_methods_on_intrinsics", since = "1.23.0")]
    #[rustc_const_stable(feature = "const_ascii_methods_on_intrinsics", since = "1.52.0")]
    #[inline]
    pub const fn to_ascii_uppercase(&self) -> char {
        if self.is_ascii_lowercase() {
            (*self as u8).ascii_change_case_unchecked() as char
        } else {
            *self
        }
    }

    /// 返回字元對應的 ASCII 小寫副本。
    ///
    /// ASCII 字母 'A' 到 'Z' 映射為 'a' 到 'z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要就地將字元轉為小寫，請使用 [`make_ascii_lowercase()`]。
    ///
    /// 若要除 ASCII 字元外還要轉換非 ASCII 字元，請使用 [`to_lowercase()`]。
    ///
    /// # Examples
    ///
    /// ```
    /// let ascii = 'A';
    /// let non_ascii = '❤';
    ///
    /// assert_eq!('a', ascii.to_ascii_lowercase());
    /// assert_eq!('❤', non_ascii.to_ascii_lowercase());
    /// ```
    ///
    /// [`make_ascii_lowercase()`]: #method.make_ascii_lowercase
    /// [`to_lowercase()`]: #method.to_lowercase
    #[must_use = "to lowercase the value in-place, use `make_ascii_lowercase()`"]
    #[stable(feature = "ascii_methods_on_intrinsics", since = "1.23.0")]
    #[rustc_const_stable(feature = "const_ascii_methods_on_intrinsics", since = "1.52.0")]
    #[inline]
    pub const fn to_ascii_lowercase(&self) -> char {
        if self.is_ascii_uppercase() {
            (*self as u8).ascii_change_case_unchecked() as char
        } else {
            *self
        }
    }

    /// 檢查兩個字元對應的 ASCII 大小寫不敏感等效性。
    ///
    /// 等效於 <code>[to_ascii_lowercase]\(a) == [to_ascii_lowercase]\(b)</code>。
    ///
    /// # Examples
    ///
    /// ```
    /// let upper_a = 'A';
    /// let lower_a = 'a';
    /// let lower_z = 'z';
    ///
    /// assert!(upper_a.eq_ignore_ascii_case(&lower_a));
    /// assert!(upper_a.eq_ignore_ascii_case(&upper_a));
    /// assert!(!upper_a.eq_ignore_ascii_case(&lower_z));
    /// ```
    ///
    /// [to_ascii_lowercase]: #method.to_ascii_lowercase
    #[stable(feature = "ascii_methods_on_intrinsics", since = "1.23.0")]
    #[rustc_const_stable(feature = "const_ascii_methods_on_intrinsics", since = "1.52.0")]
    #[inline]
    pub const fn eq_ignore_ascii_case(&self, other: &char) -> bool {
        self.to_ascii_lowercase() == other.to_ascii_lowercase()
    }

    /// 就地將此型別轉換為對應的 ASCII 大寫形式。
    ///
    /// ASCII 字母 'a' 到 'z' 映射為 'A' 到 'Z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要回傳新的大寫字元而不修改現有字元，請使用
    /// [`to_ascii_uppercase()`]。
    ///
    /// # Examples
    ///
    /// ```
    /// let mut ascii = 'a';
    ///
    /// ascii.make_ascii_uppercase();
    ///
    /// assert_eq!('A', ascii);
    /// ```
    ///
    /// [`to_ascii_uppercase()`]: #method.to_ascii_uppercase
    #[stable(feature = "ascii_methods_on_intrinsics", since = "1.23.0")]
    #[rustc_const_stable(feature = "const_make_ascii", since = "1.84.0")]
    #[inline]
    pub const fn make_ascii_uppercase(&mut self) {
        *self = self.to_ascii_uppercase();
    }

    /// 就地將此型別轉換為對應的 ASCII 小寫形式。
    ///
    /// ASCII 字母 'A' 到 'Z' 映射為 'a' 到 'z'，
    /// 但非 ASCII 字母保持不變。
    ///
    /// 若要回傳新的小寫字元而不修改現有字元，請使用
    /// [`to_ascii_lowercase()`]。
    ///
    /// # Examples
    ///
    /// ```
    /// let mut ascii = 'A';
    ///
    /// ascii.make_ascii_lowercase();
    ///
    /// assert_eq!('a', ascii);
    /// ```
    ///
    /// [`to_ascii_lowercase()`]: #method.to_ascii_lowercase
    #[stable(feature = "ascii_methods_on_intrinsics", since = "1.23.0")]
    #[rustc_const_stable(feature = "const_make_ascii", since = "1.84.0")]
    #[inline]
    pub const fn make_ascii_lowercase(&mut self) {
        *self = self.to_ascii_lowercase();
    }

    /// 檢查字元值是否為 ASCII 字母字元：
    ///
    /// - U+0041 'A' ..= U+005A 'Z'，或
    /// - U+0061 'a' ..= U+007A 'z'。
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(uppercase_a.is_ascii_alphabetic());
    /// assert!(uppercase_g.is_ascii_alphabetic());
    /// assert!(a.is_ascii_alphabetic());
    /// assert!(g.is_ascii_alphabetic());
    /// assert!(!zero.is_ascii_alphabetic());
    /// assert!(!percent.is_ascii_alphabetic());
    /// assert!(!space.is_ascii_alphabetic());
    /// assert!(!lf.is_ascii_alphabetic());
    /// assert!(!esc.is_ascii_alphabetic());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_alphabetic(&self) -> bool {
        matches!(*self, 'A'..='Z' | 'a'..='z')
    }

    /// 檢查字元值是否為 ASCII 大寫字元：
    /// U+0041 'A' ..= U+005A 'Z'。
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(uppercase_a.is_ascii_uppercase());
    /// assert!(uppercase_g.is_ascii_uppercase());
    /// assert!(!a.is_ascii_uppercase());
    /// assert!(!g.is_ascii_uppercase());
    /// assert!(!zero.is_ascii_uppercase());
    /// assert!(!percent.is_ascii_uppercase());
    /// assert!(!space.is_ascii_uppercase());
    /// assert!(!lf.is_ascii_uppercase());
    /// assert!(!esc.is_ascii_uppercase());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_uppercase(&self) -> bool {
        matches!(*self, 'A'..='Z')
    }

    /// 檢查字元值是否為 ASCII 小寫字元：
    /// U+0061 'a' ..= U+007A 'z'。
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(!uppercase_a.is_ascii_lowercase());
    /// assert!(!uppercase_g.is_ascii_lowercase());
    /// assert!(a.is_ascii_lowercase());
    /// assert!(g.is_ascii_lowercase());
    /// assert!(!zero.is_ascii_lowercase());
    /// assert!(!percent.is_ascii_lowercase());
    /// assert!(!space.is_ascii_lowercase());
    /// assert!(!lf.is_ascii_lowercase());
    /// assert!(!esc.is_ascii_lowercase());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_lowercase(&self) -> bool {
        matches!(*self, 'a'..='z')
    }

    /// 檢查字元值是否為 ASCII 字母數字字元：
    ///
    /// - U+0041 'A' ..= U+005A 'Z'，或
    /// - U+0061 'a' ..= U+007A 'z'，或
    /// - U+0030 '0' ..= U+0039 '9'。
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(uppercase_a.is_ascii_alphanumeric());
    /// assert!(uppercase_g.is_ascii_alphanumeric());
    /// assert!(a.is_ascii_alphanumeric());
    /// assert!(g.is_ascii_alphanumeric());
    /// assert!(zero.is_ascii_alphanumeric());
    /// assert!(!percent.is_ascii_alphanumeric());
    /// assert!(!space.is_ascii_alphanumeric());
    /// assert!(!lf.is_ascii_alphanumeric());
    /// assert!(!esc.is_ascii_alphanumeric());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_alphanumeric(&self) -> bool {
        matches!(*self, '0'..='9') | matches!(*self, 'A'..='Z') | matches!(*self, 'a'..='z')
    }

    /// 檢查字元值是否為 ASCII 十進位數字：
    /// U+0030 '0' ..= U+0039 '9'。
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(!uppercase_a.is_ascii_digit());
    /// assert!(!uppercase_g.is_ascii_digit());
    /// assert!(!a.is_ascii_digit());
    /// assert!(!g.is_ascii_digit());
    /// assert!(zero.is_ascii_digit());
    /// assert!(!percent.is_ascii_digit());
    /// assert!(!space.is_ascii_digit());
    /// assert!(!lf.is_ascii_digit());
    /// assert!(!esc.is_ascii_digit());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_digit(&self) -> bool {
        matches!(*self, '0'..='9')
    }

    /// 檢查字元值是否為 ASCII 八進位數字：
    /// U+0030 '0' ..= U+0037 '7'。
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(is_ascii_octdigit)]
    ///
    /// let uppercase_a = 'A';
    /// let a = 'a';
    /// let zero = '0';
    /// let seven = '7';
    /// let nine = '9';
    /// let percent = '%';
    /// let lf = '\n';
    ///
    /// assert!(!uppercase_a.is_ascii_octdigit());
    /// assert!(!a.is_ascii_octdigit());
    /// assert!(zero.is_ascii_octdigit());
    /// assert!(seven.is_ascii_octdigit());
    /// assert!(!nine.is_ascii_octdigit());
    /// assert!(!percent.is_ascii_octdigit());
    /// assert!(!lf.is_ascii_octdigit());
    /// ```
    #[must_use]
    #[unstable(feature = "is_ascii_octdigit", issue = "101288")]
    #[inline]
    pub const fn is_ascii_octdigit(&self) -> bool {
        matches!(*self, '0'..='7')
    }

    /// 檢查字元值是否為 ASCII 十六進位數字：
    ///
    /// - U+0030 '0' ..= U+0039 '9'，或
    /// - U+0041 'A' ..= U+0046 'F'，或
    /// - U+0061 'a' ..= U+0066 'f'。
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(uppercase_a.is_ascii_hexdigit());
    /// assert!(!uppercase_g.is_ascii_hexdigit());
    /// assert!(a.is_ascii_hexdigit());
    /// assert!(!g.is_ascii_hexdigit());
    /// assert!(zero.is_ascii_hexdigit());
    /// assert!(!percent.is_ascii_hexdigit());
    /// assert!(!space.is_ascii_hexdigit());
    /// assert!(!lf.is_ascii_hexdigit());
    /// assert!(!esc.is_ascii_hexdigit());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_hexdigit(&self) -> bool {
        matches!(*self, '0'..='9') | matches!(*self, 'A'..='F') | matches!(*self, 'a'..='f')
    }

    /// 檢查字元值是否為 ASCII 標點符號字元：
    ///
    /// - U+0021 ..= U+002F `! " # $ % & ' ( ) * + , - . /`，或
    /// - U+003A ..= U+0040 `: ; < = > ? @`，或
    /// - U+005B ..= U+0060 ``[ \ ] ^ _ ` ``，或
    /// - U+007B ..= U+007E `{ | } ~`
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(!uppercase_a.is_ascii_punctuation());
    /// assert!(!uppercase_g.is_ascii_punctuation());
    /// assert!(!a.is_ascii_punctuation());
    /// assert!(!g.is_ascii_punctuation());
    /// assert!(!zero.is_ascii_punctuation());
    /// assert!(percent.is_ascii_punctuation());
    /// assert!(!space.is_ascii_punctuation());
    /// assert!(!lf.is_ascii_punctuation());
    /// assert!(!esc.is_ascii_punctuation());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_punctuation(&self) -> bool {
        matches!(*self, '!'..='/')
            | matches!(*self, ':'..='@')
            | matches!(*self, '['..='`')
            | matches!(*self, '{'..='~')
    }

    /// 檢查字元值是否為 ASCII 圖形字元：
    /// U+0021 '!' ..= U+007E '~'。
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(uppercase_a.is_ascii_graphic());
    /// assert!(uppercase_g.is_ascii_graphic());
    /// assert!(a.is_ascii_graphic());
    /// assert!(g.is_ascii_graphic());
    /// assert!(zero.is_ascii_graphic());
    /// assert!(percent.is_ascii_graphic());
    /// assert!(!space.is_ascii_graphic());
    /// assert!(!lf.is_ascii_graphic());
    /// assert!(!esc.is_ascii_graphic());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_graphic(&self) -> bool {
        matches!(*self, '!'..='~')
    }

    /// 檢查字元值是否為 ASCII 空白字元：
    /// U+0020 SPACE、U+0009 HORIZONTAL TAB、U+000A LINE FEED、
    /// U+000C FORM FEED 或 U+000D CARRIAGE RETURN。
    ///
    /// Rust 使用 WhatWG Infra 標準對 [ASCII 空白][infra-aw] 的定義。
    /// 還有其他幾種廣泛使用的定義。例如，[POSIX 區域設定][pct]除了上述
    /// 所有字元外還包含 U+000B VERTICAL TAB，
    /// 但——在同一規格中——[Bourne shell 中「欄位分割」的預設規則][bfs]
    /// *僅*將空格、水平制表符和换行符視為空白。
    ///
    /// 如果您正在撰寫處理現有檔案格式的程式，請在使用此函式前
    /// 檢查該格式對空白的定義。
    ///
    /// [infra-aw]: https://infra.spec.whatwg.org/#ascii-whitespace
    /// [pct]: https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap07.html#tag_07_03_01
    /// [bfs]: https://pubs.opengroup.org/onlinepubs/9699919799/utilities/V3_chap02.html#tag_18_06_05
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(!uppercase_a.is_ascii_whitespace());
    /// assert!(!uppercase_g.is_ascii_whitespace());
    /// assert!(!a.is_ascii_whitespace());
    /// assert!(!g.is_ascii_whitespace());
    /// assert!(!zero.is_ascii_whitespace());
    /// assert!(!percent.is_ascii_whitespace());
    /// assert!(space.is_ascii_whitespace());
    /// assert!(lf.is_ascii_whitespace());
    /// assert!(!esc.is_ascii_whitespace());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_whitespace(&self) -> bool {
        matches!(*self, '\t' | '\n' | '\x0C' | '\r' | ' ')
    }

    /// 檢查字元值是否為 ASCII 控制字元：
    /// U+0000 NUL ..= U+001F UNIT SEPARATOR 或 U+007F DELETE。
    /// 注意，大多數 ASCII 空白字元是控制字元，但 SPACE 不是。
    ///
    /// # Examples
    ///
    /// ```
    /// let uppercase_a = 'A';
    /// let uppercase_g = 'G';
    /// let a = 'a';
    /// let g = 'g';
    /// let zero = '0';
    /// let percent = '%';
    /// let space = ' ';
    /// let lf = '\n';
    /// let esc = '\x1b';
    ///
    /// assert!(!uppercase_a.is_ascii_control());
    /// assert!(!uppercase_g.is_ascii_control());
    /// assert!(!a.is_ascii_control());
    /// assert!(!g.is_ascii_control());
    /// assert!(!zero.is_ascii_control());
    /// assert!(!percent.is_ascii_control());
    /// assert!(!space.is_ascii_control());
    /// assert!(lf.is_ascii_control());
    /// assert!(esc.is_ascii_control());
    /// ```
    #[must_use]
    #[stable(feature = "ascii_ctype_on_intrinsics", since = "1.24.0")]
    #[rustc_const_stable(feature = "const_ascii_ctype_on_intrinsics", since = "1.47.0")]
    #[inline]
    pub const fn is_ascii_control(&self) -> bool {
        matches!(*self, '\0'..='\x1F' | '\x7F')
    }
}

pub(crate) struct EscapeDebugExtArgs {
    /// Escape Extended Grapheme codepoints?
    pub(crate) escape_grapheme_extended: bool,

    /// Escape single quotes?
    pub(crate) escape_single_quote: bool,

    /// Escape double quotes?
    pub(crate) escape_double_quote: bool,
}

impl EscapeDebugExtArgs {
    pub(crate) const ESCAPE_ALL: Self = Self {
        escape_grapheme_extended: true,
        escape_single_quote: true,
        escape_double_quote: true,
    };
}

#[inline]
#[must_use]
const fn len_utf8(code: u32) -> usize {
    match code {
        ..MAX_ONE_B => 1,
        ..MAX_TWO_B => 2,
        ..MAX_THREE_B => 3,
        _ => 4,
    }
}

#[inline]
#[must_use]
const fn len_utf16(code: u32) -> usize {
    if (code & 0xFFFF) == code { 1 } else { 2 }
}

/// 將原始 `u32` 値編碼為 UTF-8 寫入提供的位元組緩衝區，
/// 然後回傳包含已編碼字元的緩衝區子切片。
///
/// 與 `char::encode_utf8` 不同，此方法還處理代理對範圍內的碼點。
/// （在代理對範圍內建立 `char` 為未定義行為（UB）。）
/// 結果是有效的 [廣義 UTF-8][generalized UTF-8]，但不是有效的 UTF-8。
///
/// [generalized UTF-8]: https://simonsapin.github.io/wtf-8/#generalized-utf8
///
/// # Panics
///
/// 若緩衝區不夠大則發生 panic。
/// 長度為四的緩衝區足夠編碼任何 `char`。
#[unstable(feature = "char_internals", reason = "exposed only for libstd", issue = "none")]
#[doc(hidden)]
#[inline]
pub const fn encode_utf8_raw(code: u32, dst: &mut [u8]) -> &mut [u8] {
    let len = len_utf8(code);
    if dst.len() < len {
        const_panic!(
            "encode_utf8: buffer does not have enough bytes to encode code point",
            "encode_utf8: need {len} bytes to encode U+{code:04X} but buffer has just {dst_len}",
            code: u32 = code,
            len: usize = len,
            dst_len: usize = dst.len(),
        );
    }

    // SAFETY: `dst` is checked to be at least the length needed to encode the codepoint.
    unsafe { encode_utf8_raw_unchecked(code, dst.as_mut_ptr()) };

    // SAFETY: `<&mut [u8]>::as_mut_ptr` is guaranteed to return a valid pointer and `len` has been tested to be within bounds.
    unsafe { slice::from_raw_parts_mut(dst.as_mut_ptr(), len) }
}

/// 將原始 `u32` 値編碼為 UTF-8 寫入 `dst` 指向的位元組緩衝區。
///
/// 與 `char::encode_utf8` 不同，此方法還處理代理對範圍內的碼點。
/// （在代理對範圍內建立 `char` 為未定義行為（UB）。）
/// 結果是有效的 [廣義 UTF-8][generalized UTF-8]，但不是有效的 UTF-8。
///
/// [generalized UTF-8]: https://simonsapin.github.io/wtf-8/#generalized-utf8
///
/// # Safety
///
/// 若 `dst` 指向的緩衝區不夠大以容納編碼後的碼點，則行為未定義。
/// 長度為四的緩衝區足夠編碼任何 `char`。
///
/// 若需此函式的安全版本，請參閱 [`encode_utf8_raw`] 函式。
#[unstable(feature = "char_internals", reason = "exposed only for libstd", issue = "none")]
#[doc(hidden)]
#[inline]
pub const unsafe fn encode_utf8_raw_unchecked(code: u32, dst: *mut u8) {
    let len = len_utf8(code);
    // SAFETY: The caller must guarantee that the buffer pointed to by `dst`
    // is at least `len` bytes long.
    unsafe {
        if len == 1 {
            *dst = code as u8;
            return;
        }

        let last1 = (code >> 0 & 0x3F) as u8 | TAG_CONT;
        let last2 = (code >> 6 & 0x3F) as u8 | TAG_CONT;
        let last3 = (code >> 12 & 0x3F) as u8 | TAG_CONT;
        let last4 = (code >> 18 & 0x3F) as u8 | TAG_FOUR_B;

        if len == 2 {
            *dst = last2 | TAG_TWO_B;
            *dst.add(1) = last1;
            return;
        }

        if len == 3 {
            *dst = last3 | TAG_THREE_B;
            *dst.add(1) = last2;
            *dst.add(2) = last1;
            return;
        }

        *dst = last4;
        *dst.add(1) = last3;
        *dst.add(2) = last2;
        *dst.add(3) = last1;
    }
}

/// 將原始 `u32` 値編碼為原生位元組序 UTF-16 寫入提供的 `u16` 緩衝區，
/// 然後回傳包含已編碼字元的緩衝區子切片。
///
/// 與 `char::encode_utf16` 不同，此方法還處理代理對範圍內的碼點。
/// （在代理對範圍內建立 `char` 為未定義行為（UB）。）
///
/// # Panics
///
/// 若緩衝區不夠大則發生 panic。
/// 長度為 2 的緩衝區足夠編碼任何 `char`。
#[unstable(feature = "char_internals", reason = "exposed only for libstd", issue = "none")]
#[doc(hidden)]
#[inline]
pub const fn encode_utf16_raw(mut code: u32, dst: &mut [u16]) -> &mut [u16] {
    let len = len_utf16(code);
    match (len, &mut *dst) {
        (1, [a, ..]) => {
            *a = code as u16;
        }
        (2, [a, b, ..]) => {
            code -= 0x1_0000;
            *a = (code >> 10) as u16 | 0xD800;
            *b = (code & 0x3FF) as u16 | 0xDC00;
        }
        _ => {
            const_panic!(
                "encode_utf16: buffer does not have enough bytes to encode code point",
                "encode_utf16: need {len} bytes to encode U+{code:04X} but buffer has just {dst_len}",
                code: u32 = code,
                len: usize = len,
                dst_len: usize = dst.len(),
            )
        }
    };
    // SAFETY: `<&mut [u16]>::as_mut_ptr` is guaranteed to return a valid pointer and `len` has been tested to be within bounds.
    unsafe { slice::from_raw_parts_mut(dst.as_mut_ptr(), len) }
}
