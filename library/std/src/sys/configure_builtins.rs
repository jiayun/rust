//! configure_builtins 為需要動態初始化才能正常運作的編譯器內建功能提供執行期支援，
//! 例如 aarch64 的 outline-atomics。

/// 在啟動時啟用 LSE 原子操作（如果支援的話）。
///
/// 連結器節區的設定基於 [`ctor`] 的做法，優先順序設定為略早於使用者程式碼執行：
///
/// - Apple 使用 `__mod_init_func` 節區，需要 `mod_init_funcs` 來設定
///   `S_MOD_INIT_FUNC_POINTERS`。目前似乎沒有方法指定優先順序。
/// - Windows 使用 `.CRT$XCT`，在使用者建構子（應使用 `.CRT$XCU`）之前執行。
/// - ELF 使用優先順序為 90 的 `.init_array`，在我們的 `ARGV_INIT_ARRAY`
///   初始化器（優先順序 99）之前執行。根據 [`prio-ctor-dtor`] 警告的文件，
///   兩者都在 0-100 的實作保留範圍內，這也與 compiler-rt 的 `CONSTRUCTOR_PRIORITY` 相符。
///
/// 為節省啟動時間，只有在可能使用來自 compiler-builtins 的 outline atomic 常式時
/// 才會執行初始化器。若已知 LSE 可用，則永遠不會產生相關呼叫；
/// 若我們建置 C intrinsics，則它有自己的初始化器，使用符號 `__aarch64_have_lse_atomics`。
///
/// 初始化在全域建構子中完成，因此無論是否使用 Rust 的 `init`，
/// 或者處於 `dylib` 或 `no_main` 的情況（相對於作為 pre-main 啟動的一部分），
/// 行為都是一致的。這也與 C 的實作相符。
///
/// 理想情況下 `core` 也會有類似的機制，但偵測 CPU 功能需要來自作業系統的輔助向量。
/// 我們在 `std` 中進行初始化，而非作為 `compiler-builtins` 的一部分，
/// 因為 builtins->std 的依賴是不可能的，且內嵌 `std-detect` 的部分會複雜得多。
///
/// [`ctor`]: https://github.com/mmastrac/rust-ctor/blob/63382b833ddcbfb8b064f4e86bfa1ed4026ff356/shared/src/macros/mod.rs#L522-L534
/// [`prio-ctor-dtor`]: https://gcc.gnu.org/onlinedocs/gcc/Warning-Options.html
#[cfg(all(
    target_arch = "aarch64",
    target_feature = "outline-atomics",
    not(target_feature = "lse"),
    not(feature = "compiler-builtins-c"),
))]
#[used]
#[cfg_attr(target_vendor = "apple", unsafe(link_section = "__DATA,__mod_init_func,mod_init_funcs"))]
#[cfg_attr(target_os = "windows", unsafe(link_section = ".CRT$XCT"))]
#[cfg_attr(
    not(any(target_vendor = "apple", target_os = "windows")),
    unsafe(link_section = ".init_array.90")
)]
static RUST_LSE_INIT: extern "C" fn() = {
    extern "C" fn init_lse() {
        use crate::arch;

        // This is provided by compiler-builtins::aarch64_outline_atomics.
        unsafe extern "C" {
            fn __rust_enable_lse();
        }

        if arch::is_aarch64_feature_detected!("lse") {
            unsafe {
                __rust_enable_lse();
            }
        }
    }
    init_lse
};
