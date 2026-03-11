//! # 其他編譯器的執行時期版本檢查 ABI
//!
//! 此檔案中的符號對我們公開是有用的，可讓使用以下語言撰寫的程式碼在使用版本檢查功能時能夠連結：
//! - Clang 的 `__builtin_available` 巨集。
//! - Objective-C 的 `@available`。
//! - Swift 的 `#available`。
//!
//! 若 Rust 不公開這些符號，使用者在連結使用這些功能的 C/Objective-C/Swift 函式庫時
//! 將會遇到連結錯誤。
//!
//! 這些符號的存在主要被視為實作品質的細節，不應依賴其一定可用。
//! 預期效果是，使用 Clang 的 `__builtin_available`（或類似功能）建置的程式碼仍可繼續連結。
//! 例如，若放棄對 Clang 11（Xcode 11）的支援，我們可能會決定移除 `__isOSVersionAtLeast`。
//!
//! ## 背景
//!
//! 此功能的原始討論可在以下位置找到：
//! - <https://lists.llvm.org/pipermail/cfe-dev/2016-July/049851.html>
//! - <https://reviews.llvm.org/D27827>
//! - <https://reviews.llvm.org/D30136>
//!
//! 這些功能的上游實作可在 `compiler-rt` 中找到：
//! <https://github.com/llvm/llvm-project/blob/llvmorg-20.1.0/compiler-rt/lib/builtins/os_version_check.c>
//!
//! 理想情況下，這些符號可能應該是 Apple 的 `libSystem.dylib` 的一部分，
//! 原因是它們的實作相當複雜，使用了記憶體分配、環境變數、檔案存取和動態函式庫載入
//!（並將所有這些發射到每個二進位檔中）。
//!
//! Apple 最初選擇不這樣做的原因已消失在歷史長河中，但一個合理的原因是，
//! 將其作為 `compiler-rt` 的一部分實作讓他們能夠立即將此功能向舊版作業系統回移植。
//!
//! 在 Rust 的情況下，雖然我們未來可能提供類似 `@available` 的功能，
//! 但我們可能會以 `std` 公開的巨集形式來實現（而非作為編譯器內建）。
//! 因此在 `std` 中實作這個功能是合理的，如此我們可以使用 `std` 工具來實作，
//! 並避免讓 `compiler-builtins` 依賴 `libSystem.dylib`。
//!
//! 這確實意味著，嘗試連結 C/Objective-C/Swift 程式碼_並且_在所有 crate 中使用 `#![no_std]`
//! 的使用者，可能因為這些符號缺失而遇到連結錯誤。
//! 不過在 Apple 系統上使用 `no_std` 相當少見，因此可能不需要支援這個使用案例。
//!
//! 解決方案是連結 `libclang_rt.osx.a` 或以其他方式使用 Clang 的 `compiler-rt`。
//!
//! 另請參閱 <https://github.com/rust-lang/compiler-builtins/pull/794> 中的討論。
//!
//! ## 實作細節
//!
//! 注意：自 macOS 10.15 起，`libSystem.dylib` _實際上_已透過 `libxpc` 提供未記錄的
//! `_availability_version_check` 來進行版本查詢（zippered，這就是為什麼它需要平台參數
//! 來區分 macOS 和 Mac Catalyst），但其使用可能有些危險，請參閱：
//! - <https://reviews.llvm.org/D150397>
//! - <https://github.com/llvm/llvm-project/issues/64227>
//!
//! 此外，無論如何我們都需要透過 PList 實作版本查詢以支援舊版本，
//! 因此我們不妨在所有地方都使用它（因為在內嵌後也可以進一步優化）。

#![allow(non_snake_case)]

use super::{current_version, pack_i32_os_version};

