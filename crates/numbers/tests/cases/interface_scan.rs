//! The scanner behind the interface cases (`interface_cases.rs`): what a text of Rust source
//! makes visible outside its crate. It works on code alone (`double_scan::code_only` takes out
//! comments, strings and character literals) split into words and marks, and reads only
//! this much grammar:
//!
//! - every `struct`, named or tuple, and each of its fields declared `pub` with no
//!   restriction, as `Struct.field` (or `Struct.0` for a tuple field);
//! - every item declared `pub` with no restriction outside an `impl`, as `kind name`, such
//!   as `fn length_from_bits` or `mod angle`, and inside an inherent `impl` (one with no
//!   `for`), as `Type::kind name`, such as `Length::fn new`.
//!
//! - every trait a type has (`trait_cases.rs`): each name in a `derive(...)` list, joined to
//!   the next `struct` or `enum` however many attributes stand between, and each trait of an
//!   `impl Trait for Type` header, both by the last segment of their path. Every word in the
//!   generic arguments of the trait or of the type is also noted, as `Trait for Type`, so that
//!   `impl From<UnroundedLength> for i128` is held against `UnroundedLength`.
//!
//! `pub(crate)`, `pub(super)` and `pub(in ...)` are not counted: nothing outside the crate
//! can use what they mark. The body of a trait `impl` is passed over: its functions take the
//! trait's visibility, and the traits themselves are compared with the plan instead.

use std::collections::BTreeSet;

use super::double_scan::code_only;

/// What a source text makes visible outside the crate.
#[derive(Debug, Default)]
pub(crate) struct Found {
    pub(crate) public_fields: BTreeSet<String>,
    pub(crate) items: BTreeSet<String>,
    pub(crate) traits: BTreeSet<(String, String)>,
}

/// The words and marks of a text of code, in order.
fn tokens(code: &str) -> Vec<String> {
    let mut list = Vec::new();
    let mut word = String::new();
    for letter in code.chars() {
        let is_word = letter.is_alphanumeric() || letter == '_';
        if is_word {
            word.push(letter);
        } else if !word.is_empty() {
            list.push(std::mem::take(&mut word));
        }
        if !is_word && !letter.is_whitespace() {
            list.push(letter.to_string());
        }
    }
    if !word.is_empty() {
        list.push(word);
    }
    list
}

/// The token at `index`, or nothing past the end.
fn at(list: &[String], index: usize) -> &str {
    list.get(index).map_or("", String::as_str)
}

/// Whether the mark at `index` closes an angle bracket: a `>` not part of `->` or `=>`.
fn closes_angle(list: &[String], index: usize) -> bool {
    let before = index
        .checked_sub(1)
        .map_or("", |previous| at(list, previous));
    at(list, index) == ">" && before != "-" && before != "="
}

/// How the mark at `index` changes the depth of brackets inside a struct's body.
fn depth_change(list: &[String], index: usize) -> i32 {
    match at(list, index) {
        "{" | "(" | "[" | "<" => 1,
        "}" | ")" | "]" => -1,
        ">" if closes_angle(list, index) => -1,
        _ => 0,
    }
}

/// How the token at `index` changes the depth of a group opened by `opening` and closed by
/// `closing`, that kind of bracket alone.
fn group_change(list: &[String], index: usize, (opening, closing): (&str, &str)) -> i32 {
    let word = at(list, index);
    if word == opening {
        return 1;
    }
    let closes = word == closing && (closing != ">" || closes_angle(list, index));
    if closes { -1 } else { 0 }
}

/// Just past the group whose opening mark is at `open`, counting that kind of bracket alone,
/// so that a comparison such as `a < b` in a body cannot unbalance a brace.
fn after_group(list: &[String], open: usize) -> usize {
    let pair = match at(list, open) {
        "{" => ("{", "}"),
        "(" => ("(", ")"),
        "[" => ("[", "]"),
        "<" => ("<", ">"),
        _ => return open.saturating_add(1),
    };
    let mut depth = 0_i32;
    let mut index = open;
    while index < list.len() {
        depth = depth.saturating_add(group_change(list, index, pair));
        index = index.saturating_add(1);
        if depth <= 0 {
            return index;
        }
    }
    index
}

/// The first index from `start` holding one of `marks`, or the end.
fn find(list: &[String], start: usize, marks: &[&str]) -> usize {
    (start..list.len())
        .find(|index| marks.contains(&at(list, *index)))
        .unwrap_or(list.len())
}

