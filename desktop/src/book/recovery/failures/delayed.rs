//! CL23 Save confirmation. A copy is linked and verified, but cleanup of its
//! temporary name is delayed by a second reader, as a scanner could hold it.
//! The delay is real: the reader keeps the delete-on-close name visible. It ends
//! without sleeping when the observer below closes that reader at an inspection.
//! Each case owns a disposable folder under TEMP and never scans the shared folder.
use super::*;
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::rc::Rc;

// Inspections allowed before a persistent delay must have been refused.
const BOUND: usize = 64;
const RIVAL: &[u8] = b"another program's bytes";

type Observer = Box<dyn FnMut(&Path)>;

thread_local! {
    static INSPECT: RefCell<Option<Observer>> = const { RefCell::new(None) };
}

// Confirmation calls this immediately before every inspection of the temporary
// name, after the Step::Inspect fault point. Used by installation::confirm.
pub(in crate::book::recovery) fn inspection(temp: &Path) {
    if let Some(mut observer) = INSPECT.with(RefCell::take) {
        observer(temp);
        INSPECT.with(|slot| assert!(slot.replace(Some(observer)).is_none()));
    }
}

// Disarms the observer when a case ends, even after a failed assertion.
struct Armed;

impl Drop for Armed {
    fn drop(&mut self) {
        drop(INSPECT.with(RefCell::take));
    }
}

#[derive(Default)]
struct Delay {
    temp: Option<PathBuf>,
    hold: Option<fs::File>,
    id: Option<Identity>,
    calls: usize,
}

type Shared = Rc<RefCell<Delay>>;

// Counts each inspection, refuses an unbounded wait and then applies the case's action.
fn observe(delay: &Shared, act: impl Fn(&mut Delay) + 'static) -> Armed {
    let slot = delay.clone();
    let observer: Observer = Box::new(move |temp| {
        let mut d = slot.borrow_mut();
        assert!(d.temp.as_deref() == Some(temp), "inspected another name");
        d.calls += 1;
        assert!(d.calls <= BOUND, "a persistent delay was never refused");
        act(&mut d);
    });
    INSPECT.with(|slot| assert!(slot.replace(Some(observer)).is_none()));
    Armed
}

fn temporaries(target: &Path) -> Vec<PathBuf> {
    fs::read_dir(target.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "tmp"))
        .collect()
}

fn gone(path: &Path) {
    assert_eq!(
        fs::symlink_metadata(path).unwrap_err().raw_os_error(),
        Some(2),
        "{}",
        path.display()
    );
}

// Before the link, open the only temporary name as a second reader and keep it.
fn hold() -> Shared {
    let delay = Shared::default();
    let slot = delay.clone();
    at_install(move |target| {
        let [name] = temporaries(target)
            .try_into()
            .expect("one temporary name before linking");
        gone(target);
        let file = fs::File::open(&name).unwrap();
        assert_eq!(information(&file).unwrap().number_of_links(), 1);
        let mut d = slot.borrow_mut();
        d.id = Some(identity(&file).unwrap());
        d.temp = Some(name);
        d.hold = Some(file);
    });
    delay
}

// While the reader holds it, the temporary name is visible and the target is
// still the one linked file with the verified bytes. Nothing was installed again.
fn during(d: &Delay, target: &Path, expected: &[u8]) {
    let temp = d
        .temp
        .clone()
        .expect("the reader was placed before the link");
    assert!(
        fs::symlink_metadata(&temp).is_ok(),
        "inconclusive: the delay was not in place"
    );
    assert_eq!(temporaries(target), [temp]);
    let file = fs::File::open(target).unwrap();
    assert!(
        Some(identity(&file).unwrap()) == d.id,
        "the target was replaced"
    );
    let links = information(&file).unwrap().number_of_links();
    assert!((1..=2).contains(&links), "links={links}");
    assert!(
        fs::read(target).unwrap() == expected,
        "the target was rewritten"
    );
    gone(&sibling(target));
}

// Close the reader. Callers check that the name went where that is certain.
fn release(d: &mut Delay) {
    drop(d.hold.take().expect("the reader is released once"));
}

