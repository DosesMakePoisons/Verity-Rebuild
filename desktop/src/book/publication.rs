//! Two reading editions from one verified save. Never use the starter issue as fallback.
use super::*;
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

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
    let (mut book, editor) = Book::load(&cap, Some(input))?;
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

const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;
const NAV: &str = r#"<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="en">
<head><title>Contents</title></head><body>
<nav epub:type="toc"><h1>Contents</h1><ol><li><a href="reading.xhtml">Verity reading edition</a></li></ol></nav>
</body></html>"#;

fn edition(page: &str, seal: [u8; 32], modified: &str, title: &str) -> R<Vec<u8>> {
    let id: String = seal.iter().map(|b| format!("{b:02x}")).collect();
    let content: String = fingerprint(page.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let properties = if page.contains("<svg ") {
        r#" properties="svg""#
    } else {
        ""
    };
    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="source">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="source">urn:verity:reading:{content}:sha256:{id}</dc:identifier>
<dc:title>{title}</dc:title><dc:language>en</dc:language>
<meta property="dcterms:modified">{modified}</meta></metadata>
<manifest>
<item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/>
<item id="text" href="reading.xhtml"{properties} media-type="application/xhtml+xml"/>
</manifest><spine><itemref idref="text"/></spine></package>"#
    );
    let nav = NAV.replace("Verity reading edition", title);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (path, text) in [
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("book.opf", &opf),
        ("nav.xhtml", &nav),
        ("reading.xhtml", page),
    ] {
        ok(zip.start_file(path, stored))?;
        ok(zip.write_all(text.as_bytes()))?;
    }
    Ok(ok(zip.finish())?.into_inner())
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
