//! `f32` 單精度浮點型別的常數。
//!
//! *[另見 `f32` 原始型別](primitive@f32)。*
//!
//! 具有數學意義的數值定義在 `consts` 子模組中。
//!
//! 對於直接在此模組中定義的常數
//! （與在 `consts` 子模組中定義的常數有所區別），
//! 新程式碼應改用直接定義在 `f32` 型別上的
//! 關聯常數。

#![stable(feature = "rust1", since = "1.0.0")]
#![allow(missing_docs)]

#[stable(feature = "rust1", since = "1.0.0")]
#[allow(deprecated, deprecated_in_future)]
pub use core::f32::{
    DIGITS, EPSILON, INFINITY, MANTISSA_DIGITS, MAX, MAX_10_EXP, MAX_EXP, MIN, MIN_10_EXP, MIN_EXP,
    MIN_POSITIVE, NAN, NEG_INFINITY, RADIX, consts,
};

#[cfg(not(test))]
use crate::intrinsics;
#[cfg(not(test))]
use crate::sys::cmath;

#[cfg(not(test))]
impl f32 {
    /// 回傳小於或等於 `self` 的最大整數。
    ///
    /// 此函式永遠回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = 3.7_f32;
    /// let g = 3.0_f32;
    /// let h = -3.7_f32;
    ///
    /// assert_eq!(f.floor(), 3.0);
    /// assert_eq!(g.floor(), 3.0);
    /// assert_eq!(h.floor(), -4.0);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_round_methods", since = "1.90.0")]
    #[inline]
    pub const fn floor(self) -> f32 {
        core::f32::math::floor(self)
    }

    /// 回傳大於或等於 `self` 的最小整數。
    ///
    /// 此函式永遠回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = 3.01_f32;
    /// let g = 4.0_f32;
    ///
    /// assert_eq!(f.ceil(), 4.0);
    /// assert_eq!(g.ceil(), 4.0);
    /// ```
    #[doc(alias = "ceiling")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_round_methods", since = "1.90.0")]
    #[inline]
    pub const fn ceil(self) -> f32 {
        core::f32::math::ceil(self)
    }

    /// 回傳最接近 `self` 的整數。若值恰好介於兩個
    /// 整數之間，則遠離 `0.0` 方向捨入。
    ///
    /// 此函式永遠回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = 3.3_f32;
    /// let g = -3.3_f32;
    /// let h = -3.7_f32;
    /// let i = 3.5_f32;
    /// let j = 4.5_f32;
    ///
    /// assert_eq!(f.round(), 3.0);
    /// assert_eq!(g.round(), -3.0);
    /// assert_eq!(h.round(), -4.0);
    /// assert_eq!(i.round(), 4.0);
    /// assert_eq!(j.round(), 5.0);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_round_methods", since = "1.90.0")]
    #[inline]
    pub const fn round(self) -> f32 {
        core::f32::math::round(self)
    }

    /// 回傳最接近某數的整數。中間值捨入到最低有效位為
    /// 偶數的那個整數。
    ///
    /// 此函式永遠回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = 3.3_f32;
    /// let g = -3.3_f32;
    /// let h = 3.5_f32;
    /// let i = 4.5_f32;
    ///
    /// assert_eq!(f.round_ties_even(), 3.0);
    /// assert_eq!(g.round_ties_even(), -3.0);
    /// assert_eq!(h.round_ties_even(), 4.0);
    /// assert_eq!(i.round_ties_even(), 4.0);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "round_ties_even", since = "1.77.0")]
    #[rustc_const_stable(feature = "const_float_round_methods", since = "1.90.0")]
    #[inline]
    pub const fn round_ties_even(self) -> f32 {
        core::f32::math::round_ties_even(self)
    }

    /// 回傳 `self` 的整數部分。
    /// 這意味著非整數的數值永遠朝零方向截斷。
    ///
    /// 此函式永遠回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = 3.7_f32;
    /// let g = 3.0_f32;
    /// let h = -3.7_f32;
    ///
    /// assert_eq!(f.trunc(), 3.0);
    /// assert_eq!(g.trunc(), 3.0);
    /// assert_eq!(h.trunc(), -3.0);
    /// ```
    #[doc(alias = "truncate")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_round_methods", since = "1.90.0")]
    #[inline]
    pub const fn trunc(self) -> f32 {
        core::f32::math::trunc(self)
    }

