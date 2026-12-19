//! WebView2 runs on the window's COM STA. Handlers queue host work instead
//! of opening dialogs or tearing down the controller inside a callback.
use std::{cell::Cell, path::Path, rc::Rc, sync::mpsc};

use url::Url;
use webview2_com::{
    take_pwstr, AcceleratorKeyPressedEventHandler, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, DownloadStartingEventHandler,
    HistoryChangedEventHandler, LaunchingExternalUriSchemeEventHandler,
    Microsoft::Web::WebView2::Win32::*, NavigationCompletedEventHandler,
    NavigationStartingEventHandler, NewWindowRequestedEventHandler,
    PermissionRequestedEventHandler, ProcessFailedEventHandler,
};
use windows::{
    core::{Interface, Result as WinResult, BOOL, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::{HWND, RECT},
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::PostQuitMessage},
    },
};

use crate::{notify, settings::Server, Event};

pub struct Browser {
    controller: ICoreWebView2Controller,
    core: ICoreWebView2,
    server: Server,
    fullscreen: Rc<Cell<bool>>,
}

impl Drop for Browser {
    fn drop(&mut self) {
        // Closing releases all event subscriptions. No handler owns a WebView.
        unsafe {
            let _ = self.controller.Close();
        }
    }
}

pub fn open(
    hwnd: HWND,
    folder: &Path,
    server: Server,
    generation: usize,
) -> Result<Browser, String> {
    let controller = create_controller(hwnd, folder).map_err(|error| {
        if matches!(error, webview2_com::Error::TaskCanceled) {
            // wait_for_async_operation consumed WM_QUIT while pumping the STA.
            unsafe { PostQuitMessage(0) };
        }
        "WebView2 couldn’t start. Install or update the Evergreen Runtime and check that the data folder is writable.".to_string()
    })?;
    let core = unsafe { controller.CoreWebView2() }.map_err(|_| {
        unsafe {
            let _ = controller.Close();
        }
        "WebView2 couldn’t create the browser.".to_string()
    })?;
    let browser = Browser {
        controller,
        core,
        server,
        fullscreen: Rc::new(Cell::new(false)),
    };
    browser.configure(generation).map_err(|_| {
        "WebView2 couldn’t configure the viewer. Update the Evergreen Runtime and retry."
            .to_string()
    })?;
    if !browser.home() {
        return Err("Couldn’t open the server. Check its address and retry.".to_string());
    }
    Ok(browser)
}

fn create_controller(hwnd: HWND, folder: &Path) -> webview2_com::Result<ICoreWebView2Controller> {
    // Both wait helpers pump Win32 messages until the corresponding callback
    // completes. The receives below only take the already-delivered COM values.
    let folder = HSTRING::from(folder);
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(
                PCWSTR::null(),
                &folder,
                None::<&ICoreWebView2EnvironmentOptions>,
                &handler,
            )
            .map_err(Into::into)
        }),
        Box::new(move |status, environment| {
            status?;
            let _ = tx.send(environment);
            Ok(())
        }),
    )?;
    let environment = rx
        .recv()
        .ok()
        .flatten()
        .ok_or(webview2_com::Error::SendError)?;
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            environment
                .CreateCoreWebView2Controller(hwnd, &handler)
                .map_err(Into::into)
        }),
        Box::new(move |status, controller| {
            status?;
            let _ = tx.send(controller);
            Ok(())
        }),
    )?;
    rx.recv()
        .ok()
        .flatten()
        .ok_or(webview2_com::Error::SendError)
}

impl Browser {
    pub fn resize(&self, rect: RECT) {
        unsafe {
            let _ = self.controller.SetBounds(rect);
            let _ = self.controller.NotifyParentWindowPositionChanged();
        }
    }

    pub fn show(&self, visible: bool) {
        unsafe {
            let _ = self.controller.SetIsVisible(visible);
        }
    }