// After cleanup only the target name refers to the linked file.
fn single(d: &Delay, target: &Path) {
    let file = fs::File::open(target).unwrap();
    assert!(
        Some(identity(&file).unwrap()) == d.id,
        "the target was replaced"
    );
    assert_eq!(information(&file).unwrap().number_of_links(), 1);
}

#[derive(PartialEq)]
struct Facts {
    file: Option<PathBuf>,
    id: Option<Identity>,
    hash: [u8; 32],
    bytes: usize,
    flags: [bool; 4],
    pages: Vec<Page>,
    status: String,
}

fn facts(book: &Book, e: &Editor) -> Facts {
    Facts {
        file: book.disk.path.clone(),
        id: book.disk.identity,
        hash: book.disk.hash,
        bytes: book.disk.last_bytes,
        flags: [
            book.disk.journal,
            book.disk.recovering,
            book.changes.dirty,
            book.changes.history_dirty,
        ],
        pages: book.changes.saved_pages.clone(),
        status: book.save_status(e).label().to_string(),
    }
}

fn intended(book: &mut Book, e: &Editor) -> R<Vec<u8>> {
    let parts = book.magazine_parts(e)?;
    ok(magazine::base(&book.work.live.document, &parts))
}

struct Fixture<'a> {
    app: App<'a>,
    dir: PathBuf,
    home: PathBuf,
    original: Vec<u8>,
}

// An issue saved at home, then corrected, so a refused copy must leave it bound to home.
fn fixture(cap: &Capture) -> R<Fixture<'_>> {
    let dir = std::env::temp_dir().join(format!("verity-cl23s-{}", uid()));
    ok(fs::create_dir(&dir))?;
    let home = dir.join("home.v11");
    let mut app = regression::issue(cap)?;
    let book = app.book.as_mut().ok_or("Missing book")?;
    book.write(&app.editor, &home)?;
    let original = ok(fs::read(&home))?;
    app.editor.place_test_caret(0, 0)?;
    app.editor.paste("Delayed correction. ")?;
    book.publish(&app.editor)?;
    assert!(book.changes.dirty && book.disk.path.as_ref() == Some(&home));
    Ok(Fixture {
        app,
        dir,
        home,
        original,
    })
}

// A refused copy leaves the original association and the original bytes unchanged.
fn kept(f: &Fixture, before: &Facts) -> R<()> {
    let book = f.app.book.as_ref().ok_or("Missing book")?;
    assert!(
        facts(book, &f.app.editor) == *before,
        "the original association changed"
    );
    assert!(ok(fs::read(&f.home))? == f.original);
    Ok(())
}

// Fails before the delay is handled: confirm refuses an otherwise valid copy.
#[test]
fn cl23s_save_as_adopts_a_copy_after_a_short_cleanup_delay() -> R<()> {
    let cap = capture()?;
    let mut f = fixture(&cap)?;
    let target = f.dir.join("delayed.v11");
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let expected = intended(book, &f.app.editor)?;
    let delay = hold();
    let (path, data) = (target.clone(), expected.clone());
    let armed = observe(&delay, move |d| {
        if d.hold.is_some() {
            during(d, &path, &data);
        }
        // The first inspection saw the name held. Release it at the second.
        if d.calls == 2 {
            release(d);
            gone(d.temp.as_ref().unwrap());
            single(d, &path);
        }
    });
    dialogs::replies([("save", target.to_str().ok_or("Unnamed target")?)]);
    let saved = book.save(&f.app.editor, true);
    dialogs::without_prompts(|| ());
    drop(armed);
    assert!(saved == Ok(true), "{saved:?}");
    let d = delay.borrow();
    assert!(d.calls >= 2 && d.hold.is_none(), "calls={}", d.calls);
    gone(d.temp.as_ref().ok_or("missed installation")?);
    single(&d, &target);
    let bytes = ok(fs::read(&target))?;
    assert!(bytes == expected && ok(fs::read(&f.home))? == f.original);
    assert!(book.disk.path.as_ref() == Some(&target) && book.disk.identity == d.id);
    assert!(!book.changes.dirty && book.disk.hash == fingerprint(&bytes));
    assert_eq!(book.save_status(&f.app.editor).label(), "Saved");
    assert!(temporaries(&target).is_empty());
    println!(
        "cl23s delayed cleanup released at inspection 2 of {}, adopted",
        d.calls
    );
    drop(d);
    drop(f.app);
    ok(fs::remove_dir_all(&f.dir))
}