/// 目前平台的作業系統版本是否高於或等於給定版本。
///
/// 第一個參數是呼叫二進位檔的_基礎_ Mach-O 平台（即 `PLATFORM_MACOS`、`PLATFORM_IOS` 等，
/// 但不包括 `PLATFORM_IOSSIMULATOR` 或 `PLATFORM_MACCATALYST`）。
///
/// 參數由 Clang 靜態指定。透過 LTO 內嵌應可將版本組合成單一 `u32`，
/// 從而加快比較速度，並使 `BASE_TARGET_PLATFORM` 檢查成為空操作。
//
// SAFETY: The signature is the same as what Clang expects, and we export weakly to allow linking
// both this and `libclang_rt.*.a`, similar to how `compiler-builtins` does it:
// https://github.com/rust-lang/compiler-builtins/blob/0.1.113/src/macros.rs#L494
//
// NOTE: This symbol has a workaround in the compiler's symbol mangling to avoid mangling it, while
// still not exposing it from non-cdylib (like `#[no_mangle]` would).
#[rustc_std_internal_symbol]
// NOTE: Making this a weak symbol might not be entirely the right solution for this, `compiler_rt`
// doesn't do that, it instead makes the symbol have "hidden" visibility. But since this is placed
// in `libstd`, which might be used as a dylib, we cannot do the same here.
#[linkage = "weak"]
// extern "C" is correct, Clang assumes the function cannot unwind:
// https://github.com/llvm/llvm-project/blob/llvmorg-20.1.0/clang/lib/CodeGen/CGObjC.cpp#L3980
//
// If an error happens in this, we instead abort the process.
pub(super) extern "C" fn __isPlatformVersionAtLeast(
    platform: i32,
    major: i32,
    minor: i32,
    subminor: i32,
) -> i32 {
    let version = pack_i32_os_version(major, minor, subminor);

    // Mac Catalyst is a technology that allows macOS to run in a different "mode" that closely
    // resembles iOS (and has iOS libraries like UIKit available).
    //
    // (Apple has added a "Designed for iPad" mode later on that allows running iOS apps
    // natively, but we don't need to think too much about those, since they link to
    // iOS-specific system binaries as well).
    //
    // To support Mac Catalyst, Apple added the concept of a "zippered" binary, which is a single
    // binary that can be run on both macOS and Mac Catalyst (has two `LC_BUILD_VERSION` Mach-O
    // commands, one set to `PLATFORM_MACOS` and one to `PLATFORM_MACCATALYST`).
    //
    // Most system libraries are zippered, which allows re-use across macOS and Mac Catalyst.
    // This includes the `libclang_rt.osx.a` shipped with Xcode! This means that `compiler-rt`
    // can't statically know whether it's compiled for macOS or Mac Catalyst, and thus this new
    // API (which replaces `__isOSVersionAtLeast`) is needed.
    //
    // In short:
    //      normal  binary calls  normal  compiler-rt --> `__isOSVersionAtLeast` was enough
    //      normal  binary calls zippered compiler-rt --> `__isPlatformVersionAtLeast` required
    //     zippered binary calls zippered compiler-rt --> `__isPlatformOrVariantPlatformVersionAtLeast` called

    // FIXME(madsmtm): `rustc` doesn't support zippered binaries yet, see rust-lang/rust#131216.
    // But once it does, we need the pre-compiled `std` shipped with rustup to be zippered, and thus
    // we also need to handle the `platform` difference here:
    //
    // if cfg!(target_os = "macos") && platform == 2 /* PLATFORM_IOS */ && cfg!(zippered) {
    //     return (version.to_u32() <= current_ios_version()) as i32;
    // }
    //
    // `__isPlatformOrVariantPlatformVersionAtLeast` would also need to be implemented.

    // The base Mach-O platform for the current target.
    const BASE_TARGET_PLATFORM: i32 = if cfg!(target_os = "macos") {
        1 // PLATFORM_MACOS
    } else if cfg!(target_os = "ios") {
        2 // PLATFORM_IOS
    } else if cfg!(target_os = "tvos") {
        3 // PLATFORM_TVOS
    } else if cfg!(target_os = "watchos") {
        4 // PLATFORM_WATCHOS
    } else if cfg!(target_os = "visionos") {
        11 // PLATFORM_VISIONOS
    } else {
        0 // PLATFORM_UNKNOWN
    };
    debug_assert_eq!(
        platform, BASE_TARGET_PLATFORM,
        "invalid platform provided to __isPlatformVersionAtLeast",
    );

    (version <= current_version()) as i32
}

/// 可用性的舊進入點。在使用較舊的 Clang 版本編譯時使用。
// SAFETY: Same as for `__isPlatformVersionAtLeast`.
#[rustc_std_internal_symbol]
#[linkage = "weak"]
pub(super) extern "C" fn __isOSVersionAtLeast(major: i32, minor: i32, subminor: i32) -> i32 {
    let version = pack_i32_os_version(major, minor, subminor);
    (version <= current_version()) as i32
}
