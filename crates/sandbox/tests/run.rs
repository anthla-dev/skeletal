#![allow(clippy::unwrap_used)]

mod support;

use judge::Checker;
use locate::{Sampling, Trace};
use pipe::{PIPE_BYTES, Reader, Side, TRANSCRIPT_BYTES, read_transcript};
use rewrite::{FUEL, MOST_STACKS, OVERFLOW_FLAG, PAGE_BYTES, SAMPLER, UNMAPPED};
use sandbox::{Contents, Errno, Halt, Host, Job, Run, Thrown};
use serde_json::{Value, json};
use support::{DATA, Fake, Memory, print};

fn job() -> Job {
    Job {
        args: Vec::new(),
        file_names: Vec::new(),
        output_limit: 1000,
        keep_stdout: 1000,
        has_expected: false,
        checker: Checker::Tokens,
        eps: 1e-6,
        side: None,
        sources: vec!["main.cpp".into()],
        is_deep: false,
        will_go_deeper: false,
        sampling: None,
    }
}

struct Opened {
    fake: Fake,
    linked: Memory,
    run: Run<Fake, Memory>,
}

fn open(job: Job, contents: Contents) -> Opened {
    let (fake, linked) = (Fake::new(), Memory::new(64));
    let run = Run::open(fake.clone(), |_| linked.clone(), job, contents);
    Opened { fake, linked, run }
}

fn thrown(message: &str) -> Thrown {
    let stack = format!("Error: {message}\n    at wasm://wasm/1a23c6f2:wasm-function[1]:0x4d");
    Thrown { message: message.into(), stack, exception: false }
}

fn result(fake: &Fake) -> Value {
    fake.said().pop().unwrap().0
}

#[test]
fn a_run_says_that_it_starts_that_it_has_finished_and_then_what_came_of_it() {
    let contents = Contents { input: b"2 3\n".to_vec(), expected: "5\n".into(), files: Vec::new() };
    let Opened { fake, linked, mut run } = open(Job { has_expected: true, ..job() }, contents);
    fake.wait_us(30_000);
    run.begin();
    print(&fake, run.system(), 1, "6\n").unwrap();
    print(&fake, run.system(), 2, "hm").unwrap();
    fake.wait_us(7600);
    run.end();
    fake.wait_us(20_000);
    run.report(None);

    let said = fake.said();
    let types: Vec<_> = said.iter().map(|(said, _)| said["type"].as_str().unwrap()).collect();
    assert_eq!(types, ["started", "finished", "result"]);
    let (result, enclosed) = &said[2];
    assert_eq!((&result["exit"], &result["trap"], &result["wallMs"]), (&json!(0), &json!(null), &json!(8.0)));
    assert_eq!((&result["check"]["ok"], &result["stdoutBytes"]), (&json!(false), &json!(2)));
    assert_eq!((&result["crash"], &result["hot"]), (&json!([]), &json!([])));
    assert_eq!(enclosed, &[b"6\n", b"hm"]);
    assert_eq!(linked.reads(), 0);
}

#[test]
fn a_program_that_never_began_took_no_time_and_says_why() {
    let Opened { fake, run: mut stillborn, .. } = open(job(), Contents::default());
    fake.wait_us(30_000);
    stillborn.end();
    stillborn.report(Some(&thrown("could not allocate memory")));
    let said = fake.said();
    let types: Vec<_> = said.iter().map(|(said, _)| said["type"].as_str().unwrap()).collect();
    assert_eq!(types, ["finished", "result"]);
    let trap = json!({ "kind": "ERROR", "message": "could not allocate memory" });
    assert_eq!((&said[1].0["wallMs"], &said[1].0["trap"]), (&json!(0.0), &trap));
}

#[test]
fn an_address_on_the_page_that_is_not_there_is_refused_and_every_other_is_moved() {
    let Opened { fake, mut run, .. } = open(job(), Contents::default());
    fake.set_global(UNMAPPED, PAGE_BYTES.cast_signed());
    run.begin();
    let fault = Err(Halt::Refused(Errno::Fault));
    assert_eq!(run.system().random_get(0, 4), fault);
    assert_eq!(run.system().random_get(PAGE_BYTES - 1, 1), fault);
    assert_eq!(run.system().random_get(0, 0), Ok(()));
    run.system().random_get(PAGE_BYTES + DATA, 4).unwrap();
    assert_eq!(fake.get(DATA, 4), [7; 4]);
    run.end();
    run.report(None);
    assert_eq!(result(&fake)["memoryBytes"], json!(fake.memory_bytes() + f64::from(PAGE_BYTES)));
}

