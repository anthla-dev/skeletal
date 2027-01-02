use std::rc::Rc;

use browser::{has_cache, until_idle, until_seen};
use common::files::TOOLS_CACHE;
use problem::Problem;

use crate::Services;

const LONGEST_WAIT_MS: u32 = 2000;

impl Services {
    pub async fn start_early(&self, current: impl Fn() -> Rc<Problem>) {
        until_seen().await;
        until_idle(LONGEST_WAIT_MS).await;
        if !has_cache(TOOLS_CACHE).await || self.compiler.is_used() {
            return;
        }
        self.runs.prepare();
        let problem = current();
        self.compiler.compile_if_kept(problem.code(), problem.settings.memory_limit_mb.into()).await;
    }
}
