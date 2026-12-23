use super::events::RuntimeStats;
use super::events::{InputBackend, press_and_release, timed_event};
use super::timer::{RunControl, TimerMode};
use crate::{ClickMode, ClickPosition, MacroStep, Options};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

fn wait_with_runtime_limit(
    running: &RunControl,
    duration: Duration,
    runtime_end: Option<Instant>,
    mode: TimerMode,
) -> bool {
    let Some(deadline) = Instant::now().checked_add(duration) else {
        return false;
    };
    let wake_at = runtime_end.map_or(deadline, |end| deadline.min(end));
    running.wait_until(wake_at, mode) && wake_at == deadline
}

pub(crate) fn run<B: InputBackend>(
    opts: Options,
    running: &RunControl,
    stats: &RuntimeStats,
    clicker: &mut B,
    started: Instant,
) -> Result<(), String> {
    let delay_end = Instant::now()
        .checked_add(Duration::from_millis(opts.delay_ms))
        .ok_or_else(|| "ritardo di avvio troppo grande per il timer di sistema".to_string())?;
    if opts.delay_ms > 0 && !running.wait_until(delay_end, TimerMode::Balanced) {
        return Ok(());
    }
    running.mark_running();
    let runtime_end = if opts.max_runtime_ms != 0 {
        let total_ms = opts
            .delay_ms
            .checked_add(opts.max_runtime_ms)
            .ok_or_else(|| "durata massima complessiva troppo grande".to_string())?;
        Some(
            started
                .checked_add(Duration::from_millis(total_ms))
                .ok_or_else(|| {
                    "durata massima troppo grande per il timer di sistema".to_string()
                })?,
        )
    } else {
        None
    };
    started
        .checked_add(Duration::from_millis(opts.hold_ms))
        .ok_or_else(|| "durata HOLD troppo grande per il timer di sistema".to_string())?;
    started
        .checked_add(Duration::from_millis(opts.interval_max_ms))
        .ok_or_else(|| "intervallo troppo grande per il timer di sistema".to_string())?;
    for step in &opts.macro_steps {
        let duration_ms = match *step {
            MacroStep::Click {
                interval_max_ms, ..
            } => interval_max_ms,
            MacroStep::Pause { duration_ms } => duration_ms,
        };
        started
            .checked_add(Duration::from_millis(duration_ms))
            .ok_or_else(|| {
                "durata di un passo macro troppo grande per il timer di sistema".to_string()
            })?;
    }
    let mut deadline = Instant::now();
    let mut sent = 0u64;
    let mut point_cursor = 0usize;

    while running.is_running()
        && (opts.count == 0 || sent < opts.count)
        && runtime_end.is_none_or(|end| Instant::now() < end)
    {
        if deadline > Instant::now() {
            let wake_at = runtime_end.map_or(deadline, |end| deadline.min(end));
            if !running.wait_until(wake_at, opts.timer_mode) {
                break;
            }
        }
        if runtime_end.is_some_and(|end| Instant::now() >= end) {
            break;
        }
        stats.record_jitter(deadline, Instant::now());
        if opts.stop_on_input && clicker.physical_input_active() {
            break;
        }
        if !running.is_running() || runtime_end.is_some_and(|end| Instant::now() >= end) {
            break;
        }
        if !opts.macro_steps.is_empty() {
            let mut completed = true;
            'macro_steps: for step in &opts.macro_steps {
                match *step {
                    MacroStep::Pause { duration_ms } => {
                        if !wait_with_runtime_limit(
                            running,
                            Duration::from_millis(duration_ms),
                            runtime_end,
                            opts.timer_mode,
                        ) {
                            completed = false;
                            break 'macro_steps;
                        }
                    }
                    MacroStep::Click {
                        count,
                        interval_min_ms,
                        interval_max_ms,
                    } => {
                        for click_index in 0..count {
                            if !running.is_running()
                                || runtime_end.is_some_and(|end| Instant::now() >= end)
                            {
                                completed = false;
                                break 'macro_steps;
                            }
                            move_to_next_point(&opts, &mut point_cursor, stats, clicker)?;
                            if !running.is_running()
                                || runtime_end.is_some_and(|end| Instant::now() >= end)
                            {
                                completed = false;
                                break 'macro_steps;
                            }
                            if !send_mode_click(&opts, running, stats, clicker, runtime_end)? {
                                completed = false;
                                break 'macro_steps;
                            }
                            if click_index + 1 < count
                                && !wait_with_runtime_limit(
                                    running,
                                    Duration::from_millis(random_between(
                                        interval_min_ms,
                                        interval_max_ms,
                                    )),
                                    runtime_end,
                                    opts.timer_mode,
                                )
                            {
                                completed = false;
                                break 'macro_steps;
                            }
                        }
                    }
                }
            }
            if !completed {
                break;
            }
        } else {
            move_to_next_point(&opts, &mut point_cursor, stats, clicker)?;
            if !running.is_running() || runtime_end.is_some_and(|end| Instant::now() >= end) {
                break;
            }
            if !send_mode_click(&opts, running, stats, clicker, runtime_end)? {
                break;
            }
        }

        stats.elapsed_ms.store(
            started.elapsed().as_millis().max(1) as u64,
            Ordering::Relaxed,
        );
        sent += 1;
        let interval =
            Duration::from_millis(random_between(opts.interval_ms, opts.interval_max_ms));
        deadline = deadline
            .checked_add(interval)
            .ok_or_else(|| "scadenza click troppo grande per il timer di sistema".to_string())?;
        let now = Instant::now();
        if deadline <= now {
            deadline = now
                .checked_add(interval)
                .ok_or_else(|| "prossima scadenza click troppo grande".to_string())?;
        }
    }
    Ok(())
}

