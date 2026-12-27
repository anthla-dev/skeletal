use std::array;
use std::cell::RefCell;

use serde::Serialize;
use serde::de::DeserializeOwned;

pub const NONE: i32 = -1;

thread_local! {
    static INBOX: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
    static REPLY: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
extern "C" fn reserve(length: usize) -> *mut u8 {
    INBOX.with_borrow_mut(|inbox| {
        inbox.push(vec![0; length]);
        inbox.last_mut().map_or(std::ptr::null_mut(), Vec::as_mut_ptr)
    })
}

#[unsafe(export_name = "replyAddress")]
extern "C" fn reply_address() -> *const u8 {
    REPLY.with_borrow(Vec::as_ptr)
}

pub fn letters<const COUNT: usize>() -> [Vec<u8>; COUNT] {
    INBOX.with_borrow_mut(|inbox| {
        let mut taken = inbox.split_off(inbox.len().saturating_sub(COUNT)).into_iter();
        array::from_fn(|_| taken.next().unwrap_or_default())
    })
}

pub fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

pub fn texts<const COUNT: usize>() -> [String; COUNT] {
    letters().map(text)
}

pub fn json<T: DeserializeOwned>(bytes: &[u8]) -> T {
    #[expect(clippy::expect_used, reason = "both sides of the door are built from the same types")]
    serde_json::from_slice(bytes).expect("the script sent something unknown")
}

pub fn reply(bytes: impl Into<Vec<u8>>) -> i32 {
    let bytes = bytes.into();
    let length = i32::try_from(bytes.len()).unwrap_or(NONE);
    REPLY.set(bytes);
    length
}

pub fn to_json(value: &impl Serialize) -> Vec<u8> {
    #[expect(clippy::expect_used, reason = "every value here has names as keys and no writer that can fail")]
    serde_json::to_vec(value).expect("this has no JSON")
}

pub fn reply_json(value: &impl Serialize) -> i32 {
    reply(to_json(value))
}
