use std::borrow::Cow;
use std::mem;

use crate::deep::{STACK_BYTES, deepen_and_follow};
use crate::module::{Body, Id, Module};
use crate::patch::Patch;
use crate::protect::{protect, protect_and_follow};
use crate::reader::{Malformed, Read};
use crate::sample::{sample, sample_and_follow};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Position {
    Byte(u32),
    Function(u32),
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Followed {
    wanted: Vec<Option<usize>>,
    origins: Vec<Option<usize>>,
}

impl Followed {
    fn new(wanted: Vec<Option<usize>>) -> Self {
        Self { origins: vec![None; wanted.len()], wanted }
    }

    pub(crate) fn body(&mut self, patch: &Patch, from: usize, written: &[u8]) {
        let start = written.len() - patch.size();
        for (wanted, origin) in self.wanted.iter().zip(&mut self.origins) {
            if let Some(at) = wanted.and_then(|wanted| wanted.checked_sub(start)).filter(|&at| at < patch.size()) {
                *origin = Some(from + patch.origin(at));
            }
        }
    }
}

fn in_code(module: &[u8], positions: &[Position]) -> Read<Vec<Option<usize>>> {
    let module = Module::read(module)?;
    let imported = module.imported()?.functions;
    let start = module.start_of(Id::Code).ok_or(Malformed::EndsEarly)?;
    let bodies = module.section(Id::Code)?.list(|reader| Body::read(reader).map(|body| body.start))?;
    let offset = |position: &Position| match *position {
        Position::Byte(at) => (at as usize).checked_sub(start),
        Position::Function(number) => bodies.get(number.checked_sub(imported)? as usize).copied(),
    };
    Ok(positions.iter().map(offset).collect())
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Changes {
    pub is_sampled: bool,
    pub is_deep: bool,
}

type Change = fn(&[u8], &mut Followed) -> Read<Vec<u8>>;

fn go_deep(module: &[u8], followed: &mut Followed) -> Read<Vec<u8>> {
    deepen_and_follow(module, STACK_BYTES, followed)?.ok_or(Malformed::EndsEarly)
}

pub fn trace_back(linked: &[u8], made: Changes, positions: &[Position]) -> Result<Vec<Option<u32>>, Malformed> {
    let mut module = Cow::Borrowed(linked);
    let mut changes = Vec::new();
    if made.is_sampled {
        let sampled = sample(&module)?;
        changes.push((mem::replace(&mut module, sampled.into()), sample_and_follow as Change));
    }
    if let Ok(protected) = protect(&module) {
        changes.push((mem::replace(&mut module, protected.into()), protect_and_follow));
    }
    if made.is_deep {
        let deep = go_deep(&module, &mut Followed::default())?;
        changes.push((mem::replace(&mut module, deep.into()), go_deep));
    }
    let mut places = in_code(&module, positions)?;
    for (before, change) in changes.iter().rev() {
        let mut followed = Followed::new(places);
        change(before, &mut followed)?;
        places = followed.origins;
    }
    Ok(places.into_iter().map(|place| u32::try_from(place?).ok()).collect())
}

pub fn custom_section<'a>(module: &'a [u8], name: &str) -> Option<&'a [u8]> {
    Module::read(module).ok()?.custom(name.as_bytes())
}
