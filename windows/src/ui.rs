use super::*;
use windows_sys::Win32::UI::Controls::{
    DRAWITEMSTRUCT, ODS_DISABLED, ODS_FOCUS, ODS_SELECTED, TOOLTIPS_CLASSW, TTF_IDISHWND,
    TTF_SUBCLASS, TTM_ADDTOOLW, TTS_ALWAYSTIP, TTTOOLINFOW,
};

pub const SERVERS: i32 = 100;
pub const BACK: i32 = 101;
pub const RELOAD: i32 = 102;
pub const OPEN: i32 = 103;
pub const PIN: i32 = 104;
pub const FULL: i32 = 105;
pub const EXIT: i32 = 106;
pub const RETRY: i32 = 107;
pub const CHOOSE: i32 = 108;
pub const RUNTIME: i32 = 109;

const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | g << 8 | b << 16
}
const INK: u32 = rgb(9, 20, 31);
const SURFACE: u32 = rgb(17, 34, 51);
const EDGE: u32 = rgb(51, 75, 96);
const MINT: u32 = rgb(116, 235, 218);
const WHITE: u32 = rgb(241, 248, 255);
const MUTED: u32 = rgb(169, 192, 212);
const TEAL: u32 = rgb(18, 60, 62);

#[derive(Default)]
struct Notice {
    title: String,
    body: String,
    failed: bool,
    runtime: bool,
}
thread_local! { static NOTICE: RefCell<Notice> = RefCell::new(Notice::default()); }

pub unsafe fn notice(hwnd: HWND, title: String, body: String, failed: bool, runtime: bool) {
    NOTICE.set(Notice {
        title,
        body,
        failed,
        runtime,
    });
    InvalidateRect(hwnd, null(), 1);
}

pub unsafe fn px(hwnd: HWND, n: i32) -> i32 {
    (n * GetDpiForWindow(hwnd).max(1) as i32 + 48) / 96
}

pub unsafe fn controls(hwnd: HWND) {
    let tips = CreateWindowExW(
        WS_EX_TOPMOST,
        TOOLTIPS_CLASSW,
        null(),
        WS_POPUP | TTS_ALWAYSTIP,
        0,
        0,
        0,
        0,
        hwnd,
        null_mut(),
        instance(),
        null(),
    );
    for (id, label, hint) in [
        (
            SERVERS,
            "Choose server",
            w!("Choose or add a server (Ctrl+L)"),
        ),
        (BACK, "Back", w!("Go back (Alt+Left)")),
        (RELOAD, "Reload", w!("Reload (Ctrl+R or F5)")),
        (OPEN, "Browser", w!("Open this page in your browser")),
        (PIN, "Pin", w!("Keep on top or unpin")),
        (FULL, "Full screen", w!("Full screen (F11)")),
        (EXIT, "Exit full screen   ·   F11", w!("Leave full screen")),
        (RETRY, "Retry", w!("Reconnect")),
        (CHOOSE, "Choose server", w!("Open saved servers")),
        (
            RUNTIME,
            "Get WebView2",
            w!("Get the Microsoft WebView2 runtime"),
        ),
    ] {
        let button = CreateWindowExW(
            0,
            w!("BUTTON"),
            wide(label).as_ptr(),
            WS_TABSTOP | WS_CHILD | BS_OWNERDRAW as u32,
            0,
            0,
            1,
            1,
            hwnd,
            id as _,
            instance(),
            null(),
        );
        let tool = TTTOOLINFOW {
            cbSize: size_of::<TTTOOLINFOW>() as u32,
            uFlags: TTF_IDISHWND | TTF_SUBCLASS,
            hwnd,
            uId: button as usize,
            lpszText: hint as _,
            ..Default::default()
        };
        SendMessageW(tips, TTM_ADDTOOLW, 0, &tool as *const _ as isize);
    }
}

