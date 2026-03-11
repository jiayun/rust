use crate::pin::Pin;

/// 協程恢復執行的結果。
///
/// 此列舉由 `Coroutine::resume` 方法回傳，表示協程可能的回傳值。
/// 目前對應到暫停點（`Yielded`）或終止點（`Complete`）。
#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Debug, Hash)]
#[lang = "coroutine_state"]
#[unstable(feature = "coroutine_trait", issue = "43122")]
pub enum CoroutineState<Y, R> {
    /// 協程已帶值暫停。
    ///
    /// 此狀態表示協程已被暫停，通常對應到 `yield` 陳述式。
    /// 此變體所提供的值對應傳遞給 `yield` 的表達式，
    /// 允許協程在每次產出時提供一個值。
    Yielded(Y),

    /// 協程已帶回傳值完成。
    ///
    /// 此狀態表示協程已以所提供的值結束執行。一旦協程回傳
    /// `Complete`，再次呼叫 `resume` 即為程式設計錯誤。
    Complete(R),
}

/// 內建協程型別所實作的特徵。
///
/// 協程目前是 Rust 的實驗性語言功能。在 [RFC 2033] 中新增後，
/// 協程目前主要作為 async/await 語法的構建塊，但未來可能也會
/// 擴展為提供迭代器和其他原語的人體工學定義方式。
///
/// 協程的語法和語意尚不穩定，需要進一步的 RFC 才能穩定化。
/// 不過，目前其語法類似閉包：
///
/// ```rust
/// #![feature(coroutines)]
/// #![feature(coroutine_trait)]
/// #![feature(stmt_expr_attributes)]
///
/// use std::ops::{Coroutine, CoroutineState};
/// use std::pin::Pin;
///
/// fn main() {
///     let mut coroutine = #[coroutine] || {
///         yield 1;
///         "foo"
///     };
///
///     match Pin::new(&mut coroutine).resume(()) {
///         CoroutineState::Yielded(1) => {}
///         _ => panic!("unexpected return from resume"),
///     }
///     match Pin::new(&mut coroutine).resume(()) {
///         CoroutineState::Complete("foo") => {}
///         _ => panic!("unexpected return from resume"),
///     }
/// }
/// ```
///
/// 更多協程的文件可在[不穩定書籍][unstable book]中找到。
///
/// [RFC 2033]: https://github.com/rust-lang/rfcs/pull/2033
/// [unstable book]: ../../unstable-book/language-features/coroutines.html
#[lang = "coroutine"]
#[unstable(feature = "coroutine_trait", issue = "43122")]
#[fundamental]
#[must_use = "coroutines are lazy and do nothing unless resumed"]
pub trait Coroutine<R = ()> {
    /// 此協程產出的值的型別。
    ///
    /// 此關聯型別對應到 `yield` 表達式以及每次協程產出時
    /// 所允許回傳的值。例如，作為協程的迭代器可能將此型別
    /// 設為 `T`，即被迭代的型別。
    #[lang = "coroutine_yield"]
    type Yield;

    /// 此協程回傳的值的型別。
    ///
    /// 這對應到協程以 `return` 陳述式或隱式地作為協程字面量
    /// 最後表達式回傳的型別。例如，future 可能將此設為
    /// `Result<T, E>`，表示已完成的 future。
    #[lang = "coroutine_return"]
    type Return;

    /// 恢復此協程的執行。
    ///
    /// 此函式將恢復協程的執行，若尚未開始則啟動執行。此呼叫將
    /// 從協程的最後暫停點繼續執行，從最新的 `yield` 處恢復。
    /// 協程將持續執行，直到它產出或回傳為止，屆時此函式將回傳。
    ///
    /// # 回傳值
    ///
    /// 此函式回傳的 `CoroutineState` 列舉表示回傳時協程的狀態。
    /// 若回傳 `Yielded` 變體，表示協程已到達暫停點，並且有一個值
    /// 被產出。處於此狀態的協程可在稍後恢復執行。
    ///
    /// 若回傳 `Complete`，表示協程已以所提供的值完全結束執行。
    /// 再次恢復協程是無效的。
    ///
    /// # Panics
    ///
    /// 若在先前已回傳 `Complete` 變體後再次呼叫此函式，可能會發生 panic。
    /// 雖然語言中的協程字面量保證在 `Complete` 後恢復時會 panic，
    /// 但並非所有 `Coroutine` 特徵的實作都有此保證。
    #[lang = "coroutine_resume"]
    fn resume(self: Pin<&mut Self>, arg: R) -> CoroutineState<Self::Yield, Self::Return>;
}

#[unstable(feature = "coroutine_trait", issue = "43122")]
impl<G: ?Sized + Coroutine<R>, R> Coroutine<R> for Pin<&mut G> {
    type Yield = G::Yield;
    type Return = G::Return;

    fn resume(mut self: Pin<&mut Self>, arg: R) -> CoroutineState<Self::Yield, Self::Return> {
        G::resume((*self).as_mut(), arg)
    }
}

#[unstable(feature = "coroutine_trait", issue = "43122")]
impl<G: ?Sized + Coroutine<R> + Unpin, R> Coroutine<R> for &mut G {
    type Yield = G::Yield;
    type Return = G::Return;

    fn resume(mut self: Pin<&mut Self>, arg: R) -> CoroutineState<Self::Yield, Self::Return> {
        G::resume(Pin::new(&mut *self), arg)
    }
}
