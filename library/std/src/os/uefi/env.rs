//! `std::env` 模組中基本功能的 UEFI 特定擴充功能

#![unstable(feature = "uefi_std", issue = "100499")]

use crate::ffi::c_void;
use crate::ptr::NonNull;
use crate::sync::atomic::{Atomic, AtomicBool, AtomicPtr, Ordering};

static SYSTEM_TABLE: Atomic<*mut c_void> = AtomicPtr::new(crate::ptr::null_mut());
static IMAGE_HANDLE: Atomic<*mut c_void> = AtomicPtr::new(crate::ptr::null_mut());
// Flag to check if BootServices are still valid.
// Start with assuming that they are not available
static BOOT_SERVICES_FLAG: Atomic<bool> = AtomicBool::new(false);

/// 初始化全域系統表和映像句柄指標。
///
/// 標準函式庫需要存取 UEFI 系統表和應用程式映像句柄才能運作。
/// 這些資訊透過應用程式進入點提供給 UEFI 應用程式。呼叫 `init_globals()` 後，
/// 這些指標會被標準函式庫保留以供未來使用。因此，必須在使用任何標準函式庫服務之前呼叫此函式。
///
/// 這些指標不會暴露給此應用程式以外的任何實體，且一旦應用程式退出，
/// 保證這些指標不會再被解參考。
///
/// 呼叫者必須確保這些指標在整個應用程式的生命週期內有效。特別是，在載入了
/// 標準函式庫的應用程式期間，不得退出 UEFI 啟動服務。
///
/// # SAFETY
/// 多次呼叫此函式將會 panic。
pub(crate) unsafe fn init_globals(handle: NonNull<c_void>, system_table: NonNull<c_void>) {
    IMAGE_HANDLE
        .compare_exchange(
            crate::ptr::null_mut(),
            handle.as_ptr(),
            Ordering::Release,
            Ordering::Acquire,
        )
        .unwrap();
    SYSTEM_TABLE
        .compare_exchange(
            crate::ptr::null_mut(),
            system_table.as_ptr(),
            Ordering::Release,
            Ordering::Acquire,
        )
        .unwrap();
    BOOT_SERVICES_FLAG.store(true, Ordering::Release)
}

/// 取得系統表指標。
///
/// 若需要使用 `BootServices`，請改用 [`boot_services`][boot_services]，因為它會執行一些額外的檢查。
///
/// 注意：若系統表或映像句柄未初始化，此函式將會 panic。
pub fn system_table() -> NonNull<c_void> {
    try_system_table().unwrap()
}

/// 取得映像句柄指標。
///
/// 注意：若系統表或映像句柄未初始化，此函式將會 panic。
pub fn image_handle() -> NonNull<c_void> {
    try_image_handle().unwrap()
}

/// 取得啟動服務指標。
///
/// 此函式也會檢查 `ExitBootServices` 是否已被呼叫。
pub fn boot_services() -> Option<NonNull<c_void>> {
    if BOOT_SERVICES_FLAG.load(Ordering::Acquire) {
        let system_table: NonNull<r_efi::efi::SystemTable> = try_system_table()?.cast();
        let boot_services = unsafe { (*system_table.as_ptr()).boot_services };
        NonNull::new(boot_services).map(|x| x.cast())
    } else {
        None
    }
}

/// 取得系統表指標。
///
/// 此函式主要供不適合 panic 的場合使用。
pub(crate) fn try_system_table() -> Option<NonNull<c_void>> {
    NonNull::new(SYSTEM_TABLE.load(Ordering::Acquire))
}

/// 取得系統句柄指標。
///
/// 此函式主要供不適合 panic 的場合使用。
pub(crate) fn try_image_handle() -> Option<NonNull<c_void>> {
    NonNull::new(IMAGE_HANDLE.load(Ordering::Acquire))
}

pub(crate) fn disable_boot_services() {
    BOOT_SERVICES_FLAG.store(false, Ordering::Release)
}
