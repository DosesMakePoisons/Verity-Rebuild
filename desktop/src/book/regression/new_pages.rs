//! What new text and added pages start with in a publication that began empty.
use super::journal_retry::Trial;
use super::*;

const KNUTH_PLASS: i64 = 2;

fn fresh(cap: &Capture) -> R<App<'_>> {
    let mut a = issue(cap)?;
    let (book, editor) = Book::fresh(cap)?;
    a.book = Some(book);
    a.editor = editor;
    Ok(a)
}

/// Every page from `first` on is white, holds one empty body and shows no page number.
fn plain_from(b: &Book, first: usize) {
    assert!(b.work.doc.pages.len() > first);
    for (n, page) in b.work.doc.pages.iter().enumerate().skip(first) {
        assert_eq!((page.paper, page.fields.len()), (0xffffff, 0), "page {n}");
        let stories = b.work.doc.stories.iter();
        let found: Vec<_> = stories.filter(|t| t.frames[0].page == n).collect();
        assert_eq!(found.len(), 1, "page {n}");
        assert_eq!(found[0].paragraphs[0].style[0], KNUTH_PLASS);
    }
}

#[test]
fn added_pages_match_an_empty_publication_through_undo_and_reopen() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let mut a = fresh(&cap)?;
    a.page_action(pages::Action::Add)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    plain_from(b, 8);
    assert_eq!(b.work.paging.order.len(), 10);
    let pages = b.work.doc.pages.clone();
    b.object_history(&mut a.editor, false)?;
    assert_eq!(b.work.paging.order.len(), 9);
    b.object_history(&mut a.editor, true)?;
    assert!(b.work.doc.pages == pages);
    b.write(&a.editor, &path)?;
    let (again, _) = Book::load(&cap, Some(path))?;
    assert!(again.work.doc.pages == pages);
    plain_from(&again, 8);
    Ok(())
}

#[test]
fn pages_added_for_a_long_table_match_an_empty_publication() -> R<()> {
    let cap = capture()?;
    let mut a = fresh(&cap)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let mut model = insert::Model::new("Table");
    model.rows.resize(85, model.rows[1].clone());
    let group = uid();
    b.install(&a.editor, model, group.clone())?;
    assert!(b.work.insert_parts(&group).len() >= 3);
    plain_from(b, 8);
    Ok(())
}

#[test]
fn a_page_added_after_an_unusual_one_follows_most_pages() -> R<()> {
    let cap = capture()?;
    let mut a = fresh(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.work.doc.pages[0].paper = 0x123b40;
    b.publish(&a.editor)?;
    assert_eq!(b.page, 0);
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order[1], 8);
    plain_from(b, 8);
    Ok(())
}

#[test]
fn an_added_page_is_numbered_only_when_more_than_half_are() -> R<()> {
    const DARK: u32 = 0x123b40;
    let cap = capture()?;
    let mut a = fresh(&cap)?;
    let number = |b: &mut Book, page: usize| {
        let stories = b.work.doc.stories.iter();
        let mut on_page = stories.filter(|t| t.frames[0].page == page);
        let id = on_page.next().unwrap().id.clone();
        let role = fields::Role::Number(false);
        b.work.doc.pages[page].fields.insert(id, role);
    };
    let b = a.book.as_mut().unwrap();
    for page in 0..4 {
        b.work.doc.pages[page].paper = DARK;
        number(b, page);
    }
    b.publish(&a.editor)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    // Four of eight: no number, and the earlier of two equally common papers.
    let added = &b.work.doc.pages[8];
    assert_eq!((added.paper, added.fields.len()), (DARK, 0));
    number(b, 4);
    b.publish(&a.editor)?;
    a.page_action(pages::Action::Add)?;
    let added = &a.book.as_ref().unwrap().work.doc.pages[9];
    // Five of nine.
    assert_eq!((added.paper, added.fields.len()), (DARK, 1));
    Ok(())
}

#[test]
fn new_text_breaks_by_knuth_plass_and_the_next_paragraph_follows() -> R<()> {
    let cap = capture()?;
    let mut a = fresh(&cap)?;
    for t in &a.book.as_ref().unwrap().work.doc.stories {
        assert_eq!(t.paragraphs[0].style[0], KNUTH_PLASS);
    }
    type_in(&mut a, "Lantern")?;
    key(&mut a, N::Enter)?;
    type_in(&mut a, "Tide")?;
    let text = current(&mut a)?;
    assert_eq!(text.paragraphs.len(), 2);
    assert!(text.paragraphs.iter().all(|p| p.style[0] == KNUTH_PLASS));
    Ok(())
}
