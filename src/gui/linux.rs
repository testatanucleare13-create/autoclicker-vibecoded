#![allow(unsafe_op_in_unsafe_fn)]
use super::{
    Backend, ClickMode, ClickPosition, EngineState, Options, RunControl, RuntimeStats, TimerMode,
};
use std::{
    ffi::{CString, c_char, c_int, c_void},
    ptr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

#[repr(C)]
struct GtkApplication(c_void);
#[repr(C)]
struct GtkWidget(c_void);
#[repr(C)]
struct GtkCssProvider(c_void);
type Signal = Option<unsafe extern "C" fn()>;
type Source = Option<unsafe extern "C" fn(*mut c_void) -> c_int>;

#[link(name = "gtk-4")]
unsafe extern "C" {
    fn gtk_application_new(id: *const c_char, flags: u32) -> *mut GtkApplication;
    fn gtk_application_window_new(app: *mut GtkApplication) -> *mut GtkWidget;
    fn gtk_window_set_title(window: *mut GtkWidget, title: *const c_char);
    fn gtk_window_set_transient_for(window: *mut GtkWidget, parent: *mut GtkWidget);
    fn gtk_window_destroy(window: *mut GtkWidget);
    fn gtk_window_set_default_size(window: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_window_set_child(window: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_scrolled_window_new() -> *mut GtkWidget;
    fn gtk_scrolled_window_set_child(window: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_window_present(window: *mut GtkWidget);
    fn gtk_box_new(orientation: c_int, spacing: c_int) -> *mut GtkWidget;
    fn gtk_box_append(b: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_label_new(text: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(label: *mut GtkWidget, text: *const c_char);
    fn gtk_entry_new() -> *mut GtkWidget;
    fn gtk_editable_get_text(editable: *mut GtkWidget) -> *const c_char;
    fn gtk_editable_set_text(editable: *mut GtkWidget, text: *const c_char);
    fn gtk_label_set_xalign(label: *mut GtkWidget, align: f32);
    fn gtk_label_set_wrap(label: *mut GtkWidget, wrap: c_int);
    fn gtk_button_new_with_label(text: *const c_char) -> *mut GtkWidget;
    fn gtk_button_set_label(button: *mut GtkWidget, text: *const c_char);
    fn gtk_widget_set_sensitive(widget: *mut GtkWidget, sensitive: c_int);
    fn gtk_widget_set_visible(widget: *mut GtkWidget, visible: c_int);
    fn gtk_spin_button_new_with_range(min: f64, max: f64, step: f64) -> *mut GtkWidget;
    fn gtk_spin_button_set_value(spin: *mut GtkWidget, value: f64);
    fn gtk_spin_button_get_value_as_int(spin: *mut GtkWidget) -> c_int;
    fn gtk_check_button_new_with_label(label: *const c_char) -> *mut GtkWidget;
    fn gtk_check_button_get_active(button: *mut GtkWidget) -> c_int;
    fn gtk_check_button_set_active(button: *mut GtkWidget, active: c_int);
    fn gtk_drop_down_new_from_strings(strings: *const *const c_char) -> *mut GtkWidget;
    fn gtk_drop_down_get_selected(dropdown: *mut GtkWidget) -> u32;
    fn gtk_drop_down_set_selected(dropdown: *mut GtkWidget, selected: u32);
    fn gtk_widget_set_margin_top(widget: *mut GtkWidget, margin: c_int);
    fn gtk_widget_set_margin_bottom(widget: *mut GtkWidget, margin: c_int);
    fn gtk_widget_set_margin_start(widget: *mut GtkWidget, margin: c_int);
    fn gtk_widget_set_margin_end(widget: *mut GtkWidget, margin: c_int);
    fn gtk_widget_add_css_class(widget: *mut GtkWidget, name: *const c_char);
    fn gtk_widget_remove_css_class(widget: *mut GtkWidget, name: *const c_char);
    fn gtk_widget_set_hexpand(widget: *mut GtkWidget, expand: c_int);
    fn gtk_widget_set_vexpand(widget: *mut GtkWidget, expand: c_int);
    fn gtk_css_provider_new() -> *mut GtkCssProvider;
    fn gtk_css_provider_load_from_data(
        provider: *mut GtkCssProvider,
        css: *const c_char,
        len: isize,
    );
    fn gtk_style_context_add_provider_for_display(
        display: *mut c_void,
        provider: *mut c_void,
        priority: u32,
    );
    fn gdk_display_get_default() -> *mut c_void;
    fn gtk_settings_get_for_display(display: *mut c_void) -> *mut c_void;
}

#[link(name = "gio-2.0")]
unsafe extern "C" {
    fn g_application_run(app: *mut GtkApplication, argc: c_int, argv: *mut *mut c_char) -> c_int;
}
#[link(name = "gobject-2.0")]
unsafe extern "C" {
    fn g_object_ref(object: *mut c_void) -> *mut c_void;
    fn g_object_unref(object: *mut c_void);
    fn g_object_set(object: *mut c_void, first_property_name: *const c_char, ...);
    fn g_signal_connect_data(
        instance: *mut c_void,
        signal: *const c_char,
        callback: Signal,
        data: *mut c_void,
        destroy: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
        flags: u32,
    ) -> u64;
}
#[link(name = "glib-2.0")]
unsafe extern "C" {
    fn g_timeout_add(interval_ms: u32, callback: Source, data: *mut c_void) -> u32;
    fn g_source_remove(tag: u32) -> c_int;
}

struct AppState {
    app: *mut GtkApplication,
    window: *mut GtkWidget,
    settings_window: *mut GtkWidget,
    interval: *mut GtkWidget,
    interval_max: *mut GtkWidget,
    count: *mut GtkWidget,
    button: *mut GtkWidget,
    backend: *mut GtkWidget,
    mode: *mut GtkWidget,
    timer_mode: *mut GtkWidget,
    position: *mut GtkWidget,
    x: *mut GtkWidget,
    y: *mut GtkWidget,
    coord_preview: *mut GtkWidget,
    pick_deadline: Mutex<Option<std::time::Instant>>,
    points: *mut GtkWidget,
    hold: *mut GtkWidget,
    delay: *mut GtkWidget,
    max_runtime: *mut GtkWidget,
    stop_on_input: *mut GtkWidget,
    macro_sequence: *mut GtkWidget,
    macro_click_count: *mut GtkWidget,
    macro_interval_min: *mut GtkWidget,
    macro_interval_max: *mut GtkWidget,
    macro_pause_ms: *mut GtkWidget,
    status: *mut GtkWidget,
    state_badge: *mut GtkWidget,
    last_engine_state: Mutex<Option<EngineState>>,
    error_box: *mut GtkWidget,
    error_label: *mut GtkWidget,
    settings_error_box: *mut GtkWidget,
    settings_error_label: *mut GtkWidget,
    stats_label: *mut GtkWidget,
    start: *mut GtkWidget,
    running: Arc<RunControl>,
    message: Arc<Mutex<String>>,
    last_error: Arc<Mutex<Option<String>>>,
    settings_error: Arc<Mutex<Option<String>>>,
    stats: Arc<RuntimeStats>,
    profile_path: *mut GtkWidget,
    status_timer: u32,
    css: *mut GtkCssProvider,
    hotkey_toggle: Arc<AtomicBool>,
    hotkey_status: Arc<Mutex<String>>,
    hotkey_label: *mut GtkWidget,
    worker: Mutex<Option<thread::JoinHandle<()>>>,
    hotkey_stop: Arc<AtomicBool>,
    hotkey_worker: Mutex<Option<thread::JoinHandle<()>>>,
}

const LIGHT_CSS: &str = "window { background: #f4f6fb; color: #172033; } .page { padding: 28px; } .settings-page { padding: 14px; } .hero { font-size: 28px; font-weight: 750; color: #14213d; } .subtitle { color: #667085; font-size: 13px; } .card { background: white; border: 1px solid #e4e8f0; border-radius: 12px; padding: 14px; } .section-title { font-size: 12px; font-weight: 700; color: #8992a5; } .field-label { font-weight: 600; } .status { color: #596579; padding: 8px 2px; } .state-badge { border-radius: 999px; padding: 3px 10px; font-size: 12px; font-weight: 700; } .state-idle { background: #e8ecf4; color: #475467; } .state-starting { background: #fef0c7; color: #b54708; } .state-running { background: #d1fadf; color: #027a48; } .state-stopping { background: #ffead5; color: #c4320a; } .state-error { background: #fee4e2; color: #b42318; } .error-banner { background: #fef3f2; color: #b42318; border: 1px solid #fecdca; border-radius: 10px; padding: 8px 12px; font-size: 13px; } button.suggested-action { background: #3459e6; color: white; border-radius: 10px; min-height: 42px; font-weight: 700; } spinbutton, dropdown { min-width: 145px; min-height: 30px; }";
const DARK_CSS: &str = "window { background: #151922; color: #e7eaf0; } .page { padding: 28px; } .settings-page { padding: 14px; } .hero { font-size: 28px; font-weight: 750; color: #f1f4fa; } .subtitle { color: #a7b0c0; font-size: 13px; } .card { background: #202633; color: #e7eaf0; border: 1px solid #30394a; border-radius: 12px; padding: 14px; } .section-title { font-size: 12px; font-weight: 700; color: #98a4b8; } .field-label { color: #e7eaf0; font-weight: 600; } .status { color: #c1cad8; padding: 8px 2px; } .state-badge { border-radius: 999px; padding: 3px 10px; font-size: 12px; font-weight: 700; } .state-idle { background: #2a3140; color: #c1cad8; } .state-starting { background: #4a3514; color: #fec84b; } .state-running { background: #123b2a; color: #6ce9a6; } .state-stopping { background: #4a2315; color: #feb273; } .state-error { background: #4a1a1a; color: #fda29b; } .error-banner { background: #3a1919; color: #fda29b; border: 1px solid #7a271a; border-radius: 10px; padding: 8px 12px; font-size: 13px; } button { color: #e7eaf0; } button.suggested-action { background: #526ff0; color: white; border-radius: 10px; min-height: 42px; font-weight: 700; } entry, spinbutton, dropdown { background: #252d3b; color: #e7eaf0; } spinbutton, dropdown { min-width: 145px; min-height: 30px; }";

fn c(s: &str) -> CString {
    CString::new(crate::i18n::t(s)).unwrap()
}
unsafe fn label(text: &str, class: &str) -> *mut GtkWidget {
    let w = gtk_label_new(c(text).as_ptr());
    gtk_label_set_xalign(w, 0.0);
    gtk_widget_add_css_class(w, c(class).as_ptr());
    w
}
unsafe fn row(parent: *mut GtkWidget, title: &str, control: *mut GtkWidget) {
    let b = gtk_box_new(0, 10);
    let l = label(title, "field-label");
    gtk_widget_set_hexpand(l, 1);
    gtk_box_append(b, l);
    gtk_box_append(b, control);
    gtk_box_append(parent, b);
}
unsafe fn connect(
    widget: *mut GtkWidget,
    signal: &str,
    callback: unsafe extern "C" fn(*mut GtkWidget, *mut c_void),
    data: *mut c_void,
) {
    let callback: Signal = Some(std::mem::transmute(callback));
    g_signal_connect_data(widget.cast(), c(signal).as_ptr(), callback, data, None, 0);
}
unsafe fn connect_notify(
    widget: *mut GtkWidget,
    callback: unsafe extern "C" fn(*mut GtkWidget, *mut c_void, *mut c_void),
) {
    let callback: Signal = Some(std::mem::transmute(callback));
    g_signal_connect_data(
        widget.cast(),
        c("notify::selected").as_ptr(),
        callback,
        ptr::null_mut(),
        None,
        0,
    );
}

unsafe extern "C" fn activate(app: *mut GtkApplication, _: *mut c_void) {
    let window = gtk_application_window_new(app);
    gtk_window_set_title(window, c("Autoclicker").as_ptr());
    gtk_window_set_default_size(window, 420, 330);
    let settings_window = gtk_application_window_new(app);
    // Keep the hidden settings window and its child controls alive until it is opened.
    g_object_ref(settings_window.cast());
    gtk_window_set_title(settings_window, c("Impostazioni · AutoClick").as_ptr());
    gtk_window_set_default_size(settings_window, 540, 700);
    gtk_window_set_transient_for(settings_window, window);

    let css = gtk_css_provider_new();
    let stylesheet = c(LIGHT_CSS);
    gtk_css_provider_load_from_data(css, stylesheet.as_ptr(), -1);
    gtk_style_context_add_provider_for_display(gdk_display_get_default(), css.cast(), 800);

    let page = gtk_box_new(1, 18);
    gtk_widget_add_css_class(page, c("page").as_ptr());
    let title = label("AutoClick", "hero");
    gtk_box_append(page, title);
    let sub = label("Controllo semplice, click precisi.", "subtitle");
    gtk_box_append(page, sub);

    let status_row = gtk_box_new(0, 8);
    let state_badge = label("● Inattivo", "state-badge");
    gtk_widget_add_css_class(state_badge, c("state-idle").as_ptr());
    gtk_box_append(status_row, state_badge);
    let status = label("Pronto", "status");
    gtk_widget_set_hexpand(status, 1);
    gtk_box_append(status_row, status);
    gtk_box_append(page, status_row);
    let error_box = gtk_box_new(0, 8);
    gtk_widget_add_css_class(error_box, c("error-banner").as_ptr());
    let error_label = label("", "subtitle");
    gtk_label_set_wrap(error_label, 1);
    gtk_widget_set_hexpand(error_label, 1);
    let dismiss_error = gtk_button_new_with_label(c("✕").as_ptr());
    gtk_box_append(error_box, error_label);
    gtk_box_append(error_box, dismiss_error);
    gtk_widget_set_visible(error_box, 0);
    gtk_box_append(page, error_box);
    let stats_label = label(
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —",
        "subtitle",
    );
    gtk_box_append(page, stats_label);
    let start = gtk_button_new_with_label(c("Avvia autoclicker").as_ptr());
    gtk_widget_add_css_class(start, c("suggested-action").as_ptr());
    gtk_box_append(page, start);
    let settings = gtk_button_new_with_label(c("Impostazioni e profili…").as_ptr());
    gtk_box_append(page, settings);
    let foot = label(&super::linux_backend_status(), "subtitle");
    gtk_box_append(page, foot);
    let hotkey_label = label("Hotkey globale: registrazione…", "subtitle");
    gtk_box_append(page, hotkey_label);

    let settings_page = gtk_box_new(1, 10);
    gtk_widget_add_css_class(settings_page, c("page").as_ptr());
    gtk_widget_add_css_class(settings_page, c("settings-page").as_ptr());
    let settings_title = label("Impostazioni", "hero");
    gtk_box_append(settings_page, settings_title);
    let languages: Vec<CString> = crate::i18n::LANGUAGE_NAMES
        .iter()
        .map(|name| CString::new(*name).unwrap())
        .collect();
    let mut language_items: Vec<*const c_char> =
        languages.iter().map(|name| name.as_ptr()).collect();
    language_items.push(ptr::null());
    let language = gtk_drop_down_new_from_strings(language_items.as_ptr());
    gtk_drop_down_set_selected(language, crate::i18n::language_index() as u32);
    row(settings_page, "Lingua", language);
    connect_notify(language, change_language);
    let dark_mode = gtk_check_button_new_with_label(c("Modalità scura").as_ptr());
    gtk_box_append(settings_page, dark_mode);
    let card = gtk_box_new(1, 8);
    gtk_widget_add_css_class(card, c("card").as_ptr());
    gtk_box_append(card, label("CONFIGURAZIONE", "section-title"));
    let interval = gtk_spin_button_new_with_range(1.0, 60000.0, 1.0);
    gtk_spin_button_set_value(interval, 10.0);
    row(card, "Intervallo (ms)", interval);
    let interval_max = gtk_spin_button_new_with_range(1.0, 60000.0, 1.0);
    gtk_spin_button_set_value(interval_max, 10.0);
    row(card, "Intervallo massimo (ms)", interval_max);
    let count = gtk_spin_button_new_with_range(0.0, 10000000.0, 1.0);
    gtk_spin_button_set_value(count, 0.0);
    row(card, "Numero di operazioni (0 = infinito)", count);
    let buttons = [c("Sinistro"), c("Centrale"), c("Destro")];
    let button_items = [
        buttons[0].as_ptr(),
        buttons[1].as_ptr(),
        buttons[2].as_ptr(),
        ptr::null(),
    ];
    let button = gtk_drop_down_new_from_strings(button_items.as_ptr());
    row(card, "Pulsante", button);
    let modes = [c("Singolo"), c("Doppio"), c("Pressione prolungata")];
    let mode_items = [
        modes[0].as_ptr(),
        modes[1].as_ptr(),
        modes[2].as_ptr(),
        ptr::null(),
    ];
    let mode = gtk_drop_down_new_from_strings(mode_items.as_ptr());
    row(card, "Modalità", mode);
    let timers = [c("Bilanciato"), c("Precisione (più CPU)")];
    let timer_items = [timers[0].as_ptr(), timers[1].as_ptr(), ptr::null()];
    let timer_mode = gtk_drop_down_new_from_strings(timer_items.as_ptr());
    row(card, "Timer", timer_mode);
    let positions = [c("Cursore attuale"), c("Coordinate fisse")];
    let position_items = [positions[0].as_ptr(), positions[1].as_ptr(), ptr::null()];
    let position = gtk_drop_down_new_from_strings(position_items.as_ptr());
    row(card, "Posizione", position);
    let x = gtk_spin_button_new_with_range(0.0, 100000.0, 1.0);
    row(card, "Coordinata X", x);
    let y = gtk_spin_button_new_with_range(0.0, 100000.0, 1.0);
    row(card, "Coordinata Y", y);
    let coord_actions = gtk_box_new(0, 8);
    let pick_coords = gtk_button_new_with_label(c("Rileva coordinate (3 s)").as_ptr());
    let preview_coords = gtk_button_new_with_label(c("Anteprima").as_ptr());
    gtk_box_append(coord_actions, pick_coords);
    gtk_box_append(coord_actions, preview_coords);
    gtk_box_append(card, coord_actions);
    let coord_preview = label("Coordinate: cursore attuale", "subtitle");
    gtk_box_append(card, coord_preview);
    let points = gtk_entry_new();
    gtk_editable_set_text(points, c("").as_ptr());
    row(card, "Punti X,Y separati da ;", points);
    let hold = gtk_spin_button_new_with_range(1.0, 60000.0, 1.0);
    gtk_spin_button_set_value(hold, 500.0);
    row(card, "Durata pressione (ms)", hold);
    let delay = gtk_spin_button_new_with_range(0.0, 3600000.0, 100.0);
    gtk_spin_button_set_value(delay, 3000.0);
    row(card, "Ritardo avvio (ms)", delay);
    let max_runtime = gtk_spin_button_new_with_range(0.0, 86400000.0, 1000.0);
    row(card, "Durata massima (ms)", max_runtime);
    let stop_on_input =
        gtk_check_button_new_with_label(c("Arresta al prossimo input fisico").as_ptr());
    gtk_box_append(card, stop_on_input);
    let macro_sequence = gtk_entry_new();
    gtk_editable_set_text(macro_sequence, c("").as_ptr());
    row(card, "Sequenza macro", macro_sequence);
    let macro_click_count = gtk_spin_button_new_with_range(1.0, 10000000.0, 1.0);
    gtk_spin_button_set_value(macro_click_count, 1.0);
    row(card, "Click per passo", macro_click_count);
    let macro_interval_min = gtk_spin_button_new_with_range(1.0, 60000.0, 1.0);
    gtk_spin_button_set_value(macro_interval_min, 100.0);
    row(card, "Intervallo macro minimo (ms)", macro_interval_min);
    let macro_interval_max = gtk_spin_button_new_with_range(1.0, 60000.0, 1.0);
    gtk_spin_button_set_value(macro_interval_max, 100.0);
    row(card, "Intervallo macro massimo (ms)", macro_interval_max);
    let macro_pause_ms = gtk_spin_button_new_with_range(0.0, 86400000.0, 100.0);
    gtk_spin_button_set_value(macro_pause_ms, 500.0);
    row(card, "Pausa macro (ms)", macro_pause_ms);
    let macro_buttons = gtk_box_new(0, 8);
    let add_macro_click = gtk_button_new_with_label(c("Aggiungi click").as_ptr());
    let add_macro_pause = gtk_button_new_with_label(c("Aggiungi pausa").as_ptr());
    let remove_macro_step = gtk_button_new_with_label(c("Rimuovi ultimo passo").as_ptr());
    gtk_box_append(macro_buttons, add_macro_click);
    gtk_box_append(macro_buttons, add_macro_pause);
    gtk_box_append(macro_buttons, remove_macro_step);
    gtk_box_append(card, macro_buttons);
    let backends = [c("Automatico"), c("Wayland"), c("X11")];
    let backend_items = [
        backends[0].as_ptr(),
        backends[1].as_ptr(),
        backends[2].as_ptr(),
        ptr::null(),
    ];
    let backend = gtk_drop_down_new_from_strings(backend_items.as_ptr());
    row(card, "Backend", backend);
    let profile_path = gtk_entry_new();
    gtk_editable_set_text(profile_path, c("autoclicker.toml").as_ptr());
    row(card, "File profilo", profile_path);
    let profile_buttons = gtk_box_new(0, 10);
    let load = gtk_button_new_with_label(c("Carica profilo").as_ptr());
    let save = gtk_button_new_with_label(c("Esporta profilo").as_ptr());
    let duplicate = gtk_button_new_with_label(c("Duplica").as_ptr());
    gtk_box_append(profile_buttons, load);
    gtk_box_append(profile_buttons, save);
    gtk_box_append(profile_buttons, duplicate);
    gtk_box_append(card, profile_buttons);
    let history = gtk_button_new_with_label(c("Cronologia sessioni").as_ptr());
    gtk_box_append(card, history);
    gtk_box_append(settings_page, card);
    let settings_error_box = gtk_box_new(0, 8);
    gtk_widget_add_css_class(settings_error_box, c("error-banner").as_ptr());
    let settings_error_label = label("", "subtitle");
    gtk_label_set_wrap(settings_error_label, 1);
    gtk_widget_set_hexpand(settings_error_label, 1);
    let dismiss_settings = gtk_button_new_with_label(c("✕").as_ptr());
    gtk_box_append(settings_error_box, settings_error_label);
    gtk_box_append(settings_error_box, dismiss_settings);
    gtk_widget_set_visible(settings_error_box, 0);
    gtk_box_append(settings_page, settings_error_box);

    gtk_widget_set_margin_top(page, 8);
    gtk_widget_set_margin_bottom(page, 8);
    gtk_widget_set_margin_start(page, 8);
    gtk_widget_set_margin_end(page, 8);
    gtk_window_set_child(window, page);
    gtk_widget_set_margin_top(settings_page, 4);
    gtk_widget_set_margin_bottom(settings_page, 4);
    gtk_widget_set_margin_start(settings_page, 4);
    gtk_widget_set_margin_end(settings_page, 4);
    let settings_scroll = gtk_scrolled_window_new();
    gtk_scrolled_window_set_child(settings_scroll, settings_page);
    gtk_widget_set_vexpand(settings_scroll, 1);
    gtk_window_set_child(settings_window, settings_scroll);

    let hotkey_toggle = Arc::new(AtomicBool::new(false));
    let hotkey_stop = Arc::new(AtomicBool::new(false));
    let hotkey_status = Arc::new(Mutex::new("Hotkey globale: registrazione…".into()));
    let state = Box::into_raw(Box::new(AppState {
        app,
        window,
        settings_window,
        interval,
        interval_max,
        count,
        button,
        backend,
        mode,
        timer_mode,
        position,
        x,
        y,
        coord_preview,
        pick_deadline: Mutex::new(None),
        points,
        hold,
        delay,
        max_runtime,
        stop_on_input,
        macro_sequence,
        macro_click_count,
        macro_interval_min,
        macro_interval_max,
        macro_pause_ms,
        status,
        state_badge,
        last_engine_state: Mutex::new(None),
        error_box,
        error_label,
        settings_error_box,
        settings_error_label,
        stats_label,
        start,
        running: Arc::new(RunControl::new()),
        message: Arc::new(Mutex::new("Pronto".into())),
        last_error: Arc::new(Mutex::new(None)),
        settings_error: Arc::new(Mutex::new(None)),
        stats: Arc::new(RuntimeStats::default()),
        profile_path,
        status_timer: 0,
        css,
        hotkey_toggle: hotkey_toggle.clone(),
        hotkey_status: hotkey_status.clone(),
        hotkey_label,
        worker: Mutex::new(None),
        hotkey_stop: hotkey_stop.clone(),
        hotkey_worker: Mutex::new(None),
    }));
    connect(start, "clicked", toggle, state.cast());
    connect(settings, "clicked", show_settings, settings_window.cast());
    connect(dark_mode, "toggled", toggle_theme, state.cast());
    connect(load, "clicked", load_profile_button, state.cast());
    connect(save, "clicked", save_profile_button, state.cast());
    connect(duplicate, "clicked", duplicate_profile_button, state.cast());
    connect(history, "clicked", history_button, state.cast());
    connect(
        pick_coords,
        "clicked",
        pick_coordinates_button,
        state.cast(),
    );
    connect(
        preview_coords,
        "clicked",
        preview_coordinates_button,
        state.cast(),
    );
    connect(
        add_macro_click,
        "clicked",
        add_macro_click_step,
        state.cast(),
    );
    connect(
        add_macro_pause,
        "clicked",
        add_macro_pause_step,
        state.cast(),
    );
    connect(
        remove_macro_step,
        "clicked",
        remove_macro_step_clicked,
        state.cast(),
    );
    connect(dismiss_error, "clicked", dismiss_main_error, state.cast());
    connect(
        dismiss_settings,
        "clicked",
        dismiss_settings_error,
        state.cast(),
    );
    (*state).status_timer = g_timeout_add(200, Some(update_status), state.cast());
    let hotkey_status_worker = hotkey_status.clone();
    let hotkey_toggle_worker = hotkey_toggle.clone();
    let hotkey_stop_worker = hotkey_stop.clone();
    let hotkey_worker = thread::Builder::new()
        .name("autoclicker-global-hotkey".into())
        .spawn(move || {
            if let Err(error) = crate::platform::global_shortcut::listen(
                hotkey_toggle_worker,
                hotkey_status_worker.clone(),
                hotkey_stop_worker,
                std::env::var("AUTOCLICKER_HOTKEY").unwrap_or_else(|_| "CTRL+ALT+K".into()),
            ) {
                *hotkey_status_worker.lock().unwrap() =
                    crate::i18n::t("Hotkey globale non disponibile: {error}")
                        .replace("{error}", &error);
            }
        });
    match hotkey_worker {
        Ok(worker) => *(*state).hotkey_worker.lock().unwrap() = Some(worker),
        Err(error) => {
            *hotkey_status.lock().unwrap() =
                crate::i18n::t("Hotkey globale non disponibile: {error}")
                    .replace("{error}", &error.to_string());
        }
    }
    connect_close(window, close_main, state.cast());
    connect_close(settings_window, hide_settings, ptr::null_mut());
    gtk_window_present(window);
}

unsafe extern "C" fn change_language(dropdown: *mut GtkWidget, _: *mut c_void, _: *mut c_void) {
    crate::i18n::restart_for_language(gtk_drop_down_get_selected(dropdown) as usize);
}

unsafe extern "C" fn toggle_theme(button: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let dark = gtk_check_button_get_active(button) != 0;
    let stylesheet = c(if dark { DARK_CSS } else { LIGHT_CSS });
    gtk_css_provider_load_from_data(state.css, stylesheet.as_ptr(), -1);
    let settings = gtk_settings_get_for_display(gdk_display_get_default());
    g_object_set(
        settings,
        c("gtk-application-prefer-dark-theme").as_ptr(),
        dark as c_int,
        ptr::null::<c_char>(),
    );
}

unsafe fn connect_close(
    window: *mut GtkWidget,
    callback: unsafe extern "C" fn(*mut GtkWidget, *mut c_void) -> c_int,
    data: *mut c_void,
) {
    let callback: Signal = Some(std::mem::transmute(callback));
    g_signal_connect_data(
        window.cast(),
        c("close-request").as_ptr(),
        callback,
        data,
        None,
        0,
    );
}

unsafe extern "C" fn close_main(_: *mut GtkWidget, data: *mut c_void) -> c_int {
    let state = &mut *(data.cast::<AppState>());
    if state.status_timer != 0 {
        g_source_remove(state.status_timer);
        state.status_timer = 0;
    }
    state.running.stop();
    state.hotkey_stop.store(true, Ordering::Release);
    if let Some(worker) = state.worker.lock().unwrap().take() {
        let _ = worker.join();
    }
    if let Some(worker) = state.hotkey_worker.lock().unwrap().take() {
        let _ = worker.join();
    }
    if !state.settings_window.is_null() {
        let settings_window = state.settings_window;
        state.settings_window = ptr::null_mut();
        gtk_window_destroy(settings_window);
        g_object_unref(settings_window.cast());
    }
    0
}

unsafe extern "C" fn hide_settings(window: *mut GtkWidget, _: *mut c_void) -> c_int {
    gtk_widget_set_visible(window, 0);
    1
}

unsafe extern "C" fn show_settings(_: *mut GtkWidget, data: *mut c_void) {
    gtk_window_present(data.cast());
}

unsafe extern "C" fn toggle(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    if state.running.is_running() {
        state.running.stop();
        *state.message.lock().unwrap() = "Arresto in corso…".into();
        return;
    }
    let interval = gtk_spin_button_get_value_as_int(state.interval);
    let interval_max = gtk_spin_button_get_value_as_int(state.interval_max);
    if interval < 1 || interval_max < interval {
        let err = crate::i18n::t(
            "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo.",
        );
        *state.message.lock().unwrap() = err.clone();
        *state.last_error.lock().unwrap() = Some(err);
        return;
    }
    let interval = interval as u64;
    let interval_max = interval_max as u64;
    let count = gtk_spin_button_get_value_as_int(state.count).max(0) as u64;
    let button = gtk_drop_down_get_selected(state.button) + 1;
    let backend = match gtk_drop_down_get_selected(state.backend) {
        1 => Backend::Wayland,
        2 => Backend::X11,
        _ => Backend::Auto,
    };
    let mode = match gtk_drop_down_get_selected(state.mode) {
        1 => ClickMode::Double,
        2 => ClickMode::Hold,
        _ => ClickMode::Single,
    };
    let timer_mode = if gtk_drop_down_get_selected(state.timer_mode) == 1 {
        TimerMode::Precision
    } else {
        TimerMode::Balanced
    };
    let position = if gtk_drop_down_get_selected(state.position) == 1 {
        ClickPosition::Fixed
    } else {
        ClickPosition::Current
    };
    let x = gtk_spin_button_get_value_as_int(state.x);
    let y = gtk_spin_button_get_value_as_int(state.y);
    let hold_ms = gtk_spin_button_get_value_as_int(state.hold).max(0) as u64;
    let delay_ms = gtk_spin_button_get_value_as_int(state.delay).max(0) as u64;
    let max_runtime_ms = gtk_spin_button_get_value_as_int(state.max_runtime).max(0) as u64;
    let stop_on_input = gtk_check_button_get_active(state.stop_on_input) != 0;
    let points_text =
        std::ffi::CStr::from_ptr(gtk_editable_get_text(state.points)).to_string_lossy();
    let points = match super::parse_points(&points_text) {
        Ok(points) => points,
        Err(error) => {
            state.running.finish();
            *state.message.lock().unwrap() = format!("Punti non validi: {error}");
            return;
        }
    };
    let position = if points.is_empty() {
        position
    } else {
        ClickPosition::Fixed
    };
    let macro_text =
        std::ffi::CStr::from_ptr(gtk_editable_get_text(state.macro_sequence)).to_string_lossy();
    let macro_steps = match super::parse_macro(&macro_text) {
        Ok(steps) => steps,
        Err(error) => {
            state.running.finish();
            *state.message.lock().unwrap() = format!("Macro non valida: {error}");
            return;
        }
    };
    let opts = Options {
        interval_ms: interval,
        interval_max_ms: interval_max,
        count,
        button,
        backend,
        mode,
        timer_mode,
        position,
        x,
        y,
        hold_ms,
        delay_ms: 0,
        max_runtime_ms,
        stop_on_input,
        points,
        macro_steps: Vec::new(),
    };
    let mut opts = opts;
    opts.macro_steps = macro_steps;
    let mut validation_opts = opts.clone();
    validation_opts.delay_ms = delay_ms;
    if let Err(err) = super::validate_options(&validation_opts) {
        *state.message.lock().unwrap() = err;
        return;
    }
    if !state.running.start() {
        return;
    }
    if let Some(worker) = state.worker.lock().unwrap().take() {
        let _ = worker.join();
    }
    state.stats.reset();
    *state.last_error.lock().unwrap() = None;
    *state.message.lock().unwrap() = "Connessione al backend…".into();
    let running = state.running.clone();
    let message = state.message.clone();
    let last_error = state.last_error.clone();
    let stats = state.stats.clone();
    let spawned = thread::Builder::new()
        .name("autoclicker-input".into())
        .spawn(move || {
            let countdown_end =
                std::time::Instant::now() + std::time::Duration::from_millis(delay_ms);
            while running.is_running() && std::time::Instant::now() < countdown_end {
                let left = countdown_end
                    .saturating_duration_since(std::time::Instant::now())
                    .as_secs_f32();
                *message.lock().unwrap() = crate::i18n::t("Partenza tra {seconds} s")
                    .replace("{seconds}", &format!("{left:.1}"));
                if !running.wait_for(std::time::Duration::from_millis(100), TimerMode::Balanced) {
                    break;
                }
            }
            let result = if running.is_running() {
                super::run_worker_with_stats(opts, &running, &stats)
            } else {
                Ok(())
            };
            super::record_session(&stats);
            if let Err(err) = result {
                let text = crate::i18n::t("Errore: {error}").replace("{error}", &err.to_string());
                *message.lock().unwrap() = text.clone();
                *last_error.lock().unwrap() = Some(text);
                running.finish_with_error();
            } else if running.is_running() {
                *message.lock().unwrap() = "Completato".into();
                running.finish();
            } else {
                *message.lock().unwrap() = "Fermato".into();
                running.finish();
            }
        });
    match spawned {
        Ok(worker) => *state.worker.lock().unwrap() = Some(worker),
        Err(_) => {
            state.running.finish();
            let text = crate::i18n::t("Impossibile avviare il thread dei click.");
            *state.message.lock().unwrap() = text.clone();
            *state.last_error.lock().unwrap() = Some(text);
        }
    }
}

unsafe extern "C" fn add_macro_click_step(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let count = gtk_spin_button_get_value_as_int(state.macro_click_count).max(1);
    let min = gtk_spin_button_get_value_as_int(state.macro_interval_min).max(1);
    let max = gtk_spin_button_get_value_as_int(state.macro_interval_max).max(1);
    if max < min {
        *state.message.lock().unwrap() = "Intervallo macro massimo inferiore al minimo.".into();
        return;
    }
    append_macro_step(state.macro_sequence, &format!("click:{count}@{min}-{max}"));
}

unsafe extern "C" fn add_macro_pause_step(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let duration = gtk_spin_button_get_value_as_int(state.macro_pause_ms).max(0);
    append_macro_step(state.macro_sequence, &format!("pause:{duration}"));
}

unsafe extern "C" fn remove_macro_step_clicked(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let current =
        std::ffi::CStr::from_ptr(gtk_editable_get_text(state.macro_sequence)).to_string_lossy();
    let shortened = current.rsplit_once(',').map_or("", |(head, _)| head);
    gtk_editable_set_text(state.macro_sequence, c(shortened).as_ptr());
}

unsafe fn append_macro_step(entry: *mut GtkWidget, step: &str) {
    let current = std::ffi::CStr::from_ptr(gtk_editable_get_text(entry)).to_string_lossy();
    let value = if current.trim().is_empty() {
        step.to_string()
    } else {
        format!("{current},{step}")
    };
    gtk_editable_set_text(entry, c(&value).as_ptr());
}

unsafe extern "C" fn save_profile_button(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let path =
        std::ffi::CStr::from_ptr(gtk_editable_get_text(state.profile_path)).to_string_lossy();
    let macro_text =
        std::ffi::CStr::from_ptr(gtk_editable_get_text(state.macro_sequence)).to_string_lossy();
    let macro_steps = match super::parse_macro(&macro_text) {
        Ok(steps) => steps,
        Err(error) => {
            *state.message.lock().unwrap() = format!("Macro non valida: {error}");
            return;
        }
    };
    if path.trim().is_empty() {
        let err = crate::i18n::t("Inserisci il percorso di un file profilo.");
        *state.settings_error.lock().unwrap() = Some(err.clone());
        *state.message.lock().unwrap() = err;
        return;
    }
    let opts = Options {
        interval_ms: gtk_spin_button_get_value_as_int(state.interval).max(1) as u64,
        interval_max_ms: gtk_spin_button_get_value_as_int(state.interval_max).max(1) as u64,
        count: gtk_spin_button_get_value_as_int(state.count).max(0) as u64,
        button: gtk_drop_down_get_selected(state.button) + 1,
        backend: match gtk_drop_down_get_selected(state.backend) {
            1 => Backend::Wayland,
            2 => Backend::X11,
            _ => Backend::Auto,
        },
        mode: match gtk_drop_down_get_selected(state.mode) {
            1 => ClickMode::Double,
            2 => ClickMode::Hold,
            _ => ClickMode::Single,
        },
        timer_mode: if gtk_drop_down_get_selected(state.timer_mode) == 1 {
            TimerMode::Precision
        } else {
            TimerMode::Balanced
        },
        position: if gtk_drop_down_get_selected(state.position) == 1 {
            ClickPosition::Fixed
        } else {
            ClickPosition::Current
        },
        x: gtk_spin_button_get_value_as_int(state.x),
        y: gtk_spin_button_get_value_as_int(state.y),
        hold_ms: gtk_spin_button_get_value_as_int(state.hold).max(0) as u64,
        delay_ms: gtk_spin_button_get_value_as_int(state.delay).max(0) as u64,
        max_runtime_ms: gtk_spin_button_get_value_as_int(state.max_runtime).max(0) as u64,
        stop_on_input: gtk_check_button_get_active(state.stop_on_input) != 0,
        points: match super::parse_points(
            &std::ffi::CStr::from_ptr(gtk_editable_get_text(state.points)).to_string_lossy(),
        ) {
            Ok(points) => points,
            Err(error) => {
                *state.message.lock().unwrap() = format!("Punti non validi: {error}");
                return;
            }
        },
        macro_steps,
    };
    match super::save_profile(&opts, &path) {
        Ok(()) => {
            *state.settings_error.lock().unwrap() = None;
            *state.message.lock().unwrap() =
                crate::i18n::t("Profilo salvato: {path}").replace("{path}", &path);
        }
        Err(e) => {
            let err = crate::i18n::t("Errore profilo: {error}").replace("{error}", &e.to_string());
            *state.settings_error.lock().unwrap() = Some(err.clone());
            *state.message.lock().unwrap() = err;
        }
    }
}

unsafe extern "C" fn load_profile_button(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let path =
        std::ffi::CStr::from_ptr(gtk_editable_get_text(state.profile_path)).to_string_lossy();
    if path.trim().is_empty() {
        let err = crate::i18n::t("Inserisci il percorso di un file profilo.");
        *state.settings_error.lock().unwrap() = Some(err.clone());
        *state.message.lock().unwrap() = err;
        return;
    }
    let mut opts = Options {
        interval_ms: 10,
        interval_max_ms: 10,
        count: 0,
        button: 1,
        backend: Backend::Auto,
        mode: ClickMode::Single,
        timer_mode: TimerMode::Balanced,
        position: ClickPosition::Current,
        x: 0,
        y: 0,
        hold_ms: 500,
        delay_ms: 0,
        max_runtime_ms: 0,
        stop_on_input: false,
        points: Vec::new(),
        macro_steps: Vec::new(),
    };
    match super::load_profile(&mut opts, &path) {
        Ok(()) => {
            gtk_spin_button_set_value(state.interval, opts.interval_ms as f64);
            gtk_spin_button_set_value(state.interval_max, opts.interval_max_ms as f64);
            gtk_drop_down_set_selected(
                state.timer_mode,
                if matches!(opts.timer_mode, TimerMode::Precision) {
                    1
                } else {
                    0
                },
            );
            gtk_spin_button_set_value(state.count, opts.count as f64);
            gtk_drop_down_set_selected(state.button, opts.button.saturating_sub(1));
            gtk_drop_down_set_selected(
                state.backend,
                match opts.backend {
                    Backend::Wayland => 1,
                    Backend::X11 => 2,
                    _ => 0,
                },
            );
            gtk_drop_down_set_selected(
                state.mode,
                match opts.mode {
                    ClickMode::Single => 0,
                    ClickMode::Double => 1,
                    ClickMode::Hold => 2,
                },
            );
            gtk_drop_down_set_selected(
                state.position,
                if matches!(opts.position, ClickPosition::Fixed) {
                    1
                } else {
                    0
                },
            );
            gtk_spin_button_set_value(state.x, opts.x as f64);
            gtk_spin_button_set_value(state.y, opts.y as f64);
            gtk_editable_set_text(
                state.points,
                c(&super::format_points(&opts.points)).as_ptr(),
            );
            gtk_editable_set_text(
                state.macro_sequence,
                c(&super::format_macro(&opts.macro_steps)).as_ptr(),
            );
            gtk_spin_button_set_value(state.hold, opts.hold_ms as f64);
            gtk_spin_button_set_value(state.delay, opts.delay_ms as f64);
            gtk_spin_button_set_value(state.max_runtime, opts.max_runtime_ms as f64);
            gtk_check_button_set_active(state.stop_on_input, opts.stop_on_input as c_int);
            *state.settings_error.lock().unwrap() = None;
            *state.message.lock().unwrap() =
                crate::i18n::t("Profilo caricato: {path}").replace("{path}", &path);
        }
        Err(e) => {
            let err = crate::i18n::t("Errore profilo: {error}").replace("{error}", &e.to_string());
            *state.settings_error.lock().unwrap() = Some(err.clone());
            *state.message.lock().unwrap() = err;
        }
    }
}

unsafe extern "C" fn duplicate_profile_button(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let path = std::ffi::CStr::from_ptr(gtk_editable_get_text(state.profile_path))
        .to_string_lossy()
        .into_owned();
    if path.trim().is_empty() {
        let err = crate::i18n::t("Inserisci il percorso di un file profilo.");
        *state.settings_error.lock().unwrap() = Some(err.clone());
        *state.message.lock().unwrap() = err;
        return;
    }
    let target = if let Some((stem, ext)) = path.rsplit_once('.') {
        format!("{stem}-copia.{ext}")
    } else {
        format!("{path}-copia.json")
    };
    match std::fs::copy(&path, &target) {
        Ok(_) => {
            gtk_editable_set_text(state.profile_path, c(&target).as_ptr());
            *state.settings_error.lock().unwrap() = None;
            *state.message.lock().unwrap() =
                crate::i18n::t("Profilo duplicato: {path}").replace("{path}", &target);
        }
        Err(e) => {
            let err = crate::i18n::t("Errore profilo: {error}").replace("{error}", &e.to_string());
            *state.settings_error.lock().unwrap() = Some(err.clone());
            *state.message.lock().unwrap() = err;
        }
    }
}

unsafe extern "C" fn history_button(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let (content, is_error) = match super::read_history() {
        Ok(rows) if rows.is_empty() => ("Nessuna sessione registrata".into(), false),
        Ok(rows) => (rows.into_iter().rev().collect::<Vec<_>>().join("\n"), false),
        Err(e) => (
            crate::i18n::t("Errore nel leggere la cronologia: {error}")
                .replace("{error}", &e.to_string()),
            true,
        ),
    };
    let window = gtk_application_window_new(state.app);
    gtk_window_set_title(window, c("Cronologia sessioni").as_ptr());
    gtk_window_set_default_size(window, 520, 360);
    gtk_window_set_transient_for(window, state.window);
    let page = gtk_box_new(1, 14);
    gtk_widget_set_margin_top(page, 20);
    gtk_widget_set_margin_bottom(page, 20);
    gtk_widget_set_margin_start(page, 20);
    gtk_widget_set_margin_end(page, 20);
    let history = label(&content, if is_error { "error-banner" } else { "subtitle" });
    gtk_label_set_wrap(history, 1);
    gtk_widget_set_hexpand(history, 1);
    gtk_box_append(page, history);
    let close = gtk_button_new_with_label(c("Indietro").as_ptr());
    gtk_box_append(page, close);
    gtk_window_set_child(window, page);
    connect(close, "clicked", close_history, window.cast());
    gtk_window_present(window);
}

unsafe extern "C" fn pick_coordinates_button(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let mut deadline = state.pick_deadline.lock().unwrap();
    if deadline.is_some() {
        *deadline = None;
        *state.message.lock().unwrap() = "Rilevamento annullato".into();
        return;
    }
    *deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(3));
    *state.message.lock().unwrap() = "Sposta il cursore sul punto desiderato (3 s)…".into();
}

unsafe extern "C" fn preview_coordinates_button(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    let x = gtk_spin_button_get_value_as_int(state.x).max(0);
    let y = gtk_spin_button_get_value_as_int(state.y).max(0);
    let backend = match gtk_drop_down_get_selected(state.backend) {
        1 => Backend::Wayland,
        2 => Backend::X11,
        _ => Backend::Auto,
    };
    match crate::platform::move_cursor_preview(backend, x, y) {
        Ok(()) => {
            *state.message.lock().unwrap() = format!("Anteprima spostata su X={x}, Y={y}");
        }
        Err(err) => {
            *state.message.lock().unwrap() =
                crate::i18n::t("Errore: {error}").replace("{error}", &err);
        }
    }
}

unsafe extern "C" fn dismiss_main_error(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    *state.last_error.lock().unwrap() = None;
}

unsafe extern "C" fn dismiss_settings_error(_: *mut GtkWidget, data: *mut c_void) {
    let state = &*(data.cast::<AppState>());
    *state.settings_error.lock().unwrap() = None;
}

unsafe extern "C" fn close_history(_: *mut GtkWidget, data: *mut c_void) {
    gtk_window_destroy(data.cast());
}

unsafe extern "C" fn update_status(data: *mut c_void) -> c_int {
    let state = &*(data.cast::<AppState>());
    if state.hotkey_toggle.swap(false, Ordering::AcqRel) {
        toggle(state.start, data);
    }
    let hotkey_status = state.hotkey_status.lock().unwrap().clone();
    gtk_label_set_text(state.hotkey_label, c(&hotkey_status).as_ptr());
    let engine_state = state.running.state();
    let mut last_state = state.last_engine_state.lock().unwrap();
    if *last_state != Some(engine_state) {
        for class_name in [
            "state-idle",
            "state-starting",
            "state-running",
            "state-stopping",
            "state-error",
        ] {
            gtk_widget_remove_css_class(state.state_badge, c(class_name).as_ptr());
        }
        let (badge_key, badge_class) = match engine_state {
            EngineState::Idle => ("Inattivo", "state-idle"),
            EngineState::Starting => ("Avvio", "state-starting"),
            EngineState::Running => ("In esecuzione", "state-running"),
            EngineState::Stopping => ("Arresto", "state-stopping"),
            EngineState::Error => ("Errore", "state-error"),
        };
        gtk_widget_add_css_class(state.state_badge, c(badge_class).as_ptr());
        let badge_text = format!("● {}", crate::i18n::t(badge_key));
        gtk_label_set_text(
            state.state_badge,
            CString::new(badge_text).unwrap().as_ptr(),
        );
        *last_state = Some(engine_state);
    }
    let message = state.message.lock().unwrap().clone();
    gtk_label_set_text(state.status, c(&message).as_ptr());
    let mut deadline = state.pick_deadline.lock().unwrap();
    if let Some(end) = *deadline {
        let now = std::time::Instant::now();
        if now < end {
            let secs = end.saturating_duration_since(now).as_secs_f32();
            let preview_text = match crate::platform::current_cursor_position() {
                Ok((cx, cy)) => format!("Rilevamento… ({cx}, {cy}) · {secs:.1} s"),
                Err(err) => {
                    *deadline = None;
                    *state.message.lock().unwrap() =
                        crate::i18n::t("Errore: {error}").replace("{error}", &err);
                    format!("Errore: {err}")
                }
            };
            gtk_label_set_text(
                state.coord_preview,
                CString::new(preview_text).unwrap().as_ptr(),
            );
        } else {
            *deadline = None;
            match crate::platform::current_cursor_position() {
                Ok((cx, cy)) => {
                    gtk_spin_button_set_value(state.x, cx.max(0) as f64);
                    gtk_spin_button_set_value(state.y, cy.max(0) as f64);
                    gtk_drop_down_set_selected(state.position, 1);
                    let msg = format!("Coordinate catturate: X={}, Y={}", cx.max(0), cy.max(0));
                    *state.message.lock().unwrap() = msg.clone();
                    gtk_label_set_text(state.coord_preview, CString::new(msg).unwrap().as_ptr());
                }
                Err(err) => {
                    *state.message.lock().unwrap() =
                        crate::i18n::t("Errore: {error}").replace("{error}", &err);
                }
            }
        }
    } else {
        let preview_text = if gtk_drop_down_get_selected(state.position) == 1 {
            format!(
                "Anteprima coordinate: X={}, Y={}",
                gtk_spin_button_get_value_as_int(state.x),
                gtk_spin_button_get_value_as_int(state.y)
            )
        } else {
            "Coordinate: cursore attuale".to_string()
        };
        gtk_label_set_text(
            state.coord_preview,
            CString::new(preview_text).unwrap().as_ptr(),
        );
    }
    let main_err = state.last_error.lock().unwrap().clone();
    if let Some(err) = main_err {
        gtk_label_set_text(state.error_label, CString::new(err).unwrap().as_ptr());
        gtk_widget_set_visible(state.error_box, 1);
    } else {
        gtk_widget_set_visible(state.error_box, 0);
    }
    let settings_err = state.settings_error.lock().unwrap().clone();
    if let Some(err) = settings_err {
        gtk_label_set_text(
            state.settings_error_label,
            CString::new(err).unwrap().as_ptr(),
        );
        gtk_widget_set_visible(state.settings_error_box, 1);
    } else {
        gtk_widget_set_visible(state.settings_error_box, 0);
    }
    let running = state.running.is_running();
    let active = state.running.is_active();
    gtk_button_set_label(
        state.start,
        c(if running {
            "Ferma"
        } else if active {
            "Arresto…"
        } else {
            "Avvia autoclicker"
        })
        .as_ptr(),
    );
    gtk_widget_set_sensitive(state.start, if active && !running { 0 } else { 1 });
    let clicks = state.stats.clicks.load(Ordering::Relaxed);
    let elapsed_ms = state.stats.elapsed_ms.load(Ordering::Relaxed);
    let elapsed = elapsed_ms / 1000;
    let rate = if elapsed_ms == 0 {
        0.0
    } else {
        clicks as f64 * 1000.0 / elapsed_ms as f64
    };
    let backend = state.stats.backend.lock().unwrap().clone();
    let jitter_us = state.stats.average_jitter_us();
    let latency_us = state.stats.average_latency_us();
    let jitter_max_us = state.stats.jitter_max_ns.load(Ordering::Relaxed) as f64 / 1_000.0;
    let latency_max_us = state.stats.latency_max_ns.load(Ordering::Relaxed) as f64 / 1_000.0;
    let failures = state.stats.failure_percent();
    let stats = format!(
        "Click: {clicks} · {:02}:{:02} · {rate:.1}/s · J {jitter_us:.0}/{jitter_max_us:.0}µs · I/O {latency_us:.0}/{latency_max_us:.0}µs · Errori {failures:.1}% · {backend}",
        elapsed / 60,
        elapsed % 60
    );
    gtk_label_set_text(state.stats_label, c(&stats).as_ptr());
    1
}

pub fn launch() {
    unsafe {
        let app = gtk_application_new(c("it.autoclicker").as_ptr(), 0);
        let callback: Signal = Some(std::mem::transmute(activate as *const ()));
        g_signal_connect_data(
            app.cast(),
            c("activate").as_ptr(),
            callback,
            ptr::null_mut(),
            None,
            0,
        );
        g_application_run(app.cast(), 0, ptr::null_mut());
        g_object_unref(app.cast());
    }
}
