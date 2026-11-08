//! The screen eyedropper on Windows, as Shotoshot does it: the desktop of every screen is frozen
//! into a picture, which a window shows over all of them, the loupe beside the pointer. A click
//! picks the pixel under the pointer; the key that sends the color to a well picks it for that
//! well; Escape, a right-click or another window taking the focus cancel. The window lives on a
//! thread of its own, with its own message loop, so the editor's window is never re-entered.

use std::cell::RefCell;
use std::sync::mpsc::{self, Receiver};

use asciitect_core::Well;
use eframe::egui::{Context, Key};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, BitBlt, CAPTUREBLT, CLEARTYPE_QUALITY,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DeleteDC, DeleteObject,
    EndPaint, FW_NORMAL, FW_SEMIBOLD, GetDC, GetTextExtentPoint32W, HBITMAP, HDC, HFONT, HGDIOBJ,
    InvalidateRect, MONITOR_DEFAULTTONEAREST, MonitorFromPoint, PAINTSTRUCT, ReleaseDC, SRCCOPY,
    SelectObject, SetBkMode, SetDIBitsToDevice, SetTextColor, TRANSPARENT, TextOutW,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_NUMPAD0, VK_RETURN, VK_RIGHT,
    VK_SHIFT, VK_SPACE, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetSystemMetrics, IDC_CROSS, LoadCursorW, MSG, PostQuitMessage, RegisterClassExW,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOW,
    SetCursor, SetCursorPos, SetForegroundWindow, ShowWindow, TranslateMessage, WA_INACTIVE,
    WM_ACTIVATE, WM_CLOSE, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_PAINT, WM_RBUTTONDOWN, WM_SETCURSOR, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use super::loupe::{self, Area, Layout, Shot, Texts};
use super::{Outcome, Request};
use crate::shortcuts::Binding;

/// Opens the eyedropper on a thread of its own; its outcome comes through the receiver, then the
/// window drawn in `ctx` is asked to paint again.
pub fn start(request: Request, ctx: Context) -> Receiver<Outcome> {
    let (sender, receiver) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("screen eyedropper".into()) // text-ok: a thread name
        .spawn(move || {
            // Physical pixels whatever the scale of each screen, as the editor's window counts.
            unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
            let outcome = match Picture::desktop() {
                Some(picture) => run(picture, &request, true, |_| {}),
                None => Outcome::Cancelled,
            };
            let _ = sender.send(outcome);
            ctx.request_repaint();
        });
    // A thread that could not start drops its sender: the pick ends as cancelled.
    drop(spawned);
    receiver
}

/// A UTF-16 string ended by a zero, as Windows reads one.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// A bitmap of 32 bits a pixel, rows from the top, selected in a memory device context of its
/// own; its pixels are readable.
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    bits: *mut u32,
    width: i32,
    height: i32,
}

impl Surface {
    fn new(width: i32, height: i32) -> Option<Self> {
        let info = info(width, height);
        let mut bits = std::ptr::null_mut();
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let bitmap = CreateDIBSection(
                dc,
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            );
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let previous = SelectObject(dc, bitmap);
            Some(Self {
                dc,
                bitmap,
                previous,
                bits: bits.cast(),
                width,
                height,
            })
        }
    }

    fn pixels(&self) -> &[u32] {
        unsafe { std::slice::from_raw_parts(self.bits, (self.width * self.height) as usize) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// The header of a bitmap of 32 bits a pixel, rows from the top.
fn info(width: i32, height: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// The frozen desktop: its pixels, and where its top-left corner is on the virtual screen.
pub struct Picture {
    surface: Surface,
    shot: Shot,
    origin: (i32, i32),
}

impl Picture {
    /// Every screen as it is now.
    pub fn desktop() -> Option<Self> {
        unsafe {
            let origin = (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
            );
            let (width, height) = (
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_CYVIRTUALSCREEN),
            );
            let surface = Surface::new(width, height)?;
            let screen = GetDC(std::ptr::null_mut());
            if screen.is_null() {
                return None;
            }
            // CAPTUREBLT takes the layered windows too: what the person sees.
            let copied = BitBlt(
                surface.dc,
                0,
                0,
                width,
                height,
                screen,
                origin.0,
                origin.1,
                SRCCOPY | CAPTUREBLT,
            );
            ReleaseDC(std::ptr::null_mut(), screen);
            if copied == 0 {
                return None;
            }
            Some(Self::with(surface, origin))
        }
    }

    /// A picture of `shot`, whose top-left corner is at `origin`.
    #[cfg(test)]
    pub fn of(shot: Shot, origin: (i32, i32)) -> Option<Self> {
        let surface = Surface::new(shot.width, shot.height)?;
        unsafe {
            std::slice::from_raw_parts_mut(surface.bits, shot.pixels.len())
                .copy_from_slice(&shot.pixels);
        }
        Some(Self {
            surface,
            shot,
            origin,
        })
    }

    fn with(surface: Surface, origin: (i32, i32)) -> Self {
        // The fourth byte of a screen copy is undefined: the picture keeps the color only.
        let pixels = surface.pixels().iter().map(|p| p & 0x00FF_FFFF).collect();
        let shot = Shot {
            width: surface.width,
            height: surface.height,
            pixels,
        };
        Self {
            surface,
            shot,
            origin,
        }
    }
}

/// The fonts of the loupe at one scale, and the size of its texts in them.
struct Fonts {
    dpi: u32,
    code: HFONT,
    hint: HFONT,
    texts: Texts,
}

impl Drop for Fonts {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.code);
            DeleteObject(self.hint);
        }
    }
}

