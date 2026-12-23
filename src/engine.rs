use crate::{ClickMode, ClickPosition, MacroStep, Options};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

const HISTOGRAM_UPPER_NS: [u64; 16] = [
    10_000,
    20_000,
    50_000,
    100_000,
    200_000,
    500_000,
    1_000_000,
    2_000_000,
    5_000_000,
    10_000_000,
    20_000_000,
    50_000_000,
    100_000_000,
    500_000_000,
    1_000_000_000,
    u64::MAX,
];

#[derive(Clone, Copy)]
pub(crate) enum TimerMode {
    Balanced,
    Precision,
}

pub(crate) struct TimerBenchmark {
    pub(crate) elapsed: Duration,
    pub(crate) mean_lateness_ns: u64,
    pub(crate) p95_lateness_ns: u64,
    pub(crate) p99_lateness_ns: u64,
    pub(crate) max_lateness_ns: u64,
}

pub(crate) struct RunControl {
    running: AtomicBool,
    active: AtomicBool,
    wake_lock: Mutex<()>,
    wake: Condvar,
}

impl RunControl {
    pub(crate) fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            active: AtomicBool::new(false),
            wake_lock: Mutex::new(()),
            wake: Condvar::new(),
        }
    }

    pub(crate) fn start(&self) -> bool {
        let _guard = self.wake_lock.lock().unwrap();
        if self
            .active
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return false;
        }
        self.running.store(true, Ordering::Release);
        true
    }

    pub(crate) fn stop(&self) {
        let _guard = self.wake_lock.lock().unwrap();
        self.running.store(false, Ordering::Release);
        self.wake.notify_all();
    }

    pub(crate) fn finish(&self) {
        let _guard = self.wake_lock.lock().unwrap();
        self.running.store(false, Ordering::Release);
        self.active.store(false, Ordering::Release);
        self.wake.notify_all();
    }

    pub(crate) fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub(crate) fn is_active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }

    pub(crate) fn wait_for(&self, duration: Duration, mode: TimerMode) -> bool {
        Instant::now()
            .checked_add(duration)
            .is_some_and(|deadline| self.wait_until(deadline, mode))
    }

    pub(crate) fn wait_until(&self, deadline: Instant, mode: TimerMode) -> bool {
        const SPIN_WINDOW: Duration = Duration::from_micros(200);
        let mut guard = self.wake_lock.lock().unwrap();
        loop {
            if !self.is_running() {
                return false;
            }
            let now = Instant::now();
            if now >= deadline {
                return true;
            }
            let remaining = deadline - now;
            if matches!(mode, TimerMode::Precision) && remaining <= SPIN_WINDOW {
                drop(guard);
                while self.is_running() && Instant::now() < deadline {
                    std::hint::spin_loop();
                }
                return self.is_running();
            }
            let sleep_for = if matches!(mode, TimerMode::Precision) {
                remaining - SPIN_WINDOW
            } else {
                remaining
            };
            let (next_guard, _) = self.wake.wait_timeout(guard, sleep_for).unwrap();
            guard = next_guard;
        }
    }
}

pub(crate) fn benchmark_timer(
    interval_ms: u64,
    samples: usize,
    mode: TimerMode,
) -> Result<TimerBenchmark, String> {
    if interval_ms == 0 {
        return Err("l'intervallo del benchmark deve essere almeno 1 ms".into());
    }
    if samples == 0 {
        return Err("il benchmark deve avere almeno un campione".into());
    }

    let mut lateness = Vec::new();
    lateness
        .try_reserve_exact(samples)
        .map_err(|error| format!("allocazione campioni benchmark fallita: {error}"))?;

    let period = Duration::from_millis(interval_ms);
    let running = RunControl::new();
    if !running.start() {
        return Err("impossibile avviare il benchmark del timer".into());
    }

    let started = Instant::now();
    let mut deadline = match started.checked_add(period) {
        Some(deadline) => deadline,
        None => {
            running.finish();
            return Err("intervallo del benchmark troppo grande".into());
        }
    };

    let result: Result<(), String> = (|| {
        for sample in 0..samples {
            if !running.wait_until(deadline, mode) {
                return Err("benchmark del timer interrotto".into());
            }
            let actual = Instant::now();
            lateness.push(
                actual
                    .saturating_duration_since(deadline)
                    .as_nanos()
                    .min(u64::MAX as u128) as u64,
            );
            if sample + 1 < samples {
                deadline = deadline
                    .checked_add(period)
                    .ok_or_else(|| "durata del benchmark troppo grande".to_string())?;
            }
        }
        Ok(())
    })();
    running.finish();
    result?;

    lateness.sort_unstable();
    let total_lateness_ns: u128 = lateness.iter().map(|&value| u128::from(value)).sum();
    let percentile = |percent: usize| {
        let rank = (lateness.len() as u128 * percent as u128).div_ceil(100) as usize;
        lateness[rank.saturating_sub(1)]
    };

    Ok(TimerBenchmark {
        elapsed: started.elapsed(),
        mean_lateness_ns: (total_lateness_ns / samples as u128) as u64,
        p95_lateness_ns: percentile(95),
        p99_lateness_ns: percentile(99),
        max_lateness_ns: *lateness.last().unwrap(),
    })
}

