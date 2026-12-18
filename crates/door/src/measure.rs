//! Named positive whole millimetres stored beside a magazine's native objects.
//! Used by: command-line review and generated desktop fields.
use crate::caption::seal;
use std::{fs, io, path::Path};
use verity_record::{
    fingerprint,
    magazine::{self, Parts},
};

/// Namespace for an authored length in millimetres.
/// Used by: fields enumerating the available measurements.
pub const PREFIX: &str = "optional/exchange/mm/";

/// A host request. The actor is a declared label, not authentication.
/// Used by: trusted callers choosing whether to confirm.
#[derive(Clone, Copy)]
pub struct Change<'a> {
    /// Identifier from the reader.
    pub name: &'a str,
    /// Canonical decimal whole millimetres.
    pub value: &'a str,
    /// Tool requesting this change.
    pub actor: &'a str,
}

fn number(s: &str) -> io::Result<u32> {
    let n = s
        .parse::<std::num::NonZeroU32>()
        .map_err(|_| io::Error::other("invalid_mm"))?;
    if s != n.to_string() {
        return Err(io::Error::other("noncanonical_mm"));
    }
    Ok(n.get())
}

fn key(name: &str) -> io::Result<String> {
    if !(1..=48).contains(&name.len())
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(io::Error::other("invalid_measure_name"));
    }
    Ok(format!("{PREFIX}{name}"))
}

/// Return the authoritative value or a checked absence.
/// # Errors
/// Rejects malformed names and values instead of treating corruption as absence.
/// Used by: generated desktop fields and command-line previews.
pub fn read(parts: &Parts, name: &str) -> io::Result<Option<u32>> {
    parts
        .get(&key(name)?)
        .map(|v| {
            let s = std::str::from_utf8(v).map_err(|_| io::Error::other("invalid_mm"))?;
            number(s)
        })
        .transpose()
}

/// Preview or confirm one length and its actor on an exact base.
/// # Errors
/// Refuses malformed, unchanged, stale or locked saves.
/// Used by: the command-line tool and desktop recovery checks.
pub fn review(path: &Path, change: Change<'_>, approval: Option<&str>) -> io::Result<String> {
    checked(path, change, approval, None)
}

/// Marker for a sealed outside measurement proposal.
/// Used by: command-line routing.
pub const PROFILE: &str = "verity-mm-1\t";

fn render(base: &str, name: &str, old: u32, value: &str) -> String {
    let fields =
        |n: &str| format!("writable\tmm.{name}\t{n}\ncomputed\tmicrometres.{name}\t{old}000\n");
    let digest = seal(fields(&old.to_string()).as_bytes());
    format!("{PROFILE}{base}\t{digest}\n{}", fields(value))
}

/// Read an existing value without creating it.
/// # Errors
/// Reject missing measurements, unsupported attachment names and unknown envelope versions.
/// Used by: the reader view command.
pub fn view(bytes: &[u8], name: &str) -> io::Result<String> {
    let (_, parts) = magazine::read(bytes)?;
    crate::extensions::present(&parts)?;
    let old = read(&parts, name)?.ok_or_else(|| io::Error::other("missing_mm"))?;
    Ok(render(&seal(bytes), name, old, &old.to_string()))
}

/// Compare only against a replay of the exact generation used for review.
/// # Errors
/// Reject altered computed fields, stale views and mismatched approval.
/// Used by: the command-line preview and acceptance commands.
pub fn proposal(
    path: &Path,
    input: &str,
    actor: &str,
    approval: Option<&str>,
) -> io::Result<String> {
    let (name, value) = input
        .lines()
        .nth(1)
        .and_then(|s| s.strip_prefix("writable\tmm."))
        .and_then(|s| s.split_once('\t'))
        .ok_or_else(|| io::Error::other("invalid_mm_view"))?;
    checked(path, Change { name, value, actor }, approval, Some(input))
}

fn checked(
    path: &Path,
    change: Change<'_>,
    approval: Option<&str>,
    input: Option<&str>,
) -> io::Result<String> {
    let Change { name, value, actor } = change;
    crate::caption::printable(actor)?;
    let proposed = number(value)?;
    let path = std::path::absolute(path)?;
    crate::recovery::check(&path)?;
    let bytes = fs::read(&path)?;
    let (doc, parts) = magazine::read(&bytes)?;
    crate::extensions::present(&parts)?;
    let prior = read(&parts, name)?;
    if prior == Some(proposed) {
        return Err(io::Error::other("unchanged_mm"));
    }
    let old = prior.map_or_else(|| "absent".to_owned(), |n| n.to_string());
    let base = seal(&bytes);
    if let Some(data) = input {
        let saved = prior.ok_or_else(|| io::Error::other("missing_mm"))?;
        if render(&base, name, saved, value) != data {
            return Err(io::Error::other(format!(
                "Stale or altered view. Micrometres are computed. Edit mm.{name}."
            )));
        }
    }
    let destination = seal(path.as_os_str().as_encoded_bytes());
    let domain = input.map_or_else(|| "mm-1".to_owned(), |s| seal(s.as_bytes()));
    let token =
        seal(format!("{domain}\n{destination}\n{base}\n{name}\n{value}\n{actor}").as_bytes());
    let Some(received) = approval else {
        return Ok(format!(
            "actor\t{actor}\nmm.{name}\t{old}\t{value}\nconfirm\t{token}\n"
        ));
    };
    if received != token {
        return Err(io::Error::other("stale_measure"));
    }
    let mut writer = verity_record::RecordSession::open_magazine(&path, fingerprint(&bytes))?;
    let edits = Parts::from([
        (key(name)?, value.as_bytes().into()),
        (
            format!("optional/exchange/mm-actor/{name}/{base}"),
            actor.as_bytes().into(),
        ),
    ]);
    writer.save_magazine(&doc, edits)?;
    Ok(format!("accepted\tmm.{name}\t{value}\n"))
}
