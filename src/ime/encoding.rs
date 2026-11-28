#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextEncoding {
    Unicode,
    Tcvn3,
    VniWindows,
}

impl Default for TextEncoding {
    fn default() -> Self {
        Self::Unicode
    }
}

pub fn remove_vietnamese_diacritics(input: &str) -> String {
    use unicode_normalization::UnicodeNormalization;

    let mut output = String::with_capacity(input.len());
    for character in input.nfd() {
        match character {
            'đ' => output.push('d'),
            'Đ' => output.push('D'),
            _ if !unicode_normalization::char::is_combining_mark(character) => {
                output.push(character)
            }
            _ => {}
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::remove_vietnamese_diacritics;

    #[test]
    fn removes_vietnamese_marks_and_preserves_case() {
        assert_eq!(
            remove_vietnamese_diacritics("Tiếng Việt, Đặng"),
            "Tieng Viet, Dang"
        );
    }

    #[test]
    fn leaves_non_vietnamese_text_unchanged() {
        assert_eq!(remove_vietnamese_diacritics("Rust 2021!"), "Rust 2021!");
    }
}
