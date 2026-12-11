//! The scanner behind K-Gen6 (`no_double_cases.rs`): whether a text of Rust source holds a
//! double literal written without a type, such as `1.5`, `1.` or `1e3` (review finding 6a).
//! Comments, strings and character literals are taken out first, so a number in a comment,
//! such as a version, is not found. A point counts only after a decimal number that is not a
//! tuple field, and only when a digit follows it or nothing that could continue a range or a
//! method call. A hexadecimal, octal or binary literal is read whole, so its letter `e` is no
//! exponent. It reads no grammar beyond that.

/// The characters of a source text, read by position.
struct Source {
    chars: Vec<char>,
}

impl Source {
    fn at(&self, index: usize) -> Option<char> {
        self.chars.get(index).copied()
    }

    fn is_at(&self, index: usize, wanted: char) -> bool {
        self.at(index) == Some(wanted)
    }
}

/// `index` moved on by `by`.
fn on(index: usize, by: usize) -> usize {
    index.saturating_add(by)
}

/// Whether `letter` can be part of a word or a number's suffix.
fn is_word_char(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// Where the word or number tail beginning at `start` ends.
fn after_word(source: &Source, start: usize) -> usize {
    let mut index = start;
    while source.at(index).is_some_and(is_word_char) {
        index = on(index, 1);
    }
    index
}

/// Where a `//` comment beginning at `start` ends: at its line's end.
fn after_line_comment(source: &Source, start: usize) -> usize {
    let mut index = start;
    while source.at(index).is_some_and(|letter| letter != '\n') {
        index = on(index, 1);
    }
    index
}

/// Where a `/* */` comment beginning at `start` ends, the comments nested in it included.
fn after_block_comment(source: &Source, start: usize) -> usize {
    let mut depth = 0_usize;
    let mut index = start;
    while let Some(letter) = source.at(index) {
        let is_opening = letter == '/' && source.is_at(on(index, 1), '*');
        let is_closing = letter == '*' && source.is_at(on(index, 1), '/');
        if is_opening {
            depth = depth.saturating_add(1);
        } else if is_closing {
            depth = depth.saturating_sub(1);
        }
        index = on(index, if is_opening || is_closing { 2 } else { 1 });
        if is_closing && depth == 0 {
            return index;
        }
    }
    index
}

/// Where a string whose opening quote is at `start` ends, its escapes passed over.
fn after_string(source: &Source, start: usize) -> usize {
    let mut index = on(start, 1);
    while let Some(letter) = source.at(index) {
        if letter == '"' {
            return on(index, 1);
        }
        index = on(index, if letter == '\\' { 2 } else { 1 });
    }
    index
}

/// Where a raw string ends, `start` being just after its `r`; or `start` again if no quote
/// follows the hashes, as in a raw name such as `r#type`.
fn after_raw_string(source: &Source, start: usize) -> usize {
    let hashes = source
        .chars
        .iter()
        .skip(start)
        .take_while(|letter| **letter == '#')
        .count();
    let quote = on(start, hashes);
    if !source.is_at(quote, '"') {
        return start;
    }
    let mut index = on(quote, 1);
    while source.at(index).is_some() {
        let closes = (1..=hashes).all(|count| source.is_at(on(index, count), '#'));
        if source.is_at(index, '"') && closes {
            return on(index, on(hashes, 1));
        }
        index = on(index, 1);
    }
    index
}

/// Where a character literal whose quote is at `start` ends, or just past the quote of a
/// lifetime or a label.
fn after_quote(source: &Source, start: usize) -> usize {
    if source.is_at(on(start, 1), '\\') {
        let mut index = on(start, 3);
        while source.at(index).is_some_and(|letter| letter != '\'') {
            index = on(index, 1);
        }
        return on(index, 1);
    }
    if source.is_at(on(start, 2), '\'') {
        return on(start, 3);
    }
    on(start, 1)
}

/// A number beginning at `start`: where it ends, and whether it is a double literal.
fn read_number(source: &Source, start: usize) -> (usize, bool) {
    let radix =
        source.is_at(start, '0') && matches!(source.at(on(start, 1)), Some('x' | 'o' | 'b'));
    if radix {
        return (after_word(source, on(start, 2)), false);
    }
    let mut index = start;
    while source
        .at(index)
        .is_some_and(|letter| letter.is_ascii_digit() || letter == '_')
    {
        index = on(index, 1);
    }
    if source.is_at(index, '.') {
        let next = source.at(on(index, 1));
        let is_fraction = next.is_some_and(|letter| letter.is_ascii_digit());
        let continues = next.is_some_and(|letter| letter == '.' || is_word_char(letter));
        return if is_fraction || !continues {
            (after_word(source, on(index, 1)), true)
        } else {
            (index, false)
        };
    }
    if matches!(source.at(index), Some('e' | 'E')) {
        let signed = matches!(source.at(on(index, 1)), Some('+' | '-'));
        let mut digit = on(index, if signed { 2 } else { 1 });
        while source.is_at(digit, '_') {
            digit = on(digit, 1);
        }
        if source
            .at(digit)
            .is_some_and(|letter| letter.is_ascii_digit())
        {
            return (after_word(source, digit), true);
        }
    }
    (after_word(source, index), false)
}

/// One step of the scan from `index`: where the next step begins, and whether a double
/// literal was found here.
fn step(source: &Source, index: usize) -> (usize, bool) {
    let Some(letter) = source.at(index) else {
        return (on(index, 1), false);
    };
    let before = index
        .checked_sub(1)
        .and_then(|previous| source.at(previous));
    let after_range = index.checked_sub(2).is_some_and(|i| source.is_at(i, '.'));
    match letter {
        '/' if source.is_at(on(index, 1), '/') => (after_line_comment(source, index), false),
        '/' if source.is_at(on(index, 1), '*') => (after_block_comment(source, index), false),
        '"' => (after_string(source, index), false),
        '\'' => (after_quote(source, index), false),
        _ if letter.is_ascii_digit() && (before != Some('.') || after_range) => {
            read_number(source, index)
        }
        _ if is_word_char(letter) => {
            let end = after_word(source, index);
            let word: String = source
                .chars
                .iter()
                .skip(index)
                .take(end.saturating_sub(index))
                .collect();
            let is_raw = (word == "r" || word == "br") && matches!(source.at(end), Some('"' | '#'));
            (
                if is_raw {
                    after_raw_string(source, end)
                } else {
                    end
                },
                false,
            )
        }
        _ => (on(index, 1), false),
    }
}

/// Whether `text`, with its comments, strings and character literals taken out, holds a
/// double literal written without a type: a decimal number with a point and a digit after it,
/// a decimal number ending in a bare point, or a decimal number with an exponent.
pub(crate) fn has_double_literal(text: &str) -> bool {
    let source = Source {
        chars: text.chars().collect(),
    };
    let mut index = 0;
    while index < source.chars.len() {
        let (next, found) = step(&source, index);
        if found {
            return true;
        }
        index = next.max(on(index, 1));
    }
    false
}

/// Where the comment, string or character literal beginning at `index` ends, if one begins
/// there; `None` for code, a lifetime or a raw name such as `r#type`.
fn blanked_until(source: &Source, index: usize) -> Option<usize> {
    let letter = source.at(index)?;
    let before = index
        .checked_sub(1)
        .and_then(|previous| source.at(previous));
    let starts_word = !before.is_some_and(is_word_char);
    let end = match letter {
        '/' if source.is_at(on(index, 1), '/') => after_line_comment(source, index),
        '/' if source.is_at(on(index, 1), '*') => after_block_comment(source, index),
        '"' => after_string(source, index),
        '\'' => after_quote(source, index),
        'r' if starts_word => after_raw_string(source, on(index, 1)),
        'b' if starts_word && source.is_at(on(index, 1), 'r') => {
            after_raw_string(source, on(index, 2))
        }
        _ => return None,
    };
    let past_marker = on(index, if letter == 'b' { 2 } else { 1 });
    (end > past_marker).then_some(end)
}

/// `text` with every comment, string and character literal put out of the way as one space,
/// so that what is left is code alone (used by `interface_scan.rs`).
pub(crate) fn code_only(text: &str) -> String {
    let source = Source {
        chars: text.chars().collect(),
    };
    let mut kept = String::new();
    let mut index = 0;
    while let Some(letter) = source.at(index) {
        if let Some(end) = blanked_until(&source, index) {
            kept.push(' ');
            index = end;
        } else {
            kept.push(letter);
            index = on(index, 1);
        }
    }
    kept
}
