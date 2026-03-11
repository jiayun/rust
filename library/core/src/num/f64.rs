//! `f64` 雙精度浮點型別的常數。
//!
//! *[另請參閱 `f64` 基本型別][f64]。*
//!
//! 數學上重要的數值提供於 `consts` 子模組中。
//!
//! 對於直接在此模組中定義的常數
//!（與定義在 `consts` 子模組中的常數不同），
//! 新程式碼應改用直接定義在 `f64` 型別上的關聯常數。

#![stable(feature = "rust1", since = "1.0.0")]

use crate::convert::FloatToInt;
use crate::num::FpCategory;
use crate::panic::const_assert;
use crate::{intrinsics, mem};

/// `f64` 內部表示的基數（radix）。
/// 請改用 [`f64::RADIX`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let r = std::f64::RADIX;
///
/// // intended way
/// let r = f64::RADIX;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `RADIX` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_radix"]
pub const RADIX: u32 = f64::RADIX;

/// 以 2 為底的有效數字位數。
/// 請改用 [`f64::MANTISSA_DIGITS`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let d = std::f64::MANTISSA_DIGITS;
///
/// // intended way
/// let d = f64::MANTISSA_DIGITS;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(
    since = "TBD",
    note = "replaced by the `MANTISSA_DIGITS` associated constant on `f64`"
)]
#[rustc_diagnostic_item = "f64_legacy_const_mantissa_dig"]
pub const MANTISSA_DIGITS: u32 = f64::MANTISSA_DIGITS;

/// 以 10 為底的近似有效數字位數。
/// 請改用 [`f64::DIGITS`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let d = std::f64::DIGITS;
///
/// // intended way
/// let d = f64::DIGITS;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `DIGITS` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_digits"]
pub const DIGITS: u32 = f64::DIGITS;

/// `f64` 的[機器 epsilon][Machine epsilon] 值。
/// 請改用 [`f64::EPSILON`]。
///
/// 這是 `1.0` 與下一個較大的可表示數之間的差值。
///
/// [Machine epsilon]: https://en.wikipedia.org/wiki/Machine_epsilon
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let e = std::f64::EPSILON;
///
/// // intended way
/// let e = f64::EPSILON;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `EPSILON` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_epsilon"]
pub const EPSILON: f64 = f64::EPSILON;

/// 最小的有限 `f64` 值。
/// 請改用 [`f64::MIN`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let min = std::f64::MIN;
///
/// // intended way
/// let min = f64::MIN;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `MIN` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_min"]
pub const MIN: f64 = f64::MIN;

/// 最小的正規範 `f64` 正值。
/// 請改用 [`f64::MIN_POSITIVE`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let min = std::f64::MIN_POSITIVE;
///
/// // intended way
/// let min = f64::MIN_POSITIVE;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `MIN_POSITIVE` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_min_positive"]
pub const MIN_POSITIVE: f64 = f64::MIN_POSITIVE;

/// 最大的有限 `f64` 值。
/// 請改用 [`f64::MAX`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let max = std::f64::MAX;
///
/// // intended way
/// let max = f64::MAX;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `MAX` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_max"]
pub const MAX: f64 = f64::MAX;

/// 比最小可能的正規範 2 次方指數大一。
/// 請改用 [`f64::MIN_EXP`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let min = std::f64::MIN_EXP;
///
/// // intended way
/// let min = f64::MIN_EXP;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `MIN_EXP` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_min_exp"]
pub const MIN_EXP: i32 = f64::MIN_EXP;

/// 最大可能的 2 次方指數。
/// 請改用 [`f64::MAX_EXP`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let max = std::f64::MAX_EXP;
///
/// // intended way
/// let max = f64::MAX_EXP;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `MAX_EXP` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_max_exp"]
pub const MAX_EXP: i32 = f64::MAX_EXP;

/// 最小可能的正規範 10 次方指數。
/// 請改用 [`f64::MIN_10_EXP`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let min = std::f64::MIN_10_EXP;
///
/// // intended way
/// let min = f64::MIN_10_EXP;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `MIN_10_EXP` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_min_10_exp"]
pub const MIN_10_EXP: i32 = f64::MIN_10_EXP;

/// 最大可能的 10 次方指數。
/// 請改用 [`f64::MAX_10_EXP`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let max = std::f64::MAX_10_EXP;
///
/// // intended way
/// let max = f64::MAX_10_EXP;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `MAX_10_EXP` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_max_10_exp"]
pub const MAX_10_EXP: i32 = f64::MAX_10_EXP;

/// 非數值（NaN）。
/// 請改用 [`f64::NAN`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let nan = std::f64::NAN;
///
/// // intended way
/// let nan = f64::NAN;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `NAN` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_nan"]
pub const NAN: f64 = f64::NAN;

/// 無限大（∞）。
/// 請改用 [`f64::INFINITY`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let inf = std::f64::INFINITY;
///
/// // intended way
/// let inf = f64::INFINITY;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `INFINITY` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_infinity"]
pub const INFINITY: f64 = f64::INFINITY;

/// 負無限大（−∞）。
/// 請改用 [`f64::NEG_INFINITY`]。
///
/// # 範例
///
/// ```rust
/// // deprecated way
/// # #[allow(deprecated, deprecated_in_future)]
/// let ninf = std::f64::NEG_INFINITY;
///
/// // intended way
/// let ninf = f64::NEG_INFINITY;
/// ```
#[stable(feature = "rust1", since = "1.0.0")]
#[deprecated(since = "TBD", note = "replaced by the `NEG_INFINITY` associated constant on `f64`")]
#[rustc_diagnostic_item = "f64_legacy_const_neg_infinity"]
pub const NEG_INFINITY: f64 = f64::NEG_INFINITY;

/// 基本數學常數。
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "f64_consts_mod"]
pub mod consts {
    // FIXME: replace with mathematical constants from cmath.

    /// 阿基米德常數（π）
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const PI: f64 = 3.14159265358979323846264338327950288_f64;

    /// 全圓常數（τ）
    ///
    /// 等於 2π。
    #[stable(feature = "tau_constant", since = "1.47.0")]
    pub const TAU: f64 = 6.28318530717958647692528676655900577_f64;

    /// 黃金比例（φ）
    #[stable(feature = "euler_gamma_golden_ratio", since = "1.94.0")]
    pub const GOLDEN_RATIO: f64 = 1.618033988749894848204586834365638118_f64;

    /// 歐拉-馬斯刻若尼常數（γ）
    #[stable(feature = "euler_gamma_golden_ratio", since = "1.94.0")]
    pub const EULER_GAMMA: f64 = 0.577215664901532860606512090082402431_f64;

