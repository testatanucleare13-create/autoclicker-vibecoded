use super::{RunControl, RuntimeStats, TimerMode};
use crate::{ClickMode, ClickPosition, Options};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub(crate) trait InputBackend {
    fn press(&mut self, button: u32) -> Result<(), String>;
    fn release(&mut self, button: u32) -> Result<(), String>;
    fn move_to(&mut self, x: i32, y: i32) -> Result<(), String>;
    fn physical_input_active(&self) -> bool;
}

pub(crate) fn benchmark_clicks<B: InputBackend>(
    button: u32,
    count: u64,
    stats: &RuntimeStats,
    clicker: &mut B,
) -> Result<Duration, String> {
    let started = Instant::now();
    for _ in 0..count {
        press_and_release(stats, clicker, button, || {})?;
        stats.clicks.fetch_add(1, Ordering::Relaxed);
    }
    let elapsed = started.elapsed();
    stats
        .elapsed_ms
        .store(elapsed.as_millis().max(1) as u64, Ordering::Relaxed);
    Ok(elapsed)
}

pub(super) fn press_and_release<B: InputBackend>(
    stats: &RuntimeStats,
    clicker: &mut B,
    button: u32,
    after_press: impl FnOnce(),
) -> Result<(), String> {
    let press_result = timed_event(stats, || clicker.press(button));
    if press_result.is_ok() {
        after_press();
    }
    let release_result = timed_event(stats, || clicker.release(button));
    match (press_result, release_result) {
        (Err(error), _) => Err(error),
        (Ok(()), result) => result,
    }
}

fn timed_event<T>(
    stats: &RuntimeStats,
    action: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let started = Instant::now();
    let result = action();
    stats.record_latency(started.elapsed());
    if result.is_err() {
        stats.failed_events.fetch_add(1, Ordering::Relaxed);
    }
    result
}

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
    let mut deadline = Instant::now();
    let mut sent = 0u64;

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
        if matches!(opts.position, ClickPosition::Fixed) {
            timed_event(stats, || clicker.move_to(opts.x, opts.y))?;
        }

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
                    break;
                }
                press_and_release(stats, clicker, opts.button, || {})?;
                stats.clicks.fetch_add(1, Ordering::Relaxed);
            }
            ClickMode::Hold => {
                press_and_release(stats, clicker, opts.button, || {
                    wait_with_runtime_limit(
                        running,
                        Duration::from_millis(opts.hold_ms),
                        runtime_end,
                        opts.timer_mode,
                    );
                })?;
                stats.clicks.fetch_add(1, Ordering::Relaxed);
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
