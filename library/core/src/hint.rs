#![stable(feature = "core_hint", since = "1.27.0")]

//! 向編譯器提供影響程式碼生成或最佳化方式的提示。
//!
//! 提示可以是編譯時或執行時的。

use crate::marker::Destruct;
use crate::mem::MaybeUninit;
use crate::{intrinsics, ub_checks};

/// 通知編譯器呼叫此函式的位置是不可到達的，
/// 可能使編譯器進行進一步的最佳化。
///
/// # Safety
///
/// 到達此函式是*未定義行為*。
///
/// 由於編譯器假設所有形式的未定義行為永遠不會發生，
/// 它將消除周圍程式碼中所有它能判斷必然會導致呼叫
/// `unreachable_unchecked()` 的分支。
///
/// 若使用此函式所嵌入的假設被證明是錯誤的——也就是說，
/// 若呼叫 `unreachable_unchecked()` 的位置在執行時實際上
/// 可以到達——編譯器可能已為此情況生成了無意義的機器指令，
/// 包括在看似無關的程式碼中，導致難以除錯的問題。
///
/// 請謹慎使用此函式。考慮使用 [`unreachable!`] 巨集，
/// 雖然可能會阻止某些最佳化，但在執行時實際到達時會安全地 panic。
/// 請對您的程式碼進行基準測試，以確認使用
/// `unreachable_unchecked()` 是否帶來效能優勢。
///
/// # 範例
///
/// `unreachable_unchecked()` 可用於編譯器無法證明先前已建立不變量的情況。
/// 若這些不變量由編譯器無法分析的外部程式碼維護，則此類情況更容易發生。
/// ```
/// fn prepare_inputs(divisors: &mut Vec<u32>) {
///     // Note to future-self when making changes: The invariant established
///     // here is NOT checked in `do_computation()`; if this changes, you HAVE
///     // to change `do_computation()`.
///     divisors.retain(|divisor| *divisor != 0)
/// }
///
/// /// # Safety
/// /// All elements of `divisor` must be non-zero.
/// unsafe fn do_computation(i: u32, divisors: &[u32]) -> u32 {
///     divisors.iter().fold(i, |acc, divisor| {
///         // Convince the compiler that a division by zero can't happen here
///         // and a check is not needed below.
///         if *divisor == 0 {
///             // Safety: `divisor` can't be zero because of `prepare_inputs`,
///             // but the compiler does not know about this. We *promise*
///             // that we always call `prepare_inputs`.
///             unsafe { std::hint::unreachable_unchecked() }
///         }
///         // The compiler would normally introduce a check here that prevents
///         // a division by zero. However, if `divisor` was zero, the branch
///         // above would reach what we explicitly marked as unreachable.
///         // The compiler concludes that `divisor` can't be zero at this point
///         // and removes the - now proven useless - check.
///         acc / divisor
///     })
/// }
///
/// let mut divisors = vec![2, 0, 4];
/// prepare_inputs(&mut divisors);
/// let result = unsafe {
///     // Safety: prepare_inputs() guarantees that divisors is non-zero
///     do_computation(100, &divisors)
/// };
/// assert_eq!(result, 12);
///
/// ```
///
/// 雖然在以下範例中使用 `unreachable_unchecked()` 在技術上是健全的，
/// 因為編譯器能夠證明除以零是不可能的，但基準測試顯示 `unreachable_unchecked()`
/// 相比使用 [`unreachable!`] 沒有帶來效能優勢，而後者不會引入未定義行為的可能性。
///
/// ```
/// fn div_1(a: u32, b: u32) -> u32 {
///     use std::hint::unreachable_unchecked;
///
///     // `b.saturating_add(1)` is always positive (not zero),
///     // hence `checked_div` will never return `None`.
///     // Therefore, the else branch is unreachable.
///     a.checked_div(b.saturating_add(1))
///         .unwrap_or_else(|| unsafe { unreachable_unchecked() })
/// }
///
/// assert_eq!(div_1(7, 0), 7);
/// assert_eq!(div_1(9, 1), 4);
/// assert_eq!(div_1(11, u32::MAX), 0);
/// ```
#[inline]
#[stable(feature = "unreachable", since = "1.27.0")]
#[rustc_const_stable(feature = "const_unreachable_unchecked", since = "1.57.0")]
#[track_caller]
pub const unsafe fn unreachable_unchecked() -> ! {
    ub_checks::assert_unsafe_precondition!(
        check_language_ub,
        "hint::unreachable_unchecked must never be reached",
        () => false
    );
    // SAFETY: the safety contract for `intrinsics::unreachable` must
    // be upheld by the caller.
    unsafe { intrinsics::unreachable() }
}

