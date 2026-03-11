//! 支援捕捉作業系統執行緒的堆疊回溯
//!
//! 此模組提供從作業系統執行緒本身捕捉其堆疊回溯所需的支援。
//! `Backtrace` 型別支援透過 `Backtrace::capture` 和
//! `Backtrace::force_capture` 函式捕捉堆疊追蹤。
//!
//! 回溯通常很適合附加到錯誤上（例如實作 `std::error::Error` 的型別），
//! 以取得錯誤產生位置的因果鏈。
//!
//! ## 準確性
//!
//! 回溯力求盡可能準確，但不對回溯的精確準確性提供任何保證。
//! 指令指標、符號名稱、檔案名稱、行號等，在回報時可能均不正確。
//! 準確性基於盡力而為的原則，但歡迎提交任何錯誤報告以指出改進之處！
//!
//! 在大多數平台上，含有檔案名稱/行號的回溯需要程式在編譯時加入除錯資訊。
//! 若無除錯資訊，則不會回報檔案名稱/行號。
//!
//! ## 平台支援
//!
//! 並非所有 std 能編譯的平台都支援捕捉回溯。某些平台在捕捉回溯時
//! 什麼都不做。要確認平台是否支援捕捉回溯，可查閱 `Backtrace::status`
//! 回傳的 `BacktraceStatus` 列舉。
//!
//! 與上述準確性相同，平台支援基於盡力而為的原則。
//! 有時函式庫在執行時期可能無法使用，或可能發生某些錯誤而導致無法捕捉回溯。
//! 如果某個平台無法捕捉回溯，歡迎隨時回報問題！
//!
//! ## 環境變數
//!
//! `Backtrace::capture` 函式預設可能不會實際捕捉回溯。
//! 其行為由兩個環境變數控制：
//!
//! * `RUST_LIB_BACKTRACE` - 若此變數設為 `0`，則 `Backtrace::capture`
//!   永遠不會捕捉回溯。設為任何其他值則會啟用 `Backtrace::capture`。
//!
//! * `RUST_BACKTRACE` - 若 `RUST_LIB_BACKTRACE` 未設定，則使用此變數，
//!   規則與 `RUST_LIB_BACKTRACE` 相同。
//!
//! * 若上述兩個環境變數均未設定，則 `Backtrace::capture` 將被停用。
//!
//! 捕捉回溯在執行時期可能是相當昂貴的操作，因此這些環境變數
//! 可以強制停用此執行時期效能負擔，或在某些程式中選擇性地啟用它。
//!
//! 請注意，`Backtrace::force_capture` 函式可用於忽略這些環境變數。
//! 另請注意，環境變數的狀態在第一次建立回溯時就會被快取，
//! 因此在執行時期修改 `RUST_LIB_BACKTRACE` 或 `RUST_BACKTRACE`
//! 可能不會實際改變回溯的捕捉方式。

#![stable(feature = "backtrace", since = "1.65.0")]

#[cfg(test)]
mod tests;

// NB: A note on resolution of a backtrace:
//
// Backtraces primarily happen in two steps, one is where we actually capture
// the stack backtrace, giving us a list of instruction pointers corresponding
// to stack frames. Next we take these instruction pointers and, one-by-one,
// turn them into a human readable name (like `main`).
//
// The first phase can be somewhat expensive (walking the stack), especially
// on MSVC where debug information is consulted to return inline frames each as
// their own frame. The second phase, however, is almost always extremely
// expensive (on the order of milliseconds sometimes) when it's consulting debug
// information.
//
// We attempt to amortize this cost as much as possible by delaying resolution
// of an address to a human readable name for as long as possible. When
// `Backtrace::create` is called to capture a backtrace it doesn't actually
// perform any symbol resolution, but rather we lazily resolve symbols only just
// before they're needed for printing. This way we can make capturing a
// backtrace and throwing it away much cheaper, but actually printing a
// backtrace is still basically the same cost.
//
// This strategy comes at the cost of some synchronization required inside of a
// `Backtrace`, but that's a relatively small price to pay relative to capturing
// a backtrace or actually symbolizing it.

use crate::backtrace_rs::{self, BytesOrWideString};
use crate::ffi::c_void;
use crate::panic::UnwindSafe;
use crate::sync::LazyLock;
use crate::sync::atomic::Ordering::Relaxed;
use crate::sync::atomic::{Atomic, AtomicU8};
use crate::sys::backtrace::{lock, output_filename, set_image_base};
use crate::{env, fmt};

