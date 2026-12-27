#![forbid(unsafe_code)]

mod cursor;
mod entries;
mod rows;
mod trace;

use std::iter::zip;

use common::files::SOURCE;
use rewrite::{Position, custom_section, trace_back};
use serde::Serialize;

use entries::{Sections, Unit, read_units};
use rows::File;

const MOST: usize = 4;
const HERE: &str = ".";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Place<'a> {
    #[cfg_attr(feature = "typescript", ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<&'a str>,
    pub line: u32,
    pub exact: bool,
}

fn read(linked: &[u8]) -> Option<Vec<Unit<'_>>> {
    let section = |name| custom_section(linked, name);
    read_units(Sections {
        entries: section(".debug_info")?,
        abbreviations: section(".debug_abbrev")?,
        lines: section(".debug_line")?,
        ranges: section(".debug_ranges").unwrap_or_default(),
    })
}

pub fn crash<'a>(linked: &'a [u8], is_deep: bool, stack: &str, is_ours: impl Fn(&str) -> bool) -> Vec<Place<'a>> {
    let positions = trace::positions(stack);
    let Some(units) = read(linked) else { return Vec::new() };
    let Ok(origins) = trace_back(linked, is_deep, &positions) else { return Vec::new() };
    let place = |exact: bool, (File { folder, name }, line): (File<'a>, u32)| {
        let ours = folder.is_none_or(|folder| folder == HERE) && is_ours(name);
        ours.then(|| Place { file: Some(name).filter(|name| *name != SOURCE), line, exact })
    };
    let mut places = Vec::new();
    for (position, origin) in zip(positions, origins) {
        let Some(address) = origin else { continue };
        let exact = matches!(position, Position::Byte(_));
        for found in units.iter().flat_map(|unit| unit.lines_at(address)).filter_map(|line| place(exact, line)) {
            if !places.contains(&found) {
                places.push(found);
            }
        }
    }
    places.truncate(MOST);
    places
}
