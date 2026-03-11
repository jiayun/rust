//! 原生執行緒。
//!
//! ## 執行緒模型
//!
//! 一個執行中的 Rust 程式由一組原生作業系統執行緒組成，
//! 每個執行緒都有各自的堆疊和本地狀態。執行緒可以有名稱，
//! 並提供一些內建的低階同步支援。
//!
//! 執行緒間的通訊可以透過
//! [channels]（Rust 的訊息傳遞型別）進行，以及[其他形式的執行緒
//! 同步](../../std/sync/index.html)和共享記憶體資料
//! 結構。特別地，保證執行緒安全的型別可以輕易地透過
//! 原子參照計數容器 [`Arc`] 在執行緒間共享。
//!
//! Rust 中的致命邏輯錯誤會導致*執行緒 panic*，此時
//! 執行緒將展開堆疊，執行解構子並釋放
//! 所擁有的資源。雖然不是作為 'try/catch' 機制，Rust 中的 panic
//! 仍然可以被捕獲（除非以 `panic=abort` 編譯）使用
//! [`catch_unwind`](../../std/panic/fn.catch_unwind.html) 並從中
//! 恢復，或者也可以用
//! [`resume_unwind`](../../std/panic/fn.resume_unwind.html) 恢復傳播。如果 panic
//! 未被捕獲，執行緒將退出，但 panic 可以選擇性地從另一個執行緒透過 [`join`] 偵測到。如果主執行緒 panic
//! 且未被捕獲，應用程式將以
//! 非零退出碼退出。
//!
//! 當 Rust 程式的主執行緒終止時，整個程式就會關閉，
//! 即使其他執行緒仍在執行。但是，本模組提供了
//! 方便的功能，可以自動等待執行緒終止（即 join）。
//!
//! ## 建立執行緒
//!
//! 可以使用 [`thread::spawn`][`spawn`] 函式建立新的執行緒：
//!
//! ```rust
//! use std::thread;
//!
//! thread::spawn(move || {
//!     // some work here
//! });
//! ```
//!
//! 在這個範例中，所建立的執行緒是「已分離的」，這表示程式無法
//! 得知所建立的執行緒何時完成或以其他方式終止。
//!
//! 若要知道執行緒何時完成，必須捕獲呼叫 [`spawn`] 所回傳的 [`JoinHandle`]
//! 物件，該物件提供了
//! `join` 方法，讓呼叫者可以等待所建立的執行緒完成：
//!
//! ```rust
//! use std::thread;
//!
//! let thread_join_handle = thread::spawn(move || {
//!     // some work here
//! });
//! // some work here
//! let res = thread_join_handle.join();
//! ```
//!
//! [`join`] 方法回傳一個 [`thread::Result`]，若執行緒正常完成則包含 [`Ok`] 和最終值，
//! 若執行緒 panic 則包含 [`Err`] 和傳遞給
//! [`panic!`] 呼叫的值。
//!
//! 請注意，建立新執行緒的執行緒與被建立的執行緒之間沒有父子關係。特別地，被建立的執行緒可能存活
//! 比建立它的執行緒更久或更短，除非建立它的執行緒是主執行緒。
//!
//! ## 設定執行緒
//!
//! 可以在建立之前透過 [`Builder`] 型別設定新執行緒，
//! 目前允許設定執行緒的名稱和堆疊大小：
//!
//! ```rust
//! # #![allow(unused_must_use)]
//! use std::thread;
//!
//! thread::Builder::new().name("thread1".to_string()).spawn(move || {
//!     println!("Hello, world!");
//! });
//! ```
//!
//! ## `Thread` 型別
//!
//! 執行緒透過 [`Thread`] 型別表示，你可以透過以下兩種方式之一取得它：
//!
//! * 透過建立新執行緒，例如使用 [`thread::spawn`][`spawn`]
//!   函式，並在 [`JoinHandle`] 上呼叫 [`thread`][`JoinHandle::thread`]。
//! * 透過請求當前執行緒，使用 [`thread::current`] 函式。
//!
//! [`thread::current`] 函式甚至可用於非本模組 API 所建立的執行緒。
//!
//! ## 執行緒本地儲存
//!
//! 本模組也為 Rust 程式提供了執行緒本地儲存的實作。執行緒本地儲存是一種
//! 將資料儲存在全域變數中的方法，程式中的每個執行緒都有各自的副本。
//! 執行緒不共享這些資料，因此存取時不需要同步。
//!
//! 執行緒本地鍵擁有其包含的值，並在執行緒退出時銷毀該值。它使用 [`thread_local!`] 巨集建立，可以包含任何
//! `'static` 的值（沒有借用指標）。它提供一個存取函式
//! [`with`]，將共享參照傳給指定的
//! 閉包。執行緒本地鍵只允許對值進行共享存取，因為如果允許可變借用則
//! 無法保證唯一性。大多數值
//! 需要透過 [`Cell`] 或 [`RefCell`] 型別使用某種形式的**內部可變性**。
//!
//! ## 命名執行緒
//!
//! 執行緒可以有關聯的名稱用於識別目的。預設情況下，建立的
//! 執行緒是無名的。若要為執行緒指定名稱，請使用 [`Builder`] 建立執行緒，並將
//! 所需的執行緒名稱傳遞給 [`Builder::name`]。若要在執行緒內部取得執行緒名稱，
//! 請使用 [`Thread::name`]。以下是幾個使用執行緒名稱的例子：
//!
//! * 如果具名執行緒中發生 panic，執行緒名稱將列印在 panic 訊息中。
//! * 在適用的情況下，執行緒名稱會被提供給作業系統（例如在
//!   類 Unix 平台上的 `pthread_setname_np`）。
//!
//! ## 堆疊大小
//!
//! 預設堆疊大小依平台而定，可能會有所變動。
//! 目前，在所有 Tier-1 平台上為 2 MiB。
//!
//! 有兩種方式可以手動指定建立的執行緒的堆疊大小：
//!
//! * 使用 [`Builder`] 建立執行緒，並將所需的堆疊大小傳遞給 [`Builder::stack_size`]。
//! * 將 `RUST_MIN_STACK` 環境變數設定為代表所需堆疊大小的整數（以位元組為單位）。請注意，設定 [`Builder::stack_size`] 會覆寫此值。請注意，
//!   程式啟動後對 `RUST_MIN_STACK` 的更改可能會被忽略。
//!
//! 請注意，主執行緒的堆疊大小*不*由 Rust 決定。
//!
//! [channels]: crate::sync::mpsc
//! [`Arc`]: crate::sync::Arc
//! [`join`]: JoinHandle::join
//! [`Result`]: crate::result::Result
//! [`Ok`]: crate::result::Result::Ok
//! [`Err`]: crate::result::Result::Err
//! [`thread::current`]: current::current
//! [`thread::Result`]: Result
//! [`unpark`]: Thread::unpark
//! [`thread::park_timeout`]: park_timeout
//! [`Cell`]: crate::cell::Cell
//! [`RefCell`]: crate::cell::RefCell
//! [`with`]: LocalKey::with
//! [`thread_local!`]: crate::thread_local

