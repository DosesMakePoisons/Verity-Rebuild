//! Count Rust lines containing code for H9. Comments can nest or share a line with
//! code. Comment delimiters inside literals are data, even on the next line.
//! Used by: `hygiene::check_length`.

use std::str::Chars;

#[derive(Default)]
enum State {
    #[default]
    Code,
    Block(usize),
    String,
    Raw(usize),
}

pub(super) fn lines(text: &str) -> usize {
    let mut state = State::Code;
    text.lines().filter(|line| state.has_code(line)).count()
}

impl State {
    fn has_code(&mut self, line: &str) -> bool {
        if line.trim().is_empty() {
            return false;
        }
        let mut code = matches!(self, Self::String | Self::Raw(_));
        let mut chars = line.chars();
        while let Some(c) = chars.next() {
            code |= self.advance(c, &mut chars);
        }
        code
    }

    // Report a code token and keep scanning for the state at the next line.
    fn advance(&mut self, c: char, chars: &mut Chars<'_>) -> bool {
        match (&mut *self, c) {
            (Self::Block(depth), '/') if take(chars, '*') => {
                *depth = depth.saturating_add(1);
            }
            (Self::Block(1), '*') if take(chars, '/') => *self = Self::Code,
            (Self::Block(depth), '*') if take(chars, '/') => {
                *depth = depth.saturating_sub(1);
            }
            (Self::String, '\\') => {
                chars.next();
            }
            (Self::String, '"') => *self = Self::Code,
            (Self::Raw(hashes), '"') if take_hashes(chars, *hashes) => {
                *self = Self::Code;
            }
            (Self::Code, '/') if take(chars, '/') => *chars = "".chars(),
            (Self::Code, '/') if take(chars, '*') => *self = Self::Block(1),
            (Self::Code, _) if !c.is_whitespace() => {
                self.literal(c, chars);
                return true;
            }
            _ => {}
        }
        false
    }

    fn literal(&mut self, c: char, chars: &mut Chars<'_>) {
        match c {
            '"' => *self = Self::String,
            '\'' => skip_character(chars),
            // Also reached at the r in byte and C raw strings.
            'r' => *self = raw_or_code(chars),
            _ => {}
        }
    }
}

fn raw_or_code(chars: &mut Chars<'_>) -> State {
    let after_r = chars.as_str();
    let after_hashes = after_r.trim_start_matches('#');
    if let Some(body) = after_hashes.strip_prefix('"') {
        *chars = body.chars();
        State::Raw(after_r.len().saturating_sub(after_hashes.len()))
    } else {
        State::Code
    }
}

fn take(chars: &mut Chars<'_>, wanted: char) -> bool {
    if chars.as_str().starts_with(wanted) {
        chars.next();
        return true;
    }
    false
}

fn take_hashes(chars: &mut Chars<'_>, count: usize) -> bool {
    (0..count).all(|_| take(chars, '#'))
}

// Consume quotes and escapes in character literals without eating a lifetime.
// Longer numeric escapes cannot contain a quote or a comment delimiter.
fn skip_character(chars: &mut Chars<'_>) {
    let mut probe = chars.clone();
    if probe.next() == Some('\\') {
        probe.next();
    }
    if take(&mut probe, '\'') {
        *chars = probe;
    }
}
