#![windows_subsystem = "windows"]

use std::ptr::{null, null_mut};
use std::mem::{size_of, zeroed};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

type HANDLE = *mut std::ffi::c_void;
type HWND = *mut std::ffi::c_void;
type HHOOK = *mut std::ffi::c_void;
type HINSTANCE = *mut std::ffi::c_void;
type HMENU = *mut std::ffi::c_void;
type HICON = *mut std::ffi::c_void;
type HKL = *mut std::ffi::c_void;
type HWINEVENTHOOK = *mut std::ffi::c_void;
type BOOL = i32;

type HOOKPROC = Option<unsafe extern "system" fn(i32, usize, isize) -> isize>;
type WNDPROC = Option<unsafe extern "system" fn(HWND, u32, usize, isize) -> isize>;
type WINEVENTPROC = Option<unsafe extern "system" fn(HWINEVENTHOOK, u32, HWND, i32, i32, u32, u32)>;

const WH_KEYBOARD_LL: i32 = 13;

const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_INPUTLANGCHANGEREQUEST: u32 = 0x0050;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const WM_KEYDOWN: usize = 0x0100;
const WM_KEYUP: usize = 0x0101;
const WM_SYSKEYDOWN: usize = 0x0104;
const WM_SYSKEYUP: usize = 0x0105;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_USER: u32 = 0x0400;
const WM_TRAYICON: u32 = WM_USER + 1;
const WM_DO_SWAP_LANG: u32 = WM_USER + 2;
const WM_DO_TOGGLE_CAPS: u32 = WM_USER + 3;
const WM_REHOOK: u32 = WM_USER + 4;
const WM_CAPS_DOWN: u32 = WM_USER + 5;
const WM_CAPS_UP: u32 = WM_USER + 6;

const TIMER_WIN_SPACE_UP: usize = 1;
const TIMER_CAPS_HOLD: usize = 2;
const CAPS_HOLD_MS: u32 = 400;
const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;
const WINEVENT_SKIPOWNPROCESS: u32 = 0x0002;

const STUCK_KEY_RESET_MS: u64 = 5000;

const VK_CAPITAL: u16 = 0x14;
const VK_LWIN: u16 = 0x5B;
const VK_SPACE: u16 = 0x20;
const VK_CONTROL: u16 = 0x11;
const VK_RCONTROL: u16 = 0xA3;

const LLKHF_EXTENDED: u32 = 0x01;
const INPUT_KEYBOARD: u32 = 1;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;

const MAGIC_EXTRA_INFO: usize = 0x4C414E47; // 'LANG'
const HIGH_PRIORITY_CLASS: u32 = 0x00000080;
const ERROR_ALREADY_EXISTS: u32 = 183;

const NIM_ADD: u32 = 0;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 0x00000001;
const NIF_ICON: u32 = 0x00000002;
const NIF_TIP: u32 = 0x00000004;

const MF_STRING: u32 = 0x00000000;
const MF_SEPARATOR: u32 = 0x00000800;
const MF_GRAYED: u32 = 0x00000001;
const TPM_BOTTOMALIGN: u32 = 0x0020;
const TPM_RIGHTBUTTON: u32 = 0x0002;

const IDI_APPLICATION: *const u16 = 32512 as *const u16;
const IDM_TITLE: usize = 1001;
const IDM_EXIT: usize = 1002;

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: POINT,
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: WNDPROC,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HANDLE,
    hbr_background: HANDLE,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: u32,
    h_wnd: HWND,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_timeout_or_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: [u8; 16],
    h_balloon_icon: HICON,
}

