use std::collections::BTreeMap;

use rewrite::Changes;
use serde::Deserialize;

use crate::{Span, Trace, hot};

const EVERY_MS: f64 = 0.25;
const SHORTEST_MS: f64 = EVERY_MS / 100.0;
const FIRST_FUEL: i32 = 100_000;
const LEAST_FUEL: f64 = 1000.0;
const MOST_FUEL: f64 = 1e9;
const ENDLESS_FUEL: i32 = i32::MAX;
const FEW_SAMPLES: u32 = 20;
const SEED: u32 = 0x9E37_79B9;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Sampling {
    pub from_ms: f64,
    pub for_ms: f64,
}

#[derive(Debug, Clone)]
pub struct Sampler {
    window: Sampling,
    started_at: f64,
    resumed_at: f64,
    fuel: i32,
    spent: BTreeMap<Trace, f64>,
    samples: u32,
    chance: u32,
}

impl Sampler {
    pub fn start(window: Sampling, now: f64) -> Self {
        let spent = BTreeMap::new();
        Self { window, started_at: now, resumed_at: now, fuel: FIRST_FUEL, spent, samples: 0, chance: SEED }
    }

    pub fn fuel(&self) -> i32 {
        self.fuel
    }

    pub fn is_looking(&self) -> bool {
        self.resumed_at - self.started_at >= self.window.from_ms
    }

    pub fn note(&mut self, now: f64, fuel_left: i32, trace: Option<Trace>) -> bool {
        let took = now - self.resumed_at;
        if let Some(trace) = trace {
            *self.spent.entry(trace).or_default() += took;
            self.samples += 1;
        }
        let is_over = now - self.started_at >= self.window.for_ms;
        self.fuel = if is_over { ENDLESS_FUEL } else { self.next_fuel(took, fuel_left) };
        is_over
    }

    pub fn resume(&mut self, now: f64) {
        self.resumed_at = now;
    }

    pub fn hot<'a>(&self, linked: &'a [u8], made: Changes, is_ours: impl Fn(&str) -> bool) -> Vec<Span<'a>> {
        if self.samples < FEW_SAMPLES { Vec::new() } else { hot(linked, made, &self.spent, is_ours) }
    }

    #[expect(clippy::cast_possible_truncation)]
    fn next_fuel(&mut self, took: f64, fuel_left: i32) -> i32 {
        let speed = (f64::from(self.fuel) - f64::from(fuel_left)) / took.max(SHORTEST_MS);
        (speed * EVERY_MS * (0.5 + self.random())).clamp(LEAST_FUEL, MOST_FUEL) as i32
    }

    fn random(&mut self) -> f64 {
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 17;
        self.chance ^= self.chance << 5;
        f64::from(self.chance) / f64::from(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE_RUN: Sampling = Sampling { from_ms: 0.0, for_ms: 1e9 };

    struct Program {
        now: f64,
        fuel_in_a_ms: f64,
    }

    impl Program {
        fn runs_until_the_next_look(&mut self, sampler: &mut Sampler) -> (f64, bool) {
            let took = f64::from(sampler.fuel()) / self.fuel_in_a_ms;
            self.now += took;
            let trace = sampler.is_looking().then(Trace::default);
            let is_over = sampler.note(self.now, 0, trace);
            sampler.resume(self.now);
            (took, is_over)
        }
    }

    #[test]
    fn a_program_is_looked_at_about_every_quarter_of_a_millisecond_whatever_its_speed() {
        for fuel_in_a_ms in [1e4, 1e6, 1e7] {
            let mut sampler = Sampler::start(WHOLE_RUN, 0.0);
            let mut program = Program { now: 0.0, fuel_in_a_ms };
            program.runs_until_the_next_look(&mut sampler);
            let mut took: Vec<_> = (0..1000).map(|_| program.runs_until_the_next_look(&mut sampler).0).collect();
            took.sort_by(f64::total_cmp);
            let (mean, least, most) = (took.iter().sum::<f64>() / 1000.0, took[0], took[999]);
            assert!((mean - EVERY_MS).abs() < 0.01, "{fuel_in_a_ms}: {mean}");
            assert!((0.12..0.13).contains(&least) && (0.37..0.38).contains(&most), "{fuel_in_a_ms}: {least} to {most}");
        }
    }

    #[test]
    fn the_counter_stays_between_its_limits_for_a_clock_that_stands_still_or_a_step_that_took_long() {
        let mut sampler = Sampler::start(WHOLE_RUN, 5.0);
        sampler.note(5.0, i32::MIN, None);
        assert_eq!(f64::from(sampler.fuel()), MOST_FUEL);
        sampler.note(5000.0, sampler.fuel(), None);
        assert_eq!(f64::from(sampler.fuel()), LEAST_FUEL);
    }

    #[test]
    fn only_the_time_in_the_window_counts_and_then_the_program_is_left_alone() {
        let mut sampler = Sampler::start(Sampling { from_ms: 10.0, for_ms: 20.0 }, 0.0);
        let mut program = Program { now: 0.0, fuel_in_a_ms: 1e6 };
        while !program.runs_until_the_next_look(&mut sampler).1 {}
        assert_eq!(sampler.fuel(), ENDLESS_FUEL);
        assert!((20.0..20.4).contains(&program.now));
        let spent: f64 = sampler.spent.values().sum();
        assert!((9.6..10.4).contains(&spent), "{spent}");
        assert!((30..60).contains(&sampler.samples), "{}", sampler.samples);
    }
}
