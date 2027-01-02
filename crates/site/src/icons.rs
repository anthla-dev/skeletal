use std::collections::BTreeMap;
use std::path::Path;

use interface::ICONS;

use crate::files::{self, Result};

const FONT: &str = "node_modules/monaco-editor/esm/vs/base/browser/ui/codicons/codicon/codicon.ttf";
const HEADER: usize = 12;
const RECORD: usize = 16;
const SUM_IN_HEAD: usize = 8;
const FORM_OF_ENDS_IN_HEAD: usize = 50;
const SUM_OF_A_FONT: u32 = 0xB1B0_AFBA;
const EVERY_LETTER: usize = 0x3_000A;
const AS_RANGES: usize = 12;
const WITHOUT_NAMES: [u8; 4] = [0, 3, 0, 0];

type Tables = BTreeMap<[u8; 4], Vec<u8>>;

pub(crate) fn font() -> Result<Vec<u8>> {
    font_of(ICONS, &files::read(Path::new(FONT))?)
        .ok_or_else(|| format!("{FONT} isn’t what crates/site expects, or lacks one of the page’s icons").into())
}

fn part(data: &[u8], at: usize, length: usize) -> Option<&[u8]> {
    data.get(at..)?.get(..length)
}

fn short(data: &[u8], at: usize) -> Option<usize> {
    data.get(at..)?.first_chunk().map(|bytes| u16::from_be_bytes(*bytes).into())
}

fn long(data: &[u8], at: usize) -> Option<usize> {
    data.get(at..)?.first_chunk().map(|bytes| u32::from_be_bytes(*bytes) as usize)
}

fn longs(numbers: &[usize]) -> Option<Vec<u8>> {
    let numbers = numbers.iter().map(|number| Some(u32::try_from(*number).ok()?.to_be_bytes()));
    Some(numbers.collect::<Option<Vec<_>>>()?.concat())
}

fn sum(data: &[u8]) -> u32 {
    data.as_chunks().0.iter().map(|bytes| u32::from_be_bytes(*bytes)).fold(0, u32::wrapping_add)
}

fn read(font: &[u8]) -> Option<Tables> {
    let records = part(font, HEADER, short(font, 4)? * RECORD)?.as_chunks::<RECORD>().0;
    let table = |record: &[u8; RECORD]| {
        let contents = part(font, long(record, 8)?, long(record, 12)?)?;
        Some((*record.first_chunk()?, contents.to_vec()))
    };
    records.iter().map(table).collect()
}

fn write(header: &[u8], tables: &Tables) -> Option<Vec<u8>> {
    let (mut records, mut contents, mut head) = (header.to_vec(), Vec::new(), 0);
    let start = HEADER + RECORD * tables.len();
    for (name, table) in tables {
        let at = contents.len();
        if name == b"head" {
            head = start + at;
        }
        contents.extend(table);
        contents.resize(contents.len().next_multiple_of(4), 0);
        records.extend(name);
        records.extend(longs(&[sum(contents.get(at..)?) as usize, start + at, table.len()])?);
    }
    let mut font = [records, contents].concat();
    let missing = SUM_OF_A_FONT.wrapping_sub(sum(&font));
    *font.get_mut(head + SUM_IN_HEAD..)?.first_chunk_mut()? = missing.to_be_bytes();
    Some(font)
}

fn glyph(letters: &[u8], letter: usize) -> Option<usize> {
    let maps = part(letters, 4, short(letters, 2)? * 8)?.as_chunks::<8>().0;
    let map =
        maps.iter().filter_map(|map| letters.get(long(map, 4)?..)).find(|map| short(map, 0) == Some(AS_RANGES))?;
    let ranges = part(map, 16, long(map, 12)? * 12)?.as_chunks::<12>().0;
    ranges.iter().find_map(|range| {
        let (first, last) = (long(range, 0)?, long(range, 4)?);
        if (first..=last).contains(&letter) { Some(long(range, 8)? + letter - first) } else { None }
    })
}

fn ends(tables: &Tables) -> Option<Vec<usize>> {
    let ends = tables.get(b"loca")?;
    Some(if short(tables.get(b"head")?, FORM_OF_ENDS_IN_HEAD)? == 0 {
        ends.as_chunks().0.iter().map(|end| usize::from(u16::from_be_bytes(*end)) * 2).collect()
    } else {
        ends.as_chunks().0.iter().map(|end| u32::from_be_bytes(*end) as usize).collect()
    })
}

