use super::{Item, Tray};
use std::{ptr::null_mut, sync::mpsc};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

const TRAY: u32 = WM_APP + 17;
const RELOAD: u32 = TRAY + 1;
unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: dispatch is confined to the hidden tray window's owner thread.
    unsafe {
        if msg == TRAY || msg == RegisterWindowMessageW(w!("TaskbarCreated")) {
            PostMessageW(null_mut(), if msg == TRAY { TRAY } else { RELOAD }, wp, lp);
            return 0;
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}
fn popup(hwnd: HWND, item: &Item) {
    // SAFETY: the owner thread keeps its window and menu alive through tracking.
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        for (idx, label) in item.labels().iter().enumerate() {
            let text: Vec<u16> = label.encode_utf16().chain([0]).collect();
            AppendMenuW(
                menu,
                if label.is_empty() {
                    MF_SEPARATOR
                } else {
                    MF_STRING
                },
                idx + 1,
                text.as_ptr(),
            );
        }
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            null_mut(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        item.dispatch(id);
    }
}
pub(super) fn start(item: Item) -> Option<mpsc::Receiver<u32>> {
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("tray".into())
        .spawn(move || {
            // SAFETY: this thread owns the hidden window, PNG-backed HICON and
            // shell registration. The channel provides a shutdown message target.
            unsafe {
                let instance = GetModuleHandleW(std::ptr::null());
                let class = WNDCLASSW {
                    hInstance: instance,
                    lpfnWndProc: Some(procedure),
                    lpszClassName: w!("OvenlingTrayWindow"),
                    ..Default::default()
                };
                RegisterClassW(&class);
                let hwnd = CreateWindowExW(
                    WS_EX_TOOLWINDOW,
                    class.lpszClassName,
                    class.lpszClassName,
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    null_mut(),
                    null_mut(),
                    instance,
                    std::ptr::null(),
                );
                if hwnd.is_null() {
                    return;
                }
                let mut bytes = item.png.to_owned();
                let handle = CreateIconFromResourceEx(
                    bytes.as_mut_ptr(),
                    bytes.len() as u32,
                    1,
                    0x00030000,
                    0,
                    0,
                    0,
                );
                let mut icon = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: hwnd,
                    uID: 1,
                    uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                    uCallbackMessage: TRAY,
                    hIcon: if handle.is_null() {
                        LoadIconW(instance, 1usize as _)
                    } else {
                        handle
                    },
                    ..Default::default()
                };
                for (cell, c) in icon.szTip.iter_mut().zip(item.title.encode_utf16()) {
                    *cell = c;
                }
                Shell_NotifyIconW(NIM_ADD, &icon);
                if tx.send(GetCurrentThreadId()).is_ok() {
                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                        match msg.message {
                            TRAY if msg.hwnd.is_null() => match msg.lParam as u32 {
                                WM_LBUTTONUP => item.dispatch(1),
                                WM_RBUTTONUP | WM_CONTEXTMENU => popup(hwnd, &item),
                                _ => {}
                            },
                            RELOAD => {
                                Shell_NotifyIconW(NIM_ADD, &icon);
                            }
                            _ => {
                                DispatchMessageW(&msg);
                            }
                        }
                    }
                }
                Shell_NotifyIconW(NIM_DELETE, &icon);
                if !handle.is_null() {
                    DestroyIcon(handle);
                }
                DestroyWindow(hwnd);
                UnregisterClassW(class.lpszClassName, instance);
            }
        })
        .ok()?;
    Some(rx)
}
impl Drop for Tray {
    fn drop(&mut self) {
        if let Some(rx) = self.thread.take()
            && let Ok(id) = rx.recv()
        {
            // SAFETY: the tray thread owns a message queue until WM_QUIT.
            unsafe {
                PostThreadMessageW(id, WM_QUIT, 0, 0);
            }
        }
    }
}
