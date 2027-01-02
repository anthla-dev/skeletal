use std::future::pending;
use std::rc::Rc;

use browser::{Memory, News, alongside, sleep, switches_stacks};
use futures_util::future::join;
use pipe::{PIPE_BYTES, Side, TRANSCRIPT_BYTES, Transcript, Watcher, read_transcript};

use super::pool::Runs;
use super::program::{Errand, Pipes, Program, Ran};

const LOOK_EVERY_MS: f64 = 100.0;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Speaker<'a> {
    pub(crate) program: &'a Program,
    pub(crate) errand: &'a Errand,
}

#[derive(Debug, Clone)]
pub(crate) struct Talk {
    pub(crate) program: Ran,
    pub(crate) interactor: Ran,
    pub(crate) transcript: Transcript,
}

impl Runs {
    async fn talk_once(&self, speakers: [Speaker<'_>; 2], are_deep: [bool; 2], kill_after_ms: f64) -> Talk {
        let [to_interactor, to_program] = [PIPE_BYTES; 2].map(Memory::shared);
        let log = Memory::shared(TRANSCRIPT_BYTES);
        let are_stuck = Rc::new(News::default());
        let mut said_until_stopped = None;
        let watches = async {
            let mut watcher = Watcher::new(&to_interactor, &to_program);
            loop {
                sleep(LOOK_EVERY_MS).await;
                if watcher.finds_them_stuck() {
                    break;
                }
            }
            said_until_stopped = Some(read_transcript(&log));
            are_stuck.tell();
            pending().await
        };
        let speaks = |side, stdin: &Memory, stdout: &Memory| {
            let (Speaker { program, errand }, is_deep) = match (side, speakers, are_deep) {
                (Side::Program, [speaker, _], [is_deep, _]) | (Side::Interactor, [_, speaker], [_, is_deep]) => {
                    (speaker, is_deep)
                }
            };
            let (stdin, stdout, log, are_stuck) = (stdin.clone(), stdout.clone(), log.clone(), Rc::clone(&are_stuck));
            let pipes = Pipes { stdin, stdout, log, side, are_stuck };
            let copy = if is_deep { &program.deep } else { &program.plain };
            async move { self.once(program, copy, errand, Some(&pipes), kill_after_ms).await }
        };
        let both = join(
            speaks(Side::Program, &to_program, &to_interactor),
            speaks(Side::Interactor, &to_interactor, &to_program),
        );
        let (program, interactor) = alongside(watches, both).await;
        let transcript = said_until_stopped.unwrap_or_else(|| read_transcript(&log));
        Talk { program, interactor, transcript }
    }

    pub(crate) async fn talk(&self, speakers: [Speaker<'_>; 2], kill_after_ms: f64) -> Talk {
        let mut are_deep = [false; 2];
        loop {
            let talk = self.talk_once(speakers, are_deep, kill_after_ms).await;
            let [program_is_deep, interactor_is_deep] = are_deep;
            let goes_deeper = |ran: &Ran| ran.has_overflowed() && switches_stacks();
            let deeper =
                [program_is_deep || goes_deeper(&talk.program), interactor_is_deep || goes_deeper(&talk.interactor)];
            if deeper == are_deep {
                return talk;
            }
            are_deep = deeper;
        }
    }
}