#[test]
fn only_a_deep_copy_grows_before_the_program_does_and_nobody_is_told_that_this_is_memory_it_uses() {
    let uses = |is_deep| {
        let Opened { fake, mut run, .. } = open(Job { is_deep, ..job() }, Contents::default());
        let before = fake.memory_bytes();
        assert_eq!(run.grow_early(), is_deep);
        assert_eq!(fake.memory_bytes() - before, if is_deep { f64::from(PAGE_BYTES) } else { 0.0 });
        run.begin();
        run.end();
        run.report(None);
        result(&fake)["memoryBytes"].as_f64().unwrap() - before
    };
    assert_eq!([uses(false), uses(true)], [0.0, 0.0]);
}

#[test]
fn a_program_can_open_only_so_many_stacks_and_then_it_ends() {
    let Opened { fake, mut run, .. } = open(Job { is_deep: true, ..job() }, Contents::default());
    run.begin();
    assert!((0..MOST_STACKS).all(|_| run.open_stack()));
    assert!(!run.open_stack());
    run.close_stack();
    assert!(run.open_stack() && !run.open_stack());
    run.stop_too_deep(Trace::default());
    run.end();
    run.report(Some(&thrown("unreachable")));
    assert_eq!(result(&fake)["trap"]["kind"], "TOO_DEEP");
}

#[test]
fn the_program_is_read_again_only_if_somebody_will_be_told_where_it_stopped() {
    let ends = |will_go_deeper, overflowed, message: Option<&str>| {
        let Opened { fake, linked, mut run } = open(Job { will_go_deeper, ..job() }, Contents::default());
        run.begin();
        fake.set_global(OVERFLOW_FLAG, overflowed);
        run.end();
        run.report(message.map(thrown).as_ref());
        (result(&fake)["trap"]["kind"].as_str().map(str::to_string), linked.reads())
    };
    let kind = |kind: &str| Some(kind.to_string());
    assert_eq!(ends(true, 0, None), (None, 0));
    assert_eq!(ends(true, 0, Some("divide by zero")), (kind("SIGFPE"), 1));
    assert_eq!(ends(true, 1, Some("unreachable")), (kind("STACK_OVERFLOW"), 1));
    assert_eq!(ends(true, 0, Some("Maximum call stack size exceeded")), (kind("STACK"), 0));
    assert_eq!(ends(false, 0, Some("Maximum call stack size exceeded")), (kind("STACK"), 1));
}

#[test]
fn an_interactive_run_leaves_its_pipes_only_after_it_said_that_it_has_finished() {
    let memories = [0, PIPE_BYTES, PIPE_BYTES, TRANSCRIPT_BYTES].map(Memory::new);
    let fake = Fake::new();
    let job = Job { side: Some(Side::Interactor), ..job() };
    let mut run = Run::open(fake.clone(), |number| memories[number as usize].clone(), job, Contents::default());
    run.begin();
    print(&fake, run.system(), 1, "7\n").unwrap();
    run.end();
    let mut other_end = Reader::new(memories[2].clone());
    let mut heard = [0; 8];
    assert_eq!((other_end.read(&mut heard), &heard[..2]), (2, b"7\n".as_slice()));
    assert_eq!(fake.said().pop().unwrap().0["type"], "finished");
    run.report(None);
    assert_eq!(other_end.read(&mut heard), 0);
    assert_eq!(read_transcript(&memories[3]).turns[0].text, "7\n");
}

#[test]
fn a_sampled_run_is_looked_at_until_its_time_is_up() {
    let sampling = Some(Sampling { from_ms: 1.0, for_ms: 2.0 });
    let Opened { fake, linked, mut run } = open(Job { sampling, ..job() }, Contents::default());
    run.begin();
    assert_eq!((fake.global(SAMPLER), fake.global(FUEL)), (1, 100_000));
    let mut looks = |after_us| {
        fake.wait_us(after_us);
        let is_looking = run.is_looking();
        run.look(fake.now_ms(), is_looking.then(Trace::default));
        (is_looking, fake.global(FUEL) == i32::MAX)
    };
    assert_eq!([900, 200, 200, 900].map(&mut looks), [(false, false), (false, false), (true, false), (true, true)]);
    let said: Vec<_> = fake.said().into_iter().map(|(said, _)| said).collect();
    assert_eq!(said, [json!({ "type": "started" }), json!({ "type": "sampled", "hot": [] })]);
    assert_eq!(linked.reads(), 1);
}
