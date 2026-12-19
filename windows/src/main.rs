#![windows_subsystem = "windows"]
#![allow(non_snake_case)]

mod browser;
mod picker;
mod settings;
mod ui;

use settings::{Server, Settings};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    mem::size_of,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use ui::*;
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{
            Controls::{InitCommonControlsEx, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX},
            HiDpi::{GetDpiForSystem, GetDpiForWindow},
            Input::KeyboardAndMouse::*,
            Shell::ShellExecuteW,
            WindowsAndMessaging::*,
        },
    },
};

const WAKE: u32 = WM_APP + 1;
const FIRST_TIMEOUT: usize = 1000;
enum Event {
    Loading,
    Timeout(usize),
    Ready,
    Failed(String),
    Unavailable(String),
    Back(bool),
    External(String),
    Shortcut(u32),
    Command(i32),
    Layout,
    Close,
}

// Both Win32 and WebView2 can reenter the window procedure synchronously.
// The outer loop is the sole owner of the session and dispatches queued actions
// only after returning from COM callbacks and native modal dialogs.
thread_local! {
    static ROOT: Cell<HWND> = const { Cell::new(null_mut()) };
    static EVENTS: RefCell<VecDeque<(usize,Event)>> = const { RefCell::new(VecDeque::new()) };
}

fn trace(step: &str) {
    // Diagnostics contain event names only, never server addresses or page content.
    if std::env::var_os("CARTOLITE_SMOKE_TRACE").is_some() {
        eprintln!("Desktop: {step}");
    }
}

