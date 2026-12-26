#![allow(clippy::indexing_slicing, clippy::string_slice, clippy::unwrap_used)]

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use pipe::{
    Observer, Reader, ReaderGone, Recorder, Shared, Side, TRANSCRIPT_BYTES, TURN_BYTES, TURNS_KEPT, Transcript, Word,
    Writer, open, read_transcript,
};

const HEADER: usize = 32;

struct Memory {
    bytes: Vec<AtomicU8>,
    words: Vec<AtomicU32>,
    asleep: (Mutex<()>, Condvar),
}

impl Memory {
    fn new(size: usize) -> Arc<Self> {
        Arc::new(Self {
            bytes: (0..size).map(|_| AtomicU8::new(0)).collect(),
            words: (0..size / 4).map(|_| AtomicU32::new(0)).collect(),
            asleep: (Mutex::new(()), Condvar::new()),
        })
    }

    fn pipe(capacity: usize) -> Arc<Self> {
        Self::new(HEADER + capacity)
    }

    fn word(&self, word: Word) -> &AtomicU32 {
        &self.words[word.index() as usize]
    }
}

impl Shared for Memory {
    fn size(&self) -> u32 {
        u32::try_from(self.bytes.len()).unwrap()
    }

    fn load(&self, word: Word) -> u32 {
        self.word(word).load(Ordering::SeqCst)
    }

    fn store(&self, word: Word, value: u32) {
        self.word(word).store(value, Ordering::SeqCst);
    }

    fn add(&self, word: Word, value: u32) -> u32 {
        self.word(word).fetch_add(value, Ordering::SeqCst)
    }

    fn sleep_while(&self, word: Word, value: u32) {
        let (lock, woken) = &self.asleep;
        let guard = lock.lock().unwrap();
        drop(woken.wait_while(guard, |()| self.load(word) == value).unwrap());
    }

    fn wake(&self, _: Word) {
        let (lock, woken) = &self.asleep;
        drop(lock.lock().unwrap());
        woken.notify_all();
    }

    fn read(&self, at: u32, into: &mut [u8]) {
        for (at, byte) in (at as usize..).zip(into) {
            *byte = self.bytes[at].load(Ordering::Relaxed);
        }
    }

    fn write(&self, at: u32, from: &[u8]) {
        for (at, byte) in (at as usize..).zip(from) {
            self.bytes[at].store(*byte, Ordering::Relaxed);
        }
    }
}

fn next<S: Shared>(reader: &mut Reader<S>, most: usize) -> String {
    let mut into = vec![0; most];
    let count = reader.read(&mut into);
    String::from_utf8(into[..count].to_vec()).unwrap()
}

#[test]
fn bytes_come_out_in_order_and_at_most_as_many_as_asked_for() {
    let memory = Memory::pipe(16);
    let (mut writer, mut reader) = open(&*memory, &*memory);
    writer.write(b"hello ").unwrap();
    writer.write(b"world").unwrap();
    assert_eq!(next(&mut reader, 4), "hell");
    assert!(reader.is_ready());
    assert_eq!(next(&mut reader, 100), "o world");
    assert!(!reader.is_ready());
    writer.write(b"42\n").unwrap();
    writer.close();
    assert_eq!([next(&mut reader, 16), next(&mut reader, 16), next(&mut reader, 16)], ["42\n", "", ""]);
}

#[test]
fn it_wraps_around_the_end_of_its_buffer() {
    let memory = Memory::pipe(8);
    let (mut writer, mut reader) = open(&*memory, &*memory);
    let (mut sent, mut got) = (String::new(), String::new());
    for i in 0..50 {
        let part = format!("{}{}", i % 10, &"abcdef"[..i % 6]);
        writer.write(part.as_bytes()).unwrap();
        sent += &part;
        got += &next(&mut reader, 8);
    }
    assert_eq!(got, sent);
}

#[test]
fn nothing_can_be_written_once_the_reader_has_gone_even_if_the_page_says_so() {
    let memory = Memory::pipe(16);
    let (mut writer, reader) = open(&*memory, &*memory);
    reader.close();
    assert_eq!(writer.write(b"x"), Err(ReaderGone));
    let memory = Memory::pipe(16);
    Observer::new(&*memory).close_reader();
    assert_eq!(Writer::new(&*memory).write(b"x"), Err(ReaderGone));
    Observer::new(&*memory).close_writer();
    assert_eq!(next(&mut Reader::new(&*memory), 4), "");
}

