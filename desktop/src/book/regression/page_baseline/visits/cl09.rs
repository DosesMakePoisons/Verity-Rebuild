//! CL09. Story, artwork and missed-Add history each replay only their own entry.
use super::*;

type Told = (String, Vec<usize>, Orders, [usize; 2], Page);
fn told(a: &App, i: usize) -> R<Told> {
    let b = a.book.as_ref().unwrap();
    let t = &b.work.doc.stories[i];
    let rooms = t.frames.iter().map(|f| f.page).collect();
    let text = t.paragraphs[0].text.clone();
    Ok((
        text,
        rooms,
        orders(b),
        history(b)?,
        b.work.doc.pages[3].clone(),
    ))
}

#[test]
fn cl09_growth_undo_and_redo_keep_unrelated_artwork() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &path)?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    let (key, plain) = (b.work.doc.stories[i].id.clone(), b.work.doc.pages[3].paper);
    b.work.doc.pages[3].paper ^= 0xff;
    b.publish(&a.editor)?;
    let added = b.work.live.slots[8];
    let grown = told(&a, i)?;
    assert_eq!(
        (grown.0.as_str(), &grown.1[..], grown.3),
        ("Hello Hello Hello", &[1, 1, 8][..], [1, 0])
    );
    assert!(!a.transforming());
    shortcut(&mut a, "z")?;
    let flat: Vec<usize> = (0..8).collect();
    let (native, manual) = (flat.clone(), flat.clone());
    let level = Orders {
        native,
        manual,
        display: flat,
    };
    let undone = told(&a, i)?;
    assert_eq!(undone.0, "Hello Hello");
    assert_eq!(
        (&undone.1[..], &undone.2, undone.3),
        (&[1, 1][..], &level, [1, 0])
    );
    assert!(undone.4 == grown.4, "Undo of growth touched the artwork");
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    let j = a
        .book
        .as_ref()
        .unwrap()
        .work
        .destination(&key)
        .ok_or("linked story")?;
    assert!(
        undone == told(&a, j)?,
        "Undo of growth did not reach the file"
    );
    let b = a.book.as_mut().unwrap();
    b.focus(&mut a.editor, 1, j)?;
    a.history(true)?;
    assert!(grown == told(&a, j)?, "Redo lost the growth or the artwork");
    assert!(a.book.as_ref().unwrap().work.live.slots[8] == added);
    // The artwork entry is still the next one on its own stack.
    a.enter_select();
    shortcut(&mut a, "z")?;
    let last = told(&a, j)?;
    assert_eq!((last.3, last.4.paper, &last.2), ([0, 1], plain, &grown.2));
    assert_eq!((last.0, last.1), (grown.0, grown.1));
    Ok(())
}

#[test]
fn cl09_stale_add_undo_spends_neither_stack() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let (i, plain) = (b.active, b.work.doc.pages[3].paper);
    b.work.doc.pages[3].paper ^= 0xff;
    b.publish(&a.editor)?;
    paragraph(&mut a)?;
    fail_add(&mut a, BeforeVisit)?;
    let undo = button_action(&a, UNDO)?;
    let grown = orders(a.book.as_ref().unwrap());
    // Undo, then Redo, returns the identical entry. Only its turn is new.
    let turns: [(&str, [usize; 2]); 2] = [("z", [1, 1]), ("y", [2, 0])];
    for (key, steps) in turns {
        shortcut(&mut a, key)?;
        assert!(button_x(&a, UNDO).is_err());
        let b = a.book.as_ref().unwrap();
        let old = (
            parts(b, &a.editor)?,
            b.work.live.document.clone(),
            orders(b),
        );
        let reason = a.execute(undo).unwrap_err();
        assert_eq!(reason.contains("was not undone"), key == "y", "{reason}");
        let b = a.book.as_ref().unwrap();
        assert!(
            old == (
                parts(b, &a.editor)?,
                b.work.live.document.clone(),
                orders(b)
            )
        );
        assert_eq!(history(b)?, steps);
        assert!(b.visit_pending() && b.work.doc.pages[3].paper != plain);
    }
    let b = a.book.as_mut().unwrap();
    assert_eq!(grown, orders(b));
    assert_eq!(
        b.work.doc.stories[i].paragraphs[0].text,
        "A paragraph before Add."
    );
    b.focus(&mut a.editor, 2, i)?;
    a.set_mode(Mode::Text);
    let text = bytes(&mut a)?;
    a.history(false)?;
    assert!(
        text != bytes(&mut a)?,
        "The accepted paragraph lost its Undo"
    );
    assert_eq!(history(a.book.as_ref().unwrap())?, [2, 0]);
    a.enter_select();
    for (steps, paper) in [([1, 1], plain ^ 0xff), ([0, 2], plain)] {
        shortcut(&mut a, "z")?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(
            (history(b)?, b.work.total(), b.work.doc.pages[3].paper),
            (steps, 8, paper)
        );
    }
    Ok(())
}
