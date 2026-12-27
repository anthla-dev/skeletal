use js_sys::futures::JsFuture;
use wasm_bindgen::prelude::*;
use web_sys::{AbortController, Headers, ReferrerPolicy, RequestCredentials, RequestInit, Response, window};

use crate::Answer;

const JSON: &str = "application/json";

struct Asked(AbortController);

impl Drop for Asked {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn answer_to(url: &str, body: &str) -> Result<Answer, JsValue> {
    let asked = Asked(AbortController::new()?);
    let headers = Headers::new()?;
    headers.set("Content-Type", JSON)?;
    headers.set("Accept", JSON)?;
    let request = RequestInit::new();
    request.set_method("POST");
    request.set_headers(&headers);
    request.set_body(&body.into());
    request.set_credentials(RequestCredentials::Omit);
    request.set_referrer_policy(ReferrerPolicy::NoReferrer);
    request.set_signal(Some(&asked.0.signal()));
    let page = window().ok_or(JsValue::UNDEFINED)?;
    let answer: Response = JsFuture::from(page.fetch_with_str_and_init(url, &request)).await?.unchecked_into();
    let text = if answer.ok() { JsFuture::from(answer.text()?).await.ok() } else { None };
    Ok(Answer {
        status: answer.status(),
        retry_after: answer.headers().get("Retry-After")?,
        text: text.and_then(|text| text.as_string()).unwrap_or_default(),
    })
}

pub async fn post(url: &str, body: &str) -> Option<Answer> {
    answer_to(url, body).await.ok()
}