    /// π/2
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_PI_2: f64 = 1.57079632679489661923132169163975144_f64;

    /// π/3
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_PI_3: f64 = 1.04719755119659774615421446109316763_f64;

    /// π/4
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_PI_4: f64 = 0.785398163397448309615660845819875721_f64;

    /// π/6
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_PI_6: f64 = 0.52359877559829887307710723054658381_f64;

    /// π/8
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_PI_8: f64 = 0.39269908169872415480783042290993786_f64;

    /// 1/π
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_1_PI: f64 = 0.318309886183790671537767526745028724_f64;

    /// 1/sqrt(π)
    #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_PI: f64 = 0.564189583547756286948079451560772586_f64;

    /// 1/sqrt(2π)
    #[doc(alias = "FRAC_1_SQRT_TAU")]
    #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_2PI: f64 = 0.398942280401432677939946059934381868_f64;

    /// 2/π
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_2_PI: f64 = 0.636619772367581343075535053490057448_f64;

    /// 2/sqrt(π)
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_2_SQRT_PI: f64 = 1.12837916709551257389615890312154517_f64;

    /// sqrt(2)
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const SQRT_2: f64 = 1.41421356237309504880168872420969808_f64;

    /// 1/sqrt(2)
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const FRAC_1_SQRT_2: f64 = 0.707106781186547524400844362104849039_f64;

    /// sqrt(3)
    #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const SQRT_3: f64 = 1.732050807568877293527446341505872367_f64;

    /// 1/sqrt(3)
    #[unstable(feature = "more_float_constants", issue = "146939")]
    pub const FRAC_1_SQRT_3: f64 = 0.577350269189625764509148780501957456_f64;

    /// 歐拉數（e）
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const E: f64 = 2.71828182845904523536028747135266250_f64;

    /// log<sub>2</sub>(10)
    #[stable(feature = "extra_log_consts", since = "1.43.0")]
    pub const LOG2_10: f64 = 3.32192809488736234787031942948939018_f64;

    /// log<sub>2</sub>(e)
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const LOG2_E: f64 = 1.44269504088896340735992468100189214_f64;

    /// log<sub>10</sub>(2)
    #[stable(feature = "extra_log_consts", since = "1.43.0")]
    pub const LOG10_2: f64 = 0.301029995663981195213738894724493027_f64;

    /// log<sub>10</sub>(e)
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const LOG10_E: f64 = 0.434294481903251827651128918916605082_f64;

    /// ln(2)
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const LN_2: f64 = 0.693147180559945309417232121458176568_f64;

    /// ln(10)
    #[stable(feature = "rust1", since = "1.0.0")]
    pub const LN_10: f64 = 2.30258509299404568401799145468436421_f64;
}

impl f64 {
    /// `f64` 內部表示的基數（radix）。
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const RADIX: u32 = 2;

    /// 以 2 為底的有效數字位數。
    ///
    /// 請注意，位元表示中尾數的大小比此值小一，
    /// 因為前導 1 不是明確儲存的。
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const MANTISSA_DIGITS: u32 = 53;
    /// 以 10 為底的近似有效數字位數。
    ///
    /// 這是最大的 <i>x</i>，使得任何具有 <i>x</i> 位有效數字的十進制數
    /// 都可以轉換為 `f64` 再轉回而不損失精度。
    ///
    /// 等於 floor(log<sub>10</sub>&nbsp;2<sup>[`MANTISSA_DIGITS`]&nbsp;&minus;&nbsp;1</sup>)。
    ///
    /// [`MANTISSA_DIGITS`]: f64::MANTISSA_DIGITS
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const DIGITS: u32 = 15;

    /// `f64` 的[機器 epsilon][Machine epsilon] 值。
    ///
    /// 這是 `1.0` 與下一個較大的可表示數之間的差值。
    ///
    /// 等於 2<sup>1&nbsp;&minus;&nbsp;[`MANTISSA_DIGITS`]</sup>。
    ///
    /// [Machine epsilon]: https://en.wikipedia.org/wiki/Machine_epsilon
    /// [`MANTISSA_DIGITS`]: f64::MANTISSA_DIGITS
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    #[rustc_diagnostic_item = "f64_epsilon"]
    pub const EPSILON: f64 = 2.2204460492503131e-16_f64;

    /// 最小的有限 `f64` 值。
    ///
    /// 等於 &minus;[`MAX`]。
    ///
    /// [`MAX`]: f64::MAX
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const MIN: f64 = -1.7976931348623157e+308_f64;
    /// 最小的正規範 `f64` 正值。
    ///
    /// 等於 2<sup>[`MIN_EXP`]&nbsp;&minus;&nbsp;1</sup>。
    ///
    /// [`MIN_EXP`]: f64::MIN_EXP
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const MIN_POSITIVE: f64 = 2.2250738585072014e-308_f64;
    /// 最大的有限 `f64` 值。
    ///
    /// 等於
    /// (1&nbsp;&minus;&nbsp;2<sup>&minus;[`MANTISSA_DIGITS`]</sup>)&nbsp;2<sup>[`MAX_EXP`]</sup>。
    ///
    /// [`MANTISSA_DIGITS`]: f64::MANTISSA_DIGITS
    /// [`MAX_EXP`]: f64::MAX_EXP
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const MAX: f64 = 1.7976931348623157e+308_f64;

    /// 對於有效數在 1 ≤ x < 2（即 IEEE 定義）範圍內，
    /// 比最小可能的*正規範* 2 次方指數大一。
    ///
    /// 這對應於有效數在 0.5 ≤ x < 1（即 C 定義）範圍內
    /// 的精確最小可能*正規範* 2 次方指數。
    /// 換句話說，此型別可表示的所有正規範數
    /// 都大於或等於 0.5&nbsp;×&nbsp;2<sup><i>MIN_EXP</i></sup>。
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const MIN_EXP: i32 = -1021;
    /// 對於有效數在 1 ≤ x < 2（即 IEEE 定義）範圍內，
    /// 比最大可能的 2 次方指數大一。
    ///
    /// 這對應於有效數在 0.5 ≤ x < 1（即 C 定義）範圍內
    /// 的精確最大可能 2 次方指數。
    /// 換句話說，此型別可表示的所有數
    /// 都嚴格小於 2<sup><i>MAX_EXP</i></sup>。
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const MAX_EXP: i32 = 1024;

