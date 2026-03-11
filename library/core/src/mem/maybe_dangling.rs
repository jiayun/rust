#![unstable(feature = "maybe_dangling", issue = "118166")]

use crate::{mem, ptr};

/// 允許包裝的[參考][references]和 [Box][boxes] 成為懸空指標。
///
/// <section class="warning">
/// 此型別尚未正確實作，因此以下說明文件並不準確。
/// </section>
///
/// 也就是說，如果一個參考（或 `Box`）被包裝在 `MaybeDangling` 中（包含在以
/// `MaybeDangling` 包裝的複合型別的（巢狀）欄位中），它就不必遵循指標別名規則
/// 或可解參考的要求。
///
/// 當函式持有某個值但該值可能在函式仍執行期間就變成懸空指標時，這非常有用
///（特別是在並行程式中）。舉個有些荒謬的例子，請看以下程式碼：
///
/// ```rust,no_run
/// #![feature(box_as_ptr)]
/// # use std::alloc::{dealloc, Layout};
/// # use std::mem;
///
/// let mut boxed = Box::new(0_u32);
/// let ptr = Box::as_mut_ptr(&mut boxed);
///
/// // Safety: the pointer comes from a box and thus was allocated before; `box` is not used afterwards
/// unsafe { dealloc(ptr.cast(), Layout::new::<u32>()) };
///
/// mem::forget(boxed); // <-- this is UB!
/// ```
///
/// 即使 `Box` 的解構子沒有被執行（因此沒有 double free 的問題），這段程式碼
/// 仍然是未定義行為。這是因為當 `boxed` 被移入 `forget` 時，會驗證其有效性
/// 不變量，由於 `Box` 已經懸空，因此造成未定義行為。安全性說明因此是錯誤的，
/// 因為在 `forget` 呼叫中移動 `boxed` 變數*本身就是*一次使用。
///
/// 要修正這個問題，我們可以使用 `MaybeDangling`：
///
// FIXME: remove `no_run` once the semantics are actually implemented
/// ```rust,no_run
/// #![feature(maybe_dangling, box_as_ptr)]
/// # use std::alloc::{dealloc, Layout};
/// # use std::mem::{self, MaybeDangling};
///
/// let mut boxed = MaybeDangling::new(Box::new(0_u32));
/// let ptr = Box::as_mut_ptr(boxed.as_mut());
///
/// // Safety: the pointer comes from a box and thus was allocated before; `box` is not used afterwards
/// unsafe { dealloc(ptr.cast(), Layout::new::<u32>()) };
///
/// mem::forget(boxed); // <-- this is OK!
/// ```
///
/// 注意，位元模式仍必須對包裝型別有效。也就是說，[參考][references]
///（和 [Box][boxes]）仍然必須是對齊且非 null 的。
///
/// 此外，請注意安全程式碼仍然可以假設 `MaybeDangling` 中的內部值**不是**
/// 懸空的——像 [`as_ref`] 和 [`into_inner`] 這樣的函式是安全的。在
/// `MaybeDangling` 中向安全程式碼回傳一個懸空參考是不健全的。但是，在你的
/// 程式碼內部*持有*這樣的值是健全的——而且沒有這個型別就無法做到。請注意，
/// 其他型別可以使用此型別從而獲得相同效果；特別是 [`ManuallyDrop`] 將使用
/// `MaybeDangling`。
///
/// 請注意，`MaybeDangling` 並不會阻止解構子被執行，若解構子觀察到一個懸空值
/// 可能導致未定義行為。如果你需要阻止解構子被執行，請改用 [`ManuallyDrop`]。
///
/// [references]: prim@reference
/// [boxes]: ../../std/boxed/struct.Box.html
/// [`into_inner`]: MaybeDangling::into_inner
/// [`as_ref`]: MaybeDangling::as_ref
/// [`ManuallyDrop`]: crate::mem::ManuallyDrop
#[repr(transparent)]
#[rustc_pub_transparent]
#[derive(Debug, Copy, Clone, Default)]
pub struct MaybeDangling<P: ?Sized>(P);

impl<P: ?Sized> MaybeDangling<P> {
    /// 將一個值包裝在 `MaybeDangling` 中，允許它成為懸空指標。
    pub const fn new(x: P) -> Self
    where
        P: Sized,
    {
        MaybeDangling(x)
    }

    /// 回傳內部值的參考。
    ///
    /// 注意，如果內部值目前是懸空的，這是未定義行為。
    pub const fn as_ref(&self) -> &P {
        &self.0
    }

    /// 回傳內部值的可變參考。
    ///
    /// 注意，如果內部值目前是懸空的，這是未定義行為。
    pub const fn as_mut(&mut self) -> &mut P {
        &mut self.0
    }

    /// 從 `MaybeDangling` 容器中提取值。
    ///
    /// 注意，如果內部值目前是懸空的，這是未定義行為。
    pub const fn into_inner(self) -> P
    where
        P: Sized,
    {
        // FIXME: replace this with `self.0` when const checker can figure out that `self` isn't actually dropped
        // SAFETY: this is equivalent to `self.0`
        let x = unsafe { ptr::read(&self.0) };
        mem::forget(self);
        x
    }
}
