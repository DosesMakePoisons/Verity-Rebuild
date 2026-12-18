//! Pass native arguments and output handles to the command-line tool.
//! Used by: the verity executable.
#![forbid(unsafe_code)]

use std::{env, io, process::ExitCode};

fn main() -> ExitCode {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut err = io::stderr().lock();
    verity_out_cli::run(env::args_os().skip(1), &mut out, &mut err).into()
}
