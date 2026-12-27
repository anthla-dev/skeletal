use browser::{has_cache, until_idle, until_seen};
use common::files::TOOLS_CACHE;

use crate::{Problem, Services};

const LONGEST_WAIT_MS: u32 = 2000;

impl Services {
    pub async fn start_early(&self, current: impl Fn() -> Problem) {
        until_seen().await;
        until_idle(LONGEST_WAIT_MS).await;
        if !has_cache(TOOLS_CACHE).await || self.compiler.is_used() {
            return;
        }
        self.runs.prepare();
        let problem = current();
        self.compiler.compile_if_kept(problem.code(), problem.memory_limit_mb).await;
    }
}
