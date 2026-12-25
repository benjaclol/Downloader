const MAX_FILENAME_CHARS: usize = 150;

const RESERVED_WINDOWS_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

pub fn sanitize_windows_filename(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());

    for ch in raw.chars() {
        if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            cleaned.push(' ');
        } else {
            cleaned.push(ch);
        }
    }

    // Colapsar espacios consecutivos y recortar espacios/puntos al inicio y final
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut result = collapsed.trim_matches(|c| c == '.' || c == ' ').to_string();

    if result.chars().count() > MAX_FILENAME_CHARS {
        result = result.chars().take(MAX_FILENAME_CHARS).collect::<String>();
        result = result.trim_matches(|c| c == '.' || c == ' ').to_string();
    }

    if result.is_empty() {
        return "descarga".to_string();
    }

    let upper_stem = result
        .split('.')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    if RESERVED_WINDOWS_NAMES.contains(&upper_stem.as_str()) {
        result = format!("_{result}");
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_invalid_windows_characters() {
        assert_eq!(
            sanitize_windows_filename("Video: Prueba <1> / 2026?*"),
            "Video Prueba 1 2026"
        );
    }

    #[test]
    fn protects_windows_reserved_device_names() {
        assert_eq!(sanitize_windows_filename("CON"), "_CON");
        assert_eq!(sanitize_windows_filename("nul.mp4"), "_nul.mp4");
        assert_eq!(sanitize_windows_filename("   ...  "), "descarga");
    }

    #[test]
    fn truncates_overly_long_names() {
        let long = "a".repeat(250);
        let sanitized = sanitize_windows_filename(&long);
        assert_eq!(sanitized.chars().count(), MAX_FILENAME_CHARS);
    }
}
