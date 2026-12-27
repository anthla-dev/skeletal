use crate::deep::{STACK_BYTES, deepen, deepen_and_follow};
use crate::module::{Body, Id, Module};
use crate::patch::Patch;
use crate::protect::{protect, protect_and_follow};
use crate::reader::{Malformed, Read};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

fn through_the_copy(protected: &[u8], positions: &[Position]) -> Read<Vec<Option<usize>>> {
    let deep = deepen(protected, STACK_BYTES)?.ok_or(Malformed::EndsEarly)?;
    let mut followed = Followed::new(in_code(&deep, positions)?);
    deepen_and_follow(protected, STACK_BYTES, &mut followed)?;
    Ok(followed.origins)
}

pub fn trace_back(linked: &[u8], is_deep: bool, positions: &[Position]) -> Result<Vec<Option<u32>>, Malformed> {
    let protected = protect(linked);
    let ran = protected.as_deref().unwrap_or(linked);
    let mut places = if is_deep { through_the_copy(ran, positions) } else { in_code(ran, positions) }?;
    if protected.is_ok() {
        let mut followed = Followed::new(places);
        protect_and_follow(linked, &mut followed)?;
        places = followed.origins;
    }
    Ok(places.into_iter().map(|place| u32::try_from(place?).ok()).collect())
}

pub fn custom_section<'a>(module: &'a [u8], name: &str) -> Option<&'a [u8]> {
    Module::read(module).ok()?.custom(name.as_bytes())
}
