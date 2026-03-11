//! 將十進位字串轉換為 IEEE 754 二進位浮點數。
//!
//! # 問題陳述
//!
//! 給定一個十進位字串，例如 `12.34e56`。此字串由整數部分（`12`）、
//! 小數部分（`34`）和指數部分（`56`）組成。所有部分均為可選，
//! 缺少時解釋為預設值（1 或 0）。
//!
//! 我們尋找最接近十進位字串精確值的 IEEE 754 浮點數。眾所周知，
//! 許多十進位字串在二進位中沒有有限表示，因此我們四捨五入到最後一位的 0.5 個單位
//!（換言之，盡可能精確）。對於恰好位於兩個相鄰浮點數中間的十進位值（平局），
//! 使用半偶捨入（half-to-even）策略，也稱為銀行家捨入。
//!
//! 不用說，這在實作複雜度和 CPU 週期方面都相當困難。
//!
//! # 實作
//!
//! 首先，我們忽略符號。或者說，我們在轉換過程的最開始移除符號，並在最後重新套用。
//! 這在所有邊界情況下都是正確的，因為 IEEE 浮點數關於零對稱，取反僅翻轉第一個位元。
//!
//! 然後我們通過調整指數來移除小數點：從概念上講，`12.34e56` 變為 `1234e54`，
//! 我們用正整數 `f = 1234` 和整數 `e = 54` 來描述它。
//! `(f, e)` 表示法幾乎被解析階段之後的所有程式碼使用。
//!
//! 然後我們嘗試一長串逐漸更通用且更昂貴的特殊情況，使用機器大小的整數和
//! 小型固定大小的浮點數（先嘗試 `f32`/`f64`，然後嘗試具有 64 位元有效數的型別）。
//! 擴展精度演算法使用 Eisel-Lemire 演算法，該演算法使用 128 位元（或 192 位元）表示，
//! 能夠準確且快速地計算絕大多數浮點數。當所有這些都失敗時，我們採用大型十進位表示，
//! 將數字移位到範圍內，計算高位有效位元並精確四捨五入到最近的表示。
//!
//! 另一個需要注意的方面是 ``RawFloat`` trait，幾乎所有函式都以此為參數化。
//! 有人可能認為解析為 `f64` 後將結果轉型為 `f32` 就足夠了。
//! 不幸的是，現實並非如此，這與使用二進位或半偶捨入無關。
//!
//! 例如考慮兩種型別 `d2` 和 `d4`，分別表示具有兩位和四位十進位數字的型別，
//! 並以 "0.01499" 為輸入。假設使用半進位捨入。直接捨入到兩位十進位數字得到 `0.01`，
//! 但如果先捨入到四位數字，我們得到 `0.0150`，然後捨入到 `0.02`。
//! 同樣的原理也適用於其他操作，如果想要 0.5 ULP 的精度，
//! 需要在*完全精度*下做*一切*，並在*最後只捨入一次*，同時考慮所有截斷的位元。
//!
//! 主要地，此模組及其子模組實作了以下論文中描述的演算法：
//! "Number Parsing at a Gigabyte per Second"，線上可取得：
//! <https://arxiv.org/abs/2101.11408>。
//!
//! # 其他
//!
//! 轉換*絕不*應該引發 panic。程式碼中有斷言和明確的 panic，
//! 但它們不應該被觸發，僅用作內部健全性檢查。任何 panic 都應視為錯誤。
//!
//! 有單元測試，但它們在確保正確性方面嚴重不足，只覆蓋了一小部分可能的錯誤。
//! 更廣泛的測試位於 `src/tools/test-float-parse` 目錄中的 Rust 程式中。
//!
//! 關於整數溢位的說明：此檔案的許多部分對十進位指數 `e` 進行算術運算。
//! 主要地，我們移動小數點：在第一個十進位數字之前，在最後一個十進位數字之後，等等。
//! 如果不謹慎，這可能會溢位。我們依賴解析子模組只提供足夠小的指數，
//! 其中「足夠」的意思是「使得指數 +/- 十進位數字數量適合 64 位元整數」。
//! 更大的指數是被接受的，但我們不對它們進行算術運算，它們會立即轉換為
//! {正,負} {零,無窮大}。
//!
//! # 符號說明
//!
//! 此模組使用與 Lemire 論文相同的符號：
//!
//! - `m`：二進位尾數；始終非負
//! - `p`：二進位指數；帶符號整數
//! - `w`：十進位有效數；始終非負
//! - `q`：十進位指數；帶符號整數
//!
//! 這給出二進位浮點數 `m * 2^p`，對應十進位等價為 `w * 10^q`。

#![doc(hidden)]
#![unstable(
    feature = "dec2flt",
    reason = "internal routines only exposed for testing",
    issue = "none"
)]

use self::common::BiasedFp;
use self::float::RawFloat;
use self::lemire::compute_float;
use self::parse::{parse_inf_nan, parse_number};
use self::slow::parse_long_mantissa;
use crate::error::Error;
use crate::fmt;
use crate::str::FromStr;

mod common;
pub mod decimal;
pub mod decimal_seq;
mod fpu;
mod slow;
mod table;
// float is used in flt2dec, and all are used in unit tests.
pub mod float;
pub mod lemire;
pub mod parse;

