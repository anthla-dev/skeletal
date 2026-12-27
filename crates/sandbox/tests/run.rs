#![allow(clippy::unwrap_used)]

#[path = "../../system/tests/support/mod.rs"]
mod support;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use judge::Checker;
use locate::{Sampling, Trace};
use pipe::{PIPE_BYTES, Reader, Side, TRANSCRIPT_BYTES, read_transcript};
use rewrite::{FUEL, MOST_STACKS, OVERFLOW_FLAG, PAGE_BYTES, SAMPLER, UNMAPPED};
use sandbox::{Host, Job, Letters, Run, Said, Thrown};
use serde_json::{Value, json};
use support::{DATA, Fake, Memory, print};
use system::{Errno, Halt};

#[derive(Default)]
struct Told {
    globals: BTreeMap<String, i32>,
    said: Vec<(Value, Vec<Vec<u8>>)>,
}

#[derive(Clone)]
struct Place {
    fake: Fake,
    told: Rc<RefCell<Told>>,
}

impl Place {
    fn new() -> Self {
        Self { fake: Fake::new(), told: Rc::default() }
    }

    fn said(&self) -> Vec<(Value, Vec<Vec<u8>>)> {
        std::mem::take(&mut self.told.borrow_mut().said)
    }
}

impl Host for Place {
    type Machine = Fake;

    fn machine(&self) -> Fake {
        self.fake.clone()
    }

    fn memory_bytes(&self) -> f64 {
        f64::from(u32::try_from(self.fake.grow(0)).unwrap())
    }

    fn grow_memory(&self, pages: u32) -> bool {
        self.fake.grow((pages * PAGE_BYTES) as usize) > 0
    }

    fn global(&self, name: &str) -> i32 {
        self.told.borrow().globals.get(name).copied().unwrap_or(0)
    }

    fn set_global(&self, name: &str, value: i32) {
        self.told.borrow_mut().globals.insert(name.into(), value);
    }

    fn call_when_out_of_fuel(&self, table: &str) {
        self.set_global(table, 1);
    }

    fn tell(&self, said: &Said, enclosed: &[&[u8]]) {
        let enclosed = enclosed.iter().map(|bytes| bytes.to_vec()).collect();
        self.told.borrow_mut().said.push((serde_json::to_value(said).unwrap(), enclosed));
    }
}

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
    place: Place,
    fake: Fake,
    linked: Memory,
    run: Run<Place, Memory>,
}

fn open(job: Job, letters: Letters) -> Opened {
    let (place, linked) = (Place::new(), Memory::new(64));
    let run = Run::open(place.clone(), |_| linked.clone(), job, letters);
    Opened { fake: place.fake.clone(), place, linked, run }
}

fn thrown(message: &str) -> Thrown {
    let stack = format!("Error: {message}\n    at wasm://wasm/1a23c6f2:wasm-function[1]:0x4d");
    Thrown { message: message.into(), stack, exception: false }
}

fn result(place: &Place) -> Value {
    place.said().pop().unwrap().0
}