/// Everything the window shows and remembers.
struct State {
    picture: Picture,
    /// What is on screen: the picture, the loupe over it.
    back: Surface,
    pointer: (i32, i32),
    layout: Option<Layout>,
    fonts: Option<Fonts>,
    hints: Vec<Vec<u16>>,
    keys: [Option<Binding>; 2],
    /// The window is on screen: it moves the pointer and cancels when it loses the focus.
    shown: bool,
    outcome: Option<Outcome>,
}

thread_local! {
    /// The window of this thread; one at a time.
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// What a message asks once the state is let go: Windows may call the window again from within
/// these, which must find the state free.
enum Reply {
    Default,
    Value(LRESULT),
    Finish(Outcome),
}

/// Shows `picture` and waits for the pick. `script` receives the window before the messages are
/// read: tests post theirs there.
fn run(picture: Picture, request: &Request, shown: bool, script: impl FnOnce(HWND)) -> Outcome {
    let (width, height) = (picture.shot.width, picture.shot.height);
    let Some(back) = Surface::new(width, height) else {
        return Outcome::Cancelled;
    };
    let mut cursor = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut cursor) };
    let origin = picture.origin;
    STATE.with(|state| {
        *state.borrow_mut() = Some(State {
            picture,
            back,
            pointer: (cursor.x - origin.0, cursor.y - origin.1),
            layout: None,
            fonts: None,
            hints: request.hints.iter().map(|h| wide(h)).collect(),
            keys: request.keys,
            shown,
            outcome: None,
        });
    });
    let class = wide("AsciitectScreenEyedropper"); // text-ok: a window class name
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let window_class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        // Already registered by an earlier pick: the class stays as it was.
        RegisterClassExW(&window_class);
        let window = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            origin.0,
            origin.1,
            width,
            height,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if window.is_null() {
            STATE.with(|state| state.borrow_mut().take());
            return Outcome::Cancelled;
        }
        STATE.with(|state| {
            if let Some(state) = state.borrow_mut().as_mut() {
                state.move_to(window, state.pointer);
            }
        });
        if shown {
            ShowWindow(window, SW_SHOW);
            SetForegroundWindow(window);
        }
        script(window);
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    STATE
        .with(|state| state.borrow_mut().take())
        .and_then(|state| state.outcome)
        .unwrap_or(Outcome::Cancelled)
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Answered without the state: Windows sends them from within calls the state makes.
    match message {
        WM_ERASEBKGND => return 1,
        WM_SETCURSOR => {
            unsafe { SetCursor(LoadCursorW(std::ptr::null_mut(), IDC_CROSS)) };
            return 1;
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            return 0;
        }
        _ => {}
    }
    let reply = STATE.with(|state| match state.try_borrow_mut() {
        Ok(mut state) => match state.as_mut() {
            Some(state) => state.handle(window, message, wparam, lparam),
            None => Reply::Default,
        },
        Err(_) => Reply::Default,
    });
    match reply {
        Reply::Default => unsafe { DefWindowProcW(window, message, wparam, lparam) },
        Reply::Value(value) => value,
        Reply::Finish(outcome) => {
            STATE.with(|state| {
                if let Some(state) = state.borrow_mut().as_mut()
                    && state.outcome.is_none()
                {
                    state.outcome = Some(outcome);
                }
            });
            unsafe { DestroyWindow(window) };
            0
        }
    }
}

