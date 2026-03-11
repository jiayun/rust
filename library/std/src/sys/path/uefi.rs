#![forbid(unsafe_op_in_unsafe_fn)]
use crate::ffi::OsStr;
use crate::io;
use crate::path::{Path, PathBuf, Prefix};
use crate::sys::pal::helpers;
use crate::sys::unsupported_err;

const FORWARD_SLASH: u8 = b'/';
const COLON: u8 = b':';

#[inline]
pub fn is_sep_byte(b: u8) -> bool {
    b == b'\\'
}

#[inline]
pub fn is_verbatim_sep(b: u8) -> bool {
    b == b'\\'
}

pub fn parse_prefix(_: &OsStr) -> Option<Prefix<'_>> {
    None
}

pub const HAS_PREFIXES: bool = true;
pub const MAIN_SEP_STR: &str = "\\";
pub const MAIN_SEP: char = '\\';

/// UEFI 路徑有 4 種類型：
///
/// 1. 絕對 Shell 路徑：使用 shell 映射（例如：`FS0:`）。若 UEFI shell 不存在則此類型不存在。
///    可透過 `:` 識別。
///    例如：FS0:\abc\run.efi
///
/// 2. 絕對裝置路徑：這是我們所需要的類型。
///    可透過 `/` 識別。
///    例如：PciRoot(0x0)/Pci(0x1,0x1)/Ata(Secondary,Slave,0x0)/\abc\run.efi
///
/// 3：相對根路徑：相對於當前磁碟區的路徑。
///    將以 `\` 開頭。
///    例如：\abc\run.efi
///
/// 4：相對路徑
///    例如：run.efi
///
/// 此演算法主要取自 edk2 UEFI shell 實作，相當簡單——按順序檢查路徑類型。
///
/// 絕對 Shell 路徑中的磁碟區映射（不含路徑的其餘部分）可使用
/// `EFI_SHELL->GetDevicePathFromMap` 轉換為裝置路徑協議。
/// 路徑的其餘部分（相對根路徑）可直接附加到剩餘路徑。
///
/// 對於相對根路徑，我們取得當前磁碟區（Shell 映射或裝置路徑協議形式），
/// 並將其與相對根路徑連接。然後遞迴呼叫此函數以解析 Shell 映射（若存在）。
///
/// 對於相對路徑，我們使用當前工作目錄來構建新路徑，
/// 並遞迴呼叫此函數以解析 Shell 映射（若存在）。
///
/// 最終，我們得到第 2 種形式，即絕對裝置路徑，可用於一般 UEFI API，
/// 例如檔案、處理程序等。
/// 例如：PciRoot(0x0)/Pci(0x1,0x1)/Ata(Secondary,Slave,0x0)/\abc\run.efi
pub(crate) fn absolute(path: &Path) -> io::Result<PathBuf> {
    // Absolute Shell Path
    if path.as_os_str().as_encoded_bytes().contains(&COLON) {
        let mut path_components = path.components();
        // Since path is not empty, it has at least one Component
        let prefix = path_components.next().unwrap();

        let dev_path = helpers::get_device_path_from_map(prefix.as_ref())?;
        let mut dev_path_text = dev_path.to_text().map_err(|_| unsupported_err())?;

        // UEFI Shell does not seem to end device path with `/`
        if *dev_path_text.as_encoded_bytes().last().unwrap() != FORWARD_SLASH {
            dev_path_text.push("/");
        }

        let mut ans = PathBuf::from(dev_path_text);
        ans.push(path_components);

        return Ok(ans);
    }

    // Absolute Device Path
    if path.as_os_str().as_encoded_bytes().contains(&FORWARD_SLASH) {
        return Ok(path.to_path_buf());
    }

    // cur_dir() always returns something
    let cur_dir = crate::env::current_dir().unwrap();
    let mut path_components = path.components();

    // Relative Root
    if path_components.next().unwrap() == crate::path::Component::RootDir {
        let mut ans = PathBuf::new();
        ans.push(cur_dir.components().next().unwrap());
        ans.push(path_components);
        return absolute(&ans);
    }

    absolute(&cur_dir.join(path))
}

pub(crate) fn is_absolute(path: &Path) -> bool {
    let temp = path.as_os_str().as_encoded_bytes();
    temp.contains(&COLON) || temp.contains(&FORWARD_SLASH)
}
