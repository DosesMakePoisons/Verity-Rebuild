//! Settle what a launch asks for from its arguments alone. Nothing here opens, shows or writes.
use super::R;
use std::{ffi::OsString, path::PathBuf};

/// Which publication a launch asks for. Only `Tideline` selects the sample issue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Request {
    New,
    Tideline,
    File(PathBuf),
}

#[derive(Default, PartialEq)]
pub(super) enum RunMode {
    #[default]
    Run,
    Trial,
    Smoke,
    StudioSmoke,
    Preview(PathBuf),
    Check(String),
}

impl RunMode {
    fn typography(&self) -> bool {
        matches!(self, Self::Trial | Self::Smoke | Self::Preview(_))
    }
}

#[derive(Default)]
pub(super) struct Launch {
    pub(super) mode: RunMode,
    request: Option<Request>,
    pub(super) cycles: u8,
    pub(super) extras: Vec<String>,
}

impl Launch {
    pub(super) fn publication(&self) -> Request {
        self.request.clone().unwrap_or(Request::New)
    }

    fn set_mode(&mut self, mode: RunMode) -> R<()> {
        if self.mode != RunMode::Run {
            return Err("Conflicting launch modes".into());
        }
        self.mode = mode;
        Ok(())
    }

    fn set_request(&mut self, request: Request) -> R<()> {
        match &self.request {
            None => {}
            Some(Request::File(_)) if matches!(request, Request::File(_)) => {
                return Err("Only one file can be opened".into());
            }
            Some(_) => return Err("Conflicting --new, --tideline or file request".into()),
        }
        self.request = Some(request);
        Ok(())
    }

    fn set_cycles(&mut self, cycles: u8) -> R<()> {
        if self.cycles != 0 && self.cycles != cycles {
            return Err("--balanced and --knuth-plass conflict".into());
        }
        self.cycles = cycles;
        Ok(())
    }

    fn set_preview(&mut self, destination: Option<&OsString>) -> R<()> {
        let destination = destination
            .filter(|d| !d.is_empty())
            .ok_or("--preview needs a destination")?;
        self.set_mode(RunMode::Preview(destination.into()))
    }

    fn switch(&mut self, switch: &str) -> R<()> {
        if switch == "--check=" {
            return Err("--check needs a destination".into());
        }
        if let Some(spec) = switch.strip_prefix("--check=") {
            return self.set_mode(RunMode::Check(spec.into()));
        }
        match switch {
            "--new" => self.set_request(Request::New),
            "--tideline" => self.set_request(Request::Tideline),
            "--trial" => self.set_mode(RunMode::Trial),
            "--smoke" => self.set_mode(RunMode::Smoke),
            "--studio-smoke" => self.set_mode(RunMode::StudioSmoke),
            "--balanced" => self.set_cycles(1),
            "--knuth-plass" => self.set_cycles(2),
            "--gaps" | "--edge" | "--preview-hover" | "--exercise" | "--continue" => {
                self.extras.push(switch.to_owned());
                Ok(())
            }
            _ => Err(format!("Unknown switch {switch}")),
        }
    }

    fn validate(mut self) -> R<Self> {
        if self.cycles > 0 && self.mode == RunMode::Run {
            self.mode = RunMode::Trial;
        }
        if self.mode.typography() && self.request.is_some() {
            return Err("Use trial, smoke or preview without a publication request.".into());
        }
        if self.cycles > 0 && !self.mode.typography() {
            return Err("--balanced and --knuth-plass apply only to trial runs".into());
        }
        self.check_extras()?;
        Ok(self)
    }

    fn check_extras(&self) -> R<()> {
        let check = matches!(self.mode, RunMode::Check(_));
        let tideline = self.request == Some(Request::Tideline);
        let file = matches!(self.request, Some(Request::File(_)));
        let preview = matches!(self.mode, RunMode::Preview(_));
        self.allow(
            &["--gaps", "--edge", "--preview-hover"],
            preview,
            "--preview",
        )?;
        self.allow(&["--exercise"], check && tideline, "--check on --tideline")?;
        self.allow(&["--continue"], check && file, "--check on a file")
    }

    fn allow(&self, names: &[&str], allowed: bool, with: &str) -> R<()> {
        match self.extras.iter().find(|e| names.contains(&e.as_str())) {
            Some(name) if !allowed => Err(format!("{name} applies only with {with}")),
            _ => Ok(()),
        }
    }
}

pub(super) fn parse(args: &[OsString]) -> R<Launch> {
    let mut launch = Launch::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("") => return Err("Empty launch argument".into()),
            Some("--preview") => launch.set_preview(args.next())?,
            Some(switch) if switch.starts_with("--") => launch.switch(switch)?,
            _ => launch.set_request(Request::File(arg.into()))?,
        }
    }
    launch.validate()
}