pub unsafe fn arrange(hwnd: HWND, full: bool) -> windows::Win32::Foundation::RECT {
    let mut client = RECT::default();
    GetClientRect(hwnd, &mut client);
    let unit = |n| px(hwnd, n);
    let width = client.right;
    let place = |id: i32, x: i32, y: i32, w: i32, h: i32, show: bool| {
        let item = GetDlgItem(hwnd, id);
        if show {
            MoveWindow(item, x, y, w, h, 1);
        }
        if (IsWindowVisible(item) != 0) != show {
            ShowWindow(item, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    };
    let top = unit(if full { 24 } else { 60 });
    place(EXIT, 0, 0, width, top, full);
    let mut right = width - unit(10);
    for (id, w) in [(FULL, 96), (PIN, 64), (OPEN, 82), (RELOAD, 72), (BACK, 58)] {
        right -= unit(w);
        place(id, right, unit(11), unit(w), unit(38), !full);
        right -= unit(5);
    }
    let x = unit(141);
    place(
        SERVERS,
        x,
        unit(6),
        (right - x - unit(4)).min(unit(360)).max(unit(80)),
        unit(48),
        !full,
    );
    NOTICE.with_borrow(|n| {
        let left = (width - unit(if n.runtime { 382 } else { 236 })) / 2;
        let y = (client.bottom + top) / 2 + unit(32);
        place(RETRY, left, y, unit(88), unit(38), n.failed);
        place(CHOOSE, left + unit(96), y, unit(140), unit(38), n.failed);
        place(RUNTIME, left + unit(244), y, unit(138), unit(38), n.runtime);
    });
    windows::Win32::Foundation::RECT {
        left: 0,
        top,
        right: width,
        bottom: client.bottom.max(top),
    }
}

unsafe fn brush(dc: HDC, color: u32) -> HBRUSH {
    SetDCBrushColor(dc, color);
    GetStockObject(DC_BRUSH)
}

pub unsafe fn panel_color(msg: u32, w: usize) -> isize {
    let dc = w as HDC;
    // Dialog manager requires a persistent brush returned to the caller.
    match msg {
        WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            let color = if msg == WM_CTLCOLOREDIT || msg == WM_CTLCOLORLISTBOX {
                SURFACE
            } else {
                INK
            };
            SetTextColor(dc, WHITE);
            SetBkColor(dc, color);
            return brush(dc, color) as isize;
        }
        _ => 0,
    }
}

unsafe fn text(dc: HDC, s: &str, mut r: RECT, height: i32, bold: bool, color: u32, flags: u32) {
    let font = CreateFontW(
        -height,
        0,
        0,
        0,
        if bold { 600 } else { 400 },
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        0,
        0,
        CLEARTYPE_QUALITY as u32,
        0,
        w!("Segoe UI"),
    );
    let old = SelectObject(dc, font);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, color);
    DrawTextW(
        dc,
        wide(s).as_ptr(),
        -1,
        &mut r,
        flags | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
    SelectObject(dc, old);
    DeleteObject(font);
}

pub unsafe fn draw_button(hwnd: HWND, l: isize) {
    if l == 0 {
        return;
    }
    let item = &*(l as *const DRAWITEMSTRUCT);
    let dc = item.hDC;
    let id = item.CtlID as i32;
    let s = control_text(item.hwndItem);
    let unit = |n| px(hwnd, n);
    let rect = item.rcItem;
    let focus = item.itemState & ODS_FOCUS != 0;
    let accent = id == SERVERS || id == RETRY || (id == PIN && s == "Unpin");
    let pressed = item.itemState & ODS_SELECTED != 0;
    let old = SaveDC(dc);
    FillRect(dc, &rect, brush(dc, INK));
    let shape = CreateRoundRectRgn(0, 0, rect.right + 1, rect.bottom + 1, unit(14), unit(14));
    let fill = if pressed {
        rgb(39, 82, 99)
    } else if accent {
        TEAL
    } else {
        SURFACE
    };
    FillRgn(dc, shape, brush(dc, fill));
    FrameRgn(
        dc,
        shape,
        brush(
            dc,
            if focus {
                MINT
            } else if accent {
                rgb(50, 130, 127)
            } else {
                EDGE
            },
        ),
        1,
        1,
    );
    DeleteObject(shape);
    let single = DT_SINGLELINE | DT_VCENTER;
    if id == SERVERS {
        let (name, origin) = s.split_once('\n').unwrap_or((&s, ""));
        let mut r = RECT {
            left: unit(12),
            right: rect.right - unit(26),
            top: unit(3),
            bottom: unit(25),
        };
        text(dc, name, r, unit(15), true, MINT, single);
        r.top = unit(23);
        r.bottom = unit(44);
        text(dc, origin, r, unit(12), false, MUTED, single);
        text(
            dc,
            "▾",
            RECT {
                left: rect.right - unit(27),
                ..rect
            },
            unit(17),
            false,
            MINT,
            single | DT_CENTER,
        );
    } else {
        let color = if item.itemState & ODS_DISABLED != 0 {
            rgb(107, 130, 150)
        } else if accent {
            MINT
        } else {
            WHITE
        };
        text(
            dc,
            &s,
            rect,
            unit(if id == EXIT { 12 } else { 14 }),
            true,
            color,
            single | DT_CENTER,
        );
    }
    RestoreDC(dc, old);
}

pub unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut rect = RECT::default();
    GetClientRect(hwnd, &mut rect);
    FillRect(dc, &rect, brush(dc, INK));
    let unit = |n| px(hwnd, n);
    let full = IsWindowVisible(GetDlgItem(hwnd, EXIT)) != 0;
    let top = unit(if full { 24 } else { 60 });
    if !full {
        DrawIconEx(
            dc,
            unit(12),
            unit(14),
            LoadIconW(instance(), 101 as _),
            unit(32),
            unit(32),
            0,
            null_mut(),
            DI_NORMAL,
        );
        text(
            dc,
            "CartoLite",
            RECT {
                left: unit(52),
                bottom: top,
                ..rect
            },
            unit(18),
            true,
            WHITE,
            DT_SINGLELINE | DT_VCENTER,
        );
        FillRect(
            dc,
            &RECT {
                top: top - 1,
                bottom: top,
                ..rect
            },
            brush(dc, EDGE),
        );
    }
    NOTICE.with_borrow(|n| {
        if n.title.is_empty() {
            return;
        }
        let cy = (rect.bottom + top) / 2;
        let side = ((rect.right - unit(480)) / 2).max(unit(8));
        let r = RECT {
            left: side,
            right: rect.right - side,
            top: cy - unit(65),
            bottom: cy - unit(31),
        };
        text(
            dc,
            &n.title,
            r,
            unit(22),
            true,
            WHITE,
            DT_SINGLELINE | DT_CENTER,
        );
        text(
            dc,
            &n.body,
            RECT {
                top: cy - unit(22),
                bottom: cy + unit(28),
                ..r
            },
            unit(14),
            false,
            MUTED,
            DT_CENTER | DT_WORDBREAK,
        );
        if !n.failed {
            let x = rect.right / 2;
            FillRect(
                dc,
                &RECT {
                    left: x - unit(44),
                    right: x + unit(44),
                    top: cy + unit(23),
                    bottom: cy + unit(26),
                },
                brush(dc, MINT),
            );
        }
    });
    EndPaint(hwnd, &ps);
}
