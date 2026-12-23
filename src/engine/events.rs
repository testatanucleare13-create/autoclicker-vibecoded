use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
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
    pub(super) jitter_samples: AtomicU64,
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

    pub(super) fn record_jitter(&self, scheduled: Instant, actual: Instant) {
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

pub(super) fn timed_event<T>(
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
