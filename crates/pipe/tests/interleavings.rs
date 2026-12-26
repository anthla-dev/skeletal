#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use loom::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use loom::sync::{Arc, Condvar, Mutex};
use loom::thread;
use pipe::{Reader, Recorder, Shared, Side, TURNS_KEPT, Watcher, Word, Writer, read_transcript};

struct Memory {
    words: Vec<AtomicU32>,
    bytes: Vec<AtomicU8>,
    asleep: (Mutex<()>, Condvar),
}

impl Memory {
    fn new(words: usize, bytes: usize) -> Arc<Self> {
        Arc::new(Self {
            words: (0..words).map(|_| AtomicU32::new(0)).collect(),
            bytes: (0..bytes).map(|_| AtomicU8::new(0)).collect(),
            asleep: (Mutex::new(()), Condvar::new()),
        })
    }

    fn pipe(capacity: usize) -> Arc<Self> {
        Self::new(8, capacity)
    }

    fn word(&self, word: Word) -> &AtomicU32 {
        &self.words[word.index() as usize]
    }

    fn part(&self, at: u32, length: usize) -> &[AtomicU8] {
        let start = at as usize - self.words.len() * 4;
        self.bytes.get(start..start + length).unwrap_or_default()
    }
}

#[derive(Clone)]
struct Handle(Arc<Memory>);

impl Shared for Handle {
    fn size(&self) -> u32 {
        u32::try_from(self.0.words.len() * 4 + self.0.bytes.len()).unwrap()
    }

    fn load(&self, word: Word) -> u32 {
        self.0.word(word).load(Ordering::SeqCst)
    }

    fn store(&self, word: Word, value: u32) {
        self.0.word(word).store(value, Ordering::SeqCst);
    }

    fn add(&self, word: Word, value: u32) -> u32 {
        self.0.word(word).fetch_add(value, Ordering::SeqCst)
    }

    fn sleep_while(&self, word: Word, value: u32) {
        let (lock, woken) = &self.0.asleep;
        let guard = lock.lock().unwrap();
        if self.load(word) == value {
            drop(woken.wait(guard).unwrap());
        }
    }

    fn wake(&self, _: Word) {
        let (lock, woken) = &self.0.asleep;
        drop(lock.lock().unwrap());
        woken.notify_all();
    }

    fn read(&self, at: u32, into: &mut [u8]) {
        let length = into.len();
        for (byte, shared) in into.iter_mut().zip(self.0.part(at, length)) {
            *byte = shared.load(Ordering::Relaxed);
        }
    }

    fn write(&self, at: u32, from: &[u8]) {
        for (byte, shared) in from.iter().zip(self.0.part(at, from.len())) {
            shared.store(*byte, Ordering::Relaxed);
        }
    }
}

fn everything<S: Shared>(reader: &mut Reader<S>, at_once: usize) -> Vec<u8> {
    let mut all = Vec::new();
    let mut part = vec![0; at_once];
    loop {
        match reader.read(&mut part) {
            0 => return all,
            count => all.extend_from_slice(&part[..count]),
        }
    }
}

fn with_interruptions(most: usize, test: impl Fn() + Send + Sync + 'static) {
    let mut model = loom::model::Builder::new();
    model.preemption_bound = Some(most);
    model.check(test);
}

fn every_interleaving(test: impl Fn() + Send + Sync + 'static) {
    with_interruptions(3, test);
}

#[test]
fn everything_written_before_the_end_is_read_before_the_end() {
    every_interleaving(|| {
        let memory = Handle(Memory::pipe(4));
        let (mut writer, mut reader) = (Writer::new(memory.clone()), Reader::new(memory));
        let program = thread::spawn(move || {
            writer.write(b"!4").unwrap();
            writer.write(b"2").unwrap();
            writer.close();
        });
        assert_eq!(everything(&mut reader, 4), b"!42");
        program.join().unwrap();
    });
}

#[test]
fn a_full_pipe_holds_its_writer_back_and_loses_nothing() {
    every_interleaving(|| {
        let memory = Handle(Memory::pipe(2));
        let (mut writer, mut reader) = (Writer::new(memory.clone()), Reader::new(memory));
        let program = thread::spawn(move || {
            writer.write(b"abcde").unwrap();
            writer.close();
        });
        assert_eq!(everything(&mut reader, 2), b"abcde");
        program.join().unwrap();
    });
}

#[test]
fn a_writer_never_waits_for_a_reader_that_has_left() {
    every_interleaving(|| {
        let memory = Handle(Memory::pipe(2));
        let (mut writer, mut reader) = (Writer::new(memory.clone()), Reader::new(memory));
        let interactor = thread::spawn(move || {
            reader.read(&mut [0; 1]);
            reader.close();
        });
        assert!(writer.write(b"abcd").is_err());
        interactor.join().unwrap();
    });
}

#[test]
fn a_question_and_its_answer_cross_without_a_deadlock() {
    every_interleaving(|| {
        let (there, back) = (Handle(Memory::pipe(2)), Handle(Memory::pipe(2)));
        let (mut asks, mut hears) = (Writer::new(there.clone()), Reader::new(there));
        let (mut answers, mut learns) = (Writer::new(back.clone()), Reader::new(back));
        let interactor = thread::spawn(move || {
            let mut question = [0; 1];
            assert_eq!(hears.read(&mut question), 1);
            answers.write(&[question[0] + 1]).unwrap();
            answers.close();
        });
        asks.write(&[7]).unwrap();
        assert_eq!(everything(&mut learns, 1), [8]);
        interactor.join().unwrap();
    });
}

#[test]
fn an_answer_is_never_noted_before_its_question() {
    every_interleaving(|| {
        let pipe = Handle(Memory::pipe(2));
        let log = Handle(Memory::new(3 + 4 * TURNS_KEPT as usize, 0));
        let (mut writer, mut reader) = (Writer::new(pipe.clone()), Reader::new(pipe));
        let mut asked = Recorder::new(log.clone(), Side::Program);
        let mut answered = Recorder::new(log.clone(), Side::Interactor);
        let program = thread::spawn(move || {
            asked.note(b"?");
            writer.write(b"?").unwrap();
        });
        reader.read(&mut [0; 1]);
        answered.note(b"!!");
        program.join().unwrap();
        let said: Vec<_> = read_transcript(&log).turns.iter().map(|turn| (turn.from, turn.bytes)).collect();
        assert_eq!(said, [(Side::Program, 1), (Side::Interactor, 2)]);
    });
}

#[test]
fn nobody_is_called_stuck_while_the_other_can_still_answer() {
    with_interruptions(2, || {
        let (there, back) = (Handle(Memory::pipe(2)), Handle(Memory::pipe(2)));
        let mut watcher = Watcher::new(there.clone(), back.clone());
        let (mut asks, mut hears) = (Writer::new(there.clone()), Reader::new(there));
        let (mut answers, mut learns) = (Writer::new(back.clone()), Reader::new(back));
        let interactor = thread::spawn(move || {
            let mut question = [0; 1];
            hears.read(&mut question);
            answers.write(&question).unwrap();
        });
        let program = thread::spawn(move || {
            asks.write(b"?").unwrap();
            learns.read(&mut [0; 1]);
        });
        assert!(!watcher.finds_them_stuck());
        assert!(!watcher.finds_them_stuck());
        program.join().unwrap();
        interactor.join().unwrap();
    });
}
