use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Place;

const MOST: usize = 4;
const COSTS_MAY_BE_OFF_BY: f64 = 5.0;
const NEXT_TO_EACH_OTHER: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(concrete(Name = String)))]
pub struct Span<Name> {
    #[serde(flatten)]
    pub place: Place<Name>,
    pub to: u32,
}

impl Span<&str> {
    fn is_next_to(&self, place: Place<&str>) -> bool {
        self.place.file == place.file && self.place.exact && place.exact && place.line - self.to <= NEXT_TO_EACH_OTHER
    }
}

pub(crate) fn heaviest<'a>(spent: &BTreeMap<Place<&'a str>, f64>, total: f64) -> Vec<Span<&'a str>> {
    let most = spent.values().copied().fold(0.0, f64::max);
    let mut spans: Vec<(Span<&str>, f64)> = Vec::new();
    for (&place, &ms) in spent.iter().filter(|(_, ms)| **ms * COSTS_MAY_BE_OFF_BY >= most) {
        match spans.last_mut() {
            Some((span, sum)) if span.is_next_to(place) => {
                span.to = place.line;
                *sum += ms;
            }
            _ => spans.push((Span { place, to: place.line }, ms)),
        }
    }
    while spans.len() > MOST {
        let times = spans.iter().map(|(_, ms)| *ms).enumerate();
        let Some((lightest, _)) = times.min_by(|(_, one), (_, other)| one.total_cmp(other)) else { break };
        spans.remove(lightest);
    }
    let known: f64 = spans.iter().map(|(_, ms)| ms).sum();
    if known * 2.0 < total { Vec::new() } else { spans.into_iter().map(|(span, _)| span).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn main(line: u32) -> Place<&'static str> {
        Place { file: None, line, exact: true }
    }

    const fn header(line: u32) -> Place<&'static str> {
        Place { file: Some("a.h"), line, exact: true }
    }

    fn named<'a>(spent: &[(Place<&'a str>, f64)], unknown: f64) -> Vec<Span<&'a str>> {
        heaviest(&spent.iter().copied().collect(), spent.iter().map(|(_, ms)| ms).sum::<f64>() + unknown)
    }

    fn alone(place: Place<&str>) -> Span<&str> {
        Span { place, to: place.line }
    }

    #[test]
    fn a_line_is_named_if_wrong_costs_could_hide_that_it_is_the_heaviest() {
        assert_eq!(named(&[(main(3), 20.0), (main(9), 100.0)], 0.0), [alone(main(3)), alone(main(9))]);
        assert_eq!(named(&[(main(3), 19.0), (main(9), 100.0)], 0.0), [alone(main(9))]);
    }

    #[test]
    fn lines_next_to_each_other_are_named_together() {
        let spent = [main(3), main(4), main(6), main(9), header(9), header(10)].map(|place| (place, 1.0));
        let spans = [Span { place: main(3), to: 6 }, alone(main(9)), Span { place: header(9), to: 10 }];
        assert_eq!(named(&spent, 0.0), spans);
        let functions = [3, 4].map(|line| Place { file: None, line, exact: false });
        assert_eq!(named(&functions.map(|place| (place, 1.0)), 0.0), functions.map(alone));
    }

    #[test]
    fn at_most_four_are_named_and_together_they_took_most_of_the_time() {
        let spent = [(main(10), 2.0), (main(20), 5.0), (main(30), 4.0), (main(40), 1.0), (main(50), 3.0)];
        let four = [10, 20, 30, 50].map(|line| alone(main(line)));
        assert_eq!(named(&spent, 13.0), four);
        assert_eq!(named(&spent, 13.1), []);
        assert_eq!(named(&[], 1.0), []);
    }
}
