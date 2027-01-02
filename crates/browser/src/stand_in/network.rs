use std::cell::RefCell;
use std::rc::Rc;

use futures_util::FutureExt;
use futures_util::future::LocalBoxFuture;

use crate::Answer;

type Server = Rc<dyn Fn(String, String) -> LocalBoxFuture<'static, Option<Answer>>>;

thread_local! {
    static SERVER: RefCell<Option<Server>> = const { RefCell::new(None) };
}

pub fn serve<F: Future<Output = Option<Answer>> + 'static>(answer: impl Fn(String, String) -> F + 'static) {
    SERVER.set(Some(Rc::new(move |url, body| answer(url, body).boxed_local())));
}

pub async fn post(url: &str, body: &str) -> Option<Answer> {
    let server = SERVER.with_borrow(Clone::clone)?;
    server(url.into(), body.into()).await
}