#[repr(C)]
struct KBDLLHOOKSTRUCT {
    vk_code: u32,
    scan_code: u32,
    flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
struct KEYBDINPUT {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
struct INPUT {
    r#type: u32,
    _pad: u32,
    ki: KEYBDINPUT,
    _pad2: [u8; 8],
}

#[repr(C)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct GUITHREADINFO {
    cb_size: u32,
    flags: u32,
    hwnd_active: HWND,
    hwnd_focus: HWND,
    hwnd_capture: HWND,
    hwnd_menu_owner: HWND,
    hwnd_move_size: HWND,
    hwnd_caret: HWND,
    rc_caret: RECT,
}

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(id_hook: i32, lpfn: HOOKPROC, hmod: HINSTANCE, dw_thread_id: u32) -> HHOOK;
    fn UnhookWindowsHookEx(hhk: HHOOK) -> BOOL;
    fn CallNextHookEx(hhk: HHOOK, n_code: i32, w_param: usize, l_param: isize) -> isize;
    fn GetMessageW(lp_msg: *mut MSG, h_wnd: HWND, w_msg_filter_min: u32, w_msg_filter_max: u32) -> BOOL;
    fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
    fn DispatchMessageW(lp_msg: *const MSG) -> isize;
    fn PostQuitMessage(n_exit_code: i32);
    fn PostMessageW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> BOOL;
    fn RegisterWindowMessageW(lp_string: *const u16) -> u32;
    fn SendInput(c_inputs: u32, p_inputs: *const INPUT, cb_size: i32) -> u32;
    fn MapVirtualKeyW(u_code: u32, u_map_type: u32) -> u32;
    fn DefWindowProcW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut std::ffi::c_void,
    ) -> HWND;
    fn DestroyWindow(h_wnd: HWND) -> BOOL;
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> HWND;
    fn CreatePopupMenu() -> HMENU;
    fn DestroyMenu(h_menu: HMENU) -> BOOL;
    fn AppendMenuW(h_menu: HMENU, u_flags: u32, u_id_new_item: usize, lp_new_item: *const u16) -> BOOL;
    fn TrackPopupMenu(
        h_menu: HMENU,
        u_flags: u32,
        x: i32,
        y: i32,
        n_reserved: i32,
        h_wnd: HWND,
        prc_rect: *const std::ffi::c_void,
    ) -> BOOL;
    fn SetForegroundWindow(h_wnd: HWND) -> BOOL;
    fn GetForegroundWindow() -> HWND;
    fn GetClassNameW(h_wnd: HWND, lp_class_name: *mut u16, n_max_count: i32) -> i32;
    fn GetWindowThreadProcessId(h_wnd: HWND, lpdw_process_id: *mut u32) -> u32;
    fn GetGUIThreadInfo(id_thread: u32, pgui: *mut GUITHREADINFO) -> BOOL;
    fn GetKeyboardLayoutList(n_buff: i32, lp_list: *mut HKL) -> i32;
    fn GetKeyboardLayout(id_thread: u32) -> HKL;
    fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
    fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    fn SetTimer(h_wnd: HWND, n_id_event: usize, u_elapse: u32, lp_timer_func: *const std::ffi::c_void) -> usize;
    fn KillTimer(h_wnd: HWND, u_id_event: usize) -> BOOL;
    fn SetWinEventHook(
        event_min: u32,
        event_max: u32,
        hmod_win_event_proc: HINSTANCE,
        pfn_win_event_proc: WINEVENTPROC,
        id_process: u32,
        id_thread: u32,
        dw_flags: u32,
    ) -> HWINEVENTHOOK;
    fn UnhookWinEvent(h_win_event_hook: HWINEVENTHOOK) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    fn CreateMutexW(lp_mutex_attributes: *mut std::ffi::c_void, b_initial_owner: BOOL, lp_name: *const u16) -> HANDLE;
    fn CloseHandle(h_object: HANDLE) -> BOOL;
    fn GetLastError() -> u32;
    fn SetPriorityClass(h_process: HANDLE, dw_priority_class: u32) -> BOOL;
    fn GetCurrentProcess() -> HANDLE;
    fn GetTickCount64() -> u64;
}

use std::sync::atomic::{AtomicU32, AtomicU64};

static HOOK_HANDLE: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(null_mut());
static EVENT_HOOK_HANDLE: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(null_mut());
static MAIN_HWND: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(null_mut());
static MODULE_INST: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(null_mut());
static WM_TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static CAPS_DOWN: AtomicBool = AtomicBool::new(false);
static CAPS_WAIT_RELEASE: AtomicBool = AtomicBool::new(false);
static CAPS_HOLD_FIRED: AtomicBool = AtomicBool::new(false);
static RCTRL_DOWN: AtomicBool = AtomicBool::new(false);
static CAPS_DOWN_TICK: AtomicU64 = AtomicU64::new(0);
static RCTRL_DOWN_TICK: AtomicU64 = AtomicU64::new(0);
static WIN_SPACE_PENDING_UP: AtomicBool = AtomicBool::new(false);

