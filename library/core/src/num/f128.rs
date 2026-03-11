//! `f128` 四倍精度浮點型別的常數。
//!
//! *[另請參閱 `f128` 基本型別][f128]。*
//!
//! 數學上重要的數值提供於 `consts` 子模組中。
//!
//! 對於直接在此模組中定義的常數
//!（與 `consts` 子模組中定義的常數相區別），
//! 新程式碼應改用直接定義在 `f128` 型別上的
//! 關聯常數。

#![unstable(feature = "f128", issue = "116909")]

use crate::convert::FloatToInt;
use crate::num::FpCategory;
use crate::panic::const_assert;
use crate::{intrinsics, mem};

/// 基本數學常數。
#[unstable(feature = "f128", issue = "116909")]
#[rustc_diagnostic_item = "f128_consts_mod"]
pub mod consts {
    // FIXME: replace with mathematical constants from cmath.

    /// 阿基米德常數（π）
    #[unstable(feature = "f128", issue = "116909")]
    pub const PI: f128 = 3.14159265358979323846264338327950288419716939937510582097494_f128;

    /// 全圓常數（τ）
    ///
    /// 等於 2π。
    #[unstable(feature = "f128", issue = "116909")]
    pub const TAU: f128 = 6.28318530717958647692528676655900576839433879875021164194989_f128;

    /// 黃金比例（φ）
    #[unstable(feature = "f128", issue = "116909")]
    pub const GOLDEN_RATIO: f128 =
        1.61803398874989484820458683436563811772030917980576286213545_f128;

    /// 歐拉-馬斯刻若尼常數（γ）
    #[unstable(feature = "f128", issue = "116909")]
    pub const EULER_GAMMA: f128 =
        0.577215664901532860606512090082402431042159335939923598805767_f128;

    /// π/2
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_PI_2: f128 = 1.57079632679489661923132169163975144209858469968755291048747_f128;

    /// π/3
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_PI_3: f128 = 1.04719755119659774615421446109316762806572313312503527365831_f128;

    /// π/4
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_PI_4: f128 = 0.785398163397448309615660845819875721049292349843776455243736_f128;

    /// π/6
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_PI_6: f128 = 0.523598775598298873077107230546583814032861566562517636829157_f128;

    /// π/8
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_PI_8: f128 = 0.392699081698724154807830422909937860524646174921888227621868_f128;

    /// 1/π
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_1_PI: f128 = 0.318309886183790671537767526745028724068919291480912897495335_f128;

    /// 1/sqrt(π)
    #[unstable(feature = "f128", issue = "116909")]
    // Also, #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_PI: f128 =
        0.564189583547756286948079451560772585844050629328998856844086_f128;

    /// 1/sqrt(2π)
    #[doc(alias = "FRAC_1_SQRT_TAU")]
    #[unstable(feature = "f128", issue = "116909")]
    // Also, #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_2PI: f128 =
        0.398942280401432677939946059934381868475858631164934657665926_f128;

    /// 2/π
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_2_PI: f128 = 0.636619772367581343075535053490057448137838582961825794990669_f128;

    /// 2/sqrt(π)
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_2_SQRT_PI: f128 =
        1.12837916709551257389615890312154517168810125865799771368817_f128;

    /// sqrt(2)
    #[unstable(feature = "f128", issue = "116909")]
    pub const SQRT_2: f128 = 1.41421356237309504880168872420969807856967187537694807317668_f128;

    /// 1/sqrt(2)
    #[unstable(feature = "f128", issue = "116909")]
    pub const FRAC_1_SQRT_2: f128 =
        0.707106781186547524400844362104849039284835937688474036588340_f128;

    /// sqrt(3)
    #[unstable(feature = "f128", issue = "116909")]
    // Also, #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const SQRT_3: f128 = 1.73205080756887729352744634150587236694280525381038062805581_f128;

    /// 1/sqrt(3)
    #[unstable(feature = "f128", issue = "116909")]
    // Also, #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_3: f128 =
        0.577350269189625764509148780501957455647601751270126876018602_f128;

    /// 歐拉數（e）
    #[unstable(feature = "f128", issue = "116909")]
    pub const E: f128 = 2.71828182845904523536028747135266249775724709369995957496697_f128;

    /// log<sub>2</sub>(10)
    #[unstable(feature = "f128", issue = "116909")]
    pub const LOG2_10: f128 = 3.32192809488736234787031942948939017586483139302458061205476_f128;

    /// log<sub>2</sub>(e)
    #[unstable(feature = "f128", issue = "116909")]
    pub const LOG2_E: f128 = 1.44269504088896340735992468100189213742664595415298593413545_f128;

    /// log<sub>10</sub>(2)
    #[unstable(feature = "f128", issue = "116909")]
    pub const LOG10_2: f128 = 0.301029995663981195213738894724493026768189881462108541310427_f128;

    /// log<sub>10</sub>(e)
    #[unstable(feature = "f128", issue = "116909")]
    pub const LOG10_E: f128 = 0.434294481903251827651128918916605082294397005803666566114454_f128;

    /// ln(2)
    #[unstable(feature = "f128", issue = "116909")]
    pub const LN_2: f128 = 0.693147180559945309417232121458176568075500134360255254120680_f128;

    /// ln(10)
    #[unstable(feature = "f128", issue = "116909")]
    pub const LN_10: f128 = 2.30258509299404568401799145468436420760110148862877297603333_f128;
}

impl f128 {
    // FIXME(f16_f128): almost all methods in this `impl` are missing examples and a const
    // implementation. Add these once we can run code on all platforms and have f16/f128 in CTFE.

    /// `f128` 內部表示的基數（radix）或底數（base）。
    #[unstable(feature = "f128", issue = "116909")]
    pub const RADIX: u32 = 2;

    /// 以 2 為底的有效位數。
    ///
    /// 請注意，位元表示中的尾數大小比此值小一，
    /// 因為最高位的 1 不會被明確儲存。
    #[unstable(feature = "f128", issue = "116909")]
    pub const MANTISSA_DIGITS: u32 = 113;

    /// 以 10 為底的近似有效位數。
    ///
    /// 這是最大的 <i>x</i>，使得任何具有 <i>x</i>
    /// 個有效位數的十進位數都可以轉換為 `f128` 再轉回而不失真。
    ///
    /// 等於 floor(log<sub>10</sub>&nbsp;2<sup>[`MANTISSA_DIGITS`]&nbsp;&minus;&nbsp;1</sup>)。
    ///
    /// [`MANTISSA_DIGITS`]: f128::MANTISSA_DIGITS
    #[unstable(feature = "f128", issue = "116909")]
    pub const DIGITS: u32 = 33;

