//! Shared tokens for numeric fragments and picture trials. Keep trivia in the original text.
//! Used by: the Docket expression, declaration and picture property readers.
use super::Diagnostic;
use std::ops::Range;

#[derive(Clone)]
pub(super) struct Token<'a> {
    pub text: &'a str,
    pub span: Range<usize>,
}

#[derive(Clone)]
pub(super) struct Reader<'a> {
    pub source: &'a str,
    pub next: Token<'a>,
    pub end: usize,
    pub optional_names: bool,
}

impl<'a> Reader<'a> {
    pub(super) fn new(source: &'a str) -> Self {
        Self {
            source,
            next: token(source, 0),
            end: 0,
            optional_names: false,
        }
    }

    // Only extend a token in a name position. Preserve the arithmetic operator
    // in 'total - cost' and the arrow in 'asset->copy'.
    pub(super) fn extend_name(&mut self) {
        if !self.next.text.starts_with(char::is_alphabetic) {
            return;
        }
        let start = self.next.span.start;
        let source = self.source.get(start..).unwrap_or_default();
        let mut end = self.next.text.len();
        while let Some(tail) = source.get(end..).and_then(|s| s.strip_prefix('-'))
            && tail.starts_with(char::is_alphabetic)
        {
            end = end
                .saturating_add(1)
                .saturating_add(prefix(tail, word).len());
        }
        self.next.text = source.get(..end).unwrap_or_default();
        self.next.span.end = start.saturating_add(end);
    }

    pub(super) fn before_number(&self, text: &str) -> bool {
        self.next.text == text
            && token(self.source, self.next.span.end)
                .text
                .starts_with(|c: char| c.is_ascii_digit())
    }

    pub(super) fn starts_with(&self, first: &str, second: &str) -> bool {
        self.next.text == first && token(self.source, self.next.span.end).text == second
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

pub(super) fn word(c: char) -> bool {
    c.is_alphabetic() || c.is_ascii_digit() || c == '_' || ('\u{300}'..='\u{36f}').contains(&c)
}

fn prefix(s: &str, accept: impl Fn(char) -> bool) -> &str {
    s.split_once(|ch| !accept(ch)).map_or(s, |(first, _)| first)
}

pub(super) fn handle(text: &str) -> bool {
    text.starts_with('@') && name(text)
}

pub(super) fn name(text: &str) -> bool {
    bare(text)
        .split('-')
        .all(|part| part.starts_with(char::is_alphabetic) && part.chars().all(word))
}

pub(super) fn bare(text: &str) -> &str {
    text.strip_prefix('@').unwrap_or(text)
}
