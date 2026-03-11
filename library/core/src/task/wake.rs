#![stable(feature = "futures_api", since = "1.36.0")]

use crate::any::Any;
use crate::marker::PhantomData;
use crate::mem::{ManuallyDrop, transmute};
use crate::panic::AssertUnwindSafe;
use crate::{fmt, ptr};

/// `RawWaker` 允許任務執行器的實作者建立 [`Waker`] 或 [`LocalWaker`]，
/// 提供自定義的喚醒行為。
///
/// 它由一個資料指標和一個[虛擬函式指標表（vtable）][vtable]組成，
/// 用於自定義 `RawWaker` 的行為。
///
/// 使用 `RawWaker` 是不安全的。
/// 實作 [`Wake`] 特徵是需要記憶體分配的安全替代方案。
///
/// [vtable]: https://en.wikipedia.org/wiki/Virtual_method_table
/// [`Wake`]: ../../alloc/task/trait.Wake.html
#[derive(PartialEq, Debug)]
#[stable(feature = "futures_api", since = "1.36.0")]
pub struct RawWaker {
    /// 資料指標，可用於儲存執行器所需的任意資料。例如，這可以是與任務
    /// 關聯的 `Arc` 的型別抹除指標。
    /// 此欄位的值將作為第一個參數傳遞給 vtable 中的所有函式。
    data: *const (),
    /// 虛擬函式指標表，用於自定義此 waker 的行為。
    vtable: &'static RawWakerVTable,
}

impl RawWaker {
    /// 從提供的 `data` 指標和 `vtable` 建立新的 `RawWaker`。
    ///
    /// `data` 指標可用於儲存執行器所需的任意資料。例如，這可以是與任務關聯的
    /// `Arc` 的型別抹除指標。此指標的值將作為第一個參數傳遞給 `vtable` 中的所有函式。
    ///
    /// 重要的是，`data` 指標在用於建構 [`Waker`] 時必須指向執行緒安全的型別，
    /// 例如 `Arc<T: Send + Sync>`。建構 [`LocalWaker`] 時此限制解除，
    /// 允許使用未實作 <code>[Send] + [Sync]</code> 的型別，如 `Rc<T>`。
    ///
    /// `vtable` 自定義從 `RawWaker` 建立的 `Waker` 的行為。對於 `Waker` 上的每個
    /// 操作，底層 `RawWaker` 的 `vtable` 中的相應函式將被呼叫。
    #[inline]
    #[rustc_promotable]
    #[stable(feature = "futures_api", since = "1.36.0")]
    #[rustc_const_stable(feature = "futures_api", since = "1.36.0")]
    #[must_use]
    pub const fn new(data: *const (), vtable: &'static RawWakerVTable) -> RawWaker {
        RawWaker { data, vtable }
    }

    #[stable(feature = "noop_waker", since = "1.85.0")]
    const NOOP: RawWaker = {
        const VTABLE: RawWakerVTable = RawWakerVTable::new(
            // Cloning just returns a new no-op raw waker
            |_| RawWaker::NOOP,
            // `wake` does nothing
            |_| {},
            // `wake_by_ref` does nothing
            |_| {},
            // Dropping does nothing as we don't allocate anything
            |_| {},
        );
        RawWaker::new(ptr::null(), &VTABLE)
    };
}

/// 指定 [`RawWaker`] 行為的虛擬函式指標表（vtable）。
///
/// 傳遞給 vtable 內所有函式的指標是來自外圍 [`RawWaker`] 物件的 `data` 指標。
///
/// 此結構體內的函式只打算從 [`RawWaker`] 實作內部，以正確建構的 [`RawWaker`]
/// 物件的 `data` 指標呼叫。使用任何其他 `data` 指標呼叫其中任一函式將導致未定義行為。
///
/// 請注意，雖然此型別實作了 `PartialEq`，但比較函式指標（以及比較像這樣包含
/// 函式指標的結構體）是不可靠的：指向同一函式的指標可能比較為不相等
/// （因為函式可能在多個程式碼生成單元中重複），而指向*不同*函式的指標可能
/// 比較為相等（因為相同的函式可能在程式碼生成單元內被去重複）。
///
/// # 執行緒安全性
/// 若 [`RawWaker`] 將用於建構 [`Waker`]，則這些函式必須全部是執行緒安全的
/// （即使 [`RawWaker`] 是 <code>\![Send] + \![Sync]</code>）。這是因為 [`Waker`]
/// 是 <code>[Send] + [Sync]</code>，可能會被移動到任意執行緒或透過 `&` 參考調用。
/// 例如，這意味著如果 `clone` 和 `drop` 函式管理參考計數，它們必須以原子方式進行。
///
/// 然而，若 [`RawWaker`] 將用於建構 [`LocalWaker`]，則這些函式不需要是執行緒安全的。
/// 這意味著 <code>\![Send] + \![Sync]</code> 的資料可以儲存在資料指標中，且參考計數
/// 不需要任何原子同步。這是因為 [`LocalWaker`] 本身不是執行緒安全的，因此無法
/// 跨執行緒傳送。
#[stable(feature = "futures_api", since = "1.36.0")]
#[allow(unpredictable_function_pointer_comparisons)]
#[derive(PartialEq, Copy, Clone, Debug)]
pub struct RawWakerVTable {
    /// 當 [`RawWaker`] 被克隆時將呼叫此函式，例如當儲存 [`RawWaker`] 的
    /// [`Waker`] 被克隆時。
    ///
    /// 此函式的實作必須保留此 [`RawWaker`] 額外實例及相關任務所需的所有資源。
    /// 在結果 [`RawWaker`] 上呼叫 `wake` 應喚醒與原始 [`RawWaker`] 所會喚醒的
    /// 相同任務。
    clone: unsafe fn(*const ()) -> RawWaker,

