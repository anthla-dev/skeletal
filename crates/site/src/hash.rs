use std::fmt::Write;

use sha2::{Digest, Sha256};

const SHORT: usize = 16;

pub(crate) fn sha256(contents: &[u8]) -> String {
    let mut hex = String::new();
    for byte in Sha256::digest(contents) {
        write!(hex, "{byte:02x}").unwrap_or_default();
    }
    hex
}

pub(crate) fn short(recipe: &[&str]) -> String {
    let mut hash = sha256(recipe.join("\0").as_bytes());
    hash.truncate(SHORT);
    hash
}

pub(crate) fn named(name: &str, recipe: &[&str]) -> String {
    let (base, extension) = name.rsplit_once('.').unwrap_or((name, ""));
    format!("{base}-{}.{extension}", short(recipe))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_named_after_everything_it_is_made_from() {
        assert_eq!(named("libc++.a", &["22", "plain"]), "libc++-7e0e721ce69419a0.a");
        assert_ne!(named("libc++.a", &["22", "plain"]), named("libc++.a", &["22", "exceptions"]));
        assert_ne!(named("libc++.a", &["a", "b"]), named("libc++.a", &["ab"]));
    }

    #[test]
    fn a_checksum_is_written_as_every_other_tool_writes_it() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