    pub fn focus(&self) {
        unsafe {
            let _ = self
                .controller
                .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }

    pub fn set_fullscreen(&self, active: bool) {
        self.fullscreen.set(active);
    }

    pub fn back(&self) {
        if can_go_back(&self.core) {
            unsafe {
                let _ = self.core.GoBack();
            }
        }
    }

    pub fn home(&self) -> bool {
        let home = HSTRING::from(format!("{}/", self.server.origin));
        unsafe { self.core.Navigate(&home).is_ok() }
    }

    pub fn reload(&self) {
        unsafe {
            let _ = self.core.Reload();
        }
    }

    pub fn url(&self) -> Option<String> {
        let mut source = PWSTR::null();
        unsafe {
            self.core.Source(&mut source).ok()?;
        }
        let uri = take_pwstr(source);
        self.server.allows(&uri).then_some(uri)
    }

    fn configure(&self, generation: usize) -> WinResult<()> {
        let core = &self.core;
        let mut token = 0;
        unsafe {
            self.controller.SetIsVisible(false)?;
            let settings = core.Settings()?;
            settings.SetAreHostObjectsAllowed(false)?;
            settings.SetIsWebMessageEnabled(false)?;
            settings.SetAreDevToolsEnabled(false)?;
            settings.SetIsStatusBarEnabled(false)?;
            settings.SetAreDefaultContextMenusEnabled(false)?;
            settings.SetAreDefaultScriptDialogsEnabled(false)?;
            let settings = settings.cast::<ICoreWebView2Settings4>()?;
            settings.SetIsPasswordAutosaveEnabled(false)?;
            settings.SetIsGeneralAutofillEnabled(false)?;

            core.add_PermissionRequested(
                &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            core.cast::<ICoreWebView2_18>()?
                .add_LaunchingExternalUriScheme(
                    &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                        if let Some(args) = args {
                            args.SetCancel(true)?;
                        }
                        Ok(())
                    })),
                    &mut token,
                )?;
            core.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
                &DownloadStartingEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        args.SetCancel(true)?;
                        args.SetHandled(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            core.add_NewWindowRequested(
                &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        args.SetHandled(true)?;
                        let mut user = BOOL::default();
                        args.IsUserInitiated(&mut user)?;
                        if user.as_bool() {
                            let mut raw = PWSTR::null();
                            args.Uri(&mut raw)?;
                            if let Some(url) = external_url(&take_pwstr(raw)) {
                                notify(generation, Event::External(url));
                            }
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            core.add_ProcessFailed(
                &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                        args.ProcessFailedKind(&mut kind)?;
                        if matches!(
                            kind,
                            COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                                | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                        ) {
                            notify(
                                generation,
                                Event::Failed(
                                    "The viewer stopped. Retry to reopen this server.".into(),
                                ),
                            );
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            let fullscreen = self.fullscreen.clone();
            self.controller.add_AcceleratorKeyPressed(
                &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        shortcut(&args, generation, fullscreen.get())?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        }
        self.navigation(generation)
    }

    fn navigation(&self, generation: usize) -> WinResult<()> {
        // Keep only the newest accepted navigation. A cancelled older request
        // may finish after a newer request or a blocked redirect.
        #[derive(Clone, Copy, PartialEq)]
        enum State {
            Opening,
            Loading(u64),
            Ready,
            Failed,
        }
        let state = Rc::new(Cell::new(State::Opening));
        let starting = state.clone();
        let server = self.server.clone();
        let frame_server = self.server.clone();
        let mut token = 0;
        unsafe {
            // Document navigations are origin-bound. Map tiles, terrain and
            // worker scripts remain subresources governed by the web app.
            self.core.add_FrameNavigationStarting(
                &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut raw = PWSTR::null();
                        if args.Uri(&mut raw).is_err() || !frame_server.allows(&take_pwstr(raw)) {
                            args.SetCancel(true)?;
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            self.core.add_NavigationStarting(
                &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let mut id = 0;
                    let mut raw = PWSTR::null();
                    let mut redirect = BOOL::default();
                    if args.NavigationId(&mut id).is_err()
                        || args.IsRedirected(&mut redirect).is_err()
                        || args.Uri(&mut raw).is_err()
                    {
                        args.SetCancel(true)?;
                        return Ok(());
                    }
                    let uri = take_pwstr(raw);
                    if redirect.as_bool() && starting.get() != State::Loading(id) {
                        args.SetCancel(true)?;
                        return Ok(());
                    }
                    if !server.allows(&uri) {
                        args.SetCancel(true)?;
                        if starting.get() != State::Ready {
                            starting.set(State::Failed);
                            notify(generation, Event::Failed(
                                "Server redirected. Save the final CartoLite server address directly.".into(),
                            ));
                        } else if !redirect.as_bool() {
                            let mut user = BOOL::default();
                            args.IsUserInitiated(&mut user)?;
                            if user.as_bool() {
                                if let Some(url) = external_url(&uri) {
                                    notify(generation, Event::External(url));
                                }
                            }
                        }
                        return Ok(());
                    }
                    crate::trace("navigation started");
                    starting.set(State::Loading(id));
                    notify(generation, Event::Loading);
                    Ok(())
                })),
                &mut token,
            )?;
            self.core.add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |sender, args| {
                    let Some(args) = args else { return Ok(()) };
                    let mut id = 0;
                    args.NavigationId(&mut id)?;
                    if state.get() != State::Loading(id) {
                        return Ok(());
                    }
                    crate::trace("navigation completed");
                    let mut ok = BOOL::default();
                    let mut status = 0;
                    args.IsSuccess(&mut ok)?;
                    args.cast::<ICoreWebView2NavigationCompletedEventArgs2>()?
                        .HttpStatusCode(&mut status)?;
                    if ok.as_bool() && status < 400 {
                        state.set(State::Ready);
                        notify(generation, Event::Ready);
                        if let Some(core) = sender {
                            notify(generation, Event::Back(can_go_back(&core)));
                        }
                    } else {
                        crate::trace("navigation failed");
                        state.set(State::Failed);
                        let reason = if status >= 400 {
                            format!("HTTP {status}. ")
                        } else {
                            String::new()
                        };
                        notify(
                            generation,
                            Event::Unavailable(format!(
                                "{reason}Check the server address and your connection, then retry."
                            )),
                        );
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            self.core.add_HistoryChanged(
                &HistoryChangedEventHandler::create(Box::new(move |sender, _| {
                    if let Some(core) = sender {
                        notify(generation, Event::Back(can_go_back(&core)));
                    }
                    Ok(())
                })),
                &mut token,
            )
        }
    }
}

fn can_go_back(core: &ICoreWebView2) -> bool {
    let mut back = BOOL::default();
    unsafe { core.CanGoBack(&mut back).is_ok() && back.as_bool() }
}

fn external_url(raw: &str) -> Option<String> {
    let (scheme, rest) = raw.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if !scheme.eq_ignore_ascii_case("https")
        || authority.is_empty()
        || authority.contains('@')
        || raw.contains('\\')
        || raw.chars().any(char::is_control)
        || raw.len() > 16_384
    {
        return None;
    }
    let url = Url::parse(raw).ok()?;
    if !url.has_host() || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    Some(url.to_string())
}

fn shortcut(
    args: &ICoreWebView2AcceleratorKeyPressedEventArgs,
    generation: usize,
    fullscreen: bool,
) -> WinResult<()> {
    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
    let mut key = 0;
    unsafe {
        args.KeyEventKind(&mut kind)?;
        if !matches!(
            kind,
            COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN | COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
        ) {
            return Ok(());
        }
        args.VirtualKey(&mut key)?;
        let down = |vk: VIRTUAL_KEY| GetKeyState(i32::from(vk.0)) < 0;
        let handled = match (down(VK_CONTROL), down(VK_MENU), VIRTUAL_KEY(key as u16)) {
            (true, false, VK_L | VK_R)
            | (false, true, VK_LEFT)
            | (false, false, VK_F5 | VK_F11) => true,
            (false, false, VK_ESCAPE) => fullscreen,
            _ => false,
        };
        if handled && !down(VK_SHIFT) {
            args.SetHandled(true)?;
            let mut physical = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
            args.PhysicalKeyStatus(&mut physical)?;
            if !physical.WasKeyDown.as_bool() {
                notify(generation, Event::Shortcut(key));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::external_url;

    #[test]
    fn external_links_require_https_without_credentials() {
        assert_eq!(
            external_url("https://example.org/legal?source=map#credits").as_deref(),
            Some("https://example.org/legal?source=map#credits")
        );
        for blocked in [
            "http://example.org/",
            "https://user:password@example.org/",
            "https://@example.org/",
            "https:///example.org",
            "https://example.org\\other",
            "https://example.org/\n",
            "file:///C:/private",
            "javascript:alert(1)",
            "custom:action",
        ] {
            assert!(external_url(blocked).is_none());
        }
    }
}
