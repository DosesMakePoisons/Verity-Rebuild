//! A single, fixed-order docket. All spans are byte offsets into the original draft.
use super::{Diagnostic, units};
use std::ops::Range;
use verity_document::{
    Contraction, DocketPagination, Facing, Identity, NumberStyle, Numbering, Opening, Overflow,
    PageSize, Visibility,
};
use verity_numbers::length::Length;

type Result<T> = std::result::Result<T, Diagnostic>;

pub(super) struct Field<T> {
    pub value: T,
    pub span: Range<usize>,
}

pub(super) struct Page {
    pub keyword: Range<usize>,
    pub id: Option<Field<Identity>>,
    pub size: PageSize,
    pub width: Range<usize>,
    pub height: Range<usize>,
    pub format: Field<Option<Identity>>,
}

pub(super) struct Draft {
    pub id: Field<Identity>,
    pub name: Field<String>,
    pub policy: DocketPagination,
    pub links: Vec<Field<Option<Identity>>>,
    pub pages: Vec<Page>,
    pub close: Range<usize>,
}

#[derive(Clone)]
struct Parser<'a> {
    source: &'a str,
    rest: &'a str,
}

pub(super) fn parse(source: &str, prior: DocketPagination) -> Result<Draft> {
    let mut input = Parser {
        source,
        rest: source,
    };
    input.expect("docket")?;
    let id = input.identity("#d")?;
    let name = input.name()?;
    input.expect("{")?;
    let (policy, links) = input.policy(prior)?;
    let mut pages = Vec::new();
    while input.rest.trim_start().starts_with("page") {
        pages.push(input.page()?);
    }
    let close = input.expect("}")?;
    let tail = input.token();
    if !tail.value.is_empty() {
        return Err(Diagnostic::at(
            source,
            tail.span,
            "Unexpected text after docket",
        ));
    }
    Ok(Draft {
        id,
        name,
        policy,
        links,
        pages,
        close,
    })
}

impl<'a> Parser<'a> {
    fn choice<T>(&mut self, key: &str, parse: impl FnOnce(&str) -> Option<T>) -> Result<T> {
        self.expect(key)?;
        self.expect(":")?;
        let field = self.token();
        parse(field.value)
            .ok_or_else(|| Diagnostic::at(self.source, field.span, format!("Invalid {key}")))
    }

    fn link(&mut self, empty: &str) -> Result<Field<Option<Identity>>> {
        if self.rest.trim_start().starts_with(empty) {
            return Ok(Field {
                value: None,
                span: self.expect(empty)?,
            });
        }
        let id = self.identity("#fmt")?;
        Ok(Field {
            value: Some(id.value),
            span: id.span,
        })
    }

    fn policy(
        &mut self,
        mut p: DocketPagination,
    ) -> Result<(DocketPagination, Vec<Field<Option<Identity>>>)> {
        p.facing = self.choice("facing", |v| match v {
            "first-right" => Some(Facing::FirstRight),
            "first-left" => Some(Facing::FirstLeft),
            "single" => Some(Facing::Single),
            _ => None,
        })?;
        if self.rest.trim_start().starts_with("first_number") {
            p.numbering = self.choice("first_number", |s| match Numbering::parse(s)? {
                n @ Numbering::Start(_) => Some(n),
                Numbering::Continue | Numbering::Restart => None,
            })?;
            return Ok((p, vec![]));
        }
        p.numbering = self.choice("numbering", Numbering::parse)?;
        p.number_style = self.choice("number_style", NumberStyle::parse)?;
        p.opening_page = self.choice("opening_page", Opening::parse)?;
        p.folio_visibility = self.choice("folio_visibility", Visibility::parse)?;
        p.overflow = self.choice("overflow", Overflow::parse)?;
        p.contraction = self.choice("contraction", Contraction::parse)?;
        self.expect("opening_format")?;
        self.expect(":")?;
        let first = self.link("inherit")?;
        self.expect("continuation_format")?;
        self.expect(":")?;
        let other = self.link("inherit")?;
        p.opening_format = first.value;
        p.continuation_format = other.value;
        Ok((p, vec![first, other]))
    }
    fn offset(&self) -> usize {
        self.source.len().saturating_sub(self.rest.len())
    }