/// 向編譯器作出 `cond` 成立的*健全性*承諾。
///
/// 這可能允許最佳化器簡化某些事物，但也可能使生成的程式碼變慢。
/// 無論如何，呼叫它很可能使編譯時間變長。
///
/// 您可能在其他地方看過這個，稱為
/// [`llvm.assume`](https://llvm.org/docs/LangRef.html#llvm-assume-intrinsic) 或在 C 中稱為
/// [`__builtin_assume`](https://clang.llvm.org/docs/LanguageExtensions.html#builtin-assume)。
///
/// 這將正確性要求提升為健全性要求。若非有非常充分的理由，請勿這樣做。
///
/// # 使用方式
///
/// 這是一個用於微最佳化的情境性工具，允許什麼都不做。任何使用都應附有
/// 可重複的基準測試來展示其價值，並預期在最佳化器變得更聰明而不再需要它時
/// 將其移除。
///
/// 條件越複雜，這就越不可能有用。例如，
/// `assert_unchecked(foo.is_sorted())` 是一個複雜到編譯器不太可能
/// 從中受益的值。
///
/// 也不需要對基本屬性進行 `assert_unchecked`。例如，
/// 編譯器已知 `count_ones` 的範圍，因此
/// `let n = u32::count_ones(x); assert_unchecked(n <= u32::BITS);` 沒有好處。
///
/// `assert_unchecked` 在邏輯上等同於 `if !cond { unreachable_unchecked(); }`。
/// 若您曾想寫 `assert_unchecked(false)`，您應改為直接使用
/// [`unreachable_unchecked()`]。
///
/// # Safety
///
/// `cond` 必須為 `true`。以 `false` 呼叫此函式是即時的未定義行為。
///
/// # 範例
///
/// ```
/// use core::hint;
///
/// /// # Safety
/// ///
/// /// `p` must be nonnull and valid
/// pub unsafe fn next_value(p: *const i32) -> i32 {
///     // SAFETY: caller invariants guarantee that `p` is not null
///     unsafe { hint::assert_unchecked(!p.is_null()) }
///
///     if p.is_null() {
///         return -1;
///     } else {
///         // SAFETY: caller invariants guarantee that `p` is valid
///         unsafe { *p + 1 }
///     }
/// }
/// ```
///
/// 若沒有 `assert_unchecked`，上述函式在啟用最佳化時會產生以下程式碼：
///
/// ```asm
/// next_value:
///         test    rdi, rdi
///         je      .LBB0_1
///         mov     eax, dword ptr [rdi]
///         inc     eax
///         ret
/// .LBB0_1:
///         mov     eax, -1
///         ret
/// ```
///
/// 加入斷言可讓最佳化器移除額外的檢查：
///
/// ```asm
/// next_value:
///         mov     eax, dword ptr [rdi]
///         inc     eax
///         ret
/// ```
///
/// 這個範例與實際使用情況相去甚遠：在檢查相同條件的程式碼旁邊放置斷言是多餘的，
/// 而且對指標的解參考本身已內建假設其非空。但它說明了即使行為關聯不那麼明顯，
/// 最佳化器也能做出的此類改變。
#[track_caller]
#[inline(always)]
#[doc(alias = "assume")]
#[stable(feature = "hint_assert_unchecked", since = "1.81.0")]
#[rustc_const_stable(feature = "hint_assert_unchecked", since = "1.81.0")]
pub const unsafe fn assert_unchecked(cond: bool) {
    // SAFETY: The caller promised `cond` is true.
    unsafe {
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "hint::assert_unchecked must never be called when the condition is false",
            (cond: bool = cond) => cond,
        );
        crate::intrinsics::assume(cond);
    }
}