#[derive(Default)]
pub(crate) struct RuntimeStats {
    pub(crate) clicks: AtomicU64,
    pub(crate) elapsed_ms: AtomicU64,
    pub(crate) backend: Mutex<String>,
    pub(crate) latency_total_ns: AtomicU64,
    latency_samples: AtomicU64,
    pub(crate) latency_max_ns: AtomicU64,
    latency_buckets: [AtomicU64; 16],
    pub(crate) jitter_total_ns: AtomicU64,
    jitter_samples: AtomicU64,
    pub(crate) jitter_max_ns: AtomicU64,
    jitter_buckets: [AtomicU64; 16],
    failed_events: AtomicU64,
}

impl RuntimeStats {
    pub(crate) fn reset(&self) {
        self.clicks.store(0, Ordering::Relaxed);
        self.elapsed_ms.store(0, Ordering::Relaxed);
        *self.backend.lock().unwrap() = String::new();
        self.latency_total_ns.store(0, Ordering::Relaxed);
        self.latency_samples.store(0, Ordering::Relaxed);
        self.latency_max_ns.store(0, Ordering::Relaxed);
        for bucket in &self.latency_buckets {
            bucket.store(0, Ordering::Relaxed);
        }
        self.jitter_total_ns.store(0, Ordering::Relaxed);
        self.jitter_samples.store(0, Ordering::Relaxed);
        self.jitter_max_ns.store(0, Ordering::Relaxed);
        for bucket in &self.jitter_buckets {
            bucket.store(0, Ordering::Relaxed);
        }
        self.failed_events.store(0, Ordering::Relaxed);
    }

    fn record_latency(&self, duration: Duration) {
        let ns = duration.as_nanos().min(u64::MAX as u128) as u64;
        self.latency_total_ns.fetch_add(ns, Ordering::Relaxed);
        self.latency_samples.fetch_add(1, Ordering::Relaxed);
        self.latency_max_ns.fetch_max(ns, Ordering::Relaxed);
        self.latency_buckets[histogram_bucket(ns)].fetch_add(1, Ordering::Relaxed);
    }