#[test]
fn cl23s_persistent_delay_is_refused_within_a_bound_and_never_retried() -> R<()> {
    let cap = capture()?;
    let mut f = fixture(&cap)?;
    let target = f.dir.join("held.v11");
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let expected = intended(book, &f.app.editor)?;
    let before = facts(book, &f.app.editor);
    let delay = hold();
    let (path, data) = (target.clone(), expected.clone());
    let armed = observe(&delay, move |d| during(d, &path, &data));
    let error = book.write(&f.app.editor, &target).unwrap_err();
    drop(armed);
    let mut d = delay.borrow_mut();
    let temp = d.temp.clone().ok_or("missed installation")?;
    assert!(
        error.contains("A copy was created at")
            && error.contains(&target.display().to_string())
            && error.contains(&temp.display().to_string())
            && error.ends_with("The temporary name may remain."),
        "{error}"
    );
    assert!((1..=BOUND).contains(&d.calls), "calls={}", d.calls);
    during(&d, &target, &expected);
    kept(&f, &before)?;
    release(&mut d);
    gone(&temp);
    single(&d, &target);
    // Cleanup is not retroactive confirmation, and the name is never written again.
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let again = book.write(&f.app.editor, &target).unwrap_err();
    assert!(again.contains("filename is taken"), "{again}");
    single(&d, &target);
    assert!(ok(fs::read(&target))? == expected && temporaries(&target).is_empty());
    kept(&f, &before)?;
    println!(
        "cl23s persistent delay refused after {} inspections: {error}",
        d.calls
    );
    drop(d);
    let fresh = f.dir.join("fresh.v11");
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    book.write(&f.app.editor, &fresh)?;
    assert!(ok(fs::read(&fresh))? == expected && book.disk.path.as_ref() == Some(&fresh));
    drop(f.app);
    ok(fs::remove_dir_all(&f.dir))
}

#[test]
fn cl23s_an_occupant_of_the_released_name_is_never_adopted_or_removed() -> R<()> {
    let cap = capture()?;
    let mut f = fixture(&cap)?;
    let target = f.dir.join("occupied.v11");
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let expected = intended(book, &f.app.editor)?;
    let before = facts(book, &f.app.editor);
    let delay = hold();
    let (path, data) = (target.clone(), expected.clone());
    let armed = observe(&delay, move |d| {
        let temp = d.temp.clone().unwrap();
        if d.hold.is_some() {
            during(d, &path, &data);
            release(d);
            gone(&temp);
            // Another program takes the released name before the next inspection.
            let mut other = fs::File::create_new(&temp).unwrap();
            other.write_all(RIVAL).unwrap();
        }
        assert!(
            fs::read(&temp).unwrap() == RIVAL,
            "the occupant was changed or removed"
        );
        single(d, &path);
    });
    let error = book.write(&f.app.editor, &target).unwrap_err();
    drop(armed);
    let d = delay.borrow();
    let temp = d.temp.clone().ok_or("missed installation")?;
    assert!(
        error.contains("A copy was created at") && error.contains(&temp.display().to_string()),
        "{error}"
    );
    assert!((1..=BOUND).contains(&d.calls), "calls={}", d.calls);
    assert!(ok(fs::read(&temp))? == RIVAL && ok(fs::read(&target))? == expected);
    single(&d, &target);
    kept(&f, &before)?;
    println!(
        "cl23s occupant kept after {} inspections, refused: {error}",
        d.calls
    );
    drop(d);
    drop(f.app);
    ok(fs::remove_dir_all(&f.dir))
}

