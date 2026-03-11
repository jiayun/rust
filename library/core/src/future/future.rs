#![stable(feature = "futures_api", since = "1.36.0")]

use crate::ops;
use crate::pin::Pin;
use crate::task::{Context, Poll};

/// Future 代表一個非同步計算，通常透過 [`async`][async關鍵字] 取得。
///
/// Future 是一個可能尚未完成計算的值。這種「非同步值」讓執行緒在等待值變為
/// 可用時，能夠繼續執行有用的工作。
///
/// # `poll` 方法
///
/// Future 的核心方法 `poll`，*嘗試*將 future 解析為最終值。若值尚未就緒，此方法不會
/// 阻塞。取而代之，當可以再次 `poll` 以取得進一步進展時，當前任務會被排程喚醒。
/// 傳遞給 `poll` 方法的 `context` 可提供一個 [`Waker`]，用於喚醒當前任務的控制代碼。
///
/// 使用 future 時，通常不會直接呼叫 `poll`，而是對值使用 `.await`。
///
/// [async關鍵字]: ../../std/keyword.async.html
/// [`Waker`]: crate::task::Waker
#[doc(notable_trait)]
#[doc(search_unbox)]
#[must_use = "futures do nothing unless you `.await` or poll them"]
#[stable(feature = "futures_api", since = "1.36.0")]
#[lang = "future_trait"]
#[diagnostic::on_unimplemented(
    label = "`{Self}` is not a future",
    message = "`{Self}` is not a future"
)]
pub trait Future {
    /// 完成時產生的值的型別。
    #[stable(feature = "futures_api", since = "1.36.0")]
    #[lang = "future_output"]
    type Output;

    /// 嘗試將 future 解析為最終值，若值尚未可用則為當前任務登記喚醒。
    ///
    /// # 回傳值
    ///
    /// 此函式回傳：
    ///
    /// - [`Poll::Pending`] 若 future 尚未就緒
    /// - [`Poll::Ready(val)`][Poll::Ready] 包含此 future 的結果 `val`，若其成功完成。
    ///
    /// 一旦 future 完成，呼叫端不應再次 `poll` 它。
    ///
    /// 當 future 尚未就緒時，`poll` 回傳 `Poll::Pending` 並儲存從當前 [`Context`] 複製
    /// 的 [`Waker`] 克隆。當 future 可以繼續進展時，此 [`Waker`] 隨即被喚醒。
    /// 例如，等待 socket 變為可讀的 future 會對 [`Waker`] 呼叫 `.clone()` 並儲存它。
    /// 當其他地方收到表示 socket 可讀的訊號時，[`Waker::wake`] 被呼叫，socket future
    /// 的任務被喚醒。一旦任務被喚醒，它應嘗試再次 `poll` 這個 future，這可能會
    /// 也可能不會產生最終值。
    ///
    /// 請注意，在多次呼叫 `poll` 時，只有從最近一次呼叫傳入的 [`Context`] 中的
    /// [`Waker`] 應被排程以接收喚醒。
    ///
    /// # 執行期特性
    ///
    /// Future 本身是*惰性的*；它們必須被*主動地* `poll` 才能使底層計算取得進展，
    /// 這意味著每次當前任務被喚醒時，它應主動重新 `poll` 其仍關注的待處理 future。
    ///
    /// 話雖如此，某些 Future 可能代表正在另一個任務中計算的值。在這種情況下，
    /// future 的底層計算只是作為該其他任務所計算值的導管，該任務將獨立於 Future
    /// 繼續進行。這類 Future 通常在向非同步執行期派生新任務時取得。
    ///
    /// `poll` 函式不應在緊密迴圈中反覆呼叫 —— 相反地，只應在 future 表示已準備好
    /// 取得進展時呼叫（透過呼叫 `wake()`）。若你熟悉 Unix 上的 `poll(2)` 或
    /// `select(2)` 系統呼叫，值得注意的是 future 通常*不會*遭遇「所有喚醒必須
    /// poll 所有事件」的同樣問題；它們更像是 `epoll(4)`。
    ///
    /// `poll` 的實作應力求快速回傳，且不應阻塞。快速回傳可防止不必要地阻塞
    /// 執行緒或事件迴圈。若事先已知對 `poll` 的呼叫可能需要一段時間，工作應
    /// 轉移到執行緒池（或類似機制），以確保 `poll` 能快速回傳。
    ///
    /// # Panics
    ///
    /// 一旦 future 完成（從 `poll` 回傳 `Ready`），再次呼叫其 `poll` 方法可能會
    /// panic、永久阻塞或導致其他問題；`Future` 特徵對此類呼叫的效果沒有任何要求。
    /// 但是，由於 `poll` 方法未標記為 `unsafe`，Rust 的常規規則適用：呼叫絕不能
    /// 導致未定義行為（記憶體損壞、不正確使用 `unsafe` 函式等），無論 future
    /// 的狀態如何。
    ///
    /// [`Poll::Ready(val)`]: Poll::Ready
    /// [`Waker`]: crate::task::Waker
    /// [`Waker::wake`]: crate::task::Waker::wake
    #[lang = "poll"]
    #[stable(feature = "futures_api", since = "1.36.0")]
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

#[stable(feature = "futures_api", since = "1.36.0")]
impl<F: ?Sized + Future + Unpin> Future for &mut F {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        F::poll(Pin::new(&mut **self), cx)
    }
}

#[stable(feature = "futures_api", since = "1.36.0")]
impl<P> Future for Pin<P>
where
    P: ops::DerefMut<Target: Future>,
{
    type Output = <<P as ops::Deref>::Target as Future>::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        <P::Target as Future>::poll(self.as_deref_mut(), cx)
    }
}
