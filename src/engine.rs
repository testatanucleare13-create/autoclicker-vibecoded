//! Coordinatore del motore: espone timer, statistiche e scheduler tramite un'unica API interna.

mod scheduler;
mod stats;
mod timer;

pub(crate) use scheduler::{InputBackend, benchmark_clicks, run};
pub(crate) use stats::RuntimeStats;
pub(crate) use timer::{RunControl, TimerBenchmark, TimerMode, benchmark_timer};

#[cfg(test)]
mod tests;
