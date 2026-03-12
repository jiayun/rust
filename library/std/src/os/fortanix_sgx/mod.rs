//! `x86_64-fortanix-unknown-sgx` 目標特定的功能。
//!
//! 包含處理記憶體隔離、用戶呼叫（usercalls）以及 SGX 指令集的函式。

#![deny(missing_docs)]
#![unstable(feature = "sgx_platform", issue = "56975")]

/// 用戶呼叫的低階介面。詳情請參閱 [ABI 文件][ABI documentation]。
///
/// [ABI documentation]: https://docs.rs/fortanix-sgx-abi/
pub mod usercalls {
    pub use crate::sys::abi::usercalls::*;

    /// 在用戶空間中分配記憶體以及在用戶記憶體之間複製資料的基本功能。
    pub mod alloc {
        pub use crate::sys::abi::usercalls::alloc::*;
    }

    /// 用戶呼叫和用戶呼叫 ABI 型別定義的最低階介面。
    pub mod raw {
        pub use crate::sys::abi::usercalls::raw::{
            ByteBuffer, Cancel, EV_RETURNQ_NOT_EMPTY, EV_UNPARK, EV_USERCALLQ_NOT_FULL, Error,
            FD_STDERR, FD_STDIN, FD_STDOUT, Fd, FifoDescriptor, RESULT_SUCCESS, Register,
            RegisterArgument, Result, Return, ReturnValue, Tcs, USERCALL_USER_DEFINED, Usercall,
            Usercalls as UsercallNrs, WAIT_INDEFINITE, WAIT_NO, accept_stream, alloc, async_queues,
            bind_stream, close, connect_stream, do_usercall, exit, flush, free, insecure_time,
            launch_thread, read, read_alloc, send, wait, write,
        };
    }
}

/// 查詢指標映射資訊的函式。
pub mod mem {
    pub use crate::sys::abi::mem::*;
}

pub mod arch;
pub mod ffi;
pub mod io;

/// 查詢執行緒相關資訊的函式。
pub mod thread {
    pub use crate::sys::abi::thread::current;
}