    fn record_jitter(&self, scheduled: Instant, actual: Instant) {
        let ns = actual
            .saturating_duration_since(scheduled)
            .as_nanos()
            .min(u64::MAX as u128) as u64;
        self.jitter_total_ns.fetch_add(ns, Ordering::Relaxed);
        self.jitter_samples.fetch_add(1, Ordering::Relaxed);
        self.jitter_max_ns.fetch_max(ns, Ordering::Relaxed);
        self.jitter_buckets[histogram_bucket(ns)].fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn average_latency_us(&self) -> f64 {
        let samples = self.latency_samples.load(Ordering::Relaxed);
        if samples == 0 {
            0.0
        } else {
            self.latency_total_ns.load(Ordering::Relaxed) as f64 / samples as f64 / 1_000.0
        }
    }

    pub(crate) fn average_jitter_us(&self) -> f64 {
        let samples = self.jitter_samples.load(Ordering::Relaxed);
        if samples == 0 {
            0.0
        } else {
            self.jitter_total_ns.load(Ordering::Relaxed) as f64 / samples as f64 / 1_000.0
        }
    }

    pub(crate) fn latency_percentile_us(&self, percent: u64) -> f64 {
        histogram_percentile_us(&self.latency_buckets, percent)
    }

    pub(crate) fn jitter_percentile_us(&self, percent: u64) -> f64 {
        histogram_percentile_us(&self.jitter_buckets, percent)
    }

    pub(crate) fn failure_percent(&self) -> f64 {
        let total = self.latency_samples.load(Ordering::Relaxed);
        if total == 0 {
            0.0
        } else {
            self.failed_events.load(Ordering::Relaxed) as f64 * 100.0 / total as f64
        }
    }
}

fn histogram_bucket(ns: u64) -> usize {
    HISTOGRAM_UPPER_NS
        .iter()
        .position(|&upper| ns <= upper)
        .unwrap_or(HISTOGRAM_UPPER_NS.len() - 1)
}

fn histogram_percentile_us(buckets: &[AtomicU64; 16], percentile: u64) -> f64 {
    let total: u64 = buckets
        .iter()
        .map(|bucket| bucket.load(Ordering::Relaxed))
        .sum();
    if total == 0 {
        return 0.0;
    }
    let target = total.saturating_mul(percentile).div_ceil(100).max(1);
    let mut cumulative = 0;
    for (index, bucket) in buckets.iter().enumerate() {
        cumulative += bucket.load(Ordering::Relaxed);
        if cumulative >= target {
            return HISTOGRAM_UPPER_NS[index] as f64 / 1_000.0;
        }
    }
    0.0
}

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

fn press_and_release<B: InputBackend>(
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

fn random_between(min: u64, max: u64) -> u64 {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MockBackend {
        presses: u64,
        releases: u64,
    }

    impl InputBackend for MockBackend {
        fn press(&mut self, _: u32) -> Result<(), String> {
            self.presses += 1;
            Ok(())
        }
        fn release(&mut self, _: u32) -> Result<(), String> {
            self.releases += 1;
            Ok(())
        }
        fn move_to(&mut self, _: i32, _: i32) -> Result<(), String> {
            Ok(())
        }
        fn physical_input_active(&self) -> bool {
            false
        }
    }

    struct ReleaseSafetyBackend {
        events: Vec<&'static str>,
        fail_press: bool,
        fail_release: bool,
    }

    impl InputBackend for ReleaseSafetyBackend {
        fn press(&mut self, _: u32) -> Result<(), String> {
            self.events.push("press");
            if self.fail_press {
                Err("press failed".into())
            } else {
                Ok(())
            }
        }
        fn release(&mut self, _: u32) -> Result<(), String> {
            self.events.push("release");
            if self.fail_release {
                Err("release failed".into())
            } else {
                Ok(())
            }
        }
        fn move_to(&mut self, _: i32, _: i32) -> Result<(), String> {
            Ok(())
        }
        fn physical_input_active(&self) -> bool {
            false
        }
    }

    #[test]
    fn release_is_attempted_even_when_press_returns_an_error() {
        let stats = RuntimeStats::default();
        let mut backend = ReleaseSafetyBackend {
            events: Vec::new(),
            fail_press: true,
            fail_release: false,
        };
        assert_eq!(
            press_and_release(&stats, &mut backend, 1, || {}),
            Err("press failed".into())
        );
        assert_eq!(backend.events, ["press", "release"]);
    }

    #[test]
    fn release_error_is_reported_after_successful_press() {
        let stats = RuntimeStats::default();
        let mut backend = ReleaseSafetyBackend {
            events: Vec::new(),
            fail_press: false,
            fail_release: true,
        };
        assert_eq!(
            press_and_release(&stats, &mut backend, 1, || {}),
            Err("release failed".into())
        );
        assert_eq!(backend.events, ["press", "release"]);
    }

    #[test]
    fn hold_release_runs_when_stop_interrupts_the_hold() {
        let stats = RuntimeStats::default();
        let control = RunControl::new();
        assert!(control.start());
        let mut backend = ReleaseSafetyBackend {
            events: Vec::new(),
            fail_press: false,
            fail_release: false,
        };
        assert!(
            press_and_release(&stats, &mut backend, 1, || {
                control.stop();
                assert!(
                    !control
                        .wait_until(Instant::now() + Duration::from_secs(5), TimerMode::Balanced)
                );
            })
            .is_ok()
        );
        assert_eq!(backend.events, ["press", "release"]);
        control.finish();
    }

    #[test]
    fn random_interval_stays_within_inclusive_bounds() {
        for _ in 0..10_000 {
            let value = random_between(3, 11);
            assert!((3..=11).contains(&value));
        }
        assert_eq!(random_between(7, 7), 7);
    }

    #[test]
    fn engine_sends_requested_number_of_clicks() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = MockBackend::default();
        let options = Options {
            interval_ms: 1,
            interval_max_ms: 1,
            count: 4,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Single,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Current,
            x: 0,
            y: 0,
            hold_ms: 1,
            delay_ms: 0,
            max_runtime_ms: 0,
            stop_on_input: false,
            macro_steps: Vec::new(),
        };

        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!(backend.presses, 4);
        assert_eq!(backend.releases, 4);
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 4);
        assert_eq!(stats.jitter_samples.load(Ordering::Relaxed), 4);
    }