macro_rules! from_str_float_impl {
    ($t:ty) => {
        #[stable(feature = "rust1", since = "1.0.0")]
        impl FromStr for $t {
            type Err = ParseFloatError;

            /// 將十進位（基數為 10）的字串轉換為浮點數。
            /// 接受可選的十進位指數。
            ///
            /// 此函式接受如下格式的字串：
            ///
            /// * '3.14'
            /// * '-3.14'
            /// * '2.5E10'，或等效地，'2.5e10'
            /// * '2.5E-10'
            /// * '5.'
            /// * '.5'，或等效地，'0.5'
            /// * '7'
            /// * '007'
            /// * 'inf', '-inf', '+infinity', 'NaN'
            ///
            /// 注意，字母字元不區分大小寫。
            ///
            /// 開頭或結尾有空白字元表示錯誤。
            ///
            /// # 語法
            ///
            /// 所有轉為小寫後符合以下 [EBNF] 語法的字串都將回傳 [`Ok`]：
            ///
            /// ```txt
            /// Float  ::= Sign? ( 'inf' | 'infinity' | 'nan' | Number )
            /// Number ::= ( Digit+ |
            ///              Digit+ '.' Digit* |
            ///              Digit* '.' Digit+ ) Exp?
            /// Exp    ::= 'e' Sign? Digit+
            /// Sign   ::= [+-]
            /// Digit  ::= [0-9]
            /// ```
            ///
            /// [EBNF]: https://www.w3.org/TR/REC-xml/#sec-notation
            ///
            /// # 參數
            ///
            /// * src - 一個字串
            ///
            /// # 回傳值
            ///
            /// 若字串不表示有效數字，回傳 `Err(ParseFloatError)`。
            /// 否則，回傳 `Ok(n)`，其中 `n` 是最接近 `src` 所表示數字的
            /// 可表示浮點數（遵循與原始操作結果相同的捨入規則）。
            // We add the `#[inline(never)]` attribute, since its content will
            // be filled with that of `dec2flt`, which has #[inline(always)].
            // Since `dec2flt` is generic, a normal inline attribute on this function
            // with `dec2flt` having no attributes results in heavily repeated
            // generation of `dec2flt`, despite the fact only a maximum of 2
            // possible instances can ever exist. Adding #[inline(never)] avoids this.
            #[inline(never)]
            fn from_str(src: &str) -> Result<Self, ParseFloatError> {
                dec2flt(src)
            }
        }
    };
}

#[cfg(target_has_reliable_f16)]
from_str_float_impl!(f16);
from_str_float_impl!(f32);
from_str_float_impl!(f64);

// FIXME(f16_f128): A fallback is used when the backend+target does not support f16 well, in order
// to avoid ICEs.

#[cfg(not(target_has_reliable_f16))]
impl FromStr for f16 {
    type Err = ParseFloatError;

    #[inline]
    fn from_str(_src: &str) -> Result<Self, ParseFloatError> {
        unimplemented!("requires target_has_reliable_f16")
    }
}

/// 解析浮點數時可能回傳的錯誤型別。
///
/// 此錯誤用作 [`f32`] 和 [`f64`] 的 [`FromStr`] 實作的錯誤型別。
///
/// # 範例
///
/// ```
/// use std::str::FromStr;
///
/// if let Err(e) = f64::from_str("a.12") {
///     println!("Failed conversion to f64: {e}");
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct ParseFloatError {
    kind: FloatErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum FloatErrorKind {
    Empty,
    Invalid,
}

#[stable(feature = "rust1", since = "1.0.0")]
impl Error for ParseFloatError {}

#[stable(feature = "rust1", since = "1.0.0")]
impl fmt::Display for ParseFloatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            FloatErrorKind::Empty => "cannot parse float from empty string",
            FloatErrorKind::Invalid => "invalid float literal",
        }
        .fmt(f)
    }
}

#[inline]
pub(super) fn pfe_empty() -> ParseFloatError {
    ParseFloatError { kind: FloatErrorKind::Empty }
}

// Used in unit tests, keep public.
// This is much better than making FloatErrorKind and ParseFloatError::kind public.
#[inline]
pub fn pfe_invalid() -> ParseFloatError {
    ParseFloatError { kind: FloatErrorKind::Invalid }
}

/// 將 `BiasedFp` 轉換為最接近的機器浮點型別。
fn biased_fp_to_float<F: RawFloat>(x: BiasedFp) -> F {
    let mut word = x.m;
    word |= (x.p_biased as u64) << F::SIG_BITS;
    F::from_u64_bits(word)
}

/// 將十進位字串轉換為浮點數。
#[inline(always)] // Will be inlined into a function with `#[inline(never)]`, see above
pub fn dec2flt<F: RawFloat>(s: &str) -> Result<F, ParseFloatError> {
    let mut s = s.as_bytes();
    let Some(&c) = s.first() else { return Err(pfe_empty()) };
    let negative = c == b'-';
    if c == b'-' || c == b'+' {
        s = &s[1..];
    }
    if s.is_empty() {
        return Err(pfe_invalid());
    }

    let mut num = match parse_number(s) {
        Some(r) => r,
        None if let Some(value) = parse_inf_nan(s, negative) => return Ok(value),
        None => return Err(pfe_invalid()),
    };
    num.negative = negative;
    if !cfg!(feature = "optimize_for_size") {
        if let Some(value) = num.try_fast_path::<F>() {
            return Ok(value);
        }
    }

    // If significant digits were truncated, then we can have rounding error
    // only if `mantissa + 1` produces a different result. We also avoid
    // redundantly using the Eisel-Lemire algorithm if it was unable to
    // correctly round on the first pass.
    let mut fp = compute_float::<F>(num.exponent, num.mantissa);
    if num.many_digits
        && fp.p_biased >= 0
        && fp != compute_float::<F>(num.exponent, num.mantissa + 1)
    {
        fp.p_biased = -1;
    }
    // Unable to correctly round the float using the Eisel-Lemire algorithm.
    // Fallback to a slower, but always correct algorithm.
    if fp.p_biased < 0 {
        fp = parse_long_mantissa::<F>(s);
    }

    let mut float = biased_fp_to_float::<F>(fp);
    if num.negative {
        float = -float;
    }
    Ok(float)
}