fn move_to_next_point<B: InputBackend>(
    opts: &Options,
    cursor: &mut usize,
    stats: &RuntimeStats,
    clicker: &mut B,
) -> Result<(), String> {
    if !matches!(opts.position, ClickPosition::Fixed) {
        return Ok(());
    }
    let (x, y) = if opts.points.is_empty() {
        (opts.x, opts.y)
    } else {
        let point = opts.points[*cursor % opts.points.len()];
        *cursor = cursor.wrapping_add(1);
        (point.x, point.y)
    };
    timed_event(stats, || clicker.move_to(x, y))
}

fn send_mode_click<B: InputBackend>(
    opts: &Options,
    running: &RunControl,
    stats: &RuntimeStats,
    clicker: &mut B,
    runtime_end: Option<Instant>,
) -> Result<bool, String> {
    match opts.mode {
        ClickMode::Single => {
            press_and_release(stats, clicker, opts.button, || {})?;
            stats.clicks.fetch_add(1, Ordering::Relaxed);
        }
        ClickMode::Double => {
            press_and_release(stats, clicker, opts.button, || {})?;
            stats.clicks.fetch_add(1, Ordering::Relaxed);
            if !wait_with_runtime_limit(
                running,
                Duration::from_millis(50),
                runtime_end,
                opts.timer_mode,
            ) {
                return Ok(false);
            }
            press_and_release(stats, clicker, opts.button, || {})?;
            stats.clicks.fetch_add(1, Ordering::Relaxed);
        }
        ClickMode::Hold => {
            let mut completed = true;
            press_and_release(stats, clicker, opts.button, || {
                completed = wait_with_runtime_limit(
                    running,
                    Duration::from_millis(opts.hold_ms),
                    runtime_end,
                    opts.timer_mode,
                );
            })?;
            stats.clicks.fetch_add(1, Ordering::Relaxed);
            return Ok(completed);
        }
    }
    Ok(true)
}

pub(super) fn random_between(min: u64, max: u64) -> u64 {
    if max <= min {
        return min;
    }
    static STATE: OnceLock<AtomicU64> = OnceLock::new();
    let state = STATE.get_or_init(|| {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64
            | 1;
        AtomicU64::new(seed)
    });
    let mut x = state.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    state.store(x, Ordering::Relaxed);
    let span = max.wrapping_sub(min).wrapping_add(1);
    if span == 0 { x } else { min + x % span }
}
