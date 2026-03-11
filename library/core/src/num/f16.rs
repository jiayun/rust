//! `f16` 半精度浮點數型別的常數。
//!
//! *[另請參閱 `f16` 原始型別][f16]。*
//!
//! 具有數學意義的數值定義在 `consts` 子模組中。
//!
//! 對於直接定義在本模組中的常數
//! （有別於定義在 `consts` 子模組中的常數），
//! 新程式碼應改用直接定義在
//! `f16` 型別上的關聯常數。

#![unstable(feature = "f16", issue = "116909")]

use crate::convert::FloatToInt;
use crate::num::FpCategory;
#[cfg(not(test))]
use crate::num::libm;
use crate::panic::const_assert;
use crate::{intrinsics, mem};

/// 基本數學常數。
#[unstable(feature = "f16", issue = "116909")]
#[rustc_diagnostic_item = "f16_consts_mod"]
pub mod consts {
    // FIXME: replace with mathematical constants from cmath.

    /// 阿基米德常數 (π)
    #[unstable(feature = "f16", issue = "116909")]
    pub const PI: f16 = 3.14159265358979323846264338327950288_f16;

    /// 完整圓周常數 (τ)
    ///
    /// 等於 2π。
    #[unstable(feature = "f16", issue = "116909")]
    pub const TAU: f16 = 6.28318530717958647692528676655900577_f16;

    /// 黃金比例 (φ)
    #[unstable(feature = "f16", issue = "116909")]
    pub const GOLDEN_RATIO: f16 = 1.618033988749894848204586834365638118_f16;

    /// 歐拉-馬斯克若尼常數 (γ)
    #[unstable(feature = "f16", issue = "116909")]
    pub const EULER_GAMMA: f16 = 0.577215664901532860606512090082402431_f16;

    /// π/2
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_PI_2: f16 = 1.57079632679489661923132169163975144_f16;

    /// π/3
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_PI_3: f16 = 1.04719755119659774615421446109316763_f16;

    /// π/4
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_PI_4: f16 = 0.785398163397448309615660845819875721_f16;

    /// π/6
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_PI_6: f16 = 0.52359877559829887307710723054658381_f16;

    /// π/8
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_PI_8: f16 = 0.39269908169872415480783042290993786_f16;

    /// 1/π
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_1_PI: f16 = 0.318309886183790671537767526745028724_f16;

    /// 1/sqrt(π)
    #[unstable(feature = "f16", issue = "116909")]
    // Also, #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_PI: f16 = 0.564189583547756286948079451560772586_f16;

    /// 1/sqrt(2π)
    #[doc(alias = "FRAC_1_SQRT_TAU")]
    #[unstable(feature = "f16", issue = "116909")]
    // Also, #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_2PI: f16 = 0.398942280401432677939946059934381868_f16;

    /// 2/π
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_2_PI: f16 = 0.636619772367581343075535053490057448_f16;

    /// 2/sqrt(π)
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_2_SQRT_PI: f16 = 1.12837916709551257389615890312154517_f16;

    /// sqrt(2)
    #[unstable(feature = "f16", issue = "116909")]
    pub const SQRT_2: f16 = 1.41421356237309504880168872420969808_f16;

    /// 1/sqrt(2)
    #[unstable(feature = "f16", issue = "116909")]
    pub const FRAC_1_SQRT_2: f16 = 0.707106781186547524400844362104849039_f16;

    /// sqrt(3)
    #[unstable(feature = "f16", issue = "116909")]
    // Also, #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const SQRT_3: f16 = 1.732050807568877293527446341505872367_f16;

    /// 1/sqrt(3)
    #[unstable(feature = "f16", issue = "116909")]
    // Also, #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_3: f16 = 0.577350269189625764509148780501957456_f16;

    /// 歐拉數 (e)
    #[unstable(feature = "f16", issue = "116909")]
    pub const E: f16 = 2.71828182845904523536028747135266250_f16;

    /// log<sub>2</sub>(10)
    #[unstable(feature = "f16", issue = "116909")]
    pub const LOG2_10: f16 = 3.32192809488736234787031942948939018_f16;

    /// log<sub>2</sub>(e)
    #[unstable(feature = "f16", issue = "116909")]
    pub const LOG2_E: f16 = 1.44269504088896340735992468100189214_f16;

    /// log<sub>10</sub>(2)
    #[unstable(feature = "f16", issue = "116909")]
    pub const LOG10_2: f16 = 0.301029995663981195213738894724493027_f16;

    /// log<sub>10</sub>(e)
    #[unstable(feature = "f16", issue = "116909")]
    pub const LOG10_E: f16 = 0.434294481903251827651128918916605082_f16;

    /// ln(2)
    #[unstable(feature = "f16", issue = "116909")]
    pub const LN_2: f16 = 0.693147180559945309417232121458176568_f16;

    /// ln(10)
    #[unstable(feature = "f16", issue = "116909")]
    pub const LN_10: f16 = 2.30258509299404568401799145468436421_f16;
}

impl f16 {
    // FIXME(f16_f128): almost all methods in this `impl` are missing examples and a const
    // implementation. Add these once we can run code on all platforms and have f16/f128 in CTFE.

    /// `f16` 內部表示的基數或底數。
    #[unstable(feature = "f16", issue = "116909")]
    pub const RADIX: u32 = 2;

    /// 以 2 為底的有效位數。
    ///
    /// 注意，位元表示中尾數的大小比此值少一，
    /// 因為前導的 1 並未明確儲存。
    #[unstable(feature = "f16", issue = "116909")]
    pub const MANTISSA_DIGITS: u32 = 11;

    /// 以 10 為底的近似有效位數。
    ///
    /// 這是最大的 <i>x</i>，使得任何具有 <i>x</i>
    /// 位有效數字的十進位數都能無損地轉換為 `f16` 再轉換回來。
    ///
    /// 等於 floor(log<sub>10</sub>&nbsp;2<sup>[`MANTISSA_DIGITS`]&nbsp;&minus;&nbsp;1</sup>)。
    ///
    /// [`MANTISSA_DIGITS`]: f16::MANTISSA_DIGITS
    #[unstable(feature = "f16", issue = "116909")]
    pub const DIGITS: u32 = 3;

