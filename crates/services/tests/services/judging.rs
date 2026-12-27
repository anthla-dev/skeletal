use browser::Kind;
use browser::stand_in::{advance, change, count, settle};
use common::limits::{LIMITS, MB};
use judge::{Checker, End, Trap, TrapKind, Verdict};
use locate::{Place, Sampling, Span};
use problem::Problem;
use services::{RunEvent, Services};
use stage::{Act, Asked, Clang, clang, programs, quick_compiler, says, take};

use crate::setup::{Told, cases, judge, problem, with_checker, with_files, with_memory_limit, with_time_limit};

fn crash_at(line: u32, exact: bool) -> Place<String> {
    Place { file: None, line, exact }
}

fn hot() -> Vec<Span<String>> {
    vec![Span { place: crash_at(5, true), to: 6 }]
}

fn aborts() -> End {
    End::Trapped(Trap { kind: TrapKind::Abort, message: String::new() })
}

fn sums(asked: &Asked) -> Act {
    let sum: i32 = asked.input.split_whitespace().map(|number| number.parse::<i32>().unwrap()).sum();
    Act::prints(&format!("{sum}\n"))
}

#[test]
fn a_run_says_what_happens_as_it_happens() {
    quick_compiler();
    let asked = programs(sums);
    let own = with_files(problem("int main() {}"), &[("notes.txt", "")]);
    let tests = cases(&[("1 2", "3"), ("5 5", "11"), ("1 1", " \n")]);
    let told = judge(&Services::default(), own, tests.clone());
    let of_a_case = ["caseStarted", "caseFinished"];
    assert_eq!(told.names(), [&["compiled"], &of_a_case[..], &of_a_case, &of_a_case, &["finished"]].concat());
    assert_eq!(told.verdicts(), [Verdict::Accepted, Verdict::WrongAnswer, Verdict::Unchecked]);
    let summary = told.summary().unwrap();
    assert_eq!((summary.verdict, summary.passed, summary.total), (Verdict::WrongAnswer, 1, 3));
    assert_eq!((summary.max_time_ms, summary.first_failed), (1.0, Some(tests[1].id)));
    let first = &asked.borrow()[0];
    assert_eq!(
        (first.input.as_str(), first.job.sources.as_slice()),
        ("1 2\n", &["main.cpp", "notes.txt"].map(String::from)[..])
    );
    assert_eq!((first.job.has_expected, asked.borrow()[2].job.has_expected), (true, false));
}

#[test]
fn a_compile_error_is_told_once_with_the_line_it_is_on() {
    clang(|_| says("main.cpp:3:5: error: use of undeclared identifier 'x'\n"));
    let told = judge(&Services::default(), problem("a"), cases(&[("", ""), ("", "")]));
    assert_eq!(told.names(), ["compiled", "finished"]);
    let RunEvent::Compiled { result } = &told.0.borrow()[0] else { panic!("nothing was compiled") };
    assert_eq!((result.ok, result.diagnostics[0].line, result.time_ms), (false, 3, 100.0));
    let summary = told.summary().unwrap();
    assert_eq!((summary.verdict, summary.total), (Verdict::CompilationError, 2));
}

#[test]
fn global_arrays_over_the_limit_fail_every_case_without_running_it() {
    let needed = 300 * MB;
    let log = format!("wasm-ld: error: maximum memory too small, {needed} bytes needed\n");
    clang(move |_| says(&log));
    let own = with_memory_limit(problem("a"), 64);
    let told = judge(&Services::default(), own, cases(&[("", ""), ("", "")]));
    assert_eq!(told.verdicts(), [Verdict::MemoryLimit; 2]);
    let RunEvent::Compiled { result } = &told.0.borrow()[0] else { panic!("nothing was compiled") };
    assert_eq!((result.ok, &result.reason), (true, &None));
    assert!(count(Kind::Run).started <= 1);
}

#[test]
fn a_run_without_cases_or_with_too_many_is_refused() {
    quick_compiler();
    let failure = |count| judge(&Services::default(), problem("a"), cases(&vec![("", ""); count])).failure();
    assert_eq!(failure(0).as_deref(), Some("no test cases"));
    assert_eq!(failure(21).as_deref(), Some("at most 20 cases per run"));
}

#[test]
fn a_cancelled_run_skips_the_rest_of_its_cases() {
    quick_compiler();
    programs(|asked| Act::takes(asked.number()));
    let after = |ms: f64| {
        let (services, told) = (Services::default(), Told::default());
        let handle = services.start_run(problem("a"), cases(&[("1", ""), ("900", ""), ("1", "")]), told.listener());
        advance(ms);
        handle.cancel();
        settle();
        handle.cancel();
        advance(10_000.0);
        assert!(told.is_over());
        told
    };
    let skipped = Verdict::Skipped;
    let compiling = after(50.0);
    assert_eq!(compiling.names(), ["caseFinished", "caseFinished", "caseFinished", "finished"]);
    let summary = compiling.summary().unwrap();
    assert_eq!((summary.verdict, summary.passed, summary.total), (skipped, 0, 3));
    assert_eq!(summary.first_failed, None);
    for ms in [150.0, 250.0, 600.0] {
        assert_eq!(after(ms).verdicts(), [Verdict::Unchecked, skipped, skipped]);
    }
    assert_eq!(after(5000.0).verdicts(), [Verdict::Unchecked; 3]);
}

