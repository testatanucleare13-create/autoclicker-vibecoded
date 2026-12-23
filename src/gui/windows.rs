use super::{Backend, ClickMode, ClickPosition, Options, RunControl, RuntimeStats, TimerMode};
use std::{
    ffi::c_void,
    ptr,
    sync::{Arc, Mutex, OnceLock, atomic::Ordering},
    thread,
};

type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;
const WS_OVERLAPPEDWINDOW: u32 = 0x00cf0000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_CHILD: u32 = 0x40000000;
const WS_BORDER: u32 = 0x00800000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_VSCROLL: u32 = 0x00200000;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_NUMBER: u32 = 0x2000;
const CBS_DROPDOWNLIST: u32 = 0x0003;
const WM_CREATE: u32 = 1;
const WM_DESTROY: u32 = 2;
const WM_CLOSE: u32 = 0x0010;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const TRANSPARENT: i32 = 1;
const COLOR_BTNFACE: i32 = 15;
const CB_ADDSTRING: u32 = 0x0143;
const CB_SETCURSEL: u32 = 0x014e;
const CB_GETCURSEL: u32 = 0x0147;
const ID_INTERVAL: usize = 100;
const ID_COUNT: usize = 101;
const ID_BUTTON: usize = 102;
const ID_START: usize = 103;
const ID_MODE: usize = 104;
const ID_POSITION: usize = 105;
const ID_X: usize = 106;
const ID_Y: usize = 107;
const ID_HOLD: usize = 108;
const ID_LANGUAGE: usize = 109;
const ID_MACRO: usize = 111;
const ID_PICK: usize = 112;
const ID_PREVIEW: usize = 113;
const TIMER_ID: usize = 1;
const IMAGE_ICON: u32 = 1;
const LR_LOADFROMFILE: u32 = 0x0010;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    point: Point,
    private: u32,
}
#[repr(C)]
struct WndClassW {
    style: u32,
    proc: Option<WndProc>,
    class_extra: i32,
    window_extra: i32,
    instance: Hinstance,
    icon: Hwnd,
    cursor: Hwnd,
    background: Hwnd,
    menu_name: *const u16,
    class_name: *const u16,
}
struct App {
    hwnd: Hwnd,
    interval: Hwnd,
    count: Hwnd,
    button: Hwnd,
    mode: Hwnd,
    position: Hwnd,
    x: Hwnd,
    y: Hwnd,
    points: Hwnd,
    macro_sequence: Hwnd,
    hold: Hwnd,
    status: Hwnd,
    coord_preview: Hwnd,
    pick_deadline: Option<std::time::Instant>,
    error_label: Hwnd,
    stats: Hwnd,
    start: Hwnd,
    running: Arc<RunControl>,
    message: Arc<Mutex<String>>,
    last_error: Arc<Mutex<Option<String>>>,
    displayed_error: Option<String>,
    runtime_stats: Arc<RuntimeStats>,
    worker: Option<thread::JoinHandle<()>>,
}
unsafe impl Send for App {}
static APP: OnceLock<Mutex<Option<App>>> = OnceLock::new();
fn app() -> &'static Mutex<Option<App>> {
    APP.get_or_init(|| Mutex::new(None))
}
fn stop_and_join_worker() {
    let (running, worker) = {
        let mut guard = app().lock().unwrap();
        let Some(state) = guard.as_mut() else {
            return;
        };
        (state.running.clone(), state.worker.take())
    };
    running.stop();
    if let Some(worker) = worker {
        let _ = worker.join();
    }
}
fn wide(s: &str) -> Vec<u16> {
    crate::i18n::t(s).encode_utf16().chain(Some(0)).collect()
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Hwnd,
        instance: Hinstance,
        param: *mut c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn LoadImageW(
        instance: Hinstance,
        name: *const u16,
        image_type: u32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> Hwnd;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
    fn SendMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn SetTimer(hwnd: Hwnd, id: usize, interval: u32, callback: *const c_void) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const c_void, erase: i32) -> i32;
    fn GetSysColorBrush(index: i32) -> Hwnd;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
    fn SetBkMode(hdc: *mut c_void, mode: i32) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
}