    /// 回傳 `self` 的小數部分。
    ///
    /// 此函式永遠回傳精確結果。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 3.6_f32;
    /// let y = -3.6_f32;
    /// let abs_difference_x = (x.fract() - 0.6).abs();
    /// let abs_difference_y = (y.fract() - (-0.6)).abs();
    ///
    /// assert!(abs_difference_x <= f32::EPSILON);
    /// assert!(abs_difference_y <= f32::EPSILON);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_float_round_methods", since = "1.90.0")]
    #[inline]
    pub const fn fract(self) -> f32 {
        core::f32::math::fract(self)
    }

    /// 融合乘加（fused multiply-add）。以僅一次捨入誤差計算 `(self * a) + b`，
    /// 比非融合乘加產生更精確的結果。
    ///
    /// 若目標架構具有專用的 `fma` CPU 指令，使用 `mul_add` *可能* 比
    /// 非融合乘加具有更好的效能。然而，這並不總是如此，且高度依賴於
    /// 針對特定目標硬體設計演算法。
    ///
    /// # 精度
    ///
    /// 此操作的結果保證是對無限精度結果捨入後的值。它由 IEEE 754 規範為
    /// `fusedMultiplyAdd`，且保證不會改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let m = 10.0_f32;
    /// let x = 4.0_f32;
    /// let b = 60.0_f32;
    ///
    /// assert_eq!(m.mul_add(x, b), 100.0);
    /// assert_eq!(m * x + b, 100.0);
    ///
    /// let one_plus_eps = 1.0_f32 + f32::EPSILON;
    /// let one_minus_eps = 1.0_f32 - f32::EPSILON;
    /// let minus_one = -1.0_f32;
    ///
    /// // The exact result (1 + eps) * (1 - eps) = 1 - eps * eps.
    /// assert_eq!(one_plus_eps.mul_add(one_minus_eps, minus_one), -f32::EPSILON * f32::EPSILON);
    /// // Different rounding with the non-fused multiply and add.
    /// assert_eq!(one_plus_eps * one_minus_eps + minus_one, 0.0);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[doc(alias = "fmaf", alias = "fusedMultiplyAdd")]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    #[rustc_const_stable(feature = "const_mul_add", since = "1.94.0")]
    pub const fn mul_add(self, a: f32, b: f32) -> f32 {
        core::f32::math::mul_add(self, a, b)
    }

    /// 計算歐幾里得除法，為 `rem_euclid` 的對應方法。
    ///
    /// 此函式計算整數 `n`，使得
    /// `self = n * rhs + self.rem_euclid(rhs)`。
    /// 換句話說，結果是 `self / rhs` 捨入到整數 `n`，
    /// 使得 `self >= n * rhs`。
    ///
    /// # 精度
    ///
    /// 此操作的結果保證是對無限精度結果捨入後的值。
    ///
    /// # 範例
    ///
    /// ```
    /// let a: f32 = 7.0;
    /// let b = 4.0;
    /// assert_eq!(a.div_euclid(b), 1.0); // 7.0 > 4.0 * 1.0
    /// assert_eq!((-a).div_euclid(b), -2.0); // -7.0 >= 4.0 * -2.0
    /// assert_eq!(a.div_euclid(-b), -1.0); // 7.0 >= -4.0 * -1.0
    /// assert_eq!((-a).div_euclid(-b), 2.0); // -7.0 >= -4.0 * 2.0
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[inline]
    #[stable(feature = "euclidean_division", since = "1.38.0")]
    pub fn div_euclid(self, rhs: f32) -> f32 {
        core::f32::math::div_euclid(self, rhs)
    }

