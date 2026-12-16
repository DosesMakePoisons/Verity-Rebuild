//! Named cases for listing a file's public items in the function map (build guide M1): an
//! item is public when its visibility is exactly `pub`, whatever words stand between `pub`
//! and its kind, and each is listed as its declaration up to where its body or value starts.

use xtask::maps;

use super::{expect, finish};

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn public_item_cases() {
    let cases: Vec<(&str, &str, Vec<&str>)> = vec![
        (
            "M1 the reviewer's pub async fn is listed",
            "pub async fn settle() {}",
            vec!["pub async fn settle"],
        ),
        (
            "M1 a pub unsafe fn is listed",
            "pub unsafe fn raw(pointer: *const u8) {}",
            vec!["pub unsafe fn raw"],
        ),
        (
            "M1 a pub extern \"C\" fn is listed with its ABI",
            "pub extern \"C\" fn call(value: i32) -> i32 {",
            vec!["pub extern \"C\" fn call"],
        ),
        (
            "M1 a pub unsafe extern \"C\" fn is listed",
            "pub unsafe extern \"C\" fn call() {}",
            vec!["pub unsafe extern \"C\" fn call"],
        ),
        (
            "M1 a pub async unsafe fn is listed",
            "pub async unsafe fn both() {}",
            vec!["pub async unsafe fn both"],
        ),
        (
            "M1 a pub const unsafe fn is listed",
            "pub const unsafe fn fixed() -> u8 { 1 }",
            vec!["pub const unsafe fn fixed"],
        ),
        (
            "M1 a pub safe fn in an extern block is listed",
            "    pub safe fn abs(value: i32) -> i32;",
            vec!["pub safe fn abs"],
        ),
        (
            "M1 a pub static is listed up to its value",
            "pub static COUNT: u32 = 0;",
            vec!["pub static COUNT: u32"],
        ),
        (
            "M1 a pub union is listed",
            "pub union Bits { whole: u32, half: u16 }",
            vec!["pub union Bits"],
        ),
        (
            "M1 a pub unsafe trait is listed",
            "pub unsafe trait Marker {}",
            vec!["pub unsafe trait Marker"],
        ),
        (
            "M1 a pub trait is listed with its bounds",
            "pub trait Shape: Clone {",
            vec!["pub trait Shape: Clone"],
        ),
        (
            "M1 a pub type is listed up to its value",
            "pub type Length = i64;",
            vec!["pub type Length"],
        ),
        (
            "M1 a pub enum is listed",
            "pub enum Side {",
            vec!["pub enum Side"],
        ),
        (
            "M1 a pub struct with no fields is listed",
            "pub struct Unit;",
            vec!["pub struct Unit"],
        ),
        (
            "M1 a pub tuple struct is listed up to its fields",
            "pub struct Wrap(u8);",
            vec!["pub struct Wrap"],
        ),
        (
            "M1 a pub mod declared elsewhere is listed",
            "pub mod inner;",
            vec!["pub mod inner"],
        ),
        (
            "M1 a pub mod with a body is listed",
            "pub mod inner {",
            vec!["pub mod inner"],
        ),
        (
            "M1 a pub use keeps the paths in its braces",
            "pub use crate::a::{b, c};",
            vec!["pub use crate::a::{b, c}"],
        ),
        (
            "M1 a pub use with a rename is listed whole",
            "pub use std::fmt::Display as Shown;",
            vec!["pub use std::fmt::Display as Shown"],
        ),
        (
            "M1 a pub extern crate is listed",
            "pub extern crate alloc;",
            vec!["pub extern crate alloc"],
        ),
    ];
    let mut failures = Vec::new();
    for (case, text, want) in &cases {
        let want: Vec<String> = want.iter().map(|item| (*item).to_owned()).collect();
        expect(&mut failures, case, &maps::public_items(text), &want);
    }
    finish(&failures);
}

#[test]
fn not_public_item_cases() {
    let cases = [
        ("M1 a public field is not an item", "    pub name: String,"),
        (
            "M1 a public field whose name starts with a kind word is not an item",
            "    pub use_count: u32,",
        ),
        (
            "M1 a pub(crate) item is left out until ruled",
            "pub(crate) fn hidden() {}",
        ),
        (
            "M1 a pub(super) item is left out until ruled",
            "pub(super) struct Near;",
        ),
        (
            "M1 a pub(in path) item is left out until ruled",
            "pub(in crate::a) fn scoped() {}",
        ),
        ("M1 a private item is not listed", "fn private() {}"),
        ("M1 pub joined to its kind is not pub", "pubfn joined() {}"),
        (
            "M1 a word that is not a qualifier before the kind is not an item",
            "pub default fn special() {}",
        ),
        (
            "M1 known limit: a declaration after an attribute on its line is missed",
            "#[must_use] pub fn kept() -> u8 { 1 }",
        ),
        (
            "M1 known limit: a declaration whose kind is on the next line is missed",
            "pub\nfn split() {}",
        ),
    ];
    let mut failures = Vec::new();
    for (case, text) in &cases {
        expect(
            &mut failures,
            case,
            &maps::public_items(text),
            &Vec::<String>::new(),
        );
    }
    expect(
        &mut failures,
        "M1 known limit: a declaration-looking line inside a string is listed",
        &maps::public_items("const TEXT: &str = \"\npub fn quoted() {}\n\";"),
        &vec!["pub fn quoted".to_owned()],
    );
    expect(
        &mut failures,
        "M1 items are listed in file order, each from its own line",
        &maps::public_items("pub fn first() {}\nfn hidden() {}\npub static SECOND: u8 = 2;\n"),
        &vec![
            "pub fn first".to_owned(),
            "pub static SECOND: u8".to_owned(),
        ],
    );
    finish(&failures);
}
