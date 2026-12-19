use super::*;
use windows_sys::Win32::UI::Controls::EM_SETLIMITTEXT;

const LIST: i32 = 201;
const ADD: i32 = 202;
const EDIT: i32 = 203;
const REMOVE: i32 = 204;
const ADDRESS: i32 = 205;
const NAME_FIELD: i32 = 211;
const URL_FIELD: i32 = 212;

// Each system dialog owns its modal loop. The caller's stack frame, including
// the draft settings, outlives both dialogs. Never hold a borrow over a modal call.
struct Picker {
    draft: Settings,
    editing: Option<usize>,
}

pub unsafe fn choose(parent: HWND, settings: &Settings) -> Option<Settings> {
    let mut picker = Picker {
        draft: settings.clone(),
        editing: None,
    };
    let result = DialogBoxParamW(
        instance(),
        200 as _,
        parent,
        Some(list_proc),
        &mut picker as *mut _ as isize,
    );
    (result == IDOK as isize).then_some(picker.draft)
}

unsafe fn selected(dialog: HWND) -> usize {
    SendDlgItemMessageW(dialog, LIST, LB_GETCURSEL, 0, 0) as usize
}

unsafe fn selection_changed(dialog: HWND, settings: &Settings) {
    let i = selected(dialog);
    let entry = settings.servers.get(i);
    for id in [EDIT, REMOVE] {
        EnableWindow(GetDlgItem(dialog, id), (i != 0 && entry.is_some()) as i32);
    }
    if let Some(server) = entry {
        SetDlgItemTextW(dialog, ADDRESS, wide(&server.origin).as_ptr());
    }
}

unsafe fn fill(dialog: HWND, settings: &Settings) {
    SendDlgItemMessageW(dialog, LIST, LB_RESETCONTENT, 0, 0);
    for server in &settings.servers {
        SendDlgItemMessageW(
            dialog,
            LIST,
            LB_ADDSTRING,
            0,
            wide(&server.name).as_ptr() as isize,
        );
    }
    SendDlgItemMessageW(dialog, LIST, LB_SETCURSEL, settings.current, 0);
    selection_changed(dialog, settings);
}

unsafe extern "system" fn list_proc(dialog: HWND, msg: u32, w: usize, l: isize) -> isize {
    if msg == WM_INITDIALOG {
        SetWindowLongPtrW(dialog, GWLP_USERDATA, l);
        dark_caption(dialog);
        fill(dialog, &(*(l as *const Picker)).draft);
        return 1;
    }
    if msg != WM_COMMAND {
        return panel_color(msg, w);
    }
    let state = GetWindowLongPtrW(dialog, GWLP_USERDATA) as *mut Picker;
    if state.is_null() {
        return 0;
    }
    let action = (w & 0xffff) as i32;
    let index = selected(dialog);
    if action == IDCANCEL {
        EndDialog(dialog, IDCANCEL as isize);
    } else if action == LIST && (w >> 16) as u32 == LBN_SELCHANGE {
        selection_changed(dialog, &(*state).draft);
    } else if action == ADD
        || (action == EDIT && index > 0 && index < (&(*state).draft.servers).len())
    {
        (*state).editing = (action == EDIT).then_some(index);
        if DialogBoxParamW(
            instance(),
            210 as _,
            dialog,
            Some(edit_proc),
            state as isize,
        ) == IDOK as isize
        {
            EndDialog(dialog, IDOK as isize);
        }
    } else if action == REMOVE && index > 0 && index < (&(*state).draft.servers).len() {
        let name = &(&(*state).draft.servers)[index].name;
        let prompt =
            format!("Remove {name} from this list? Its web preferences will stay on this device.");
        if MessageBoxW(
            dialog,
            wide(&prompt).as_ptr(),
            w!("Remove server"),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        ) == IDYES
        {
            if (*state).draft.remove(index).is_ok() {
                fill(dialog, &(*state).draft);
                SetFocus(GetDlgItem(dialog, LIST));
            }
        }
    } else if action == IDOK || (action == LIST && (w >> 16) as u32 == LBN_DBLCLK) {
        if index < (&(*state).draft.servers).len() {
            (*state).draft.current = index;
            EndDialog(dialog, IDOK as isize);
        }
    } else {
        return 0;
    }
    1
}

unsafe extern "system" fn edit_proc(dialog: HWND, msg: u32, w: usize, l: isize) -> isize {
    if msg == WM_INITDIALOG {
        SetWindowLongPtrW(dialog, GWLP_USERDATA, l);
        dark_caption(dialog);
        let state = &*(l as *const Picker);
        SendDlgItemMessageW(dialog, NAME_FIELD, EM_SETLIMITTEXT, 48, 0);
        SendDlgItemMessageW(dialog, URL_FIELD, EM_SETLIMITTEXT, 512, 0);
        if let Some(index) = state.editing {
            let server = &state.draft.servers[index];
            SetWindowTextW(dialog, w!("Edit server"));
            SetDlgItemTextW(dialog, NAME_FIELD, wide(&server.name).as_ptr());
            SetDlgItemTextW(dialog, URL_FIELD, wide(&server.origin).as_ptr());
        }
        return 1;
    }
    if msg != WM_COMMAND {
        return panel_color(msg, w);
    }
    match (w & 0xffff) as i32 {
        IDCANCEL => {
            EndDialog(dialog, IDCANCEL as isize);
        }
        IDOK => {
            let name = control_text(GetDlgItem(dialog, NAME_FIELD));
            let address = control_text(GetDlgItem(dialog, URL_FIELD));
            let state = GetWindowLongPtrW(dialog, GWLP_USERDATA) as *mut Picker;
            if state.is_null() {
                return 0;
            }
            match (*state)
                .draft
                .save_server(&name, &address, (*state).editing)
            {
                Ok(i) => {
                    (*state).draft.current = i;
                    EndDialog(dialog, IDOK as isize);
                }
                Err(error) => {
                    MessageBoxW(
                        dialog,
                        wide(&error).as_ptr(),
                        w!("Check server details"),
                        MB_ICONWARNING,
                    );
                }
            }
        }
        _ => return 0,
    }
    1
}
