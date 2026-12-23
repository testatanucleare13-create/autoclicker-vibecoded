#![cfg_attr(
    not(any(
        target_os = "linux",
        target_os = "windows",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "macos"
    )),
    allow(dead_code)
)]

#[cfg(not(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "macos"
)))]
compile_error!("Sono supportati Linux, Windows, macOS, FreeBSD, OpenBSD e NetBSD.");

mod engine;
#[cfg(target_os = "linux")]
#[path = "gui/linux.rs"]
mod gui;
mod i18n;
mod platform;
#[cfg(target_os = "windows")]
#[path = "gui/windows.rs"]
mod win_gui;
use engine::{EngineState, RunControl, RuntimeStats, TimerBenchmark, TimerMode};

#[derive(Clone)]
struct Options {
    interval_ms: u64,
    interval_max_ms: u64,
    count: u64,
    button: u32,
    backend: Backend,
    mode: ClickMode,
    timer_mode: TimerMode,
    position: ClickPosition,
    x: i32,
    y: i32,
    hold_ms: u64,
    delay_ms: u64,
    max_runtime_ms: u64,
    stop_on_input: bool,
    points: Vec<ClickPoint>,
    macro_steps: Vec<MacroStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ClickPoint {
    x: i32,
    y: i32,
}

fn parse_points(value: &str) -> Result<Vec<ClickPoint>, String> {
    if value.trim().is_empty() {
        return Ok(Vec::new());
    }
    value
        .split(';')
        .map(|pair| {
            let (x, y) = pair
                .trim()
                .split_once(',')
                .ok_or_else(|| "punto non valido: usa X,Y;X,Y".to_string())?;
            let point = ClickPoint {
                x: x.trim()
                    .parse()
                    .map_err(|_| "coordinata X non valida".to_string())?,
                y: y.trim()
                    .parse()
                    .map_err(|_| "coordinata Y non valida".to_string())?,
            };
            if point.x < 0 || point.y < 0 {
                return Err("le coordinate dei punti devono essere >= 0".into());
            }
            Ok(point)
        })
        .collect()
}

fn format_points(points: &[ClickPoint]) -> String {
    points
        .iter()
        .map(|point| format!("{},{}", point.x, point.y))
        .collect::<Vec<_>>()
        .join(";")
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MacroStep {
    Click {
        count: u64,
        interval_min_ms: u64,
        interval_max_ms: u64,
    },
    Pause {
        duration_ms: u64,
    },
}

fn parse_macro(value: &str) -> Result<Vec<MacroStep>, String> {
    let mut steps = Vec::new();
    if value.trim().is_empty() {
        return Ok(steps);
    }
    for token in value.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(duration) = token.strip_prefix("pause:") {
            let duration_ms = duration
                .parse()
                .map_err(|_| "durata pause macro non valida".to_string())?;
            steps.push(MacroStep::Pause { duration_ms });
        } else if let Some(click) = token.strip_prefix("click:") {
            let (count, interval) = click.split_once('@').ok_or_else(|| {
                "passo click non valido: usa click:NUMERO@INTERVALLO[-MASSIMO]".to_string()
            })?;
            let count = count
                .parse()
                .map_err(|_| "numero click macro non valido".to_string())?;
            if count == 0 {
                return Err(
                    "il numero di click di un passo macro deve essere maggiore di zero".into(),
                );
            }
            let (min, max) = interval
                .split_once('-')
                .map_or((interval, interval), |(min, max)| (min, max));
            let interval_min_ms = min
                .parse()
                .map_err(|_| "intervallo macro non valido".to_string())?;
            let interval_max_ms = max
                .parse()
                .map_err(|_| "intervallo macro non valido".to_string())?;
            if interval_min_ms == 0 || interval_max_ms < interval_min_ms {
                return Err(
                    "intervallo macro non valido: usa valori positivi e massimo >= minimo".into(),
                );
            }
            steps.push(MacroStep::Click {
                count,
                interval_min_ms,
                interval_max_ms,
            });
        } else {
            return Err(format!("passo macro non valido: {token}"));
        }
    }
    if steps.is_empty() {
        return Err("la macro deve contenere almeno un passo".into());
    }
    Ok(steps)
}

fn format_macro(steps: &[MacroStep]) -> String {
    steps
        .iter()
        .map(|step| match step {
            MacroStep::Click {
                count,
                interval_min_ms,
                interval_max_ms,
            } if interval_min_ms == interval_max_ms => format!("click:{count}@{interval_min_ms}"),
            MacroStep::Click {
                count,
                interval_min_ms,
                interval_max_ms,
            } => format!("click:{count}@{interval_min_ms}-{interval_max_ms}"),
            MacroStep::Pause { duration_ms } => format!("pause:{duration_ms}"),
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[derive(Clone, Copy)]
enum ClickMode {
    Single,
    Double,
    Hold,
}
#[derive(Clone, Copy)]
enum ClickPosition {
    Current,
    Fixed,
}

#[derive(Clone, Copy)]
enum Backend {
    Auto,
    X11,
    Wayland,
    Windows,
    MacOS,
}

enum BenchmarkMode {
    Timer(usize),
    Clicks(u64),
}

fn usage() {
    println!(
        "Autoclicker per Linux (X11/Wayland) e Windows\n\nUso: autoclicker [opzioni]\n\n\
         --interval-ms N  intervallo tra i click in millisecondi (default: 10)\n\
         --count N        numero di operazioni; 0 senza limite (default: 0). In modalità double ogni operazione invia 2 click.\n\
         --macro SEQUENZA macro: click:NUMERO@INTERVALLO[-MAX],pause:MS (count ripete la sequenza)\n\
         --button B       left, middle o right (default: left)\n\
         --backend B      auto, x11, wayland o windows (default: auto)\n\
         --mode M         single, double o hold (default: single)\n\
         --timer M        balanced o precision (default: balanced)\n\
         --benchmark-timer N campioni timer senza inviare click (N > 0)\n\
         --benchmark-clicks N invia N click reali il più rapidamente possibile\n\
         --position P     current o fixed (default: current)\n\
         --points LIST    coordinate successive X,Y;X,Y (attiva posizione fissa)\n\
         --x N --y N      coordinate assolute per position=fixed\n\
         --hold-ms N      durata della pressione (default: 500)\n\
         --interval-max-ms N intervallo casuale massimo (default: uguale al minimo)\n\
         --delay-ms N     attesa prima del primo click\n\
         --max-runtime-ms N arresto dopo la durata indicata\n\
         --stop-on-input  arresta al primo input fisico (X11/Windows)\n\
         --load-profile F importa configurazione JSON/TOML\n\
         --save-profile F esporta la configurazione JSON/TOML\n\
         -h, --help       mostra questo aiuto\n\n\
         Interrompi con Ctrl+C."
    );
}

fn load_profile(opts: &mut Options, path: &str) -> Result<(), String> {
    let content =
        std::fs::read_to_string(path).map_err(|e| format!("lettura profilo fallita: {e}"))?;
    for line in content.lines() {
        let line = line
            .trim()
            .trim_start_matches('{')
            .trim_end_matches(',')
            .trim_end_matches('}');
        let Some((key, value)) = line.split_once(if line.contains('=') { '=' } else { ':' }) else {
            continue;
        };
        let key = key.trim().trim_matches('"');
        let value = value.trim().trim_matches(',').trim().trim_matches('"');
        match key {
            "interval_ms" => {
                opts.interval_ms = value
                    .parse()
                    .map_err(|_| "interval_ms profilo non valido".to_string())?
            }
            "count" => {
                opts.count = value
                    .parse()
                    .map_err(|_| "count profilo non valido".to_string())?
            }
            "button" => {
                opts.button = match value {
                    "left" => 1,
                    "middle" => 2,
                    "right" => 3,
                    _ => return Err("button profilo non valido".into()),
                }
            }
            "backend" => {
                opts.backend = match value {
                    "auto" => Backend::Auto,
                    "x11" => Backend::X11,
                    "wayland" => Backend::Wayland,
                    "windows" => Backend::Windows,
                    "macos" => Backend::MacOS,
                    _ => return Err("backend profilo non valido".into()),
                }
            }
            "mode" => {
                opts.mode = match value {
                    "single" => ClickMode::Single,
                    "double" => ClickMode::Double,
                    "hold" => ClickMode::Hold,
                    _ => return Err("mode profilo non valido".into()),
                }
            }
            "timer_mode" => {
                opts.timer_mode = match value {
                    "balanced" => TimerMode::Balanced,
                    "precision" => TimerMode::Precision,
                    _ => return Err("timer_mode profilo non valido".into()),
                }
            }
            "position" => {
                opts.position = match value {
                    "current" => ClickPosition::Current,
                    "fixed" => ClickPosition::Fixed,
                    _ => return Err("position profilo non valida".into()),
                }
            }
            "x" => {
                opts.x = value
                    .parse()
                    .map_err(|_| "x profilo non valida".to_string())?
            }
            "y" => {
                opts.y = value
                    .parse()
                    .map_err(|_| "y profilo non valida".to_string())?
            }
            "hold_ms" => {
                opts.hold_ms = value
                    .parse()
                    .map_err(|_| "hold_ms profilo non valido".to_string())?
            }
            "interval_max_ms" => {
                opts.interval_max_ms = value
                    .parse()
                    .map_err(|_| "interval_max_ms profilo non valido".to_string())?
            }
            "delay_ms" => {
                opts.delay_ms = value
                    .parse()
                    .map_err(|_| "delay_ms profilo non valido".to_string())?
            }
            "max_runtime_ms" => {
                opts.max_runtime_ms = value
                    .parse()
                    .map_err(|_| "max_runtime_ms profilo non valido".to_string())?
            }
            "stop_on_input" => {
                opts.stop_on_input = value
                    .parse::<bool>()
                    .map_err(|_| "stop_on_input profilo non valido".to_string())?
            }
            "macro" => opts.macro_steps = parse_macro(value)?,
            "points" => {
                opts.points = parse_points(value)?;
                if !opts.points.is_empty() {
                    opts.position = ClickPosition::Fixed;
                }
            }
            _ => {}
        }
    }
    if !opts.points.is_empty() {
        opts.position = ClickPosition::Fixed;
    }
    validate_options(opts)
}

const MAX_INTERVAL_MS: u64 = 86_400_000;
const MAX_HOLD_MS: u64 = 3_600_000;
const MAX_DELAY_MS: u64 = 3_600_000;
const MAX_RUNTIME_MS: u64 = 86_400_000;

pub(crate) fn validate_options(opts: &Options) -> Result<(), String> {
    if opts.interval_ms == 0 {
        return Err("l'intervallo minimo deve essere almeno 1 ms".into());
    }
    if opts.interval_ms > MAX_INTERVAL_MS || opts.interval_max_ms > MAX_INTERVAL_MS {
        return Err("l'intervallo non può superare 86400000 ms (24 ore)".into());
    }
    if opts.interval_max_ms < opts.interval_ms {
        return Err("l'intervallo massimo non può essere inferiore al minimo".into());
    }
    if !matches!(opts.button, 1..=3) {
        return Err("pulsante non valido".into());
    }
    if matches!(opts.position, ClickPosition::Fixed) && (opts.x < 0 || opts.y < 0) {
        return Err("le coordinate fisse devono essere >= 0".into());
    }
    if opts.points.iter().any(|point| point.x < 0 || point.y < 0) {
        return Err("le coordinate dei punti devono essere >= 0".into());
    }
    if matches!(opts.mode, ClickMode::Hold) && opts.hold_ms == 0 {
        return Err("la durata HOLD deve essere almeno 1 ms".into());
    }
    if opts.hold_ms > MAX_HOLD_MS {
        return Err("la durata HOLD non può superare 3600000 ms (1 ora)".into());
    }
    if opts.delay_ms > MAX_DELAY_MS {
        return Err("il ritardo di avvio non può superare 3600000 ms (1 ora)".into());
    }
    if opts.max_runtime_ms > MAX_RUNTIME_MS {
        return Err("la durata massima non può superare 86400000 ms (24 ore)".into());
    }
    for step in &opts.macro_steps {
        match *step {
            MacroStep::Click {
                count,
                interval_min_ms,
                interval_max_ms,
            } => {
                if count == 0 {
                    return Err(
                        "il numero di click di un passo macro deve essere maggiore di zero".into(),
                    );
                }
                if interval_min_ms == 0 || interval_max_ms < interval_min_ms {
                    return Err(
                        "intervallo macro non valido: usa valori positivi e massimo >= minimo"
                            .into(),
                    );
                }
                if interval_max_ms > MAX_INTERVAL_MS {
                    return Err("l'intervallo macro non può superare 86400000 ms (24 ore)".into());
                }
            }
            MacroStep::Pause { duration_ms } => {
                if duration_ms > MAX_DELAY_MS {
                    return Err("la pausa macro non può superare 3600000 ms (1 ora)".into());
                }
            }
        }
    }
    Ok(())
}

fn save_profile(opts: &Options, path: &str) -> Result<(), String> {
    validate_options(opts)?;
    let button = match opts.button {
        2 => "middle",
        3 => "right",
        _ => "left",
    };
    let backend = match opts.backend {
        Backend::Auto => "auto",
        Backend::X11 => "x11",
        Backend::Wayland => "wayland",
        Backend::Windows => "windows",
        Backend::MacOS => "macos",
    };
    let mode = match opts.mode {
        ClickMode::Single => "single",
        ClickMode::Double => "double",
        ClickMode::Hold => "hold",
    };
    let position = match opts.position {
        ClickPosition::Current => "current",
        ClickPosition::Fixed => "fixed",
    };
    let data = if path.to_ascii_lowercase().ends_with(".toml") {
        format!(
            "interval_ms = {}\ninterval_max_ms = {}\ncount = {}\nbutton = \"{button}\"\nbackend = \"{backend}\"\nmode = \"{mode}\"\ntimer_mode = \"{}\"\nposition = \"{position}\"\nx = {}\ny = {}\nhold_ms = {}\ndelay_ms = {}\nmax_runtime_ms = {}\nstop_on_input = {}\nmacro = \"{}\"\npoints = \"{}\"\n",
            opts.interval_ms,
            opts.interval_max_ms,
            opts.count,
            if matches!(opts.timer_mode, TimerMode::Precision) {
                "precision"
            } else {
                "balanced"
            },
            opts.x,
            opts.y,
            opts.hold_ms,
            opts.delay_ms,
            opts.max_runtime_ms,
            opts.stop_on_input,
            format_macro(&opts.macro_steps),
            format_points(&opts.points)
        )
    } else {
        format!(
            "{{\n  \"interval_ms\": {},\n  \"interval_max_ms\": {},\n  \"count\": {},\n  \"button\": \"{button}\",\n  \"backend\": \"{backend}\",\n  \"mode\": \"{mode}\",\n  \"timer_mode\": \"{}\",\n  \"position\": \"{position}\",\n  \"x\": {},\n  \"y\": {},\n  \"hold_ms\": {},\n  \"delay_ms\": {},\n  \"max_runtime_ms\": {},\n  \"stop_on_input\": {},\n  \"macro\": \"{}\",\n  \"points\": \"{}\"\n}}\n",
            opts.interval_ms,
            opts.interval_max_ms,
            opts.count,
            if matches!(opts.timer_mode, TimerMode::Precision) {
                "precision"
            } else {
                "balanced"
            },
            opts.x,
            opts.y,
            opts.hold_ms,
            opts.delay_ms,
            opts.max_runtime_ms,
            opts.stop_on_input,
            format_macro(&opts.macro_steps),
            format_points(&opts.points)
        )
    };
    let destination = std::path::Path::new(path);
    let temp_path = destination.with_extension(format!(
        "{}.tmp-{}",
        destination
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("profile"),
        std::process::id()
    ));
    std::fs::write(&temp_path, data)
        .map_err(|e| format!("scrittura temporanea del profilo fallita: {e}"))?;
    if cfg!(windows) && destination.exists() {
        std::fs::remove_file(destination)
            .map_err(|e| format!("sostituzione profilo fallita: {e}"))?;
    }
    std::fs::rename(&temp_path, destination).map_err(|e| {
        let _ = std::fs::remove_file(&temp_path);
        format!("salvataggio profilo fallito: {e}")
    })
}

fn parse_options() -> Result<Option<(Options, bool, Option<BenchmarkMode>)>, String> {
    parse_options_from(std::env::args().skip(1))
}

fn parse_options_from(
    mut args: impl Iterator<Item = String>,
) -> Result<Option<(Options, bool, Option<BenchmarkMode>)>, String> {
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
    let mut export_path = None;
    let mut benchmark = None;
    let mut interval_max_explicit = false;
    while let Some(arg) = args.next() {
        let value = |name: &str, args: &mut dyn Iterator<Item = String>| {
            args.next()
                .ok_or_else(|| format!("manca il valore per {name}"))
        };
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--interval-ms" => {
                let v = value("--interval-ms", &mut args)?;
                opts.interval_ms = v.parse().map_err(|_| "intervallo non valido".to_string())?;
                if opts.interval_ms == 0 {
                    return Err("l'intervallo minimo è 1 ms".into());
                }
                if !interval_max_explicit {
                    opts.interval_max_ms = opts.interval_ms;
                }
            }
            "--interval-max-ms" => {
                opts.interval_max_ms = value("--interval-max-ms", &mut args)?
                    .parse()
                    .map_err(|_| "intervallo massimo non valido".to_string())?;
                interval_max_explicit = true;
            }
            "--delay-ms" => {
                opts.delay_ms = value("--delay-ms", &mut args)?
                    .parse()
                    .map_err(|_| "ritardo non valido".to_string())?
            }
            "--max-runtime-ms" => {
                opts.max_runtime_ms = value("--max-runtime-ms", &mut args)?
                    .parse()
                    .map_err(|_| "durata massima non valida".to_string())?
            }
            "--stop-on-input" => opts.stop_on_input = true,
            "--count" => {
                opts.count = value("--count", &mut args)?
                    .parse()
                    .map_err(|_| "conteggio non valido".to_string())?;
            }
            "--macro" => opts.macro_steps = parse_macro(&value("--macro", &mut args)?)?,
            "--button" => {
                opts.button = match value("--button", &mut args)?.as_str() {
                    "left" => 1,
                    "middle" => 2,
                    "right" => 3,
                    _ => return Err("pulsante non valido: usa left, middle o right".into()),
                };
            }
            "--backend" => {
                opts.backend = match value("--backend", &mut args)?.as_str() {
                    "auto" => Backend::Auto,
                    "x11" => Backend::X11,
                    "wayland" => Backend::Wayland,
                    "windows" => Backend::Windows,
                    "macos" => Backend::MacOS,
                    _ => return Err("backend non valido: usa auto, x11, wayland o windows".into()),
                };
            }
            "--mode" => {
                opts.mode = match value("--mode", &mut args)?.as_str() {
                    "single" => ClickMode::Single,
                    "double" => ClickMode::Double,
                    "hold" => ClickMode::Hold,
                    _ => return Err("modalità non valida: usa single, double o hold".into()),
                };
            }
            "--timer" => {
                opts.timer_mode = match value("--timer", &mut args)?.as_str() {
                    "balanced" => TimerMode::Balanced,
                    "precision" => TimerMode::Precision,
                    _ => return Err("timer non valido: usa balanced o precision".into()),
                };
            }
            "--benchmark-timer" => {
                let samples = value("--benchmark-timer", &mut args)?
                    .parse::<usize>()
                    .map_err(|_| "numero di campioni benchmark non valido".to_string())?;
                if samples == 0 {
                    return Err("il benchmark deve avere almeno un campione".into());
                }
                if benchmark.is_some() {
                    return Err("usa un solo tipo di benchmark per volta".into());
                }
                benchmark = Some(BenchmarkMode::Timer(samples));
            }
            "--benchmark-clicks" => {
                let count = value("--benchmark-clicks", &mut args)?
                    .parse::<u64>()
                    .map_err(|_| "numero di click benchmark non valido".to_string())?;
                if count == 0 {
                    return Err("il benchmark click deve inviare almeno un click".into());
                }
                if benchmark.is_some() {
                    return Err("usa un solo tipo di benchmark per volta".into());
                }
                benchmark = Some(BenchmarkMode::Clicks(count));
            }
            "--position" => {
                opts.position = match value("--position", &mut args)?.as_str() {
                    "current" => ClickPosition::Current,
                    "fixed" => ClickPosition::Fixed,
                    _ => return Err("posizione non valida: usa current o fixed".into()),
                };
            }
            "--points" => {
                opts.points = parse_points(&value("--points", &mut args)?)?;
                if !opts.points.is_empty() {
                    opts.position = ClickPosition::Fixed;
                }
            }
            "--x" => {
                opts.x = value("--x", &mut args)?
                    .parse()
                    .map_err(|_| "coordinata X non valida".to_string())?
            }
            "--y" => {
                opts.y = value("--y", &mut args)?
                    .parse()
                    .map_err(|_| "coordinata Y non valida".to_string())?
            }
            "--hold-ms" => {
                opts.hold_ms = value("--hold-ms", &mut args)?
                    .parse()
                    .map_err(|_| "durata non valida".to_string())?
            }
            "--load-profile" => load_profile(&mut opts, &value("--load-profile", &mut args)?)?,
            "--save-profile" => export_path = Some(value("--save-profile", &mut args)?),
            _ => return Err(format!("opzione sconosciuta: {arg}")),
        }
    }
    if opts.interval_max_ms < opts.interval_ms {
        opts.interval_max_ms = opts.interval_ms;
    }
    if !opts.points.is_empty() {
        opts.position = ClickPosition::Fixed;
    }
    if opts.position as u8 == ClickPosition::Fixed as u8 && (opts.x < 0 || opts.y < 0) {
        return Err("le coordinate fisse devono essere >= 0".into());
    }
    validate_options(&opts)?;
    let export_only = export_path.is_some();
    if let Some(path) = export_path {
        save_profile(&opts, &path)?;
    }
    Ok(Some((opts, export_only, benchmark)))
}

fn history_file() -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(target_os = "linux")]
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/state"))
        })
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| std::path::PathBuf::from(home).join("Library/Application Support"))
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".local/state"))
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join("autoclicker").join("sessions.csv")
}

