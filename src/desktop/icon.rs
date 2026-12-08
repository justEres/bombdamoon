//! Das Hauptfenster lädt dieselbe Icon-Ressource wie der Explorer. Die beiden
//! Fenstericons werden passend zur DPI des aktuellen Monitors ausgewählt.
use bevy::{
    ecs::system::NonSendMarker,
    prelude::*,
    window::{PrimaryWindow, RawHandleWrapper, WindowScaleFactorChanged},
};
use raw_window_handle::RawWindowHandle;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDpiForWindow(window: isize) -> u32;
    fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
    fn LoadImageW(
        module: isize,
        name: *const u16,
        kind: u32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> isize;
    fn SendMessageW(window: isize, message: u32, wparam: usize, lparam: isize) -> isize;
    fn DestroyIcon(icon: isize) -> i32;
}

#[derive(Default)]
pub(super) struct WindowIcons {
    small: isize,
    large: isize,
}

pub(super) fn set_icon(
    window: Query<(Entity, Ref<RawHandleWrapper>), With<PrimaryWindow>>,
    mut scale_changes: MessageReader<WindowScaleFactorChanged>,
    mut icons: Local<WindowIcons>,
    _main_thread: NonSendMarker,
) {
    let Ok((entity, handle)) = window.single() else {
        return;
    };
    let scale_changed = scale_changes
        .read()
        .fold(false, |found, event| found || event.window == entity);
    if !handle.is_added() && !scale_changed {
        return;
    }
    let RawWindowHandle::Win32(handle) = handle.get_window_handle() else {
        return;
    };

    const RESOURCE_ID: usize = 1;
    const IMAGE_ICON: u32 = 1;
    const WM_SETICON: u32 = 0x0080;
    let hwnd = handle.hwnd.get();
    // SAFETY: Das HWND gehört zum aktuellen Hauptfenster. RESOURCE_ID ist ein
    // Win32-Ressourcenbezeichner. Ersetzt werden nur Icons, die wir selbst besitzen.
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let dpi = GetDpiForWindow(hwnd);
        let WindowIcons { small, large } = &mut *icons;
        for (kind, width_metric, height_metric, previous) in [
            (0, 49, 50, small), // ICON_SMALL, SM_CXSMICON, SM_CYSMICON
            (1, 11, 12, large), // ICON_BIG, SM_CXICON, SM_CYICON
        ] {
            let width = GetSystemMetricsForDpi(width_metric, dpi);
            let height = GetSystemMetricsForDpi(height_metric, dpi);
            let icon = LoadImageW(
                module,
                RESOURCE_ID as *const u16,
                IMAGE_ICON,
                width,
                height,
                0,
            );
            if icon != 0 {
                SendMessageW(hwnd, WM_SETICON, kind, icon);
                if *previous != 0 {
                    DestroyIcon(*previous);
                }
                *previous = icon;
            }
        }
        // Die zwei aktuell verwendeten Handles bleiben bis zum Prozessende gültig.
    }
}
