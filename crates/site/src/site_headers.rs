use std::collections::BTreeMap;
use std::path::Path;

use crate::files::{self, Result};

const FILE: &str = "public/_headers";

pub(crate) fn read() -> Result<BTreeMap<String, String>> {
    Ok(of_every_page(&files::read_text(Path::new(FILE))?))
}

fn of_every_page(file: &str) -> BTreeMap<String, String> {
    let block = file.lines().skip_while(|line| *line != "/*").skip(1).take_while(|line| line.starts_with(' '));
    block.filter_map(|line| line.trim().split_once(": ")).map(|(name, value)| (name.into(), value.into())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers() -> BTreeMap<String, String> {
        of_every_page(include_str!("../../../public/_headers"))
    }

    #[test]
    fn only_what_goes_for_every_page_counts() {
        let headers = of_every_page("/clang/*\n  A: 1\n\n/*\n  B: a: b\n  C: d\n\n/clangd/*\n  E: 2\n");
        assert_eq!(
            headers,
            BTreeMap::from([("B", "a: b"), ("C", "d")].map(|(name, value)| (name.into(), value.into())))
        );
    }

    #[test]
    fn the_page_is_isolated_so_no_other_sites_window_or_resource_shares_its_process() {
        let headers = headers();
        assert_eq!(headers["Cross-Origin-Opener-Policy"], "same-origin");
        assert_eq!(headers["Cross-Origin-Embedder-Policy"], "require-corp");
        assert_eq!(headers["Cross-Origin-Resource-Policy"], "same-origin");
    }

    #[test]
    fn the_page_may_use_only_its_own_files_inline_styles_for_monaco_clangds_blob_and_compiler_explorer() {
        assert_eq!(
            headers()["Content-Security-Policy"].split("; ").collect::<Vec<_>>(),
            [
                "default-src 'none'",
                "script-src 'self' 'wasm-unsafe-eval'",
                "style-src 'self' 'unsafe-inline'",
                "img-src 'self' data:",
                "font-src 'self'",
                &format!("connect-src 'self' blob: https://{}", explorer::HOST),
                "worker-src 'self'",
                "base-uri 'none'",
                "form-action 'none'",
                "frame-ancestors 'none'",
            ]
        );
    }

    #[test]
    fn type_sniffing_referrers_and_devices_are_off() {
        let headers = headers();
        assert_eq!(headers["X-Content-Type-Options"], "nosniff");
        assert_eq!(headers["Referrer-Policy"], "no-referrer");
        let off =
            ["camera", "microphone", "geolocation", "payment", "usb", "serial", "hid"].map(|name| format!("{name}=()"));
        assert_eq!(headers["Permissions-Policy"], off.join(", "));
    }

    #[test]
    fn a_missing_compiler_file_is_an_error_and_not_the_page_which_cloudflare_would_send_and_keep_for_a_year() {
        assert!(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../public/404.html")).exists());
    }
}