#[test]
fn a_run_says_that_it_starts_that_it_has_finished_and_then_what_came_of_it() {
    let letters = Letters { input: b"2 3\n".to_vec(), expected: "5\n".into(), files: Vec::new() };
    let Opened { place, fake, linked, mut run } = open(Job { has_expected: true, ..job() }, letters);
    fake.wait_us(30_000);
    run.begin();
    print(&fake, run.system(), 1, "6\n").unwrap();
    print(&fake, run.system(), 2, "hm").unwrap();
    fake.wait_us(7600);
    run.end();
    fake.wait_us(20_000);
    run.report(None);

    let said = place.said();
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
fn output_is_compared_only_after_a_clean_end() {
    let run = |printed: &str, end: &dyn Fn(&mut Run<Place, Memory>)| {
        let job = Job { has_expected: true, keep_stdout: 1, ..job() };
        let letters = Letters { expected: "1 2".into(), ..Letters::default() };
        let Opened { place, fake, mut run, .. } = open(job, letters);
        run.begin();
        print(&fake, run.system(), 1, printed).unwrap();
        end(&mut run);
        run.end();
        run.report(None);
        let (result, enclosed) = place.said().pop().unwrap();
        assert_eq!((&result["stdoutBytes"], &enclosed[0]), (&json!(printed.len()), &printed.as_bytes()[..1].to_vec()));
        (result["check"]["ok"].as_bool(), result["diff"].is_object())
    };
    assert_eq!(run("1\n2\n", &|_| {}), (Some(true), false));
    assert_eq!(run("1 3\n", &|_| {}), (Some(false), true));
    let exit = |code| move |run: &mut Run<Place, Memory>| assert_eq!(run.system().proc_exit(code), Halt::Stopped);
    assert_eq!(run("1 2", &exit(0)), (Some(true), false));
    assert_eq!(run("1 2", &exit(1)), (None, false));
    assert_eq!(run("1 2", &|run| run.stop_too_deep(Trace::default())), (None, false));
}

#[test]
fn a_program_that_never_began_took_no_time_and_says_why() {
    let Opened { place, fake, run: mut stillborn, .. } = open(job(), Letters::default());
    fake.wait_us(30_000);
    stillborn.end();
    stillborn.report(Some(&thrown("could not allocate memory")));
    let said = place.said();
    let types: Vec<_> = said.iter().map(|(said, _)| said["type"].as_str().unwrap()).collect();
    assert_eq!(types, ["finished", "result"]);
    let trap = json!({ "kind": "ERROR", "message": "could not allocate memory" });
    assert_eq!((&said[1].0["wallMs"], &said[1].0["trap"]), (&json!(0.0), &trap));
}

#[test]
fn an_address_on_the_page_that_is_not_there_is_refused_and_every_other_is_moved() {
    let Opened { place, fake, mut run, .. } = open(job(), Letters::default());
    place.set_global(UNMAPPED, PAGE_BYTES.cast_signed());
    run.begin();
    let fault = Err(Halt::Refused(Errno::Fault));
    assert_eq!(run.system().random_get(0, 4), fault);
    assert_eq!(run.system().random_get(PAGE_BYTES - 1, 1), fault);
    assert_eq!(run.system().random_get(0, 0), Ok(()));
    run.system().random_get(PAGE_BYTES + DATA, 4).unwrap();
    assert_eq!(fake.get(DATA, 4), [7; 4]);
    run.end();
    run.report(None);
    assert_eq!(result(&place)["memoryBytes"], json!(place.memory_bytes() + f64::from(PAGE_BYTES)));
}

#[test]
fn only_a_deep_copy_grows_before_the_program_does_and_nobody_is_told_that_this_is_memory_it_uses() {
    let uses = |is_deep| {
        let Opened { place, mut run, .. } = open(Job { is_deep, ..job() }, Letters::default());
        let before = place.memory_bytes();
        assert_eq!(run.grow_early(), is_deep);
        assert_eq!(place.memory_bytes() - before, if is_deep { f64::from(PAGE_BYTES) } else { 0.0 });
        run.begin();
        run.end();
        run.report(None);
        result(&place)["memoryBytes"].as_f64().unwrap() - before
    };
    assert_eq!([uses(false), uses(true)], [0.0, 0.0]);
}

#[test]
fn a_program_can_open_only_so_many_stacks_and_then_it_ends() {
    let Opened { place, mut run, .. } = open(Job { is_deep: true, ..job() }, Letters::default());
    run.begin();
    assert!((0..MOST_STACKS).all(|_| run.open_stack()));
    assert!(!run.open_stack());
    run.close_stack();
    assert!(run.open_stack() && !run.open_stack());
    run.stop_too_deep(Trace::default());
    run.end();
    run.report(Some(&thrown("unreachable")));
    assert_eq!(result(&place)["trap"]["kind"], "TOO_DEEP");
}

#[test]
fn the_program_is_read_again_only_if_somebody_will_be_told_where_it_stopped() {
    let ends = |will_go_deeper, overflowed, message: Option<&str>| {
        let Opened { place, linked, mut run, .. } = open(Job { will_go_deeper, ..job() }, Letters::default());
        run.begin();
        place.set_global(OVERFLOW_FLAG, overflowed);
        run.end();
        run.report(message.map(thrown).as_ref());
        (result(&place)["trap"]["kind"].as_str().map(str::to_string), linked.reads())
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
    let place = Place::new();
    let job = Job { side: Some(Side::Interactor), ..job() };
    let mut run = Run::open(place.clone(), |number| memories[number as usize].clone(), job, Letters::default());
    run.begin();
    print(&place.fake, run.system(), 1, "7\n").unwrap();
    run.end();
    let mut other_end = Reader::new(memories[2].clone());
    let mut heard = [0; 8];
    assert_eq!((other_end.read(&mut heard), &heard[..2]), (2, b"7\n".as_slice()));
    assert_eq!(place.said().pop().unwrap().0["type"], "finished");
    run.report(None);
    assert_eq!(other_end.read(&mut heard), 0);
    assert_eq!(read_transcript(&memories[3]).turns[0].text, "7\n");
}

#[test]
fn a_sampled_run_is_looked_at_until_its_time_is_up() {
    let sampling = Some(Sampling { from_ms: 1.0, for_ms: 2.0 });
    let Opened { place, fake, linked, mut run } = open(Job { sampling, ..job() }, Letters::default());
    run.begin();
    assert_eq!((place.global(SAMPLER), place.global(FUEL)), (1, 100_000));
    let mut looks = |after_us| {
        fake.wait_us(after_us);
        let is_looking = run.is_looking();
        run.look(fake.now_ms(), is_looking.then(Trace::default));
        (is_looking, place.global(FUEL) == i32::MAX)
    };
    assert_eq!([900, 200, 200, 900].map(&mut looks), [(false, false), (false, false), (true, false), (true, true)]);
    let said: Vec<_> = place.said().into_iter().map(|(said, _)| said).collect();
    assert_eq!(said, [json!({ "type": "started" }), json!({ "type": "sampled", "hot": [] })]);
    assert_eq!(linked.reads(), 1);
}