    /// 當在 [`Waker`] 上呼叫 `wake` 時將呼叫此函式。
    /// 它必須喚醒與此 [`RawWaker`] 關聯的任務。
    ///
    /// 此函式的實作必須確保釋放與此 [`RawWaker`] 實例及相關任務關聯的所有資源。
    wake: unsafe fn(*const ()),

    /// 當在 [`Waker`] 上呼叫 `wake_by_ref` 時將呼叫此函式。
    /// 它必須喚醒與此 [`RawWaker`] 關聯的任務。
    ///
    /// 此函式類似於 `wake`，但不得消耗提供的資料指標。
    wake_by_ref: unsafe fn(*const ()),

    /// 當 [`Waker`] 被丟棄時將呼叫此函式。
    ///
    /// 此函式的實作必須確保釋放與此 [`RawWaker`] 實例及相關任務關聯的所有資源。
    drop: unsafe fn(*const ()),
}

impl RawWakerVTable {
    /// 從提供的 `clone`、`wake`、`wake_by_ref` 和 `drop` 函式建立新的 `RawWakerVTable`。
    ///
    /// 若 [`RawWaker`] 將用於建構 [`Waker`]，則這些函式必須全部是執行緒安全的
    /// （即使 [`RawWaker`] 是 <code>\![Send] + \![Sync]</code>）。這是因為 [`Waker`]
    /// 是 <code>[Send] + [Sync]</code>，可能會被移動到任意執行緒或透過 `&` 參考調用。
    /// 例如，這意味著如果 `clone` 和 `drop` 函式管理參考計數，它們必須以原子方式進行。
    ///
    /// 然而，若 [`RawWaker`] 將用於建構 [`LocalWaker`]，則這些函式不需要是執行緒安全的。
    /// 這意味著 <code>\![Send] + \![Sync]</code> 的資料可以儲存在資料指標中，且參考計數
    /// 不需要任何原子同步。這是因為 [`LocalWaker`] 本身不是執行緒安全的，因此無法
    /// 跨執行緒傳送。
    /// # `clone`
    ///
    /// 當 [`RawWaker`] 被克隆時將呼叫此函式，例如當儲存 [`RawWaker`] 的
    /// [`Waker`]/[`LocalWaker`] 被克隆時。
    ///
    /// 此函式的實作必須保留此 [`RawWaker`] 額外實例及相關任務所需的所有資源。
    /// 在結果 [`RawWaker`] 上呼叫 `wake` 應喚醒與原始 [`RawWaker`] 所會喚醒的相同任務。
    ///
    /// # `wake`
    ///
    /// 當在 [`Waker`] 上呼叫 `wake` 時將呼叫此函式。
    /// 它必須喚醒與此 [`RawWaker`] 關聯的任務。
    ///
    /// 此函式的實作必須確保釋放與此 [`RawWaker`] 實例及相關任務關聯的所有資源。
    ///
    /// # `wake_by_ref`
    ///
    /// 當在 [`Waker`] 上呼叫 `wake_by_ref` 時將呼叫此函式。
    /// 它必須喚醒與此 [`RawWaker`] 關聯的任務。
    ///
    /// 此函式類似於 `wake`，但不得消耗提供的資料指標。
    ///
    /// # `drop`
    ///
    /// 當 [`Waker`]/[`LocalWaker`] 被丟棄時將呼叫此函式。
    ///
    /// 此函式的實作必須確保釋放與此 [`RawWaker`] 實例及相關任務關聯的所有資源。
    #[rustc_promotable]
    #[stable(feature = "futures_api", since = "1.36.0")]
    #[rustc_const_stable(feature = "futures_api", since = "1.36.0")]
    pub const fn new(
        clone: unsafe fn(*const ()) -> RawWaker,
        wake: unsafe fn(*const ()),
        wake_by_ref: unsafe fn(*const ()),
        drop: unsafe fn(*const ()),
    ) -> Self {
        Self { clone, wake, wake_by_ref, drop }
    }
}

#[derive(Debug)]
enum ExtData<'a> {
    Some(&'a mut dyn Any),
    None(()),
}

