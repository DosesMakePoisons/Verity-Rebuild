//! Source ranges for numeric fragments. Keep trivia in the original text.
//! Used by: the Docket expression and declaration readers.
use super::{Diagnostic, Span};

#[derive(Clone)]
pub(super) struct Token<'a> {
    pub text: &'a str,
    pub span: Span,
}

pub(super) struct Reader<'a> {
    pub source: &'a str,
    pub next: Token<'a>,
    pub end: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(source: &'a str) -> Self {
        Self {
            source,
            next: token(source, 0),
            end: 0,
        }
    }

    pub(super) fn take(&mut self) -> Token<'a> {
        self.end = self.next.span.end;
        std::mem::replace(&mut self.next, token(self.source, self.end))
    }

    pub(super) fn eat(&mut self, text: &str) -> bool {
        if self.next.text != text {
            return false;
        }
        self.take();
        true
    }

    pub(super) fn need(&mut self, text: &str) -> Result<(), Diagnostic> {
        if self.eat(text) {
            return Ok(());
        }
        Err(self.error(format!("Add ‘{text}’ here.")))
    }

    pub(super) fn error(&self, why: impl Into<String>) -> Diagnostic {
        Diagnostic::at(self.source, self.next.span.clone(), why)
    }
}

fn token(source: &str, offset: usize) -> Token<'_> {
    let mut rest = source.get(offset..).unwrap_or_default().trim_start();
    while rest.starts_with("//") {
        rest = rest
            .split_once('\n')
            .map_or("", |(_, after)| after.trim_start());
    }
    let start = source.len().saturating_sub(rest.len());
    let text = match rest.chars().next() {
        None => "",
        Some('@') => prefix(rest, |c| word(c) || c == '-' || c == '@'),
        Some(c) if c.is_ascii_digit() => prefix(rest, |ch| ch.is_ascii_digit() || ch == '.'),
        Some(c) if c.is_alphabetic() => prefix(rest, word),
        Some(c) => rest.get(..c.len_utf8()).unwrap_or_default(),
    };
    Token {
        text,
        span: start..start.saturating_add(text.len()),
    }
}

fn word(c: char) -> bool {
    c.is_alphabetic() || c.is_ascii_digit() || c == '_' || ('\u{300}'..='\u{36f}').contains(&c)
}

fn prefix(s: &str, accept: impl Fn(char) -> bool) -> &str {
    s.split_once(|ch| !accept(ch)).map_or(s, |(first, _)| first)
}

pub(super) fn handle(text: &str) -> bool {
    text.strip_prefix('@').is_some_and(|body| {
        body.split('-')
            .all(|part| part.starts_with(char::is_alphabetic) && part.chars().all(word))
    })
}