#[test]
fn a_million_bytes_cross_between_two_threads() {
    let memory = Memory::pipe(1024);
    let (mut writer, mut reader) = open(memory.clone(), memory);
    let all: Vec<u8> = (0..1_000_000_u32).map(|n| (n % 251) as u8).collect();
    let sent = all.clone();
    let program = thread::spawn(move || {
        for part in sent.chunks(777) {
            writer.write(part).unwrap();
        }
        writer.close();
    });
    let mut got = Vec::new();
    let mut part = [0; 1000];
    loop {
        match reader.read(&mut part) {
            0 => break,
            count => got.extend_from_slice(&part[..count]),
        }
    }
    program.join().unwrap();
    assert_eq!(got.len(), all.len());
    assert!(got == all);
}

struct Talk {
    log: Arc<Memory>,
}

impl Talk {
    fn new() -> Self {
        Self { log: Memory::new(TRANSCRIPT_BYTES as usize) }
    }

    fn sides(&self) -> (Recorder<&Memory>, Recorder<&Memory>) {
        (Recorder::new(&*self.log, Side::Program), Recorder::new(&*self.log, Side::Interactor))
    }

    fn read(&self) -> Transcript {
        read_transcript(&&*self.log)
    }

    fn said(&self) -> Vec<(Side, String)> {
        self.read().turns.into_iter().map(|turn| (turn.from, turn.text)).collect()
    }
}

#[test]
fn a_transcript_is_empty_when_nothing_was_printed() {
    let talk = Talk::new();
    talk.sides().0.note(b"");
    assert_eq!(talk.read(), Transcript { turns: vec![], earlier: 0 });
}

#[test]
fn it_keeps_the_order_and_joins_what_one_prints_without_being_interrupted() {
    let talk = Talk::new();
    let (mut program, mut interactor) = talk.sides();
    interactor.note(b"10\n");
    program.note(b"? ");
    program.note(b"5\n");
    interactor.note(b">\n");
    program.note(b"! 7\n");
    program.note(b"bye\n");
    let said = [
        (Side::Interactor, "10\n"),
        (Side::Program, "? 5\n"),
        (Side::Interactor, ">\n"),
        (Side::Program, "! 7\nbye\n"),
    ];
    assert_eq!(talk.said(), said.map(|(side, text)| (side, text.to_string())));
}

#[test]
fn it_keeps_the_start_of_a_long_message_and_how_long_it_was() {
    let talk = Talk::new();
    let (mut program, mut interactor) = talk.sides();
    interactor.note("7 ".repeat(TURN_BYTES as usize).as_bytes());
    interactor.note(b"and more\n");
    program.note(b"ok\n");
    let turns = talk.read().turns;
    assert_eq!(
        (turns[0].bytes, turns[0].text.as_str()),
        (2 * TURN_BYTES + 9, "7 ".repeat(TURN_BYTES as usize / 2).as_str())
    );
    assert_eq!((turns[1].bytes, turns[1].text.as_str()), (3, "ok\n"));
}

#[test]
fn it_keeps_the_last_messages_of_a_long_talk_without_gaps() {
    let talk = Talk::new();
    let (mut program, mut interactor) = talk.sides();
    let rounds = 3 * TURNS_KEPT + 17;
    for round in 0..rounds {
        program.note(format!("? {round}\n").as_bytes());
        interactor.note(format!("{round}\n").as_bytes());
    }
    let Transcript { turns, earlier } = talk.read();
    assert_eq!((turns.len(), earlier), (2 * TURNS_KEPT as usize, 2 * rounds - 2 * TURNS_KEPT));
    let first = rounds - TURNS_KEPT;
    assert_eq!([&turns[0].text, &turns[1].text], [&format!("? {first}\n"), &format!("{first}\n")]);
    assert_eq!(turns.last().unwrap().text, format!("{}\n", rounds - 1));
    program.note("!".repeat(3 * TURN_BYTES as usize).as_bytes());
    let later = talk.read();
    assert_eq!(later.earlier, earlier + 1);
    assert_eq!(later.turns[..later.turns.len() - 1], turns[1..]);
}

#[test]
fn bytes_that_are_not_text_are_shown_as_such() {
    let talk = Talk::new();
    talk.sides().0.note(format!("{}é", "a".repeat(TURN_BYTES as usize - 1)).as_bytes());
    assert_eq!(talk.said()[0].1, format!("{}\u{FFFD}", "a".repeat(TURN_BYTES as usize - 1)));
}
