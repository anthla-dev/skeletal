use std::collections::BTreeMap;
use std::ops::Range;

pub fn bundle(files: &BTreeMap<String, Vec<u8>>) -> serde_json::Result<Vec<u8>> {
    let index: Vec<_> = files.iter().map(|(path, contents)| (path, contents.len())).collect();
    let mut bundle = serde_json::to_vec(&index)?;
    bundle.push(b'\n');
    for contents in files.values() {
        bundle.extend_from_slice(contents);
    }
    Ok(bundle)
}

pub fn unbundle(bundle: &[u8]) -> Option<Vec<(String, Range<usize>)>> {
    let end = bundle.iter().position(|&byte| byte == b'\n')?;
    let index: Vec<(String, usize)> = serde_json::from_slice(bundle.get(..end)?).ok()?;
    let mut at = end + 1;
    let files = index.into_iter().map(|(path, length)| {
        let start = at;
        at += length;
        (path, start..at)
    });
    Some(files.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_bundled_comes_back() {
        let files = [("a.h", "int a;\n"), ("deep/\"b\"\n.h", ""), ("é", "\u{1F600}\n[")];
        let files = files.map(|(path, text)| (path.to_string(), text.as_bytes().to_vec())).into();
        let bundled = bundle(&files).unwrap();
        let again = unbundle(&bundled).unwrap();
        assert_eq!(
            again.into_iter().map(|(path, part)| (path, bundled[part].to_vec())).collect::<BTreeMap<_, _>>(),
            files
        );
        assert_eq!(unbundle(b"no bundle"), None);
        assert_eq!(unbundle(b"{}\n"), None);
    }
}