fn read_history() -> Result<Vec<String>, String> {
    let file = history_file();
    match std::fs::read_to_string(file) {
        Ok(data) => Ok(data.lines().map(str::to_owned).collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e.to_string()),
    }
}

fn record_session(stats: &RuntimeStats) {
    let file = history_file();
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let clicks = stats.clicks.load(std::sync::atomic::Ordering::Relaxed);
    if clicks == 0 {
        return;
    }
    let elapsed = stats.elapsed_ms.load(std::sync::atomic::Ordering::Relaxed);
    let rate = if elapsed == 0 {
        0.0
    } else {
        clicks as f64 * 1000.0 / elapsed as f64
    };
    let backend = stats.backend.lock().unwrap().clone();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
    {
        let _ = writeln!(
            f,
            "{timestamp},{clicks},{elapsed},{rate:.3},{}",
            backend.replace(',', " ")
        );
    }
}

#[cfg(target_os = "linux")]
fn linux_backend_status() -> String {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let x11 = std::env::var_os("DISPLAY").is_some();
    let portal = if wayland {
        std::process::Command::new("gdbus")
            .args([
                "introspect",
                "--session",
                "--dest",
                "org.freedesktop.portal.Desktop",
                "--object-path",
                "/org/freedesktop/portal/desktop",
            ])
            .output()
            .ok()
            .is_some_and(|o| {
                String::from_utf8_lossy(&o.stdout).contains("org.freedesktop.portal.RemoteDesktop")
            })
    } else {
        false
    };
    format!(
        "Backend rilevati: Wayland {} · X11 {}",
        if !wayland {
            "(sessione assente)"
        } else if portal {
            "(RemoteDesktop disponibile)"
        } else {
            "(RemoteDesktop assente)"
        },
        if x11 { "disponibile" } else { "assente" }
    )
}

