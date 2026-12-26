//! Launch intent is settled without asking the filesystem.
use super::{Request, parse as launch};
use std::ffi::OsString;

fn parse(args: &[&str]) -> Result<Request, String> {
    launch(&args.iter().map(OsString::from).collect::<Vec<_>>()).map(|spec| spec.publication())
}

#[test]
fn bm03_request_keeps_the_path() {
    for path in [
        "missing.v11",
        "bad name.v11",
        "C:\\not there\\mistypéd.v11",
        ".",
    ] {
        for args in [
            vec![path],
            vec![path, "--check=proof"],
            vec!["--check=proof", path],
        ] {
            assert!(matches!(parse(&args), Ok(Request::File(p)) if p.as_os_str() == path));
        }
    }
}

#[test]
fn bm03_only_explicit_tideline() {
    for args in [
        vec![],
        vec!["--new"],
        vec!["--studio-smoke"],
        vec!["--check=proof"],
    ] {
        assert!(matches!(parse(&args), Ok(Request::New)));
    }
    assert!(matches!(
        parse(&["--tideline", "--check=proof"]),
        Ok(Request::Tideline)
    ));
    for args in [
        vec!["--tidelne"],
        vec!["--tideline", "missing"],
        vec!["missing", "--tideline"],
        vec!["--new", "file"],
        vec!["--new", "--tideline"],
        vec!["first", "second"],
        vec!["file", "--trial"],
        vec!["file", "--smoke"],
        vec!["file", "--preview", "x"],
    ] {
        assert!(parse(&args).is_err(), "{args:?}");
    }
}

#[test]
fn bm03_exercise_requires_the_sample_and_continue_requires_a_file() {
    for args in [
        vec!["--exercise", "--check=out"],
        vec!["book.v11", "--check=out", "--exercise"],
        vec!["--continue", "--check=out"],
        vec!["--tideline", "--check=out", "--continue"],
        vec!["--check="],
        vec![""],
        vec!["--preview"],
        vec!["--check=out", "--edge"],
    ] {
        assert!(parse(&args).is_err(), "{args:?}");
    }
    assert!(parse(&["--tideline", "--exercise", "--check=out"]).is_ok());
    assert!(parse(&["old.v11", "--check=out", "--continue"]).is_ok());
}

#[test]
fn bm03_native_path_survives_parsing() {
    use std::os::windows::ffi::OsStringExt;
    let name = OsString::from_wide(&[0xd800, 46, 118, 49, 49]);
    let result = launch(std::slice::from_ref(&name)).map(|spec| spec.publication());
    assert!(matches!(result,Ok(Request::File(p)) if p.as_os_str()==name));
}