    /// 使 10<sup><i>x</i></sup> 為正規範的最小 <i>x</i>。
    ///
    /// 等於 ceil(log<sub>10</sub>&nbsp;[`MIN_POSITIVE`])。
    ///
    /// [`MIN_POSITIVE`]: f64::MIN_POSITIVE
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const MIN_10_EXP: i32 = -307;
    /// 使 10<sup><i>x</i></sup> 為正規範的最大 <i>x</i>。
    ///
    /// 等於 floor(log<sub>10</sub>&nbsp;[`MAX`])。
    ///
    /// [`MAX`]: f64::MAX
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const MAX_10_EXP: i32 = 308;

    /// 非數值（NaN）。
    ///
    /// 請注意，IEEE 754 不只定義單一的 NaN 值；大量的位元模式都被視為 NaN。
    /// 此外，標準區分「訊號」NaN 和「靜默」NaN，
    /// 並允許檢查其「有效載荷」（位元模式中未指定的位元）及其符號。
    /// 詳情請參閱 [NaN 位元模式規範](f32#nan-bit-patterns)。
    ///
    /// 此常數保證是靜默 NaN（在遵循 Rust 假設的目標上，
    /// 靜默/訊號位元設為 1 表示靜默 NaN）。
    /// 除此之外，此處選擇的具體位元模式沒有任何保證：
    /// 有效載荷和符號都是任意的。
    /// 具體的位元模式可能在 Rust 版本和目標平台之間有所不同。
    #[rustc_diagnostic_item = "f64_nan"]
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    #[allow(clippy::eq_op)]
    pub const NAN: f64 = 0.0_f64 / 0.0_f64;
    /// 無限大（∞）。
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const INFINITY: f64 = 1.0_f64 / 0.0_f64;
    /// 負無限大（−∞）。
    #[stable(feature = "assoc_int_consts", since = "1.43.0")]
    pub const NEG_INFINITY: f64 = -1.0_f64 / 0.0_f64;

    /// 符號位元
    pub(crate) const SIGN_MASK: u64 = 0x8000_0000_0000_0000;

    /// 指數遮罩
    pub(crate) const EXP_MASK: u64 = 0x7ff0_0000_0000_0000;

    /// 尾數遮罩
    pub(crate) const MAN_MASK: u64 = 0x000f_ffff_ffff_ffff;

    /// 最小可表示的正值（最小次正規範數）
    const TINY_BITS: u64 = 0x1;

    /// 最小可表示的負值（最小負次正規範數）
    const NEG_TINY_BITS: u64 = Self::TINY_BITS | Self::SIGN_MASK;

    /// 若此值為 NaN 則回傳 `true`。
    ///
    /// ```
    /// let nan = f64::NAN;
    /// let f = 7.0_f64;
    ///
    /// assert!(nan.is_nan());
    /// assert!(!f.is_nan());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_classify", since = "1.83.0")]
    #[inline]
    #[allow(clippy::eq_op)] // > if you intended to check if the operand is NaN, use `.is_nan()` instead :)
    pub const fn is_nan(self) -> bool {
        self != self
    }

    /// 若此值為正無限大或負無限大則回傳 `true`，否則回傳 `false`。
    ///
    /// ```
    /// let f = 7.0f64;
    /// let inf = f64::INFINITY;
    /// let neg_inf = f64::NEG_INFINITY;
    /// let nan = f64::NAN;
    ///
    /// assert!(!f.is_infinite());
    /// assert!(!nan.is_infinite());
    ///
    /// assert!(inf.is_infinite());
    /// assert!(neg_inf.is_infinite());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_classify", since = "1.83.0")]
    #[inline]
    pub const fn is_infinite(self) -> bool {
        // Getting clever with transmutation can result in incorrect answers on some FPUs
        // FIXME: alter the Rust <-> Rust calling convention to prevent this problem.
        // See https://github.com/rust-lang/rust/issues/72327
        (self == f64::INFINITY) | (self == f64::NEG_INFINITY)
    }

    /// 若此數既非無限大也不是 NaN 則回傳 `true`。
    ///
    /// ```
    /// let f = 7.0f64;
    /// let inf: f64 = f64::INFINITY;
    /// let neg_inf: f64 = f64::NEG_INFINITY;
    /// let nan: f64 = f64::NAN;
    ///
    /// assert!(f.is_finite());
    ///
    /// assert!(!nan.is_finite());
    /// assert!(!inf.is_finite());
    /// assert!(!neg_inf.is_finite());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_classify", since = "1.83.0")]
    #[inline]
    pub const fn is_finite(self) -> bool {
        // There's no need to handle NaN separately: if self is NaN,
        // the comparison is not true, exactly as desired.
        self.abs() < Self::INFINITY
    }

    /// 若此數為[次正規範數][subnormal]則回傳 `true`。
    ///
    /// ```
    /// let min = f64::MIN_POSITIVE; // 2.2250738585072014e-308_f64
    /// let max = f64::MAX;
    /// let lower_than_min = 1.0e-308_f64;
    /// let zero = 0.0_f64;
    ///
    /// assert!(!min.is_subnormal());
    /// assert!(!max.is_subnormal());
    ///
    /// assert!(!zero.is_subnormal());
    /// assert!(!f64::NAN.is_subnormal());
    /// assert!(!f64::INFINITY.is_subnormal());
    /// // Values between `0` and `min` are Subnormal.
    /// assert!(lower_than_min.is_subnormal());
    /// ```
    /// [subnormal]: https://en.wikipedia.org/wiki/Denormal_number
    #[must_use]
    #[stable(feature = "is_subnormal", since = "1.53.0")]
    #[rustc_const_stable(feature = "const_float_classify", since = "1.83.0")]
    #[inline]
    pub const fn is_subnormal(self) -> bool {
        matches!(self.classify(), FpCategory::Subnormal)
    }

    /// 若此數既不是零、無限大、[次正規範數][subnormal] 也不是 NaN 則回傳 `true`。
    ///
    /// ```
    /// let min = f64::MIN_POSITIVE; // 2.2250738585072014e-308f64
    /// let max = f64::MAX;
    /// let lower_than_min = 1.0e-308_f64;
    /// let zero = 0.0f64;
    ///
    /// assert!(min.is_normal());
    /// assert!(max.is_normal());
    ///
    /// assert!(!zero.is_normal());
    /// assert!(!f64::NAN.is_normal());
    /// assert!(!f64::INFINITY.is_normal());
    /// // Values between `0` and `min` are Subnormal.
    /// assert!(!lower_than_min.is_normal());
    /// ```
    /// [subnormal]: https://en.wikipedia.org/wiki/Denormal_number
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_classify", since = "1.83.0")]
    #[inline]
    pub const fn is_normal(self) -> bool {
        matches!(self.classify(), FpCategory::Normal)
    }

