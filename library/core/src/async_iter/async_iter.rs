use crate::ops::DerefMut;
use crate::pin::Pin;
use crate::task::{Context, Poll};

/// 處理非同步迭代器的特徵。
///
/// 這是主要的非同步迭代器特徵。有關非同步迭代器概念的更多資訊，
/// 請參閱[模組層級文件][module-level documentation]。特別是，你可能想了解
/// 如何[實作 `AsyncIterator`][impl]。
///
/// [module-level documentation]: index.html
/// [impl]: index.html#implementing-async-iterator
#[unstable(feature = "async_iterator", issue = "79024")]
#[must_use = "async iterators do nothing unless polled"]
#[doc(alias = "Stream")]
#[lang = "async_iterator"]
pub trait AsyncIterator {
    /// 非同步迭代器產生的項目型別。
    type Item;

    /// 嘗試取出此非同步迭代器的下一個值，若值尚未可用則為當前任務登記喚醒，
    /// 若非同步迭代器已耗盡則回傳 `None`。
    ///
    /// # 回傳值
    ///
    /// 有幾種可能的回傳值，各自表示不同的非同步迭代器狀態：
    ///
    /// - `Poll::Pending` 表示此非同步迭代器的下一個值尚未就緒。
    ///   實作應確保當下一個值可能就緒時，當前任務將被通知。
    ///
    /// - `Poll::Ready(Some(val))` 表示非同步迭代器已成功產生值 `val`，
    ///   並可能在後續的 `poll_next` 呼叫中產生更多值。
    ///
    /// - `Poll::Ready(None)` 表示非同步迭代器已終止，不應再次呼叫 `poll_next`。
    ///
    /// # Panics
    ///
    /// 一旦非同步迭代器完成（從 `poll_next` 回傳 `Ready(None)`），再次呼叫其
    /// `poll_next` 方法可能會 panic、永久阻塞或導致其他問題；`AsyncIterator` 特徵
    /// 對此類呼叫的效果沒有任何要求。但是，由於 `poll_next` 方法未標記為 `unsafe`，
    /// Rust 的常規規則適用：呼叫絕不能導致未定義行為（記憶體損壞、不正確使用
    /// `unsafe` 函式等），無論非同步迭代器的狀態如何。
    #[lang = "async_iterator_poll_next"]
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;

    /// 回傳非同步迭代器剩餘長度的界限。
    ///
    /// 具體而言，`size_hint()` 回傳一個元組，其中第一個元素為下界，第二個元素為上界。
    ///
    /// 回傳元組的第二個部分是 <code>[Option]<[usize]></code>。
    /// 此處的 [`None`] 表示沒有已知的上界，或上界大於 [`usize`]。
    ///
    /// # 實作注意事項
    ///
    /// 不強制要求非同步迭代器實作產生所宣告數量的元素。有缺陷的非同步迭代器可能
    /// 產生少於下界或多於上界的元素。
    ///
    /// `size_hint()` 主要用於最佳化目的，例如為非同步迭代器的元素預留空間，
    /// 但不得被信賴用於例如在 unsafe 程式碼中省略邊界檢查。`size_hint()` 的錯誤
    /// 實作不應導致記憶體安全性違規。
    ///
    /// 話雖如此，實作應提供正確的估計，否則會違反特徵的協定。
    ///
    /// 預設實作回傳 <code>(0, [None])</code>，對任何非同步迭代器都是正確的。
    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, None)
    }
}

#[unstable(feature = "async_iterator", issue = "79024")]
impl<S: ?Sized + AsyncIterator + Unpin> AsyncIterator for &mut S {
    type Item = S::Item;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        S::poll_next(Pin::new(&mut **self), cx)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (**self).size_hint()
    }
}

#[unstable(feature = "async_iterator", issue = "79024")]
impl<P> AsyncIterator for Pin<P>
where
    P: DerefMut,
    P::Target: AsyncIterator,
{
    type Item = <P::Target as AsyncIterator>::Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        <P::Target as AsyncIterator>::poll_next(self.as_deref_mut(), cx)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (**self).size_hint()
    }
}

#[unstable(feature = "async_gen_internals", issue = "none")]
impl<T> Poll<Option<T>> {
    /// 內部去語法糖的輔助函式 —— 產生 `Ready(Some(t))`，
    /// 對應非同步迭代器產生一個值。
    #[doc(hidden)]
    #[unstable(feature = "async_gen_internals", issue = "none")]
    #[lang = "AsyncGenReady"]
    pub fn async_gen_ready(t: T) -> Self {
        Poll::Ready(Some(t))
    }

    /// 內部去語法糖的輔助常數 —— 產生 `Pending`，
    /// 對應非同步迭代器在 `.await` 上等待。
    #[doc(hidden)]
    #[unstable(feature = "async_gen_internals", issue = "none")]
    #[lang = "AsyncGenPending"]
    // FIXME(gen_blocks): This probably could be deduplicated.
    pub const PENDING: Self = Poll::Pending;

    /// 內部去語法糖的輔助常數 —— 產生 `Ready(None)`，
    /// 對應非同步迭代器完成其迭代。
    #[doc(hidden)]
    #[unstable(feature = "async_gen_internals", issue = "none")]
    #[lang = "AsyncGenFinished"]
    pub const FINISHED: Self = Poll::Ready(None);
}

/// 將某物轉換為非同步迭代器
#[unstable(feature = "async_iterator", issue = "79024")]
pub trait IntoAsyncIterator {
    /// 迭代器產生的項目型別
    type Item;
    /// 結果迭代器的型別
    type IntoAsyncIter: AsyncIterator<Item = Self::Item>;

    /// 將 `self` 轉換為非同步迭代器
    #[lang = "into_async_iter_into_iter"]
    fn into_async_iter(self) -> Self::IntoAsyncIter;
}

#[unstable(feature = "async_iterator", issue = "79024")]
impl<I: AsyncIterator> IntoAsyncIterator for I {
    type Item = I::Item;
    type IntoAsyncIter = I;

    fn into_async_iter(self) -> Self::IntoAsyncIter {
        self
    }
}
