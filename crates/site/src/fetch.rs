use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::commands;
use crate::files::Result;
use crate::hash::sha256;

const TRIES: u32 = 3;

pub(crate) const PAUSE: Duration = Duration::from_secs(1);

pub(crate) fn retry<T>(from: &str, pause: Duration, action: impl Fn() -> Result<T>) -> Result<T> {
    let mut tried = 1;
    loop {
        match action() {
            Err(_) if tried < TRIES => {
                thread::sleep(pause * tried);
                tried += 1;
            }
            Err(problem) => return Err(format!("could not download {from}: {problem}").into()),
            done => return done,
        }
    }
}

fn checked(file: Vec<u8>, expected: &str) -> Result<Vec<u8>> {
    if sha256(&file) == expected { Ok(file) } else { Err("it is not the file this build expects".into()) }
}

pub(crate) fn download(url: &str, expected: &str) -> Result<Vec<u8>> {
    retry(url, PAUSE, || {
        let curl = ["--fail", "--silent", "--show-error", "--location", url];
        commands::output(Command::new("curl").args(curl)).and_then(|file| checked(file, expected))
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn tries_until(works: u32) -> (Result<u32>, u32) {
        let tried = Cell::new(0);
        let done = retry("https://a.b/c", Duration::ZERO, || {
            tried.set(tried.get() + 1);
            if tried.get() < works { Err("HTTP 503".into()) } else { Ok(tried.get()) }
        });
        (done, tried.get())
    }

    #[test]
    fn a_download_that_fails_is_tried_twice_more() {
        assert_eq!(tries_until(1).0.unwrap(), 1);
        assert_eq!(tries_until(3).0.unwrap(), 3);
        let (failed, tried) = tries_until(4);
        assert_eq!(failed.unwrap_err().to_string(), "could not download https://a.b/c: HTTP 503");
        assert_eq!(tried, 3);
    }

    #[test]
    fn a_file_that_is_not_the_expected_one_is_refused() {
        assert_eq!(checked(b"abc".into(), &sha256(b"abc")).unwrap(), b"abc");
        assert!(checked(b"<html>".into(), &sha256(b"abc")).unwrap_err().to_string().contains("not the file"));
    }
}
