#![allow(dead_code, unreachable_pub, clippy::indexing_slicing, clippy::panic, clippy::unwrap_used)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::time::Duration;

use pipe::{Shared, Word};
use rewrite::PAGE_BYTES;
use sandbox::{Halt, Host, Machine, Said, Sandbox};
use serde_json::Value;

pub const GUEST: usize = 1 << 17;

pub const DATA: u32 = 4096;
pub const VECTORS: u32 = 64;
pub const OUT: u32 = 16;

struct World {
    memory: RefCell<Vec<u8>>,
    now: Cell<u64>,
    globals: RefCell<BTreeMap<String, i32>>,
    said: RefCell<Vec<(Value, Vec<Vec<u8>>)>>,
}

#[derive(Clone)]
pub struct Fake(Rc<World>);

impl Fake {
    pub fn new() -> Self {
        Self(Rc::new(World {
            memory: RefCell::new(vec![0; GUEST]),
            now: Cell::new(1_000_000),
            globals: RefCell::default(),
            said: RefCell::default(),
        }))
    }

    pub fn set(&self, at: u32, bytes: &[u8]) {
        assert!(self.write_guest(at, bytes));
    }

    pub fn get(&self, at: u32, length: usize) -> Vec<u8> {
        let mut bytes = vec![0; length];
        assert!(self.read_guest(at, &mut bytes));
        bytes
    }

    pub fn number(&self, at: u32) -> u32 {
        u32::from_le_bytes(self.get(at, 4).try_into().unwrap())
    }

    pub fn long(&self, at: u32) -> u64 {
        u64::from_le_bytes(self.get(at, 8).try_into().unwrap())
    }

    pub fn vectors(&self, buffers: &[(u32, usize)]) -> u32 {
        for (number, &(at, length)) in (0..).zip(buffers) {
            self.set(VECTORS + 8 * number, &at.to_le_bytes());
            self.set(VECTORS + 8 * number + 4, &u32::try_from(length).unwrap().to_le_bytes());
        }
        u32::try_from(buffers.len()).unwrap()
    }

    pub fn now_ms(&self) -> f64 {
        Duration::from_nanos(self.0.now.get()).as_secs_f64() * 1000.0
    }

    pub fn wait_us(&self, us: u64) {
        self.sleep_ns(us * 1000);
    }

    pub fn said(&self) -> Vec<(Value, Vec<Vec<u8>>)> {
        self.0.said.take()
    }
}

impl Machine for Fake {
    fn read_guest(&self, at: u32, into: &mut [u8]) -> bool {
        let memory = self.0.memory.borrow();
        let found = memory.get(at as usize..at as usize + into.len());
        found.map(|bytes| into.copy_from_slice(bytes)).is_some()
    }

    fn write_guest(&self, at: u32, from: &[u8]) -> bool {
        let mut memory = self.0.memory.borrow_mut();
        memory.get_mut(at as usize..at as usize + from.len()).map(|bytes| bytes.copy_from_slice(from)).is_some()
    }

    fn wall_clock_ns(&self) -> u64 {
        1_700_000_000_000_000_000 + self.0.now.get()
    }

    fn steady_clock_ns(&self) -> u64 {
        self.0.now.get()
    }

    fn fill_random(&self, into: &mut [u8]) {
        into.fill(7);
    }

    fn sleep_ns(&self, ns: u64) {
        self.0.now.set(self.0.now.get() + ns);
    }
}

impl Host for Fake {
    fn memory_bytes(&self) -> f64 {
        f64::from(u32::try_from(self.0.memory.borrow().len()).unwrap())
    }

    fn grow_memory(&self, pages: u32) -> bool {
        let mut memory = self.0.memory.borrow_mut();
        let grown = memory.len() + (pages * PAGE_BYTES) as usize;
        memory.resize(grown, 0);
        true
    }

    fn global(&self, name: &str) -> i32 {
        self.0.globals.borrow().get(name).copied().unwrap_or(0)
    }

    fn set_global(&self, name: &str, value: i32) {
        self.0.globals.borrow_mut().insert(name.into(), value);
    }

    fn call_when_out_of_fuel(&self, table: &str) {
        self.set_global(table, 1);
    }

    fn tell(&self, said: &Said, enclosed: &[&[u8]]) {
        let enclosed = enclosed.iter().map(|bytes| bytes.to_vec()).collect();
        self.0.said.borrow_mut().push((serde_json::to_value(said).unwrap(), enclosed));
    }
}

struct Contents {
    words: Vec<AtomicU32>,
    bytes: Vec<AtomicU8>,
    reads: AtomicU32,
}

#[derive(Clone)]
pub struct Memory(Arc<Contents>);

impl Memory {
    pub fn new(size: u32) -> Self {
        let size = size as usize;
        Self(Arc::new(Contents {
            words: (0..size / 4).map(|_| AtomicU32::new(0)).collect(),
            bytes: (0..size).map(|_| AtomicU8::new(0)).collect(),
            reads: AtomicU32::new(0),
        }))
    }

    pub fn reads(&self) -> u32 {
        self.0.reads.load(Ordering::Relaxed)
    }
}

impl Shared for Memory {
    fn size(&self) -> u32 {
        u32::try_from(self.0.bytes.len()).unwrap()
    }

    fn load(&self, word: Word) -> u32 {
        self.0.words[word.index() as usize].load(Ordering::SeqCst)
    }

    fn store(&self, word: Word, value: u32) {
        self.0.words[word.index() as usize].store(value, Ordering::SeqCst);
    }

    fn add(&self, word: Word, value: u32) -> u32 {
        self.0.words[word.index() as usize].fetch_add(value, Ordering::SeqCst)
    }

    fn sleep_while(&self, _: Word, _: u32) {
        panic!("the program would wait here");
    }

    fn wake(&self, _: Word) {}

    fn read(&self, at: u32, into: &mut [u8]) {
        self.0.reads.fetch_add(1, Ordering::Relaxed);
        for (at, byte) in (at as usize..).zip(into) {
            *byte = self.0.bytes[at].load(Ordering::Relaxed);
        }
    }

    fn write(&self, at: u32, from: &[u8]) {
        for (at, byte) in (at as usize..).zip(from) {
            self.0.bytes[at].store(*byte, Ordering::Relaxed);
        }
    }
}

pub fn print(fake: &Fake, system: &mut Sandbox<Fake, Memory>, fd: u32, text: &str) -> Result<(), Halt> {
    fake.set(DATA, text.as_bytes());
    let count = fake.vectors(&[(DATA, text.len())]);
    system.fd_write(fd, VECTORS, count, OUT)
}
