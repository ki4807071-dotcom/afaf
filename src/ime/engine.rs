#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputMode {
    Vietnamese,
    English,
}

impl Default for InputMode {
    fn default() -> Self {
        Self::Vietnamese
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypingMethod {
    Telex,
    Vni,
    Custom,
}

impl Default for TypingMethod {
    fn default() -> Self {
        Self::Telex
    }
}

#[derive(Debug, Clone)]
pub struct ImeEngine {
    mode: InputMode,
    typing_method: TypingMethod,
    raw_word: String,
    rendered_word: String,
}

impl Default for ImeEngine {
    fn default() -> Self {
        Self {
            mode: InputMode::default(),
            typing_method: TypingMethod::default(),
            raw_word: String::new(),
            rendered_word: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImeOutput {
    pub backspaces: usize,
    pub text: String,
}

impl ImeOutput {
    fn passthrough(character: char) -> Self {
        Self {
            backspaces: 0,
            text: character.to_string(),
        }
    }
}

impl ImeEngine {
    pub fn new(mode: InputMode, typing_method: TypingMethod) -> Self {
        Self {
            mode,
            typing_method,
            raw_word: String::new(),
            rendered_word: String::new(),
        }
    }

    pub fn mode(&self) -> InputMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: InputMode) {
        self.mode = mode;
        self.clear_composition();
    }

    pub fn toggle_mode(&mut self) -> InputMode {
        self.mode = match self.mode {
            InputMode::Vietnamese => InputMode::English,
            InputMode::English => InputMode::Vietnamese,
        };
        self.clear_composition();
        self.mode
    }

    pub fn typing_method(&self) -> TypingMethod {
        self.typing_method
    }

    pub fn set_typing_method(&mut self, typing_method: TypingMethod) {
        self.typing_method = typing_method;
        self.clear_composition();
    }

    pub fn feed_char(&mut self, character: char) -> ImeOutput {
        if self.mode != InputMode::Vietnamese
            || self.typing_method == TypingMethod::Custom
            || (!character.is_ascii_alphabetic() && !character.is_ascii_digit())
        {
            self.clear_composition();
            return ImeOutput::passthrough(character);
        }

        self.raw_word.push(character);
        let next = super::transliteration::render_word(&self.raw_word, self.typing_method);
        let output = replace_suffix(&self.rendered_word, &next);
        self.rendered_word = next;
        output
    }

    pub fn clear_composition(&mut self) {
        self.raw_word.clear();
        self.rendered_word.clear();
    }
}

fn replace_suffix(previous: &str, next: &str) -> ImeOutput {
    let previous_chars: Vec<char> = previous.chars().collect();
    let next_chars: Vec<char> = next.chars().collect();
    let common = previous_chars
        .iter()
        .zip(&next_chars)
        .take_while(|(left, right)| left == right)
        .count();

    ImeOutput {
        backspaces: previous_chars.len() - common,
        text: next_chars[common..].iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{ImeEngine, ImeOutput, InputMode, TypingMethod};

    #[test]
    fn mode_toggle_alternates_between_vietnamese_and_english() {
        let mut engine = ImeEngine::default();
        assert_eq!(engine.toggle_mode(), InputMode::English);
        assert_eq!(engine.toggle_mode(), InputMode::Vietnamese);
    }

    #[test]
    fn typing_method_can_be_changed() {
        let mut engine = ImeEngine::default();
        engine.set_typing_method(TypingMethod::Vni);
        assert_eq!(engine.typing_method(), TypingMethod::Vni);
    }

    #[test]
    fn telex_replaces_key_sequences_with_vietnamese_characters() {
        assert_eq!(type_word(TypingMethod::Telex, "Tieengs"), "Tiếng");
        assert_eq!(type_word(TypingMethod::Telex, "Vieetj"), "Việt");
        assert_eq!(type_word(TypingMethod::Telex, "dd"), "đ");
    }

    #[test]
    fn vni_replaces_shape_and_tone_keys() {
        assert_eq!(type_word(TypingMethod::Vni, "Tie6ng1"), "Tiếng");
        assert_eq!(type_word(TypingMethod::Vni, "Vie6t5"), "Việt");
        assert_eq!(type_word(TypingMethod::Vni, "d9"), "đ");
    }

    #[test]
    fn english_mode_and_custom_mode_pass_input_through() {
        let mut engine = ImeEngine::default();
        engine.set_mode(InputMode::English);
        assert_eq!(
            engine.feed_char('a'),
            ImeOutput {
                backspaces: 0,
                text: "a".into()
            }
        );

        engine.set_mode(InputMode::Vietnamese);
        engine.set_typing_method(TypingMethod::Custom);
        assert_eq!(
            engine.feed_char('s'),
            ImeOutput {
                backspaces: 0,
                text: "s".into()
            }
        );
    }

    #[test]
    fn modifier_replaces_only_the_previous_composed_character() {
        let mut engine = ImeEngine::default();
        assert_eq!(
            engine.feed_char('a'),
            ImeOutput {
                backspaces: 0,
                text: "a".into()
            }
        );
        assert_eq!(
            engine.feed_char('w'),
            ImeOutput {
                backspaces: 1,
                text: "ă".into()
            }
        );
        assert_eq!(
            engine.feed_char(' '),
            ImeOutput {
                backspaces: 0,
                text: " ".into()
            }
        );
    }

    fn type_word(method: TypingMethod, input: &str) -> String {
        let mut engine = ImeEngine::new(InputMode::Vietnamese, method);
        let mut output = String::new();
        for character in input.chars() {
            let edit = engine.feed_char(character);
            for _ in 0..edit.backspaces {
                output.pop();
            }
            output.push_str(&edit.text);
        }
        output
    }
}