/// 非同步任務的上下文。
///
/// 目前，`Context` 僅用於提供對 [`&Waker`](Waker) 的存取，
/// 可用於喚醒當前任務。
#[stable(feature = "futures_api", since = "1.36.0")]
#[lang = "Context"]
pub struct Context<'a> {
    waker: &'a Waker,
    local_waker: &'a LocalWaker,
    ext: AssertUnwindSafe<ExtData<'a>>,
    // Ensure we future-proof against variance changes by forcing
    // the lifetime to be invariant (argument-position lifetimes
    // are contravariant while return-position lifetimes are
    // covariant).
    _marker: PhantomData<fn(&'a ()) -> &'a ()>,
    // Ensure `Context` is `!Send` and `!Sync` in order to allow
    // for future `!Send` and / or `!Sync` fields.
    _marker2: PhantomData<*mut ()>,
}

impl<'a> Context<'a> {
    /// 從 [`&Waker`](Waker) 建立新的 `Context`。
    #[stable(feature = "futures_api", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_waker", since = "1.82.0")]
    #[must_use]
    #[inline]
    pub const fn from_waker(waker: &'a Waker) -> Self {
        ContextBuilder::from_waker(waker).build()
    }

    /// 回傳當前任務的 [`Waker`] 的參考。
    #[inline]
    #[must_use]
    #[stable(feature = "futures_api", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_waker", since = "1.82.0")]
    pub const fn waker(&self) -> &'a Waker {
        &self.waker
    }

    /// 回傳當前任務的 [`LocalWaker`] 的參考。
    #[inline]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub const fn local_waker(&self) -> &'a LocalWaker {
        &self.local_waker
    }

    /// 回傳當前任務的擴充資料的參考。
    #[inline]
    #[unstable(feature = "context_ext", issue = "123392")]
    pub const fn ext(&mut self) -> &mut dyn Any {
        // FIXME: this field makes Context extra-weird about unwind safety
        // can we justify AssertUnwindSafe if we stabilize this? do we care?
        match &mut self.ext.0 {
            ExtData::Some(data) => *data,
            ExtData::None(unit) => unit,
        }
    }
}

#[stable(feature = "futures_api", since = "1.36.0")]
impl fmt::Debug for Context<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Context").field("waker", &self.waker).finish()
    }
}

/// 用於建構支援 `LocalWaker` 的 `Context` 實例的建構器。
///
/// # 範例
/// ```
/// #![feature(local_waker)]
/// use std::task::{ContextBuilder, LocalWaker, Waker, Poll};
/// use std::future::Future;
///
/// let local_waker = LocalWaker::noop();
/// let waker = Waker::noop();
///
/// let mut cx = ContextBuilder::from_waker(&waker)
///     .local_waker(&local_waker)
///     .build();
///
/// let mut future = std::pin::pin!(async { 20 });
/// let poll = future.as_mut().poll(&mut cx);
/// assert_eq!(poll, Poll::Ready(20));
///
/// ```
#[unstable(feature = "local_waker", issue = "118959")]
#[derive(Debug)]
pub struct ContextBuilder<'a> {
    waker: &'a Waker,
    local_waker: &'a LocalWaker,
    ext: ExtData<'a>,
    // Ensure we future-proof against variance changes by forcing
    // the lifetime to be invariant (argument-position lifetimes
    // are contravariant while return-position lifetimes are
    // covariant).
    _marker: PhantomData<fn(&'a ()) -> &'a ()>,
    // Ensure `Context` is `!Send` and `!Sync` in order to allow
    // for future `!Send` and / or `!Sync` fields.
    _marker2: PhantomData<*mut ()>,
}

impl<'a> ContextBuilder<'a> {
    /// 從 Waker 建立 ContextBuilder。
    #[inline]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub const fn from_waker(waker: &'a Waker) -> Self {
        // SAFETY: LocalWaker is just Waker without thread safety
        let local_waker = unsafe { transmute(waker) };
        Self {
            waker,
            local_waker,
            ext: ExtData::None(()),
            _marker: PhantomData,
            _marker2: PhantomData,
        }
    }

    /// 從現有的 Context 建立 ContextBuilder。
    #[inline]
    #[unstable(feature = "context_ext", issue = "123392")]
    pub const fn from(cx: &'a mut Context<'_>) -> Self {
        let ext = match &mut cx.ext.0 {
            ExtData::Some(ext) => ExtData::Some(*ext),
            ExtData::None(()) => ExtData::None(()),
        };
        Self {
            waker: cx.waker,
            local_waker: cx.local_waker,
            ext,
            _marker: PhantomData,
            _marker2: PhantomData,
        }
    }

    /// 設定 `Context` 上的 waker 值。
    #[inline]
    #[unstable(feature = "context_ext", issue = "123392")]
    pub const fn waker(self, waker: &'a Waker) -> Self {
        Self { waker, ..self }
    }

    /// 設定 `Context` 上的本地 waker 值。
    #[inline]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub const fn local_waker(self, local_waker: &'a LocalWaker) -> Self {
        Self { local_waker, ..self }
    }

    /// 設定 `Context` 上的擴充資料值。
    #[inline]
    #[unstable(feature = "context_ext", issue = "123392")]
    pub const fn ext(self, data: &'a mut dyn Any) -> Self {
        Self { ext: ExtData::Some(data), ..self }
    }

    /// 建構 `Context`。
    #[inline]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub const fn build(self) -> Context<'a> {
        let ContextBuilder { waker, local_waker, ext, _marker, _marker2 } = self;
        Context { waker, local_waker, ext: AssertUnwindSafe(ext), _marker, _marker2 }
    }
}

