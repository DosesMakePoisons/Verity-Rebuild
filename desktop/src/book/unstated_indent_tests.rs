//! What the program does today with a hand-made file that leaves a paragraph's first-line indent
//! unstated. The paragraph then takes the base style's, which is a value in another unit and far
//! outside any frame. The program never writes such a file. These record the behaviour. They do
//! not say it is the right one.
use super::*;

/// Stored for a length the paragraph leaves to its style.
const UNSTATED: i64 = i64::MIN;
/// Places of the start indent and the first-line indent among the nine stored numbers.
const START: usize = 4;
const FIRST: usize = 6;
/// The first-line indent of the base style the window loads.
const BASE_FIRST: i64 = -50_800;
const OUTSIDE: &str = "Place(Layout(Flow(Band(Outside))))";

fn restored(cap: &Capture, style: [i64; 9]) -> R<()> {
    let text = "The harbour lamps came on one by one along the wall.";
    let page = Text {
        id: "story".into(),
        frames: vec![Room {
            id: "body".into(),
            page: 0,
            rect: [16, 100, 608, 400],
            anchor: None,
        }],
        paragraphs: vec![ParagraphData {
            rules: None,
            serial: 0,
            origins: vec![],
            text: text.into(),
            style,
            runs: vec![(text.len(), 0, 0, 0, 0, 0)],
            heights: vec![],
            advance: vec![],
        }],
    };
    Editor::restore(cap, &page).map(drop)
}

#[test]
fn a_page_with_an_unstated_first_line_indent_is_refused() -> R<()> {
    let cap = crate::capture()?;
    for composition in 0..3 {
        // Composition, alignment, size, leading, start, end, first, before, after.
        let stated = [composition, 0, 19, 25, 0, 0, 0, 0, 0];
        assert_eq!(restored(&cap, stated), Ok(()), "{composition}");
        let mut unstated = stated;
        unstated[FIRST] = UNSTATED;
        let refusal = Err(OUTSIDE.to_string());
        assert_eq!(restored(&cap, unstated), refusal, "{composition}");

        // Only a start indent that makes up for the base style's lets the first line in, which
        // shows that the value taken is the base style's and no other.
        unstated[START] = -BASE_FIRST;
        assert_eq!(restored(&cap, unstated), Ok(()), "{composition}");
        unstated[START] = -BASE_FIRST - 1;
        assert_eq!(restored(&cap, unstated), refusal, "{composition}");
    }
    Ok(())
}

// One such paragraph keeps the whole publication from opening. The author is told which story,
// and why in plain words, with the program's own words after them.
#[test]
fn a_publication_with_an_unstated_first_line_indent_does_not_open() -> R<()> {
    let cap = crate::capture()?;
    let mut issue: Issue = ok(serde_json::from_slice(tideline::ISSUE))?;
    let story = 26;
    let paragraph = &mut issue.stories[story].paragraphs[0];
    assert_eq!(paragraph.style[0], 2, "not Knuth-Plass");
    paragraph.style[FIRST] = UNSTATED;
    let words: String = paragraph.text.chars().take(30).collect();

    let body = ok(serde_json::to_vec(&issue))?;
    let file = std::env::temp_dir().join(format!("{}.v11", uid()));
    let bytes = [OLD_MAGIC, &fingerprint(&body), &body].concat();
    ok(fs::write(&file, &bytes))?;
    let opened = Book::load(&cap, Some(file.clone())).map(drop);
    let plain = "A paragraph's first line starts outside its frame. Its indents put it there.";
    let expected = format!("Story {story} on The last light {words:?}: {plain} ({OUTSIDE})");
    assert_eq!(opened, Err(expected));
    assert_eq!(ok(fs::read(&file))?, bytes, "the file was changed");
    ok(fs::remove_file(file))
}
