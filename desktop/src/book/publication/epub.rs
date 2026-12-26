//! Package the static reading edition with its metadata and source identifier.
use super::{R, fingerprint, ok};
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;
const NAV: &str = r#"<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="en">
<head><title>Contents</title></head><body>
<nav epub:type="toc"><h1>Contents</h1><ol><li><a href="reading.xhtml">Verity reading edition</a></li></ol></nav>
</body></html>"#;

pub(super) fn edition(page: &str, seal: [u8; 32], modified: &str, title: &str) -> R<Vec<u8>> {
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