/// The point a mouse message carries, in the window.
fn point_of(lparam: LPARAM) -> (i32, i32) {
    (
        i32::from((lparam & 0xFFFF) as u16 as i16),
        i32::from(((lparam >> 16) & 0xFFFF) as u16 as i16),
    )
}

/// Whether a key is held down now.
fn held(key: u16) -> bool {
    unsafe { GetKeyState(i32::from(key)) < 0 }
}

/// The virtual key of `key` on Windows; `None` for a key the eyedropper does not read.
fn virtual_key(key: Key) -> Option<u16> {
    let name = key.name();
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && c.is_ascii_alphanumeric()
    {
        return Some(c.to_ascii_uppercase() as u16);
    }
    if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u16>().ok())
        && (1..=24).contains(&n)
    {
        return Some(0x6F + n);
    }
    Some(match key {
        Key::Comma => 0xBC,
        Key::Period => 0xBE,
        Key::Minus => 0xBD,
        Key::Equals => 0xBB,
        Key::OpenBracket => 0xDB,
        Key::CloseBracket => 0xDD,
        Key::Semicolon => 0xBA,
        Key::Slash => 0xBF,
        Key::Backslash => 0xDC,
        Key::Quote => 0xDE,
        Key::Backtick => 0xC0,
        Key::Tab => 0x09,
        Key::Space => 0x20,
        Key::Enter => 0x0D,
        Key::Escape => 0x1B,
        Key::ArrowLeft => 0x25,
        Key::ArrowUp => 0x26,
        Key::ArrowRight => 0x27,
        Key::ArrowDown => 0x28,
        Key::Backspace => 0x08,
        Key::Delete => 0x2E,
        Key::Insert => 0x2D,
        Key::Home => 0x24,
        Key::End => 0x23,
        Key::PageUp => 0x21,
        Key::PageDown => 0x22,
        _ => return None,
    })
}

/// Whether pressing `vk`, with Shift and Ctrl as given, is `binding`.
fn matches(binding: Binding, vk: u16, shift: bool, ctrl: bool) -> bool {
    match binding {
        Binding::Key {
            key,
            command,
            shift: with_shift,
        } => virtual_key(key) == Some(vk) && with_shift == shift && command == ctrl,
        // A digit is the key of the top row, whatever Shift makes of it.
        Binding::Digit {
            digit,
            shift: with_shift,
        } => {
            let top_row = u16::from(b'0') + u16::from(digit);
            let keypad = VK_NUMPAD0 + u16::from(digit);
            (vk == top_row || vk == keypad) && with_shift == shift && !ctrl
        }
        // A typed sign depends on the layout: the loupe has no key for it.
        Binding::Char(_) => false,
    }
}

impl State {
    fn handle(&mut self, window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> Reply {
        match message {
            WM_MOUSEMOVE => {
                self.move_to(window, point_of(lparam));
                Reply::Value(0)
            }
            WM_LBUTTONDOWN => {
                // The pixel clicked, even without a move to it first.
                self.pointer = point_of(lparam);
                self.pick(None)
            }
            WM_RBUTTONDOWN | WM_CLOSE => Reply::Finish(Outcome::Cancelled),
            WM_ACTIVATE if self.shown && (wparam & 0xFFFF) as u32 == WA_INACTIVE => {
                Reply::Finish(Outcome::Cancelled)
            }
            WM_KEYDOWN => self.key(window, wparam as u16),
            WM_PAINT => {
                self.paint(window);
                Reply::Value(0)
            }
            _ => Reply::Default,
        }
    }

    fn key(&mut self, window: HWND, vk: u16) -> Reply {
        let (shift, ctrl) = (held(VK_SHIFT), held(VK_CONTROL));
        for (binding, well) in self.keys.iter().zip([Well::Glyph, Well::Background]) {
            if binding.is_some_and(|b| matches(b, vk, shift, ctrl)) {
                return self.pick(Some(well));
            }
        }
        let step = match vk {
            VK_ESCAPE => return Reply::Finish(Outcome::Cancelled),
            VK_RETURN | VK_SPACE => return self.pick(None),
            VK_LEFT => (-1, 0),
            VK_RIGHT => (1, 0),
            VK_UP => (0, -1),
            VK_DOWN => (0, 1),
            _ => return Reply::Default,
        };
        // One pixel at a time, to aim exactly: the pointer follows.
        let pointer = (self.pointer.0 + step.0, self.pointer.1 + step.1);
        self.move_to(window, pointer);
        if self.shown {
            let origin = self.picture.origin;
            unsafe { SetCursorPos(origin.0 + pointer.0, origin.1 + pointer.1) };
        }
        Reply::Value(0)
    }

    fn pick(&self, well: Option<Well>) -> Reply {
        let rgb = loupe::picked(&self.picture.shot, self.pointer);
        Reply::Finish(Outcome::Picked { rgb, well })
    }

    /// The scale of the screen under the pointer, as dots per inch.
    fn dpi(&self) -> u32 {
        let origin = self.picture.origin;
        let point = POINT {
            x: origin.0 + self.pointer.0,
            y: origin.1 + self.pointer.1,
        };
        let (mut x, mut y) = (96, 96);
        unsafe {
            let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
            if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) != 0 {
                return 96;
            }
        }
        x.max(1)
    }