    /// `f128` 的[機器精度（Machine epsilon）][Machine epsilon]值。
    ///
    /// 這是 `1.0` 與下一個可表示的較大數之間的差值。
    ///
    /// 等於 2<sup>1&nbsp;&minus;&nbsp;[`MANTISSA_DIGITS`]</sup>。
    ///
    /// [Machine epsilon]: https://en.wikipedia.org/wiki/Machine_epsilon
    /// [`MANTISSA_DIGITS`]: f128::MANTISSA_DIGITS
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_diagnostic_item = "f128_epsilon"]
    pub const EPSILON: f128 = 1.92592994438723585305597794258492732e-34_f128;

    /// 最小的有限 `f128` 值。
    ///
    /// 等於 &minus;[`MAX`]。
    ///
    /// [`MAX`]: f128::MAX
    #[unstable(feature = "f128", issue = "116909")]
    pub const MIN: f128 = -1.18973149535723176508575932662800702e+4932_f128;
    /// 最小的正規（normal）正 `f128` 值。
    ///
    /// 等於 2<sup>[`MIN_EXP`]&nbsp;&minus;&nbsp;1</sup>。
    ///
    /// [`MIN_EXP`]: f128::MIN_EXP
    #[unstable(feature = "f128", issue = "116909")]
    pub const MIN_POSITIVE: f128 = 3.36210314311209350626267781732175260e-4932_f128;
    /// 最大的有限 `f128` 值。
    ///
    /// 等於
    /// (1&nbsp;&minus;&nbsp;2<sup>&minus;[`MANTISSA_DIGITS`]</sup>)&nbsp;2<sup>[`MAX_EXP`]</sup>。
    ///
    /// [`MANTISSA_DIGITS`]: f128::MANTISSA_DIGITS
    /// [`MAX_EXP`]: f128::MAX_EXP
    #[unstable(feature = "f128", issue = "116909")]
    pub const MAX: f128 = 1.18973149535723176508575932662800702e+4932_f128;

    /// 對於以 1 ≤ x < 2 為界之有效數（即 IEEE 定義），
    /// 最小可能的*正規*二次方指數加一。
    ///
    /// 這對應於以 0.5 ≤ x < 1 為界之有效數（即 C 定義）
    /// 的精確最小可能*正規*二次方指數。
    /// 換句話說，此型別可表示的所有正規數都
    /// 大於或等於 0.5&nbsp;×&nbsp;2<sup><i>MIN_EXP</i></sup>。
    #[unstable(feature = "f128", issue = "116909")]
    pub const MIN_EXP: i32 = -16_381;
    /// 對於以 1 ≤ x < 2 為界之有效數（即 IEEE 定義），
    /// 最大可能的二次方指數加一。
    ///
    /// 這對應於以 0.5 ≤ x < 1 為界之有效數（即 C 定義）
    /// 的精確最大可能二次方指數。
    /// 換句話說，此型別可表示的所有數都
    /// 嚴格小於 2<sup><i>MAX_EXP</i></sup>。
    #[unstable(feature = "f128", issue = "116909")]
    pub const MAX_EXP: i32 = 16_384;

    /// 使 10<sup><i>x</i></sup> 為正規數的最小 <i>x</i>。
    ///
    /// 等於 ceil(log<sub>10</sub>&nbsp;[`MIN_POSITIVE`])。
    ///
    /// [`MIN_POSITIVE`]: f128::MIN_POSITIVE
    #[unstable(feature = "f128", issue = "116909")]
    pub const MIN_10_EXP: i32 = -4_931;
    /// 使 10<sup><i>x</i></sup> 為正規數的最大 <i>x</i>。
    ///
    /// 等於 floor(log<sub>10</sub>&nbsp;[`MAX`])。
    ///
    /// [`MAX`]: f128::MAX
    #[unstable(feature = "f128", issue = "116909")]
    pub const MAX_10_EXP: i32 = 4_932;

    /// 非數值（NaN）。
    ///
    /// 請注意，IEEE 754 不只定義了一個 NaN 值；大量的位元模式都被
    /// 視為 NaN。此外，標準區分了「發訊號」和「靜默」NaN，
    /// 並允許檢查其「酬載」（位元模式中未指定的位元）
    /// 及其正負號。更多資訊請參閱 [NaN 位元模式的規範](f32#nan-bit-patterns)。
    ///
    /// 此常數保證為靜默 NaN（在遵循 Rust 假設的目標上，
    /// 即靜默/發訊號位元設為 1 表示靜默 NaN）。除此之外，
    /// 對此處選擇的特定位元模式不做任何保證：酬載和正負號都是任意的。
    /// 具體的位元模式可能因 Rust 版本和目標平台而異。
    #[allow(clippy::eq_op)]
    #[rustc_diagnostic_item = "f128_nan"]
    #[unstable(feature = "f128", issue = "116909")]
    pub const NAN: f128 = 0.0_f128 / 0.0_f128;

    /// 無限大（∞）。
    #[unstable(feature = "f128", issue = "116909")]
    pub const INFINITY: f128 = 1.0_f128 / 0.0_f128;

    /// 負無限大（−∞）。
    #[unstable(feature = "f128", issue = "116909")]
    pub const NEG_INFINITY: f128 = -1.0_f128 / 0.0_f128;

    /// 正負號位元
    pub(crate) const SIGN_MASK: u128 = 0x8000_0000_0000_0000_0000_0000_0000_0000;

    /// 指數遮罩
    pub(crate) const EXP_MASK: u128 = 0x7fff_0000_0000_0000_0000_0000_0000_0000;

    /// 尾數遮罩
    pub(crate) const MAN_MASK: u128 = 0x0000_ffff_ffff_ffff_ffff_ffff_ffff_ffff;

    /// 最小可表示的正值（最小次正規數）
    const TINY_BITS: u128 = 0x1;

    /// 最小可表示的負值（最小負次正規數）
    const NEG_TINY_BITS: u128 = Self::TINY_BITS | Self::SIGN_MASK;

    /// 若此值為 NaN 則回傳 `true`。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `unordtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let nan = f128::NAN;
    /// let f = 7.0_f128;
    ///
    /// assert!(nan.is_nan());
    /// assert!(!f.is_nan());
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    #[allow(clippy::eq_op)] // > if you intended to check if the operand is NaN, use `.is_nan()` instead :)
    pub const fn is_nan(self) -> bool {
        self != self
    }

    /// 若此值為正無限大或負無限大則回傳 `true`，
    /// 否則回傳 `false`。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 7.0f128;
    /// let inf = f128::INFINITY;
    /// let neg_inf = f128::NEG_INFINITY;
    /// let nan = f128::NAN;
    ///
    /// assert!(!f.is_infinite());
    /// assert!(!nan.is_infinite());
    ///
    /// assert!(inf.is_infinite());
    /// assert!(neg_inf.is_infinite());
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn is_infinite(self) -> bool {
        (self == f128::INFINITY) | (self == f128::NEG_INFINITY)
    }

    /// 若此數既非無限大也非 NaN 則回傳 `true`。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `lttf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 7.0f128;
    /// let inf: f128 = f128::INFINITY;
    /// let neg_inf: f128 = f128::NEG_INFINITY;
    /// let nan: f128 = f128::NAN;
    ///
    /// assert!(f.is_finite());
    ///
    /// assert!(!nan.is_finite());
    /// assert!(!inf.is_finite());
    /// assert!(!neg_inf.is_finite());
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    pub const fn is_finite(self) -> bool {
        // There's no need to handle NaN separately: if self is NaN,
        // the comparison is not true, exactly as desired.
        self.abs() < Self::INFINITY
    }

    /// 若此數為[次正規數（subnormal）][subnormal]則回傳 `true`。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let min = f128::MIN_POSITIVE; // 3.362103143e-4932f128
    /// let max = f128::MAX;
    /// let lower_than_min = 1.0e-4960_f128;
    /// let zero = 0.0_f128;
    ///
    /// assert!(!min.is_subnormal());
    /// assert!(!max.is_subnormal());
    ///
    /// assert!(!zero.is_subnormal());
    /// assert!(!f128::NAN.is_subnormal());
    /// assert!(!f128::INFINITY.is_subnormal());
    /// // Values between `0` and `min` are Subnormal.
    /// assert!(lower_than_min.is_subnormal());
    /// # }
    /// ```
    ///
    /// [subnormal]: https://en.wikipedia.org/wiki/Denormal_number
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn is_subnormal(self) -> bool {
        matches!(self.classify(), FpCategory::Subnormal)
    }

    /// 若此數既非零、無限大、[次正規數（subnormal）][subnormal]也非 NaN 則回傳 `true`。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let min = f128::MIN_POSITIVE; // 3.362103143e-4932f128
    /// let max = f128::MAX;
    /// let lower_than_min = 1.0e-4960_f128;
    /// let zero = 0.0_f128;
    ///
    /// assert!(min.is_normal());
    /// assert!(max.is_normal());
    ///
    /// assert!(!zero.is_normal());
    /// assert!(!f128::NAN.is_normal());
    /// assert!(!f128::INFINITY.is_normal());
    /// // Values between `0` and `min` are Subnormal.
    /// assert!(!lower_than_min.is_normal());
    /// # }
    /// ```
    ///
    /// [subnormal]: https://en.wikipedia.org/wiki/Denormal_number
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn is_normal(self) -> bool {
        matches!(self.classify(), FpCategory::Normal)
    }

    /// 回傳此數的浮點分類。若只需測試一個屬性，
    /// 通常使用特定的判斷函式會更快。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// use std::num::FpCategory;
    ///
    /// let num = 12.4_f128;
    /// let inf = f128::INFINITY;
    ///
    /// assert_eq!(num.classify(), FpCategory::Normal);
    /// assert_eq!(inf.classify(), FpCategory::Infinite);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn classify(self) -> FpCategory {
        let bits = self.to_bits();
        match (bits & Self::MAN_MASK, bits & Self::EXP_MASK) {
            (0, Self::EXP_MASK) => FpCategory::Infinite,
            (_, Self::EXP_MASK) => FpCategory::Nan,
            (0, 0) => FpCategory::Zero,
            (_, 0) => FpCategory::Subnormal,
            _ => FpCategory::Normal,
        }
    }

    /// 若 `self` 具有正號則回傳 `true`，包括 `+0.0`、具有正號位元的 NaN
    /// 以及正無限大。
    ///
    /// 請注意，IEEE 754 不為 NaN 的正負號位元賦予任何意義，
    /// 而且 Rust 不保證 NaN 的位元模式在算術運算中保持不變，
    /// 因此對 NaN 呼叫 `is_sign_positive` 可能會產生意外或不可移植的結果。
    /// 更多資訊請參閱 [NaN 位元模式的規範](f32#nan-bit-patterns)。
    /// 若需要完全可移植的行為，請使用 `self.signum() == 1.0`
    /// （對所有 NaN 都會回傳 `false`）。
    ///
    /// ```
    /// #![feature(f128)]
    ///
    /// let f = 7.0_f128;
    /// let g = -7.0_f128;
    ///
    /// assert!(f.is_sign_positive());
    /// assert!(!g.is_sign_positive());
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn is_sign_positive(self) -> bool {
        !self.is_sign_negative()
    }

    /// 若 `self` 具有負號則回傳 `true`，包括 `-0.0`、具有負號位元的 NaN
    /// 以及負無限大。
    ///
    /// 請注意，IEEE 754 不為 NaN 的正負號位元賦予任何意義，
    /// 而且 Rust 不保證 NaN 的位元模式在算術運算中保持不變，
    /// 因此對 NaN 呼叫 `is_sign_negative` 可能會產生意外或不可移植的結果。
    /// 更多資訊請參閱 [NaN 位元模式的規範](f32#nan-bit-patterns)。
    /// 若需要完全可移植的行為，請使用 `self.signum() == -1.0`
    /// （對所有 NaN 都會回傳 `false`）。
    ///
    /// ```
    /// #![feature(f128)]
    ///
    /// let f = 7.0_f128;
    /// let g = -7.0_f128;
    ///
    /// assert!(!f.is_sign_negative());
    /// assert!(g.is_sign_negative());
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn is_sign_negative(self) -> bool {
        // IEEE754 says: isSignMinus(x) is true if and only if x has negative sign. isSignMinus
        // applies to zeros and NaNs as well.
        // SAFETY: This is just transmuting to get the sign bit, it's fine.
        (self.to_bits() & (1 << 127)) != 0
    }

    /// 回傳大於 `self` 的最小數。
    ///
    /// 設 `TINY` 為最小的可表示正 `f128`。那麼：
    ///  - 若 `self.is_nan()`，回傳 `self`；
    ///  - 若 `self` 為 [`NEG_INFINITY`]，回傳 [`MIN`]；
    ///  - 若 `self` 為 `-TINY`，回傳 -0.0；
    ///  - 若 `self` 為 -0.0 或 +0.0，回傳 `TINY`；
    ///  - 若 `self` 為 [`MAX`] 或 [`INFINITY`]，回傳 [`INFINITY`]；
    ///  - 否則回傳唯一大於 `self` 的最小值。
    ///
    /// 對所有非 NaN 的 `x`，恆等式 `x.next_up() == -(-x).next_down()` 成立。
    /// 當 `x` 為有限數時，`x == x.next_up().next_down()` 也成立。
    ///
    /// ```rust
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// // f128::EPSILON is the difference between 1.0 and the next number up.
    /// assert_eq!(1.0f128.next_up(), 1.0 + f128::EPSILON);
    /// // But not for most numbers.
    /// assert!(0.1f128.next_up() < 0.1 + f128::EPSILON);
    /// assert_eq!(4611686018427387904f128.next_up(), 4611686018427387904.000000000000001);
    /// # }
    /// ```
    ///
    /// 此運算對應 IEEE-754 的 `nextUp`。
    ///
    /// [`NEG_INFINITY`]: Self::NEG_INFINITY
    /// [`INFINITY`]: Self::INFINITY
    /// [`MIN`]: Self::MIN
    /// [`MAX`]: Self::MAX
    #[inline]
    #[doc(alias = "nextUp")]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn next_up(self) -> Self {
        // Some targets violate Rust's assumption of IEEE semantics, e.g. by flushing
        // denormals to zero. This is in general unsound and unsupported, but here
        // we do our best to still produce the correct result on such targets.
        let bits = self.to_bits();
        if self.is_nan() || bits == Self::INFINITY.to_bits() {
            return self;
        }

        let abs = bits & !Self::SIGN_MASK;
        let next_bits = if abs == 0 {
            Self::TINY_BITS
        } else if bits == abs {
            bits + 1
        } else {
            bits - 1
        };
        Self::from_bits(next_bits)
    }

    /// 回傳小於 `self` 的最大數。
    ///
    /// 設 `TINY` 為最小的可表示正 `f128`。那麼：
    ///  - 若 `self.is_nan()`，回傳 `self`；
    ///  - 若 `self` 為 [`INFINITY`]，回傳 [`MAX`]；
    ///  - 若 `self` 為 `TINY`，回傳 0.0；
    ///  - 若 `self` 為 -0.0 或 +0.0，回傳 `-TINY`；
    ///  - 若 `self` 為 [`MIN`] 或 [`NEG_INFINITY`]，回傳 [`NEG_INFINITY`]；
    ///  - 否則回傳唯一小於 `self` 的最大值。
    ///
    /// 對所有非 NaN 的 `x`，恆等式 `x.next_down() == -(-x).next_up()` 成立。
    /// 當 `x` 為有限數時，`x == x.next_down().next_up()` 也成立。
    ///
    /// ```rust
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let x = 1.0f128;
    /// // Clamp value into range [0, 1).
    /// let clamped = x.clamp(0.0, 1.0f128.next_down());
    /// assert!(clamped < 1.0);
    /// assert_eq!(clamped.next_up(), 1.0);
    /// # }
    /// ```
    ///
    /// 此運算對應 IEEE-754 的 `nextDown`。
    ///
    /// [`NEG_INFINITY`]: Self::NEG_INFINITY
    /// [`INFINITY`]: Self::INFINITY
    /// [`MIN`]: Self::MIN
    /// [`MAX`]: Self::MAX
    #[inline]
    #[doc(alias = "nextDown")]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn next_down(self) -> Self {
        // Some targets violate Rust's assumption of IEEE semantics, e.g. by flushing
        // denormals to zero. This is in general unsound and unsupported, but here
        // we do our best to still produce the correct result on such targets.
        let bits = self.to_bits();
        if self.is_nan() || bits == Self::NEG_INFINITY.to_bits() {
            return self;
        }

        let abs = bits & !Self::SIGN_MASK;
        let next_bits = if abs == 0 {
            Self::NEG_TINY_BITS
        } else if bits == abs {
            bits - 1
        } else {
            bits + 1
        };
        Self::from_bits(next_bits)
    }

    /// 取一個數的倒數（反數），`1/x`。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let x = 2.0_f128;
    /// let abs_difference = (x.recip() - (1.0 / x)).abs();
    ///
    /// assert!(abs_difference <= f128::EPSILON);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn recip(self) -> Self {
        1.0 / self
    }

    /// 將弧度轉換為角度。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一次執行中每次呼叫都可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let angle = std::f128::consts::PI;
    ///
    /// let abs_difference = (angle.to_degrees() - 180.0).abs();
    /// assert!(abs_difference <= f128::EPSILON);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_degrees(self) -> Self {
        // The division here is correctly rounded with respect to the true value of 180/π.
        // Although π is irrational and already rounded, the double rounding happens
        // to produce correct result for f128.
        const PIS_IN_180: f128 = 180.0 / consts::PI;
        self * PIS_IN_180
    }

    /// 將角度轉換為弧度。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一次執行中每次呼叫都可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let angle = 180.0f128;
    ///
    /// let abs_difference = (angle.to_radians() - std::f128::consts::PI).abs();
    ///
    /// assert!(abs_difference <= 1e-30);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_radians(self) -> f128 {
        // Use a literal to avoid double rounding, consts::PI is already rounded,
        // and dividing would round again.
        const RADS_PER_DEG: f128 =
            0.0174532925199432957692369076848861271344287188854172545609719_f128;
        self * RADS_PER_DEG
    }

    /// 回傳兩個數中的最大值，忽略 NaN。
    ///
    /// 若恰好有一個參數為 NaN（靜默或發訊號），則回傳另一個參數。
    /// 若兩個參數都是 NaN，則回傳值為 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns) 選取。若輸入比較相等
    /// （例如 `+0.0` 和 `-0.0` 的情況），可以非確定性地回傳任一輸入。
    ///
    /// NaN 的處理遵循 IEEE 754-2019 的 `maximumNumber` 語意，以相同方式處理所有 NaN
    /// 以確保運算具有結合性。有號零的處理遵循 IEEE 754-2008 的 `maxNum` 語意。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // Using aarch64 because `reliable_f128_math` is needed
    /// # #[cfg(all(target_arch = "aarch64", target_os = "linux"))] {
    ///
    /// let x = 1.0f128;
    /// let y = 2.0f128;
    ///
    /// assert_eq!(x.max(y), y);
    /// assert_eq!(x.max(f128::NAN), x);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    pub const fn max(self, other: f128) -> f128 {
        intrinsics::maxnumf128(self, other)
    }

    /// 回傳兩個數中的最小值，忽略 NaN。
    ///
    /// 若恰好有一個參數為 NaN（靜默或發訊號），則回傳另一個參數。
    /// 若兩個參數都是 NaN，則回傳值為 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns) 選取。若輸入比較相等
    /// （例如 `+0.0` 和 `-0.0` 的情況），可以非確定性地回傳任一輸入。
    ///
    /// NaN 的處理遵循 IEEE 754-2019 的 `minimumNumber` 語意，以相同方式處理所有 NaN
    /// 以確保運算具有結合性。有號零的處理遵循 IEEE 754-2008 的 `minNum` 語意。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // Using aarch64 because `reliable_f128_math` is needed
    /// # #[cfg(all(target_arch = "aarch64", target_os = "linux"))] {
    ///
    /// let x = 1.0f128;
    /// let y = 2.0f128;
    ///
    /// assert_eq!(x.min(y), x);
    /// assert_eq!(x.min(f128::NAN), x);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    pub const fn min(self, other: f128) -> f128 {
        intrinsics::minnumf128(self, other)
    }

    /// 回傳兩個數中的最大值，傳播 NaN。
    ///
    /// 若至少有一個參數為 NaN，則回傳值為 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns) 選取。此外，
    /// `-0.0` 被視為小於 `+0.0`，使此函式對非 NaN 輸入完全確定。
    ///
    /// 這與 [`f128::max`] 不同，後者只有在*兩個*參數都是 NaN 時才回傳 NaN，
    /// 且不可靠地對 `-0.0` 和 `+0.0` 排序。
    ///
    /// 這遵循 IEEE 754-2019 的 `maximum` 語意。
    ///
    /// ```
    /// #![feature(f128)]
    /// #![feature(float_minimum_maximum)]
    /// # // Using aarch64 because `reliable_f128_math` is needed
    /// # #[cfg(all(target_arch = "aarch64", target_os = "linux"))] {
    ///
    /// let x = 1.0f128;
    /// let y = 2.0f128;
    ///
    /// assert_eq!(x.maximum(y), y);
    /// assert!(x.maximum(f128::NAN).is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    // #[unstable(feature = "float_minimum_maximum", issue = "91079")]
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    pub const fn maximum(self, other: f128) -> f128 {
        intrinsics::maximumf128(self, other)
    }

    /// 回傳兩個數中的最小值，傳播 NaN。
    ///
    /// 若至少有一個參數為 NaN，則回傳值為 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns) 選取。此外，
    /// `-0.0` 被視為小於 `+0.0`，使此函式對非 NaN 輸入完全確定。
    ///
    /// 這與 [`f128::min`] 不同，後者只有在*兩個*參數都是 NaN 時才回傳 NaN，
    /// 且不可靠地對 `-0.0` 和 `+0.0` 排序。
    ///
    /// 這遵循 IEEE 754-2019 的 `minimum` 語意。
    ///
    /// ```
    /// #![feature(f128)]
    /// #![feature(float_minimum_maximum)]
    /// # // Using aarch64 because `reliable_f128_math` is needed
    /// # #[cfg(all(target_arch = "aarch64", target_os = "linux"))] {
    ///
    /// let x = 1.0f128;
    /// let y = 2.0f128;
    ///
    /// assert_eq!(x.minimum(y), x);
    /// assert!(x.minimum(f128::NAN).is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    // #[unstable(feature = "float_minimum_maximum", issue = "91079")]
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    pub const fn minimum(self, other: f128) -> f128 {
        intrinsics::minimumf128(self, other)
    }

    /// 計算 `self` 和 `rhs` 之間的中間點（平均值）。
    ///
    /// 當*任一*參數為 NaN，或提供 +inf 和 -inf 的組合作為參數時，
    /// 此函式回傳 NaN。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # // Using aarch64 because `reliable_f128_math` is needed
    /// # #[cfg(all(target_arch = "aarch64", target_os = "linux"))] {
    ///
    /// assert_eq!(1f128.midpoint(4.0), 2.5);
    /// assert_eq!((-5.5f128).midpoint(8.0), 1.25);
    /// # }
    /// ```
    #[inline]
    #[doc(alias = "average")]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    pub const fn midpoint(self, other: f128) -> f128 {
        const HI: f128 = f128::MAX / 2.;

        let (a, b) = (self, other);
        let abs_a = a.abs();
        let abs_b = b.abs();

        if abs_a <= HI && abs_b <= HI {
            // Overflow is impossible
            (a + b) / 2.
        } else {
            (a / 2.) + (b / 2.)
        }
    }

    /// 向零捨入並轉換為任何原始整數型別，
    /// 假設該值是有限的且能放入該型別中。
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `float*itf` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let value = 4.6_f128;
    /// let rounded = unsafe { value.to_int_unchecked::<u16>() };
    /// assert_eq!(rounded, 4);
    ///
    /// let value = -128.9_f128;
    /// let rounded = unsafe { value.to_int_unchecked::<i8>() };
    /// assert_eq!(rounded, i8::MIN);
    /// # }
    /// ```
    ///
    /// # 安全性
    ///
    /// 該值必須：
    ///
    /// * 不為 `NaN`
    /// * 不為無限大
    /// * 截去小數部分後可以用回傳型別 `Int` 表示
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub unsafe fn to_int_unchecked<Int>(self) -> Int
    where
        Self: FloatToInt<Int>,
    {
        // SAFETY: the caller must uphold the safety contract for
        // `FloatToInt::to_int_unchecked`.
        unsafe { FloatToInt::<Int>::to_int_unchecked(self) }
    }

    /// 原始轉型（transmutation）為 `u128`。
    ///
    /// 目前在所有平台上與 `transmute::<f128, u128>(self)` 相同。
    ///
    /// 關於此操作可移植性的討論，請參閱 [`from_bits`](#method.from_bits)
    /// （幾乎沒有問題）。
    ///
    /// 請注意，此函式與 `as` 轉型不同，後者試圖保留*數值*，
    /// 而非位元值。
    ///
    /// ```
    /// #![feature(f128)]
    ///
    /// # // FIXME(f16_f128): enable this once const casting works
    /// # // assert_ne!((1f128).to_bits(), 1f128 as u128); // to_bits() is not casting!
    /// assert_eq!((12.5f128).to_bits(), 0x40029000000000000000000000000000);
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    #[allow(unnecessary_transmutes)]
    pub const fn to_bits(self) -> u128 {
        // SAFETY: `u128` is a plain old datatype so we can always transmute to it.
        unsafe { mem::transmute(self) }
    }

    /// 從 `u128` 原始轉型（transmutation）。
    ///
    /// 目前在所有平台上與 `transmute::<u128, f128>(v)` 相同。
    /// 事實證明這具有極高的可移植性，原因有二：
    ///
    /// * 浮點數和整數在所有支援的平台上具有相同的位元組序（endianness）。
    /// * IEEE 754 非常精確地規定了浮點數的位元配置。
    ///
    /// 但有一個注意事項：在 IEEE 754 的 2008 版之前，
    /// 如何解釋 NaN 發訊號位元並未被實際規定。大多數平台
    /// （特別是 x86 和 ARM）採用了最終在 2008 年標準化的解釋，
    /// 但有些沒有（特別是 MIPS）。因此，MIPS 上的所有發訊號 NaN
    /// 在 x86 上都是靜默 NaN，反之亦然。
    ///
    /// 此實作不嘗試跨平台保留訊號性，而是傾向保留精確的位元。
    /// 這意味著編碼在 NaN 中的任何酬載都會被保留，
    /// 即使此方法的結果從 x86 機器通過網路傳送到 MIPS 機器。
    ///
    /// 若此方法的結果只由產生它們的相同架構操作，
    /// 則不存在可移植性問題。
    ///
    /// 若輸入不是 NaN，則不存在可移植性問題。
    ///
    /// 若不關心訊號性（很可能如此），則不存在可移植性問題。
    ///
    /// 請注意，此函式與 `as` 轉型不同，後者試圖保留*數值*，
    /// 而非位元值。
    ///
    /// ```
    /// #![feature(f128)]
    /// #  // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let v = f128::from_bits(0x40029000000000000000000000000000);
    /// assert_eq!(v, 12.5);
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    #[allow(unnecessary_transmutes)]
    pub const fn from_bits(v: u128) -> Self {
        // It turns out the safety issues with sNaN were overblown! Hooray!
        // SAFETY: `u128` is a plain old datatype so we can always transmute from it.
        unsafe { mem::transmute(v) }
    }

    /// 以大端序（網路位元組序）的位元組陣列回傳此浮點數的記憶體表示。
    ///
    /// 關於此操作可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    ///
    /// let bytes = 12.5f128.to_be_bytes();
    /// assert_eq!(
    ///     bytes,
    ///     [0x40, 0x02, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00,
    ///      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    /// );
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_be_bytes(self) -> [u8; 16] {
        self.to_bits().to_be_bytes()
    }

    /// 以小端序的位元組陣列回傳此浮點數的記憶體表示。
    ///
    /// 關於此操作可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    ///
    /// let bytes = 12.5f128.to_le_bytes();
    /// assert_eq!(
    ///     bytes,
    ///     [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ///      0x00, 0x00, 0x00, 0x00, 0x00, 0x90, 0x02, 0x40]
    /// );
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_le_bytes(self) -> [u8; 16] {
        self.to_bits().to_le_bytes()
    }

    /// 以本機位元組序的位元組陣列回傳此浮點數的記憶體表示。
    ///
    /// 由於使用目標平台的本機位元組序，可移植的程式碼
    /// 應改用 [`to_be_bytes`] 或 [`to_le_bytes`]（視情況而定）。
    ///
    /// [`to_be_bytes`]: f128::to_be_bytes
    /// [`to_le_bytes`]: f128::to_le_bytes
    ///
    /// 關於此操作可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    ///
    /// let bytes = 12.5f128.to_ne_bytes();
    /// assert_eq!(
    ///     bytes,
    ///     if cfg!(target_endian = "big") {
    ///         [0x40, 0x02, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00,
    ///          0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    ///     } else {
    ///         [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ///          0x00, 0x00, 0x00, 0x00, 0x00, 0x90, 0x02, 0x40]
    ///     }
    /// );
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_ne_bytes(self) -> [u8; 16] {
        self.to_bits().to_ne_bytes()
    }

    /// 從大端序的位元組陣列表示建立浮點數值。
    ///
    /// 關於此操作可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let value = f128::from_be_bytes(
    ///     [0x40, 0x02, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00,
    ///      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    /// );
    /// assert_eq!(value, 12.5);
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn from_be_bytes(bytes: [u8; 16]) -> Self {
        Self::from_bits(u128::from_be_bytes(bytes))
    }

    /// 從小端序的位元組陣列表示建立浮點數值。
    ///
    /// 關於此操作可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let value = f128::from_le_bytes(
    ///     [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ///      0x00, 0x00, 0x00, 0x00, 0x00, 0x90, 0x02, 0x40]
    /// );
    /// assert_eq!(value, 12.5);
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn from_le_bytes(bytes: [u8; 16]) -> Self {
        Self::from_bits(u128::from_le_bytes(bytes))
    }

    /// 從本機位元組序的位元組陣列表示建立浮點數值。
    ///
    /// 由於使用目標平台的本機位元組序，可移植的程式碼
    /// 可能應改用 [`from_be_bytes`] 或 [`from_le_bytes`]（視情況而定）。
    ///
    /// [`from_be_bytes`]: f128::from_be_bytes
    /// [`from_le_bytes`]: f128::from_le_bytes
    ///
    /// 關於此操作可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `eqtf2` is available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let value = f128::from_ne_bytes(if cfg!(target_endian = "big") {
    ///     [0x40, 0x02, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00,
    ///      0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    /// } else {
    ///     [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ///      0x00, 0x00, 0x00, 0x00, 0x00, 0x90, 0x02, 0x40]
    /// });
    /// assert_eq!(value, 12.5);
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    pub const fn from_ne_bytes(bytes: [u8; 16]) -> Self {
        Self::from_bits(u128::from_ne_bytes(bytes))
    }

    /// 回傳 `self` 和 `other` 之間的排序。
    ///
    /// 與浮點數之間的標準偏序比較不同，
    /// 此比較始終根據 IEEE 754（2008 修訂版）
    /// 浮點標準中定義的 `totalOrder` 述詞產生排序。值的排列順序如下：
    ///
    /// - 負靜默 NaN
    /// - 負發訊號 NaN
    /// - 負無限大
    /// - 負數
    /// - 負次正規數
    /// - 負零
    /// - 正零
    /// - 正次正規數
    /// - 正數
    /// - 正無限大
    /// - 正發訊號 NaN
    /// - 正靜默 NaN
    ///
    /// 此函式建立的排序不一定與 `f128` 的 [`PartialOrd`] 和 [`PartialEq`] 實作一致。
    /// 例如，它們認為負零和正零相等，而 `total_cmp` 不這樣認為。
    ///
    /// 發訊號 NaN 位元的解釋遵循 IEEE 754 標準中的定義，
    /// 這可能與某些舊的、不符合標準的（例如 MIPS）硬體實作的解釋不符。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    ///
    /// struct GoodBoy {
    ///     name: &'static str,
    ///     weight: f128,
    /// }
    ///
    /// let mut bois = vec![
    ///     GoodBoy { name: "Pucci", weight: 0.1 },
    ///     GoodBoy { name: "Woofer", weight: 99.0 },
    ///     GoodBoy { name: "Yapper", weight: 10.0 },
    ///     GoodBoy { name: "Chonk", weight: f128::INFINITY },
    ///     GoodBoy { name: "Abs. Unit", weight: f128::NAN },
    ///     GoodBoy { name: "Floaty", weight: -5.0 },
    /// ];
    ///
    /// bois.sort_by(|a, b| a.weight.total_cmp(&b.weight));
    ///
    /// // `f128::NAN` could be positive or negative, which will affect the sort order.
    /// if f128::NAN.is_sign_negative() {
    ///     bois.into_iter().map(|b| b.weight)
    ///         .zip([f128::NAN, -5.0, 0.1, 10.0, 99.0, f128::INFINITY].iter())
    ///         .for_each(|(a, b)| assert_eq!(a.to_bits(), b.to_bits()))
    /// } else {
    ///     bois.into_iter().map(|b| b.weight)
    ///         .zip([-5.0, 0.1, 10.0, 99.0, f128::INFINITY, f128::NAN].iter())
    ///         .for_each(|(a, b)| assert_eq!(a.to_bits(), b.to_bits()))
    /// }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
    pub const fn total_cmp(&self, other: &Self) -> crate::cmp::Ordering {
        let mut left = self.to_bits() as i128;
        let mut right = other.to_bits() as i128;

        // In case of negatives, flip all the bits except the sign
        // to achieve a similar layout as two's complement integers
        //
        // Why does this work? IEEE 754 floats consist of three fields:
        // Sign bit, exponent and mantissa. The set of exponent and mantissa
        // fields as a whole have the property that their bitwise order is
        // equal to the numeric magnitude where the magnitude is defined.
        // The magnitude is not normally defined on NaN values, but
        // IEEE 754 totalOrder defines the NaN values also to follow the
        // bitwise order. This leads to order explained in the doc comment.
        // However, the representation of magnitude is the same for negative
        // and positive numbers – only the sign bit is different.
        // To easily compare the floats as signed integers, we need to
        // flip the exponent and mantissa bits in case of negative numbers.
        // We effectively convert the numbers to "two's complement" form.
        //
        // To do the flipping, we construct a mask and XOR against it.
        // We branchlessly calculate an "all-ones except for the sign bit"
        // mask from negative-signed values: right shifting sign-extends
        // the integer, so we "fill" the mask with sign bits, and then
        // convert to unsigned to push one more zero bit.
        // On positive values, the mask is all zeros, so it's a no-op.
        left ^= (((left >> 127) as u128) >> 1) as i128;
        right ^= (((right >> 127) as u128) >> 1) as i128;

        left.cmp(&right)
    }

    /// 將值限制在某個區間內，除非它是 NaN。
    ///
    /// 若 `self` 大於 `max` 則回傳 `max`，若 `self` 小於 `min` 則回傳 `min`。
    /// 否則回傳 `self`。
    ///
    /// 請注意，若初始值為 NaN，此函式也會回傳 NaN。
    /// 若結果為零，且在三個輸入 `self`、`min` 和 `max` 中有符號不同的零，
    /// 則非確定性地回傳 `0.0` 或 `-0.0`。
    ///
    /// # 恐慌
    ///
    /// 若 `min > max`、`min` 為 NaN 或 `max` 為 NaN 則發生恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # // FIXME(f16_f128): remove when `{eq,gt,unord}tf` are available
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// assert!((-3.0f128).clamp(-2.0, 1.0) == -2.0);
    /// assert!((0.0f128).clamp(-2.0, 1.0) == 0.0);
    /// assert!((2.0f128).clamp(-2.0, 1.0) == 1.0);
    /// assert!((f128::NAN).clamp(-2.0, 1.0).is_nan());
    ///
    /// // These always returns zero, but the sign (which is ignored by `==`) is non-deterministic.
    /// assert!((0.0f128).clamp(-0.0, -0.0) == 0.0);
    /// assert!((1.0f128).clamp(-0.0, 0.0) == 0.0);
    /// // This is definitely a negative zero.
    /// assert!((-1.0f128).clamp(-0.0, 1.0).is_sign_negative());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn clamp(mut self, min: f128, max: f128) -> f128 {
        const_assert!(
            min <= max,
            "min > max, or either was NaN",
            "min > max, or either was NaN. min = {min:?}, max = {max:?}",
            min: f128,
            max: f128,
        );

        if self < min {
            self = min;
        }
        if self > max {
            self = max;
        }
        self
    }

    /// 將此數限制在以零為中心的對稱範圍內。
    ///
    /// 此方法將數的量值（絕對值）限制為最多 `limit`。
    ///
    /// 這在功能上等同於 `self.clamp(-limit, limit)`，但更明確地表達了意圖。
    ///
    /// # 恐慌
    ///
    /// 若 `limit` 為負數或 NaN 則發生恐慌，因為這表示邏輯錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// #![feature(clamp_magnitude)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    /// assert_eq!(5.0f128.clamp_magnitude(3.0), 3.0);
    /// assert_eq!((-5.0f128).clamp_magnitude(3.0), -3.0);
    /// assert_eq!(2.0f128.clamp_magnitude(3.0), 2.0);
    /// assert_eq!((-2.0f128).clamp_magnitude(3.0), -2.0);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "clamp_magnitude", issue = "148519")]
    #[must_use = "this returns the clamped value and does not modify the original"]
    pub fn clamp_magnitude(self, limit: f128) -> f128 {
        assert!(limit >= 0.0, "limit must be non-negative");
        let limit = limit.abs(); // Canonicalises -0.0 to 0.0
        self.clamp(-limit, limit)
    }

    /// 計算 `self` 的絕對值。
    ///
    /// 此函式始終回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let x = 3.5_f128;
    /// let y = -3.5_f128;
    ///
    /// assert_eq!(x.abs(), x);
    /// assert_eq!(y.abs(), -y);
    ///
    /// assert!(f128::NAN.abs().is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn abs(self) -> Self {
        // FIXME(f16_f128): replace with `intrinsics::fabsf128` when available
        // We don't do this now because LLVM has lowering bugs for f128 math.
        Self::from_bits(self.to_bits() & !(1 << 127))
    }

    /// 回傳代表 `self` 正負號的數。
    ///
    /// - 若數為正數、`+0.0` 或 `INFINITY` 則為 `1.0`
    /// - 若數為負數、`-0.0` 或 `NEG_INFINITY` 則為 `-1.0`
    /// - 若數為 NaN 則為 NaN
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 3.5_f128;
    ///
    /// assert_eq!(f.signum(), 1.0);
    /// assert_eq!(f128::NEG_INFINITY.signum(), -1.0);
    ///
    /// assert!(f128::NAN.signum().is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn signum(self) -> f128 {
        if self.is_nan() { Self::NAN } else { 1.0_f128.copysign(self) }
    }

    /// 回傳由 `self` 的量值和 `sign` 的正負號組成的數。
    ///
    /// 若 `self` 和 `sign` 的正負號相同則等於 `self`，否則等於 `-self`。
    /// 若 `self` 為 NaN，則回傳具有與 `self` 相同酬載且具有 `sign` 的正負號位元的 NaN。
    ///
    /// 若 `sign` 為 NaN，此操作仍會將其正負號攜帶到結果中。請注意，
    /// IEEE 754 不為 NaN 的正負號位元賦予任何意義，而且 Rust 不保證
    /// NaN 的位元模式在算術運算中保持不變，因此當 `sign` 為 NaN 時
    /// `copysign` 的結果可能會產生意外或不可移植的結果。
    /// 更多資訊請參閱 [NaN 位元模式的規範](primitive@f32#nan-bit-patterns)。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 3.5_f128;
    ///
    /// assert_eq!(f.copysign(0.42), 3.5_f128);
    /// assert_eq!(f.copysign(-0.42), -3.5_f128);
    /// assert_eq!((-f).copysign(0.42), 3.5_f128);
    /// assert_eq!((-f).copysign(-0.42), -3.5_f128);
    ///
    /// assert!(f128::NAN.copysign(1.0).is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn copysign(self, sign: f128) -> f128 {
        intrinsics::copysignf128(self, sign)
    }

    /// 允許基於代數規則最佳化的浮點加法。
    ///
    /// 更多資訊請參閱[代數運算子](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_add(self, rhs: f128) -> f128 {
        intrinsics::fadd_algebraic(self, rhs)
    }

    /// 允許基於代數規則最佳化的浮點減法。
    ///
    /// 更多資訊請參閱[代數運算子](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_sub(self, rhs: f128) -> f128 {
        intrinsics::fsub_algebraic(self, rhs)
    }

    /// 允許基於代數規則最佳化的浮點乘法。
    ///
    /// 更多資訊請參閱[代數運算子](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_mul(self, rhs: f128) -> f128 {
        intrinsics::fmul_algebraic(self, rhs)
    }

    /// 允許基於代數規則最佳化的浮點除法。
    ///
    /// 更多資訊請參閱[代數運算子](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_div(self, rhs: f128) -> f128 {
        intrinsics::fdiv_algebraic(self, rhs)
    }

    /// 允許基於代數規則最佳化的浮點餘數。
    ///
    /// 更多資訊請參閱[代數運算子](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_rem(self, rhs: f128) -> f128 {
        intrinsics::frem_algebraic(self, rhs)
    }
}

