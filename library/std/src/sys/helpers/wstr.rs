//! 此模組包含用於處理 16 位元字元（UCS-2 或 UTF-16）的結構。

use crate::marker::PhantomData;
use crate::num::NonZero;
use crate::ptr::NonNull;

/// 對 LPWSTR（即指向以 NULL 結尾的一系列 UTF-16 編碼單元的指標）進行安全迭代的迭代器。
pub struct WStrUnits<'a> {
    // The pointer must never be null...
    lpwstr: NonNull<u16>,
    // ...and the memory it points to must be valid for this lifetime.
    lifetime: PhantomData<&'a [u16]>,
}

impl WStrUnits<'_> {
    /// 建立迭代器。若 `lpwstr` 為空指標則回傳 `None`。
    ///
    /// SAFETY: `lpwstr` 必須指向一個以 NULL 結尾的寬字元字串，
    /// 且其生命週期至少與此結構體一樣長。
    pub unsafe fn new(lpwstr: *const u16) -> Option<Self> {
        Some(Self { lpwstr: NonNull::new(lpwstr as _)?, lifetime: PhantomData })
    }

    pub fn peek(&self) -> Option<NonZero<u16>> {
        // SAFETY: It's always safe to read the current item because we don't
        // ever move out of the array's bounds.
        unsafe { NonZero::new(*self.lpwstr.as_ptr()) }
    }

    /// 在 `predicate` 回傳 true 的期間推進迭代器。
    /// 回傳推進的項目數量。
    pub fn advance_while<P: FnMut(NonZero<u16>) -> bool>(&mut self, mut predicate: P) -> usize {
        let mut counter = 0;
        while let Some(w) = self.peek() {
            if !predicate(w) {
                break;
            }
            counter += 1;
            self.next();
        }
        counter
    }
}

impl Iterator for WStrUnits<'_> {
    // This can never return zero as that marks the end of the string.
    type Item = NonZero<u16>;

    fn next(&mut self) -> Option<Self::Item> {
        // SAFETY: If NULL is reached we immediately return.
        // Therefore it's safe to advance the pointer after that.
        unsafe {
            let next = self.peek()?;
            self.lpwstr = NonNull::new_unchecked(self.lpwstr.as_ptr().add(1));
            Some(next)
        }
    }
}