/// `Waker` 是一個控制代碼，透過通知執行器任務已準備好執行來喚醒任務。
///
/// 此控制代碼封裝了一個 [`RawWaker`] 實例，定義了執行器特定的喚醒行為。
///
/// `Waker` 的典型生命週期是：由執行器建構，包裝在 [`Context`] 中，然後傳遞給
/// [`Future::poll()`]。然後，若 future 選擇回傳 [`Poll::Pending`]，它還必須以某種方式
/// 儲存 waker，並在應再次 poll future 時呼叫 [`Waker::wake()`]。
///
/// 實作了 [`Clone`]、[`Send`] 和 [`Sync`]；因此，waker 可以從任何執行緒調用，
/// 包括不以任何方式由執行器管理的執行緒。例如，當阻塞函式呼叫在另一個執行緒上
/// 完成時，可以這樣做來喚醒 future。
///
/// 請注意，相較於 `*waker = new_waker.clone()`，更建議使用 `waker.clone_from(&new_waker)`，
/// 因為若兩個 waker [喚醒相同任務](Self::will_wake)，前者將避免不必要地克隆 waker。
///
/// 從 [`RawWaker`] 建構 `Waker` 是不安全的。
/// 實作 [`Wake`] 特徵是需要記憶體分配的安全替代方案。
///
/// [`Future::poll()`]: core::future::Future::poll
/// [`Poll::Pending`]: core::task::Poll::Pending
/// [`Wake`]: ../../alloc/task/trait.Wake.html
#[repr(transparent)]
#[stable(feature = "futures_api", since = "1.36.0")]
#[rustc_diagnostic_item = "Waker"]
pub struct Waker {
    waker: RawWaker,
}

#[stable(feature = "futures_api", since = "1.36.0")]
impl Unpin for Waker {}
#[stable(feature = "futures_api", since = "1.36.0")]
unsafe impl Send for Waker {}
#[stable(feature = "futures_api", since = "1.36.0")]
unsafe impl Sync for Waker {}

impl Waker {
    /// 喚醒與此 `Waker` 關聯的任務。
    ///
    /// 只要執行器持續運行且任務尚未完成，可保證每次調用 [`wake()`](Self::wake)
    /// （或 [`wake_by_ref()`](Self::wake_by_ref)）後，此 `Waker` 所屬任務至少會被
    /// [`poll()`] 一次。這使得在運行可能無界的處理迴圈時，暫時讓出給其他任務成為可能。
    ///
    /// 請注意，以上意味著執行期可能將多次喚醒合併為單次 [`poll()`] 調用。
    ///
    /// 另請注意，讓出給競爭任務並不保證：由執行器選擇要執行哪個任務，
    /// 執行器可能選擇再次執行當前任務。
    ///
    /// [`poll()`]: crate::future::Future::poll
    #[inline]
    #[stable(feature = "futures_api", since = "1.36.0")]
    pub fn wake(self) {
        // The actual wakeup call is delegated through a virtual function call
        // to the implementation which is defined by the executor.

        // Don't call `drop` -- the waker will be consumed by `wake`.
        let this = ManuallyDrop::new(self);

        // SAFETY: This is safe because `Waker::from_raw` is the only way
        // to initialize `wake` and `data` requiring the user to acknowledge
        // that the contract of `RawWaker` is upheld.
        unsafe { (this.waker.vtable.wake)(this.waker.data) };
    }

    /// 喚醒與此 `Waker` 關聯的任務，但不消耗 `Waker`。
    ///
    /// 這類似於 [`wake()`](Self::wake)，但在有擁有權的 `Waker` 可用的情況下可能
    /// 略微低效。此方法應優先於呼叫 `waker.clone().wake()`。
    #[inline]
    #[stable(feature = "futures_api", since = "1.36.0")]
    pub fn wake_by_ref(&self) {
        // The actual wakeup call is delegated through a virtual function call
        // to the implementation which is defined by the executor.

        // SAFETY: see `wake`
        unsafe { (self.waker.vtable.wake_by_ref)(self.waker.data) }
    }