/// 發送機器指令，向處理器發出正在執行忙碌等待自旋迴圈（「自旋鎖」）的訊號。
///
/// 收到自旋迴圈訊號後，處理器可以最佳化其行為，例如節省電力或切換超執行緒。
///
/// 此函式與 [`thread::yield_now`][thread::yield_now] 不同，後者直接讓出給
/// 系統排程器，而 `spin_loop` 不與作業系統互動。
///
/// `spin_loop` 的常見使用案例是在同步原語的 CAS 迴圈中實作有界樂觀自旋。
/// 為避免優先順序反轉等問題，強烈建議在有限次迭代後終止自旋迴圈，
/// 並進行適當的阻塞系統呼叫。
///
/// **注意**：在不支援接收自旋迴圈提示的平台上，此函式完全不執行任何操作。
///
/// # 範例
///
/// ```ignore-wasm
/// use std::sync::atomic::{AtomicBool, Ordering};
/// use std::sync::Arc;
/// use std::{hint, thread};
///
/// // A shared atomic value that threads will use to coordinate
/// let live = Arc::new(AtomicBool::new(false));
///
/// // In a background thread we'll eventually set the value
/// let bg_work = {
///     let live = live.clone();
///     thread::spawn(move || {
///         // Do some work, then make the value live
///         do_some_work();
///         live.store(true, Ordering::Release);
///     })
/// };
///
/// // Back on our current thread, we wait for the value to be set
/// while !live.load(Ordering::Acquire) {
///     // The spin loop is a hint to the CPU that we're waiting, but probably
///     // not for very long
///     hint::spin_loop();
/// }
///
/// // The value is now set
/// # fn do_some_work() {}
/// do_some_work();
/// bg_work.join()?;
/// # Ok::<(), Box<dyn core::any::Any + Send + 'static>>(())
/// ```
///
/// [`thread::yield_now`]: ../../std/thread/fn.yield_now.html
#[inline(always)]
#[stable(feature = "renamed_spin_loop", since = "1.49.0")]
pub fn spin_loop() {
    crate::cfg_select! {
        miri => {
            unsafe extern "Rust" {
                safe fn miri_spin_loop();
            }

            // Miri does support some of the intrinsics that are called below, but to guarantee
            // consistent behavior across targets, this custom function is used.
            miri_spin_loop();
        }
        target_arch = "x86" => {
            // SAFETY: the `cfg` attr ensures that we only execute this on x86 targets.
            crate::arch::x86::_mm_pause()
        }
        target_arch = "x86_64" => {
            // SAFETY: the `cfg` attr ensures that we only execute this on x86_64 targets.
            crate::arch::x86_64::_mm_pause()
        }
        target_arch = "riscv32" => crate::arch::riscv32::pause(),
        target_arch = "riscv64" => crate::arch::riscv64::pause(),
        any(target_arch = "aarch64", target_arch = "arm64ec") => {
            // SAFETY: the `cfg` attr ensures that we only execute this on aarch64 targets.
            unsafe { crate::arch::aarch64::__isb(crate::arch::aarch64::SY) }
        }
        all(target_arch = "arm", target_feature = "v6") => {
            // SAFETY: the `cfg` attr ensures that we only execute this on arm targets
            // with support for the v6 feature.
            unsafe { crate::arch::arm::__yield() }
        }
        target_arch = "loongarch32" => crate::arch::loongarch32::ibar::<0>(),
        target_arch = "loongarch64" => crate::arch::loongarch64::ibar::<0>(),
        _ => { /* do nothing */ }
    }
}

