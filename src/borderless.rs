use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows_sys::Win32::UI::Controls::MARGINS;

use crate::journal;

pub fn apply(window: &impl HasWindowHandle) {
    let hwnd = match window.window_handle().map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get() as HWND,
        Ok(_) => return,
        Err(error) => {
            journal::error("fenêtre introuvable pour retirer la bordure", error);
            return;
        }
    };
    set(hwnd, DWMWA_BORDER_COLOR as u32, DWMWA_COLOR_NONE);
    set(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE as u32, DWMWCP_DONOTROUND as u32);
    let no_frame = MARGINS {
        cxLeftWidth: 0,
        cxRightWidth: 0,
        cyTopHeight: 0,
        cyBottomHeight: 0,
    };
    let result = unsafe { DwmExtendFrameIntoClientArea(hwnd, &no_frame) };
    if result < 0 {
        journal::error("ombre de fenêtre non retirée", format!("{result:#x}"));
    }
}

fn set(hwnd: HWND, attribute: u32, value: u32) {
    let result = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            attribute,
            (&value as *const u32).cast(),
            size_of::<u32>() as u32,
        )
    };
    if result < 0 {
        journal::error("attribut DWM refusé", format!("{attribute} -> {result:#x}"));
    }
}
