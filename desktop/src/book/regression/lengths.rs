use super::*;
use verity_door::measure::{Change, review};

fn set(path: &Path, value: &str) -> R<()> {
    let change = Change {
        name: "span",
        value,
        actor: "Bench",
    };
    let preview = ok(review(path, change, None))?;
    let token = preview
        .lines()
        .last()
        .and_then(|s| s.strip_prefix("confirm\t"))
        .ok_or("Review token")?;
    ok(review(path, change, Some(token)))?;
    assert!(review(path, change, Some(token)).is_err());
    Ok(())
}

#[test]
fn measurement_field_reads_latest_checked_value() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let path = transform_dir()?.join("span.v11");
    let book = a.book.as_mut().unwrap();
    book.write(&a.editor, &path)?;
    drop(a);
    set(&path, "2000")?;
    let mut a = issue(&cap)?;
    let (b, e) = Book::load(&cap, Some(path.clone()))?;
    a.book = Some(b);
    a.editor = e;
    a.page_action(pages::Action::Add)?;
    a.execute(workspace::Do::AddText)?;
    let book = a.book.as_ref().unwrap();
    let index = book.active;
    let action = book
        .field_commands()
        .into_iter()
        .find(|(label, _)| label.ends_with("span (mm)"))
        .ok_or("missing command")?;
    a.execute(action.1)?;
    assert!(a.assign(fields::Action::Measurement([0; 32])).is_err());
    let b = a.book.as_mut().unwrap();
    let check = |b: &Book, expected: &str| -> R<()> {
        let t = &b.work.doc.stories[index];
        assert_eq!(
            b.resolve(t, b.work.role(t).ok_or("missing field")?)?,
            [expected]
        );
        assert!(b.field(index)?.is_some());
        Ok(())
    };
    check(b, "2000 mm")?;
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut stale, e) = Book::load(&cap, Some(path.clone()))?;
    check(&stale, "2000 mm")?;
    let before = ok(fs::read(&path))?;
    set(&path, "2400")?;
    assert!(stale.write(&e, &path).is_err());
    drop(stale);
    let changed = ok(fs::read(&path))?;
    assert!(changed.starts_with(&before));
    let (mut b, e) = Book::load(&cap, Some(path.clone()))?;
    check(&b, "2400 mm")?;
    let copy = path.with_extension("copy");
    b.write(&e, &copy)?;
    let (mut reopened, _) = Book::load(&cap, Some(copy))?;
    check(&reopened, "2400 mm")?;
    reopened.work.optional.remove("optional/exchange/mm/span");
    assert!(reopened.field(index).is_err());
    if let Some(folder) = std::env::var_os("VERITY_TRIAL_PROOFS") {
        let output = PathBuf::from(folder).join("measurement.v11");
        let mut file = ok(fs::File::create_new(output))?;
        ok(file.write_all(&changed))?;
    }
    Ok(())
}