/// 一個恆等函式，*__提示__*編譯器對 `black_box` 可能執行的操作
/// 保持最大悲觀態度。
///
/// 與 [`std::convert::identity`][std::convert::identity] 不同，Rust 編譯器被鼓勵假設
/// `black_box` 可以在不引入呼叫程式碼未定義行為的情況下，以任何有效的 Rust 程式碼
/// 允許的方式使用 `dummy`。此屬性使 `black_box` 在撰寫不希望某些最佳化的程式碼時
/// 很有用，例如基準測試。
///
/// <div class="warning">
///
/// 但請注意，`black_box` 僅能以「盡力而為」的方式提供（也只能如此提供）。
/// 它能阻止最佳化的程度可能因平台和所用程式碼生成後端而異。程式不能依賴
/// `black_box` 來保證*正確性*，僅能依賴它作為恆等函式的行為。因此，
/// **不得依賴它來控制關鍵程式行為。** 這也意味著此函式不為加密或安全目的提供任何保證。
///
/// 此限制並非 `black_box` 獨有；整個 Rust 語言中沒有任何機制能提供常數時間密碼學
/// 所需的保證。（LLVM 中也沒有此類機制，因此每個其他基於 LLVM 的編譯器也是如此。）
///
/// </div>
///
/// [`std::convert::identity`]: crate::convert::identity
///
/// # 何時有用？
///
/// 雖然不適合那些關鍵任務的情況，`black_box` 的功能通常可用於基準測試，
/// 並應在那裡使用。它將嘗試確保編譯器不會根據上下文最佳化掉預期測試程式碼的一部分。
/// 例如：
///
/// ```
/// fn contains(haystack: &[&str], needle: &str) -> bool {
///     haystack.iter().any(|x| x == &needle)
/// }
///
/// pub fn benchmark() {
///     let haystack = vec!["abc", "def", "ghi", "jkl", "mno"];
///     let needle = "ghi";
///     for _ in 0..10 {
///         contains(&haystack, needle);
///     }
/// }
/// ```
///
/// 編譯器理論上可以進行如下最佳化：
///
/// - `needle` 和 `haystack` 不會改變，將 `contains` 的呼叫移出迴圈並刪除迴圈
/// - 內聯 `contains`
/// - `needle` 和 `haystack` 在編譯時已知值，`contains` 始終為 true。移除呼叫並以 `true` 替換
/// - `contains` 的結果未被使用：完全刪除此函式呼叫
/// - `benchmark` 現在沒有目的：刪除此函式
///
/// 不太可能發生上述所有情況，但編譯器確實能夠進行某些最佳化，
/// 可能導致非常不準確的基準測試。這就是 `black_box` 的用武之地：
///
/// ```
/// use std::hint::black_box;
///
/// // Same `contains` function.
/// fn contains(haystack: &[&str], needle: &str) -> bool {
///     haystack.iter().any(|x| x == &needle)
/// }
///
/// pub fn benchmark() {
///     let haystack = vec!["abc", "def", "ghi", "jkl", "mno"];
///     let needle = "ghi";
///     for _ in 0..10 {
///         // Force the compiler to run `contains`, even though it is a pure function whose
///         // results are unused.
///         black_box(contains(
///             // Prevent the compiler from making assumptions about the input.
///             black_box(&haystack),
///             black_box(needle),
///         ));
///     }
/// }
/// ```
///
/// 這本質上告訴編譯器阻止對任何 `black_box` 呼叫的最佳化。因此，現在：
///
/// - 將 `contains` 的兩個參數視為不可預測：`contains` 的主體不再能根據參數值最佳化
/// - 將 `contains` 的呼叫及其結果視為 volatile：`benchmark` 的主體無法最佳化掉這個
///
/// 這使我們的基準測試更能反映函式實際使用的方式，
/// 其中參數通常在編譯時未知，且結果會被以某種方式使用。
///
/// # 如何使用
///
/// 在實踐中，`black_box` 有兩個用途：
///
/// 1. 它防止編譯器對 `black_box` 回傳的值進行相關最佳化
/// 2. 它強制計算傳入 `black_box` 的值，即使 `black_box` 的回傳值未被使用
///
/// ```
/// use std::hint::black_box;
///
/// let zero = 0;
/// let five = 5;
///
/// // The compiler will see this and remove the `* five` call, because it knows that multiplying
/// // any integer by 0 will result in 0.
/// let c = zero * five;
///
/// // Adding `black_box` here disables the compiler's ability to reason about the first operand in the multiplication.
/// // It is forced to assume that it can be any possible number, so it cannot remove the `* five`
/// // operation.
/// let c = black_box(zero) * five;
/// ```
///
/// 雖然大多數情況不會像上述範例那樣清晰明確，但它仍然說明了 `black_box` 的使用方式。
/// 在對函式進行基準測試時，您通常希望將其輸入包裝在 `black_box` 中，
/// 以防止編譯器進行在實際使用中不切實際的最佳化。
///
/// ```
/// use std::hint::black_box;
///
/// // This is a simple function that increments its input by 1. Note that it is pure, meaning it
/// // has no side-effects. This function has no effect if its result is unused. (An example of a
/// // function *with* side-effects is `println!()`.)
/// fn increment(x: u8) -> u8 {
///     x + 1
/// }
///
/// // Here, we call `increment` but discard its result. The compiler, seeing this and knowing that
/// // `increment` is pure, will eliminate this function call entirely. This may not be desired,
/// // though, especially if we're trying to track how much time `increment` takes to execute.
/// let _ = increment(black_box(5));
///
/// // Here, we force `increment` to be executed. This is because the compiler treats `black_box`
/// // as if it has side-effects, and thus must compute its input.
/// let _ = black_box(increment(black_box(5)));
/// ```
///
/// 在某些情況下，您可能想將函式的結果包裝在 `black_box` 中以強制執行。
/// 但這是情境性的，可能沒有任何效果
/// （例如當函式回傳零大小型別如 [`()` unit][unit] 時）。
///
/// 注意，`black_box` 對其輸入的處理方式沒有影響，只影響其輸出。因此，
/// 傳遞給 `black_box` 的表達式仍然可能被最佳化：
///
/// ```
/// use std::hint::black_box;
///
/// // The compiler sees this...
/// let y = black_box(5 * 10);
///
/// // ...as this. As such, it will likely simplify `5 * 10` to just `50`.
/// let _0 = 5 * 10;
/// let y = black_box(_0);
/// ```
///
/// 在上述範例中，`5 * 10` 表達式被視為與 `black_box` 呼叫不同，
/// 因此仍由編譯器最佳化。您可以透過將乘法運算移到 `black_box` 外部來防止這種情況：
///
/// ```
/// use std::hint::black_box;
///
/// // No assumptions can be made about either operand, so the multiplication is not optimized out.
/// let y = black_box(5) * black_box(10);
/// ```
///
/// 在常數求值期間，`black_box` 被視為無操作。
#[inline]
#[stable(feature = "bench_black_box", since = "1.66.0")]
#[rustc_const_stable(feature = "const_black_box", since = "1.86.0")]
pub const fn black_box<T>(dummy: T) -> T {
    crate::intrinsics::black_box(dummy)
}

