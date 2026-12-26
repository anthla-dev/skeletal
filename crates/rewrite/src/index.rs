use std::fmt;
use std::marker::PhantomData;

use crate::reader::{Read, Reader};

#[derive(Debug)]
pub(crate) enum Function {}
#[derive(Debug)]
pub(crate) enum Global {}
#[derive(Debug)]
pub(crate) enum Type {}

#[derive(Debug)]
pub(crate) enum Original {}
#[derive(Debug)]
pub(crate) enum Rewritten {}

pub(crate) struct Index<Kind, State> {
    number: u32,
    of: PhantomData<fn() -> (Kind, State)>,
}

impl<Kind, State> Index<Kind, State> {
    pub(crate) const fn new(number: u32) -> Self {
        Self { number, of: PhantomData }
    }

    pub(crate) const fn number(self) -> u32 {
        self.number
    }

    pub(crate) fn defined_after(self, imported: u32) -> Option<usize> {
        self.number.checked_sub(imported).map(|at| at as usize)
    }
}

impl<Kind> Index<Kind, Original> {
    pub(crate) fn read(reader: &mut Reader) -> Read<Self> {
        reader.unsigned().map(Self::new)
    }
}

impl Index<Global, Original> {
    pub(crate) const fn unmoved(self) -> Index<Global, Rewritten> {
        Index::new(self.number)
    }
}

impl Index<Type, Original> {
    pub(crate) const fn unmoved(self) -> Index<Type, Rewritten> {
        Index::new(self.number)
    }
}

impl<Kind, State> Clone for Index<Kind, State> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Kind, State> Copy for Index<Kind, State> {}

impl<Kind, State> PartialEq for Index<Kind, State> {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number
    }
}

impl<Kind, State> Eq for Index<Kind, State> {}

impl<Kind, State> fmt::Debug for Index<Kind, State> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.number)
    }
}