    #[test]
    fn macro_runs_click_groups_and_pause_as_one_counted_cycle() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = MockBackend::default();
        let options = Options {
            interval_ms: 1,
            interval_max_ms: 1,
            count: 1,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Single,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Current,
            x: 0,
            y: 0,
            hold_ms: 1,
            delay_ms: 0,
            max_runtime_ms: 0,
            stop_on_input: false,
            macro_steps: vec![
                MacroStep::Click {
                    count: 2,
                    interval_min_ms: 1,
                    interval_max_ms: 1,
                },
                MacroStep::Pause { duration_ms: 1 },
                MacroStep::Click {
                    count: 3,
                    interval_min_ms: 1,
                    interval_max_ms: 1,
                },
            ],
        };

        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!(backend.presses, 5);
        assert_eq!(backend.releases, 5);
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 5);
    }

    #[test]
    fn double_click_sends_two_balanced_press_release_pairs() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = MockBackend::default();
        let options = Options {
            interval_ms: 1,
            interval_max_ms: 1,
            count: 1,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Double,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Current,
            x: 0,
            y: 0,
            hold_ms: 1,
            delay_ms: 0,
            max_runtime_ms: 0,
            stop_on_input: false,
            macro_steps: Vec::new(),
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!((backend.presses, backend.releases), (2, 2));
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn maximum_runtime_limits_hold_and_still_releases_button() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = MockBackend::default();
        let options = Options {
            interval_ms: 1,
            interval_max_ms: 1,
            count: 0,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Hold,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Current,
            x: 0,
            y: 0,
            hold_ms: 500,
            delay_ms: 0,
            max_runtime_ms: 40,
            stop_on_input: false,
            macro_steps: Vec::new(),
        };
        let started = Instant::now();
        run(options, &control, &stats, &mut backend, started).unwrap();
        control.finish();
        assert!(started.elapsed() < Duration::from_millis(200));
        assert_eq!((backend.presses, backend.releases), (1, 1));
    }

    #[test]
    fn maximum_runtime_prevents_second_click_after_double_click_gap() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = MockBackend::default();
        let options = Options {
            interval_ms: 1,
            interval_max_ms: 1,
            count: 0,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Double,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Current,
            x: 0,
            y: 0,
            hold_ms: 1,
            delay_ms: 0,
            max_runtime_ms: 20,
            stop_on_input: false,
            macro_steps: Vec::new(),
        };
        let started = Instant::now();
        run(options, &control, &stats, &mut backend, started).unwrap();
        control.finish();
        assert!(started.elapsed() < Duration::from_millis(200));
        assert_eq!((backend.presses, backend.releases), (1, 1));
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn unrepresentable_deadlines_return_errors_without_panicking() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = MockBackend::default();
        let options = Options {
            interval_ms: 1,
            interval_max_ms: u64::MAX,
            count: 1,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Single,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Current,
            x: 0,
            y: 0,
            hold_ms: 1,
            delay_ms: 1,
            max_runtime_ms: u64::MAX,
            stop_on_input: false,
            macro_steps: Vec::new(),
        };
        let result = run(options, &control, &stats, &mut backend, Instant::now());
        control.finish();
        assert!(result.unwrap_err().contains("durata massima complessiva"));
        assert_eq!(backend.presses, 0);
    }

    #[test]
    fn engine_attempts_release_and_returns_press_error() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = ReleaseSafetyBackend {
            events: Vec::new(),
            fail_press: true,
            fail_release: false,
        };
        let options = Options {
            interval_ms: 1,
            interval_max_ms: 1,
            count: 1,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Single,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Current,
            x: 0,
            y: 0,
            hold_ms: 1,
            delay_ms: 0,
            max_runtime_ms: 0,
            stop_on_input: false,
            macro_steps: Vec::new(),
        };
        assert_eq!(
            run(options, &control, &stats, &mut backend, Instant::now()),
            Err("press failed".into())
        );
        control.finish();
        assert_eq!(backend.events, ["press", "release"]);
    }

    struct FailingBackend {
        fail_move: bool,
        fail_release: bool,
        presses: u64,
        releases: u64,
    }

    impl InputBackend for FailingBackend {
        fn press(&mut self, _: u32) -> Result<(), String> {
            self.presses += 1;
            Ok(())
        }
        fn release(&mut self, _: u32) -> Result<(), String> {
            self.releases += 1;
            if self.fail_release {
                Err("release failed".into())
            } else {
                Ok(())
            }
        }
        fn move_to(&mut self, _: i32, _: i32) -> Result<(), String> {
            if self.fail_move {
                Err("move failed".into())
            } else {
                Ok(())
            }
        }
        fn physical_input_active(&self) -> bool {
            false
        }
    }

    fn one_fixed_click_options() -> Options {
        Options {
            interval_ms: 1,
            interval_max_ms: 1,
            count: 1,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Single,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Fixed,
            x: 10,
            y: 20,
            hold_ms: 1,
            delay_ms: 0,
            max_runtime_ms: 0,
            stop_on_input: false,
            macro_steps: Vec::new(),
        }
    }

    #[test]
    fn move_error_stops_before_pressing_button() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = FailingBackend {
            fail_move: true,
            fail_release: false,
            presses: 0,
            releases: 0,
        };
        assert_eq!(
            run(
                one_fixed_click_options(),
                &control,
                &stats,
                &mut backend,
                Instant::now()
            ),
            Err("move failed".into())
        );
        control.finish();
        assert_eq!((backend.presses, backend.releases), (0, 0));
    }

    #[test]
    fn engine_reports_release_error_after_attempting_release() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = FailingBackend {
            fail_move: false,
            fail_release: true,
            presses: 0,
            releases: 0,
        };
        assert_eq!(
            run(
                one_fixed_click_options(),
                &control,
                &stats,
                &mut backend,
                Instant::now()
            ),
            Err("release failed".into())
        );
        control.finish();
        assert_eq!((backend.presses, backend.releases), (1, 1));
    }

    #[test]
    fn count_limits_hold_operations_and_stats_count_each_hold_as_one_click() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = MockBackend::default();
        let options = Options {
            interval_ms: 1,
            interval_max_ms: 1,
            count: 2,
            button: 1,
            backend: crate::Backend::Auto,
            mode: ClickMode::Hold,
            timer_mode: TimerMode::Balanced,
            position: ClickPosition::Current,
            x: 0,
            y: 0,
            hold_ms: 1,
            delay_ms: 0,
            max_runtime_ms: 0,
            stop_on_input: false,
            macro_steps: Vec::new(),
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!((backend.presses, backend.releases), (2, 2));
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn stop_interrupts_a_long_wait() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let worker_control = control.clone();
        let worker = std::thread::spawn(move || {
            worker_control.wait_for(Duration::from_secs(30), TimerMode::Balanced)
        });
        std::thread::sleep(Duration::from_millis(10));
        let stopped_at = Instant::now();
        control.stop();
        assert!(!worker.join().unwrap());
        assert!(stopped_at.elapsed() < Duration::from_millis(500));
        control.finish();
    }

    #[test]
    fn stop_interrupts_precision_wait() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let worker_control = control.clone();
        let worker = std::thread::spawn(move || {
            worker_control.wait_for(Duration::from_secs(30), TimerMode::Precision)
        });
        std::thread::sleep(Duration::from_millis(10));
        let stopped_at = Instant::now();
        control.stop();
        assert!(!worker.join().unwrap());
        assert!(stopped_at.elapsed() < Duration::from_millis(500));
        control.finish();
    }

    #[test]
    fn only_one_concurrent_start_can_activate_a_run() {
        let control = std::sync::Arc::new(RunControl::new());
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(9));
        let workers: Vec<_> = (0..8)
            .map(|_| {
                let control = control.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    control.start()
                })
            })
            .collect();
        barrier.wait();
        let started = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .filter(|started| *started)
            .count();
        assert_eq!(started, 1);
        assert!(control.is_running());
        assert!(control.is_active());
        control.finish();
    }

    #[test]
    fn finish_wakes_waiters_and_allows_a_new_run() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let worker_control = control.clone();
        let worker = std::thread::spawn(move || {
            worker_control.wait_for(Duration::from_secs(30), TimerMode::Balanced)
        });
        std::thread::sleep(Duration::from_millis(10));
        control.finish();
        assert!(!worker.join().unwrap());
        assert!(!control.is_running());
        assert!(!control.is_active());
        assert!(control.start());
        control.finish();
    }

    #[test]
    fn timer_benchmark_measures_without_an_input_backend() {
        let result = benchmark_timer(1, 4, TimerMode::Balanced).unwrap();
        assert!(result.elapsed >= Duration::from_millis(4));
        assert!(result.p95_lateness_ns <= result.p99_lateness_ns);
        assert!(result.p99_lateness_ns <= result.max_lateness_ns);
    }

    #[test]
    fn precision_timer_benchmark_measures_requested_samples() {
        let result = benchmark_timer(1, 3, TimerMode::Precision).unwrap();
        assert!(result.elapsed >= Duration::from_millis(3));
        assert!(result.mean_lateness_ns <= result.max_lateness_ns);
        assert!(result.p95_lateness_ns <= result.p99_lateness_ns);
        assert!(result.p99_lateness_ns <= result.max_lateness_ns);
    }

    #[test]
    fn timer_benchmark_rejects_zero_interval_and_sample_count() {
        assert!(benchmark_timer(0, 1, TimerMode::Balanced).is_err());
        assert!(benchmark_timer(1, 0, TimerMode::Balanced).is_err());
    }

    struct RecordingBackend {
        moves: Vec<(i32, i32)>,
        buttons_pressed: Vec<u32>,
        buttons_released: Vec<u32>,
        physical_input: bool,
        stop_on_press: Option<std::sync::Arc<RunControl>>,
    }

    impl RecordingBackend {
        fn new() -> Self {
            Self {
                moves: Vec::new(),
                buttons_pressed: Vec::new(),
                buttons_released: Vec::new(),
                physical_input: false,
                stop_on_press: None,
            }
        }
    }

    impl InputBackend for RecordingBackend {
        fn press(&mut self, button: u32) -> Result<(), String> {
            self.buttons_pressed.push(button);
            if let Some(control) = self.stop_on_press.take() {
                control.stop();
            }
            Ok(())
        }
        fn release(&mut self, button: u32) -> Result<(), String> {
            self.buttons_released.push(button);
            Ok(())
        }
        fn move_to(&mut self, x: i32, y: i32) -> Result<(), String> {
            self.moves.push((x, y));
            Ok(())
        }
        fn physical_input_active(&self) -> bool {
            self.physical_input
        }
    }

    #[test]
    fn fixed_position_moves_to_exact_coordinates_before_clicking() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = RecordingBackend::new();
        let options = Options {
            x: 123,
            y: 456,
            count: 2,
            ..one_fixed_click_options()
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!(backend.moves, vec![(123, 456), (123, 456)]);
        assert_eq!(backend.buttons_pressed, vec![1, 1]);
        assert_eq!(backend.buttons_released, vec![1, 1]);
    }

    #[test]
    fn current_position_does_not_move_pointer() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = RecordingBackend::new();
        let options = Options {
            position: ClickPosition::Current,
            x: 99,
            y: 88,
            ..one_fixed_click_options()
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert!(backend.moves.is_empty());
        assert_eq!(backend.buttons_pressed, vec![1]);
        assert_eq!(backend.buttons_released, vec![1]);
    }

    #[test]
    fn stop_on_input_aborts_before_moving_or_clicking() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = RecordingBackend::new();
        backend.physical_input = true;
        let options = Options {
            stop_on_input: true,
            ..one_fixed_click_options()
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert!(backend.moves.is_empty());
        assert!(backend.buttons_pressed.is_empty());
        assert!(backend.buttons_released.is_empty());
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn stop_during_start_delay_sends_no_clicks() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let worker_control = control.clone();
        let stats = std::sync::Arc::new(RuntimeStats::default());
        let worker_stats = stats.clone();
        let started = Instant::now();
        let worker = std::thread::spawn(move || {
            let mut backend = RecordingBackend::new();
            let options = Options {
                delay_ms: 5_000,
                ..one_fixed_click_options()
            };
            run(
                options,
                &worker_control,
                &worker_stats,
                &mut backend,
                started,
            )
            .unwrap();
            backend
        });
        std::thread::sleep(Duration::from_millis(15));
        control.stop();
        let backend = worker.join().unwrap();
        control.finish();
        assert!(started.elapsed() < Duration::from_millis(500));
        assert!(backend.buttons_pressed.is_empty());
        assert!(backend.buttons_released.is_empty());
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn stop_during_double_click_gap_leaves_button_released() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = RecordingBackend::new();
        backend.stop_on_press = Some(control.clone());
        let options = Options {
            mode: ClickMode::Double,
            position: ClickPosition::Current,
            count: 1,
            ..one_fixed_click_options()
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!(backend.buttons_pressed, vec![1]);
        assert_eq!(backend.buttons_released, vec![1]);
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn stop_during_interval_wait_prevents_next_click() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let worker_control = control.clone();
        let stats = std::sync::Arc::new(RuntimeStats::default());
        let worker_stats = stats.clone();
        let started = Instant::now();
        let worker = std::thread::spawn(move || {
            let mut backend = RecordingBackend::new();
            let options = Options {
                interval_ms: 5_000,
                interval_max_ms: 5_000,
                count: 3,
                position: ClickPosition::Current,
                ..one_fixed_click_options()
            };
            run(
                options,
                &worker_control,
                &worker_stats,
                &mut backend,
                started,
            )
            .unwrap();
            backend
        });
        std::thread::sleep(Duration::from_millis(15));
        control.stop();
        let backend = worker.join().unwrap();
        control.finish();
        assert!(started.elapsed() < Duration::from_millis(500));
        assert_eq!(backend.buttons_pressed.len(), 1);
        assert_eq!(backend.buttons_released.len(), 1);
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn benchmark_clicks_records_balanced_clicks_and_failure_rate() {
        let stats = RuntimeStats::default();
        let mut backend = MockBackend::default();
        let elapsed = benchmark_clicks(2, 3, &stats, &mut backend).unwrap();
        assert_eq!((backend.presses, backend.releases), (3, 3));
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 3);
        assert!(stats.elapsed_ms.load(Ordering::Relaxed) >= 1);
        assert_eq!(stats.failure_percent(), 0.0);
        assert!(elapsed.as_nanos() > 0 || stats.elapsed_ms.load(Ordering::Relaxed) == 1);

        let mut failing = ReleaseSafetyBackend {
            events: Vec::new(),
            fail_press: true,
            fail_release: false,
        };
        assert_eq!(
            benchmark_clicks(1, 2, &stats, &mut failing),
            Err("press failed".into())
        );
        assert_eq!(failing.events, ["press", "release"]);
        assert!(stats.failure_percent() > 0.0);

        stats.reset();
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 0);
        assert_eq!(stats.average_latency_us(), 0.0);
        assert_eq!(stats.average_jitter_us(), 0.0);
        assert_eq!(stats.latency_percentile_us(95), 0.0);
        assert_eq!(stats.jitter_percentile_us(95), 0.0);
        assert_eq!(stats.failure_percent(), 0.0);
    }
}
