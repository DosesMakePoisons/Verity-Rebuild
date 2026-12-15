//! Compare retained writes with their originals, including an unrelated opening.
//! Used by: the Door test program through the private evidence module.
use super::{Arc, Evidence, Identity, Own, ProjectFacts, ProjectText, Write};

fn project(title: &str, author: &str, language: &str) -> Own {
    Own::Project(ProjectFacts {
        title: title.into(),
        author: author.into(),
        language: language.into(),
    })
}

fn edit(earlier: Own, new: Own) -> Vec<Write> {
    vec![Write::Own {
        id: Identity::PROJECT,
        earlier,
        new,
    }]
}

#[test]
fn memory_keeps_both_sides_and_shares_only_unchanged_text() -> Result<(), String> {
    let mut history = ProjectText::default();
    let initial = project("Menu", "Ada", "en");
    let translated = project("Menu", "Ada", "de");
    let renamed = project("Carte", "Ada", "de");
    let first = edit(initial.clone(), translated.clone());
    let second = edit(translated, renamed);
    let one = history.capture(first.clone());
    let two = history.capture(second.clone());
    let (Evidence::Project(language), Evidence::Project(title)) = (&one, &two) else {
        return Err("expected project pair".into());
    };
    assert!(Arc::ptr_eq(&language.earlier.title, &language.new.title));
    assert!(Arc::ptr_eq(&language.earlier.author, &language.new.author));
    assert!(Arc::ptr_eq(&language.new, &title.earlier));
    assert!(Arc::ptr_eq(&title.earlier.language, &title.new.language));
    assert!(language.expanded.get().is_none());
    assert_eq!(one.slice(), first);
    assert_eq!(two.slice(), second);
    assert!(std::ptr::eq(one.slice(), one.slice()));
    let fresh = history.capture(first.clone());
    assert_eq!(one, fresh);
    assert_ne!(one, two);
    assert_ne!(
        one,
        history.capture(edit(initial.clone(), project("Menu", "Ben", "de")))
    );
    assert_ne!(
        one,
        history.capture(edit(
            project("Menu", "Ada", "fr"),
            project("Menu", "Ada", "de")
        ))
    );
    assert_eq!(fresh.slice(), first);
    Ok(())
}

#[test]
fn memory_comparison_checks_all_fields_without_expanding_either_side() -> Result<(), String> {
    let before = project("Lunch", "Ada", "en");
    let after = project("Dinner", "Ben", "fr");
    let original = edit(before.clone(), after.clone());
    let evidence = ProjectText::default().capture(original.clone());
    assert!(evidence.matches(&original));
    assert!(!evidence.matches(&[]));
    assert!(!evidence.matches(&[original.clone(), original].concat()));
    for other in [
        project("Tea", "Ada", "en"),
        project("Lunch", "Cal", "en"),
        project("Lunch", "Ada", "it"),
    ] {
        assert!(!evidence.matches(&edit(other, after.clone())));
    }
    for other in [
        project("Tea", "Ben", "fr"),
        project("Dinner", "Cal", "fr"),
        project("Dinner", "Ben", "it"),
    ] {
        assert!(!evidence.matches(&edit(before.clone(), other)));
    }
    assert_eq!(evidence.creations().count(), 0);
    let Evidence::Project(pair) = evidence else {
        return Err("expected shared text".into());
    };
    assert!(pair.expanded.get().is_none());
    Ok(())
}
