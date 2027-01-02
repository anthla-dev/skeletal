use std::env;
use std::io::{self, Write};
use std::path::Path;

use zstd::Encoder;

use crate::files::{self, Result};

const QUICK: i32 = 9;
const TIGHT: i32 = 19;
const WINDOW: u32 = 23;
const THREADS: u32 = 4;
const MIB: usize = 1 << 20;
const LARGEST: usize = 25 * MIB;

fn level() -> i32 {
    if env::var_os("CI").is_some_and(|value| !value.is_empty()) { TIGHT } else { QUICK }
}

fn packed(contents: &[u8], level: i32) -> io::Result<Vec<u8>> {
    let mut packer = Encoder::new(Vec::new(), level)?;
    packer.window_log(WINDOW)?;
    packer.multithread(THREADS)?;
    packer.set_pledged_src_size(u64::try_from(contents.len()).ok())?;
    packer.write_all(contents)?;
    packer.finish()
}

fn check_size(path: &Path, bytes: usize) -> Result<()> {
    if bytes < LARGEST {
        return Ok(());
    }
    let tenths = bytes * 10 / MIB;
    let size = format!("{}.{}", tenths / 10, tenths % 10);
    Err(format!("{} is {size} MiB; Cloudflare Pages allows < 25 MiB per file", path.display()).into())
}

pub(crate) fn write(path: &Path, contents: &[u8]) -> Result<()> {
    write_unpacked(path, &packed(contents, level())?)
}

pub(crate) fn write_unpacked(path: &Path, contents: &[u8]) -> Result<()> {
    check_size(path, contents.len())?;
    files::write(path, contents)
}

pub(crate) fn read(path: &Path) -> Result<Vec<u8>> {
    Ok(zstd::decode_all(files::read(path)?.as_slice())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(bytes: usize) -> Vec<u8> {
        let mut state = 1_u64;
        let next = || {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            state.to_be_bytes()[0]
        };
        std::iter::repeat_with(next).take(bytes).collect()
    }

    #[test]
    fn what_was_packed_comes_back() {
        let text = "a line that comes again\n".repeat(400_000).into_bytes();
        for contents in [vec![], b"x".to_vec(), noise(300_000), [noise(300_000), text].concat()] {
            for level in [QUICK, TIGHT] {
                assert!(zstd::decode_all(packed(&contents, level).unwrap().as_slice()).unwrap() == contents);
            }
        }
    }

    #[test]
    fn unpacking_never_takes_more_memory_than_browsers_give_it() {
        let file = packed(&vec![0; 30 << 20], TIGHT).unwrap();
        let mut unpacker = zstd::Decoder::new(file.as_slice()).unwrap();
        unpacker.window_log_max(WINDOW).unwrap();
        assert_eq!(io::copy(&mut unpacker, &mut io::sink()).unwrap(), 30 << 20);
    }

    #[test]
    fn a_file_that_cloudflare_pages_would_refuse_stops_the_build() {
        let path = Path::new("public/large.bin");
        assert!(check_size(path, LARGEST - 1).is_ok());
        assert_eq!(
            check_size(path, 26 * MIB).unwrap_err().to_string(),
            "public/large.bin is 26.0 MiB; Cloudflare Pages allows < 25 MiB per file"
        );
    }
}