fn notify(generation: usize, event: Event) {
    let hwnd = ROOT.get();
    if hwnd.is_null() {
        return;
    }
    let wake = EVENTS.with_borrow_mut(|queue| {
        let wake = queue.is_empty();
        if !matches!(event, Event::Layout) || !matches!(queue.back(), Some((_, Event::Layout))) {
            queue.push_back((generation, event));
        }
        wake
    });
    if wake {
        unsafe {
            PostMessageW(hwnd, WAKE, 0, 0);
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe fn instance() -> HINSTANCE {
    GetModuleHandleW(null())
}
unsafe fn dark_caption(hwnd: HWND) {
    let on = 1i32;
    DwmSetWindowAttribute(hwnd, 20, (&on as *const i32).cast(), 4);
}
unsafe fn control_text(button: HWND) -> String {
    let mut buf = vec![0; GetWindowTextLengthW(button) as usize + 1];
    let len = GetWindowTextW(button, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..len as usize])
}

fn data_folder(directory: &Path, local: &Path) -> PathBuf {
    let installed = local.join("Programs").join("CartoLite");
    if directory
        .as_os_str()
        .eq_ignore_ascii_case(installed.as_os_str())
    {
        local.join("CartoLite")
    } else {
        directory.join("Data")
    }
}

struct Session {
    hwnd: HWND,
    data: PathBuf,
    settings: Settings,
    generation: usize,
    timer: usize,
    web: Option<browser::Browser>,
    ready: bool,
    fullscreen: Option<WINDOWPLACEMENT>,
    warned: bool,
}

impl Session {
    fn server(&self) -> &Server {
        &self.settings.servers[self.settings.current]
    }

    unsafe fn persist(&mut self) {
        if self.fullscreen.is_none() {
            let mut p = placement();
            if GetWindowPlacement(self.hwnd, &mut p) != 0 && !is_minimized(self.hwnd) {
                let bounds = p.rcNormalPosition;
                let scale = 96.0 / GetDpiForWindow(self.hwnd).max(1) as f64;
                self.settings.width = f64::from(bounds.right - bounds.left) * scale;
                self.settings.height = f64::from(bounds.bottom - bounds.top) * scale;
                self.settings.maximized = IsZoomed(self.hwnd) != 0;
            }
        }
        if self
            .settings
            .save(&self.data.join("settings.json"))
            .is_err()
            && !self.warned
        {
            self.warned = true;
            MessageBoxW(
                self.hwnd,
                wide(&format!(
                    "CartoLite couldn't save your settings. Check write access to {}",
                    self.data.display()
                ))
                .as_ptr(),
                w!("Settings unavailable"),
                MB_ICONWARNING,
            );
        }
    }

    unsafe fn loading(&mut self) {
        self.ready = false;
        if let Some(web) = &self.web {
            web.show(false);
        }
        trace("loading");
        let title = format!("Connecting to {} · CartoLite", self.server().name);
        SetWindowTextW(self.hwnd, wide(&title).as_ptr());
        notice(
            self.hwnd,
            format!("Opening {}", self.server().name),
            self.server().origin.clone(),
            false,
            false,
        );
        KillTimer(self.hwnd, self.timer);
        self.timer += 1;
        SetTimer(self.hwnd, self.timer, 40000, None);
        self.layout();
    }

    unsafe fn connect(&mut self) {
        trace("connect");
        self.generation += 1;
        self.web = None;
        let server = self.server().clone();
        SetWindowTextW(
            GetDlgItem(self.hwnd, SERVERS),
            wide(&format!("{}\n{}", server.name, server.origin)).as_ptr(),
        );
        EnableWindow(GetDlgItem(self.hwnd, BACK), 0);
        self.loading();
        let folder = self.data.join("WebView2").join(server.profile_id());
        if std::fs::create_dir_all(&folder).is_err() {
            self.failure("Choose a writable folder for CartoLite and try again.".into());
            return;
        }
        match browser::open(
            windows::Win32::Foundation::HWND(self.hwnd),
            &folder,
            server,
            self.generation,
        ) {
            Ok(web) => {
                web.set_fullscreen(self.fullscreen.is_some());
                web.show(false);
                self.web = Some(web);
                self.layout();
            }
            Err(error) => self.failure(error),
        }
    }

    unsafe fn failure(&mut self, reason: String) {
        self.generation += 1;
        self.unavailable(reason);
        self.web = None;
    }

    unsafe fn unavailable(&mut self, reason: String) {
        KillTimer(self.hwnd, self.timer);
        self.ready = false;
        EnableWindow(GetDlgItem(self.hwnd, BACK), 0);
        trace("unavailable");
        let title = format!("Can’t reach {}", self.server().name);
        SetWindowTextW(self.hwnd, wide(&format!("{title} · CartoLite")).as_ptr());
        let runtime = reason.starts_with("WebView2");
        notice(self.hwnd, title, reason, true, runtime);
        self.layout();
        SetFocus(GetDlgItem(self.hwnd, RETRY));
    }

    unsafe fn layout(&self) {
        let minimized = is_minimized(self.hwnd);
        if let Some(web) = &self.web {
            if minimized {
                web.show(false);
                return;
            }
        }
        let rect = arrange(self.hwnd, self.fullscreen.is_some());
        if let Some(web) = &self.web {
            web.resize(rect);
            web.show(self.ready);
        }
    }

    unsafe fn toggle_fullscreen(&mut self) {
        if let Some(saved) = self.fullscreen.take() {
            SetWindowLongPtrW(
                self.hwnd,
                GWL_STYLE,
                (WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN) as isize,
            );
            SetWindowPlacement(self.hwnd, &saved);
            SetWindowPos(
                self.hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOSIZE | SWP_NOMOVE | SWP_NOZORDER,
            );
        } else {
            self.persist();
            let mut saved = placement();
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetWindowPlacement(self.hwnd, &mut saved) == 0
                || GetMonitorInfoW(
                    MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST),
                    &mut info,
                ) == 0
            {
                return;
            }
            self.fullscreen = Some(saved);
            if IsZoomed(self.hwnd) != 0 {
                ShowWindow(self.hwnd, SW_RESTORE);
            }
            SetWindowLongPtrW(
                self.hwnd,
                GWL_STYLE,
                (WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN) as isize,
            );
            let r = info.rcMonitor;
            SetWindowPos(
                self.hwnd,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_FRAMECHANGED,
            );
        }
        if let Some(web) = &self.web {
            web.set_fullscreen(self.fullscreen.is_some());
            if self.ready {
                web.focus();
            }
        }
        self.layout();
        InvalidateRect(self.hwnd, null(), 1);
    }

    unsafe fn update_pin(&self) {
        let pin = self.settings.always_on_top;
        SetWindowPos(
            self.hwnd,
            if pin { HWND_TOPMOST } else { HWND_NOTOPMOST },
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
        let button = GetDlgItem(self.hwnd, PIN);
        SetWindowTextW(button, if pin { w!("Unpin") } else { w!("Pin") });
        InvalidateRect(button, null(), 1);
    }

    unsafe fn command(&mut self, id: i32) {
        match id {
            SERVERS | CHOOSE => {
                if let Some(updated) = picker::choose(self.hwnd, &self.settings) {
                    let switch = !self.ready || &updated.servers[updated.current] != self.server();
                    self.settings = updated;
                    self.persist();
                    if switch {
                        self.connect();
                    }
                }
            }
            BACK => {
                if let Some(web) = &self.web {
                    web.back();
                }
            }
            RELOAD if self.ready => {
                if let Some(web) = &self.web {
                    web.reload();
                }
            }
            RELOAD | RETRY if !self.ready && self.web.is_some() => {
                self.loading();
                if let Some(web) = &self.web {
                    if !web.home() {
                        self.failure("Couldn’t reopen the server. Please retry.".into());
                    }
                }
            }
            RELOAD | RETRY => self.connect(),
            OPEN => {
                let current = self
                    .web
                    .as_ref()
                    .and_then(|web| web.url())
                    .filter(|uri| self.server().allows(uri));
                launch(
                    self.hwnd,
                    current.as_deref().unwrap_or(&self.server().origin),
                );
            }
            PIN => {
                self.settings.always_on_top = !self.settings.always_on_top;
                self.update_pin();
            }
            FULL | EXIT => self.toggle_fullscreen(),
            RUNTIME => launch(
                self.hwnd,
                "https://developer.microsoft.com/microsoft-edge/webview2/#download-section",
            ),
            _ => (),
        }
    }

    unsafe fn handle(&mut self, event: Event) -> bool {
        match event {
            Event::Close => {
                ROOT.set(null_mut());
                self.web = None;
                self.persist();
                DestroyWindow(self.hwnd);
                return false;
            }
            Event::Loading => self.loading(),
            Event::Ready => {
                trace("ready");
                KillTimer(self.hwnd, self.timer);
                self.ready = true;
                SetWindowTextW(
                    self.hwnd,
                    wide(&format!("{} · CartoLite", self.server().name)).as_ptr(),
                );
                notice(self.hwnd, String::new(), String::new(), false, false);
                self.layout();
                if GetForegroundWindow() == self.hwnd {
                    if let Some(web) = &self.web {
                        web.focus();
                    }
                }
            }
            Event::Timeout(id) => {
                if self.timer == id && !self.ready && self.web.is_some() {
                    self.failure(
                        "Connection timed out. Check your network and the server address.".into(),
                    );
                }
            }
            // HTTP errors leave a functioning controller. Avoid a synchronous
            // Close during navigation teardown and reuse its profile for Retry.
            Event::Unavailable(reason) => self.unavailable(reason),
            Event::Failed(reason) => self.failure(reason),
            Event::Back(can) => {
                EnableWindow(GetDlgItem(self.hwnd, BACK), can as i32);
            }
            Event::Layout => self.layout(),
            Event::External(url) => {
                if let Ok(parsed) = url::Url::parse(&url) {
                    if let Some(host) = parsed.host_str() {
                        let prompt = format!("Open {host} in your default browser?");
                        if MessageBoxW(
                            self.hwnd,
                            wide(&prompt).as_ptr(),
                            w!("External link"),
                            MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
                        ) == IDYES
                        {
                            launch(self.hwnd, &url);
                        }
                    }
                }
            }
            Event::Command(id) => {
                trace("command");
                self.command(id);
            }
            Event::Shortcut(vk) => match vk as u16 {
                VK_L => self.command(SERVERS),
                VK_R | VK_F5 => self.command(RELOAD),
                VK_F11 => self.toggle_fullscreen(),
                VK_ESCAPE if self.fullscreen.is_some() => self.toggle_fullscreen(),
                VK_LEFT => self.command(BACK),
                _ => (),
            },
        }
        true
    }
}

unsafe fn launch(hwnd: HWND, url: &str) {
    if ShellExecuteW(
        hwnd,
        w!("open"),
        wide(url).as_ptr(),
        null(),
        null(),
        SW_SHOWNORMAL,
    ) as usize
        <= 32
    {
        MessageBoxW(
            hwnd,
            w!("Check your default browser settings."),
            w!("Couldn’t open browser"),
            MB_ICONWARNING,
        );
    }
}

fn placement() -> WINDOWPLACEMENT {
    WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    }
}

unsafe fn is_minimized(hwnd: HWND) -> bool {
    IsIconic(hwnd) != 0
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_COMMAND if w >> 16 == 0 && l != 0 => {
            let id = (w & 0xffff) as i32;
            if (SERVERS..=RUNTIME).contains(&id) && GetDlgItem(hwnd, id) == l as HWND {
                notify(0, Event::Command(id));
            }
        }
        WM_SIZE | WM_MOVE => notify(0, Event::Layout),
        WM_CLOSE => notify(0, Event::Close),
        WM_DESTROY => PostQuitMessage(0),
        WM_PAINT => paint(hwnd),
        WM_DRAWITEM => {
            draw_button(hwnd, l);
            return 1;
        }
        WM_TIMER if w >= FIRST_TIMEOUT => {
            trace("timer");
            KillTimer(hwnd, w);
            notify(0, Event::Timeout(w));
        }
        WM_DPICHANGED => {
            let r = &*(l as *const RECT);
            SetWindowPos(
                hwnd,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
            notify(0, Event::Layout);
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(l as *mut MINMAXINFO);
            info.ptMinTrackSize.x = px(hwnd, 660);
            info.ptMinTrackSize.y = px(hwnd, 360);
        }
        WAKE => (),
        _ => return DefWindowProcW(hwnd, msg, w, l),
    }
    0
}

unsafe fn pump(mut session: Session) {
    let hwnd = session.hwnd;
    let mut msg = MSG::default();
    session.connect();
    loop {
        while let Some((generation, ev)) = EVENTS.with_borrow_mut(|q| q.pop_front()) {
            if (generation == 0 || generation == session.generation) && !session.handle(ev) {
                return;
            }
        }
        if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
            break;
        }
        if msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN {
            let key = msg.wParam as u16;
            let pressed = |vk: u16| GetKeyState(vk as i32) < 0;
            if !pressed(VK_SHIFT)
                && (key != VK_ESCAPE || session.fullscreen.is_some())
                && matches!(
                    (pressed(VK_CONTROL), pressed(VK_MENU), key),
                    (true, false, VK_L | VK_R)
                        | (false, true, VK_LEFT)
                        | (false, false, VK_F5 | VK_F11 | VK_ESCAPE)
                )
            {
                if msg.lParam & (1 << 30) == 0 {
                    notify(0, Event::Shortcut(key as u32));
                }
                continue;
            }
            if key == VK_TAB && IsDialogMessageW(hwnd, &msg) != 0 {
                continue;
            }
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

unsafe fn run() {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(directory) = exe.parent() else {
        return;
    };
    let data = data_folder(directory, Path::new(&local));
    let mut settings = Settings::load(&data.join("settings.json"));
    settings.add_examples();
    let init = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_STANDARD_CLASSES,
    };
    InitCommonControlsEx(&init);
    let class = WNDCLASSW {
        hInstance: instance(),
        lpszClassName: w!("CartoLiteDesktop"),
        lpfnWndProc: Some(window_proc),
        hIcon: LoadIconW(instance(), 101 as _),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: null_mut(),
        ..Default::default()
    };
    if RegisterClassW(&class) == 0 {
        return;
    }
    let scale = GetDpiForSystem() as f64 / 96.0;
    let mut work = RECT::default();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0);
    let width = ((settings.width * scale).round() as i32).min(work.right - work.left);
    let height = ((settings.height * scale).round() as i32).min(work.bottom - work.top);
    let hwnd = CreateWindowExW(
        0,
        class.lpszClassName,
        w!("CartoLite"),
        WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
        (work.left + work.right - width) / 2,
        (work.top + work.bottom - height) / 2,
        width,
        height,
        null_mut(),
        null_mut(),
        instance(),
        null(),
    );
    if hwnd.is_null() {
        return;
    }
    ROOT.set(hwnd);
    dark_caption(hwnd);
    controls(hwnd);
    let session = Session {
        hwnd,
        data,
        settings,
        generation: 0,
        timer: FIRST_TIMEOUT,
        web: None,
        ready: false,
        fullscreen: None,
        warned: false,
    };
    session.update_pin();
    ShowWindow(
        hwnd,
        if session.settings.maximized {
            SW_SHOWMAXIMIZED
        } else {
            SW_SHOW
        },
    );
    pump(session);
}

fn main() {
    unsafe {
        if CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) < 0 {
            MessageBoxW(
                null_mut(),
                w!("Couldn’t initialize the desktop viewer."),
                w!("CartoLite"),
                MB_ICONERROR,
            );
            return;
        }
        run();
        CoUninitialize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_and_portable_1_0_profiles_are_reused() {
        let local = Path::new(r"C:\Users\Fixture\AppData\Local");
        assert_eq!(
            data_folder(&local.join(r"Programs\CartoLite"), local),
            local.join("CartoLite")
        );
        assert_eq!(
            data_folder(Path::new(r"D:\My viewer"), local),
            Path::new(r"D:\My viewer\Data")
        );
    }
}