#![stable(feature = "rust1", since = "1.0.0")]
#![deny(unsafe_op_in_unsafe_fn)]
// Under `test`, `__FastLocalKeyInner` seems unused.
#![cfg_attr(test, allow(dead_code))]

use crate::any::Any;

#[macro_use]
mod local;
mod builder;
mod current;
mod functions;
mod id;
mod join_handle;
mod lifecycle;
mod scoped;
mod spawnhook;
mod thread;

pub(crate) mod main_thread;

#[cfg(all(test, not(any(target_os = "emscripten", target_os = "wasi"))))]
mod tests;

#[stable(feature = "rust1", since = "1.0.0")]
pub use builder::Builder;
#[stable(feature = "rust1", since = "1.0.0")]
pub use current::current;
#[unstable(feature = "current_thread_id", issue = "147194")]
pub use current::current_id;
pub(crate) use current::{current_or_unnamed, current_os_id, drop_current, with_current_name};
#[stable(feature = "available_parallelism", since = "1.59.0")]
pub use functions::available_parallelism;
#[stable(feature = "park_timeout", since = "1.4.0")]
pub use functions::park_timeout;
#[stable(feature = "thread_sleep", since = "1.4.0")]
pub use functions::sleep;
#[unstable(feature = "thread_sleep_until", issue = "113752")]
pub use functions::sleep_until;
#[expect(deprecated)]
#[stable(feature = "rust1", since = "1.0.0")]
pub use functions::{panicking, park, park_timeout_ms, sleep_ms, spawn, yield_now};
#[stable(feature = "thread_id", since = "1.19.0")]
pub use id::ThreadId;
#[stable(feature = "rust1", since = "1.0.0")]
pub use join_handle::JoinHandle;
pub(crate) use lifecycle::ThreadInit;
#[stable(feature = "rust1", since = "1.0.0")]
pub use local::{AccessError, LocalKey};
#[stable(feature = "scoped_threads", since = "1.63.0")]
pub use scoped::{Scope, ScopedJoinHandle, scope};
#[unstable(feature = "thread_spawn_hook", issue = "132951")]
pub use spawnhook::add_spawn_hook;
#[stable(feature = "rust1", since = "1.0.0")]
pub use thread::Thread;

// Implementation details used by the thread_local!{} macro.
#[doc(hidden)]
#[unstable(feature = "thread_local_internals", issue = "none")]
pub mod local_impl {
    pub use super::local::thread_local_process_attrs;
    pub use crate::sys::thread_local::*;
}

/// 執行緒專用的 [`Result`] 型別。
///
/// 表示執行緒退出的方式。
///
/// `Result::Err` 變體中包含的值
/// 是執行緒 panic 時的值；
/// 也就是呼叫 `panic!` 巨集時傳入的引數。
/// 與一般錯誤不同，這個值並未實作
/// [`Error`](crate::error::Error) trait。
///
/// 因此，處理執行緒 panic 的合理方式是：
///
/// 1. 使用 [`std::panic::resume_unwind`] 傳播 panic
/// 2. 或者，如果執行緒旨在作為子系統邊界
/// 以隔離系統級故障，則對 `Err` 變體進行匹配並以適當方式處理 panic
///
/// 未 panic 而完成的執行緒被認為是成功退出的。
///
/// # 範例
///
/// 對已 join 的執行緒結果進行匹配：
///
/// ```no_run
/// use std::{fs, thread, panic};
///
/// fn copy_in_thread() -> thread::Result<()> {
///     thread::spawn(|| {
///         fs::copy("foo.txt", "bar.txt").unwrap();
///     }).join()
/// }
///
/// fn main() {
///     match copy_in_thread() {
///         Ok(_) => println!("copy succeeded"),
///         Err(e) => panic::resume_unwind(e),
///     }
/// }
/// ```
///
/// [`Result`]: crate::result::Result
/// [`std::panic::resume_unwind`]: crate::panic::resume_unwind
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(search_unbox)]
pub type Result<T> = crate::result::Result<T, Box<dyn Any + Send + 'static>>;

fn _assert_sync_and_send() {
    fn _assert_both<T: Send + Sync>() {}
    _assert_both::<JoinHandle<()>>();
    _assert_both::<Thread>();
}