    /// 計算 `self` 除以 `rhs` 時的最小非負餘數。
    ///
    /// 在大多數情況下，回傳值 `r` 滿足 `0.0 <= r < rhs.abs()`。
    /// 然而，由於浮點捨入誤差，若 `self` 在量級上遠小於 `rhs.abs()`
    /// 且 `self < 0.0`，可能產生 `r == rhs.abs()`，違反數學定義。
    /// 此結果不屬於函式值域，但它是實數中最接近的浮點數，
    /// 因此近似滿足性質
    /// `self == self.div_euclid(rhs) * rhs + self.rem_euclid(rhs)`。
    ///
    /// # 精度
    ///
    /// 此操作的結果保證是對無限精度結果捨入後的值。
    ///
    /// # 範例
    ///
    /// ```
    /// let a: f32 = 7.0;
    /// let b = 4.0;
    /// assert_eq!(a.rem_euclid(b), 3.0);
    /// assert_eq!((-a).rem_euclid(b), 1.0);
    /// assert_eq!(a.rem_euclid(-b), 3.0);
    /// assert_eq!((-a).rem_euclid(-b), 1.0);
    /// // limitation due to round-off error
    /// assert!((-f32::EPSILON).rem_euclid(3.0) != 0.0);
    /// ```
    #[doc(alias = "modulo", alias = "mod")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[inline]
    #[stable(feature = "euclidean_division", since = "1.38.0")]
    pub fn rem_euclid(self, rhs: f32) -> f32 {
        core::f32::math::rem_euclid(self, rhs)
    }

