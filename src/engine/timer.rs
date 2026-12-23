use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum EngineState {
    Idle = 0,
    Starting = 1,
    Running = 2,
    Stopping = 3,
    Error = 4,
}

impl EngineState {
    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Starting,
            2 => Self::Running,
            3 => Self::Stopping,
            4 => Self::Error,
            _ => Self::Idle,
        }
    }
}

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
    state: AtomicU8,
    wake_lock: Mutex<()>,
    wake: Condvar,
}

impl RunControl {
    pub(crate) fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            active: AtomicBool::new(false),
            state: AtomicU8::new(EngineState::Idle as u8),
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
        self.state
            .store(EngineState::Starting as u8, Ordering::Release);
        true
    }

    pub(crate) fn mark_running(&self) {
        let _guard = self.wake_lock.lock().unwrap();
        if self.is_running() {
            self.state
                .store(EngineState::Running as u8, Ordering::Release);
        }
    }

    pub(crate) fn stop(&self) {
        let _guard = self.wake_lock.lock().unwrap();
        self.running.store(false, Ordering::Release);
        if self.is_active() {
            self.state
                .store(EngineState::Stopping as u8, Ordering::Release);
        }
        self.wake.notify_all();
    }

    pub(crate) fn finish(&self) {
        let _guard = self.wake_lock.lock().unwrap();
        self.running.store(false, Ordering::Release);
        self.active.store(false, Ordering::Release);
        self.state.store(EngineState::Idle as u8, Ordering::Release);
        self.wake.notify_all();
    }

    pub(crate) fn finish_with_error(&self) {
        let _guard = self.wake_lock.lock().unwrap();
        self.running.store(false, Ordering::Release);
        self.active.store(false, Ordering::Release);
        self.state
            .store(EngineState::Error as u8, Ordering::Release);
        self.wake.notify_all();
    }

    pub(crate) fn state(&self) -> EngineState {
        EngineState::from_u8(self.state.load(Ordering::Acquire))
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
