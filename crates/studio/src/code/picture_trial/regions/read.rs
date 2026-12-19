//! One named Boolean result or one read-only space question at a time.
//! Used by: the trial command reader.
use super::{Boolean, Check, Combination, Diagnostic, Draft, Preview, Scope, Space};
use crate::code::tokens::{Reader, name};
use verity_document::Identity;

impl Draft {
    /// Try `subtract frame: opening from plate`, then `apply: frame` or `merge copy: frame`.
    /// Used by: one-time shape commands and live shape definitions.
    /// # Errors
    /// Reject unsupported or missing sources, conflicting names and extra instructions.
    pub fn preview_boolean(&self, source: &str) -> Check<Preview> {
        let mut input = start(source)?;
        let verb = input.next.text.to_ascii_lowercase();
        if matches!(verb.as_str(), "apply" | "path") {
            return self.read_conversion(&mut input, verb == "path");
        }
        let operation = match verb.as_str() {
            "combine" | "union" | "merge" => Boolean::Union,
            "intersect" => Boolean::Intersect,
            "subtract" => Boolean::Subtract,
            "exclude" => Boolean::Exclude,
            _ => {
                return Err(input
                    .error("Choose combine, merge, intersect, subtract, exclude, apply or path."));
            }
        };
        input.take();
        input.extend_name();
        if input.end == input.next.span.start || !name(input.next.text) {
            return Err(input.error("Give the result a name, for example badge."));
        }
        let result = input.take();
        input.need(":")?;
        let preview = if verb == "merge" {
            self.merge(result.text, &self.selection(&mut input)?)
        } else {
            self.combine(result.text, self.operands(&mut input, operation)?)
        };
        preview.map_err(|e| Diagnostic::at(source, result.span, e.reason))
    }

    fn read_conversion(&self, input: &mut Reader<'_>, path: bool) -> Check<Preview> {
        input.take();
        input.need(":")?;
        let start = input.next.span.start;
        let id = self.shape_source(input)?;
        finish(input)?;
        let result = if path {
            self.convert_to_path(id)
        } else {
            self.apply_boolean(id)
        };
        result.map_err(|e| Diagnostic::at(input.source, start..input.end, e.reason))
    }

    fn operands(&self, input: &mut Reader<'_>, operation: Boolean) -> Check<Combination> {
        let a = self.shape_source(input)?;
        let remove = operation == Boolean::Subtract;
        input.need(if remove { "from" } else { "&" })?;
        let b = self.shape_source(input)?;
        finish(input)?;
        let (first, second) = if remove { (b, a) } else { (a, b) };
        Ok(Combination {
            operation,
            first,
            second,
        })
    }

    /// Ask `negative space in page: a & b` or substitute a named frame for page.
    /// Used by: read-only Docket queries.
    /// # Errors
    /// Reject invalid boundaries, unavailable geometry or extra text.
    pub fn query_space(&self, source: &str) -> Check<Space> {
        let mut input = start(source)?;
        input.need("negative")?;
        input.need("space")?;
        input.need("in")?;
        let span = input.next.span.clone();
        let scope = if input.eat("page") {
            Scope::Page
        } else {
            Scope::Inside(self.shape_source(&mut input)?)
        };
        input.need(":")?;
        let sources = self.selection(&mut input)?;
        self.negative_space(scope, &sources)
            .map_err(|why| Diagnostic::at(source, span, why))
    }

    /// Ask `gap between a & b` for clearance and overlap. Used by: Docket queries.
    /// # Errors
    /// Refuse unavailable shapes and invalid distances.
    pub fn query_gap(&self, source: &str) -> Check<super::Clearance> {
        let mut input = start(source)?;
        input.need("gap")?;
        input.need("between")?;
        let start = input.next.span.start;
        let pair = self.operands(&mut input, Boolean::Intersect)?;
        self.clearance(pair.first, pair.second)
            .map_err(|why| Diagnostic::at(source, start..input.end, why))
    }

    /// Ask `holes in badge` for enclosed empty areas. Used by: cutout inspection.
    /// # Errors
    /// Refuse unavailable shapes or an overly fragmented complement.
    pub fn query_holes(&self, source: &str) -> Check<super::Region> {
        let mut input = start(source)?;
        input.need("holes")?;
        input.need("in")?;
        let start = input.next.span.start;
        let id = self.shape_source(&mut input)?;
        finish(&input)?;
        self.region(id)
            .and_then(|shape| shape.holes())
            .map_err(|why| Diagnostic::at(source, start..input.end, why))
    }

    fn selection(&self, input: &mut Reader<'_>) -> Check<Vec<Identity>> {
        let mut sources = vec![self.shape_source(input)?];
        while input.eat("&") {
            sources.push(self.shape_source(input)?);
        }
        finish(input)?;
        Ok(sources)
    }

    fn shape_source(&self, input: &mut Reader<'_>) -> Check<Identity> {
        input.extend_name();
        let id = self
            .id(input.next.text)
            .ok_or_else(|| input.error("Choose a named shape in this draft."))?;
        if self.compound(id).is_none() {
            self.region(id).map_err(|why| input.error(why))?;
        }
        input.take();
        Ok(id)
    }
}

fn start(source: &str) -> Check<Reader<'_>> {
    let input = Reader::new(source);
    if source.len() > 65_536 {
        return Err(input.error("Choose a shorter group of shapes."));
    }
    Ok(input)
}

fn finish(input: &Reader<'_>) -> Check<()> {
    if input.next.text.is_empty() {
        return Ok(());
    }
    Err(input.error("Use one shape command at a time."))
}
