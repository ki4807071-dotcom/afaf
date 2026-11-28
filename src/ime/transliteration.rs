use super::TypingMethod;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Plain,
    Circumflex,
    Breve,
    Horn,
}

#[derive(Clone, Copy)]
struct Vowel {
    base: char,
    shape: Shape,
    tone: usize,
    uppercase: bool,
}

pub(super) fn render_word(input: &str, method: TypingMethod) -> String {
    let mut output = Vec::with_capacity(input.len());
    let mut tone = 0;

    for character in input.chars() {
        if let Some(marker) = marker(character, method) {
            if marker == Marker::Tone {
                if has_vowel(&output) {
                    tone = tone_index(character, method);
                    continue;
                }
            } else if apply_shape(&mut output, character, method) {
                continue;
            }
        }
        output.push(character);
    }

    apply_tone(&mut output, tone);
    output.into_iter().collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Marker {
    Shape,
    Tone,
}

fn marker(character: char, method: TypingMethod) -> Option<Marker> {
    match method {
        TypingMethod::Telex => match character.to_ascii_lowercase() {
            's' | 'f' | 'r' | 'x' | 'j' => Some(Marker::Tone),
            'a' | 'e' | 'o' | 'w' | 'd' => Some(Marker::Shape),
            _ => None,
        },
        TypingMethod::Vni => match character {
            '1'..='5' => Some(Marker::Tone),
            '6'..='9' => Some(Marker::Shape),
            _ => None,
        },
        TypingMethod::Custom => None,
    }
}

fn tone_index(character: char, method: TypingMethod) -> usize {
    match method {
        TypingMethod::Telex => match character.to_ascii_lowercase() {
            's' => 1,
            'f' => 2,
            'r' => 3,
            'x' => 4,
            'j' => 5,
            _ => 0,
        },
        TypingMethod::Vni => character.to_digit(10).unwrap_or(0) as usize,
        TypingMethod::Custom => 0,
    }
}

fn apply_shape(output: &mut [char], marker: char, method: TypingMethod) -> bool {
    let Some(&last) = output.last() else {
        return false;
    };
    let lower_marker = marker.to_ascii_lowercase();
    let is_stroke_marker = matches!(
        (method, lower_marker, marker),
        (TypingMethod::Telex, 'd', _) | (TypingMethod::Vni, _, '9')
    );
    if is_stroke_marker && last.eq_ignore_ascii_case(&'d') {
        *output.last_mut().expect("last character exists") =
            if last.is_uppercase() { 'Đ' } else { 'đ' };
        return true;
    }

    let Some(mut vowel) = decompose_vowel(last) else {
        return false;
    };
    if vowel.shape != Shape::Plain {
        return false;
    }

    let shape = match method {
        TypingMethod::Telex => match (lower_marker, vowel.base) {
            ('a', 'a') | ('e', 'e') | ('o', 'o') => Shape::Circumflex,
            ('w', 'a') => Shape::Breve,
            ('w', 'o' | 'u') => Shape::Horn,
            _ => return false,
        },
        TypingMethod::Vni => match (marker, vowel.base) {
            ('6', 'a' | 'e' | 'o') => Shape::Circumflex,
            ('8', 'a') => Shape::Breve,
            ('7', 'o' | 'u') => Shape::Horn,
            _ => return false,
        },
        TypingMethod::Custom => return false,
    };
    vowel.shape = shape;
    *output.last_mut().expect("last character exists") = compose_vowel(vowel);
    true
}

fn has_vowel(output: &[char]) -> bool {
    output
        .iter()
        .any(|character| decompose_vowel(*character).is_some())
}

fn apply_tone(output: &mut [char], tone: usize) {
    if tone == 0 {
        return;
    }
    let Some(index) = tone_target(output) else {
        return;
    };
    if let Some(mut vowel) = decompose_vowel(output[index]) {
        vowel.tone = tone;
        output[index] = compose_vowel(vowel);
    }
}

fn tone_target(output: &[char]) -> Option<usize> {
    let vowels: Vec<usize> = output
        .iter()
        .enumerate()
        .filter_map(|(index, character)| decompose_vowel(*character).map(|_| index))
        .collect();
    match vowels.len() {
        0 => None,
        1 => vowels.first().copied(),
        2 => {
            let first = decompose_vowel(output[vowels[0]])?.base;
            let second = decompose_vowel(output[vowels[1]])?.base;
            if matches!((first, second), ('i', 'e') | ('u', 'o') | ('y', 'e')) {
                vowels.get(1).copied()
            } else {
                vowels.first().copied()
            }
        }
        count => vowels.get(count / 2).copied(),
    }
}

fn decompose_vowel(character: char) -> Option<Vowel> {
    const GROUPS: &[(char, Shape, &str)] = &[
        ('a', Shape::Plain, "aáàảãạ"),
        ('a', Shape::Circumflex, "âấầẩẫậ"),
        ('a', Shape::Breve, "ăắằẳẵặ"),
        ('e', Shape::Plain, "eéèẻẽẹ"),
        ('e', Shape::Circumflex, "êếềểễệ"),
        ('i', Shape::Plain, "iíìỉĩị"),
        ('o', Shape::Plain, "oóòỏõọ"),
        ('o', Shape::Circumflex, "ôốồổỗộ"),
        ('o', Shape::Horn, "ơớờởỡợ"),
        ('u', Shape::Plain, "uúùủũụ"),
        ('u', Shape::Horn, "ưứừửữự"),
        ('y', Shape::Plain, "yýỳỷỹỵ"),
    ];

    for &(base, shape, letters) in GROUPS {
        if let Some(tone) = letters.chars().position(|candidate| candidate == character) {
            return Some(Vowel {
                base,
                shape,
                tone,
                uppercase: false,
            });
        }
        if let Some(tone) = letters
            .chars()
            .map(|letter| letter.to_uppercase().next().expect("single character"))
            .position(|candidate| candidate == character)
        {
            return Some(Vowel {
                base,
                shape,
                tone,
                uppercase: true,
            });
        }
    }

    if character == 'd' || character == 'D' {
        return None;
    }
    None
}

fn compose_vowel(vowel: Vowel) -> char {
    let letters = match (vowel.base, vowel.shape) {
        ('a', Shape::Plain) => "aáàảãạ",
        ('a', Shape::Circumflex) => "âấầẩẫậ",
        ('a', Shape::Breve) => "ăắằẳẵặ",
        ('e', Shape::Plain) => "eéèẻẽẹ",
        ('e', Shape::Circumflex) => "êếềểễệ",
        ('i', Shape::Plain) => "iíìỉĩị",
        ('o', Shape::Plain) => "oóòỏõọ",
        ('o', Shape::Circumflex) => "ôốồổỗộ",
        ('o', Shape::Horn) => "ơớờởỡợ",
        ('u', Shape::Plain) => "uúùủũụ",
        ('u', Shape::Horn) => "ưứừửữự",
        ('y', Shape::Plain) => "yýỳỷỹỵ",
        _ => return vowel.base,
    };
    let character = letters.chars().nth(vowel.tone).unwrap_or(vowel.base);
    if vowel.uppercase {
        character.to_uppercase().next().unwrap_or(character)
    } else {
        character
    }
}

#[cfg(test)]
mod tests {
    use super::render_word;
    use crate::ime::TypingMethod;

    #[test]
    fn handles_telex_shape_tone_and_case() {
        assert_eq!(render_word("thuwowngf", TypingMethod::Telex), "thường");
        assert_eq!(render_word("HOAF", TypingMethod::Telex), "HÒA");
        assert_eq!(render_word("aw", TypingMethod::Telex), "ă");
    }

    #[test]
    fn handles_vni_shape_tone_and_literal_digits() {
        assert_eq!(render_word("mu7a2", TypingMethod::Vni), "mừa");
        assert_eq!(render_word("d9", TypingMethod::Vni), "đ");
        assert_eq!(render_word("bc123", TypingMethod::Vni), "bc123");
    }
}