unsafe fn reinstall_kbd_hook() {
    let h_inst = MODULE_INST.load(Ordering::Acquire);
    let new_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), h_inst, 0);
    if !new_hook.is_null() {
        let old = HOOK_HANDLE.swap(new_hook, Ordering::SeqCst);
        if !old.is_null() {
            UnhookWindowsHookEx(old);
        }
    }
}

unsafe extern "system" fn win_event_proc(
    _h_hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _id_event_thread: u32,
    _dwms_event_time: u32,
) {
    if event == EVENT_SYSTEM_FOREGROUND {
        // Re-anchor WH_KEYBOARD_LL at top of LIFO chain when switching windows
        // and reset stale key state from the previous window
        CAPS_DOWN.store(false, Ordering::SeqCst);
        RCTRL_DOWN.store(false, Ordering::SeqCst);
        let main_hwnd = MAIN_HWND.load(Ordering::Acquire);
        if !main_hwnd.is_null() {
            PostMessageW(main_hwnd, WM_REHOOK, 0, hwnd as isize);
        }
    }
}

unsafe fn add_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cb_size = size_of::<NOTIFYICONDATAW>() as u32;
    nid.h_wnd = hwnd;
    nid.u_id = 1;
    nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.u_callback_message = WM_TRAYICON;
    nid.h_icon = LoadIconW(null_mut(), IDI_APPLICATION);

    let tip = "LangSwitch (Caps tap -> RU/EN, hold -> Caps)";
    let tip_wide = to_wide(tip);
    let len = tip_wide.len().min(127);
    nid.sz_tip[..len].copy_from_slice(&tip_wide[..len]);

    Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cb_size = size_of::<NOTIFYICONDATAW>() as u32;
    nid.h_wnd = hwnd;
    nid.u_id = 1;
    Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn exe_sibling(name: &str) -> Option<std::path::PathBuf> {
    std::env::current_exe().ok()?.parent().map(|dir| dir.join(name))
}

unsafe fn debug_log(line: &str) {
    let Some(flag) = exe_sibling("langswitch.debug") else { return };
    if flag.exists() {
        let Some(log_path) = exe_sibling("langswitch.log") else { return };
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path)
        {
            let _ = writeln!(f, "{} {}", GetTickCount64(), line);
        }
    }
}

unsafe fn get_window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if n > 0 {
        String::from_utf16_lossy(&buf[..n as usize])
    } else {
        String::new()
    }
}