#[derive(Clone, Copy, Debug)]
enum Change {
    InPlace,
    Replaced,
}

// True when the change took effect. A confirmation that pins the target first may deny it.
fn alter(target: &Path, change: Change) -> bool {
    let rival = target.with_extension("rival");
    let result = match change {
        Change::InPlace => fs::OpenOptions::new()
            .write(true)
            .open(target)
            .and_then(|mut file| file.write_all(RIVAL)),
        Change::Replaced => fs::write(&rival, RIVAL).and_then(|()| fs::rename(&rival, target)),
    };
    match result {
        Ok(()) => true,
        Err(e) => {
            assert!(matches!(e.raw_os_error(), Some(5 | 32)), "{change:?} {e}");
            drop(fs::remove_file(&rival));
            false
        }
    }
}

fn altered(cap: &Capture, change: Change) -> R<()> {
    let mut f = fixture(cap)?;
    let target = f.dir.join("altered.v11");
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let expected = intended(book, &f.app.editor)?;
    let before = facts(book, &f.app.editor);
    let delay = hold();
    let took = Rc::new(Cell::new(None));
    let (path, data, seen) = (target.clone(), expected.clone(), took.clone());
    let armed = observe(&delay, move |d| {
        if d.calls == 1 {
            during(d, &path, &data);
            seen.set(Some(alter(&path, change)));
        } else if d.hold.is_some() {
            release(d);
        }
    });
    let result = book.write(&f.app.editor, &target);
    drop(armed);
    let mut d = delay.borrow_mut();
    if d.hold.is_some() {
        release(&mut d);
    }
    gone(d.temp.as_ref().ok_or("missed installation")?);
    if took.get().ok_or("missed the first inspection")? {
        let error = result.unwrap_err();
        let stale = error.contains("The file changed while saving");
        let ambiguous =
            matches!(change, Change::Replaced) && error.ends_with("The temporary name may remain.");
        assert!(
            error.contains("A copy was created at") && (stale || ambiguous),
            "{change:?} {error}"
        );
        assert!(ok(fs::read(&target))? != expected);
        kept(&f, &before)?;
        println!("cl23s {change:?} altered during the delay, refused: {error}");
    } else {
        assert!(result.is_ok(), "{change:?} {result:?}");
        let book = f.app.book.as_ref().ok_or("Missing book")?;
        assert!(book.disk.path.as_ref() == Some(&target) && book.disk.identity == d.id);
        assert!(ok(fs::read(&target))? == expected);
        println!("cl23s {change:?} denied while pinned, intact copy adopted");
    }
    drop(d);
    drop(f.app);
    ok(fs::remove_dir_all(&f.dir))
}

// Fails before the delay is handled: the refusal must name the change, not the delay.
#[test]
fn cl23s_a_target_altered_during_the_delay_is_stale_and_never_adopted() -> R<()> {
    let cap = capture()?;
    for change in [Change::InPlace, Change::Replaced] {
        altered(&cap, change)?;
    }
    Ok(())
}

#[test]
fn cl23s_an_injected_inspect_fault_refuses_before_any_inspection() -> R<()> {
    let cap = capture()?;
    let mut f = fixture(&cap)?;
    let target = f.dir.join("inspect.v11");
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let expected = intended(book, &f.app.editor)?;
    let before = facts(book, &f.app.editor);
    let delay = Shared::default();
    let armed = observe(&delay, |d| {
        assert_eq!(d.calls, 0, "inspected after an injected fault")
    });
    FAIL.set(Some(Step::Inspect));
    let error = book.write(&f.app.editor, &target).unwrap_err();
    drop(armed);
    assert!(
        FAIL.take().is_none() && error.contains("injected failure at Inspect"),
        "{error}"
    );
    assert!(error.contains("A copy was created at"), "{error}");
    assert_eq!(delay.borrow().calls, 0);
    kept(&f, &before)?;
    assert!(ok(fs::read(&target))? == expected && temporaries(&target).is_empty());
    drop(f.app);
    ok(fs::remove_dir_all(&f.dir))
}