// Functions in this module fall into `core_float_math`
// FIXME(f16_f128): all doctests must be gated to platforms that have `long double` === `_Float128`
// due to https://github.com/llvm/llvm-project/issues/44744. aarch64 linux matches this.
// #[unstable(feature = "core_float_math", issue = "137578")]
#[cfg(not(test))]
#[doc(test(attr(feature(cfg_target_has_reliable_f16_f128), expect(internal_features))))]
impl f128 {
    /// 回傳小於或等於 `self` 的最大整數。
    ///
    /// 此函式始終回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let f = 3.7_f128;
    /// let g = 3.0_f128;
    /// let h = -3.7_f128;
    ///
    /// assert_eq!(f.floor(), 3.0);
    /// assert_eq!(g.floor(), 3.0);
    /// assert_eq!(h.floor(), -4.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn floor(self) -> f128 {
        intrinsics::floorf128(self)
    }

    /// 回傳大於或等於 `self` 的最小整數。
    ///
    /// 此函式始終回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let f = 3.01_f128;
    /// let g = 4.0_f128;
    ///
    /// assert_eq!(f.ceil(), 4.0);
    /// assert_eq!(g.ceil(), 4.0);
    /// # }
    /// ```
    #[inline]
    #[doc(alias = "ceiling")]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn ceil(self) -> f128 {
        intrinsics::ceilf128(self)
    }

    /// 回傳最接近 `self` 的整數。若值恰好在兩個整數中間，
    /// 則向遠離 `0.0` 的方向捨入。
    ///
    /// 此函式始終回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let f = 3.3_f128;
    /// let g = -3.3_f128;
    /// let h = -3.7_f128;
    /// let i = 3.5_f128;
    /// let j = 4.5_f128;
    ///
    /// assert_eq!(f.round(), 3.0);
    /// assert_eq!(g.round(), -3.0);
    /// assert_eq!(h.round(), -4.0);
    /// assert_eq!(i.round(), 4.0);
    /// assert_eq!(j.round(), 5.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn round(self) -> f128 {
        intrinsics::roundf128(self)
    }

    /// 回傳最接近某數的整數。將恰好在中間的情況捨入到
    /// 最低有效位元為偶數的數。
    ///
    /// 此函式始終回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let f = 3.3_f128;
    /// let g = -3.3_f128;
    /// let h = 3.5_f128;
    /// let i = 4.5_f128;
    ///
    /// assert_eq!(f.round_ties_even(), 3.0);
    /// assert_eq!(g.round_ties_even(), -3.0);
    /// assert_eq!(h.round_ties_even(), 4.0);
    /// assert_eq!(i.round_ties_even(), 4.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn round_ties_even(self) -> f128 {
        intrinsics::round_ties_even_f128(self)
    }

    /// 回傳 `self` 的整數部分。
    /// 這意味著非整數數字始終向零截斷。
    ///
    /// 此函式始終回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let f = 3.7_f128;
    /// let g = 3.0_f128;
    /// let h = -3.7_f128;
    ///
    /// assert_eq!(f.trunc(), 3.0);
    /// assert_eq!(g.trunc(), 3.0);
    /// assert_eq!(h.trunc(), -3.0);
    /// # }
    /// ```
    #[inline]
    #[doc(alias = "truncate")]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn trunc(self) -> f128 {
        intrinsics::truncf128(self)
    }

    /// 回傳 `self` 的小數部分。
    ///
    /// 此函式始終回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let x = 3.6_f128;
    /// let y = -3.6_f128;
    /// let abs_difference_x = (x.fract() - 0.6).abs();
    /// let abs_difference_y = (y.fract() - (-0.6)).abs();
    ///
    /// assert!(abs_difference_x <= f128::EPSILON);
    /// assert!(abs_difference_y <= f128::EPSILON);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[rustc_const_unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn fract(self) -> f128 {
        self - self.trunc()
    }

    /// 融合乘加（fused multiply-add）。計算 `(self * a) + b`，只有一次捨入誤差，
    /// 比非融合乘加產生更精確的結果。
    ///
    /// 若目標架構有專用的 `fma` CPU 指令，使用 `mul_add` *可能*比
    /// 非融合乘加更有效率。然而，這並非總是如此，
    /// 且高度依賴於針對特定目標硬體設計演算法。
    ///
    /// # 精度
    ///
    /// 此操作的結果保證是四捨五入的無限精度結果。
    /// 它由 IEEE 754 規定為 `fusedMultiplyAdd`，且保證不會改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let m = 10.0_f128;
    /// let x = 4.0_f128;
    /// let b = 60.0_f128;
    ///
    /// assert_eq!(m.mul_add(x, b), 100.0);
    /// assert_eq!(m * x + b, 100.0);
    ///
    /// let one_plus_eps = 1.0_f128 + f128::EPSILON;
    /// let one_minus_eps = 1.0_f128 - f128::EPSILON;
    /// let minus_one = -1.0_f128;
    ///
    /// // The exact result (1 + eps) * (1 - eps) = 1 - eps * eps.
    /// assert_eq!(one_plus_eps.mul_add(one_minus_eps, minus_one), -f128::EPSILON * f128::EPSILON);
    /// // Different rounding with the non-fused multiply and add.
    /// assert_eq!(one_plus_eps * one_minus_eps + minus_one, 0.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[doc(alias = "fmaf128", alias = "fusedMultiplyAdd")]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn mul_add(self, a: f128, b: f128) -> f128 {
        intrinsics::fmaf128(self, a, b)
    }

    /// 計算歐幾里得除法，即 `rem_euclid` 的對應方法。
    ///
    /// 這計算整數 `n` 使得
    /// `self = n * rhs + self.rem_euclid(rhs)`。
    /// 換句話說，結果是 `self / rhs` 捨入到整數 `n`，
    /// 使得 `self >= n * rhs`。
    ///
    /// # 精度
    ///
    /// 此操作的結果保證是四捨五入的無限精度結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let a: f128 = 7.0;
    /// let b = 4.0;
    /// assert_eq!(a.div_euclid(b), 1.0); // 7.0 > 4.0 * 1.0
    /// assert_eq!((-a).div_euclid(b), -2.0); // -7.0 >= 4.0 * -2.0
    /// assert_eq!(a.div_euclid(-b), -1.0); // 7.0 >= -4.0 * -1.0
    /// assert_eq!((-a).div_euclid(-b), 2.0); // -7.0 >= -4.0 * 2.0
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn div_euclid(self, rhs: f128) -> f128 {
        let q = (self / rhs).trunc();
        if self % rhs < 0.0 {
            return if rhs > 0.0 { q - 1.0 } else { q + 1.0 };
        }
        q
    }

    /// 計算 `self` 除以 `rhs` 時的最小非負餘數。
    ///
    /// 在大多數情況下，回傳值 `r` 滿足 `0.0 <= r < rhs.abs()`。
    /// 但是，由於浮點捨入誤差，若 `self` 的量值遠小於 `rhs.abs()`
    /// 且 `self < 0.0`，可能導致 `r == rhs.abs()`，違反數學定義。
    /// 此結果不是函式值域的元素，但它是實數中最接近的浮點數，
    /// 因此近似地滿足性質
    /// `self == self.div_euclid(rhs) * rhs + self.rem_euclid(rhs)`。
    ///
    /// # 精度
    ///
    /// 此操作的結果保證是四捨五入的無限精度結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let a: f128 = 7.0;
    /// let b = 4.0;
    /// assert_eq!(a.rem_euclid(b), 3.0);
    /// assert_eq!((-a).rem_euclid(b), 1.0);
    /// assert_eq!(a.rem_euclid(-b), 3.0);
    /// assert_eq!((-a).rem_euclid(-b), 1.0);
    /// // limitation due to round-off error
    /// assert!((-f128::EPSILON).rem_euclid(3.0) != 0.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[doc(alias = "modulo", alias = "mod")]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn rem_euclid(self, rhs: f128) -> f128 {
        let r = self % rhs;
        if r < 0.0 { r + rhs.abs() } else { r }
    }

    /// 將數提升到整數次方。
    ///
    /// 使用此函式通常比使用 `powf` 更快。
    /// 它可能與 `powf` 有不同的捨入操作順序，
    /// 因此結果不保證一致。
    ///
    /// 請注意，此函式的特殊之處在於它可以為 NaN 輸入回傳非 NaN 結果。
    /// 例如，`f128::powi(f128::NAN, 0)` 回傳 `1.0`。但是，若輸入是*發訊號*
    /// NaN，則結果非確定性地為 NaN 或對應靜默 NaN 會產生的結果。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一次執行中每次呼叫都可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let x = 2.0_f128;
    /// let abs_difference = (x.powi(2) - (x * x)).abs();
    /// assert!(abs_difference <= f128::EPSILON);
    ///
    /// assert_eq!(f128::powi(f128::NAN, 0), 1.0);
    /// assert_eq!(f128::powi(0.0, 0), 1.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn powi(self, n: i32) -> f128 {
        intrinsics::powif128(self, n)
    }

    /// 回傳一個數的平方根。
    ///
    /// 若 `self` 是除 `-0.0` 以外的負數，則回傳 NaN。
    ///
    /// # 精度
    ///
    /// 此操作的結果保證是四捨五入的無限精度結果。
    /// 它由 IEEE 754 規定為 `squareRoot`，且保證不會改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f128)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f128_math)] {
    ///
    /// let positive = 4.0_f128;
    /// let negative = -4.0_f128;
    /// let negative_zero = -0.0_f128;
    ///
    /// assert_eq!(positive.sqrt(), 2.0);
    /// assert!(negative.sqrt().is_nan());
    /// assert!(negative_zero.sqrt() == negative_zero);
    /// # }
    /// ```
    #[inline]
    #[doc(alias = "squareRoot")]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f128", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn sqrt(self) -> f128 {
        intrinsics::sqrtf128(self)
    }
}
