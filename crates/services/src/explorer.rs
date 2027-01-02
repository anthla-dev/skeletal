use browser::{Answer, post};
use explorer::{HOST, Reply};

pub async fn ask_explorer(compiler: &str, body: &str) -> Reply {
    match post(&format!("https://{HOST}/api/compiler/{compiler}/compile"), body).await {
        Some(Answer { status: 200..=299, text, .. }) => Reply::Answered(text),
        Some(Answer { status, retry_after, .. }) => Reply::Refused { status, retry_after },
        None => Reply::Unreachable,
    }
}