unsafe fn swap_layout() {
    let fg = GetForegroundWindow();
    if !fg.is_null() {
        let fg_class = get_window_class(fg);
        let mut target = fg;
        let tid = GetWindowThreadProcessId(fg, null_mut());
        if tid != 0 {
            let mut gti: GUITHREADINFO = zeroed();
            gti.cb_size = size_of::<GUITHREADINFO>() as u32;
            if GetGUIThreadInfo(tid, &mut gti) != 0 && !gti.hwnd_focus.is_null() {
                target = gti.hwnd_focus;
            }
            let target_tid = GetWindowThreadProcessId(target, null_mut());
            // GPUI/Zed::Window (e.g. gravecord) needs system Win+Space (TSF sync) rather than legacy 0x0050 alone
            if fg_class == "Zed::Window" {
                debug_log(&format!("swap fg=0x{:X} class={} method=win_space", fg as usize, fg_class));
                send_win_space();
                return;
            }
            let count = GetKeyboardLayoutList(0, null_mut());
            if count >= 2 {
                let mut list = vec![null_mut(); count as usize];
                let got = GetKeyboardLayoutList(count, list.as_mut_ptr());
                if got >= 2 {
                    let cur = GetKeyboardLayout(target_tid);
                    let next_idx = list[..got as usize]
                        .iter()
                        .position(|&h| h == cur)
                        .map(|i| (i + 1) % got as usize)
                        .unwrap_or(0);
                    let next_hkl = list[next_idx];
                    let ok = PostMessageW(target, WM_INPUTLANGCHANGEREQUEST, 0, next_hkl as isize);
                    debug_log(&format!(
                        "swap fg=0x{:X} target=0x{:X} class={} cur=0x{:X} next=0x{:X} post={}",
                        fg as usize, target as usize, fg_class, cur as usize, next_hkl as usize, ok
                    ));
                    if ok != 0 {
                        return;
                    }
                }
            }
        }
        debug_log(&format!("swap fallback fg=0x{:X} class={} method=win_space", fg as usize, fg_class));
    }
    send_win_space();
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn send_win_space_down(hwnd: HWND) {
    let mut down: [INPUT; 2] = zeroed();
    let scan_lwin = MapVirtualKeyW(VK_LWIN as u32, 0) as u16;
    let scan_space = MapVirtualKeyW(VK_SPACE as u32, 0) as u16;

    down[0].r#type = INPUT_KEYBOARD;
    down[0].ki.w_vk = VK_LWIN;
    down[0].ki.w_scan = scan_lwin;
    down[0].ki.dw_flags = KEYEVENTF_EXTENDEDKEY;
    down[0].ki.dw_extra_info = MAGIC_EXTRA_INFO;

    down[1].r#type = INPUT_KEYBOARD;
    down[1].ki.w_vk = VK_SPACE;
    down[1].ki.w_scan = scan_space;
    down[1].ki.dw_flags = 0;
    down[1].ki.dw_extra_info = MAGIC_EXTRA_INFO;

    let sent = SendInput(2, down.as_ptr(), size_of::<INPUT>() as i32);
    debug_log(&format!("win_space_down sent={}", sent));
    WIN_SPACE_PENDING_UP.store(true, Ordering::SeqCst);
    SetTimer(hwnd, TIMER_WIN_SPACE_UP, 15, null());
}

unsafe fn send_win_space_up() {
    let mut up: [INPUT; 2] = zeroed();
    let scan_lwin = MapVirtualKeyW(VK_LWIN as u32, 0) as u16;
    let scan_space = MapVirtualKeyW(VK_SPACE as u32, 0) as u16;

    up[0].r#type = INPUT_KEYBOARD;
    up[0].ki.w_vk = VK_SPACE;
    up[0].ki.w_scan = scan_space;
    up[0].ki.dw_flags = KEYEVENTF_KEYUP;
    up[0].ki.dw_extra_info = MAGIC_EXTRA_INFO;

    up[1].r#type = INPUT_KEYBOARD;
    up[1].ki.w_vk = VK_LWIN;
    up[1].ki.w_scan = scan_lwin;
    up[1].ki.dw_flags = KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP;
    up[1].ki.dw_extra_info = MAGIC_EXTRA_INFO;

    let sent = SendInput(2, up.as_ptr(), size_of::<INPUT>() as i32);
    debug_log(&format!("win_space_up sent={}", sent));
}

unsafe fn send_win_space() {
    let hwnd = MAIN_HWND.load(Ordering::Acquire);
    if !hwnd.is_null() {
        send_win_space_down(hwnd);
    }
}

unsafe fn toggle_capslock() {
    let mut inputs: [INPUT; 2] = zeroed();
    let scan_caps = MapVirtualKeyW(VK_CAPITAL as u32, 0) as u16;

    // VK_CAPITAL Down
    inputs[0].r#type = INPUT_KEYBOARD;
    inputs[0].ki.w_vk = VK_CAPITAL;
    inputs[0].ki.w_scan = scan_caps;
    inputs[0].ki.dw_flags = 0;
    inputs[0].ki.dw_extra_info = MAGIC_EXTRA_INFO;

    // VK_CAPITAL Up
    inputs[1].r#type = INPUT_KEYBOARD;
    inputs[1].ki.w_vk = VK_CAPITAL;
    inputs[1].ki.w_scan = scan_caps;
    inputs[1].ki.dw_flags = KEYEVENTF_KEYUP;
    inputs[1].ki.dw_extra_info = MAGIC_EXTRA_INFO;

    SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32);
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, w_param: usize, l_param: isize) -> isize {
    if code < 0 {
        return CallNextHookEx(null_mut(), code, w_param, l_param);
    }

    let kbd = &*(l_param as *const KBDLLHOOKSTRUCT);

    if kbd.dw_extra_info == MAGIC_EXTRA_INFO {
        return CallNextHookEx(null_mut(), code, w_param, l_param);
    }

    let is_down = w_param == WM_KEYDOWN || w_param == WM_SYSKEYDOWN;
    let is_up = w_param == WM_KEYUP || w_param == WM_SYSKEYUP;
    let hwnd = MAIN_HWND.load(Ordering::Acquire);

    // 1. CapsLock (macOS-style): short tap swaps layout on release, hold toggles CapsLock
    if kbd.vk_code == VK_CAPITAL as u32 {
        if is_down {
            let now = GetTickCount64();
            let prev_down = CAPS_DOWN.swap(true, Ordering::SeqCst);
            if !prev_down {
                CAPS_DOWN_TICK.store(now, Ordering::SeqCst);
                if !hwnd.is_null() {
                    PostMessageW(hwnd, WM_CAPS_DOWN, 0, 0);
                }
            }
        } else if is_up {
            CAPS_DOWN.store(false, Ordering::SeqCst);
            if !hwnd.is_null() {
                PostMessageW(hwnd, WM_CAPS_UP, 0, 0);
            }
        }
        return 1;
    }

    // 2. Right Ctrl -> Toggle CapsLock state asynchronously outside the hook
    let is_rctrl = kbd.vk_code == VK_RCONTROL as u32
        || (kbd.vk_code == VK_CONTROL as u32 && (kbd.flags & LLKHF_EXTENDED) != 0);

    if is_rctrl {
        if is_down {
            let now = GetTickCount64();
            let prev_down = RCTRL_DOWN.swap(true, Ordering::SeqCst);
            let last_tick = RCTRL_DOWN_TICK.swap(now, Ordering::SeqCst);
            if !prev_down || now.saturating_sub(last_tick) > STUCK_KEY_RESET_MS {
                if !hwnd.is_null() {
                    PostMessageW(hwnd, WM_DO_TOGGLE_CAPS, 0, 0);
                }
            }
        } else if is_up {
            RCTRL_DOWN.store(false, Ordering::SeqCst);
        }
        return 1;
    }

    CallNextHookEx(null_mut(), code, w_param, l_param)
}

