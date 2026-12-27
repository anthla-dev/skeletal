#![forbid(unsafe_code)]

mod cursor;
mod entries;
mod rows;
mod sampler;
mod spans;
mod trace;

use std::collections::BTreeMap;
use std::iter::zip;

use common::files::SOURCE;
use rewrite::{Changes, Position, block_from, custom_section, trace_back};
use serde::{Deserialize, Serialize};

use entries::{Sections, Unit, read_units};
use rows::File;
use spans::heaviest;

pub use sampler::{Sampler, Sampling};
pub use spans::Span;
pub use trace::Trace;

const MOST: usize = 4;
const HERE: &str = ".";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(concrete(Name = String)))]
pub struct Place<Name> {
    #[cfg_attr(feature = "typescript", ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<Name>,
    pub line: u32,
    pub exact: bool,
}

struct Lines<'a, F> {
    units: Vec<Unit<'a>>,
    is_ours: F,
}

impl<'a, F: Fn(&str) -> bool> Lines<'a, F> {
    fn read(linked: &'a [u8], is_ours: F) -> Option<Self> {
        let section = |name| custom_section(linked, name);
        let units = read_units(Sections {
            entries: section(".debug_info")?,
            abbreviations: section(".debug_abbrev")?,
            lines: section(".debug_line")?,
            ranges: section(".debug_ranges").unwrap_or_default(),
        })?;
        Some(Self { units, is_ours })
    }

    fn at(&self, address: u32, exact: bool) -> impl Iterator<Item = Place<&'a str>> {
        let lines = self.units.iter().flat_map(move |unit| unit.lines_at(address));
        lines.filter_map(move |(File { folder, name }, line)| {
            let ours = folder.is_none_or(|folder| folder == HERE) && (self.is_ours)(name);
            ours.then(|| Place { file: Some(name).filter(|name| *name != SOURCE), line, exact })
        })
    }
}

const fn is_exact(position: Position) -> bool {
    matches!(position, Position::Byte(_))
}

pub fn crash<'a>(
    linked: &'a [u8],
    made: Changes,
    Trace(positions): &Trace,
    is_ours: impl Fn(&str) -> bool,
) -> Vec<Place<&'a str>> {
    let Some(lines) = Lines::read(linked, is_ours) else { return Vec::new() };
    let Ok(origins) = trace_back(linked, made, positions) else { return Vec::new() };
    let mut places = Vec::new();
    for (&position, origin) in zip(positions, origins) {
        let Some(address) = origin else { continue };
        for found in lines.at(address, is_exact(position)) {
            if !places.contains(&found) {
                places.push(found);
            }
        }
    }
    places.truncate(MOST);
    places
}

type Origins = BTreeMap<Position, Option<u32>>;

fn origins_of<'a>(linked: &[u8], made: Changes, traces: impl Iterator<Item = &'a Trace>) -> Option<Origins> {
    let mut origins: Origins =
        traces.flat_map(|Trace(positions)| positions).map(|&position| (position, None)).collect();
    let positions: Vec<_> = origins.keys().copied().collect();
    let addresses = trace_back(linked, made, &positions).ok()?;
    for (origin, address) in zip(origins.values_mut(), addresses) {
        *origin = address;
    }
    Some(origins)
}

pub fn hot<'a>(
    linked: &'a [u8],
    made: Changes,
    sampled: &BTreeMap<Trace, f64>,
    is_ours: impl Fn(&str) -> bool,
) -> Vec<Span<&'a str>> {
    let known = Lines::read(linked, is_ours).zip(origins_of(linked, made, sampled.keys()));
    let Some((lines, origins)) = known else { return Vec::new() };

    let mut spent = BTreeMap::new();
    for (Trace(positions), &ms) in sampled {
        let mut calls = positions.iter().filter_map(|position| Some((is_exact(*position), (*origins.get(position)?)?)));
        let Some((exact, address)) = calls.next() else { continue };
        let block = if exact { block_from(linked, address).unwrap_or_default() } else { vec![(address, 1)] };
        let whole: u32 = block.iter().map(|(_, cost)| cost).sum();
        let mut left = ms;
        for (address, cost) in block {
            let share = ms * f64::from(cost) / f64::from(whole.max(1));
            if let Some(place) = lines.at(address, exact).next() {
                *spent.entry(place).or_default() += share;
                left -= share;
            }
        }
        if let Some(caller) = calls.find_map(|(exact, address)| lines.at(address, exact).next()) {
            *spent.entry(caller).or_default() += left;
        }
    }
    heaviest(&spent, sampled.values().sum())
}