/// Whether the word at `index` is `pub` with no restriction after it.
fn is_open_pub(list: &[String], index: usize) -> bool {
    at(list, index) == "pub" && at(list, index.saturating_add(1)) != "("
}

/// The first index of each field of a struct's body, from `start` to `end`, split at commas
/// outside any bracket.
fn field_starts(list: &[String], start: usize, end: usize) -> Vec<usize> {
    let mut starts = vec![start];
    let mut depth = 0_i32;
    for index in start..end {
        depth = depth.saturating_add(depth_change(list, index));
        if depth == 0 && at(list, index) == "," {
            starts.push(index.saturating_add(1));
        }
    }
    starts.into_iter().filter(|first| *first < end).collect()
}

/// The declared variants of a fieldless enum in source order, skipping their attributes.
pub(crate) fn enum_variants(text: &str, name: &str) -> Vec<String> {
    let list = tokens(&code_only(text));
    let Some(start) = list
        .windows(3)
        .position(|words| words == ["enum", name, "{"])
    else {
        return Vec::new();
    };
    let open = start.saturating_add(2);
    let end = after_group(&list, open).saturating_sub(1);
    field_starts(&list, open.saturating_add(1), end)
        .into_iter()
        .map(|first| at(&list, past_attributes(&list, first)).to_owned())
        .collect()
}

/// The index of a field's first word past its attributes, from `first`.
fn past_attributes(list: &[String], first: usize) -> usize {
    let mut index = first;
    while at(list, index) == "#" {
        index = after_group(list, index.saturating_add(1));
    }
    index
}

/// Notes each open `pub` field of the struct whose word `struct` is at `word`; hands back the
/// index just past the struct.
fn read_struct(list: &[String], word: usize, found: &mut Found) -> usize {
    let name = at(list, word.saturating_add(1)).to_owned();
    let opening = find(list, word.saturating_add(2), &["{", "(", ";"]);
    if at(list, opening) == ";" {
        return opening;
    }
    let end = after_group(list, opening);
    let is_tuple = at(list, opening) == "(";
    let starts = field_starts(list, opening.saturating_add(1), end.saturating_sub(1));
    for (place, first) in starts.into_iter().enumerate() {
        let index = past_attributes(list, first);
        let field = if is_tuple {
            place.to_string()
        } else {
            at(list, index.saturating_add(1)).to_owned()
        };
        if is_open_pub(list, index) {
            found.public_fields.insert(format!("{name}.{field}"));
        }
    }
    end
}

/// Whether `word` qualifies a function rather than naming the kind of item, `next` being the
/// word after it: `unsafe`, `async`, `extern`, and `const` before one of those or `fn`.
fn is_qualifier(word: &str, next: &str) -> bool {
    match word {
        "unsafe" | "async" | "extern" => true,
        "const" => matches!(next, "fn" | "unsafe" | "async" | "extern"),
        _ => false,
    }
}

/// The kind and name of the item declared from `start`, just past its `pub`.
fn item_after(list: &[String], start: usize) -> (String, String) {
    let mut index = start;
    while is_qualifier(at(list, index), at(list, index.saturating_add(1))) {
        index = index.saturating_add(1);
    }
    (
        at(list, index).to_owned(),
        at(list, index.saturating_add(1)).to_owned(),
    )
}

/// The type an inherent `impl` header from `start` to `end` is for, or `None` for a trait
/// `impl`: the last word before the type's own generic arguments.
fn impl_owner(list: &[String], start: usize, end: usize) -> Option<String> {
    let index = if at(list, start) == "<" {
        after_group(list, start)
    } else {
        start
    };
    if (index..end).any(|word| at(list, word) == "for") {
        return None;
    }
    let stop = find(list, index, &["<", "{", "where"]).min(end);
    let is_name = |word: &&str| {
        !word.is_empty()
            && word
                .chars()
                .all(|letter| letter.is_alphanumeric() || letter == '_')
    };
    (index..stop)
        .rev()
        .map(|word| at(list, word))
        .find(is_name)
        .map(str::to_owned)
}

/// Whether `word` could name a type or a trait.
fn is_name(word: &str) -> bool {
    !word.is_empty()
        && word
            .chars()
            .all(|letter| letter.is_alphanumeric() || letter == '_')
}