    /// 回傳此數的浮點分類。若只需要測試一個屬性，
    /// 通常使用特定的判斷函式會更快。
    ///
    /// ```
    /// use std::num::FpCategory;
    ///
    /// let num = 12.4_f64;
    /// let inf = f64::INFINITY;
    ///
    /// assert_eq!(num.classify(), FpCategory::Normal);
    /// assert_eq!(inf.classify(), FpCategory::Infinite);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_classify", since = "1.83.0")]
    pub const fn classify(self) -> FpCategory {
        // We used to have complicated logic here that avoids the simple bit-based tests to work
        // around buggy codegen for x87 targets (see
        // https://github.com/rust-lang/rust/issues/114479). However, some LLVM versions later, none
        // of our tests is able to find any difference between the complicated and the naive
        // version, so now we are back to the naive version.
        let b = self.to_bits();
        match (b & Self::MAN_MASK, b & Self::EXP_MASK) {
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
    /// 請注意，IEEE 754 對 NaN 的符號位元不賦予任何意義，
    /// 而且由於 Rust 不保證 NaN 的位元模式在算術運算後得以保留，
    /// 對 NaN 呼叫 `is_sign_positive` 可能產生意外或不可移植的結果。
    /// 詳情請參閱 [NaN 位元模式規範](f32#nan-bit-patterns)。
    /// 若需要完全可移植的行為（對所有 NaN 回傳 `false`），
    /// 請使用 `self.signum() == 1.0`。
    ///
    /// ```
    /// let f = 7.0_f64;
    /// let g = -7.0_f64;
    ///
    /// assert!(f.is_sign_positive());
    /// assert!(!g.is_sign_positive());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_classify", since = "1.83.0")]
    #[inline]
    pub const fn is_sign_positive(self) -> bool {
        !self.is_sign_negative()
    }

    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[deprecated(since = "1.0.0", note = "renamed to is_sign_positive")]
    #[inline]
    #[doc(hidden)]
    pub fn is_positive(self) -> bool {
        self.is_sign_positive()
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
    /// let f = 7.0_f64;
    /// let g = -7.0_f64;
    ///
    /// assert!(!f.is_sign_negative());
    /// assert!(g.is_sign_negative());
    /// ```
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_classify", since = "1.83.0")]
    #[inline]
    pub const fn is_sign_negative(self) -> bool {
        // IEEE754 says: isSignMinus(x) is true if and only if x has negative sign. isSignMinus
        // applies to zeros and NaNs as well.
        self.to_bits() & Self::SIGN_MASK != 0
    }

    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[deprecated(since = "1.0.0", note = "renamed to is_sign_negative")]
    #[inline]
    #[doc(hidden)]
    pub fn is_negative(self) -> bool {
        self.is_sign_negative()
    }

    /// 回傳大於 `self` 的最小數。
    ///
    /// 設 `TINY` 為最小的可表示正 `f64`。那麼：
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
    /// // f64::EPSILON is the difference between 1.0 and the next number up.
    /// assert_eq!(1.0f64.next_up(), 1.0 + f64::EPSILON);
    /// // But not for most numbers.
    /// assert!(0.1f64.next_up() < 0.1 + f64::EPSILON);
    /// assert_eq!(9007199254740992f64.next_up(), 9007199254740994.0);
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
    #[stable(feature = "float_next_up_down", since = "1.86.0")]
    #[rustc_const_stable(feature = "float_next_up_down", since = "1.86.0")]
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
    /// 設 `TINY` 為最小的可表示正 `f64`。那麼：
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
    /// let x = 1.0f64;
    /// // Clamp value into range [0, 1).
    /// let clamped = x.clamp(0.0, 1.0f64.next_down());
    /// assert!(clamped < 1.0);
    /// assert_eq!(clamped.next_up(), 1.0);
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
    #[stable(feature = "float_next_up_down", since = "1.86.0")]
    #[rustc_const_stable(feature = "float_next_up_down", since = "1.86.0")]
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
    /// let x = 2.0_f64;
    /// let abs_difference = (x.recip() - (1.0 / x)).abs();
    ///
    /// assert!(abs_difference < 1e-10);
    /// ```
    #[must_use = "this returns the result of the operation, without modifying the original"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn recip(self) -> f64 {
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
    /// let angle = std::f64::consts::PI;
    ///
    /// let abs_difference = (angle.to_degrees() - 180.0).abs();
    ///
    /// assert!(abs_difference < 1e-10);
    /// ```
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn to_degrees(self) -> f64 {
        // The division here is correctly rounded with respect to the true value of 180/π.
        // Although π is irrational and already rounded, the double rounding happens
        // to produce correct result for f64.
        const PIS_IN_180: f64 = 180.0 / consts::PI;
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
    /// let angle = 180.0_f64;
    ///
    /// let abs_difference = (angle.to_radians() - std::f64::consts::PI).abs();
    ///
    /// assert!(abs_difference < 1e-10);
    /// ```
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn to_radians(self) -> f64 {
        // The division here is correctly rounded with respect to the true value of π/180.
        // Although π is irrational and already rounded, the double rounding happens
        // to produce correct result for f64.
        const RADS_PER_DEG: f64 = consts::PI / 180.0;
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
    /// let x = 1.0_f64;
    /// let y = 2.0_f64;
    ///
    /// assert_eq!(x.max(y), y);
    /// assert_eq!(x.max(f64::NAN), x);
    /// ```
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn max(self, other: f64) -> f64 {
        intrinsics::maxnumf64(self, other)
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
    /// let x = 1.0_f64;
    /// let y = 2.0_f64;
    ///
    /// assert_eq!(x.min(y), x);
    /// assert_eq!(x.min(f64::NAN), x);
    /// ```
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn min(self, other: f64) -> f64 {
        intrinsics::minnumf64(self, other)
    }

    /// 回傳兩數中的最大值，傳播 NaN。
    ///
    /// 若至少有一個參數為 NaN，則回傳 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns)選取。
    /// 此外，`-0.0` 被認為小於 `+0.0`，使此函式對非 NaN 輸入完全確定性。
    ///
    /// 這與 [`f64::max`] 相反，後者只在*兩個*參數都是 NaN 時才回傳 NaN，
    /// 且不能可靠地排序 `-0.0` 和 `+0.0`。
    ///
    /// 此函式遵循 IEEE 754-2019 的 `maximum` 語義。
    ///
    /// ```
    /// #![feature(float_minimum_maximum)]
    /// let x = 1.0_f64;
    /// let y = 2.0_f64;
    ///
    /// assert_eq!(x.maximum(y), y);
    /// assert!(x.maximum(f64::NAN).is_nan());
    /// ```
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    #[unstable(feature = "float_minimum_maximum", issue = "91079")]
    #[inline]
    pub const fn maximum(self, other: f64) -> f64 {
        intrinsics::maximumf64(self, other)
    }

    /// 回傳兩數中的最小值，傳播 NaN。
    ///
    /// 若至少有一個參數為 NaN，則回傳 NaN，位元模式依照
    /// [算術運算的一般規則](f32#nan-bit-patterns)選取。
    /// 此外，`-0.0` 被認為小於 `+0.0`，使此函式對非 NaN 輸入完全確定性。
    ///
    /// 這與 [`f64::min`] 相反，後者只在*兩個*參數都是 NaN 時才回傳 NaN，
    /// 且不能可靠地排序 `-0.0` 和 `+0.0`。
    ///
    /// 此函式遵循 IEEE 754-2019 的 `minimum` 語義。
    ///
    /// ```
    /// #![feature(float_minimum_maximum)]
    /// let x = 1.0_f64;
    /// let y = 2.0_f64;
    ///
    /// assert_eq!(x.minimum(y), x);
    /// assert!(x.minimum(f64::NAN).is_nan());
    /// ```
    #[must_use = "this returns the result of the comparison, without modifying either input"]
    #[unstable(feature = "float_minimum_maximum", issue = "91079")]
    #[inline]
    pub const fn minimum(self, other: f64) -> f64 {
        intrinsics::minimumf64(self, other)
    }

    /// 計算 `self` 與 `rhs` 之間的中點（平均值）。
    ///
    /// 當*任一*參數為 NaN，或提供 +inf 和 -inf 的組合作為參數時，
    /// 此函式回傳 NaN。
    ///
    /// # 範例
    ///
    /// ```
    /// assert_eq!(1f64.midpoint(4.0), 2.5);
    /// assert_eq!((-5.5f64).midpoint(8.0), 1.25);
    /// ```
    #[inline]
    #[doc(alias = "average")]
    #[stable(feature = "num_midpoint", since = "1.85.0")]
    #[rustc_const_stable(feature = "num_midpoint", since = "1.85.0")]
    pub const fn midpoint(self, other: f64) -> f64 {
        const HI: f64 = f64::MAX / 2.;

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
    /// let value = 4.6_f64;
    /// let rounded = unsafe { value.to_int_unchecked::<u16>() };
    /// assert_eq!(rounded, 4);
    ///
    /// let value = -128.9_f64;
    /// let rounded = unsafe { value.to_int_unchecked::<i8>() };
    /// assert_eq!(rounded, i8::MIN);
    /// ```
    ///
    /// # 安全性
    ///
    /// 此值必須：
    ///
    /// * 不為 `NaN`
    /// * 不為無限大
    /// * 在截去小數部分後，可在回傳型別 `Int` 中表示
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[stable(feature = "float_approx_unchecked_to", since = "1.44.0")]
    #[inline]
    pub unsafe fn to_int_unchecked<Int>(self) -> Int
    where
        Self: FloatToInt<Int>,
    {
        // SAFETY: the caller must uphold the safety contract for
        // `FloatToInt::to_int_unchecked`.
        unsafe { FloatToInt::<Int>::to_int_unchecked(self) }
    }

    /// 原始轉型（transmute）到 `u64`。
    ///
    /// 目前在所有平台上與 `transmute::<f64, u64>(self)` 相同。
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// 請注意，此函式與 `as` 轉型不同，後者嘗試保留*數值*，
    /// 而非位元值。
    ///
    /// # 範例
    ///
    /// ```
    /// assert!((1f64).to_bits() != 1f64 as u64); // to_bits() is not casting!
    /// assert_eq!((12.5f64).to_bits(), 0x4029000000000000);
    /// ```
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[stable(feature = "float_bits_conv", since = "1.20.0")]
    #[rustc_const_stable(feature = "const_float_bits_conv", since = "1.83.0")]
    #[allow(unnecessary_transmutes)]
    #[inline]
    pub const fn to_bits(self) -> u64 {
        // SAFETY: `u64` is a plain old datatype so we can always transmute to it.
        unsafe { mem::transmute(self) }
    }

    /// 從 `u64` 進行原始轉型（transmute）。
    ///
    /// 目前在所有平台上與 `transmute::<u64, f64>(v)` 相同。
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
    /// # 範例
    ///
    /// ```
    /// let v = f64::from_bits(0x4029000000000000);
    /// assert_eq!(v, 12.5);
    /// ```
    #[stable(feature = "float_bits_conv", since = "1.20.0")]
    #[rustc_const_stable(feature = "const_float_bits_conv", since = "1.83.0")]
    #[must_use]
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub const fn from_bits(v: u64) -> Self {
        // It turns out the safety issues with sNaN were overblown! Hooray!
        // SAFETY: `u64` is a plain old datatype so we can always transmute from it.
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
    /// let bytes = 12.5f64.to_be_bytes();
    /// assert_eq!(bytes, [0x40, 0x29, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    /// ```
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[stable(feature = "float_to_from_bytes", since = "1.40.0")]
    #[rustc_const_stable(feature = "const_float_bits_conv", since = "1.83.0")]
    #[inline]
    pub const fn to_be_bytes(self) -> [u8; 8] {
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
    /// let bytes = 12.5f64.to_le_bytes();
    /// assert_eq!(bytes, [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0x40]);
    /// ```
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[stable(feature = "float_to_from_bytes", since = "1.40.0")]
    #[rustc_const_stable(feature = "const_float_bits_conv", since = "1.83.0")]
    #[inline]
    pub const fn to_le_bytes(self) -> [u8; 8] {
        self.to_bits().to_le_bytes()
    }

    /// 以原生位元組序的位元組陣列形式，回傳此浮點數的記憶體表示。
    ///
    /// 由於使用目標平台的原生位元組序，可移植的程式碼應改用
    /// [`to_be_bytes`] 或 [`to_le_bytes`]（視情況選擇）。
    ///
    /// [`to_be_bytes`]: f64::to_be_bytes
    /// [`to_le_bytes`]: f64::to_le_bytes
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// let bytes = 12.5f64.to_ne_bytes();
    /// assert_eq!(
    ///     bytes,
    ///     if cfg!(target_endian = "big") {
    ///         [0x40, 0x29, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    ///     } else {
    ///         [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0x40]
    ///     }
    /// );
    /// ```
    #[must_use = "this returns the result of the operation, \
                  without modifying the original"]
    #[stable(feature = "float_to_from_bytes", since = "1.40.0")]
    #[rustc_const_stable(feature = "const_float_bits_conv", since = "1.83.0")]
    #[inline]
    pub const fn to_ne_bytes(self) -> [u8; 8] {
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
    /// let value = f64::from_be_bytes([0x40, 0x29, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    /// assert_eq!(value, 12.5);
    /// ```
    #[stable(feature = "float_to_from_bytes", since = "1.40.0")]
    #[rustc_const_stable(feature = "const_float_bits_conv", since = "1.83.0")]
    #[must_use]
    #[inline]
    pub const fn from_be_bytes(bytes: [u8; 8]) -> Self {
        Self::from_bits(u64::from_be_bytes(bytes))
    }

    /// 從小端序的位元組陣列表示建立浮點值。
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// let value = f64::from_le_bytes([0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0x40]);
    /// assert_eq!(value, 12.5);
    /// ```
    #[stable(feature = "float_to_from_bytes", since = "1.40.0")]
    #[rustc_const_stable(feature = "const_float_bits_conv", since = "1.83.0")]
    #[must_use]
    #[inline]
    pub const fn from_le_bytes(bytes: [u8; 8]) -> Self {
        Self::from_bits(u64::from_le_bytes(bytes))
    }

    /// 從原生位元組序的位元組陣列表示建立浮點值。
    ///
    /// 由於使用目標平台的原生位元組序，可移植的程式碼可能應改用
    /// [`from_be_bytes`] 或 [`from_le_bytes`]（視情況選擇）。
    ///
    /// [`from_be_bytes`]: f64::from_be_bytes
    /// [`from_le_bytes`]: f64::from_le_bytes
    ///
    /// 關於此運算可移植性的討論，請參閱 [`from_bits`](Self::from_bits)
    /// （幾乎沒有問題）。
    ///
    /// # 範例
    ///
    /// ```
    /// let value = f64::from_ne_bytes(if cfg!(target_endian = "big") {
    ///     [0x40, 0x29, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    /// } else {
    ///     [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0x40]
    /// });
    /// assert_eq!(value, 12.5);
    /// ```
    #[stable(feature = "float_to_from_bytes", since = "1.40.0")]
    #[rustc_const_stable(feature = "const_float_bits_conv", since = "1.83.0")]
    #[must_use]
    #[inline]
    pub const fn from_ne_bytes(bytes: [u8; 8]) -> Self {
        Self::from_bits(u64::from_ne_bytes(bytes))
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
    /// 此函式建立的排序不一定與 `f64` 的 [`PartialOrd`] 和 [`PartialEq`]
    /// 實作一致。例如，它們認為負零和正零相等，而 `total_cmp` 則不然。
    ///
    /// 訊號 NaN 位元的解釋遵循 IEEE 754 標準中的定義，
    /// 可能與某些較舊的不符合規範的硬體實作（例如 MIPS）的解釋不符。
    ///
    /// # 範例
    ///
    /// ```
    /// struct GoodBoy {
    ///     name: String,
    ///     weight: f64,
    /// }
    ///
    /// let mut bois = vec![
    ///     GoodBoy { name: "Pucci".to_owned(), weight: 0.1 },
    ///     GoodBoy { name: "Woofer".to_owned(), weight: 99.0 },
    ///     GoodBoy { name: "Yapper".to_owned(), weight: 10.0 },
    ///     GoodBoy { name: "Chonk".to_owned(), weight: f64::INFINITY },
    ///     GoodBoy { name: "Abs. Unit".to_owned(), weight: f64::NAN },
    ///     GoodBoy { name: "Floaty".to_owned(), weight: -5.0 },
    /// ];
    ///
    /// bois.sort_by(|a, b| a.weight.total_cmp(&b.weight));
    ///
    /// // `f64::NAN` could be positive or negative, which will affect the sort order.
    /// if f64::NAN.is_sign_negative() {
    ///     assert!(bois.into_iter().map(|b| b.weight)
    ///         .zip([f64::NAN, -5.0, 0.1, 10.0, 99.0, f64::INFINITY].iter())
    ///         .all(|(a, b)| a.to_bits() == b.to_bits()))
    /// } else {
    ///     assert!(bois.into_iter().map(|b| b.weight)
    ///         .zip([-5.0, 0.1, 10.0, 99.0, f64::INFINITY, f64::NAN].iter())
    ///         .all(|(a, b)| a.to_bits() == b.to_bits()))
    /// }
    /// ```
    #[stable(feature = "total_cmp", since = "1.62.0")]
    #[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
    #[must_use]
    #[inline]
    pub const fn total_cmp(&self, other: &Self) -> crate::cmp::Ordering {
        let mut left = self.to_bits() as i64;
        let mut right = other.to_bits() as i64;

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
        left ^= (((left >> 63) as u64) >> 1) as i64;
        right ^= (((right >> 63) as u64) >> 1) as i64;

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
    /// assert!((-3.0f64).clamp(-2.0, 1.0) == -2.0);
    /// assert!((0.0f64).clamp(-2.0, 1.0) == 0.0);
    /// assert!((2.0f64).clamp(-2.0, 1.0) == 1.0);
    /// assert!((f64::NAN).clamp(-2.0, 1.0).is_nan());
    ///
    /// // These always returns zero, but the sign (which is ignored by `==`) is non-deterministic.
    /// assert!((0.0f64).clamp(-0.0, -0.0) == 0.0);
    /// assert!((1.0f64).clamp(-0.0, 0.0) == 0.0);
    /// // This is definitely a negative zero.
    /// assert!((-1.0f64).clamp(-0.0, 1.0).is_sign_negative());
    /// ```
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "clamp", since = "1.50.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn clamp(mut self, min: f64, max: f64) -> f64 {
        const_assert!(
            min <= max,
            "min > max, or either was NaN",
            "min > max, or either was NaN. min = {min:?}, max = {max:?}",
            min: f64,
            max: f64,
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
    /// #![feature(clamp_magnitude)]
    /// assert_eq!(5.0f64.clamp_magnitude(3.0), 3.0);
    /// assert_eq!((-5.0f64).clamp_magnitude(3.0), -3.0);
    /// assert_eq!(2.0f64.clamp_magnitude(3.0), 2.0);
    /// assert_eq!((-2.0f64).clamp_magnitude(3.0), -2.0);
    /// ```
    #[must_use = "this returns the clamped value and does not modify the original"]
    #[unstable(feature = "clamp_magnitude", issue = "148519")]
    #[inline]
    pub fn clamp_magnitude(self, limit: f64) -> f64 {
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
    /// let x = 3.5_f64;
    /// let y = -3.5_f64;
    ///
    /// assert_eq!(x.abs(), x);
    /// assert_eq!(y.abs(), -y);
    ///
    /// assert!(f64::NAN.abs().is_nan());
    /// ```
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn abs(self) -> f64 {
        intrinsics::fabsf64(self)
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
    /// let f = 3.5_f64;
    ///
    /// assert_eq!(f.signum(), 1.0);
    /// assert_eq!(f64::NEG_INFINITY.signum(), -1.0);
    ///
    /// assert!(f64::NAN.signum().is_nan());
    /// ```
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn signum(self) -> f64 {
        if self.is_nan() { Self::NAN } else { 1.0_f64.copysign(self) }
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
    /// let f = 3.5_f64;
    ///
    /// assert_eq!(f.copysign(0.42), 3.5_f64);
    /// assert_eq!(f.copysign(-0.42), -3.5_f64);
    /// assert_eq!((-f).copysign(0.42), 3.5_f64);
    /// assert_eq!((-f).copysign(-0.42), -3.5_f64);
    ///
    /// assert!(f64::NAN.copysign(1.0).is_nan());
    /// ```
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "copysign", since = "1.35.0")]
    #[rustc_const_stable(feature = "const_float_methods", since = "1.85.0")]
    #[inline]
    pub const fn copysign(self, sign: f64) -> f64 {
        intrinsics::copysignf64(self, sign)
    }

    /// 允許基於代數規則進行優化的浮點加法。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_add(self, rhs: f64) -> f64 {
        intrinsics::fadd_algebraic(self, rhs)
    }

    /// 允許基於代數規則進行優化的浮點減法。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_sub(self, rhs: f64) -> f64 {
        intrinsics::fsub_algebraic(self, rhs)
    }

    /// 允許基於代數規則進行優化的浮點乘法。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_mul(self, rhs: f64) -> f64 {
        intrinsics::fmul_algebraic(self, rhs)
    }

    /// 允許基於代數規則進行優化的浮點除法。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_div(self, rhs: f64) -> f64 {
        intrinsics::fdiv_algebraic(self, rhs)
    }

    /// 允許基於代數規則進行優化的浮點取餘數。
    ///
    /// 詳情請參閱[代數運算子][algebraic operators](primitive@f32#algebraic-operators)。
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_algebraic", issue = "136469")]
    #[rustc_const_unstable(feature = "float_algebraic", issue = "136469")]
    #[inline]
    pub const fn algebraic_rem(self, rhs: f64) -> f64 {
        intrinsics::frem_algebraic(self, rhs)
    }
}

#[unstable(feature = "core_float_math", issue = "137578")]
/// `core` 中浮點函式的實驗性實作。
///
/// _此模組中的獨立函式僅用於測試。
/// 它們將作為固有方法穩定化。_
pub mod math {
    use crate::intrinsics;
    use crate::num::libm;

    /// `core` 中 `floor` 的實驗性版本。詳情請參閱 [`f64::floor`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let f = 3.7_f64;
    /// let g = 3.0_f64;
    /// let h = -3.7_f64;
    ///
    /// assert_eq!(f64::math::floor(f), 3.0);
    /// assert_eq!(f64::math::floor(g), 3.0);
    /// assert_eq!(f64::math::floor(h), -4.0);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::floor`]: ../../../std/primitive.f64.html#method.floor
    #[inline]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn floor(x: f64) -> f64 {
        intrinsics::floorf64(x)
    }

    /// `core` 中 `ceil` 的實驗性版本。詳情請參閱 [`f64::ceil`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let f = 3.01_f64;
    /// let g = 4.0_f64;
    ///
    /// assert_eq!(f64::math::ceil(f), 4.0);
    /// assert_eq!(f64::math::ceil(g), 4.0);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::ceil`]: ../../../std/primitive.f64.html#method.ceil
    #[inline]
    #[doc(alias = "ceiling")]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn ceil(x: f64) -> f64 {
        intrinsics::ceilf64(x)
    }

    /// `core` 中 `round` 的實驗性版本。詳情請參閱 [`f64::round`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let f = 3.3_f64;
    /// let g = -3.3_f64;
    /// let h = -3.7_f64;
    /// let i = 3.5_f64;
    /// let j = 4.5_f64;
    ///
    /// assert_eq!(f64::math::round(f), 3.0);
    /// assert_eq!(f64::math::round(g), -3.0);
    /// assert_eq!(f64::math::round(h), -4.0);
    /// assert_eq!(f64::math::round(i), 4.0);
    /// assert_eq!(f64::math::round(j), 5.0);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::round`]: ../../../std/primitive.f64.html#method.round
    #[inline]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn round(x: f64) -> f64 {
        intrinsics::roundf64(x)
    }

    /// `core` 中 `round_ties_even` 的實驗性版本。詳情請參閱 [`f64::round_ties_even`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let f = 3.3_f64;
    /// let g = -3.3_f64;
    /// let h = 3.5_f64;
    /// let i = 4.5_f64;
    ///
    /// assert_eq!(f64::math::round_ties_even(f), 3.0);
    /// assert_eq!(f64::math::round_ties_even(g), -3.0);
    /// assert_eq!(f64::math::round_ties_even(h), 4.0);
    /// assert_eq!(f64::math::round_ties_even(i), 4.0);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::round_ties_even`]: ../../../std/primitive.f64.html#method.round_ties_even
    #[inline]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn round_ties_even(x: f64) -> f64 {
        intrinsics::round_ties_even_f64(x)
    }

    /// `core` 中 `trunc` 的實驗性版本。詳情請參閱 [`f64::trunc`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let f = 3.7_f64;
    /// let g = 3.0_f64;
    /// let h = -3.7_f64;
    ///
    /// assert_eq!(f64::math::trunc(f), 3.0);
    /// assert_eq!(f64::math::trunc(g), 3.0);
    /// assert_eq!(f64::math::trunc(h), -3.0);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::trunc`]: ../../../std/primitive.f64.html#method.trunc
    #[inline]
    #[doc(alias = "truncate")]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn trunc(x: f64) -> f64 {
        intrinsics::truncf64(x)
    }

    /// `core` 中 `fract` 的實驗性版本。詳情請參閱 [`f64::fract`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let x = 3.6_f64;
    /// let y = -3.6_f64;
    /// let abs_difference_x = (f64::math::fract(x) - 0.6).abs();
    /// let abs_difference_y = (f64::math::fract(y) - (-0.6)).abs();
    ///
    /// assert!(abs_difference_x < 1e-10);
    /// assert!(abs_difference_y < 1e-10);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::fract`]: ../../../std/primitive.f64.html#method.fract
    #[inline]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn fract(x: f64) -> f64 {
        x - trunc(x)
    }

    /// `core` 中 `mul_add` 的實驗性版本。詳情請參閱 [`f64::mul_add`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// # // FIXME(#140515): mingw has an incorrect fma
    /// # // https://sourceforge.net/p/mingw-w64/bugs/848/
    /// # #[cfg(all(target_os = "windows", target_env = "gnu", not(target_abi = "llvm")))] {
    /// use core::f64;
    ///
    /// let m = 10.0_f64;
    /// let x = 4.0_f64;
    /// let b = 60.0_f64;
    ///
    /// assert_eq!(f64::math::mul_add(m, x, b), 100.0);
    /// assert_eq!(m * x + b, 100.0);
    ///
    /// let one_plus_eps = 1.0_f64 + f64::EPSILON;
    /// let one_minus_eps = 1.0_f64 - f64::EPSILON;
    /// let minus_one = -1.0_f64;
    ///
    /// // The exact result (1 + eps) * (1 - eps) = 1 - eps * eps.
    /// assert_eq!(
    ///     f64::math::mul_add(one_plus_eps, one_minus_eps, minus_one),
    ///     -f64::EPSILON * f64::EPSILON
    /// );
    /// // Different rounding with the non-fused multiply and add.
    /// assert_eq!(one_plus_eps * one_minus_eps + minus_one, 0.0);
    /// # }
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::mul_add`]: ../../../std/primitive.f64.html#method.mul_add
    #[inline]
    #[doc(alias = "fma", alias = "fusedMultiplyAdd")]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub const fn mul_add(x: f64, a: f64, b: f64) -> f64 {
        intrinsics::fmaf64(x, a, b)
    }

    /// `core` 中 `div_euclid` 的實驗性版本。詳情請參閱 [`f64::div_euclid`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let a: f64 = 7.0;
    /// let b = 4.0;
    /// assert_eq!(f64::math::div_euclid(a, b), 1.0); // 7.0 > 4.0 * 1.0
    /// assert_eq!(f64::math::div_euclid(-a, b), -2.0); // -7.0 >= 4.0 * -2.0
    /// assert_eq!(f64::math::div_euclid(a, -b), -1.0); // 7.0 >= -4.0 * -1.0
    /// assert_eq!(f64::math::div_euclid(-a, -b), 2.0); // -7.0 >= -4.0 * 2.0
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::div_euclid`]: ../../../std/primitive.f64.html#method.div_euclid
    #[inline]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn div_euclid(x: f64, rhs: f64) -> f64 {
        let q = trunc(x / rhs);
        if x % rhs < 0.0 {
            return if rhs > 0.0 { q - 1.0 } else { q + 1.0 };
        }
        q
    }

    /// `core` 中 `rem_euclid` 的實驗性版本。詳情請參閱 [`f64::rem_euclid`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let a: f64 = 7.0;
    /// let b = 4.0;
    /// assert_eq!(f64::math::rem_euclid(a, b), 3.0);
    /// assert_eq!(f64::math::rem_euclid(-a, b), 1.0);
    /// assert_eq!(f64::math::rem_euclid(a, -b), 3.0);
    /// assert_eq!(f64::math::rem_euclid(-a, -b), 1.0);
    /// // limitation due to round-off error
    /// assert!(f64::math::rem_euclid(-f64::EPSILON, 3.0) != 0.0);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::rem_euclid`]: ../../../std/primitive.f64.html#method.rem_euclid
    #[inline]
    #[doc(alias = "modulo", alias = "mod")]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn rem_euclid(x: f64, rhs: f64) -> f64 {
        let r = x % rhs;
        if r < 0.0 { r + rhs.abs() } else { r }
    }

    /// `core` 中 `powi` 的實驗性版本。詳情請參閱 [`f64::powi`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let x = 2.0_f64;
    /// let abs_difference = (f64::math::powi(x, 2) - (x * x)).abs();
    /// assert!(abs_difference <= 1e-6);
    ///
    /// assert_eq!(f64::math::powi(f64::NAN, 0), 1.0);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::powi`]: ../../../std/primitive.f64.html#method.powi
    #[inline]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn powi(x: f64, n: i32) -> f64 {
        intrinsics::powif64(x, n)
    }

