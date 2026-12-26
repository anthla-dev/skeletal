#![forbid(unsafe_code)]

mod cursor;
mod entries;
mod rows;
mod trace;

use std::collections::BTreeMap;
use std::iter::zip;

use common::files::SOURCE;
use rewrite::{Changes, Position, block_from, custom_section, trace_back};
use serde::{Deserialize, Serialize};

use entries::{Sections, Unit, read_units};
use rows::File;

const MOST: usize = 4;
const MOST_SHARES: usize = 3;
const WORTH_SAYING: u32 = 10;
const HERE: &str = ".";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Place<'a> {
    #[cfg_attr(feature = "typescript", ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<&'a str>,
    pub line: u32,
    pub exact: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Moment {
    pub ms: f64,
    pub stack: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Share<'a> {
    #[serde(flatten)]
    pub place: Place<'a>,
    pub percent: u32,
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

    fn at(&self, address: u32, exact: bool) -> impl Iterator<Item = Place<'a>> {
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

pub fn crash<'a>(linked: &'a [u8], is_deep: bool, stack: &str, is_ours: impl Fn(&str) -> bool) -> Vec<Place<'a>> {
    let positions = trace::positions(stack);
    let Some(lines) = Lines::read(linked, is_ours) else { return Vec::new() };
    let Ok(origins) = trace_back(linked, Changes { is_deep, is_sampled: false }, &positions) else { return Vec::new() };
    let mut places = Vec::new();
    for (position, origin) in zip(positions, origins) {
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

fn origins_of(linked: &[u8], made: Changes, stacks: &[Vec<Position>]) -> Option<Origins> {
    let mut origins = Origins::new();
    for &position in stacks.iter().flatten() {
        origins.insert(position, None);
    }
    let positions: Vec<_> = origins.keys().copied().collect();
    let traced = trace_back(linked, made, &positions).ok()?;
    for (origin, found) in zip(origins.values_mut(), traced) {
        *origin = found;
    }
    Some(origins)
}

pub fn hot<'a>(linked: &'a [u8], is_deep: bool, moments: &[Moment], is_ours: impl Fn(&str) -> bool) -> Vec<Share<'a>> {
    let stacks: Vec<_> = moments.iter().map(|moment| trace::positions_below_the_engine(&moment.stack)).collect();
    let made = Changes { is_deep, is_sampled: true };
    let known = Lines::read(linked, is_ours).zip(origins_of(linked, made, &stacks));
    let Some((lines, origins)) = known else { return Vec::new() };

    let mut spent = BTreeMap::new();
    let mut total = 0.0;
    for (moment, stack) in zip(moments, &stacks) {
        total += moment.ms;
        let mut calls = stack.iter().filter_map(|position| Some((is_exact(*position), (*origins.get(position)?)?)));
        let Some((exact, address)) = calls.next() else { continue };
        let block = if exact { block_from(linked, address).unwrap_or_default() } else { vec![(address, 1)] };
        let whole: u32 = block.iter().map(|(_, cost)| cost).sum();
        let mut left = moment.ms;
        for (address, cost) in block {
            let ms = moment.ms * f64::from(cost) / f64::from(whole.max(1));
            if let Some(place) = lines.at(address, exact).next() {
                *spent.entry(place).or_default() += ms;
                left -= ms;
            }
        }
        if let Some(caller) = calls.find_map(|(exact, address)| lines.at(address, exact).next()) {
            *spent.entry(caller).or_default() += left;
        }
    }
    largest(spent, total)
}

fn largest(mut spent: BTreeMap<Place, f64>, total: f64) -> Vec<Share> {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "it is between 0 and 100")]
    let percent = |ms: f64| (100.0 * ms / total).round() as u32;
    let mut shares = Vec::new();
    while shares.len() < MOST_SHARES {
        let Some((&place, &ms)) = spent.iter().max_by(|(_, one), (_, other)| one.total_cmp(other)) else { break };
        let share = Share { place, percent: percent(ms) };
        if share.percent < WORTH_SAYING {
            break;
        }
        spent.remove(&place);
        shares.push(share);
    }
    shares
}
