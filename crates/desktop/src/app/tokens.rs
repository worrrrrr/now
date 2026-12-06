//! Composer token chips: slash commands and @ mentions become removable chips.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipKind {
    Command,
    Mention,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chip {
    pub start: usize,
    pub end: usize,
    pub kind: ChipKind,
}

impl Chip {
    pub fn text<'a>(&self, input: &'a str) -> &'a str {
        &input[self.start..self.end]
    }
}

/// Tokens that start with '/' or '@' become chips. Offsets are byte ranges
/// into the original input so a chip can be removed without touching the rest.
pub fn chips(input: &str) -> Vec<Chip> {
    let mut chips = Vec::new();
    let mut start = None;
    for (index, character) in input.char_indices() {
        if character.is_whitespace() {
            if let Some(begin) = start.take() {
                push(&mut chips, input, begin, index);
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(begin) = start {
        push(&mut chips, input, begin, input.len());
    }
    chips
}

fn push(chips: &mut Vec<Chip>, input: &str, start: usize, end: usize) {
    let token = &input[start..end];
    let kind = if token.starts_with('/') {
        ChipKind::Command
    } else if token.starts_with('@') {
        ChipKind::Mention
    } else {
        return;
    };
    if token.chars().count() <= 1 {
        return;
    }
    chips.push(Chip { start, end, kind });
}

/// Remove a chip token and one following space, keeping the rest intact.
pub fn remove(input: &str, chip: &Chip) -> String {
    let mut output = String::with_capacity(input.len());
    output.push_str(&input[..chip.start]);
    let mut rest = &input[chip.end..];
    if let Some(stripped) = rest.strip_prefix(' ') {
        rest = stripped;
    }
    output.push_str(rest);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_command_and_mention_tokens() {
        let input = "check /calc factorint 360 and @README.md now";
        let found = chips(input);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].kind, ChipKind::Command);
        assert_eq!(found[0].text(input), "/calc");
        assert_eq!(found[1].kind, ChipKind::Mention);
        assert_eq!(found[1].text(input), "@README.md");
    }

    #[test]
    fn ignores_plain_words_and_bare_markers() {
        assert!(chips("solve x^2 = 4").is_empty());
        assert!(chips("/ @").is_empty());
    }

    #[test]
    fn removes_a_token_without_losing_text() {
        let input = "/calc solve x^2 = 4";
        let found = chips(input);
        assert_eq!(remove(input, &found[0]), "solve x^2 = 4");
        let input = "cast /astro bazi now";
        let found = chips(input);
        assert_eq!(remove(input, &found[0]), "cast bazi now");
    }

    #[test]
    fn handles_thai_and_trailing_tokens() {
        let input = "ดูดวง @Bangkok";
        let found = chips(input);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].text(input), "@Bangkok");
        assert_eq!(remove(input, &found[0]), "ดูดวง ");
    }
}
