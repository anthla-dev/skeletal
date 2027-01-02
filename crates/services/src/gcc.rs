use explorer::{judge_request, on_codeforces};
use judge::{Case, Opinion, Outcome, Settings, Verdict, judge_answer};
use problem::{Problem, TestCase};

use crate::{CaseResult, Services, ask_explorer};

impl Services {
    async fn opinion_of_gcc(&self, problem: &Problem, test: &TestCase) -> Result<Outcome, String> {
        let request = judge_request(problem.code(), &test.input.read());
        let reply = ask_explorer(on_codeforces(problem.std).id, &request).await;
        let Settings { time_limit_ms, checker, eps, .. } = problem.settings;
        let case = Case {
            time_limit_ms: time_limit_ms.into(),
            checker,
            eps,
            expected: test.expected.as_ref().map(browser::Text::read),
        };
        let output = match judge_answer(&case, &reply, None) {
            Opinion::Outcome(outcome) => return Ok(*outcome),
            Opinion::ToCheck(output) => output,
        };
        let checked = self.ask_checker(problem, test, &output).await?;
        match judge_answer(&case, &reply, Some(&checked.run)) {
            Opinion::Outcome(outcome) => Ok(*outcome),
            Opinion::ToCheck(_) => Err("the checker did not decide".into()),
        }
    }

    pub async fn ask_gcc(&self, problem: &Problem, test: &TestCase) -> CaseResult {
        let opinion = self.opinion_of_gcc(problem, test).await;
        let outcome = opinion.unwrap_or_else(|why| Outcome::only(Verdict::JudgeError, why));
        CaseResult::of(test.id, outcome)
    }
}