/// 已捕捉的作業系統執行緒堆疊回溯。
///
/// 此型別代表某個作業系統執行緒在過去某個時間點捕捉的堆疊回溯。
/// 在某些情況下，`Backtrace` 型別可能因為設定而內部為空。
/// 更多資訊請參閱 `Backtrace::capture`。
#[stable(feature = "backtrace", since = "1.65.0")]
#[must_use]
pub struct Backtrace {
    inner: Inner,
}

/// 回溯的目前狀態，表示是否已捕捉回溯，或因其他原因而為空。
#[stable(feature = "backtrace", since = "1.65.0")]
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum BacktraceStatus {
    /// 不支援捕捉回溯，可能是因為目前平台未實作此功能。
    #[stable(feature = "backtrace", since = "1.65.0")]
    Unsupported,
    /// 捕捉回溯已透過 `RUST_LIB_BACKTRACE` 或 `RUST_BACKTRACE` 環境變數停用。
    #[stable(feature = "backtrace", since = "1.65.0")]
    Disabled,
    /// 已捕捉回溯，且 `Backtrace` 在渲染時應能顯示合理的資訊。
    #[stable(feature = "backtrace", since = "1.65.0")]
    Captured,
}

enum Inner {
    Unsupported,
    Disabled,
    Captured(LazyLock<Capture, LazyResolve>),
}

struct Capture {
    actual_start: usize,
    frames: Vec<BacktraceFrame>,
}

fn _assert_send_sync() {
    fn _assert<T: Send + Sync>() {}
    _assert::<Backtrace>();
}

/// 回溯中的單一堆疊框架。
#[unstable(feature = "backtrace_frames", issue = "79676")]
pub struct BacktraceFrame {
    frame: RawFrame,
    symbols: Vec<BacktraceSymbol>,
}

#[derive(Debug)]
enum RawFrame {
    Actual(backtrace_rs::Frame),
    #[cfg(test)]
    Fake,
}

struct BacktraceSymbol {
    name: Option<Vec<u8>>,
    filename: Option<BytesOrWide>,
    lineno: Option<u32>,
    colno: Option<u32>,
}

enum BytesOrWide {
    Bytes(Vec<u8>),
    Wide(Vec<u16>),
}

#[stable(feature = "backtrace", since = "1.65.0")]
impl fmt::Debug for Backtrace {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        let capture = match &self.inner {
            Inner::Unsupported => return fmt.write_str("<unsupported>"),
            Inner::Disabled => return fmt.write_str("<disabled>"),
            Inner::Captured(c) => &**c,
        };

        let frames = &capture.frames[capture.actual_start..];

        write!(fmt, "Backtrace ")?;

        let mut dbg = fmt.debug_list();

        for frame in frames {
            if frame.frame.ip().is_null() {
                continue;
            }

            dbg.entries(&frame.symbols);
        }

        dbg.finish()
    }
}

#[unstable(feature = "backtrace_frames", issue = "79676")]
impl fmt::Debug for BacktraceFrame {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut dbg = fmt.debug_list();
        dbg.entries(&self.symbols);
        dbg.finish()
    }
}

impl fmt::Debug for BacktraceSymbol {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        // FIXME: improve formatting: https://github.com/rust-lang/rust/issues/65280
        // FIXME: Also, include column numbers into the debug format as Display already has them.
        // Until there are stable per-frame accessors, the format shouldn't be changed:
        // https://github.com/rust-lang/rust/issues/65280#issuecomment-638966585
        write!(fmt, "{{ ")?;

        if let Some(fn_name) = self.name.as_ref().map(|b| backtrace_rs::SymbolName::new(b)) {
            write!(fmt, "fn: \"{:#}\"", fn_name)?;
        } else {
            write!(fmt, "fn: <unknown>")?;
        }

        if let Some(fname) = self.filename.as_ref() {
            write!(fmt, ", file: \"{:?}\"", fname)?;
        }

        if let Some(line) = self.lineno {
            write!(fmt, ", line: {:?}", line)?;
        }

        write!(fmt, " }}")
    }
}

impl fmt::Debug for BytesOrWide {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        output_filename(
            fmt,
            match self {
                BytesOrWide::Bytes(w) => BytesOrWideString::Bytes(w),
                BytesOrWide::Wide(w) => BytesOrWideString::Wide(w),
            },
            backtrace_rs::PrintFmt::Short,
            crate::env::current_dir().as_ref().ok(),
        )
    }
}

