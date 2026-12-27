use crate::code::{Emit, length};
use crate::instructions::skip_value_type;
use crate::reader::{Malformed, Read, Reader};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Id {
    Custom = 0,
    Type = 1,
    Import = 2,
    Function = 3,
    Global = 6,
    Export = 7,
    Start = 8,
    Element = 9,
    Code = 10,
}

const HEADER: &[u8] = b"\0asm\x01\0\0\0";
const ORDER: [u8; 13] = [1, 2, 3, 4, 5, 13, 6, 7, 8, 9, 12, 10, 11];

fn place(id: u8) -> usize {
    ORDER.iter().position(|&known| known == id).unwrap_or(ORDER.len())
}

#[derive(Debug)]
struct Section<'a> {
    id: u8,
    start: usize,
    payload: &'a [u8],
}

#[derive(Debug)]
pub(crate) struct Module<'a> {
    sections: Vec<Section<'a>>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Imported {
    pub(crate) functions: u32,
    pub(crate) globals: u32,
}

impl<'a> Module<'a> {
    pub(crate) fn read(bytes: &'a [u8]) -> Read<Self> {
        let mut reader = Reader::new(bytes.strip_prefix(HEADER).ok_or(Malformed::NotAModule)?);
        let mut sections = Vec::new();
        while !reader.is_done() {
            let id = reader.byte()?;
            let payload = reader.sized()?;
            sections.push(Section { id, start: HEADER.len() + reader.position() - payload.len(), payload });
        }
        Ok(Self { sections })
    }

    pub(crate) fn without_custom_sections(mut self) -> Self {
        self.sections.retain(|section| section.id != Id::Custom as u8);
        self
    }

    pub(crate) fn find(&self, id: Id) -> Option<Reader<'a>> {
        self.sections.iter().find(|section| section.id == id as u8).map(|section| Reader::new(section.payload))
    }

    pub(crate) fn start_of(&self, id: Id) -> Option<usize> {
        self.sections.iter().find(|section| section.id == id as u8).map(|section| section.start)
    }

    pub(crate) fn custom(&self, wanted: &[u8]) -> Option<&'a [u8]> {
        self.sections.iter().filter(|section| section.id == Id::Custom as u8).find_map(|section| {
            let mut reader = Reader::new(section.payload);
            (reader.sized().ok()? == wanted).then(|| reader.rest())
        })
    }

    pub(crate) fn section(&self, id: Id) -> Read<Reader<'a>> {
        self.find(id).ok_or(Malformed::Unsupported("module without this section"))
    }

    pub(crate) fn items(&self, id: Id) -> Read<(u32, Reader<'a>)> {
        let Some(mut reader) = self.find(id) else { return Ok((0, Reader::new(&[]))) };
        Ok((reader.unsigned()?, reader))
    }

    pub(crate) fn imported(&self) -> Read<Imported> {
        let mut imported = Imported::default();
        let Some(mut reader) = self.find(Id::Import) else { return Ok(imported) };
        for _ in 0..reader.unsigned()? {
            reader.sized()?;
            reader.sized()?;
            match reader.byte()? {
                0 => {
                    reader.skip_number()?;
                    imported.functions += 1;
                }
                1 => {
                    skip_value_type(&mut reader)?;
                    skip_limits(&mut reader)?;
                }
                2 => skip_limits(&mut reader)?,
                3 => {
                    skip_value_type(&mut reader)?;
                    reader.byte()?;
                    imported.globals += 1;
                }
                4 => {
                    reader.byte()?;
                    reader.skip_number()?;
                }
                _ => return Err(Malformed::Unsupported("import")),
            }
        }
        Ok(imported)
    }

    pub(crate) fn with(&self, replaced: &[(Id, Vec<u8>)]) -> Vec<u8> {
        let mut sections: Vec<_> = self.sections.iter().map(|&Section { id, payload, .. }| (id, payload)).collect();
        for (id, payload) in replaced {
            let id = *id as u8;
            if let Some((_, old)) = sections.iter_mut().find(|(known, _)| *known == id) {
                *old = payload;
            } else {
                let later = |&(known, _): &(u8, &[u8])| known != Id::Custom as u8 && place(known) > place(id);
                let at = sections.iter().position(later).unwrap_or(sections.len());
                sections.insert(at, (id, payload));
            }
        }
        let size: usize = sections.iter().map(|(_, payload)| payload.len() + 6).sum();
        let mut module = Vec::with_capacity(HEADER.len() + size);
        module.extend_from_slice(HEADER);
        for (id, payload) in sections {
            module.push(id);
            module.sized(payload);
        }
        module
    }
}

fn skip_limits(reader: &mut Reader) -> Read<()> {
    const HAS_MOST: u32 = 1;
    const HAS_PAGE_SIZE: u32 = 8;
    let flags = reader.unsigned()?;
    reader.skip_number()?;
    for flag in [HAS_MOST, HAS_PAGE_SIZE] {
        if flags & flag != 0 {
            reader.skip_number()?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Body<'a> {
    pub(crate) start: usize,
    pub(crate) bytes: &'a [u8],
    pub(crate) locals: u32,
    pub(crate) code: usize,
}

impl<'a> Body<'a> {
    pub(crate) fn read(reader: &mut Reader<'a>) -> Read<Self> {
        let bytes = reader.sized()?;
        let start = reader.position() - bytes.len();
        let mut inside = Reader::new(bytes);
        let mut locals = 0_u32;
        for _ in 0..inside.unsigned()? {
            locals = locals.checked_add(inside.unsigned()?).ok_or(Malformed::NumberTooLarge)?;
            skip_value_type(&mut inside)?;
        }
        Ok(Self { start, bytes, locals, code: inside.position() })
    }

    pub(crate) fn instructions(&self) -> Read<Reader<'a>> {
        let mut reader = Reader::new(self.bytes);
        reader.take(self.code)?;
        Ok(reader)
    }
}

pub(crate) fn vector<T>(items: &[T], mut write: impl FnMut(&mut Vec<u8>, &T)) -> Vec<u8> {
    let mut out = Vec::new();
    out.unsigned(length(items));
    for item in items {
        write(&mut out, item);
    }
    out
}