    /// The fonts at the scale of the screen under the pointer, made again when it changes.
    fn fonts(&mut self) -> &Fonts {
        let dpi = self.dpi();
        if self.fonts.as_ref().is_none_or(|fonts| fonts.dpi != dpi) {
            let face = wide("Segoe UI"); // text-ok: a font name
            let font = |size: i32, weight: u32| unsafe {
                CreateFontW(
                    -(size * dpi as i32 / 96),
                    0,
                    0,
                    0,
                    weight as i32,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    CLEARTYPE_QUALITY as u32,
                    0,
                    face.as_ptr(),
                )
            };
            let (code, hint) = (font(13, FW_SEMIBOLD), font(10, FW_NORMAL));
            let dc = self.back.dc;
            let measure = |font: HFONT, text: &[u16]| unsafe {
                let mut size = SIZE { cx: 0, cy: 0 };
                let previous = SelectObject(dc, font);
                GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32 - 1, &mut size);
                SelectObject(dc, previous);
                (size.cx, size.cy)
            };
            // The widest code there is, so the loupe keeps its width whatever the color.
            let digit = "0123456789ABCDEF" // text-ok: the digits of a color code
                .chars()
                .map(|c| measure(code, &wide(&c.to_string())).0)
                .max()
                .unwrap_or(0);
            let (hash, height) = measure(code, &wide("#")); // text-ok: the mark of a color code
            let texts = Texts {
                code: (hash + 6 * digit, height),
                hints: self.hints.iter().map(|h| measure(hint, h)).collect(),
            };
            self.fonts = Some(Fonts {
                dpi,
                code,
                hint,
                texts,
            });
        }
        self.fonts.as_ref().expect("made above")
    }

    /// Puts the pointer at `pointer` and asks to paint where the loupe was and where it goes.
    fn move_to(&mut self, window: HWND, pointer: (i32, i32)) {
        self.pointer = pointer;
        let (dpi, texts) = {
            let fonts = self.fonts();
            (fonts.dpi, fonts.texts.clone())
        };
        let size = (self.picture.shot.width, self.picture.shot.height);
        let layout = loupe::layout(pointer, size, dpi as f32 / 96.0, &texts);
        // The magnified pixels change with every move, even when the loupe stays put.
        for area in self.layout.iter().map(|l| l.bounds).chain([layout.bounds]) {
            let rect = rect_of(area);
            unsafe { InvalidateRect(window, &rect, 0) };
        }
        self.layout = Some(layout);
    }

    /// Draws `area` of the window into the back surface: the picture, and the loupe over it.
    fn render(&mut self, area: RECT) {
        let dc = self.back.dc;
        unsafe {
            BitBlt(
                dc,
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                self.picture.surface.dc,
                area.left,
                area.top,
                SRCCOPY,
            );
        }
        let Some(layout) = self.layout.clone() else {
            return;
        };
        let pixels = loupe::paint(&self.picture.shot, self.pointer, &layout);
        let b = layout.bounds;
        let header = info(b.w, b.h);
        let rgb = loupe::picked(&self.picture.shot, self.pointer);
        let code = wide(&super::color_code(rgb));
        let (code_font, hint_font) = {
            let fonts = self.fonts();
            (fonts.code, fonts.hint)
        };
        let colorref = |rgb: asciitect_core::Rgb| {
            u32::from(rgb.r) | (u32::from(rgb.g) << 8) | (u32::from(rgb.b) << 16)
        };
        unsafe {
            SetDIBitsToDevice(
                dc,
                b.x,
                b.y,
                b.w as u32,
                b.h as u32,
                0,
                0,
                0,
                b.h as u32,
                pixels.as_ptr().cast(),
                &header,
                DIB_RGB_COLORS,
            );
            SetBkMode(dc, TRANSPARENT as i32);
            let previous = SelectObject(dc, code_font);
            SetTextColor(dc, colorref(loupe::CODE_INK));
            TextOutW(
                dc,
                layout.code.0,
                layout.code.1,
                code.as_ptr(),
                code.len() as i32 - 1,
            );
            SelectObject(dc, hint_font);
            SetTextColor(dc, colorref(loupe::HINT_INK));
            for (line, at) in self.hints.iter().zip(&layout.hints) {
                TextOutW(dc, at.0, at.1, line.as_ptr(), line.len() as i32 - 1);
            }
            SelectObject(dc, previous);
        }
    }

    fn paint(&mut self, window: HWND) {
        unsafe {
            let mut paint: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(window, &mut paint);
            let area = paint.rcPaint;
            self.render(area);
            BitBlt(
                hdc,
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                self.back.dc,
                area.left,
                area.top,
                SRCCOPY,
            );
            EndPaint(window, &paint);
        }
    }
}

