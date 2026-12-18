//! Caption exchange version one. Only Door can accept a reviewed proposal.
//! Used by: the command-line tool.
use std::{fs, io, path::Path};
use verity_door::caption::{self, Edit, seal};

#[derive(Clone, Copy)]
pub(super) enum Request<'a> {
    View(u64),
    Length(&'a str),
    Measure(verity_door::measure::Change<'a>, Option<&'a str>),
    Review(&'a Path, &'a str, Option<&'a str>),
}

fn invalid() -> io::Error {
    io::Error::other("Invalid caption view")
}

fn body(id: u64, text: &str) -> String {
    format!(
        "writable\tcaption.{id}\t{text}\ncomputed\tbytes.{id}\t{}\n",
        text.len()
    )
}

fn view(path: &Path, id: u64) -> io::Result<String> {
    let bytes = fs::read(path)?;
    let fields = body(id, &caption::read(&bytes, id)?);
    let records = seal(&bytes);
    let digest = seal(fields.as_bytes());
    Ok(format!("verity-caption-1\t{records}\t{digest}\n{fields}"))
}

fn change(path: &Path, input: &str, actor: &str, approval: Option<&str>) -> io::Result<String> {
    if input.starts_with(verity_door::measure::PROFILE) {
        return verity_door::measure::proposal(path, input, actor, approval);
    }
    let (head, fields) = input.split_once('\n').ok_or_else(invalid)?;
    let (expected, digest) = head
        .strip_prefix("verity-caption-1\t")
        .and_then(|s| s.split_once('\t'))
        .ok_or_else(invalid)?;
    let (key, rest) = fields
        .strip_prefix("writable\tcaption.")
        .and_then(|s| s.split_once('\t'))
        .ok_or_else(invalid)?;
    let id = key.parse::<u64>().map_err(|_| invalid())?;
    let (text, computed) = rest.split_once('\n').ok_or_else(invalid)?;
    let review = caption::preview(path, expected, Edit { id, text, actor })?;
    let before = review.before();
    let original = body(id, before);
    if digest != seal(original.as_bytes()) || key != id.to_string() {
        return Err(invalid());
    }
    if computed != format!("computed\tbytes.{id}\t{}\n", before.len()) {
        return Err(io::Error::other(format!(
            "Byte count for caption.{id} is computed. Edit caption.{id}."
        )));
    }
    let destination = seal(std::path::absolute(path)?.as_os_str().as_encoded_bytes());
    let token = seal(format!("{destination}\n{actor}\n{input}").as_bytes());
    match approval {
        None => Ok(format!(
            "actor\t{actor}\ncaption.{id}\t{before}\t{text}\nconfirm\t{token}\n"
        )),
        Some(value) if value == token => {
            review.accept()?;
            Ok(format!("accepted\tcaption.{id}\n"))
        }
        Some(_) => Err(io::Error::other("Preview token differs")),
    }
}

pub(super) fn run(path: &Path, request: Request<'_>) -> io::Result<String> {
    match request {
        Request::Measure(change, token) => verity_door::measure::review(path, change, token),
        Request::Length(name) => verity_door::measure::view(&fs::read(path)?, name),
        Request::View(id) => view(path, id),
        Request::Review(file, actor, approval) => {
            change(path, &fs::read_to_string(file)?, actor, approval)
        }
    }
}
