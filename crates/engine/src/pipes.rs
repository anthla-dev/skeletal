use std::cell::RefCell;
use std::collections::BTreeMap;

use pipe::{Observer, Watcher, read_transcript};

use crate::door::reply_json;
use crate::page::SharedMemory;

thread_local! {
    static WATCHED: RefCell<BTreeMap<u32, Watcher<SharedMemory>>> = const { RefCell::new(BTreeMap::new()) };
}

#[unsafe(export_name = "closeWriter")]
extern "C" fn close_writer(pipe: u32) {
    Observer::new(SharedMemory(pipe)).close_writer();
}

#[unsafe(export_name = "closeReader")]
extern "C" fn close_reader(pipe: u32) {
    Observer::new(SharedMemory(pipe)).close_reader();
}

#[unsafe(export_name = "watchPipes")]
extern "C" fn watch_pipes(to_interactor: u32, to_program: u32) {
    let watcher = Watcher::new(SharedMemory(to_interactor), SharedMemory(to_program));
    WATCHED.with_borrow_mut(|watched| watched.insert(to_interactor, watcher));
}

#[unsafe(export_name = "areStuck")]
extern "C" fn are_stuck(to_interactor: u32) -> bool {
    WATCHED.with_borrow_mut(|watched| watched.get_mut(&to_interactor).is_some_and(Watcher::finds_them_stuck))
}

#[unsafe(export_name = "stopWatching")]
extern "C" fn stop_watching(to_interactor: u32) {
    WATCHED.with_borrow_mut(|watched| watched.remove(&to_interactor));
}

#[unsafe(export_name = "readTranscript")]
extern "C" fn read_transcript_json(log: u32) -> i32 {
    reply_json(&read_transcript(&SharedMemory(log)))
}