    /// 若此 `Waker` 和另一個 `Waker` 會喚醒相同任務，則回傳 `true`。
    ///
    /// 此函式以盡力而為的方式運作，即使兩個 `Waker` 會喚醒相同任務，也可能
    /// 回傳 false。但是，若此函式回傳 `true`，則保證這兩個 `Waker` 將喚醒相同任務。
    ///
    /// 此函式主要用於最佳化目的 — 例如，此型別的 [`clone_from`](Self::clone_from)
    /// 實作使用它來避免在兩個 waker 無論如何都會喚醒相同任務時克隆 waker。
    #[inline]
    #[must_use]
    #[stable(feature = "futures_api", since = "1.36.0")]
    pub fn will_wake(&self, other: &Waker) -> bool {
        // We optimize this by comparing vtable addresses instead of vtable contents.
        // This is permitted since the function is documented as best-effort.
        let RawWaker { data: a_data, vtable: a_vtable } = self.waker;
        let RawWaker { data: b_data, vtable: b_vtable } = other.waker;
        a_data == b_data && ptr::eq(a_vtable, b_vtable)
    }

    /// 從提供的 `data` 指標和 `vtable` 建立新的 `Waker`。
    ///
    /// `data` 指標可用於儲存執行器所需的任意資料。例如，這可以是與任務關聯的
    /// `Arc` 的型別抹除指標。此指標的值將作為第一個參數傳遞給 `vtable` 中的所有函式。
    ///
    /// 重要的是，`data` 指標必須指向執行緒安全的型別，例如 `Arc`。
    ///
    /// `vtable` 自定義 `Waker` 的行為。對於 `Waker` 上的每個操作，
    /// `vtable` 中的相應函式將被呼叫。
    ///
    /// # Safety
    ///
    /// 若未遵守 [`RawWakerVTable`] 文件中定義的契約，回傳的 `Waker` 的行為是未定義的。
    ///
    /// （希望避免 unsafe 程式碼的作者可改為實作 [`Wake`] 特徵，代價是需要堆積分配。）
    ///
    /// [`Wake`]: ../../alloc/task/trait.Wake.html
    #[inline]
    #[must_use]
    #[stable(feature = "waker_getters", since = "1.83.0")]
    #[rustc_const_stable(feature = "waker_getters", since = "1.83.0")]
    pub const unsafe fn new(data: *const (), vtable: &'static RawWakerVTable) -> Self {
        Waker { waker: RawWaker { data, vtable } }
    }

    /// 從 [`RawWaker`] 建立新的 `Waker`。
    ///
    /// # Safety
    ///
    /// 若未遵守 [`RawWaker`] 和 [`RawWakerVTable`] 文件中定義的契約，
    /// 回傳的 `Waker` 的行為是未定義的。
    ///
    /// （希望避免 unsafe 程式碼的作者可改為實作 [`Wake`] 特徵，代價是需要堆積分配。）
    ///
    /// [`Wake`]: ../../alloc/task/trait.Wake.html
    #[inline]
    #[must_use]
    #[stable(feature = "futures_api", since = "1.36.0")]
    #[rustc_const_stable(feature = "const_waker", since = "1.82.0")]
    pub const unsafe fn from_raw(waker: RawWaker) -> Waker {
        Waker { waker }
    }

    /// 回傳一個使用時不執行任何操作的 `Waker` 的參考。
    ///
    // Note!  Much of the documentation for this method is duplicated
    // in the docs for `LocalWaker::noop`.
    // If you edit it, consider editing the other copy too.
    //
    /// 這主要用於撰寫需要 [`Context`] 來 poll 某些 future 的測試，但不期望這些
    /// future 喚醒 waker，或不需要在此情況下執行任何特定動作。
    ///
    /// 更一般地說，使用 `Waker::noop()` 來 poll future 意味著丟棄關於何時應再次
    /// poll future 的通知。因此，只應在不需要此通知來取得進展時使用。
    ///
    /// 若需要擁有的 `Waker`，請 `clone()` 此 waker。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::future::Future;
    /// use std::task;
    ///
    /// let mut cx = task::Context::from_waker(task::Waker::noop());
    ///
    /// let mut future = Box::pin(async { 10 });
    /// assert_eq!(future.as_mut().poll(&mut cx), task::Poll::Ready(10));
    /// ```
    #[inline]
    #[must_use]
    #[stable(feature = "noop_waker", since = "1.85.0")]
    #[rustc_const_stable(feature = "noop_waker", since = "1.85.0")]
    pub const fn noop() -> &'static Waker {
        const WAKER: &Waker = &Waker { waker: RawWaker::NOOP };
        WAKER
    }

    /// 取得用於建立此 `Waker` 的 `data` 指標。
    #[inline]
    #[must_use]
    #[stable(feature = "waker_getters", since = "1.83.0")]
    pub fn data(&self) -> *const () {
        self.waker.data
    }

    /// 取得用於建立此 `Waker` 的 `vtable` 指標。
    #[inline]
    #[must_use]
    #[stable(feature = "waker_getters", since = "1.83.0")]
    pub fn vtable(&self) -> &'static RawWakerVTable {
        self.waker.vtable
    }

    /// 從函式指標建構 `Waker`。
    #[inline]
    #[must_use]
    #[unstable(feature = "waker_from_fn_ptr", issue = "148457")]
    pub const fn from_fn_ptr(f: fn()) -> Self {
        // SAFETY: Unsafe is used for transmutes, pointer came from `fn()` so it
        //         is sound to transmute it back to `fn()`.
        static VTABLE: RawWakerVTable = unsafe {
            RawWakerVTable::new(
                |this| RawWaker::new(this, &VTABLE),
                |this| transmute::<*const (), fn()>(this)(),
                |this| transmute::<*const (), fn()>(this)(),
                |_| {},
            )
        };
        let raw = RawWaker::new(f as *const (), &VTABLE);

        // SAFETY: `clone` is just a copy, `drop` is a no-op while `wake` and
        //         `wake_by_ref` just call the function pointer.
        unsafe { Self::from_raw(raw) }
    }
}