fn run(opts: Options) -> Result<(), String> {
    let stats = RuntimeStats::default();
    let running = RunControl::new();
    if !running.start() {
        return Err("impossibile avviare il motore dei click".into());
    }
    let result = run_worker_with_stats(opts, &running, &stats);
    running.finish();
    result?;
    record_session(&stats);
    let clicks = stats.clicks.load(std::sync::atomic::Ordering::Relaxed);
    let elapsed = stats.elapsed_ms.load(std::sync::atomic::Ordering::Relaxed);
    let avg = if elapsed == 0 {
        0.0
    } else {
        clicks as f64 * 1000.0 / elapsed as f64
    };
    println!(
        "Click: {clicks} | Tempo: {:.1}s | Media reale: {avg:.2}/s | Jitter media/p95/p99/max: {:.0}/{:.0}/{:.0}/{:.0} µs | Latenza media/p95/p99/max: {:.0}/{:.0}/{:.0}/{:.0} µs | Errori: {:.2}% | Backend: {}",
        elapsed as f64 / 1000.0,
        stats.average_jitter_us(),
        stats.jitter_percentile_us(95),
        stats.jitter_percentile_us(99),
        stats
            .jitter_max_ns
            .load(std::sync::atomic::Ordering::Relaxed) as f64
            / 1_000.0,
        stats.average_latency_us(),
        stats.latency_percentile_us(95),
        stats.latency_percentile_us(99),
        stats
            .latency_max_ns
            .load(std::sync::atomic::Ordering::Relaxed) as f64
            / 1_000.0,
        stats.failure_percent(),
        stats.backend.lock().unwrap()
    );
    Ok(())
}

