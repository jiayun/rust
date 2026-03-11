cfg_select! {
    target_os = "linux" => {
        /// <https://github.com/rust-lang/rust/issues/126600> 的緩解措施
        ///
        /// 在 glibc 上，`libc::exit` 被觀察到並非總是執行緒安全的。
        /// 目前尚不清楚這是 glibc 的 bug 還是標準所允許的。
        /// 為了緩解此問題，我們確保只有一個 Rust 執行緒呼叫 `libc::exit`
        /// （或從 `main` 回傳），方法是在呼叫 `libc::exit`（或從 `main` 回傳）
        /// 之前呼叫此函式。
        ///
        /// 從技術上講，這不足以確保健全性，因為直接呼叫 `libc::exit` 的其他程式碼
        /// 仍然會與此競爭。
        ///
        /// *此函式本身不呼叫 `libc::exit`。* 這樣它也可以用於保護從 `main` 回傳。
        ///
        /// 此函式只在行程中第一次被呼叫時回傳。
        ///
        /// * 若在與第一次呼叫相同的執行緒上再次呼叫，它將中止。
        /// * 若在不同的執行緒上再次呼叫，它將在迴圈中等待
        ///   （等待行程退出）。
        #[cfg_attr(any(test, doctest), allow(dead_code))]
        pub(crate) fn unique_thread_exit() {
            use crate::ffi::c_int;
            use crate::ptr;
            use crate::sync::atomic::AtomicPtr;
            use crate::sync::atomic::Ordering::{Acquire, Relaxed};

            static EXITING_THREAD_ID: AtomicPtr<c_int> = AtomicPtr::new(ptr::null_mut());

            // We use the address of `errno` as a cheap and safe way to identify
            // threads. As the C standard mandates that `errno` must have thread
            // storage duration, we can rely on its address not changing over the
            // lifetime of the thread. Additionally, accesses to `errno` are
            // async-signal-safe, so this function is available in all imaginable
            // circumstances.
            let this_thread_id = crate::sys::io::errno_location();
            match EXITING_THREAD_ID.compare_exchange(ptr::null_mut(), this_thread_id, Acquire, Relaxed) {
                Ok(_) => {
                    // This is the first thread to call `unique_thread_exit`,
                    // and this is the first time it is called. Continue exiting.
                }
                Err(exiting_thread_id) if exiting_thread_id == this_thread_id => {
                    // This is the first thread to call `unique_thread_exit`,
                    // but this is the second time it is called.
                    // Abort the process.
                    core::panicking::panic_nounwind("std::process::exit called re-entrantly")
                }
                Err(_) => {
                    // This is not the first thread to call `unique_thread_exit`.
                    // Pause until the process exits.
                    loop {
                        // Safety: libc::pause is safe to call.
                        unsafe { libc::pause(); }
                    }
                }
            }
        }
    }
    _ => {
        /// <https://github.com/rust-lang/rust/issues/126600> 的緩解措施
        ///
        /// 緩解措施***未***在此平台上實作，原因是此平台不受影響，
        /// 或者尚未為此平台實作緩解措施。
        #[cfg_attr(any(test, doctest), allow(dead_code))]
        pub(crate) fn unique_thread_exit() {
            // Mitigation not required on platforms where `exit` is thread-safe.
        }
    }
}