#[stable(feature = "futures_api", since = "1.36.0")]
impl Clone for Waker {
    #[inline]
    fn clone(&self) -> Self {
        Waker {
            // SAFETY: This is safe because `Waker::from_raw` is the only way
            // to initialize `clone` and `data` requiring the user to acknowledge
            // that the contract of [`RawWaker`] is upheld.
            waker: unsafe { (self.waker.vtable.clone)(self.waker.data) },
        }
    }

    /// 將 `source` 的克隆賦值給 `self`，除非 [`self.will_wake(source)`][Waker::will_wake] 無論如何都相同。
    ///
    /// 此方法優先於簡單地將 `source.clone()` 賦值給 `self`，因為若 `self` 已是相同的
    /// waker，它可避免克隆 waker。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::future::Future;
    /// use std::pin::Pin;
    /// use std::sync::{Arc, Mutex};
    /// use std::task::{Context, Poll, Waker};
    ///
    /// struct Waiter {
    ///     shared: Arc<Mutex<Shared>>,
    /// }
    ///
    /// struct Shared {
    ///     waker: Waker,
    ///     // ...
    /// }
    ///
    /// impl Future for Waiter {
    ///     type Output = ();
    ///     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
    ///         let mut shared = self.shared.lock().unwrap();
    ///
    ///         // update the waker
    ///         shared.waker.clone_from(cx.waker());
    ///
    ///         // readiness logic ...
    /// #       Poll::Ready(())
    ///     }
    /// }
    ///
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        if !self.will_wake(source) {
            *self = source.clone();
        }
    }
}

#[stable(feature = "futures_api", since = "1.36.0")]
impl Drop for Waker {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: This is safe because `Waker::from_raw` is the only way
        // to initialize `drop` and `data` requiring the user to acknowledge
        // that the contract of `RawWaker` is upheld.
        unsafe { (self.waker.vtable.drop)(self.waker.data) }
    }
}

#[stable(feature = "futures_api", since = "1.36.0")]
impl fmt::Debug for Waker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let vtable_ptr = self.waker.vtable as *const RawWakerVTable;
        f.debug_struct("Waker")
            .field("data", &self.waker.data)
            .field("vtable", &vtable_ptr)
            .finish()
    }
}

/// `LocalWaker` 類似於 [`Waker`]，但它不實作 [`Send`] 或 [`Sync`]。
///
/// 此控制代碼封裝了一個 [`RawWaker`] 實例，定義了執行器特定的喚醒行為。
///
/// 可以使用 [`local_waker`] 方法從 `Context` 請求本地 waker。
///
/// `LocalWaker` 的典型生命週期是：由執行器建構，使用 [`ContextBuilder`] 包裝在
/// [`Context`] 中，然後傳遞給 [`Future::poll()`]。然後，若 future 選擇回傳
/// [`Poll::Pending`]，它還必須以某種方式儲存 waker，並在應再次 poll future 時
/// 呼叫 [`LocalWaker::wake()`]。
///
/// 實作了 [`Clone`]，但未實作 [`Send`] 或 [`Sync`]；因此，本地 waker 不能被移動到
/// 其他執行緒。一般而言，在決定使用 waker 或本地 waker 時，本地 waker 更為優先，
/// 除非 waker 需要跨執行緒傳送。這是因為 waker 可能會產生與記憶體同步相關的
/// 額外開銷。
///
/// 請注意，相較於 `*local_waker = new_waker.clone()`，更建議使用
/// `local_waker.clone_from(&new_waker)`，因為若兩個 waker
/// [喚醒相同任務](Self::will_wake)，前者將避免不必要地克隆 waker。
///
/// # 範例
/// 使用本地 waker 實作類似於 `std::thread::yield_now()` 的 future。
/// ```
/// #![feature(local_waker)]
/// use std::future::{Future, poll_fn};
/// use std::task::Poll;
///
/// // a future that returns pending once.
/// fn yield_now() -> impl Future<Output=()> + Unpin {
///     let mut yielded = false;
///     poll_fn(move |cx| {
///         if !yielded {
///             yielded = true;
///             cx.local_waker().wake_by_ref();
///             return Poll::Pending;
///         }
///         return Poll::Ready(())
///     })
/// }
///
/// # async fn __() {
/// yield_now().await;
/// # }
/// ```
///
/// [`Future::poll()`]: core::future::Future::poll
/// [`Poll::Pending`]: core::task::Poll::Pending
/// [`local_waker`]: core::task::Context::local_waker
#[unstable(feature = "local_waker", issue = "118959")]
#[repr(transparent)]
pub struct LocalWaker {
    waker: RawWaker,
}