fn rect_of(area: Area) -> RECT {
    RECT {
        left: area.x,
        top: area.y,
        right: area.x + area.w,
        bottom: area.y + area.h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::Rgb;
    use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

    /// A picture whose every pixel tells where it is.
    fn picture() -> Picture {
        let (width, height) = (300, 200);
        let pixels = (0..height)
            .flat_map(|y: i32| {
                (0..width).map(move |x: i32| ((x as u32) << 16) | ((y as u32) << 8) | 0x40)
            })
            .collect();
        Picture::of(
            Shot {
                width,
                height,
                pixels,
            },
            (-1000, -700),
        )
        .unwrap()
    }

    fn request(keys: [Option<Binding>; 2]) -> Request {
        Request {
            hints: vec!["Click to pick".into(), "Shift+G: Glyph color".into()], // text-ok: test data
            keys,
        }
    }

    fn lparam(x: i32, y: i32) -> LPARAM {
        ((y as LPARAM) << 16) | (x as LPARAM & 0xFFFF)
    }

    fn post(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) {
        assert_ne!(unsafe { PostMessageW(window, message, wparam, lparam) }, 0);
    }

    #[test]
    fn the_desktop_is_read_whole() {
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let picture = Picture::desktop().expect("the desktop can be read");
        let width = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
        assert_eq!(picture.shot.width, width);
        assert_eq!(
            picture.shot.pixels.len() as i32,
            width * picture.shot.height
        );
        assert!(picture.shot.pixels.iter().all(|p| p >> 24 == 0));
    }

    #[test]
    fn a_click_picks_the_pixel_under_it_even_without_a_move_there() {
        let outcome = run(picture(), &request([None, None]), false, |window| {
            post(window, WM_MOUSEMOVE, 0, lparam(10, 10));
            post(window, WM_LBUTTONDOWN, 0, lparam(120, 45));
        });
        assert_eq!(
            outcome,
            Outcome::Picked {
                rgb: Rgb::new(120, 45, 0x40),
                well: None
            }
        );
    }

    #[test]
    fn the_keys_of_the_wells_pick_for_their_well_and_escape_cancels() {
        let keys = [
            Some(Binding::Key {
                key: Key::G,
                command: false,
                shift: false,
            }),
            Some(Binding::Key {
                key: Key::F7,
                command: false,
                shift: false,
            }),
        ];
        for (vk, expected) in [
            (u16::from(b'G'), Some(Well::Glyph)),
            (0x76, Some(Well::Background)),
        ] {
            let outcome = run(picture(), &request(keys), false, |window| {
                post(window, WM_MOUSEMOVE, 0, lparam(30, 20));
                post(window, WM_KEYDOWN, WPARAM::from(vk), 0);
            });
            assert_eq!(
                outcome,
                Outcome::Picked {
                    rgb: Rgb::new(30, 20, 0x40),
                    well: expected
                }
            );
        }
        let outcome = run(picture(), &request(keys), false, |window| {
            post(window, WM_KEYDOWN, WPARAM::from(VK_ESCAPE), 0);
        });
        assert_eq!(outcome, Outcome::Cancelled);
        let outcome = run(picture(), &request(keys), false, |window| {
            post(window, WM_MOUSEMOVE, 0, lparam(30, 20));
            post(window, WM_KEYDOWN, WPARAM::from(VK_RIGHT), 0);
            post(window, WM_KEYDOWN, WPARAM::from(VK_DOWN), 0);
            post(window, WM_KEYDOWN, WPARAM::from(VK_RETURN), 0);
        });
        assert_eq!(
            outcome,
            Outcome::Picked {
                rgb: Rgb::new(31, 21, 0x40),
                well: None
            },
            "the arrows move one pixel at a time"
        );
    }

    #[test]
    fn the_window_shows_the_picture_with_the_loupe_over_it() {
        let outcome = run(picture(), &request([None, None]), false, |window| {
            STATE.with(|state| {
                let mut state = state.borrow_mut();
                let state = state.as_mut().unwrap();
                state.move_to(window, (60, 50));
                state.render(RECT {
                    left: 0,
                    top: 0,
                    right: 300,
                    bottom: 200,
                });
                let layout = state.layout.clone().unwrap();
                let shown = state.back.pixels();
                let at = |x: i32, y: i32| shown[(y * 300 + x) as usize] & 0x00FF_FFFF;
                let b = layout.bounds;
                // Off the loupe, the picture as it was.
                assert_eq!(at(5, 190), (5 << 16) | (190 << 8) | 0x40);
                assert!(!(b.contains(5, 190)));
                // In the loupe, the pixel picked, magnified, in the middle of the square.
                let middle = (
                    layout.grid.x + loupe::CELLS / 2 * layout.zoom + layout.zoom / 2,
                    layout.grid.y + loupe::CELLS / 2 * layout.zoom + layout.zoom / 2,
                );
                assert_eq!(at(middle.0, middle.1), (60 << 16) | (50 << 8) | 0x40);
                // Its right neighbour one magnified pixel to the right.
                assert_eq!(
                    at(middle.0 + layout.zoom, middle.1),
                    (61 << 16) | (50 << 8) | 0x40
                );
                // The code is written in the loupe: some of its pixels are light.
                let code_height = state.fonts.as_ref().unwrap().texts.code.1;
                let light = (layout.code.1..layout.code.1 + code_height)
                    .flat_map(|y| (layout.code.0..b.x + b.w).map(move |x| (x, y)))
                    .filter(|(x, y)| at(*x, *y) & 0xFF > 0x80)
                    .count();
                assert!(light > 0, "no code written");
            });
            post(window, WM_KEYDOWN, WPARAM::from(VK_ESCAPE), 0);
        });
        assert_eq!(outcome, Outcome::Cancelled);
    }

    #[test]
    fn every_key_of_the_shortcut_table_reaches_the_eyedropper() {
        for action in crate::shortcuts::Action::ALL {
            for binding in action.keys().into_iter().flatten() {
                if let Binding::Key { key, .. } = binding {
                    assert!(virtual_key(key).is_some(), "{action:?} {binding:?}");
                }
            }
        }
        assert_eq!(virtual_key(Key::G), Some(u16::from(b'G')));
        assert_eq!(virtual_key(Key::Num4), Some(u16::from(b'4')));
        assert_eq!(virtual_key(Key::F1), Some(0x70));
        let binding = Binding::Key {
            key: Key::B,
            command: false,
            shift: true,
        };
        assert!(matches(binding, u16::from(b'B'), true, false));
        assert!(!matches(binding, u16::from(b'B'), false, false));
        assert!(!matches(binding, u16::from(b'B'), true, true));
        // A digit is heard on the top row and on the keypad; a sign never.
        let three = Binding::Digit {
            digit: 3,
            shift: false,
        };
        assert!(matches(three, u16::from(b'3'), false, false));
        assert!(matches(three, VK_NUMPAD0 + 3, false, false));
        assert!(!matches(three, VK_NUMPAD0 + 4, false, false));
        assert!(!matches(Binding::Char('<'), u16::from(b'<'), false, false));
    }
}