/// 一個恆等函式，若呼叫者未使用給定值（回傳、儲存在變數中等），
/// 則會觸發 `unused_must_use` 警告。
///
/// 這主要用於巨集生成的程式碼中，在型別或函式上的
/// [`#[must_use]` 屬性][must_use]不方便使用的情況。
///
/// [must_use]: https://doc.rust-lang.org/reference/attributes/diagnostics.html#the-must_use-attribute
///
/// # 範例
///
/// ```
/// #![feature(hint_must_use)]
///
/// use core::fmt;
///
/// pub struct Error(/* ... */);
///
/// #[macro_export]
/// macro_rules! make_error {
///     ($($args:expr),*) => {
///         core::hint::must_use({
///             let error = $crate::make_error(core::format_args!($($args),*));
///             error
///         })
///     };
/// }
///
/// // Implementation detail of make_error! macro.
/// #[doc(hidden)]
/// pub fn make_error(args: fmt::Arguments<'_>) -> Error {
///     Error(/* ... */)
/// }
///
/// fn demo() -> Option<Error> {
///     if true {
///         // Oops, meant to write `return Some(make_error!("..."));`
///         Some(make_error!("..."));
///     }
///     None
/// }
/// #
/// # // Make rustdoc not wrap the whole snippet in fn main, so that $crate::make_error works
/// # fn main() {}
/// ```
///
/// 在上述範例中，我們希望 `unused_must_use` lint 適用於 `make_error!` 建立的值。
/// 但是，在結構體上使用 `#[must_use]` 或在函式上使用 `#[must_use]` 在此都不合適，
/// 因此巨集展開改為使用 `core::hint::must_use`。
///
/// - 我們不希望在 `struct Error` 上使用 `#[must_use]`，因為那會使以下沒有問題的
///   程式碼觸發警告：
///
///   ```
///   # struct Error;
///   #
///   fn f(arg: &str) -> Result<(), Error>
///   # { Ok(()) }
///
///   #[test]
///   fn t() {
///       // Assert that `f` returns error if passed an empty string.
///       // A value of type `Error` is unused here but that's not a problem.
///       f("").unwrap_err();
///   }
///   ```
///
/// - 在 `fn make_error` 上使用 `#[must_use]` 無法解決問題，因為回傳值
///   *確實*被使用了，作為 `let` 陳述式的右側。`let` 陳述式看起來無用，
///   但實際上對確保 `format_args` 展開中的臨時值不超過 `Error` 建立
///   而存活是必要的，因為讓它們存活超過那個點可能會在非同步程式碼中
///   導致自動特徵問題：
///
///   ```
///   # #![feature(hint_must_use)]
///   #
///   # struct Error;
///   #
///   # macro_rules! make_error {
///   #     ($($args:expr),*) => {
///   #         core::hint::must_use({
///   #             // If `let` isn't used, then `f()` produces a non-Send future.
///   #             let error = make_error(core::format_args!($($args),*));
///   #             error
///   #         })
///   #     };
///   # }
///   #
///   # fn make_error(args: core::fmt::Arguments<'_>) -> Error {
///   #     Error
///   # }
///   #
///   async fn f() {
///       // Using `let` inside the make_error expansion causes temporaries like
///       // `unsync()` to drop at the semicolon of that `let` statement, which
///       // is prior to the await point. They would otherwise stay around until
///       // the semicolon on *this* statement, which is after the await point,
///       // and the enclosing Future would not implement Send.
///       log(make_error!("look: {:p}", unsync())).await;
///   }
///
///   async fn log(error: Error) {/* ... */}
///
///   // Returns something without a Sync impl.
///   fn unsync() -> *const () {
///       0 as *const ()
///   }
///   #
///   # fn test() {
///   #     fn assert_send(_: impl Send) {}
///   #     assert_send(f());
///   # }
///   ```
#[unstable(feature = "hint_must_use", issue = "94745")]
#[must_use] // <-- :)
#[inline(always)]
pub const fn must_use<T>(value: T) -> T {
    value
}

