//! Der Zeiger muss auch außerhalb des Hauptfensters erreichbar bleiben.
//! Winit liefert dort keine CursorMoved-Ereignisse. Deshalb fragen wir für
//! native Desktop-Steuerung die kleine Plattform-API ab; Tests injizieren Werte.
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(super) struct DesktopPointer {
    pub enabled: bool,
    pub position: Option<Vec2>,
    pub left_down: bool,
    pub native_available: bool,
}

pub(super) fn sample(mut pointer: ResMut<DesktopPointer>) {
    if !pointer.enabled {
        return;
    }
    if let Some((position, left_down)) = platform_position() {
        pointer.position = Some(position);
        pointer.left_down = left_down;
        pointer.native_available = true;
    } else {
        pointer.native_available = false;
    }
}

#[cfg(target_os = "windows")]
// API: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getcursorpos
fn platform_position() -> Option<(Vec2, bool)> {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
        fn GetAsyncKeyState(key: i32) -> i16;
    }
    let mut point = Point { x: 0, y: 0 };
    // SAFETY: user32 fills a valid stack POINT; no retained pointer or shared state.
    unsafe {
        if GetCursorPos(&mut point) == 0 {
            None
        } else {
            Some((
                Vec2::new(point.x as f32, point.y as f32),
                GetAsyncKeyState(1) < 0,
            ))
        }
    }
}

#[cfg(target_os = "linux")]
fn platform_position() -> Option<(Vec2, bool)> {
    use std::{
        cell::RefCell,
        ffi::{c_char, c_int, c_uint, c_ulong, c_void},
    };
    #[link(name = "X11")]
    unsafe extern "C" {
        fn XOpenDisplay(name: *const c_char) -> *mut c_void;
        fn XCloseDisplay(display: *mut c_void) -> c_int;
        fn XDefaultRootWindow(display: *mut c_void) -> c_ulong;
        fn XQueryPointer(
            display: *mut c_void,
            window: c_ulong,
            root: *mut c_ulong,
            child: *mut c_ulong,
            root_x: *mut c_int,
            root_y: *mut c_int,
            win_x: *mut c_int,
            win_y: *mut c_int,
            mask: *mut c_uint,
        ) -> c_int;
    }
    struct Connection(*mut c_void);
    impl Drop for Connection {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: this TLS owner closes its own Xlib connection once.
                unsafe {
                    XCloseDisplay(self.0);
                }
            }
        }
    }
    // Each Bevy worker uses its own X connection, so Xlib state is never shared
    // between workers and no global XInitThreads side effects are required.
    thread_local! {static DISPLAY:RefCell<Option<Connection>>=const {RefCell::new(None)};}
    DISPLAY.with(|slot| {
        let mut connection = slot.borrow_mut();
        if connection.is_none() {
            // SAFETY: null selects DISPLAY; this connection remains owned by TLS.
            *connection = Some(Connection(unsafe { XOpenDisplay(std::ptr::null()) }));
        }
        let display = connection.as_ref()?.0;
        if display.is_null() {
            return None;
        }
        let (mut root, mut child, mut rx, mut ry, mut wx, mut wy, mut mask) = (0, 0, 0, 0, 0, 0, 0);
        // SAFETY: all out-pointers refer to valid stack values for this call.
        let found = unsafe {
            XQueryPointer(
                display,
                XDefaultRootWindow(display),
                &mut root,
                &mut child,
                &mut rx,
                &mut ry,
                &mut wx,
                &mut wy,
                &mut mask,
            )
        };
        (found != 0).then_some((Vec2::new(rx as f32, ry as f32), mask & (1 << 8) != 0))
    })
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn platform_position() -> Option<(Vec2, bool)> {
    None
}

#[cfg(target_os = "linux")]
type InputShapeWindows<'w, 's> = Query<
    'w,
    's,
    (
        &'static super::Companion,
        &'static bevy::window::RawHandleWrapper,
        &'static bevy::window::CursorOptions,
    ),
    Or<(
        Added<bevy::window::RawHandleWrapper>,
        Changed<bevy::window::CursorOptions>,
    )>,
>;

/// X11 unterstützt Winit-Hit-Testing nicht. Unsichtbare Wolken und Raketen
/// erhalten dort eine leere Eingabeform, sichtbare Wolken ihre normale Form.
/// X.Org API: https://www.x.org/docs/Xext/shapelib.pdf
#[cfg(target_os = "linux")]
pub(super) fn sync_input_shape(handles: InputShapeWindows) {
    use raw_window_handle::RawWindowHandle;
    use std::ffi::{c_char, c_int, c_ulong, c_void};
    #[link(name = "X11")]
    unsafe extern "C" {
        fn XOpenDisplay(name: *const c_char) -> *mut c_void;
        fn XCloseDisplay(display: *mut c_void) -> c_int;
        fn XFlush(display: *mut c_void) -> c_int;
    }
    #[link(name = "Xext")]
    unsafe extern "C" {
        fn XShapeQueryExtension(
            display: *mut c_void,
            event_base: *mut c_int,
            error_base: *mut c_int,
        ) -> c_int;
        fn XShapeCombineMask(
            display: *mut c_void,
            window: c_ulong,
            kind: c_int,
            x: c_int,
            y: c_int,
            pixmap: c_ulong,
            operation: c_int,
        );
        fn XShapeCombineRectangles(
            display: *mut c_void,
            window: c_ulong,
            kind: c_int,
            x: c_int,
            y: c_int,
            rectangles: *const c_void,
            count: c_int,
            operation: c_int,
            ordering: c_int,
        );
    }
    for (kind, handle, cursor) in &handles {
        if *kind == super::Companion::Sky {
            continue;
        }
        let id = match handle.get_window_handle() {
            RawWindowHandle::Xlib(window) => window.window as c_ulong,
            RawWindowHandle::Xcb(window) => window.window.get() as c_ulong,
            _ => continue,
        };
        // SAFETY: this one-shot connection is owned by this invocation. Window
        // IDs are server-global and belong to the still-live RawHandleWrapper.
        unsafe {
            let display = XOpenDisplay(std::ptr::null());
            if display.is_null() {
                continue;
            }
            let (mut event, mut error) = (0, 0);
            if XShapeQueryExtension(display, &mut event, &mut error) != 0 {
                // ShapeInput=2, ShapeSet=0, Unsorted=0; zero rectangles = no input.
                if cursor.hit_test {
                    XShapeCombineMask(display, id, 2, 0, 0, 0, 0);
                } else {
                    XShapeCombineRectangles(display, id, 2, 0, 0, std::ptr::null(), 0, 0, 0);
                }
                XFlush(display);
            }
            XCloseDisplay(display);
        }
    }
}