/// The last name from `start` up to the first `<` or `stop`, and the index of that `<` or stop.
fn last_name_before_arguments(list: &[String], start: usize, stop: usize) -> (String, usize) {
    let arguments = find(list, start, &["<"]).min(stop);
    let name = (start..arguments)
        .rev()
        .map(|word| at(list, word))
        .find(|word| is_name(word));
    (name.unwrap_or("").to_owned(), arguments)
}

/// Notes the trait of a trait `impl` whose header runs from `start` to `end`, for the type it
/// is for, and for every word in the generic arguments of either.
fn note_trait_impl(list: &[String], (start, end): (usize, usize), found: &mut Found) {
    let begin = if at(list, start) == "<" {
        after_group(list, start)
    } else {
        start
    };
    let word_for = find(list, begin, &["for"]).min(end);
    let type_end = find(list, word_for, &["where"]).min(end);
    let (name, trait_arguments) = last_name_before_arguments(list, begin, word_for);
    let (owner, type_arguments) =
        last_name_before_arguments(list, word_for.saturating_add(1), type_end);
    found.traits.insert((owner.clone(), name.clone()));
    let named = (trait_arguments..word_for)
        .chain(type_arguments..type_end)
        .map(|word| at(list, word));
    for word in named.filter(|word| is_name(word) && *word != owner) {
        found
            .traits
            .insert((word.to_owned(), format!("{name} for {owner}")));
    }
}

/// Reads a `derive(...)` list whose word is at `word` into `pending`; hands back the index
/// just past it.
fn read_derive(list: &[String], word: usize, pending: &mut Vec<String>) -> usize {
    let opening = word.saturating_add(1);
    let close = after_group(list, opening);
    let inside = (opening.saturating_add(1), close.saturating_sub(1));
    for first in field_starts(list, inside.0, inside.1) {
        let stop = find(list, first, &[","]).min(inside.1);
        pending.push(last_name_before_arguments(list, first, stop).0);
    }
    close
}

/// Reads the `struct` or `enum` whose word is at `word`, giving it the traits `pending`
/// derives; hands back the index to go on from.
fn read_type(list: &[String], word: usize, pending: &mut Vec<String>, found: &mut Found) -> usize {
    let name = at(list, word.saturating_add(1)).to_owned();
    for derived in pending.drain(..) {
        found.traits.insert((name.clone(), derived));
    }
    if at(list, word) == "struct" {
        read_struct(list, word, found)
    } else {
        word.saturating_add(2)
    }
}

/// Reads an `impl` whose word is at `word`: the items of an inherent one, for its type; hands
/// back the index just past its body.
fn read_impl(list: &[String], word: usize, found: &mut Found) -> usize {
    let opening = find(list, word, &["{"]);
    let close = after_group(list, opening);
    let owner = impl_owner(list, word.saturating_add(1), opening);
    if owner.is_none() {
        note_trait_impl(list, (word.saturating_add(1), opening), found);
    }
    if let Some(owner) = owner {
        read_items(
            list,
            (opening.saturating_add(1), close.saturating_sub(1)),
            Some(&owner),
            found,
        );
    }
    close
}

/// Notes the open `pub` item at `index`, if there is one, named for `owner`.
fn note_item(list: &[String], index: usize, owner: Option<&str>, found: &mut Found) {
    if !is_open_pub(list, index) {
        return;
    }
    let (kind, name) = item_after(list, index.saturating_add(1));
    let item = owner.map_or_else(
        || format!("{kind} {name}"),
        |owner| format!("{owner}::{kind} {name}"),
    );
    found.items.insert(item);
}

/// Reads the code from `start` to `end`: each open `pub` item, named for `owner` inside an
/// inherent `impl`, and the fields of every struct.
fn read_items(
    list: &[String],
    (start, end): (usize, usize),
    owner: Option<&str>,
    found: &mut Found,
) {
    let mut index = start;
    let mut pending = Vec::new();
    while index < end {
        let is_derive = at(list, index) == "derive" && at(list, index.saturating_add(1)) == "(";
        index = match at(list, index) {
            "impl" => read_impl(list, index, found),
            "struct" | "enum" => read_type(list, index, &mut pending, found),
            "derive" if is_derive => read_derive(list, index, &mut pending),
            _ => {
                note_item(list, index, owner, found);
                index.saturating_add(1)
            }
        };
    }
}

/// What the source `text` makes visible outside the crate, added to `found`.
pub(crate) fn scan(text: &str, found: &mut Found) {
    let list = tokens(&code_only(text));
    read_items(&list, (0, list.len()), None, found);
}