#[test]
fn a_run_starts_no_new_case_after_two_minutes() {
    quick_compiler();
    programs(|_| Act::takes(1e9));
    let own = with_time_limit(problem("a"), 10_000);
    let results = judge(&Services::default(), own, cases(&[("", ""); 5])).results();
    let verdicts: Vec<_> = results.iter().map(|result| result.outcome.verdict).collect();
    assert_eq!(verdicts, [&[Verdict::TimeLimit; 4][..], &[Verdict::Skipped]].concat());
    assert_eq!(results[4].outcome.reason, "not run: a run stops starting new cases after 2 minutes");
}

#[test]
fn the_first_slow_case_is_run_once_more_to_find_the_lines_that_took_the_time() {
    quick_compiler();
    let asked = programs(|asked| {
        if asked.job.sampling.is_some() { Act { hot: hot(), ..Act::takes(500.0) } } else { Act::takes(asked.number()) }
    });
    let sampling = |inputs: [&str; 2]| {
        let own = with_time_limit(problem(&inputs.concat()), 200);
        let tests = cases(&inputs.map(|input| (input, "7")));
        let told = judge(&Services::default(), own, tests.clone());
        let sampled: Vec<_> = take(&asked).iter().filter_map(|run| run.job.sampling).collect();
        (told, sampled, tests[1].id)
    };
    let (told, sampled, slow) = sampling(["1", "100000"]);
    assert_eq!(told.verdicts(), [Verdict::WrongAnswer, Verdict::TimeLimit]);
    assert_eq!(told.names()[5..], ["sampling", "sampled", "finished"]);
    assert!(matches!(&told.0.borrow()[6], RunEvent::Sampled { id, hot: found } if *id == slow && *found == hot()));
    assert_eq!(sampled[0], Sampling { from_ms: 200.0, for_ms: 400.0 });
    let names = sampling(["300000", "300000"]).0.names();
    assert_eq!(names.iter().filter(|name| **name == "sampling").count(), 1);
}

#[test]
fn a_checker_sees_the_whole_output_and_its_word_counts() {
    quick_compiler();
    let asked = programs(|asked| {
        if asked.program != "checks" {
            return Act { diff: None, ..Act::prints(&asked.input) };
        }
        let is_right = asked.files[1] == "5\n";
        Act { stderr: "said".into(), ..Act::ends(End::Exited(i32::from(!is_right))) }
    });
    let own = with_files(with_checker(problem("a"), Checker::Custom), &[("checker.cpp", "checks")]);
    let told = judge(&Services::default(), own, cases(&[("5", "5"), ("6", "")]));
    assert_eq!(told.verdicts(), [Verdict::Accepted, Verdict::WrongAnswer]);
    assert_eq!(told.results()[1].outcome.check_message.as_deref(), Some("said"));
    let runs = take(&asked);
    assert_eq!((runs[0].job.has_expected, runs[0].job.keep_stdout), (false, LIMITS.output_bytes as usize));
    assert_eq!(runs[1].files, ["5\n", "5\n", "5\n"]);
    assert_eq!(runs[3].files, ["6\n", "6\n", ""]);
}

#[test]
fn a_crash_is_shown_where_it_happened_and_only_if_it_decided() {
    quick_compiler();
    programs(|asked| {
        let crash = vec![crash_at(4, true), crash_at(9, false)];
        let end = match (asked.program.as_str(), asked.input.trim()) {
            ("checks", _) | (_, "crash") => aborts(),
            (_, "much") => End::Trapped(Trap { kind: TrapKind::OutputLimit, message: String::new() }),
            _ => End::Exited(0),
        };
        Act { crash, stdout: "1".into(), ..Act::ends(end) }
    });
    let judged = judge(&Services::default(), problem("a"), cases(&[("crash", ""), ("much", ""), ("", "1")])).results();
    assert_eq!(judged[0].crash, [crash_at(4, true), crash_at(9, false)]);
    assert_eq!(judged[1].crash, [crash_at(4, true)]);
    assert_eq!(judged[2].crash, []);
    let own = with_files(with_checker(problem("a"), Checker::Custom), &[("checker.cpp", "checks")]);
    let of_checker = judge(&Services::default(), own, cases(&[("", "1")])).results().remove(0);
    assert_eq!(of_checker.outcome.verdict, Verdict::JudgeError);
    assert_eq!(of_checker.crash, [crash_at(4, true), crash_at(9, false)]);
}

#[test]
fn a_missing_or_broken_helper_ends_the_run_with_its_reason() {
    clang(|request| {
        if request.program().name == "interactor.cpp" {
            assert_eq!(request.program().code.files["main.cpp"], "a");
            return says("interactor.cpp:2:3: error: no\n");
        }
        Clang::default()
    });
    let own = with_checker(problem("a"), Checker::Interactive);
    let failure = |own: Problem| judge(&Services::default(), own, cases(&[("", "")])).failure().unwrap();
    let missing =
        "an interactive problem needs a file named interactor.cpp; Settings can make one, below Compare output";
    assert_eq!(failure(own.clone()), missing);
    let broken = with_files(own.clone(), &[("interactor.cpp", "#include \"main.cpp\"\n")]);
    assert_eq!(failure(broken), "interactor.cpp did not compile: interactor.cpp:2:3: error: no");
    change(|page| page.shares_memory = false);
    assert_eq!(failure(own), "an interactive problem needs shared memory, which this browser lacks");
}