#[unstable(feature = "local_waker", issue = "118959")]
impl Unpin for LocalWaker {}

impl LocalWaker {
    /// 喚醒與此 `LocalWaker` 關聯的任務。
    ///
    /// 只要執行器持續運行且任務尚未完成，可保證每次調用 [`wake()`](Self::wake)
    /// （或 [`wake_by_ref()`](Self::wake_by_ref)）後，此 `LocalWaker` 所屬任務至少會被
    /// [`poll()`] 一次。這使得在運行可能無界的處理迴圈時，暫時讓出給其他任務成為可能。
    ///
    /// 請注意，以上意味著執行期可能將多次喚醒合併為單次 [`poll()`] 調用。
    ///
    /// 另請注意，讓出給競爭任務並不保證：由執行器選擇要執行哪個任務，
    /// 執行器可能選擇再次執行當前任務。
    ///
    /// [`poll()`]: crate::future::Future::poll
    #[inline]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub fn wake(self) {
        // The actual wakeup call is delegated through a virtual function call
        // to the implementation which is defined by the executor.

        // Don't call `drop` -- the waker will be consumed by `wake`.
        let this = ManuallyDrop::new(self);

        // SAFETY: This is safe because `Waker::from_raw` is the only way
        // to initialize `wake` and `data` requiring the user to acknowledge
        // that the contract of `RawWaker` is upheld.
        unsafe { (this.waker.vtable.wake)(this.waker.data) };
    }

    /// 喚醒與此 `LocalWaker` 關聯的任務，但不消耗 `LocalWaker`。
    ///
    /// 這類似於 [`wake()`](Self::wake)，但在有擁有權的 `Waker` 可用的情況下可能
    /// 略微低效。此方法應優先於呼叫 `waker.clone().wake()`。
    #[inline]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub fn wake_by_ref(&self) {
        // The actual wakeup call is delegated through a virtual function call
        // to the implementation which is defined by the executor.

        // SAFETY: see `wake`
        unsafe { (self.waker.vtable.wake_by_ref)(self.waker.data) }
    }

    /// 若此 `LocalWaker` 和另一個 `LocalWaker` 會喚醒相同任務，則回傳 `true`。
    ///
    /// 此函式以盡力而為的方式運作，即使兩個 `Waker` 會喚醒相同任務，也可能
    /// 回傳 false。但是，若此函式回傳 `true`，則保證這兩個 `Waker` 將喚醒相同任務。
    ///
    /// 此函式主要用於最佳化目的 — 例如，此型別的 [`clone_from`](Self::clone_from)
    /// 實作使用它來避免在兩個 waker 無論如何都會喚醒相同任務時克隆 waker。
    #[inline]
    #[must_use]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub fn will_wake(&self, other: &LocalWaker) -> bool {
        // We optimize this by comparing vtable addresses instead of vtable contents.
        // This is permitted since the function is documented as best-effort.
        let RawWaker { data: a_data, vtable: a_vtable } = self.waker;
        let RawWaker { data: b_data, vtable: b_vtable } = other.waker;
        a_data == b_data && ptr::eq(a_vtable, b_vtable)
    }

    /// 從提供的 `data` 指標和 `vtable` 建立新的 `LocalWaker`。
    ///
    /// `data` 指標可用於儲存執行器所需的任意資料。例如，這可以是與任務關聯的
    /// `Arc` 的型別抹除指標。此指標的值將作為第一個參數傳遞給 `vtable` 中的所有函式。
    ///
    /// `vtable` 自定義 `LocalWaker` 的行為。對於 `LocalWaker` 上的每個操作，
    /// `vtable` 中的相應函式將被呼叫。
    ///
    /// # Safety
    ///
    /// 若未遵守 [`RawWakerVTable`] 文件中定義的契約，回傳的 `Waker` 的行為是未定義的。
    ///
    #[inline]
    #[must_use]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub const unsafe fn new(data: *const (), vtable: &'static RawWakerVTable) -> Self {
        LocalWaker { waker: RawWaker { data, vtable } }
    }

    /// 從 [`RawWaker`] 建立新的 `LocalWaker`。
    ///
    /// 若未遵守 [`RawWaker`] 和 [`RawWakerVTable`] 文件中定義的契約，
    /// 回傳的 `LocalWaker` 的行為是未定義的。因此此方法是不安全的。
    #[inline]
    #[must_use]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub const unsafe fn from_raw(waker: RawWaker) -> LocalWaker {
        Self { waker }
    }

    /// 回傳一個使用時不執行任何操作的 `LocalWaker` 的參考。
    ///
    // Note!  Much of the documentation for this method is duplicated
    // in the docs for `Waker::noop`.
    // If you edit it, consider editing the other copy too.
    //
    /// 這主要用於撰寫需要 [`Context`] 來 poll 某些 future 的測試，但不期望這些
    /// future 喚醒 waker，或不需要在此情況下執行任何特定動作。
    ///
    /// 更一般地說，使用 `LocalWaker::noop()` 來 poll future 意味著丟棄關於何時應
    /// 再次 poll future 的通知，因此只應在不需要此通知來取得進展時使用。
    ///
    /// 若需要擁有的 `LocalWaker`，請 `clone()` 此 waker。
    ///
    /// # 範例
    ///
    /// ```
    /// #![feature(local_waker)]
    /// use std::future::Future;
    /// use std::task::{ContextBuilder, LocalWaker, Waker, Poll};
    ///
    /// let mut cx = ContextBuilder::from_waker(Waker::noop())
    ///     .local_waker(LocalWaker::noop())
    ///     .build();
    ///
    /// let mut future = Box::pin(async { 10 });
    /// assert_eq!(future.as_mut().poll(&mut cx), Poll::Ready(10));
    /// ```
    #[inline]
    #[must_use]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub const fn noop() -> &'static LocalWaker {
        const WAKER: &LocalWaker = &LocalWaker { waker: RawWaker::NOOP };
        WAKER
    }

    /// 取得用於建立此 `LocalWaker` 的 `data` 指標。
    #[inline]
    #[must_use]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub fn data(&self) -> *const () {
        self.waker.data
    }

    /// 取得用於建立此 `LocalWaker` 的 `vtable` 指標。
    #[inline]
    #[must_use]
    #[unstable(feature = "local_waker", issue = "118959")]
    pub fn vtable(&self) -> &'static RawWakerVTable {
        self.waker.vtable
    }

    /// 從函式指標建構 `LocalWaker`。
    #[inline]
    #[must_use]
    #[unstable(feature = "waker_from_fn_ptr", issue = "148457")]
    pub const fn from_fn_ptr(f: fn()) -> Self {
        // SAFETY: Unsafe is used for transmutes, pointer came from `fn()` so it
        //         is sound to transmute it back to `fn()`.
        static VTABLE: RawWakerVTable = unsafe {
            RawWakerVTable::new(
                |this| RawWaker::new(this, &VTABLE),
                |this| transmute::<*const (), fn()>(this)(),
                |this| transmute::<*const (), fn()>(this)(),
                |_| {},
            )
        };
        let raw = RawWaker::new(f as *const (), &VTABLE);

        // SAFETY: `clone` is just a copy, `drop` is a no-op while `wake` and
        //         `wake_by_ref` just call the function pointer.
        unsafe { Self::from_raw(raw) }
    }
}
#[unstable(feature = "local_waker", issue = "118959")]
impl Clone for LocalWaker {
    #[inline]
    fn clone(&self) -> Self {
        LocalWaker {
            // SAFETY: This is safe because `Waker::from_raw` is the only way
            // to initialize `clone` and `data` requiring the user to acknowledge
            // that the contract of [`RawWaker`] is upheld.
            waker: unsafe { (self.waker.vtable.clone)(self.waker.data) },
        }
    }

