use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::files::{self, Result};

const DECODER: &str = "node_modules/zstddec/dist/zstddec-stream.mjs";
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub(crate) struct Package {
    pub(crate) folder: PathBuf,
    pub(crate) version: String,
}

impl Package {
    pub(crate) fn new(name: &str) -> Result<Self> {
        let folder = Path::new("node_modules").join(name);
        let about: Value = serde_json::from_slice(&files::read(&folder.join("package.json"))?)?;
        let version =
            about.get("version").and_then(Value::as_str).ok_or_else(|| format!("{name} has no version"))?.into();
        Ok(Self { folder, version })
    }

    pub(crate) fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }
}

pub(crate) fn zstd_decoder() -> Result<Vec<u8>> {
    decoder_in(&files::read_text(Path::new(DECODER))?)
        .ok_or_else(|| format!("{DECODER} isn’t what crates/site expects; find the WebAssembly in it again").into())
}

fn decoder_in(script: &str) -> Option<Vec<u8>> {
    let (_, rest) = script.split_once("\nconst wasm = \"")?;
    let (code, _) = rest.split_once("\";\n")?;
    from_base64(code).filter(|code| code.starts_with(b"\0asm"))
}

fn from_base64(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    for letters in text.trim_end_matches('=').as_bytes().chunks(4) {
        let mut bits = 0;
        for place in 0..4 {
            let value = letters.get(place).map_or(Some(0), |letter| BASE64.iter().position(|known| known == letter))?;
            bits = bits << 6 | u32::try_from(value).ok()?;
        }
        bytes.extend(bits.to_be_bytes().into_iter().skip(1).take(letters.len() * 3 / 4));
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_decoder_is_found_in_the_package_that_brings_it() {
        let script = |code: &str| format!("let a;\nconst wasm = \"{code}\";\nexport {{}};\n");
        assert_eq!(decoder_in(&script("AGFzbQEAAAA=")).unwrap(), b"\0asm\x01\0\0\0");
        for unknown in ["", "AGFz", "AGFzbQEA AAA=", "AGFzbQEAAA-_"] {
            assert_eq!(decoder_in(&script(unknown)), None, "{unknown}");
        }
        assert_eq!(decoder_in("\nconst wasm = \"AGFzbQEAAAA="), None);
    }

    #[test]
    fn base64_is_read_as_everyone_writes_it() {
        for (text, bytes) in
            [("", ""), ("Zg==", "f"), ("Zm8=", "fo"), ("Zm9v", "foo"), ("Zm9vYg==", "foob"), ("Pz8/fn5+", "???~~~")]
        {
            assert_eq!(from_base64(text).unwrap(), bytes.as_bytes());
        }
    }
}
