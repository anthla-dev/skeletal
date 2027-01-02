use browser::stand_in::{Inside, advance, settle};
use browser::{Memory, Module, sleep};
use judge::{Checker, End, Trap, TrapKind, Verdict};
use pipe::{Reader, Recorder, Shared, Side, Writer};
use problem::Problem;
use sandbox::Said;
use services::{CaseResult, Services};
use stage::{Act, Asked, List, quick_compiler, runner, say, take};

use crate::setup::{Told, cases, judge, problem, with_checker, with_files};

const READER_WAITS_AT: u32 = 4 * 4;
const LISTEN_EVERY_MS: f64 = 1.0;

struct Speaker {
    stdin: Memory,
    hears: Reader<Memory>,
    speaks: Writer<Memory>,
    notes: Recorder<Memory>,
}

impl Speaker {
    fn new(asked: &Asked) -> Self {
        let [stdin, stdout, log] = &asked.pipes[..] else { panic!("a speaker needs three pipes") };
        Self {
            stdin: stdin.clone(),
            hears: Reader::new(stdin.clone()),
            speaks: Writer::new(stdout.clone()),
            notes: Recorder::new(log.clone(), asked.job.side.unwrap()),
        }
    }

    async fn hear(&mut self) -> String {
        self.stdin.write(READER_WAITS_AT, &1u32.to_le_bytes());
        while !self.hears.is_ready() {
            sleep(LISTEN_EVERY_MS).await;
        }
        self.stdin.write(READER_WAITS_AT, &0u32.to_le_bytes());
        let mut heard = [0; 64];
        let length = self.hears.read(&mut heard);
        String::from_utf8(heard[..length].to_vec()).unwrap()
    }

    fn say(&mut self, text: &str) {
        self.speaks.write(text.as_bytes()).unwrap();
        self.notes.note(text.as_bytes());
    }
}

fn end(inside: &Inside, act: Act) {
    say(inside, &Said::Finished);
    inside.say(act.report());
}

fn talks<F: Future<Output = Act> + 'static>(act: impl Fn(Asked, Speaker) -> F + 'static) -> List<Asked> {
    runner(move |inside, asked| {
        let speaker = Speaker::new(&asked);
        let depth = if asked.job.is_deep { "deep" } else { "plain" };
        inside.say(Module::named(&format!("{depth} copy of {}", asked.program)));
        say(&inside, &Said::Started);
        let acts = act(asked, speaker);
        async move { end(&inside, acts.await) }
    })
}

fn interactive() -> Problem {
    with_files(with_checker(problem("a"), Checker::Interactive), &[("interactor.cpp", "asks")])
}

fn play() -> CaseResult {
    judge(&Services::default(), interactive(), cases(&[("42", "")])).results().remove(0)
}

fn said(result: &CaseResult) -> Vec<(Side, String)> {
    let turns = &result.transcript.as_ref().unwrap().turns;
    turns.iter().map(|turn| (turn.from, turn.text.clone())).collect()
}

fn rejects() -> Act {
    Act { stderr: "wrong answer".into(), ..Act::ends(End::Exited(1)) }
}

fn aborts() -> Act {
    Act::ends(End::Trapped(Trap { kind: TrapKind::Abort, message: String::new() }))
}

#[test]
fn two_programs_talk_and_the_interactor_decides() {
    quick_compiler();
    let asked = talks(|asked, mut speaker| async move {
        if asked.job.side == Some(Side::Program) {
            speaker.say("? 7\n");
            assert_eq!(speaker.hear().await, ">\n");
            speaker.say("! 42\n");
            return Act::prints("? 7\n! 42\n");
        }
        assert_eq!(asked.files[0], "42\n");
        assert_eq!(speaker.hear().await, "? 7\n");
        speaker.say(">\n");
        speaker.hear().await;
        Act { stderr: "ok".into(), ..Act::default() }
    });
    let result = play();
    assert_eq!((result.outcome.verdict, result.outcome.check_message.as_deref()), (Verdict::Accepted, Some("ok")));
    assert_eq!(result.outcome.stdout.as_deref(), Some("? 7\n! 42\n"));
    let turns = [(Side::Program, "? 7\n"), (Side::Interactor, ">\n"), (Side::Program, "! 42\n")];
    assert_eq!(said(&result), turns.map(|(from, text)| (from, text.into())));
    let mut asked = take(&asked);
    asked.sort_by_key(|asked| asked.program.clone());
    assert_eq!(asked[0].job.args, [""; 0]);
    assert_eq!(asked[1].job.args, ["input.txt", "output.txt", "answer.txt"]);
}

#[test]
fn two_programs_that_wait_for_each_other_are_stopped() {
    quick_compiler();
    talks(|asked, mut speaker| async move {
        if asked.job.side == Some(Side::Program) {
            speaker.say("? 7\n");
        } else {
            speaker.hear().await;
        }
        speaker.hear().await;
        Act::default()
    });
    let result = play();
    assert_eq!(result.outcome.verdict, Verdict::IdlenessLimit);
    assert!(result.outcome.time_ms.unwrap() <= 300.0);
    assert_eq!(said(&result), [(Side::Program, "? 7\n".into())]);
}

#[test]
fn whoever_ended_first_is_to_blame() {
    quick_compiler();
    let play = |program_ms: f64, interactor_ms: f64| {
        talks(move |asked, _| async move {
            let is_program = asked.job.side == Some(Side::Program);
            sleep(if is_program { program_ms } else { interactor_ms }).await;
            if is_program { aborts() } else { rejects() }
        });
        play().outcome
    };
    assert_eq!(play(5.0, 6.0).verdict, Verdict::RuntimeError);
    let rejected = play(6.0, 5.0);
    assert_eq!((rejected.verdict, rejected.check_message.as_deref()), (Verdict::WrongAnswer, Some("wrong answer")));
}

#[test]
fn only_the_one_that_went_too_deep_gets_stacks_of_its_own() {
    quick_compiler();
    let asked = talks(|asked, _| async move {
        if asked.job.side == Some(Side::Interactor) && !asked.job.is_deep {
            return Act::ends(End::Trapped(Trap { kind: TrapKind::BrowserStack, message: String::new() }));
        }
        Act::default()
    });
    assert_eq!(play().outcome.verdict, Verdict::Accepted);
    let mut depths: Vec<_> = take(&asked).iter().map(|asked| (asked.program.clone(), asked.job.is_deep)).collect();
    depths.sort();
    assert_eq!(
        depths,
        [("a", false), ("a", false), ("asks", false), ("asks", true)].map(|(name, is)| (name.into(), is))
    );
}

#[test]
fn a_talk_stops_with_its_run() {
    quick_compiler();
    talks(|_, _| async {
        sleep(1e9).await;
        Act::default()
    });
    let (services, told) = (Services::default(), Told::default());
    let handle = services.start_run(interactive(), cases(&[("42", ""), ("43", "")]), told.listener());
    advance(1000.0);
    handle.cancel();
    settle();
    assert_eq!(told.verdicts(), [Verdict::Skipped; 2]);
}