    /// `f16` 的[機器精度（Machine epsilon）][Machine epsilon]值。
    ///
    /// 這是 `1.0` 與下一個較大的可表示數之間的差值。
    ///
    /// 等於 2<sup>1&nbsp;&minus;&nbsp;[`MANTISSA_DIGITS`]</sup>。
    ///
    /// [Machine epsilon]: https://en.wikipedia.org/wiki/Machine_epsilon
    /// [`MANTISSA_DIGITS`]: f16::MANTISSA_DIGITS
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_diagnostic_item = "f16_epsilon"]
    pub const EPSILON: f16 = 9.7656e-4_f16;

    /// 最小有限 `f16` 值。
    ///
    /// 等於 &minus;[`MAX`]。
    ///
    /// [`MAX`]: f16::MAX
    #[unstable(feature = "f16", issue = "116909")]
    pub const MIN: f16 = -6.5504e+4_f16;
    /// 最小正規 `f16` 正值。
    ///
    /// 等於 2<sup>[`MIN_EXP`]&nbsp;&minus;&nbsp;1</sup>。
    ///
    /// [`MIN_EXP`]: f16::MIN_EXP
    #[unstable(feature = "f16", issue = "116909")]
    pub const MIN_POSITIVE: f16 = 6.1035e-5_f16;
    /// 最大有限 `f16` 值。
    ///
    /// 等於
    /// (1&nbsp;&minus;&nbsp;2<sup>&minus;[`MANTISSA_DIGITS`]</sup>)&nbsp;2<sup>[`MAX_EXP`]</sup>。
    ///
    /// [`MANTISSA_DIGITS`]: f16::MANTISSA_DIGITS
    /// [`MAX_EXP`]: f16::MAX_EXP
    #[unstable(feature = "f16", issue = "116909")]
    pub const MAX: f16 = 6.5504e+4_f16;

    /// 比有效數介於 1 ≤ x < 2 的最小可能*正規* 2 次冪指數大 1
    /// （即 IEEE 定義）。
    ///
    /// 這對應於有效數介於 0.5 ≤ x < 1 的最小可能*正規* 2 次冪指數的精確值
    /// （即 C 語言定義）。
    /// 換句話說，此型別可表示的所有正規數都
    /// 大於或等於 0.5&nbsp;×&nbsp;2<sup><i>MIN_EXP</i></sup>。
    #[unstable(feature = "f16", issue = "116909")]
    pub const MIN_EXP: i32 = -13;
    /// 比有效數介於 1 ≤ x < 2 的最大可能 2 次冪指數大 1
    /// （即 IEEE 定義）。
    ///
    /// 這對應於有效數介於 0.5 ≤ x < 1 的最大可能 2 次冪指數的精確值
    /// （即 C 語言定義）。
    /// 換句話說，此型別可表示的所有數都
    /// 嚴格小於 2<sup><i>MAX_EXP</i></sup>。
    #[unstable(feature = "f16", issue = "116909")]
    pub const MAX_EXP: i32 = 16;

    /// 使 10<sup><i>x</i></sup> 為正規數的最小 <i>x</i>。
    ///
    /// 等於 ceil(log<sub>10</sub>&nbsp;[`MIN_POSITIVE`])。
    ///
    /// [`MIN_POSITIVE`]: f16::MIN_POSITIVE
    #[unstable(feature = "f16", issue = "116909")]
    pub const MIN_10_EXP: i32 = -4;
    /// 使 10<sup><i>x</i></sup> 為正規數的最大 <i>x</i>。
    ///
    /// 等於 floor(log<sub>10</sub>&nbsp;[`MAX`])。
    ///
    /// [`MAX`]: f16::MAX
    #[unstable(feature = "f16", issue = "116909")]
    pub const MAX_10_EXP: i32 = 4;

    /// 非數值（NaN）。
    ///
    /// 注意，IEEE 754 並非只定義了單一的 NaN 值；大量位元模式都被
    /// 視為 NaN。此外，該標準區分了「訊號型」和
    /// 「靜默型」NaN，並允許檢視其「承載資料」（位元模式中未指定的位元）
    /// 及其符號。詳情請參閱 [NaN 位元模式規格](f32#nan-bit-patterns)。
    ///
    /// 此常數保證為靜默 NaN（在遵循 Rust 假設的目標平台上，
    /// 靜默/訊號位元設為 1 表示靜默 NaN）。除此之外，
    /// 對此處選擇的特定位元模式不作任何保證：承載資料和符號均為任意值。
    /// 具體的位元模式可能因 Rust 版本和目標平台而異。
    #[allow(clippy::eq_op)]
    #[rustc_diagnostic_item = "f16_nan"]
    #[unstable(feature = "f16", issue = "116909")]
    pub const NAN: f16 = 0.0_f16 / 0.0_f16;

    /// 無限大 (∞)。
    #[unstable(feature = "f16", issue = "116909")]
    pub const INFINITY: f16 = 1.0_f16 / 0.0_f16;

    /// 負無限大 (−∞)。
    #[unstable(feature = "f16", issue = "116909")]
    pub const NEG_INFINITY: f16 = -1.0_f16 / 0.0_f16;

    /// 符號位元
    pub(crate) const SIGN_MASK: u16 = 0x8000;

    /// 指數遮罩
    pub(crate) const EXP_MASK: u16 = 0x7c00;

    /// 尾數遮罩
    pub(crate) const MAN_MASK: u16 = 0x03ff;

    /// 最小可表示正值（最小次正規數）
    const TINY_BITS: u16 = 0x1;

    /// 最小可表示負值（最小負次正規數）
    const NEG_TINY_BITS: u16 = Self::TINY_BITS | Self::SIGN_MASK;

    /// 若此值為 NaN 則回傳 `true`。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let nan = f16::NAN;
    /// let f = 7.0_f16;
    ///
    /// assert!(nan.is_nan());
    /// assert!(!f.is_nan());
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    #[allow(clippy::eq_op)] // > if you intended to check if the operand is NaN, use `.is_nan()` instead :)
    pub const fn is_nan(self) -> bool {
        self != self
    }

    /// 若此值為正無限大或負無限大則回傳 `true`，
    /// 否則回傳 `false`。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 7.0f16;
    /// let inf = f16::INFINITY;
    /// let neg_inf = f16::NEG_INFINITY;
    /// let nan = f16::NAN;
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
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn is_infinite(self) -> bool {
        (self == f16::INFINITY) | (self == f16::NEG_INFINITY)
    }

    /// 若此數既非無限大也非 NaN 則回傳 `true`。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 7.0f16;
    /// let inf: f16 = f16::INFINITY;
    /// let neg_inf: f16 = f16::NEG_INFINITY;
    /// let nan: f16 = f16::NAN;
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
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    pub const fn is_finite(self) -> bool {
        // There's no need to handle NaN separately: if self is NaN,
        // the comparison is not true, exactly as desired.
        self.abs() < Self::INFINITY
    }

    /// 若此數為[次正規數（subnormal）][subnormal]則回傳 `true`。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let min = f16::MIN_POSITIVE; // 6.1035e-5
    /// let max = f16::MAX;
    /// let lower_than_min = 1.0e-7_f16;
    /// let zero = 0.0_f16;
    ///
    /// assert!(!min.is_subnormal());
    /// assert!(!max.is_subnormal());
    ///
    /// assert!(!zero.is_subnormal());
    /// assert!(!f16::NAN.is_subnormal());
    /// assert!(!f16::INFINITY.is_subnormal());
    /// // Values between `0` and `min` are Subnormal.
    /// assert!(lower_than_min.is_subnormal());
    /// # }
    /// ```
    /// [subnormal]: https://en.wikipedia.org/wiki/Denormal_number
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn is_subnormal(self) -> bool {
        matches!(self.classify(), FpCategory::Subnormal)
    }

    /// 若此數既非零、無限大、[次正規數（subnormal）][subnormal]，也非 NaN 則回傳 `true`。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let min = f16::MIN_POSITIVE; // 6.1035e-5
    /// let max = f16::MAX;
    /// let lower_than_min = 1.0e-7_f16;
    /// let zero = 0.0_f16;
    ///
    /// assert!(min.is_normal());
    /// assert!(max.is_normal());
    ///
    /// assert!(!zero.is_normal());
    /// assert!(!f16::NAN.is_normal());
    /// assert!(!f16::INFINITY.is_normal());
    /// // Values between `0` and `min` are Subnormal.
    /// assert!(!lower_than_min.is_normal());
    /// # }
    /// ```
    /// [subnormal]: https://en.wikipedia.org/wiki/Denormal_number
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn is_normal(self) -> bool {
        matches!(self.classify(), FpCategory::Normal)
    }

    /// 回傳此數的浮點數分類。若只需測試某一個屬性，
    /// 通常使用特定的謂詞函式會更快。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// use std::num::FpCategory;
    ///
    /// let num = 12.4_f16;
    /// let inf = f16::INFINITY;
    ///
    /// assert_eq!(num.classify(), FpCategory::Normal);
    /// assert_eq!(inf.classify(), FpCategory::Infinite);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn classify(self) -> FpCategory {
        let b = self.to_bits();
        match (b & Self::MAN_MASK, b & Self::EXP_MASK) {
            (0, Self::EXP_MASK) => FpCategory::Infinite,
            (_, Self::EXP_MASK) => FpCategory::Nan,
            (0, 0) => FpCategory::Zero,
            (_, 0) => FpCategory::Subnormal,
            _ => FpCategory::Normal,
        }
    }

    /// 若 `self` 具有正符號則回傳 `true`，包含 `+0.0`、符號位元為正的 NaN
    /// 以及正無限大。
    ///
    /// 注意，IEEE 754 對 NaN 的符號位元不賦予任何意義，
    /// 且由於 Rust 不保證 NaN 的位元模式在算術運算中保持不變，
    /// `is_sign_positive` 對 NaN 的結果可能產生非預期或不可移植的結果。
    /// 詳情請參閱 [NaN 位元模式規格](f32#nan-bit-patterns)。
    /// 若需要完全可移植的行為，請使用 `self.signum() == 1.0`
    /// （對所有 NaN 都會回傳 `false`）。
    ///
    /// ```
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): LLVM crashes on s390x, llvm/llvm-project#50374
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 7.0_f16;
    /// let g = -7.0_f16;
    ///
    /// assert!(f.is_sign_positive());
    /// assert!(!g.is_sign_positive());
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn is_sign_positive(self) -> bool {
        !self.is_sign_negative()
    }

    /// 若 `self` 具有負號則回傳 `true`，包括 `-0.0`、具有負號位元的 NaN
    /// 以及負無限大。
    ///
    /// 請注意，IEEE 754 對 NaN 的符號位元不賦予任何意義，
    /// 而且由於 Rust 不保證 NaN 的位元模式在算術運算後得以保留，
    /// 對 NaN 呼叫 `is_sign_negative` 可能產生意外或不可移植的結果。
    /// 詳情請參閱 [NaN 位元模式規範](f32#nan-bit-patterns)。
    /// 若需要完全可移植的行為（對所有 NaN 回傳 `false`），
    /// 請使用 `self.signum() == -1.0`。
    ///
    /// ```
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): LLVM crashes on s390x, llvm/llvm-project#50374
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 7.0_f16;
    /// let g = -7.0_f16;
    ///
    /// assert!(!f.is_sign_negative());
    /// assert!(g.is_sign_negative());
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn is_sign_negative(self) -> bool {
        // IEEE754 says: isSignMinus(x) is true if and only if x has negative sign. isSignMinus
        // applies to zeros and NaNs as well.
        // SAFETY: This is just transmuting to get the sign bit, it's fine.
        (self.to_bits() & (1 << 15)) != 0
    }

    /// 回傳大於 `self` 的最小數。
    ///
    /// 設 `TINY` 為最小的可表示正 `f16`。那麼：
    ///  - 若 `self.is_nan()`，回傳 `self`；
    ///  - 若 `self` 為 [`NEG_INFINITY`]，回傳 [`MIN`]；
    ///  - 若 `self` 為 `-TINY`，回傳 -0.0；
    ///  - 若 `self` 為 -0.0 或 +0.0，回傳 `TINY`；
    ///  - 若 `self` 為 [`MAX`] 或 [`INFINITY`]，回傳 [`INFINITY`]；
    ///  - 否則回傳大於 `self` 的唯一最小值。
    ///
    /// 對所有非 NaN 的 `x`，恆等式 `x.next_up() == -(-x).next_down()` 成立。
    /// 當 `x` 為有限數時，`x == x.next_up().next_down()` 也成立。
    ///
    /// ```rust
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): ABI issues on MSVC
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// // f16::EPSILON is the difference between 1.0 and the next number up.
    /// assert_eq!(1.0f16.next_up(), 1.0 + f16::EPSILON);
    /// // But not for most numbers.
    /// assert!(0.1f16.next_up() < 0.1 + f16::EPSILON);
    /// assert_eq!(4356f16.next_up(), 4360.0);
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
    #[unstable(feature = "f16", issue = "116909")]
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
    /// 設 `TINY` 為最小的可表示正 `f16`。那麼：
    ///  - 若 `self.is_nan()`，回傳 `self`；
    ///  - 若 `self` 為 [`INFINITY`]，回傳 [`MAX`]；
    ///  - 若 `self` 為 `TINY`，回傳 0.0；
    ///  - 若 `self` 為 -0.0 或 +0.0，回傳 `-TINY`；
    ///  - 若 `self` 為 [`MIN`] 或 [`NEG_INFINITY`]，回傳 [`NEG_INFINITY`]；
    ///  - 否則回傳小於 `self` 的唯一最大值。
    ///
    /// 對所有非 NaN 的 `x`，恆等式 `x.next_down() == -(-x).next_up()` 成立。
    /// 當 `x` 為有限數時，`x == x.next_down().next_up()` 也成立。
    ///
    /// ```rust
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): ABI issues on MSVC
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let x = 1.0f16;
    /// // Clamp value into range [0, 1).
    /// let clamped = x.clamp(0.0, 1.0f16.next_down());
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
    #[unstable(feature = "f16", issue = "116909")]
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

    /// 取數的倒數（反數），`1/x`。
    ///
    /// ```
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): extendhfsf2, truncsfhf2, __gnu_h2f_ieee, __gnu_f2h_ieee missing for many platforms
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let x = 2.0_f16;
    /// let abs_difference = (x.recip() - (1.0 / x)).abs();
    ///
    /// assert!(abs_difference <= f16::EPSILON);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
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
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): extendhfsf2, truncsfhf2, __gnu_h2f_ieee, __gnu_f2h_ieee missing for many platforms
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let angle = std::f16::consts::PI;
    ///
    /// let abs_difference = (angle.to_degrees() - 180.0).abs();
    /// assert!(abs_difference <= 0.5);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_degrees(self) -> Self {
        // Use a literal to avoid double rounding, consts::PI is already rounded,
        // and dividing would round again.
        const PIS_IN_180: f16 = 57.2957795130823208767981548141051703_f16;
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
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): extendhfsf2, truncsfhf2, __gnu_h2f_ieee, __gnu_f2h_ieee missing for many platforms
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let angle = 180.0f16;
    ///
    /// let abs_difference = (angle.to_radians() - std::f16::consts::PI).abs();
    ///
    /// assert!(abs_difference <= 0.01);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_radians(self) -> f16 {
        // Use a literal to avoid double rounding, consts::PI is already rounded,
        // and dividing would round again.
        const RADS_PER_DEG: f16 = 0.017453292519943295769236907684886_f16;
        self * RADS_PER_DEG
    }

    /// 回傳兩數中的最大值，忽略 NaN。
    ///
    /// 若恰好有一個參數為 NaN（靜默或訊號），則回傳另一個參數。
    /// 若兩個參數都是 NaN，則回傳 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns)選取。
    /// 若兩個輸入相等（例如 `+0.0` 和 `-0.0` 的情況），
    /// 可能以不確定的方式回傳任一輸入。
    ///
    /// NaN 的處理遵循 IEEE 754-2019 的 `maximumNumber` 語義，
    /// 以相同方式處理所有 NaN 以確保運算具有結合律。
    /// 有號零的處理遵循 IEEE 754-2008 的 `maxNum` 語義。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(target_arch = "aarch64")] { // FIXME(f16_F128): rust-lang/rust#123885
    ///
    /// let x = 1.0f16;
    /// let y = 2.0f16;
    ///
    /// assert_eq!(x.max(y), y);
    /// assert_eq!(x.max(f16::NAN), x);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    pub const fn max(self, other: f16) -> f16 {
        intrinsics::maxnumf16(self, other)
    }

    /// 回傳兩數中的最小值，忽略 NaN。
    ///
    /// 若恰好有一個參數為 NaN（靜默或訊號），則回傳另一個參數。
    /// 若兩個參數都是 NaN，則回傳 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns)選取。
    /// 若兩個輸入相等（例如 `+0.0` 和 `-0.0` 的情況），
    /// 可能以不確定的方式回傳任一輸入。
    ///
    /// NaN 的處理遵循 IEEE 754-2019 的 `minimumNumber` 語義，
    /// 以相同方式處理所有 NaN 以確保運算具有結合律。
    /// 有號零的處理遵循 IEEE 754-2008 的 `minNum` 語義。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(target_arch = "aarch64")] { // FIXME(f16_F128): rust-lang/rust#123885
    ///
    /// let x = 1.0f16;
    /// let y = 2.0f16;
    ///
    /// assert_eq!(x.min(y), x);
    /// assert_eq!(x.min(f16::NAN), x);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    pub const fn min(self, other: f16) -> f16 {
        intrinsics::minnumf16(self, other)
    }

    /// 回傳兩數中的最大值，傳播 NaN。
    ///
    /// 若至少有一個參數為 NaN，則回傳 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns)選取。
    /// 此外，`-0.0` 被認為小於 `+0.0`，使此函式對非 NaN 輸入完全確定性。
    ///
    /// 這與 [`f16::max`] 相反，後者只在*兩個*參數都是 NaN 時才回傳 NaN，
    /// 且不能可靠地排序 `-0.0` 和 `+0.0`。
    ///
    /// 此函式遵循 IEEE 754-2019 的 `maximum` 語義。
    ///
    /// ```
    /// #![feature(f16)]
    /// #![feature(float_minimum_maximum)]
    /// # #[cfg(target_arch = "aarch64")] { // FIXME(f16_F128): rust-lang/rust#123885
    ///
    /// let x = 1.0f16;
    /// let y = 2.0f16;
    ///
    /// assert_eq!(x.maximum(y), y);
    /// assert!(x.maximum(f16::NAN).is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    // #[unstable(feature = "float_minimum_maximum", issue = "91079")]
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    pub const fn maximum(self, other: f16) -> f16 {
        intrinsics::maximumf16(self, other)
    }

    /// 回傳兩數中的最小值，傳播 NaN。
    ///
    /// 若至少有一個參數為 NaN，則回傳 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns)選取。
    /// 此外，`-0.0` 被認為小於 `+0.0`，使此函式對非 NaN 輸入完全確定性。
    ///
    /// 這與 [`f16::min`] 相反，後者只在*兩個*參數都是 NaN 時才回傳 NaN，
    /// 且不能可靠地排序 `-0.0` 和 `+0.0`。
    ///
    /// 此函式遵循 IEEE 754-2019 的 `minimum` 語義。
    ///
    /// ```
    /// #![feature(f16)]
    /// #![feature(float_minimum_maximum)]
    /// # #[cfg(target_arch = "aarch64")] { // FIXME(f16_F128): rust-lang/rust#123885
    ///
    /// let x = 1.0f16;
    /// let y = 2.0f16;
    ///
    /// assert_eq!(x.minimum(y), x);
    /// assert!(x.minimum(f16::NAN).is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    // #[unstable(feature = "float_minimum_maximum", issue = "91079")]
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    pub const fn minimum(self, other: f16) -> f16 {
        intrinsics::minimumf16(self, other)
    }

    /// 計算 `self` 與 `rhs` 之間的中點（平均值）。
    ///
    /// 當*任一*參數為 NaN，或提供 +inf 和 -inf 的組合作為參數時，
    /// 此函式回傳 NaN。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(target_arch = "aarch64")] { // FIXME(f16_F128): rust-lang/rust#123885
    ///
    /// assert_eq!(1f16.midpoint(4.0), 2.5);
    /// assert_eq!((-5.5f16).midpoint(8.0), 1.25);
    /// # }
    /// ```
    #[inline]
    #[doc(alias = "average")]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    pub const fn midpoint(self, other: f16) -> f16 {
        const HI: f16 = f16::MAX / 2.;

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

    /// 向零方向捨入並轉換為任意基本整數型別，
    /// 假設該值是有限的且適合該型別。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let value = 4.6_f16;
    /// let rounded = unsafe { value.to_int_unchecked::<u16>() };
    /// assert_eq!(rounded, 4);
    ///
    /// let value = -128.9_f16;
    /// let rounded = unsafe { value.to_int_unchecked::<i8>() };
    /// assert_eq!(rounded, i8::MIN);
    /// # }
    /// ```
    ///
    /// # 安全性
    ///
    /// 此值必須：
    ///
    /// * 不為 `NaN`
    /// * 不為無限大
    /// * 在截去小數部分後，可在回傳型別 `Int` 中表示
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub unsafe fn to_int_unchecked<Int>(self) -> Int
    where
        Self: FloatToInt<Int>,
    {
        // SAFETY: the caller must uphold the safety contract for
        // `FloatToInt::to_int_unchecked`.
        unsafe { FloatToInt::<Int>::to_int_unchecked(self) }
    }

    /// 原始轉型（transmute）到 `u16`。
    ///
    /// 目前在所有平台上與 `transmute::<f16, u16>(self)` 相同。
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](#method.from_bits)
    /// （幾乎沒有問題）。
    ///
    /// 請注意，此函式與 `as` 轉型不同，後者嘗試保留*數值*，
    /// 而非位元值。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// # // FIXME(f16_f128): enable this once const casting works
    /// # // assert_ne!((1f16).to_bits(), 1f16 as u128); // to_bits() is not casting!
    /// assert_eq!((12.5f16).to_bits(), 0x4a40);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    #[allow(unnecessary_transmutes)]
    pub const fn to_bits(self) -> u16 {
        // SAFETY: `u16` is a plain old datatype so we can always transmute to it.
        unsafe { mem::transmute(self) }
    }

    /// 從 `u16` 進行原始轉型（transmute）。
    ///
    /// 目前在所有平台上與 `transmute::<u16, f16>(v)` 相同。
    /// 事實證明這具有極高的可移植性，原因有兩個：
    ///
    /// * 浮點數和整數在所有支援的平台上具有相同的位元組序。
    /// * IEEE 754 非常精確地規定了浮點數的位元佈局。
    ///
    /// 不過有一個注意事項：在 2008 年版 IEEE 754 之前，
    /// 如何解釋 NaN 訊號位元並未實際規定。大多數平台
    /// （特別是 x86 和 ARM）採用了最終在 2008 年標準化的解釋，
    /// 但有些平台沒有（特別是 MIPS）。因此，MIPS 上的所有訊號 NaN
    /// 在 x86 上都是靜默 NaN，反之亦然。
    ///
    /// 此實作不是嘗試跨平台保留訊號性，而是傾向於保留確切的位元。
    /// 這意味著即使將此方法的結果從 x86 機器通過網路傳送到 MIPS 機器，
    /// 編碼在 NaN 中的任何有效載荷都將被保留。
    ///
    /// 若此方法的結果只由產生它們的同一架構處理，
    /// 則不存在可移植性問題。
    ///
    /// 若輸入不是 NaN，則不存在可移植性問題。
    ///
    /// 若您不關心訊號性（很可能如此），則不存在可移植性問題。
    ///
    /// 請注意，此函式與 `as` 轉型不同，後者嘗試保留*數值*，
    /// 而非位元值。
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let v = f16::from_bits(0x4a40);
    /// assert_eq!(v, 12.5);
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    #[allow(unnecessary_transmutes)]
    pub const fn from_bits(v: u16) -> Self {
        // It turns out the safety issues with sNaN were overblown! Hooray!
        // SAFETY: `u16` is a plain old datatype so we can always transmute from it.
        unsafe { mem::transmute(v) }
    }

    /// 以大端序（網路位元組序）的位元組陣列形式，
    /// 回傳此浮點數的記憶體表示。
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): LLVM crashes on s390x, llvm/llvm-project#50374
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let bytes = 12.5f16.to_be_bytes();
    /// assert_eq!(bytes, [0x4a, 0x40]);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_be_bytes(self) -> [u8; 2] {
        self.to_bits().to_be_bytes()
    }

    /// 以小端序的位元組陣列形式，回傳此浮點數的記憶體表示。
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): LLVM crashes on s390x, llvm/llvm-project#50374
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let bytes = 12.5f16.to_le_bytes();
    /// assert_eq!(bytes, [0x40, 0x4a]);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_le_bytes(self) -> [u8; 2] {
        self.to_bits().to_le_bytes()
    }

    /// 以原生位元組序的位元組陣列形式，回傳此浮點數的記憶體表示。
    ///
    /// 由於使用目標平台的原生位元組序，可移植的程式碼應改用
    /// [`to_be_bytes`] 或 [`to_le_bytes`]（視情況選擇）。
    ///
    /// [`to_be_bytes`]: f16::to_be_bytes
    /// [`to_le_bytes`]: f16::to_le_bytes
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): LLVM crashes on s390x, llvm/llvm-project#50374
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let bytes = 12.5f16.to_ne_bytes();
    /// assert_eq!(
    ///     bytes,
    ///     if cfg!(target_endian = "big") {
    ///         [0x4a, 0x40]
    ///     } else {
    ///         [0x40, 0x4a]
    ///     }
    /// );
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub const fn to_ne_bytes(self) -> [u8; 2] {
        self.to_bits().to_ne_bytes()
    }

    /// 從大端序的位元組陣列表示建立浮點值。
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let value = f16::from_be_bytes([0x4a, 0x40]);
    /// assert_eq!(value, 12.5);
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn from_be_bytes(bytes: [u8; 2]) -> Self {
        Self::from_bits(u16::from_be_bytes(bytes))
    }

    /// 從小端序的位元組陣列表示建立浮點值。
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let value = f16::from_le_bytes([0x40, 0x4a]);
    /// assert_eq!(value, 12.5);
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn from_le_bytes(bytes: [u8; 2]) -> Self {
        Self::from_bits(u16::from_le_bytes(bytes))
    }

    /// 從原生位元組序的位元組陣列表示建立浮點值。
    ///
    /// 由於使用目標平台的原生位元組序，可移植的程式碼可能應改用
    /// [`from_be_bytes`] 或 [`from_le_bytes`]（視情況選擇）。
    ///
    /// [`from_be_bytes`]: f16::from_be_bytes
    /// [`from_le_bytes`]: f16::from_le_bytes
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let value = f16::from_ne_bytes(if cfg!(target_endian = "big") {
    ///     [0x4a, 0x40]
    /// } else {
    ///     [0x40, 0x4a]
    /// });
    /// assert_eq!(value, 12.5);
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    pub const fn from_ne_bytes(bytes: [u8; 2]) -> Self {
        Self::from_bits(u16::from_ne_bytes(bytes))
    }

    /// 回傳 `self` 與 `other` 之間的排序。
    ///
    /// 與浮點數之間的標準偏序比較不同，此比較始終根據
    /// IEEE 754（2008 修訂版）浮點標準中定義的 `totalOrder` 謂詞
    /// 產生排序。值按以下序列排序：
    ///
    /// - 負靜默 NaN
    /// - 負訊號 NaN
    /// - 負無限大
    /// - 負數
    /// - 負次正規範數
    /// - 負零
    /// - 正零
    /// - 正次正規範數
    /// - 正數
    /// - 正無限大
    /// - 正訊號 NaN
    /// - 正靜默 NaN。
    ///
    /// 此函式建立的排序不一定與 `f16` 的 [`PartialOrd`] 和 [`PartialEq`]
    /// 實作一致。例如，它們認為負零和正零相等，而 `total_cmp` 則不然。
    ///
    /// 訊號 NaN 位元的解釋遵循 IEEE 754 標準中的定義，
    /// 可能與某些較舊的不符合規範的硬體實作（例如 MIPS）的解釋不符。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # // FIXME(f16_f128): extendhfsf2, truncsfhf2, __gnu_h2f_ieee, __gnu_f2h_ieee missing for many platforms
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// struct GoodBoy {
    ///     name: &'static str,
    ///     weight: f16,
    /// }
    ///
    /// let mut bois = vec![
    ///     GoodBoy { name: "Pucci", weight: 0.1 },
    ///     GoodBoy { name: "Woofer", weight: 99.0 },
    ///     GoodBoy { name: "Yapper", weight: 10.0 },
    ///     GoodBoy { name: "Chonk", weight: f16::INFINITY },
    ///     GoodBoy { name: "Abs. Unit", weight: f16::NAN },
    ///     GoodBoy { name: "Floaty", weight: -5.0 },
    /// ];
    ///
    /// bois.sort_by(|a, b| a.weight.total_cmp(&b.weight));
    ///
    /// // `f16::NAN` could be positive or negative, which will affect the sort order.
    /// if f16::NAN.is_sign_negative() {
    ///     bois.into_iter().map(|b| b.weight)
    ///         .zip([f16::NAN, -5.0, 0.1, 10.0, 99.0, f16::INFINITY].iter())
    ///         .for_each(|(a, b)| assert_eq!(a.to_bits(), b.to_bits()))
    /// } else {
    ///     bois.into_iter().map(|b| b.weight)
    ///         .zip([-5.0, 0.1, 10.0, 99.0, f16::INFINITY, f16::NAN].iter())
    ///         .for_each(|(a, b)| assert_eq!(a.to_bits(), b.to_bits()))
    /// }
    /// # }
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
    pub const fn total_cmp(&self, other: &Self) -> crate::cmp::Ordering {
        let mut left = self.to_bits() as i16;
        let mut right = other.to_bits() as i16;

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
        left ^= (((left >> 15) as u16) >> 1) as i16;
        right ^= (((right >> 15) as u16) >> 1) as i16;

        left.cmp(&right)
    }

    /// 將值限制在某個區間內，除非它是 NaN。
    ///
    /// 若 `self` 大於 `max` 則回傳 `max`，若 `self` 小於 `min` 則回傳 `min`。
    /// 否則回傳 `self`。
    ///
    /// 請注意，若初始值為 NaN，此函式也回傳 NaN。
    /// 若結果為零，且三個輸入 `self`、`min` 和 `max` 中有不同符號的零，
    /// 則以不確定的方式回傳 `0.0` 或 `-0.0`。
    ///
    /// # 恐慌
    ///
    /// 若 `min > max`、`min` 為 NaN 或 `max` 為 NaN 則恐慌。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// assert!((-3.0f16).clamp(-2.0, 1.0) == -2.0);
    /// assert!((0.0f16).clamp(-2.0, 1.0) == 0.0);
    /// assert!((2.0f16).clamp(-2.0, 1.0) == 1.0);
    /// assert!((f16::NAN).clamp(-2.0, 1.0).is_nan());
    ///
    /// // These always returns zero, but the sign (which is ignored by `==`) is non-deterministic.
    /// assert!((0.0f16).clamp(-0.0, -0.0) == 0.0);
    /// assert!((1.0f16).clamp(-0.0, 0.0) == 0.0);
    /// // This is definitely a negative zero.
    /// assert!((-1.0f16).clamp(-0.0, 1.0).is_sign_negative());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn clamp(mut self, min: f16, max: f16) -> f16 {
        const_assert!(
            min <= max,
            "min > max, or either was NaN",
            "min > max, or either was NaN. min = {min:?}, max = {max:?}",
            min: f16,
            max: f16,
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
    /// 此方法將數的大小（絕對值）限制為最多 `limit`。
    ///
    /// 這在功能上等同於 `self.clamp(-limit, limit)`，但更明確地表達意圖。
    ///
    /// # 恐慌
    ///
    /// 若 `limit` 為負數或 NaN 則恐慌，因為這表示邏輯錯誤。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// #![feature(clamp_magnitude)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    /// assert_eq!(5.0f16.clamp_magnitude(3.0), 3.0);
    /// assert_eq!((-5.0f16).clamp_magnitude(3.0), -3.0);
    /// assert_eq!(2.0f16.clamp_magnitude(3.0), 2.0);
    /// assert_eq!((-2.0f16).clamp_magnitude(3.0), -2.0);
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "clamp_magnitude", issue = "148519")]
    #[must_use = "this returns the clamped value and does not modify the original"]
    pub fn clamp_magnitude(self, limit: f16) -> f16 {
        assert!(limit >= 0.0, "limit must be non-negative");
        let limit = limit.abs(); // Canonicalises -0.0 to 0.0
        self.clamp(-limit, limit)
    }

    /// 計算 `self` 的絕對值。
    ///
    /// 此函式始終回傳精確的結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let x = 3.5_f16;
    /// let y = -3.5_f16;
    ///
    /// assert_eq!(x.abs(), x);
    /// assert_eq!(y.abs(), -y);
    ///
    /// assert!(f16::NAN.abs().is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn abs(self) -> Self {
        // FIXME(f16_f128): replace with `intrinsics::fabsf16` when available
        Self::from_bits(self.to_bits() & !(1 << 15))
    }

    /// 回傳表示 `self` 符號的數。
    ///
    /// - 若數為正數、`+0.0` 或 `INFINITY` 則為 `1.0`
    /// - 若數為負數、`-0.0` 或 `NEG_INFINITY` 則為 `-1.0`
    /// - 若數為 NaN 則為 NaN
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 3.5_f16;
    ///
    /// assert_eq!(f.signum(), 1.0);
    /// assert_eq!(f16::NEG_INFINITY.signum(), -1.0);
    ///
    /// assert!(f16::NAN.signum().is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn signum(self) -> f16 {
        if self.is_nan() { Self::NAN } else { 1.0_f16.copysign(self) }
    }

    /// 回傳由 `self` 的大小和 `sign` 的符號組成的數。
    ///
    /// 若 `self` 和 `sign` 的符號相同則等於 `self`，否則等於 `-self`。
    /// 若 `self` 是 NaN，則回傳與 `self` 具有相同有效載荷
    /// 且符號位元為 `sign` 的 NaN。
    ///
    /// 若 `sign` 是 NaN，此運算仍會將其符號帶入結果。
    /// 請注意，IEEE 754 對 NaN 的符號位元不賦予任何意義，
    /// 而且由於 Rust 不保證 NaN 的位元模式在算術運算後得以保留，
    /// 以 `sign` 為 NaN 呼叫 `copysign` 的結果可能產生意外或不可移植的結果。
    /// 詳情請參閱 [NaN 位元模式規範](primitive@f32#nan-bit-patterns)。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(all(target_arch = "x86_64", target_os = "linux"))] {
    ///
    /// let f = 3.5_f16;
    ///
    /// assert_eq!(f.copysign(0.42), 3.5_f16);
    /// assert_eq!(f.copysign(-0.42), -3.5_f16);
    /// assert_eq!((-f).copysign(0.42), 3.5_f16);
    /// assert_eq!((-f).copysign(-0.42), -3.5_f16);
    ///
    /// assert!(f16::NAN.copysign(1.0).is_nan());
    /// # }
    /// ```
    #[inline]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn copysign(self, sign: f16) -> f16 {
        intrinsics::copysignf16(self, sign)
    }

    /// 允許基於代數規則進行優化的浮點加法。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_add(self, rhs: f16) -> f16 {
        intrinsics::fadd_algebraic(self, rhs)
    }

    /// 允許基於代數規則進行優化的浮點減法。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_sub(self, rhs: f16) -> f16 {
        intrinsics::fsub_algebraic(self, rhs)
    }

    /// 允許基於代數規則進行優化的浮點乘法。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_mul(self, rhs: f16) -> f16 {
        intrinsics::fmul_algebraic(self, rhs)
    }

    /// 允許基於代數規則進行優化的浮點除法。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_div(self, rhs: f16) -> f16 {
        intrinsics::fdiv_algebraic(self, rhs)
    }

    /// 允許基於代數規則進行優化的浮點取餘數。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_rem(self, rhs: f16) -> f16 {
        intrinsics::frem_algebraic(self, rhs)
    }
}

