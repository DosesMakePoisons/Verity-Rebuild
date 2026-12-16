//! Test caller for the Door 2C comparison. Input is a trusted path and numeric format IDs.
//! Used by: the external measurement driver. This is not a CLI operation or a script runtime.
#![forbid(unsafe_code)]

mod choose;

use choose::{Failure, choose};
use std::{env, error::Error, fmt::Write, io, path::Path, process::ExitCode};
use verity_document::Identity;
use verity_door::{Capture, ReadError};

/// Retain the applied seal and opening evidence while returning only the requested summary.
/// Used by: the comparison process.
fn run(out: &mut String) -> Result<u8, Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or("missing path")?;
    let mut ids = Vec::new();
    for arg in args {
        let raw = arg.to_str().ok_or("expected decimal")?.parse()?;
        ids.push(Identity::new(raw).ok_or("identity out of range")?);
    }
    let capture = match Capture::open(Path::new(&path)) {
        Ok(value) => value,
        Err(error) => {
            writeln!(
                out,
                "outcome: refused\npart: {}\nname: {}",
                error.refusal.part, error.refusal.name
            )?;
            return Ok(3);
        }
    };
    let result = capture
        .revision()
        .ok_or(Failure::Refused(ReadError::IncompleteReplay))
        .and_then(|base| choose(&capture, base, &ids));
    let code = match result {
        Ok(selection) => {
            let base = capture.revision().ok_or("missing applied state")?;
            write!(out, "outcome: done\nstate: {}:", base.applied.number)?;
            for byte in base.applied.seal {
                write!(out, "{byte:02x}")?;
            }
            writeln!(out, "\ncomplete-in: project\nreplay: complete")?;
            match selection {
                Some((id, n, page)) => {
                    writeln!(out, "winner: {} {n} {}", id.value(), page.value())?;
                }
                None => writeln!(out, "winner: none")?,
            }
            0
        }
        Err(Failure::Refused(error)) => {
            error.write_lines(capture.revision(), out)?;
            1
        }
        Err(Failure::Inconsistent) => return Err("inconsistent answer".into()),
    };
    capture.write_findings(out)?;
    Ok(code)
}

fn main() -> Result<ExitCode, Box<dyn Error>> {
    use std::io::Write as _;
    let mut out = String::new();
    let code = run(&mut out)?;
    let mut stdout = io::stdout().lock();
    stdout.write_all(out.as_bytes())?;
    stdout.flush()?;
    Ok(code.into())
}