fn run_timer_benchmark(opts: Options, samples: usize) -> Result<(), String> {
    let result = engine::benchmark_timer(opts.interval_ms, samples, opts.timer_mode)?;
    print_timer_benchmark(opts.interval_ms, samples, opts.timer_mode, &result);
    Ok(())
}

fn run_click_benchmark(opts: Options, count: u64) -> Result<(), String> {
    let mut clicker = platform::Clicker::open(opts.backend)?;
    let stats = RuntimeStats::default();
    *stats.backend.lock().unwrap() = clicker.backend_name().to_owned();
    let elapsed = engine::benchmark_clicks(opts.button, count, &stats, &mut clicker)?;
    let rate = if elapsed.is_zero() {
        0.0
    } else {
        count as f64 / elapsed.as_secs_f64()
    };
    println!(
        "Benchmark backend | Click: {count} | Durata: {:.3}s | Throughput: {rate:.1} click/s | Latenza media/p95/p99/max: {:.1}/{:.1}/{:.1}/{:.1} µs | Errori: {:.2}% | Backend: {}",
        elapsed.as_secs_f64(),
        stats.average_latency_us(),
        stats.latency_percentile_us(95),
        stats.latency_percentile_us(99),
        stats
            .latency_max_ns
            .load(std::sync::atomic::Ordering::Relaxed) as f64
            / 1_000.0,
        stats.failure_percent(),
        stats.backend.lock().unwrap()
    );
    Ok(())
}

