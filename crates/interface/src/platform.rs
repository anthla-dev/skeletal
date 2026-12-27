#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Platform {
    Mac,
    Windows,
    Other,
}

impl Platform {
    pub(crate) fn here() -> Self {
        Self::named(&browser::platform())
    }

    fn named(name: &str) -> Self {
        let name = name.to_ascii_lowercase();
        if ["mac", "iphone", "ipad"].iter().any(|known| name.contains(known)) {
            Self::Mac
        } else if name.contains("win") {
            Self::Windows
        } else {
            Self::Other
        }
    }

    pub(crate) const fn modifier_key(self) -> &'static str {
        if matches!(self, Self::Mac) { "⌘" } else { "Ctrl" }
    }

    pub(crate) const fn mono_font(self) -> &'static str {
        match self {
            Self::Mac => "Menlo, Monaco, 'Courier New', monospace",
            Self::Windows => "Consolas, 'Courier New', monospace",
            Self::Other => "'Droid Sans Mono', 'monospace', monospace",
        }
    }

    pub(crate) const fn font_size(self) -> u32 {
        if matches!(self, Self::Mac) { 12 } else { 14 }
    }

    pub(crate) const fn line_height(self, font_size: u32) -> u32 {
        let percent = if matches!(self, Self::Mac) { 150 } else { 135 };
        (font_size * percent + 50) / 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_and_keys_are_the_ones_of_the_platform() {
        let names = ["MacIntel", "iPhone", "Win32", "Windows", "Linux x86_64", ""];
        let platforms = names.map(Platform::named);
        assert_eq!(platforms.map(Platform::modifier_key), ["⌘", "⌘", "Ctrl", "Ctrl", "Ctrl", "Ctrl"]);
        assert_eq!(platforms.map(Platform::font_size), [12, 12, 14, 14, 14, 14]);
        assert_eq!([10, 12, 13].map(|size| Platform::Mac.line_height(size)), [15, 18, 20]);
        assert_eq!([10, 14, 24].map(|size| Platform::Other.line_height(size)), [14, 19, 32]);
    }
}
