use crate::fetch;
use crate::files::Result;
use crate::recipe::{Made, Recipe};

const NAME: &str = "testlib.h";
const URL: &str =
    "https://raw.githubusercontent.com/MikeMirzayanov/testlib/4f3df1d02ff0d5c8c29195b3c7dbec6db45118df/testlib.h";
const SHA256: &str = "70683174e7e4d99a5ee46d47aa4fa2d12fc85631443181a12a2e5023152397f0";

const EDITS: [(&str, &str); 4] = [
    (
        r#"    try {
        result = std::stoll(buffer);
    } catch (const std::exception&) {
        in.quit(_pe, ("Expected integer, but \"" + __testlib_part(buffer) + "\" found").c_str());
    } catch (...) {
        in.quit(_pe, ("Expected integer, but \"" + __testlib_part(buffer) + "\" found").c_str());
    }
"#,
        r#"    errno = 0;
    result = std::strtoll(buffer, nullptr, 10);
    if (errno == ERANGE)
        in.quit(_pe, ("Expected integer, but \"" + __testlib_part(buffer) + "\" found").c_str());
"#,
    ),
    (
        r#"    try {
        result = std::stoull(buffer);
    } catch (const std::exception&) {
        in.quit(_pe, ("Expected unsigned integer, but \"" + __testlib_part(buffer) + "\" found").c_str());
    } catch (...) {
        in.quit(_pe, ("Expected unsigned integer, but \"" + __testlib_part(buffer) + "\" found").c_str());
    }
"#,
        r#"    errno = 0;
    result = std::strtoull(buffer, nullptr, 10);
    if (errno == ERANGE)
        in.quit(_pe, ("Expected unsigned integer, but \"" + __testlib_part(buffer) + "\" found").c_str());
"#,
    ),
    ("    throw \"Unexpected verdict\";\n", "    std::abort();\n"),
    ("#ifndef PC_BASE_EXIT_CODE\n", "#define PC_BASE_EXIT_CODE 50\n#ifndef PC_BASE_EXIT_CODE\n"),
];

pub(crate) fn recipe() -> Recipe<'static> {
    let edits: Vec<_> = EDITS.iter().flat_map(|&(from, to)| [from, to]).collect();
    let made = Made::from(NAME, &[&[SHA256], &edits[..]].concat());
    Recipe::new(made, || edited(String::from_utf8(fetch::download(URL, SHA256)?)?).map(String::into_bytes))
}

fn edited(mut header: String) -> Result<String> {
    for (from, to) in EDITS {
        if header.matches(from).count() != 1 {
            return Err(format!("{NAME} should have this once:\n{from}").into());
        }
        header = header.replace(from, to);
    }
    Ok(header)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checker_can_be_built_without_exceptions() {
        let header = EDITS.map(|(from, _)| from).concat();
        let edited = edited(header.clone()).unwrap();
        assert!(["try", "catch", "throw"].iter().all(|word| header.contains(word) && !edited.contains(word)));
        assert!(
            edited.contains("result = std::strtoull(buffer, nullptr, 10);\n    if (errno == ERANGE)\n        in.quit(")
        );
        assert!(edited.contains("#define PC_BASE_EXIT_CODE 50\n#ifndef PC_BASE_EXIT_CODE\n"));
    }

    #[test]
    fn a_version_with_nothing_to_change_stops_the_build() {
        let header = EDITS.map(|(from, _)| from);
        for missing in 0..header.len() {
            let mut others = header.to_vec();
            others.remove(missing);
            assert!(edited(others.concat()).unwrap_err().to_string().contains(header[missing]));
        }
        assert!(edited(header.concat().repeat(2)).is_err());
    }
}