/// 提示編譯器分支條件很可能為 true。
/// 回傳傳入的值。
///
/// 可與 `if` 或布林 `match` 表達式一起使用。
///
/// 在分支條件之外使用時，可能仍會影響附近的分支，但可能不會有任何效果。
///
/// 也可以應用於表達式的部分，例如 `likely(a) && unlikely(b)`，或應用於
/// 複合表達式，例如 `likely(a && b)`。應用於複合表達式時，具有以下效果：
/// ```text
///     likely(!a) => !unlikely(a)
///     likely(a && b) => likely(a) && likely(b)
///     likely(a || b) => a || likely(b)
/// ```
///
/// 另請參閱函式 [`cold_path()`][cold_path()]，它可能更適合慣用的 Rust 程式碼。
///
/// # 範例
///
/// ```
/// #![feature(likely_unlikely)]
/// use core::hint::likely;
///
/// fn foo(x: i32) {
///     if likely(x > 0) {
///         println!("this branch is likely to be taken");
///     } else {
///         println!("this branch is unlikely to be taken");
///     }
///
///     match likely(x > 0) {
///         true => println!("this branch is likely to be taken"),
///         false => println!("this branch is unlikely to be taken"),
///     }
///
///     // Use outside of a branch condition may still influence a nearby branch
///     let cond = likely(x != 0);
///     if cond {
///         println!("this branch is likely to be taken");
///     }
/// }
/// ```
#[unstable(feature = "likely_unlikely", issue = "136873")]
#[inline(always)]
pub const fn likely(b: bool) -> bool {
    crate::intrinsics::likely(b)
}

/// 提示編譯器分支條件不太可能為 true。
/// 回傳傳入的值。
///
/// 可與 `if` 或布林 `match` 表達式一起使用。
///
/// 在分支條件之外使用時，可能仍會影響附近的分支，但可能不會有任何效果。
///
/// 也可以應用於表達式的部分，例如 `likely(a) && unlikely(b)`，或應用於
/// 複合表達式，例如 `unlikely(a && b)`。應用於複合表達式時，具有以下效果：
/// ```text
///     unlikely(!a) => !likely(a)
///     unlikely(a && b) => a && unlikely(b)
///     unlikely(a || b) => unlikely(a) || unlikely(b)
/// ```
///
/// 另請參閱函式 [`cold_path()`][cold_path()]，它可能更適合慣用的 Rust 程式碼。
///
/// # 範例
///
/// ```
/// #![feature(likely_unlikely)]
/// use core::hint::unlikely;
///
/// fn foo(x: i32) {
///     if unlikely(x > 0) {
///         println!("this branch is unlikely to be taken");
///     } else {
///         println!("this branch is likely to be taken");
///     }
///
///     match unlikely(x > 0) {
///         true => println!("this branch is unlikely to be taken"),
///         false => println!("this branch is likely to be taken"),
///     }
///
///     // Use outside of a branch condition may still influence a nearby branch
///     let cond = unlikely(x != 0);
///     if cond {
///         println!("this branch is likely to be taken");
///     }
/// }
/// ```
#[unstable(feature = "likely_unlikely", issue = "136873")]
#[inline(always)]
pub const fn unlikely(b: bool) -> bool {
    crate::intrinsics::unlikely(b)
}

/// 提示編譯器給定路徑是冷路徑，即不太可能被執行到。編譯器可能選擇
/// 以冷路徑為代價最佳化非冷路徑。
///
/// # 範例
///
/// ```
/// #![feature(cold_path)]
/// use core::hint::cold_path;
///
/// fn foo(x: &[i32]) {
///     if let Some(first) = x.get(0) {
///         // this is the fast path
///     } else {
///         // this path is unlikely
///         cold_path();
///     }
/// }
///
/// fn bar(x: i32) -> i32 {
///     match x {
///         1 => 10,
///         2 => 100,
///         3 => { cold_path(); 1000 }, // this branch is unlikely
///         _ => { cold_path(); 10000 }, // this is also unlikely
///     }
/// }
/// ```
#[unstable(feature = "cold_path", issue = "136873")]
#[inline(always)]
pub const fn cold_path() {
    crate::intrinsics::cold_path()
}

