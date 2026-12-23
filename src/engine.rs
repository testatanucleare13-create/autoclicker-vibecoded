mod events;
mod scheduler;
mod timer;

#[cfg(test)]
use events::press_and_release;
pub(crate) use events::{InputBackend, RuntimeStats, benchmark_clicks};
pub(crate) use scheduler::run;
pub(crate) use timer::{EngineState, RunControl, TimerBenchmark, TimerMode, benchmark_timer};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClickMode, ClickPosition, MacroStep, Options};
    use scheduler::random_between;
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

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
            points: Vec::new(),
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
            points: Vec::new(),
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
            points: Vec::new(),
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
            points: Vec::new(),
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
            points: Vec::new(),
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
            points: Vec::new(),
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
            points: Vec::new(),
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
            points: Vec::new(),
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
            points: Vec::new(),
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
    fn multiple_fixed_points_cycle_in_order_for_each_operation() {
        let control = RunControl::new();
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = RecordingBackend::new();
        let options = Options {
            count: 5,
            points: vec![
                crate::ClickPoint { x: 10, y: 20 },
                crate::ClickPoint { x: 30, y: 40 },
            ],
            ..one_fixed_click_options()
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!(
            backend.moves,
            vec![(10, 20), (30, 40), (10, 20), (30, 40), (10, 20)]
        );
        assert_eq!(backend.buttons_pressed.len(), 5);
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

    #[test]
    fn run_control_tracks_engine_state_transitions() {
        let control = RunControl::new();
        assert_eq!(control.state(), EngineState::Idle);
        assert!(control.start());
        assert_eq!(control.state(), EngineState::Starting);
        control.mark_running();
        assert_eq!(control.state(), EngineState::Running);
        control.stop();
        assert_eq!(control.state(), EngineState::Stopping);
        control.finish();
        assert_eq!(control.state(), EngineState::Idle);

        assert!(control.start());
        control.finish_with_error();
        assert_eq!(control.state(), EngineState::Error);
        assert!(control.start());
        assert_eq!(control.state(), EngineState::Starting);
        control.finish();
        assert_eq!(control.state(), EngineState::Idle);
    }

    struct StopDuringCallBackend {
        control: std::sync::Arc<RunControl>,
        stop_in_physical_input: bool,
        stop_in_move: bool,
        move_sleep: Duration,
        moves: u64,
        presses: u64,
        releases: u64,
    }

    impl InputBackend for StopDuringCallBackend {
        fn press(&mut self, _: u32) -> Result<(), String> {
            self.presses += 1;
            Ok(())
        }
        fn release(&mut self, _: u32) -> Result<(), String> {
            self.releases += 1;
            Ok(())
        }
        fn move_to(&mut self, _: i32, _: i32) -> Result<(), String> {
            self.moves += 1;
            if !self.move_sleep.is_zero() {
                std::thread::sleep(self.move_sleep);
            }
            if self.stop_in_move {
                self.control.stop();
            }
            Ok(())
        }
        fn physical_input_active(&self) -> bool {
            if self.stop_in_physical_input {
                self.control.stop();
            }
            false
        }
    }

    #[test]
    fn stop_during_physical_input_check_skips_move_and_click() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = StopDuringCallBackend {
            control: control.clone(),
            stop_in_physical_input: true,
            stop_in_move: false,
            move_sleep: Duration::ZERO,
            moves: 0,
            presses: 0,
            releases: 0,
        };
        let options = Options {
            stop_on_input: true,
            ..one_fixed_click_options()
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!(
            (backend.moves, backend.presses, backend.releases),
            (0, 0, 0)
        );
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn stop_during_move_to_skips_press_and_release() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = StopDuringCallBackend {
            control: control.clone(),
            stop_in_physical_input: false,
            stop_in_move: true,
            move_sleep: Duration::ZERO,
            moves: 0,
            presses: 0,
            releases: 0,
        };
        run(
            one_fixed_click_options(),
            &control,
            &stats,
            &mut backend,
            Instant::now(),
        )
        .unwrap();
        control.finish();
        assert_eq!(
            (backend.moves, backend.presses, backend.releases),
            (1, 0, 0)
        );
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn runtime_limit_exceeded_during_move_to_skips_click() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let stats = RuntimeStats::default();
        let mut backend = StopDuringCallBackend {
            control: control.clone(),
            stop_in_physical_input: false,
            stop_in_move: false,
            move_sleep: Duration::from_millis(25),
            moves: 0,
            presses: 0,
            releases: 0,
        };
        let options = Options {
            max_runtime_ms: 10,
            ..one_fixed_click_options()
        };
        run(options, &control, &stats, &mut backend, Instant::now()).unwrap();
        control.finish();
        assert_eq!(
            (backend.moves, backend.presses, backend.releases),
            (1, 0, 0)
        );
        assert_eq!(stats.clicks.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn stop_during_macro_pause_exits_immediately_without_remaining_clicks() {
        let control = std::sync::Arc::new(RunControl::new());
        assert!(control.start());
        let worker_control = control.clone();
        let stats = std::sync::Arc::new(RuntimeStats::default());
        let worker_stats = stats.clone();
        let started = Instant::now();
        let worker = std::thread::spawn(move || {
            let mut backend = RecordingBackend::new();
            let options = Options {
                position: ClickPosition::Current,
                count: 1,
                macro_steps: vec![
                    MacroStep::Click {
                        count: 1,
                        interval_min_ms: 1,
                        interval_max_ms: 1,
                    },
                    MacroStep::Pause { duration_ms: 5_000 },
                    MacroStep::Click {
                        count: 2,
                        interval_min_ms: 1,
                        interval_max_ms: 1,
                    },
                ],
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
}