fn print_timer_benchmark(
    interval_ms: u64,
    samples: usize,
    mode: TimerMode,
    result: &TimerBenchmark,
) {
    let mode = if matches!(mode, TimerMode::Precision) {
        "precision"
    } else {
        "balanced"
    };
    println!(
        "Benchmark timer ({mode}) | Intervallo richiesto: {interval_ms} ms | Campioni: {samples} | Durata: {:.3}s | Jitter/ritardo medio: {:.1} µs | p95/p99/max: {:.1}/{:.1}/{:.1} µs | Backend click: non utilizzato",
        result.elapsed.as_secs_f64(),
        result.mean_lateness_ns as f64 / 1_000.0,
        result.p95_lateness_ns as f64 / 1_000.0,
        result.p99_lateness_ns as f64 / 1_000.0,
        result.max_lateness_ns as f64 / 1_000.0,
    );
}

fn run_worker_with_stats(
    opts: Options,
    running: &RunControl,
    stats: &RuntimeStats,
) -> Result<(), String> {
    let mut clicker = platform::Clicker::open(opts.backend)?;
    *stats.backend.lock().unwrap() = clicker.backend_name().to_owned();
    let started = std::time::Instant::now();
    if opts.stop_on_input && clicker.is_wayland() {
        return Err(
            "lo stop su input fisico non è supportato via portale Wayland su questo compositor"
                .into(),
        );
    }
    if matches!(opts.position, ClickPosition::Fixed) && clicker.is_wayland() {
        return Err("coordinate fisse non supportate dal backend Wayland; scegli X11/XWayland o il cursore attuale".into());
    }
    engine::run(opts, running, stats, &mut clicker, started)
}

fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--history")
    {
        match read_history() {
            Ok(rows) => {
                for row in rows {
                    println!("{row}");
                }
            }
            Err(error) => {
                eprintln!("cronologia: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if std::env::args_os().len() == 1 {
        #[cfg(target_os = "linux")]
        gui::launch();
        #[cfg(target_os = "windows")]
        win_gui::launch();
        return;
    }
    if std::env::args_os().nth(1).is_some_and(|arg| arg == "--gui") {
        #[cfg(target_os = "linux")]
        gui::launch();
        #[cfg(target_os = "windows")]
        win_gui::launch();
        return;
    }
    match parse_options() {
        Ok(None) => usage(),
        Ok(Some((opts, export_only, benchmark))) => {
            let result = match benchmark {
                Some(BenchmarkMode::Timer(samples)) => run_timer_benchmark(opts, samples),
                Some(BenchmarkMode::Clicks(count)) => run_click_benchmark(opts, count),
                None if !export_only => run(opts),
                None => Ok(()),
            };
            if let Err(err) = result {
                eprintln!("errore: {err}");
                std::process::exit(1);
            }
        }
        Err(err) => {
            eprintln!("errore: {err}\nUsa --help per le opzioni.");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod profile_tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Option<(Options, bool, Option<BenchmarkMode>)>, String> {
        parse_options_from(args.iter().map(|arg| (*arg).to_string()))
    }

    #[test]
    fn interval_cli_defaults_maximum_to_minimum() {
        let (options, _, _) = parse(&["--interval-ms", "3"]).unwrap().unwrap();
        assert_eq!((options.interval_ms, options.interval_max_ms), (3, 3));
    }

    #[test]
    fn interval_cli_preserves_explicit_random_bounds_in_either_order() {
        for args in [
            &["--interval-ms", "2", "--interval-max-ms", "9"][..],
            &["--interval-max-ms", "9", "--interval-ms", "2"][..],
        ] {
            let (options, _, _) = parse(args).unwrap().unwrap();
            assert_eq!((options.interval_ms, options.interval_max_ms), (2, 9));
        }
    }

    #[test]
    fn interval_cli_clamps_maximum_below_minimum() {
        let (options, _, _) = parse(&["--interval-ms", "8", "--interval-max-ms", "3"])
            .unwrap()
            .unwrap();
        assert_eq!((options.interval_ms, options.interval_max_ms), (8, 8));
    }

    #[test]
    fn cli_rejects_zero_interval_and_missing_values() {
        assert!(parse(&["--interval-ms", "0"]).is_err());
        assert!(parse(&["--interval-ms"]).is_err());
    }

    #[test]
    fn cli_rejects_multiple_benchmarks() {
        assert!(parse(&["--benchmark-timer", "2", "--benchmark-clicks", "3"]).is_err());
    }

    #[test]
    fn points_cli_parses_order_and_activates_fixed_position() {
        let (options, _, _) = parse(&["--points", "10,20;30,40"]).unwrap().unwrap();
        assert!(matches!(options.position, ClickPosition::Fixed));
        assert_eq!(
            options.points,
            vec![ClickPoint { x: 10, y: 20 }, ClickPoint { x: 30, y: 40 }]
        );
        assert!(parse(&["--points", "10,20;bad"]).is_err());
        assert!(parse(&["--points", "-1,20"]).is_err());
    }

    #[test]
    fn macro_cli_parses_click_intervals_and_pauses() {
        let (options, _, _) = parse(&["--macro", "click:3@20-40,pause:500,click:2@10"])
            .unwrap()
            .unwrap();
        assert_eq!(
            options.macro_steps,
            vec![
                MacroStep::Click {
                    count: 3,
                    interval_min_ms: 20,
                    interval_max_ms: 40
                },
                MacroStep::Pause { duration_ms: 500 },
                MacroStep::Click {
                    count: 2,
                    interval_min_ms: 10,
                    interval_max_ms: 10
                },
            ]
        );
    }

    #[test]
    fn macro_cli_rejects_invalid_steps() {
        assert!(parse(&["--macro", "click:0@10"]).is_err());
        assert!(parse(&["--macro", "click:2@20-10"]).is_err());
        assert!(parse(&["--macro", "wait:100"]).is_err());
    }

    fn profile_path(extension: &str) -> std::path::PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "autoclicker-profile-{}-{nonce}.{extension}",
            std::process::id()
        ))
    }

    fn sample_options() -> Options {
        Options {
            interval_ms: 17,
            interval_max_ms: 29,
            count: 83,
            button: 3,
            backend: Backend::X11,
            mode: ClickMode::Double,
            timer_mode: TimerMode::Precision,
            position: ClickPosition::Fixed,
            x: 410,
            y: 205,
            hold_ms: 640,
            delay_ms: 1_200,
            max_runtime_ms: 9_000,
            stop_on_input: true,
            points: vec![ClickPoint { x: 10, y: 20 }, ClickPoint { x: 30, y: 40 }],
            macro_steps: vec![
                MacroStep::Click {
                    count: 3,
                    interval_min_ms: 25,
                    interval_max_ms: 40,
                },
                MacroStep::Pause { duration_ms: 750 },
            ],
        }
    }

    fn assert_profile_matches(actual: &Options) {
        assert_eq!(actual.interval_ms, 17);
        assert_eq!(actual.interval_max_ms, 29);
        assert_eq!(actual.count, 83);
        assert_eq!(actual.button, 3);
        assert!(matches!(actual.backend, Backend::X11));
        assert!(matches!(actual.mode, ClickMode::Double));
        assert!(matches!(actual.timer_mode, TimerMode::Precision));
        assert!(matches!(actual.position, ClickPosition::Fixed));
        assert_eq!((actual.x, actual.y), (410, 205));
        assert_eq!(actual.hold_ms, 640);
        assert_eq!(actual.delay_ms, 1_200);
        assert_eq!(actual.max_runtime_ms, 9_000);
        assert!(actual.stop_on_input);
        assert_eq!(
            actual.points,
            [ClickPoint { x: 10, y: 20 }, ClickPoint { x: 30, y: 40 }]
        );
        assert_eq!(
            actual.macro_steps,
            [
                MacroStep::Click {
                    count: 3,
                    interval_min_ms: 25,
                    interval_max_ms: 40
                },
                MacroStep::Pause { duration_ms: 750 },
            ]
        );
    }

    #[test]
    fn json_and_toml_profiles_round_trip() {
        for extension in ["json", "toml"] {
            let path = profile_path(extension);
            save_profile(&sample_options(), path.to_str().unwrap()).unwrap();
            let mut loaded = Options {
                interval_ms: 1,
                interval_max_ms: 1,
                count: 0,
                button: 1,
                backend: Backend::Auto,
                mode: ClickMode::Single,
                timer_mode: TimerMode::Balanced,
                position: ClickPosition::Current,
                x: 0,
                y: 0,
                hold_ms: 1,
                delay_ms: 0,
                max_runtime_ms: 0,
                stop_on_input: false,
                points: Vec::new(),
                macro_steps: Vec::new(),
            };
            load_profile(&mut loaded, path.to_str().unwrap()).unwrap();
            assert_profile_matches(&loaded);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn importing_multiple_profiles_applies_later_values() {
        let first = profile_path("toml");
        let second = profile_path("json");
        let first_options = sample_options();
        let mut second_options = sample_options();
        second_options.interval_ms = 31;
        second_options.interval_max_ms = 47;
        second_options.button = 1;
        save_profile(&first_options, first.to_str().unwrap()).unwrap();
        save_profile(&second_options, second.to_str().unwrap()).unwrap();

        let mut loaded = sample_options();
        load_profile(&mut loaded, first.to_str().unwrap()).unwrap();
        load_profile(&mut loaded, second.to_str().unwrap()).unwrap();
        assert_eq!(loaded.interval_ms, 31);
        assert_eq!(loaded.interval_max_ms, 47);
        assert_eq!(loaded.button, 1);

        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }

    #[test]
    fn profile_parser_rejects_invalid_values() {
        for extension in ["json", "toml"] {
            let path = profile_path(extension);
            let invalid_profile = if extension == "json" {
                "{\"mode\": \"not-a-mode\"}"
            } else {
                "mode = \"not-a-mode\"\n"
            };
            std::fs::write(&path, invalid_profile).unwrap();
            assert!(load_profile(&mut sample_options(), path.to_str().unwrap()).is_err());
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn validate_options_enforces_bounds_and_mode_constraints() {
        assert!(validate_options(&sample_options()).is_ok());

        let mut zero_hold = sample_options();
        zero_hold.mode = ClickMode::Hold;
        zero_hold.hold_ms = 0;
        assert!(validate_options(&zero_hold).is_err());

        let mut excessive_interval = sample_options();
        excessive_interval.interval_ms = MAX_INTERVAL_MS + 1;
        excessive_interval.interval_max_ms = MAX_INTERVAL_MS + 1;
        assert!(validate_options(&excessive_interval).is_err());

        let mut excessive_delay = sample_options();
        excessive_delay.delay_ms = MAX_DELAY_MS + 1;
        assert!(validate_options(&excessive_delay).is_err());

        let mut excessive_runtime = sample_options();
        excessive_runtime.max_runtime_ms = MAX_RUNTIME_MS + 1;
        assert!(validate_options(&excessive_runtime).is_err());

        let mut negative_coords = sample_options();
        negative_coords.position = ClickPosition::Fixed;
        negative_coords.x = -1;
        assert!(validate_options(&negative_coords).is_err());
    }
}