unsafe extern "system" fn wnd_proc(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize {
    let taskbar_msg = WM_TASKBAR_CREATED.load(Ordering::Relaxed);
    if taskbar_msg != 0 && msg == taskbar_msg {
        add_tray_icon(h_wnd);
        return 0;
    }

    match msg {
        WM_REHOOK => {
            KillTimer(h_wnd, TIMER_CAPS_HOLD);
            CAPS_WAIT_RELEASE.store(false, Ordering::SeqCst);
            CAPS_HOLD_FIRED.store(false, Ordering::SeqCst);
            reinstall_kbd_hook();
            debug_log(&format!("rehook fg=0x{:X}", l_param as usize));
            0
        }
        WM_CAPS_DOWN => {
            CAPS_HOLD_FIRED.store(false, Ordering::SeqCst);
            CAPS_WAIT_RELEASE.store(true, Ordering::SeqCst);
            SetTimer(h_wnd, TIMER_CAPS_HOLD, CAPS_HOLD_MS, null());
            0
        }
        WM_CAPS_UP => {
            KillTimer(h_wnd, TIMER_CAPS_HOLD);
            let was_waiting = CAPS_WAIT_RELEASE.swap(false, Ordering::SeqCst);
            let hold_fired = CAPS_HOLD_FIRED.swap(false, Ordering::SeqCst);
            if was_waiting && !hold_fired {
                swap_layout();
            }
            0
        }
        WM_TIMER => {
            if w_param == TIMER_WIN_SPACE_UP {
                KillTimer(h_wnd, TIMER_WIN_SPACE_UP);
                if WIN_SPACE_PENDING_UP.swap(false, Ordering::SeqCst) {
                    send_win_space_up();
                }
            } else if w_param == TIMER_CAPS_HOLD {
                KillTimer(h_wnd, TIMER_CAPS_HOLD);
                if CAPS_WAIT_RELEASE.swap(false, Ordering::SeqCst) {
                    CAPS_HOLD_FIRED.store(true, Ordering::SeqCst);
                    debug_log("caps_hold -> toggle_capslock");
                    toggle_capslock();
                }
            }
            0
        }
        WM_DO_SWAP_LANG => {
            swap_layout();
            0
        }
        WM_DO_TOGGLE_CAPS => {
            toggle_capslock();
            0
        }
        WM_TRAYICON => {
            if l_param as u32 == WM_RBUTTONUP {
                let h_menu = CreatePopupMenu();
                let title = to_wide("LangSwitch (Caps tap -> RU/EN, hold -> Caps)");
                let exit_text = to_wide("Выход (Exit)");

                AppendMenuW(h_menu, MF_STRING | MF_GRAYED, IDM_TITLE, title.as_ptr());
                AppendMenuW(h_menu, MF_SEPARATOR, 0, null());
                AppendMenuW(h_menu, MF_STRING, IDM_EXIT, exit_text.as_ptr());

                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                SetForegroundWindow(h_wnd);
                TrackPopupMenu(h_menu, TPM_BOTTOMALIGN | TPM_RIGHTBUTTON, pt.x, pt.y, 0, h_wnd, null());
                DestroyMenu(h_menu);
            }
            0
        }
        WM_COMMAND => {
            if w_param == IDM_EXIT {
                DestroyWindow(h_wnd);
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(h_wnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(h_wnd, msg, w_param, l_param),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let class_name = to_wide("LangSwitch_MsgWnd_Class");
    let window_title = to_wide("LangSwitch_Worker");

    // Check for --kill / --stop
    if args.len() > 1 && (args[1] == "--kill" || args[1] == "--stop" || args[1] == "-k") {
        unsafe {
            let existing_wnd = FindWindowW(class_name.as_ptr(), window_title.as_ptr());
            if !existing_wnd.is_null() {
                PostMessageW(existing_wnd, WM_CLOSE, 0, 0);
            }
        }
        return;
    }

    // Mutex single instance check
    let mutex_name = to_wide("Local\\LangSwitch_CapsLock_Instance_Mutex");
    let h_mutex = unsafe { CreateMutexW(null_mut(), 0, mutex_name.as_ptr()) };
    if h_mutex.is_null() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }

    unsafe {
        // High priority for zero-lag input hooks
        SetPriorityClass(GetCurrentProcess(), HIGH_PRIORITY_CLASS);

        let h_inst = GetModuleHandleW(null());
        MODULE_INST.store(h_inst, Ordering::Release);

        let wnd_class = WNDCLASSEXW {
            cb_size: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: h_inst,
            h_icon: LoadIconW(null_mut(), IDI_APPLICATION),
            h_cursor: null_mut(),
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: null_mut(),
        };

        RegisterClassExW(&wnd_class);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_title.as_ptr(),
            0,
            0, 0, 0, 0,
            null_mut(),
            null_mut(),
            h_inst,
            null_mut(),
        );

        if hwnd.is_null() {
            CloseHandle(h_mutex);
            return;
        }

        // Setup Tray Icon
        let tb_msg = RegisterWindowMessageW(to_wide("TaskbarCreated").as_ptr());
        WM_TASKBAR_CREATED.store(tb_msg, Ordering::Relaxed);
        MAIN_HWND.store(hwnd, Ordering::Release);
        add_tray_icon(hwnd);

        // Install Keyboard Hook
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), h_inst, 0);
        if hook.is_null() {
            remove_tray_icon(hwnd);
            DestroyWindow(hwnd);
            CloseHandle(h_mutex);
            return;
        }
        HOOK_HANDLE.store(hook, Ordering::SeqCst);

        // Re-install keyboard hook whenever foreground window changes so other apps
        // (e.g. gravecord) cannot preempt our WH_KEYBOARD_LL hook in LIFO order
        let ev_hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            null_mut(),
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        EVENT_HOOK_HANDLE.store(ev_hook, Ordering::SeqCst);

        // Standard message loop
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Cleanup
        if WIN_SPACE_PENDING_UP.swap(false, Ordering::SeqCst) {
            send_win_space_up();
        }
        let eh = EVENT_HOOK_HANDLE.swap(null_mut(), Ordering::SeqCst);
        if !eh.is_null() {
            UnhookWinEvent(eh);
        }
        let h = HOOK_HANDLE.swap(null_mut(), Ordering::SeqCst);
        if !h.is_null() {
            UnhookWindowsHookEx(h);
        }
        MAIN_HWND.store(null_mut(), Ordering::Release);
        remove_tray_icon(hwnd);
        CloseHandle(h_mutex);
    }
}