unsafe fn control(
    parent: Hwnd,
    class: &str,
    title: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: usize,
    instance: Hinstance,
) -> Hwnd {
    CreateWindowExW(
        0,
        wide(class).as_ptr(),
        wide(title).as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as Hwnd,
        instance,
        ptr::null_mut(),
    )
}
unsafe fn add_combo(combo: Hwnd, values: &[&str], selected: usize) {
    for value in values {
        SendMessageW(combo, CB_ADDSTRING, 0, wide(value).as_ptr() as isize);
    }
    SendMessageW(combo, CB_SETCURSEL, selected, 0);
}
unsafe extern "system" fn wndproc(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_CREATE => {
            let instance = GetModuleHandleW(ptr::null());
            let heading = control(hwnd, "STATIC", "AutoClick", 0, 28, 22, 400, 36, 1, instance);
            let _ = heading;
            control(hwnd, "STATIC", "Lingua", 0, 236, 26, 60, 24, 11, instance);
            let language = control(
                hwnd,
                "COMBOBOX",
                "",
                CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                298,
                20,
                150,
                240,
                ID_LANGUAGE,
                instance,
            );
            add_combo(
                language,
                &crate::i18n::LANGUAGE_NAMES,
                crate::i18n::language_index(),
            );
            control(
                hwnd,
                "STATIC",
                "Intervallo tra i click (ms)",
                0,
                30,
                82,
                210,
                24,
                2,
                instance,
            );
            let interval = control(
                hwnd,
                "EDIT",
                "10",
                WS_BORDER | ES_AUTOHSCROLL | ES_NUMBER | WS_TABSTOP,
                270,
                78,
                170,
                28,
                ID_INTERVAL,
                instance,
            );
            control(
                hwnd,
                "STATIC",
                "Numero di operazioni (0 = infinito)",
                0,
                30,
                132,
                220,
                24,
                3,
                instance,
            );
            let count = control(
                hwnd,
                "EDIT",
                "0",
                WS_BORDER | ES_AUTOHSCROLL | ES_NUMBER | WS_TABSTOP,
                270,
                128,
                170,
                28,
                ID_COUNT,
                instance,
            );
            control(
                hwnd,
                "STATIC",
                "Pulsante del mouse",
                0,
                30,
                182,
                210,
                24,
                4,
                instance,
            );
            let button = control(
                hwnd,
                "COMBOBOX",
                "",
                CBS_DROPDOWNLIST | WS_TABSTOP,
                270,
                176,
                170,
                120,
                ID_BUTTON,
                instance,
            );
            add_combo(button, &["Sinistro", "Centrale", "Destro"], 0);
            control(hwnd, "STATIC", "Modalità", 0, 30, 232, 210, 24, 5, instance);
            let mode = control(
                hwnd,
                "COMBOBOX",
                "",
                CBS_DROPDOWNLIST | WS_TABSTOP,
                270,
                226,
                170,
                100,
                ID_MODE,
                instance,
            );
            add_combo(mode, &["Singolo", "Doppio", "Pressione prolungata"], 0);
            control(
                hwnd,
                "STATIC",
                "Posizione",
                0,
                30,
                282,
                210,
                24,
                6,
                instance,
            );
            let position = control(
                hwnd,
                "COMBOBOX",
                "",
                CBS_DROPDOWNLIST | WS_TABSTOP,
                270,
                276,
                170,
                100,
                ID_POSITION,
                instance,
            );
            add_combo(position, &["Cursore attuale", "Coordinate fisse"], 0);
            control(
                hwnd,
                "STATIC",
                "Coordinate X / Y",
                0,
                30,
                332,
                210,
                24,
                7,
                instance,
            );
            let x = control(
                hwnd,
                "EDIT",
                "0",
                WS_BORDER | ES_AUTOHSCROLL | ES_NUMBER | WS_TABSTOP,
                270,
                326,
                80,
                28,
                ID_X,
                instance,
            );
            let y = control(
                hwnd,
                "EDIT",
                "0",
                WS_BORDER | ES_AUTOHSCROLL | ES_NUMBER | WS_TABSTOP,
                360,
                326,
                80,
                28,
                ID_Y,
                instance,
            );
            control(
                hwnd,
                "STATIC",
                "Durata pressione (ms)",
                0,
                30,
                382,
                210,
                24,
                8,
                instance,
            );
            let hold = control(
                hwnd,
                "EDIT",
                "500",
                WS_BORDER | ES_AUTOHSCROLL | ES_NUMBER | WS_TABSTOP,
                270,
                376,
                170,
                28,
                ID_HOLD,
                instance,
            );
            control(
                hwnd,
                "STATIC",
                "Punti X,Y separati da ;",
                0,
                30,
                422,
                210,
                24,
                11,
                instance,
            );
            let points = control(
                hwnd,
                "EDIT",
                "",
                WS_BORDER | ES_AUTOHSCROLL | WS_TABSTOP,
                270,
                416,
                170,
                28,
                110,
                instance,
            );
            control(
                hwnd,
                "STATIC",
                "Macro click/pause",
                0,
                30,
                460,
                210,
                24,
                12,
                instance,
            );
            let macro_sequence = control(
                hwnd,
                "EDIT",
                "",
                WS_BORDER | ES_AUTOHSCROLL | WS_TABSTOP,
                270,
                454,
                170,
                28,
                ID_MACRO,
                instance,
            );
            let status = control(hwnd, "STATIC", "Pronto", 0, 30, 500, 410, 42, 9, instance);
            let stats = control(
                hwnd,
                "STATIC",
                "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -",
                0,
                30,
                525,
                410,
                24,
                10,
                instance,
            );
            let start = control(
                hwnd,
                "BUTTON",
                "Avvia autoclicker",
                WS_TABSTOP,
                30,
                555,
                410,
                42,
                ID_START,
                instance,
            );
            control(
                hwnd,
                "BUTTON",
                "Rileva coordinate (3 s)",
                WS_TABSTOP,
                30,
                605,
                235,
                30,
                ID_PICK,
                instance,
            );
            control(
                hwnd,
                "BUTTON",
                "Anteprima",
                WS_TABSTOP,
                275,
                605,
                165,
                30,
                ID_PREVIEW,
                instance,
            );
            let coord_preview = control(
                hwnd,
                "STATIC",
                "Coordinate: cursore attuale",
                0,
                30,
                640,
                410,
                24,
                13,
                instance,
            );
            let error_label = control(hwnd, "STATIC", "", 0, 30, 533, 410, 34, 12, instance);
            let state = App {
                hwnd,
                interval,
                count,
                button,
                mode,
                position,
                x,
                y,
                points,
                macro_sequence,
                hold,
                status,
                coord_preview,
                pick_deadline: None,
                error_label,
                stats,
                start,
                running: Arc::new(RunControl::new()),
                message: Arc::new(Mutex::new("Pronto".into())),
                last_error: Arc::new(Mutex::new(None)),
                displayed_error: None,
                runtime_stats: Arc::new(RuntimeStats::default()),
                worker: None,
            };
            *app().lock().unwrap() = Some(state);
            SetTimer(hwnd, TIMER_ID, 200, ptr::null());
            0
        }
        WM_COMMAND if (wp & 0xffff) == ID_LANGUAGE && (wp >> 16) & 0xffff == 1 => {
            let index = SendMessageW(lp as Hwnd, CB_GETCURSEL, 0, 0);
            if index >= 0 {
                stop_and_join_worker();
                crate::i18n::restart_for_language(index as usize);
            }
            0
        }
        WM_COMMAND if (wp & 0xffff) == ID_PICK => {
            if let Some(state) = app().lock().unwrap().as_mut() {
                if state.pick_deadline.is_some() {
                    state.pick_deadline = None;
                    *state.message.lock().unwrap() = "Rilevamento annullato".into();
                } else {
                    state.pick_deadline =
                        Some(std::time::Instant::now() + std::time::Duration::from_secs(3));
                    *state.message.lock().unwrap() =
                        "Sposta il cursore sul punto desiderato (3 s)...".into();
                }
            }
            0
        }
        WM_COMMAND if (wp & 0xffff) == ID_PREVIEW => {
            if let Some(state) = app().lock().unwrap().as_ref() {
                let x = read_number(state.x).min(i32::MAX as u64) as i32;
                let y = read_number(state.y).min(i32::MAX as u64) as i32;
                match crate::platform::move_cursor_preview(Backend::Windows, x, y) {
                    Ok(()) => {
                        *state.message.lock().unwrap() =
                            format!("Anteprima spostata su X={x}, Y={y}");
                    }
                    Err(err) => {
                        *state.message.lock().unwrap() =
                            crate::i18n::t("Errore: {error}").replace("{error}", &err);
                    }
                }
            }
            0
        }
        WM_COMMAND if (wp & 0xffff) == ID_START => {
            let mut guard = app().lock().unwrap();
            let Some(state) = guard.as_mut() else {
                return 0;
            };
            if state.running.is_running() {
                state.running.stop();
                *state.message.lock().unwrap() = "Arresto in corso...".into();
                return 0;
            }
            let interval = match read_u64_field(state.interval, "Intervallo") {
                Ok(v) => v,
                Err(err) => {
                    *state.message.lock().unwrap() = err;
                    return 0;
                }
            };
            let count = match read_u64_field(state.count, "Numero di operazioni") {
                Ok(v) => v,
                Err(err) => {
                    *state.message.lock().unwrap() = err;
                    return 0;
                }
            };
            let button = SendMessageW(state.button, CB_GETCURSEL, 0, 0) as u32 + 1;
            let mode = match SendMessageW(state.mode, CB_GETCURSEL, 0, 0) {
                1 => ClickMode::Double,
                2 => ClickMode::Hold,
                _ => ClickMode::Single,
            };
            let position = if SendMessageW(state.position, CB_GETCURSEL, 0, 0) == 1 {
                ClickPosition::Fixed
            } else {
                ClickPosition::Current
            };
            let points = match super::parse_points(&read_text(state.points)) {
                Ok(points) => points,
                Err(error) => {
                    *state.message.lock().unwrap() = format!("Punti non validi: {error}");
                    return 0;
                }
            };
            let position = if points.is_empty() {
                position
            } else {
                ClickPosition::Fixed
            };
            let macro_steps = match super::parse_macro(&read_text(state.macro_sequence)) {
                Ok(steps) => steps,
                Err(error) => {
                    *state.message.lock().unwrap() = format!("Macro non valida: {error}");
                    return 0;
                }
            };
            let x = match read_i32_field(state.x, "Coordinata X") {
                Ok(v) => v,
                Err(err) => {
                    *state.message.lock().unwrap() = err;
                    return 0;
                }
            };
            let y = match read_i32_field(state.y, "Coordinata Y") {
                Ok(v) => v,
                Err(err) => {
                    *state.message.lock().unwrap() = err;
                    return 0;
                }
            };
            let hold_ms = match read_u64_field(state.hold, "Durata pressione") {
                Ok(v) => v,
                Err(err) => {
                    *state.message.lock().unwrap() = err;
                    return 0;
                }
            };
            let opts = Options {
                interval_ms: interval,
                interval_max_ms: interval,
                count,
                button,
                backend: Backend::Windows,
                mode,
                timer_mode: TimerMode::Balanced,
                position,
                x,
                y,
                hold_ms,
                delay_ms: 0,
                max_runtime_ms: 0,
                stop_on_input: false,
                points,
                macro_steps,
            };
            if let Err(err) = super::validate_options(&opts) {
                *state.message.lock().unwrap() = err;
                return 0;
            }
            if !state.running.start() {
                *state.message.lock().unwrap() = "Arresto in corso...".into();
                return 0;
            }
            let prev_worker = state.worker.take();
            state.runtime_stats.reset();
            *state.last_error.lock().unwrap() = None;
            *state.message.lock().unwrap() = "Avvio...".into();
            let running = state.running.clone();
            let message = state.message.clone();
            let last_error = state.last_error.clone();
            let runtime_stats = state.runtime_stats.clone();
            drop(guard);
            if let Some(worker) = prev_worker {
                let _ = worker.join();
            }
            let worker_running = running.clone();
            let spawned = thread::Builder::new()
                .name("autoclicker-input".into())
                .spawn(move || {
                    match super::run_worker_with_stats(opts, &worker_running, &runtime_stats) {
                        Ok(()) if worker_running.is_running() => {
                            *message.lock().unwrap() = "Completato".into()
                        }
                        Ok(()) => *message.lock().unwrap() = "Fermato".into(),
                        Err(e) => {
                            let err = crate::i18n::t("Errore: {error}").replace("{error}", &e);
                            *message.lock().unwrap() = err.clone();
                            *last_error.lock().unwrap() = Some(err);
                        }
                    }
                    super::record_session(&runtime_stats);
                    worker_running.finish();
                });
            match spawned {
                Ok(worker) => {
                    if let Some(state) = app().lock().unwrap().as_mut() {
                        state.worker = Some(worker);
                    } else {
                        running.stop();
                        let _ = worker.join();
                    }
                }
                Err(_) => {
                    running.finish();
                    if let Some(state) = app().lock().unwrap().as_mut() {
                        let err = crate::i18n::t("Impossibile avviare il thread dei click.");
                        *state.message.lock().unwrap() = err.clone();
                        *state.last_error.lock().unwrap() = Some(err);
                    }
                }
            }
            0
        }
        WM_CLOSE => {
            KillTimer(hwnd, TIMER_ID);
            stop_and_join_worker();
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_CTLCOLORSTATIC => {
            if let Some(state) = app().lock().unwrap().as_ref()
                && lp as Hwnd == state.error_label
            {
                SetTextColor(wp as *mut c_void, 0x001823b4);
                SetBkMode(wp as *mut c_void, TRANSPARENT);
                return GetSysColorBrush(COLOR_BTNFACE) as isize;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_TIMER => {
            if let Some(state) = app().lock().unwrap().as_mut() {
                if let Some(end) = state.pick_deadline {
                    let now = std::time::Instant::now();
                    if now < end {
                        let secs = end.saturating_duration_since(now).as_secs_f32();
                        let text = match crate::platform::current_cursor_position() {
                            Ok((cx, cy)) => format!("Rilevamento... ({cx}, {cy}) | {secs:.1} s"),
                            Err(err) => {
                                state.pick_deadline = None;
                                *state.message.lock().unwrap() =
                                    crate::i18n::t("Errore: {error}").replace("{error}", &err);
                                format!("Errore: {err}")
                            }
                        };
                        let wide_preview: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
                        SetWindowTextW(state.coord_preview, wide_preview.as_ptr());
                    } else {
                        state.pick_deadline = None;
                        match crate::platform::current_cursor_position() {
                            Ok((cx, cy)) => {
                                let cx = cx.max(0);
                                let cy = cy.max(0);
                                let wx: Vec<u16> =
                                    cx.to_string().encode_utf16().chain(Some(0)).collect();
                                let wy: Vec<u16> =
                                    cy.to_string().encode_utf16().chain(Some(0)).collect();
                                SetWindowTextW(state.x, wx.as_ptr());
                                SetWindowTextW(state.y, wy.as_ptr());
                                SendMessageW(state.position, CB_SETCURSEL, 1, 0);
                                let msg = format!("Coordinate catturate: X={cx}, Y={cy}");
                                *state.message.lock().unwrap() = msg.clone();
                                let wide_preview: Vec<u16> =
                                    msg.encode_utf16().chain(Some(0)).collect();
                                SetWindowTextW(state.coord_preview, wide_preview.as_ptr());
                            }
                            Err(err) => {
                                *state.message.lock().unwrap() =
                                    crate::i18n::t("Errore: {error}").replace("{error}", &err);
                            }
                        }
                    }
                } else {
                    let preview = if SendMessageW(state.position, CB_GETCURSEL, 0, 0) == 1 {
                        format!(
                            "Anteprima coordinate: X={}, Y={}",
                            read_number(state.x),
                            read_number(state.y)
                        )
                    } else {
                        "Coordinate: cursore attuale".to_string()
                    };
                    let wide_preview: Vec<u16> = preview.encode_utf16().chain(Some(0)).collect();
                    SetWindowTextW(state.coord_preview, wide_preview.as_ptr());
                }
                let current_error = state.last_error.lock().unwrap().clone();
                if state.displayed_error != current_error {
                    let text: Vec<u16> = current_error
                        .as_deref()
                        .unwrap_or("")
                        .encode_utf16()
                        .chain(Some(0))
                        .collect();
                    SetWindowTextW(state.error_label, text.as_ptr());
                    InvalidateRect(state.error_label, ptr::null(), 1);
                    state.displayed_error = current_error;
                }
                let status = state.message.lock().unwrap().clone();
                SetWindowTextW(state.status, wide(&status).as_ptr());
                let clicks = state.runtime_stats.clicks.load(Ordering::Relaxed);
                let elapsed_ms = state.runtime_stats.elapsed_ms.load(Ordering::Relaxed);
                let secs = elapsed_ms / 1000;
                let rate = if elapsed_ms == 0 {
                    0.0
                } else {
                    clicks as f64 * 1000.0 / elapsed_ms as f64
                };
                let backend = state.runtime_stats.backend.lock().unwrap().clone();
                let jitter = state.runtime_stats.average_jitter_us();
                let latency = state.runtime_stats.average_latency_us();
                let failures = state.runtime_stats.failure_percent();
                let stats = format!(
                    "Click: {clicks} | {:02}:{:02} | {rate:.1}/s | J {jitter:.0}µs | I/O {latency:.0}µs | Errori {failures:.1}% | {backend}",
                    secs / 60,
                    secs % 60
                );
                SetWindowTextW(state.stats, wide(&stats).as_ptr());
                let running = state.running.is_running();
                let active = state.running.is_active();
                let button = if running {
                    "Ferma"
                } else if active {
                    "Arresto..."
                } else {
                    "Avvia autoclicker"
                };
                SetWindowTextW(state.start, wide(button).as_ptr());
                EnableWindow(state.start, if active && !running { 0 } else { 1 });
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            stop_and_join_worker();
            *app().lock().unwrap() = None;
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
unsafe fn read_text(hwnd: Hwnd) -> String {
    let mut buffer = [0u16; 512];
    let len = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
    String::from_utf16_lossy(&buffer[..len.max(0) as usize])
}
unsafe fn read_number(hwnd: Hwnd) -> u64 {
    read_text(hwnd).trim().parse().unwrap_or(0)
}

unsafe fn read_u64_field(hwnd: Hwnd, field_name: &str) -> Result<u64, String> {
    let mut buffer = [0u16; 64];
    let len = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
    let raw = String::from_utf16_lossy(&buffer[..len.max(0) as usize]);
    raw.trim()
        .parse::<u64>()
        .map_err(|_| format!("{field_name}: inserisci un numero intero >= 0"))
}

unsafe fn read_i32_field(hwnd: Hwnd, field_name: &str) -> Result<i32, String> {
    let mut buffer = [0u16; 64];
    let len = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
    let raw = String::from_utf16_lossy(&buffer[..len.max(0) as usize]);
    raw.trim()
        .parse::<i32>()
        .map_err(|_| format!("{field_name}: inserisci un numero intero valido"))
}

pub fn launch() {
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide("AutoClickWindow");
        let icon_path = std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(|dir| dir.join("autoclicker.ico")));
        let icon_name = icon_path
            .as_ref()
            .map(|path| wide(&path.to_string_lossy()))
            .unwrap_or_default();
        let icon = if icon_name.is_empty() {
            ptr::null_mut()
        } else {
            LoadImageW(
                ptr::null_mut(),
                icon_name.as_ptr(),
                IMAGE_ICON,
                0,
                0,
                LR_LOADFROMFILE,
            )
        };
        let class = WndClassW {
            style: 3,
            proc: Some(wndproc),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon,
            cursor: ptr::null_mut(),
            background: 6usize as Hwnd,
            menu_name: ptr::null(),
            class_name: class_name.as_ptr(),
        };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            wide("Autoclicker").as_ptr(),
            WS_OVERLAPPEDWINDOW,
            100,
            100,
            510,
            725,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            ptr::null_mut(),
        );
        if window.is_null() {
            return;
        }
        ShowWindow(window, 5);
        UpdateWindow(window);
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