// Functions in this module fall into `core_float_math`
// #[unstable(feature = "core_float_math", issue = "137578")]
#[cfg(not(test))]
#[doc(test(attr(feature(cfg_target_has_reliable_f16_f128), expect(internal_features))))]
impl f16 {
    /// 回傳小於或等於 `self` 的最大整數。
    ///
    /// 此函式始終回傳精確的結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let f = 3.7_f16;
    /// let g = 3.0_f16;
    /// let h = -3.7_f16;
    ///
    /// assert_eq!(f.floor(), 3.0);
    /// assert_eq!(g.floor(), 3.0);
    /// assert_eq!(h.floor(), -4.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn floor(self) -> f16 {
        intrinsics::floorf16(self)
    }

    /// 回傳大於或等於 `self` 的最小整數。
    ///
    /// 此函式始終回傳精確的結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let f = 3.01_f16;
    /// let g = 4.0_f16;
    ///
    /// assert_eq!(f.ceil(), 4.0);
    /// assert_eq!(g.ceil(), 4.0);
    /// # }
    /// ```
    #[inline]
    #[doc(alias = "ceiling")]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn ceil(self) -> f16 {
        intrinsics::ceilf16(self)
    }

    /// 回傳最接近 `self` 的整數。若值恰好在兩個整數之間，
    /// 則向遠離 `0.0` 的方向捨入。
    ///
    /// 此函式始終回傳精確的結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let f = 3.3_f16;
    /// let g = -3.3_f16;
    /// let h = -3.7_f16;
    /// let i = 3.5_f16;
    /// let j = 4.5_f16;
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
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn round(self) -> f16 {
        intrinsics::roundf16(self)
    }

    /// 回傳最接近某數的整數。對半值（half-way cases）向最低有效位元為偶數的數捨入。
    ///
    /// 此函式始終回傳精確的結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let f = 3.3_f16;
    /// let g = -3.3_f16;
    /// let h = 3.5_f16;
    /// let i = 4.5_f16;
    ///
    /// assert_eq!(f.round_ties_even(), 3.0);
    /// assert_eq!(g.round_ties_even(), -3.0);
    /// assert_eq!(h.round_ties_even(), 4.0);
    /// assert_eq!(i.round_ties_even(), 4.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn round_ties_even(self) -> f16 {
        intrinsics::round_ties_even_f16(self)
    }

    /// 回傳 `self` 的整數部分。
    /// 這意味著非整數總是向零方向截斷。
    ///
    /// 此函式始終回傳精確的結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let f = 3.7_f16;
    /// let g = 3.0_f16;
    /// let h = -3.7_f16;
    ///
    /// assert_eq!(f.trunc(), 3.0);
    /// assert_eq!(g.trunc(), 3.0);
    /// assert_eq!(h.trunc(), -3.0);
    /// # }
    /// ```
    #[inline]
    #[doc(alias = "truncate")]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn trunc(self) -> f16 {
        intrinsics::truncf16(self)
    }

    /// 回傳 `self` 的小數部分。
    ///
    /// 此函式始終回傳精確的結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let x = 3.6_f16;
    /// let y = -3.6_f16;
    /// let abs_difference_x = (x.fract() - 0.6).abs();
    /// let abs_difference_y = (y.fract() - (-0.6)).abs();
    ///
    /// assert!(abs_difference_x <= f16::EPSILON);
    /// assert!(abs_difference_y <= f16::EPSILON);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[rustc_const_unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn fract(self) -> f16 {
        self - self.trunc()
    }

    /// 融合乘加（fused multiply-add）。計算 `(self * a) + b`，只有一次捨入誤差，
    /// 比非融合乘加產生更精確的結果。
    ///
    /// 若目標架構有專用的 `fma` CPU 指令，使用 `mul_add` *可能*比
    /// 非融合乘加更高效。但這並非總是如此，且很大程度取決於
    /// 針對特定目標硬體設計演算法。
    ///
    /// # 精度
    ///
    /// 此運算的結果保證是捨入的無限精度結果。
    /// 它在 IEEE 754 中被指定為 `fusedMultiplyAdd`，且保證不會改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let m = 10.0_f16;
    /// let x = 4.0_f16;
    /// let b = 60.0_f16;
    ///
    /// assert_eq!(m.mul_add(x, b), 100.0);
    /// assert_eq!(m * x + b, 100.0);
    ///
    /// let one_plus_eps = 1.0_f16 + f16::EPSILON;
    /// let one_minus_eps = 1.0_f16 - f16::EPSILON;
    /// let minus_one = -1.0_f16;
    ///
    /// // The exact result (1 + eps) * (1 - eps) = 1 - eps * eps.
    /// assert_eq!(one_plus_eps.mul_add(one_minus_eps, minus_one), -f16::EPSILON * f16::EPSILON);
    /// // Different rounding with the non-fused multiply and add.
    /// assert_eq!(one_plus_eps * one_minus_eps + minus_one, 0.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[doc(alias = "fmaf16", alias = "fusedMultiplyAdd")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn mul_add(self, a: f16, b: f16) -> f16 {
        intrinsics::fmaf16(self, a, b)
    }

    /// 計算歐幾里德除法，即 `rem_euclid` 的配對方法。
    ///
    /// 此方法計算整數 `n`，使得
    /// `self = n * rhs + self.rem_euclid(rhs)`。
    /// 換句話說，結果是 `self / rhs` 捨入為整數 `n`，
    /// 使得 `self >= n * rhs`。
    ///
    /// # 精度
    ///
    /// 此運算的結果保證是捨入的無限精度結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let a: f16 = 7.0;
    /// let b = 4.0;
    /// assert_eq!(a.div_euclid(b), 1.0); // 7.0 > 4.0 * 1.0
    /// assert_eq!((-a).div_euclid(b), -2.0); // -7.0 >= 4.0 * -2.0
    /// assert_eq!(a.div_euclid(-b), -1.0); // 7.0 >= -4.0 * -1.0
    /// assert_eq!((-a).div_euclid(-b), 2.0); // -7.0 >= -4.0 * 2.0
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn div_euclid(self, rhs: f16) -> f16 {
        let q = (self / rhs).trunc();
        if self % rhs < 0.0 {
            return if rhs > 0.0 { q - 1.0 } else { q + 1.0 };
        }
        q
    }

    /// 計算 `self` 除以 `rhs` 時的最小非負餘數。
    ///
    /// 在大多數情況下，回傳值 `r` 滿足 `0.0 <= r < rhs.abs()`。
    /// 但是，若 `self` 的大小遠小於 `rhs.abs()` 且 `self < 0.0`，
    /// 由於浮點捨入誤差，可能導致 `r == rhs.abs()`，違反數學定義。
    /// 此結果不是函式值域的元素，但它是實數中最接近的浮點數，
    /// 因此近似地滿足性質
    /// `self == self.div_euclid(rhs) * rhs + self.rem_euclid(rhs)`。
    ///
    /// # 精度
    ///
    /// 此運算的結果保證是捨入的無限精度結果。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let a: f16 = 7.0;
    /// let b = 4.0;
    /// assert_eq!(a.rem_euclid(b), 3.0);
    /// assert_eq!((-a).rem_euclid(b), 1.0);
    /// assert_eq!(a.rem_euclid(-b), 3.0);
    /// assert_eq!((-a).rem_euclid(-b), 1.0);
    /// // limitation due to round-off error
    /// assert!((-f16::EPSILON).rem_euclid(3.0) != 0.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[doc(alias = "modulo", alias = "mod")]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn rem_euclid(self, rhs: f16) -> f16 {
        let r = self % rhs;
        if r < 0.0 { r + rhs.abs() } else { r }
    }

    /// 將數提升為整數次方。
    ///
    /// 使用此函式通常比使用 `powf` 更快。
    /// 它可能有與 `powf` 不同的捨入運算序列，
    /// 因此結果不保證一致。
    ///
    /// 請注意，此函式的特殊之處在於它可以對 NaN 輸入回傳非 NaN 結果。
    /// 例如，`f16::powi(f16::NAN, 0)` 回傳 `1.0`。但是，若輸入是*訊號* NaN，
    /// 則結果以不確定的方式為 NaN 或對應靜默 NaN 會產生的結果。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一次執行中每次呼叫都可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let x = 2.0_f16;
    /// let abs_difference = (x.powi(2) - (x * x)).abs();
    /// assert!(abs_difference <= f16::EPSILON);
    ///
    /// assert_eq!(f16::powi(f16::NAN, 0), 1.0);
    /// assert_eq!(f16::powi(0.0, 0), 1.0);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn powi(self, n: i32) -> f16 {
        intrinsics::powif16(self, n)
    }

    /// 回傳數的平方根。
    ///
    /// 若 `self` 是除 `-0.0` 以外的負數，則回傳 NaN。
    ///
    /// # 精度
    ///
    /// 此運算的結果保證是捨入的無限精度結果。
    /// 它在 IEEE 754 中被指定為 `squareRoot`，且保證不會改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let positive = 4.0_f16;
    /// let negative = -4.0_f16;
    /// let negative_zero = -0.0_f16;
    ///
    /// assert_eq!(positive.sqrt(), 2.0);
    /// assert!(negative.sqrt().is_nan());
    /// assert!(negative_zero.sqrt() == negative_zero);
    /// # }
    /// ```
    #[inline]
    #[doc(alias = "squareRoot")]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn sqrt(self) -> f16 {
        intrinsics::sqrtf16(self)
    }

    /// 回傳數的立方根。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一次執行中每次呼叫都可能不同。
    ///
    /// 此函式目前對應於 Unix 和 Windows 上 libc 的 `cbrtf`。
    /// 請注意，這在未來可能會改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(f16)]
    /// # #[cfg(not(miri))]
    /// # #[cfg(target_has_reliable_f16_math)] {
    ///
    /// let x = 8.0f16;
    ///
    /// // x^(1/3) - 2 == 0
    /// let abs_difference = (x.cbrt() - 2.0).abs();
    ///
    /// assert!(abs_difference <= f16::EPSILON);
    /// # }
    /// ```
    #[inline]
    #[rustc_allow_incoherent_impl]
    #[unstable(feature = "f16", issue = "116909")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn cbrt(self) -> f16 {
        libm::cbrtf(self as f32) as f16
    }
}