fn font_of(icons: &str, font: &[u8]) -> Option<Vec<u8>> {
    let mut tables = read(font)?;
    let letters = icons.chars().map(|icon| u32::from(icon) as usize);
    let glyphs = letters.map(|letter| Some((letter, glyph(tables.get(b"cmap")?, letter)?)));
    let glyphs = glyphs.collect::<Option<BTreeMap<_, _>>>()?;

    let all_shapes = tables.get(b"glyf")?;
    let (mut shapes, mut new_ends) = (Vec::new(), vec![0]);
    for (glyph, [start, end]) in ends(&tables)?.array_windows().enumerate() {
        if glyphs.values().any(|used| *used == glyph) {
            shapes.extend(all_shapes.get(*start..*end)?);
        }
        new_ends.push(shapes.len());
    }
    let mut letters = vec![1, EVERY_LETTER, 12, AS_RANGES << 16, 16 + 12 * glyphs.len(), 0, glyphs.len()];
    letters.extend(glyphs.iter().flat_map(|(letter, glyph)| [letter, letter, glyph]));
    let names = [&WITHOUT_NAMES, part(tables.get(b"post")?, 4, 28)?].concat();

    let head = tables.get_mut(b"head")?;
    *head.get_mut(SUM_IN_HEAD..)?.first_chunk_mut()? = [0; 4];
    *head.get_mut(FORM_OF_ENDS_IN_HEAD..)?.first_chunk_mut()? = [0, 1];
    tables.extend([(*b"cmap", longs(&letters)?), (*b"glyf", shapes), (*b"loca", longs(&new_ends)?), (*b"post", names)]);
    write(part(font, 0, HEADER)?, &tables)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPES: [&[u8]; 4] = [b"", b"square", b"circle", b"star"];
    const LETTERS: [usize; 13] = [1, EVERY_LETTER, 12, AS_RANGES << 16, 40, 0, 2, 0x41, 0x42, 1, 0x43, 0x43, 3];

    fn font(has_long_ends: bool) -> Vec<u8> {
        let ends = [0, 0, 6, 12, 16];
        let short_ends = ends.map(|end: u16| (end / 2).to_be_bytes()).concat();
        let mut head = [0; 54];
        head[51] = has_long_ends.into();
        let tables = [
            (*b"cmap", longs(&LETTERS).unwrap()),
            (*b"glyf", SHAPES.concat()),
            (*b"head", head.to_vec()),
            (*b"loca", if has_long_ends { longs(&ends.map(usize::from)).unwrap() } else { short_ends }),
            (*b"post", vec![2; 90]),
        ];
        write(&[0, 1, 0, 0, 0, 5, 0, 64, 0, 2, 0, 16], &tables.into()).unwrap()
    }

    fn shown(font: &[u8], letter: char) -> Option<Vec<u8>> {
        let tables = read(font)?;
        let glyph = glyph(&tables[b"cmap"], u32::from(letter) as usize)?;
        let ends = ends(&tables)?;
        Some(tables[b"glyf"][ends[glyph]..ends[glyph + 1]].to_vec())
    }

    #[test]
    fn a_font_keeps_the_icons_of_the_page_and_nothing_else() {
        for has_long_ends in [false, true] {
            let all = font(has_long_ends);
            assert_eq!(['A', 'B', 'C'].map(|icon| shown(&all, icon).unwrap()), [&b"square"[..], b"circle", b"star"]);
            let some = font_of("CA", &all).unwrap();
            assert_eq!(
                ['A', 'B', 'C'].map(|icon| shown(&some, icon)),
                [Some(b"square".into()), None, Some(b"star".into())]
            );
            assert_eq!(read(&some).unwrap()[b"glyf"], b"squarestar");
            assert_eq!(read(&some).unwrap()[b"post"].len(), 32);
            assert_eq!([sum(&all), sum(&some)], [SUM_OF_A_FONT; 2]);
        }
    }

    #[test]
    fn a_font_that_lacks_an_icon_or_is_cut_off_is_refused() {
        let all = font(false);
        assert_eq!(font_of("AD", &all), None);
        for end in 0..all.len() - 60 {
            assert_eq!(font_of("A", &all[..end]), None, "{end}");
        }
    }
}