/// 根據 `condition` 的值回傳 `true_val` 或 `false_val`，
/// 並向編譯器提示 `condition` 不太可能被 CPU 的分支預測器正確預測。
///
/// 此方法在功能上等同於
/// ```ignore (this is just for illustrative purposes)
/// fn select_unpredictable<T>(b: bool, true_val: T, false_val: T) -> T {
///     if b { true_val } else { false_val }
/// }
/// ```
/// 但可能生成不同的組合語言。特別是在支援條件移動或選擇指令的平台上
/// （如 x86 的 `cmov` 或 ARM 的 `csel`），最佳化器可能使用這些指令
/// 來避免分支，若分支預測器難以預測 `condition`（例如在二分搜尋的實作中），
/// 這可以提升效能。
///
/// 但請注意，這種降級在任何平台上都不保證會發生，在嘗試撰寫加密常數時間
/// 程式碼時不應依賴它。也請注意，若 `condition` 是易於預測的，
/// 此降級可能*降低*效能。建議進行基準測試以判斷此函式是否有用。
///
/// # 範例
///
/// 將值均勻分配到兩個桶：
/// ```
/// use std::hash::BuildHasher;
/// use std::hint;
///
/// fn append<H: BuildHasher>(hasher: &H, v: i32, bucket_one: &mut Vec<i32>, bucket_two: &mut Vec<i32>) {
///     let hash = hasher.hash_one(&v);
///     let bucket = hint::select_unpredictable(hash % 2 == 0, bucket_one, bucket_two);
///     bucket.push(v);
/// }
/// # let hasher = std::collections::hash_map::RandomState::new();
/// # let mut bucket_one = Vec::new();
/// # let mut bucket_two = Vec::new();
/// # append(&hasher, 42, &mut bucket_one, &mut bucket_two);
/// # assert_eq!(bucket_one.len() + bucket_two.len(), 1);
/// ```
#[inline(always)]
#[stable(feature = "select_unpredictable", since = "1.88.0")]
#[rustc_const_unstable(feature = "const_select_unpredictable", issue = "145938")]
pub const fn select_unpredictable<T>(condition: bool, true_val: T, false_val: T) -> T
where
    T: [const] Destruct,
{
    // FIXME(https://github.com/rust-lang/unsafe-code-guidelines/issues/245):
    // Change this to use ManuallyDrop instead.
    let mut true_val = MaybeUninit::new(true_val);
    let mut false_val = MaybeUninit::new(false_val);

    struct DropOnPanic<T> {
        // Invariant: valid pointer and points to an initialized value that is not further used,
        // i.e. it can be dropped by this guard.
        inner: *mut T,
    }

    impl<T> Drop for DropOnPanic<T> {
        fn drop(&mut self) {
            // SAFETY: Must be guaranteed on construction of local type `DropOnPanic`.
            unsafe { self.inner.drop_in_place() }
        }
    }

    let true_ptr = true_val.as_mut_ptr();
    let false_ptr = false_val.as_mut_ptr();

    // SAFETY: The value that is not selected is dropped, and the selected one
    // is returned. This is necessary because the intrinsic doesn't drop the
    // value that is  not selected.
    unsafe {
        // Extract the selected value first, ensure it is dropped as well if dropping the unselected
        // value panics. We construct a temporary by-pointer guard around the selected value while
        // dropping the unselected value. Arguments overlap here, so we can not use mutable
        // reference for these arguments.
        let guard = crate::intrinsics::select_unpredictable(condition, true_ptr, false_ptr);
        let drop = crate::intrinsics::select_unpredictable(condition, false_ptr, true_ptr);

        // SAFETY: both pointers are well-aligned and point to initialized values inside a
        // `MaybeUninit` each. In both possible values for `condition` the pointer `guard` and
        // `drop` do not alias (even though the two argument pairs we have selected from did alias
        // each other).
        let guard = DropOnPanic { inner: guard };
        drop.drop_in_place();
        crate::mem::forget(guard);

        // Note that it is important to use the values here. Reading from the pointer we got makes
        // LLVM forget the !unpredictable annotation sometimes (in tests, integer sized values in
        // particular seemed to confuse it, also observed in llvm/llvm-project #82340).
        crate::intrinsics::select_unpredictable(condition, true_val, false_val).assume_init()
    }
}

/// 記憶體預取操作的預期時間局部性。
///
/// 局部性表示預取的資料很快被重複使用的可能性，
/// 以及應將其帶入哪個快取層級。
///
/// 局部性只是一個提示，在某些目標或硬體上可能被忽略。
///
/// 與 [`prefetch_read`][prefetch_read] 和 [`prefetch_write`][prefetch_write] 等函式一起使用。
///
/// [`prefetch_read`]: crate::hint::prefetch_read
/// [`prefetch_write`]: crate::hint::prefetch_write
#[unstable(feature = "hint_prefetch", issue = "146941")]
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locality {
    /// 資料預期最終會被重複使用。
    ///
    /// 通常預取到 L3 快取（若 CPU 支援）。
    L3,
    /// 資料預期在不久的將來被重複使用。
    ///
    /// 通常預取到 L2 快取。
    L2,
    /// 資料預期很快就會被重複使用。
    ///
    /// 通常預取到 L1 快取。
    L1,
}

impl Locality {
    /// Convert to the constant that LLVM associates with a locality.
    const fn to_llvm(self) -> i32 {
        match self {
            Self::L3 => 1,
            Self::L2 => 2,
            Self::L1 => 3,
        }
    }
}

