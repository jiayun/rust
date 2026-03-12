/// 在阻塞操作期間初始化，並由 `read` 或 `write` 消耗的臨時資料。
///
/// 每個欄位包含與特定通道種類相關聯的資料。
#[derive(Debug, Default)]
pub struct Token {
    pub(crate) array: super::array::ArrayToken,
    pub(crate) list: super::list::ListToken,
    #[allow(dead_code)]
    pub(crate) zero: super::zero::ZeroToken,
}

/// 特定執行緒在特定通道上的操作所關聯的識別符。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation(usize);

impl Operation {
    /// 從可變參考建立操作識別符。
    ///
    /// 此函式基本上只是將參考的位址轉換為數字。
    /// 此參考應指向特定於執行緒和操作的變數，並在整個阻塞操作期間保持存活。
    #[inline]
    pub fn hook<T>(r: &mut T) -> Operation {
        let val = r as *mut T as usize;
        // Make sure that the pointer address doesn't equal the numerical representation of
        // `Selected::{Waiting, Aborted, Disconnected}`.
        assert!(val > 2);
        Operation(val)
    }
}

/// 阻塞操作的當前狀態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selected {
    /// 仍在等待操作。
    Waiting,

    /// 嘗試阻塞當前執行緒已被中止。
    Aborted,

    /// 因通道已斷開連線，操作變為就緒。
    Disconnected,

    /// 因可以傳送或接收訊息，操作變為就緒。
    Operation(Operation),
}

impl From<usize> for Selected {
    #[inline]
    fn from(val: usize) -> Selected {
        match val {
            0 => Selected::Waiting,
            1 => Selected::Aborted,
            2 => Selected::Disconnected,
            oper => Selected::Operation(Operation(oper)),
        }
    }
}

impl Into<usize> for Selected {
    #[inline]
    fn into(self) -> usize {
        match self {
            Selected::Waiting => 0,
            Selected::Aborted => 1,
            Selected::Disconnected => 2,
            Selected::Operation(Operation(val)) => val,
        }
    }
}
