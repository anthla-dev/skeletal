#![forbid(unsafe_code)]

mod ring;
mod shared;
mod transcript;

pub use ring::{Observer, PIPE_BYTES, Reader, ReaderGone, Watcher, Writer, open};
pub use shared::{Shared, Word};
pub use transcript::{
    Recorder, Side, TRANSCRIPT_BYTES, TURN_BYTES, TURNS_KEPT, Transcript, Turn, read as read_transcript,
};