impl Backtrace {
    /// 回傳是否透過環境變數啟用了回溯捕捉。
    fn enabled() -> bool {
        // Cache the result of reading the environment variables to make
        // backtrace captures speedy, because otherwise reading environment
        // variables every time can be somewhat slow.
        static ENABLED: Atomic<u8> = AtomicU8::new(0);
        match ENABLED.load(Relaxed) {
            0 => {}
            1 => return false,
            _ => return true,
        }
        let enabled = match env::var("RUST_LIB_BACKTRACE") {
            Ok(s) => s != "0",
            Err(_) => match env::var("RUST_BACKTRACE") {
                Ok(s) => s != "0",
                Err(_) => false,
            },
        };
        ENABLED.store(enabled as u8 + 1, Relaxed);
        enabled
    }

    /// 捕捉目前執行緒的堆疊回溯。
    ///
    /// 此函式會捕捉目前作業系統執行緒的堆疊回溯，
    /// 回傳一個 `Backtrace` 型別，之後可用於印出完整的堆疊追蹤或將其渲染為字串。
    ///
    /// 若 `RUST_BACKTRACE` 或 `RUST_LIB_BACKTRACE` 環境變數均未設定，
    /// 此函式將是個無操作（noop）。若其中一個環境變數已設定並啟用，
    /// 此函式才會實際捕捉回溯。捕捉回溯可能會佔用大量記憶體且速度緩慢，
    /// 因此這些環境變數允許自由使用 `Backtrace::capture`，
    /// 只有在設定環境變數時才會造成效能下降。
    ///
    /// 若要強制捕捉回溯而不考慮環境變數，請使用 `Backtrace::force_capture` 函式。
    #[stable(feature = "backtrace", since = "1.65.0")]
    #[inline(never)] // want to make sure there's a frame here to remove
    pub fn capture() -> Backtrace {
        if !Backtrace::enabled() {
            return Backtrace { inner: Inner::Disabled };
        }
        Backtrace::create(Backtrace::capture as fn() -> Backtrace as usize)
    }

    /// 強制捕捉完整回溯，無論環境變數設定為何。
    ///
    /// 此函式的行為與 `capture` 相同，但它忽略
    /// `RUST_BACKTRACE` 和 `RUST_LIB_BACKTRACE` 環境變數的值，
    /// 一定會捕捉回溯。
    ///
    /// 請注意，在某些平台上捕捉回溯可能是昂貴的操作，
    /// 因此在效能敏感的程式碼中應謹慎使用。
    #[stable(feature = "backtrace", since = "1.65.0")]
    #[inline(never)] // want to make sure there's a frame here to remove
    pub fn force_capture() -> Backtrace {
        Backtrace::create(Backtrace::force_capture as fn() -> Backtrace as usize)
    }

    /// 強制捕捉已停用的回溯，無論環境變數設定為何。
    #[stable(feature = "backtrace", since = "1.65.0")]
    #[rustc_const_stable(feature = "backtrace", since = "1.65.0")]
    pub const fn disabled() -> Backtrace {
        Backtrace { inner: Inner::Disabled }
    }

    // Capture a backtrace which start just before the function addressed by
    // `ip`
    fn create(ip: usize) -> Backtrace {
        let _lock = lock();
        let mut frames = Vec::new();
        let mut actual_start = None;
        set_image_base();
        unsafe {
            backtrace_rs::trace_unsynchronized(|frame| {
                frames.push(BacktraceFrame {
                    frame: RawFrame::Actual(frame.clone()),
                    symbols: Vec::new(),
                });
                if frame.symbol_address().addr() == ip && actual_start.is_none() {
                    actual_start = Some(frames.len());
                }
                true
            });
        }

        // If no frames came out assume that this is an unsupported platform
        // since `backtrace` doesn't provide a way of learning this right now,
        // and this should be a good enough approximation.
        let inner = if frames.is_empty() {
            Inner::Unsupported
        } else {
            Inner::Captured(LazyLock::new(lazy_resolve(Capture {
                actual_start: actual_start.unwrap_or(0),
                frames,
            })))
        };

        Backtrace { inner }
    }

