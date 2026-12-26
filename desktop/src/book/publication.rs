//! Two reading editions from one verified save. Never use the starter issue as fallback.
use super::*;
#[cfg(test)]
use std::io::Cursor;
use std::io::Write;
mod epub;
use epub::edition;

pub(crate) fn command() -> Option<R<()>> {
    let mut args = std::env::args_os().skip(1);
    let action = args.next()?;
    if action == "--publish-range" {
        let rest: Vec<_> = args.collect();
        return Some(publish_range(&rest));
    }
    if action != "--publish" {
        return None;
    }
    Some(match (args.next(), args.next(), args.next()) {
        (Some(input), Some(folder), None) => export(input.into(), Path::new(&folder), None),
        _ => Err("Expected --publish FILE NEW_DIRECTORY".into()),
    })
}

fn publish_range(rest: &[std::ffi::OsString]) -> R<()> {
    let [file, start, end, title, folder] = rest else {
        return Err("Expected FILE FIRST LAST TITLE NEW_DIRECTORY".into());
    };
    let page = |s: &std::ffi::OsStr| {
        s.to_str()
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .ok_or("Expected a positive page number")
    };
    let name = reading::escape(title.to_str().ok_or("Expected Unicode title")?.trim())?;
    if name.is_empty() {
        return Err("Missing title".into());
    }
    export(
        file.into(),
        Path::new(folder),
        Some((page(start)? - 1, page(end)?, name)),
    )
}

fn export(input: PathBuf, dir: &Path, range: Option<(usize, usize, String)>) -> R<()> {
    let cap = crate::capture()?;
    let (mut book, editor) = Book::open_file(&cap, input)?;
    let seal = book.disk_hash;
    let mut render = |interactive| match &range {
        Some((a, b, title)) => book.reading_range(
            &editor,
            interactive,
            reading::Edition {
                pages: *a..*b,
                title: Some(title),
            },
        ),
        None => book.reading_xhtml(&editor, interactive),
    };
    let static_page = render(false)?;
    let browser = render(true)?;
    let title = range
        .as_ref()
        .map_or("Verity reading edition", |(_, _, t)| t.as_str());
    let modified = ok(ok(time::OffsetDateTime::now_utc().replace_nanosecond(0))?
        .format(&time::format_description::well_known::Rfc3339))?;
    let bytes = edition(&static_page, seal, &modified, title)?;
    ok(fs::create_dir(dir))?;
    for (name, data) in [
        ("book.epub", bytes.as_slice()),
        ("reader.xhtml", browser.as_bytes()),
    ] {
        let mut file = ok(fs::File::create_new(dir.join(name)))?;
        ok(file.write_all(data))?;
        ok(file.sync_all())?;
    }
    Ok(())
}

#[test]
fn epub_contract() -> R<()> {
    use std::io::Read;
    let bytes = edition("Δ", [171; 32], "2026-01-01T00:00:00Z", "Proof")?;
    assert_eq!(&bytes[30..58], b"mimetypeapplication/epub+zip");
    let mut z = ok(zip::ZipArchive::new(Cursor::new(bytes)))?;
    assert_eq!(z.len(), 5);
    let mut data = String::new();
    ok(ok(z.by_name("book.opf"))?.read_to_string(&mut data))?;
    assert!(data.contains(&"ab".repeat(32)));
    data.clear();
    ok(ok(z.by_name("reading.xhtml"))?.read_to_string(&mut data))?;
    assert_eq!(data, "Δ");
    Ok(())
}

#[cfg(test)]
mod cl22;