    /// 將數字提升至整數次方。
    ///
    /// 使用此函式通常比使用 `powf` 更快。
    /// 它可能與 `powf` 有不同的捨入操作序列，
    /// 因此結果不保證一致。
    ///
    /// 請注意此函式的特殊之處：它可以對 NaN 輸入回傳非 NaN 結果。例如，
    /// `f32::powi(f32::NAN, 0)` 回傳 `1.0`。然而，若輸入是*訊號* NaN，
    /// 則結果以不確定的方式為 NaN 或對應靜默 NaN 所產生的結果。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 2.0_f32;
    /// let abs_difference = (x.powi(2) - (x * x)).abs();
    /// assert!(abs_difference <= 1e-5);
    ///
    /// assert_eq!(f32::powi(f32::NAN, 0), 1.0);
    /// assert_eq!(f32::powi(0.0, 0), 1.0);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn powi(self, n: i32) -> f32 {
        core::f32::math::powi(self, n)
    }

    /// 將數字提升至浮點次方。
    ///
    /// 請注意此函式的特殊之處：它可以對 NaN 輸入回傳非 NaN 結果。例如，
    /// `f32::powf(f32::NAN, 0.0)` 回傳 `1.0`。然而，若輸入是*訊號* NaN，
    /// 則結果以不確定的方式為 NaN 或對應靜默 NaN 所產生的結果。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 2.0_f32;
    /// let abs_difference = (x.powf(2.0) - (x * x)).abs();
    /// assert!(abs_difference <= 1e-5);
    ///
    /// assert_eq!(f32::powf(1.0, f32::NAN), 1.0);
    /// assert_eq!(f32::powf(f32::NAN, 0.0), 1.0);
    /// assert_eq!(f32::powf(0.0, 0.0), 1.0);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn powf(self, n: f32) -> f32 {
        intrinsics::powf32(self, n)
    }

    /// 回傳數字的平方根。
    ///
    /// 若 `self` 是 `-0.0` 以外的負數，則回傳 NaN。
    ///
    /// # 精度
    ///
    /// 此操作的結果保證是對無限精度結果捨入後的值。它由 IEEE 754 規範為 `squareRoot`，
    /// 且保證不會改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let positive = 4.0_f32;
    /// let negative = -4.0_f32;
    /// let negative_zero = -0.0_f32;
    ///
    /// assert_eq!(positive.sqrt(), 2.0);
    /// assert!(negative.sqrt().is_nan());
    /// assert!(negative_zero.sqrt() == negative_zero);
    /// ```
    #[doc(alias = "squareRoot")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn sqrt(self) -> f32 {
        core::f32::math::sqrt(self)
    }

    /// 回傳 `e^(self)`（指數函式）。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let one = 1.0f32;
    /// // e^1
    /// let e = one.exp();
    ///
    /// // ln(e) - 1 == 0
    /// let abs_difference = (e.ln() - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn exp(self) -> f32 {
        intrinsics::expf32(self)
    }

    /// 回傳 `2^(self)`。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = 2.0f32;
    ///
    /// // 2^2 - 4 == 0
    /// let abs_difference = (f.exp2() - 4.0).abs();
    ///
    /// assert!(abs_difference <= 1e-5);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn exp2(self) -> f32 {
        intrinsics::exp2f32(self)
    }

    /// 回傳數字的自然對數。
    ///
    /// 當數字為負數時回傳 NaN，當數字為零時回傳負無限大。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let one = 1.0f32;
    /// // e^1
    /// let e = one.exp();
    ///
    /// // ln(e) - 1 == 0
    /// let abs_difference = (e.ln() - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    ///
    /// Non-positive values:
    /// ```
    /// assert_eq!(0_f32.ln(), f32::NEG_INFINITY);
    /// assert!((-42_f32).ln().is_nan());
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn ln(self) -> f32 {
        intrinsics::logf32(self)
    }

    /// 回傳數字相對於任意底數的對數。
    ///
    /// 當數字為負數時回傳 NaN，當數字為零時回傳負無限大。
    ///
    /// 由於實作細節，結果可能未正確捨入；
    /// `self.log2()` 對以 2 為底能產生更精確的結果，
    /// `self.log10()` 對以 10 為底能產生更精確的結果。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let five = 5.0f32;
    ///
    /// // log5(5) - 1 == 0
    /// let abs_difference = (five.log(5.0) - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    ///
    /// Non-positive values:
    /// ```
    /// assert_eq!(0_f32.log(10.0), f32::NEG_INFINITY);
    /// assert!((-42_f32).log(10.0).is_nan());
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn log(self, base: f32) -> f32 {
        self.ln() / base.ln()
    }

    /// 回傳數字的以 2 為底的對數。
    ///
    /// 當數字為負數時回傳 NaN，當數字為零時回傳負無限大。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let two = 2.0f32;
    ///
    /// // log2(2) - 1 == 0
    /// let abs_difference = (two.log2() - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    ///
    /// Non-positive values:
    /// ```
    /// assert_eq!(0_f32.log2(), f32::NEG_INFINITY);
    /// assert!((-42_f32).log2().is_nan());
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn log2(self) -> f32 {
        intrinsics::log2f32(self)
    }

    /// 回傳數字的以 10 為底的對數。
    ///
    /// 當數字為負數時回傳 NaN，當數字為零時回傳負無限大。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let ten = 10.0f32;
    ///
    /// // log10(10) - 1 == 0
    /// let abs_difference = (ten.log10() - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    ///
    /// Non-positive values:
    /// ```
    /// assert_eq!(0_f32.log10(), f32::NEG_INFINITY);
    /// assert!((-42_f32).log10().is_nan());
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn log10(self) -> f32 {
        intrinsics::log10f32(self)
    }

    /// 兩數之正差值。
    ///
    /// * 若 `self <= other`：`0.0`
    /// * 否則：`self - other`
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `fdimf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 3.0f32;
    /// let y = -3.0f32;
    ///
    /// let abs_difference_x = (x.abs_sub(1.0) - 2.0).abs();
    /// let abs_difference_y = (y.abs_sub(1.0) - 0.0).abs();
    ///
    /// assert!(abs_difference_x <= 1e-6);
    /// assert!(abs_difference_y <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    #[deprecated(
        since = "1.10.0",
        note = "you probably meant `(self - other).abs()`: \
                this operation is `(self - other).max(0.0)` \
                except that `abs_sub` also propagates NaNs (also \
                known as `fdimf` in C). If you truly need the positive \
                difference, consider using that expression or the C function \
                `fdimf`, depending on how you wish to handle NaN (please consider \
                filing an issue describing your use-case too)."
    )]
    pub fn abs_sub(self, other: f32) -> f32 {
        #[allow(deprecated)]
        core::f32::math::abs_sub(self, other)
    }

    /// 回傳數字的立方根。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `cbrtf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 8.0f32;
    ///
    /// // x^(1/3) - 2 == 0
    /// let abs_difference = (x.cbrt() - 2.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn cbrt(self) -> f32 {
        core::f32::math::cbrt(self)
    }

    /// 計算原點與歐幾里得平面上點 (`x`, `y`) 之間的距離。
    /// 等價於計算另外兩邊長度分別為 `x.abs()` 和 `y.abs()` 的
    /// 直角三角形斜邊長。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `hypotf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 2.0f32;
    /// let y = 3.0f32;
    ///
    /// // sqrt(x^2 + y^2)
    /// let abs_difference = (x.hypot(y) - (x.powi(2) + y.powi(2)).sqrt()).abs();
    ///
    /// assert!(abs_difference <= 1e-5);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn hypot(self, other: f32) -> f32 {
        cmath::hypotf(self, other)
    }

    /// 計算數字的正弦值（以弧度為單位）。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = std::f32::consts::FRAC_PI_2;
    ///
    /// let abs_difference = (x.sin() - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn sin(self) -> f32 {
        intrinsics::sinf32(self)
    }

    /// 計算數字的餘弦值（以弧度為單位）。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 2.0 * std::f32::consts::PI;
    ///
    /// let abs_difference = (x.cos() - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn cos(self) -> f32 {
        intrinsics::cosf32(self)
    }

    /// 計算數字的正切值（以弧度為單位）。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `tanf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = std::f32::consts::FRAC_PI_4;
    /// let abs_difference = (x.tan() - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn tan(self) -> f32 {
        cmath::tanf(self)
    }

    /// 計算數字的反正弦值。回傳值的範圍為弧度
    /// [-pi/2, pi/2]，若數字超出範圍 [-1, 1] 則回傳 NaN。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `asinf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = std::f32::consts::FRAC_PI_4;
    ///
    /// // asin(sin(pi/2))
    /// let abs_difference = (f.sin().asin() - f).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[doc(alias = "arcsin")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn asin(self) -> f32 {
        cmath::asinf(self)
    }

    /// 計算數字的反餘弦值。回傳值的範圍為弧度
    /// [0, pi]，若數字超出範圍 [-1, 1] 則回傳 NaN。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `acosf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = std::f32::consts::FRAC_PI_4;
    ///
    /// // acos(cos(pi/4))
    /// let abs_difference = (f.cos().acos() - std::f32::consts::FRAC_PI_4).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[doc(alias = "arccos")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn acos(self) -> f32 {
        cmath::acosf(self)
    }

    /// 計算數字的反正切值。回傳值為弧度，
    /// 範圍為 [-pi/2, pi/2]。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `atanf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let f = 1.0f32;
    ///
    /// // atan(tan(1))
    /// let abs_difference = (f.tan().atan() - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[doc(alias = "arctan")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn atan(self) -> f32 {
        cmath::atanf(self)
    }

    /// 以弧度計算 `self`（`y`）和 `other`（`x`）的四象限反正切值。
    ///
    ///  | `x`     | `y`     | Piecewise Definition | Range         |
    ///  |---------|---------|----------------------|---------------|
    ///  | `>= +0` | `>= +0` | `arctan(y/x)`        | `[+0, +pi/2]` |
    ///  | `>= +0` | `<= -0` | `arctan(y/x)`        | `[-pi/2, -0]` |
    ///  | `<= -0` | `>= +0` | `arctan(y/x) + pi`   | `[+pi/2, +pi]`|
    ///  | `<= -0` | `<= -0` | `arctan(y/x) - pi`   | `[-pi, -pi/2]`|
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `atan2f`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// // Positive angles measured counter-clockwise
    /// // from positive x axis
    /// // -pi/4 radians (45 deg clockwise)
    /// let x1 = 3.0f32;
    /// let y1 = -3.0f32;
    ///
    /// // 3pi/4 radians (135 deg counter-clockwise)
    /// let x2 = -3.0f32;
    /// let y2 = 3.0f32;
    ///
    /// let abs_difference_1 = (y1.atan2(x1) - (-std::f32::consts::FRAC_PI_4)).abs();
    /// let abs_difference_2 = (y2.atan2(x2) - (3.0 * std::f32::consts::FRAC_PI_4)).abs();
    ///
    /// assert!(abs_difference_1 <= 1e-5);
    /// assert!(abs_difference_2 <= 1e-5);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn atan2(self, other: f32) -> f32 {
        cmath::atan2f(self, other)
    }

    /// 同時計算數字 `x` 的正弦和餘弦。回傳
    /// `(sin(x), cos(x))`。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 `(f32::sin(x),
    /// f32::cos(x))`。請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = std::f32::consts::FRAC_PI_4;
    /// let f = x.sin_cos();
    ///
    /// let abs_difference_0 = (f.0 - x.sin()).abs();
    /// let abs_difference_1 = (f.1 - x.cos()).abs();
    ///
    /// assert!(abs_difference_0 <= 1e-4);
    /// assert!(abs_difference_1 <= 1e-4);
    /// ```
    #[doc(alias = "sincos")]
    #[rustc_allow_incoherent_impl]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn sin_cos(self) -> (f32, f32) {
        (self.sin(), self.cos())
    }

    /// 以在數字接近零時仍精確的方式回傳 `e^(self) - 1`。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `expm1f`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 1e-8_f32;
    ///
    /// // for very small x, e^x is approximately 1 + x + x^2 / 2
    /// let approx = x + x * x / 2.0;
    /// let abs_difference = (x.exp_m1() - approx).abs();
    ///
    /// assert!(abs_difference < 1e-10);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn exp_m1(self) -> f32 {
        cmath::expm1f(self)
    }

    /// 比分別執行操作更精確地回傳 `ln(1+n)`（自然對數）。
    ///
    /// 當 `n < -1.0` 時回傳 NaN，當 `n == -1.0` 時回傳負無限大。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `log1pf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 1e-8_f32;
    ///
    /// // for very small x, ln(1 + x) is approximately x - x^2 / 2
    /// let approx = x - x * x / 2.0;
    /// let abs_difference = (x.ln_1p() - approx).abs();
    ///
    /// assert!(abs_difference < 1e-10);
    /// ```
    ///
    /// Out-of-range values:
    /// ```
    /// assert_eq!((-1.0_f32).ln_1p(), f32::NEG_INFINITY);
    /// assert!((-2.0_f32).ln_1p().is_nan());
    /// ```
    #[doc(alias = "log1p")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn ln_1p(self) -> f32 {
        cmath::log1pf(self)
    }

    /// 雙曲正弦函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `sinhf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let e = std::f32::consts::E;
    /// let x = 1.0f32;
    ///
    /// let f = x.sinh();
    /// // Solving sinh() at 1 gives `(e^2-1)/(2e)`
    /// let g = ((e * e) - 1.0) / (2.0 * e);
    /// let abs_difference = (f - g).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn sinh(self) -> f32 {
        cmath::sinhf(self)
    }

    /// 雙曲餘弦函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `coshf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let e = std::f32::consts::E;
    /// let x = 1.0f32;
    /// let f = x.cosh();
    /// // Solving cosh() at 1 gives this result
    /// let g = ((e * e) + 1.0) / (2.0 * e);
    /// let abs_difference = (f - g).abs();
    ///
    /// // Same result
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn cosh(self) -> f32 {
        cmath::coshf(self)
    }

    /// 雙曲正切函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `tanhf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// let e = std::f32::consts::E;
    /// let x = 1.0f32;
    ///
    /// let f = x.tanh();
    /// // Solving tanh() at 1 gives `(1 - e^(-2))/(1 + e^(-2))`
    /// let g = (1.0 - e.powi(-2)) / (1.0 + e.powi(-2));
    /// let abs_difference = (f - g).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn tanh(self) -> f32 {
        cmath::tanhf(self)
    }

    /// 反雙曲正弦函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 1.0f32;
    /// let f = x.sinh().asinh();
    ///
    /// let abs_difference = (f - x).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[doc(alias = "arcsinh")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn asinh(self) -> f32 {
        let ax = self.abs();
        let ix = 1.0 / ax;
        (ax + (ax / (Self::hypot(1.0, ix) + ix))).ln_1p().copysign(self)
    }

    /// 反雙曲餘弦函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = 1.0f32;
    /// let f = x.cosh().acosh();
    ///
    /// let abs_difference = (f - x).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[doc(alias = "arccosh")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn acosh(self) -> f32 {
        if self < 1.0 {
            Self::NAN
        } else {
            (self + ((self - 1.0).sqrt() * (self + 1.0).sqrt())).ln()
        }
    }

    /// 反雙曲正切函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// # 範例
    ///
    /// ```
    /// let x = std::f32::consts::FRAC_PI_6;
    /// let f = x.tanh().atanh();
    ///
    /// let abs_difference = (f - x).abs();
    ///
    /// assert!(abs_difference <= 1e-5);
    /// ```
    #[doc(alias = "arctanh")]
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    pub fn atanh(self) -> f32 {
        0.5 * ((2.0 * self) / (1.0 - self)).ln_1p()
    }

    /// Gamma 函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `tgammaf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(float_gamma)]
    /// let x = 5.0f32;
    ///
    /// let abs_difference = (x.gamma() - 24.0).abs();
    ///
    /// assert!(abs_difference <= 1e-5);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_gamma", issue = "99842")]
    #[inline]
    pub fn gamma(self) -> f32 {
        cmath::tgammaf(self)
    }

    /// Gamma 函式絕對值的自然對數。
    ///
    /// 元組的整數部分表示 gamma 函式的正負號。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、Rust 版本而異，
    /// 甚至在同一執行中的不同呼叫間也可能不同。
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `lgamma_r`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(float_gamma)]
    /// let x = 2.0f32;
    ///
    /// let abs_difference = (x.ln_gamma().0 - 0.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_gamma", issue = "99842")]
    #[inline]
    pub fn ln_gamma(self) -> (f32, i32) {
        let mut signgamp: i32 = 0;
        let x = cmath::lgammaf_r(self, &mut signgamp);
        (x, signgamp)
    }

    /// 誤差函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、
    /// Rust 版本而異，甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `erff`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(float_erf)]
    /// /// The error function relates what percent of a normal distribution lies
    /// /// within `x` standard deviations (scaled by `1/sqrt(2)`).
    /// fn within_standard_deviations(x: f32) -> f32 {
    ///     (x * std::f32::consts::FRAC_1_SQRT_2).erf() * 100.0
    /// }
    ///
    /// // 68% of a normal distribution is within one standard deviation
    /// assert!((within_standard_deviations(1.0) - 68.269).abs() < 0.01);
    /// // 95% of a normal distribution is within two standard deviations
    /// assert!((within_standard_deviations(2.0) - 95.450).abs() < 0.01);
    /// // 99.7% of a normal distribution is within three standard deviations
    /// assert!((within_standard_deviations(3.0) - 99.730).abs() < 0.01);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_erf", issue = "136321")]
    #[inline]
    pub fn erf(self) -> f32 {
        cmath::erff(self)
    }

    /// 互補誤差函式。
    ///
    /// # 未指定精度
    ///
    /// 此函式的精度是不確定的。這意味著它因平台、
    /// Rust 版本而異，甚至在同一執行中的不同呼叫間也可能不同。
    ///
    /// 此函式目前對應 Unix 和 Windows 上 libc 的 `erfcf`。
    /// 請注意這在未來可能改變。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(float_erf)]
    /// let x: f32 = 0.123;
    ///
    /// let one = x.erf() + x.erfc();
    /// let abs_difference = (one - 1.0).abs();
    ///
    /// assert!(abs_difference <= 1e-6);
    /// ```
    #[rustc_allow_incoherent_impl]
    #[must_use = "method returns a new number and does not mutate the original value"]
    #[unstable(feature = "float_erf", issue = "136321")]
    #[inline]
    pub fn erfc(self) -> f32 {
        cmath::erfcf(self)
    }
}