    fn token(&mut self) -> Field<&'a str> {
        self.rest = self.rest.trim_start();
        let start = self.offset();
        let word = |c: char| c.is_alphanumeric() || matches!(c, '#' | '_' | '-' | '.');
        let end = match self.rest.chars().next() {
            None => 0,
            Some(c) if word(c) => self.rest.find(|ch| !word(ch)).unwrap_or(self.rest.len()),
            Some(c) => c.len_utf8(),
        };
        let (value, rest) = self.rest.split_at(end);
        self.rest = rest;
        Field {
            value,
            span: start..self.offset(),
        }
    }

    fn expect(&mut self, wanted: &str) -> Result<Range<usize>> {
        let t = self.token();
        if t.value != wanted {
            return Err(Diagnostic::at(
                self.source,
                t.span,
                format!("Expected {wanted}"),
            ));
        }
        Ok(t.span)
    }

    fn identity(&mut self, prefix: &str) -> Result<Field<Identity>> {
        let t = self.token();
        let id = t
            .value
            .strip_prefix(prefix)
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse().ok())
            .and_then(Identity::new);
        let value = id.ok_or_else(|| {
            Diagnostic::at(
                self.source,
                t.span.clone(),
                format!("Expected {prefix} followed by a decimal identity"),
            )
        })?;
        Ok(Field {
            value,
            span: t.span,
        })
    }

    fn name(&mut self) -> Result<Field<String>> {
        let start = self.expect("\"")?.start;
        let mut value = String::new();
        while let Some(c) = self.name_char(start)? {
            value.push(c);
        }
        Ok(Field {
            value,
            span: start..self.offset(),
        })
    }

    fn name_char(&mut self, start: usize) -> Result<Option<char>> {
        match self.pop() {
            Some('"') => Ok(None),
            Some('\\') => self.escape().map(Some),
            Some(c) => Ok(Some(c)),
            None => Err(Diagnostic::at(
                self.source,
                start..self.offset(),
                "Unclosed docket name",
            )),
        }
    }

    fn pop(&mut self) -> Option<char> {
        let mut chars = self.rest.chars();
        let c = chars.next()?;
        self.rest = chars.as_str();
        Some(c)
    }

    fn escape(&mut self) -> Result<char> {
        let start = self.offset().saturating_sub(1);
        match self.pop() {
            Some(c @ ('"' | '\\')) => Ok(c),
            _ => Err(Diagnostic::at(
                self.source,
                start..self.offset(),
                "Only quotes and backslashes may be escaped",
            )),
        }
    }

    fn dimension(&mut self) -> Result<Field<Length>> {
        let Field {
            value: raw,
            mut span,
        } = self.token();
        let mut probe = self.clone();
        let unit = probe.token();
        if raw.ends_with(|c: char| c.is_ascii_digit())
            && units::PhysicalUnit::parse(unit.value).is_some()
        {
            span.end = unit.span.end;
            self.rest = probe.rest;
        }
        let field = self
            .source
            .get(span.clone())
            .ok_or_else(|| Diagnostic::at(self.source, span.clone(), "Invalid length range"))?;
        let value =
            units::length(field).map_err(|e| Diagnostic::at(self.source, span.clone(), e))?;
        Ok(Field { value, span })
    }

    fn paper(&mut self) -> Result<(Field<Length>, Field<Length>)> {
        let mut probe = self.clone();
        let first = probe.token();
        let preset = match first.value {
            "A4" => Some(super::Paper::A4),
            "Letter" => Some(super::Paper::Letter),
            "US" => {
                probe.expect("Letter")?;
                Some(super::Paper::Letter)
            }
            _ => None,
        };
        if let Some(paper) = preset {
            self.rest = probe.rest;
            let span = first.span.start..self.offset();
            let size = paper
                .size()
                .map_err(|e| Diagnostic::at(self.source, span.clone(), e))?;
            return Ok((
                Field {
                    value: size.width,
                    span: span.clone(),
                },
                Field {
                    value: size.height,
                    span,
                },
            ));
        }
        let width = self.dimension()?;
        let across = self.token();
        if !matches!(across.value, "x" | "×") {
            return Err(Diagnostic::at(
                self.source,
                across.span,
                "Expected x or × between dimensions",
            ));
        }
        let height = self.dimension()?;
        Ok((width, height))
    }

    fn page(&mut self) -> Result<Page> {
        let keyword = self.expect("page")?;
        let id = if self.rest.trim_start().starts_with('{') {
            None
        } else {
            Some(self.identity("#p")?)
        };
        self.expect("{")?;
        self.expect("size")?;
        self.expect(":")?;
        let (width, height) = self.paper()?;
        self.expect(",")?;
        self.expect("format")?;
        self.expect(":")?;
        let format = self.link("none")?;
        self.expect("}")?;
        Ok(Page {
            keyword,
            id,
            size: PageSize {
                width: width.value,
                height: height.value,
            },
            width: width.span,
            height: height.span,
            format,
        })
    }
}
