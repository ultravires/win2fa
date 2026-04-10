//! Windows 剪贴板（Unicode 文本），仅依赖 `windows` crate。
use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE, GMEM_ZEROINIT};

const CF_UNICODETEXT: u32 = 13;

pub fn set_clipboard_text(text: &str) -> windows::core::Result<()> {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    let size = wide.len() * std::mem::size_of::<u16>();

    unsafe {
        OpenClipboard(HWND::default())?;
        EmptyClipboard()?;

        let hmem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, size)?;

        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            let _ = GlobalFree(hmem);
            let _ = CloseClipboard();
            return Err(windows::core::Error::from_win32());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr as *mut u16, wide.len());
        let _ = GlobalUnlock(hmem);

        SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0))?;
        CloseClipboard()?;
    }
    Ok(())
}