/// 預取包含 `ptr` 的快取行以供未來讀取。
///
/// 策略性地放置預取可以在資料即將被存取時減少快取未命中的延遲，
/// 但也可能增加頻寬使用或驅逐其他快取行。
///
/// 預取是一個*提示*，在某些目標或硬體上可能被忽略。
///
/// 允許傳遞懸空或無效的指標：記憶體實際上不會被解參考，也不會引發錯誤。
///
/// # 範例
///
/// ```
/// #![feature(hint_prefetch)]
/// use std::hint::{Locality, prefetch_read};
/// use std::mem::size_of_val;
///
/// // Prefetch all of `slice` into the L1 cache.
/// fn prefetch_slice<T>(slice: &[T]) {
///     // On most systems the cache line size is 64 bytes.
///     for offset in (0..size_of_val(slice)).step_by(64) {
///         prefetch_read(slice.as_ptr().wrapping_add(offset), Locality::L1);
///     }
/// }
/// ```
#[inline(always)]
#[unstable(feature = "hint_prefetch", issue = "146941")]
pub const fn prefetch_read<T>(ptr: *const T, locality: Locality) {
    match locality {
        Locality::L3 => intrinsics::prefetch_read_data::<T, { Locality::L3.to_llvm() }>(ptr),
        Locality::L2 => intrinsics::prefetch_read_data::<T, { Locality::L2.to_llvm() }>(ptr),
        Locality::L1 => intrinsics::prefetch_read_data::<T, { Locality::L1.to_llvm() }>(ptr),
    }
}

/// 預取包含 `ptr` 的快取行以供單次未來讀取，但嘗試避免污染快取。
///
/// 策略性地放置預取可以在資料即將被存取時減少快取未命中的延遲，
/// 但也可能增加頻寬使用或驅逐其他快取行。
///
/// 預取是一個*提示*，在某些目標或硬體上可能被忽略。
///
/// 允許傳遞懸空或無效的指標：記憶體實際上不會被解參考，也不會引發錯誤。
#[inline(always)]
#[unstable(feature = "hint_prefetch", issue = "146941")]
pub const fn prefetch_read_non_temporal<T>(ptr: *const T, locality: Locality) {
    // The LLVM intrinsic does not currently support specifying the locality.
    let _ = locality;
    intrinsics::prefetch_read_data::<T, 0>(ptr)
}

/// 預取包含 `ptr` 的快取行以供未來寫入。
///
/// 策略性地放置預取可以在資料即將被存取時減少快取未命中的延遲，
/// 但也可能增加頻寬使用或驅逐其他快取行。
///
/// 預取是一個*提示*，在某些目標或硬體上可能被忽略。
///
/// 允許傳遞懸空或無效的指標：記憶體實際上不會被解參考，也不會引發錯誤。
#[inline(always)]
#[unstable(feature = "hint_prefetch", issue = "146941")]
pub const fn prefetch_write<T>(ptr: *mut T, locality: Locality) {
    match locality {
        Locality::L3 => intrinsics::prefetch_write_data::<T, { Locality::L3.to_llvm() }>(ptr),
        Locality::L2 => intrinsics::prefetch_write_data::<T, { Locality::L2.to_llvm() }>(ptr),
        Locality::L1 => intrinsics::prefetch_write_data::<T, { Locality::L1.to_llvm() }>(ptr),
    }
}

/// 預取包含 `ptr` 的快取行以供單次未來寫入，但嘗試避免污染快取。
///
/// 策略性地放置預取可以在資料即將被存取時減少快取未命中的延遲，
/// 但也可能增加頻寬使用或驅逐其他快取行。
///
/// 預取是一個*提示*，在某些目標或硬體上可能被忽略。
///
/// 允許傳遞懸空或無效的指標：記憶體實際上不會被解參考，也不會引發錯誤。
#[inline(always)]
#[unstable(feature = "hint_prefetch", issue = "146941")]
pub const fn prefetch_write_non_temporal<T>(ptr: *const T, locality: Locality) {
    // The LLVM intrinsic does not currently support specifying the locality.
    let _ = locality;
    intrinsics::prefetch_write_data::<T, 0>(ptr)
}

/// 預取包含 `ptr` 的快取行到指令快取以供未來讀取。
///
/// 策略性地放置預取可以在指令即將被存取時減少快取未命中的延遲，
/// 但也可能增加頻寬使用或驅逐其他快取行。
///
/// 預取是一個*提示*，在某些目標或硬體上可能被忽略。
///
/// 允許傳遞懸空或無效的指標：記憶體實際上不會被解參考，也不會引發錯誤。
#[inline(always)]
#[unstable(feature = "hint_prefetch", issue = "146941")]
pub const fn prefetch_read_instruction<T>(ptr: *const T, locality: Locality) {
    match locality {
        Locality::L3 => intrinsics::prefetch_read_instruction::<T, { Locality::L3.to_llvm() }>(ptr),
        Locality::L2 => intrinsics::prefetch_read_instruction::<T, { Locality::L2.to_llvm() }>(ptr),
        Locality::L1 => intrinsics::prefetch_read_instruction::<T, { Locality::L1.to_llvm() }>(ptr),
    }
}