    /// `core` 中 `sqrt` 的實驗性版本。詳情請參閱 [`f64::sqrt`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let positive = 4.0_f64;
    /// let negative = -4.0_f64;
    /// let negative_zero = -0.0_f64;
    ///
    /// assert_eq!(f64::math::sqrt(positive), 2.0);
    /// assert!(f64::math::sqrt(negative).is_nan());
    /// assert_eq!(f64::math::sqrt(negative_zero), negative_zero);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::sqrt`]: ../../../std/primitive.f64.html#method.sqrt
    #[inline]
    #[doc(alias = "squareRoot")]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn sqrt(x: f64) -> f64 {
        intrinsics::sqrtf64(x)
    }

    /// `core` 中 `abs_sub` 的實驗性版本。詳情請參閱 [`f64::abs_sub`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let x = 3.0_f64;
    /// let y = -3.0_f64;
    ///
    /// let abs_difference_x = (f64::math::abs_sub(x, 1.0) - 2.0).abs();
    /// let abs_difference_y = (f64::math::abs_sub(y, 1.0) - 0.0).abs();
    ///
    /// assert!(abs_difference_x < 1e-10);
    /// assert!(abs_difference_y < 1e-10);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::abs_sub`]: ../../../std/primitive.f64.html#method.abs_sub
    #[inline]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[deprecated(
        since = "1.10.0",
        note = "you probably meant `(self - other).abs()`: \
                this operation is `(self - other).max(0.0)` \
                except that `abs_sub` also propagates NaNs (also \
                known as `fdim` in C). If you truly need the positive \
                difference, consider using that expression or the C function \
                `fdim`, depending on how you wish to handle NaN (please consider \
                filing an issue describing your use-case too)."
    )]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn abs_sub(x: f64, other: f64) -> f64 {
        libm::fdim(x, other)
    }

    /// `core` 中 `cbrt` 的實驗性版本。詳情請參閱 [`f64::cbrt`]。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(core_float_math)]
    ///
    /// use core::f64;
    ///
    /// let x = 8.0_f64;
    ///
    /// // x^(1/3) - 2 == 0
    /// let abs_difference = (f64::math::cbrt(x) - 2.0).abs();
    ///
    /// assert!(abs_difference < 1e-10);
    /// ```
    ///
    /// _此獨立函式僅用於測試。
    /// 它將作為固有方法穩定化。_
    ///
    /// [`f64::cbrt`]: ../../../std/primitive.f64.html#method.cbrt
    #[inline]
    #[unstable(feature = "core_float_math", issue = "137578")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    pub fn cbrt(x: f64) -> f64 {
        libm::cbrt(x)
    }
}
