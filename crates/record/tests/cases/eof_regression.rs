//! Opn 2 requires a finite walk of a one-byte unsound file at its captured end.
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};
use verity_record::inspect_first_file;

const CHILD_FOLDER: &str = "VERITY_RECORD_TEST_CAPTURED_EOF_CHILD";
const START_LIMIT: Duration = Duration::from_secs(6);
const READ_LIMIT: Duration = Duration::from_secs(2);

fn fixture_folder() -> io::Result<PathBuf> {
    for suffix in 0..128 {
        let name = format!("verity-record-eof-{}-{suffix}", std::process::id());
        let dir = env::temp_dir().join(name);
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("no free EOF fixture directory"))
}

fn check_single_byte(folder: &Path) -> io::Result<()> {
    fs::write(folder.join("ready"), [])?;
    let error = inspect_first_file(&folder.join("one-byte.verity"))
        .err()
        .ok_or_else(|| io::Error::other("the one-byte file unexpectedly supplied a Document"))?;
    assert_eq!(error.refusal.name, "not_a_save");
    let report = error
        .report
        .ok_or_else(|| io::Error::other("missing report"))?;
    assert_eq!((report.captured_len, report.verified_end), (1, 0));
    let [finding] = report.findings.as_slice() else {
        return Err(io::Error::other(
            "expected one finding for the one-byte run",
        ));
    };
    assert_eq!(
        (finding.name, finding.offset, finding.byte_count),
        ("header_unsound", 0, 1)
    );
    fs::write(folder.join("verified"), [])
}

fn verified(status: ExitStatus, folder: &Path) -> io::Result<()> {
    if status.success() && folder.join("verified").is_file() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "EOF child did not verify the finding ({status})"
    )))
}

fn observe(child: &mut Child, folder: &Path) -> io::Result<()> {
    let started = Instant::now();
    let mut entered = None;
    loop {
        if let Some(status) = child.try_wait()? {
            return verified(status, folder);
        }
        if entered.is_none() && folder.join("ready").is_file() {
            entered = Some(Instant::now());
        }
        if entered.is_some_and(|time| time.elapsed() > READ_LIMIT) {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Record did not finish the one-byte EOF inspection",
            ));
        }
        if entered.is_none() && started.elapsed() > START_LIMIT {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the EOF test process did not start",
            ));
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn run_child(folder: &Path) -> io::Result<()> {
    fs::write(folder.join("one-byte.verity"), [0xff])?;
    let thread = thread::current();
    let name = thread
        .name()
        .ok_or_else(|| io::Error::other("missing Rust test name"))?;
    let mut child = Command::new(env::current_exe()?)
        .args(["--exact", name])
        .env(CHILD_FOLDER, folder)
        .stdin(Stdio::null())
        .spawn()?;
    let outcome = observe(&mut child, folder);
    if child.try_wait()?.is_none() {
        if let Err(error) = child.kill()
            && child.try_wait()?.is_none()
        {
            return Err(error);
        }
        child.wait()?;
    }
    outcome
}

#[test]
fn one_byte_inspection_finishes_at_captured_eof() -> io::Result<()> {
    if let Some(folder) = env::var_os(CHILD_FOLDER) {
        return check_single_byte(Path::new(&folder));
    }
    let folder = fixture_folder()?;
    let result = run_child(&folder);
    fs::remove_dir_all(&folder)?;
    result
}