    #[inline]
    fn clone_from(&mut self, source: &Self) {
        if !self.will_wake(source) {
            *self = source.clone();
        }
    }
}

#[unstable(feature = "local_waker", issue = "118959")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl const AsRef<LocalWaker> for Waker {
    fn as_ref(&self) -> &LocalWaker {
        // SAFETY: LocalWaker is just Waker without thread safety
        unsafe { transmute(self) }
    }
}

#[unstable(feature = "local_waker", issue = "118959")]
impl Drop for LocalWaker {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: This is safe because `LocalWaker::from_raw` is the only way
        // to initialize `drop` and `data` requiring the user to acknowledge
        // that the contract of `RawWaker` is upheld.
        unsafe { (self.waker.vtable.drop)(self.waker.data) }
    }
}

#[unstable(feature = "local_waker", issue = "118959")]
impl fmt::Debug for LocalWaker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let vtable_ptr = self.waker.vtable as *const RawWakerVTable;
        f.debug_struct("LocalWaker")
            .field("data", &self.waker.data)
            .field("vtable", &vtable_ptr)
            .finish()
    }
}

#[unstable(feature = "local_waker", issue = "118959")]
impl !Send for LocalWaker {}
#[unstable(feature = "local_waker", issue = "118959")]
impl !Sync for LocalWaker {}