    /// 回傳此回溯的狀態，表示此回溯請求是不受支援、已停用，
    /// 還是實際上已捕捉了堆疊追蹤。
    #[stable(feature = "backtrace", since = "1.65.0")]
    #[must_use]
    pub fn status(&self) -> BacktraceStatus {
        match self.inner {
            Inner::Unsupported => BacktraceStatus::Unsupported,
            Inner::Disabled => BacktraceStatus::Disabled,
            Inner::Captured(_) => BacktraceStatus::Captured,
        }
    }
}

impl<'a> Backtrace {
    /// 回傳一個迭代器以遍歷回溯的各個堆疊框架。
    #[must_use]
    #[unstable(feature = "backtrace_frames", issue = "79676")]
    pub fn frames(&'a self) -> &'a [BacktraceFrame] {
        if let Inner::Captured(c) = &self.inner { &c.frames } else { &[] }
    }
}

#[stable(feature = "backtrace", since = "1.65.0")]
impl fmt::Display for Backtrace {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        let capture = match &self.inner {
            Inner::Unsupported => return fmt.write_str("unsupported backtrace"),
            Inner::Disabled => return fmt.write_str("disabled backtrace"),
            Inner::Captured(c) => &**c,
        };

        let full = fmt.alternate();
        let (frames, style) = if full {
            (&capture.frames[..], backtrace_rs::PrintFmt::Full)
        } else {
            (&capture.frames[capture.actual_start..], backtrace_rs::PrintFmt::Short)
        };

        // When printing paths we try to strip the cwd if it exists, otherwise
        // we just print the path as-is. Note that we also only do this for the
        // short format, because if it's full we presumably want to print
        // everything.
        let cwd = crate::env::current_dir();
        let mut print_path = move |fmt: &mut fmt::Formatter<'_>, path: BytesOrWideString<'_>| {
            output_filename(fmt, path, style, cwd.as_ref().ok())
        };

        let mut f = backtrace_rs::BacktraceFmt::new(fmt, style, &mut print_path);
        f.add_context()?;
        for frame in frames {
            if frame.symbols.is_empty() {
                f.frame().print_raw(frame.frame.ip(), None, None, None)?;
            } else {
                for symbol in frame.symbols.iter() {
                    f.frame().print_raw_with_column(
                        frame.frame.ip(),
                        symbol.name.as_ref().map(|b| backtrace_rs::SymbolName::new(b)),
                        symbol.filename.as_ref().map(|b| match b {
                            BytesOrWide::Bytes(w) => BytesOrWideString::Bytes(w),
                            BytesOrWide::Wide(w) => BytesOrWideString::Wide(w),
                        }),
                        symbol.lineno,
                        symbol.colno,
                    )?;
                }
            }
        }
        f.finish()?;
        Ok(())
    }
}

mod helper {
    use super::*;
    pub(super) type LazyResolve = impl (FnOnce() -> Capture) + Send + Sync + UnwindSafe;

    #[define_opaque(LazyResolve)]
    pub(super) fn lazy_resolve(mut capture: Capture) -> LazyResolve {
        move || {
            // Use the global backtrace lock to synchronize this as it's a
            // requirement of the `backtrace` crate, and then actually resolve
            // everything.
            let _lock = lock();
            for frame in capture.frames.iter_mut() {
                let symbols = &mut frame.symbols;
                let frame = match &frame.frame {
                    RawFrame::Actual(frame) => frame,
                    #[cfg(test)]
                    RawFrame::Fake => unimplemented!(),
                };
                unsafe {
                    backtrace_rs::resolve_frame_unsynchronized(frame, |symbol| {
                        symbols.push(BacktraceSymbol {
                            name: symbol.name().map(|m| m.as_bytes().to_vec()),
                            filename: symbol.filename_raw().map(|b| match b {
                                BytesOrWideString::Bytes(b) => BytesOrWide::Bytes(b.to_owned()),
                                BytesOrWideString::Wide(b) => BytesOrWide::Wide(b.to_owned()),
                            }),
                            lineno: symbol.lineno(),
                            colno: symbol.colno(),
                        });
                    });
                }
            }

            capture
        }
    }
}
use helper::*;

impl RawFrame {
    fn ip(&self) -> *mut c_void {
        match self {
            RawFrame::Actual(frame) => frame.ip(),
            #[cfg(test)]
            RawFrame::Fake => crate::ptr::without_provenance_mut(1),
        }
    }
}
