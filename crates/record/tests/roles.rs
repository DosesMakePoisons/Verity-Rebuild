//! Page role links across edits, recovery and publication storage.
use super::Folder;
use crate::{
    FieldValue, RecordSession, document_fields, fingerprint, magazine, open_document, publication,
};
use Direction::{Backward, Forward};
use PageRole::{Authored, Continuation, Reserved};
use std::fs;
use verity_document::publication::{Frame, Paragraph, Story};
use verity_document::{
    Change, Direction, Document, Identity, Outcome, Own, PageFormat, PageRole, PageSize, Refusal,
    Row, Write,
};
use verity_numbers::length::Length;

fn id(n: u64) -> Identity {
    Identity::new(n).expect("fixture ID")
}
fn change(doc: &Document, change: Change) -> (Document, Vec<Write>) {
    let Outcome::Done(next, writes, _) = doc.apply(change).expect("valid change") else {
        unreachable!("fixture must change")
    };
    (next, writes)
}
fn plain() -> Document {
    let doc = Document::new(super::start()).expect("project");
    let width = Length::new(300).expect("size");
    let doc = change(
        &doc,
        Change::AddPage(
            Identity::STARTING_DOCKET,
            0,
            PageSize {
                width,
                height: width,
            },
        ),
    )
    .0;
    let doc = change(
        &doc,
        Change::MakeFormat(PageFormat {
            border_width: width,
        }),
    )
    .0;
    change(&doc, Change::LinkFormat(vec![id(3)], Some(id(4)))).0
}
fn graph() -> (Document, [Write; 3]) {
    let page = id(3);
    let story = Own::Story(Story {
        key: "Title".into(),
        paragraphs: vec![id(102)],
        frames: vec![id(103)],
    });
    let para = Own::Paragraph(Paragraph {
        text: String::new(),
        rules: verity_document::story::ParagraphRules::default(),
        style: [0; 9],
        heights: vec![],
        advances: vec![],
        formats: vec![],
        provenance: vec![],
    });
    let frame = Own::Frame(Frame {
        key: "Cover".into(),
        page,
        rect: [0, 0, 32, 40],
        anchor: None,
    });
    let writes = [(id(101), story), (id(102), para), (id(103), frame)].map(|(id, own)| {
        Write::Made(Row {
            id,
            own,
            order: vec![],
        })
    });

    (plain().replay(&writes, Forward).expect("story"), writes)
}
fn assigned() -> PageRole {
    Reserved {
        purpose: Some("Plate 3".into()),
        allowed_owner: Some(id(101)),
    }
}
fn generated() -> PageRole {
    Continuation { owner: id(101) }
}
fn set(role: PageRole) -> Change {
    Change::SetPageRole(id(3), role)
}

#[test]
fn roles_owner_removal_requires_release_and_undo_restores_dependency() {
    let (doc, graph) = graph();
    for role in [generated(), assigned()] {
        let (owned, _) = change(&doc, set(role.clone()));
        assert!(matches!(owned.apply(set(role)), Ok(Outcome::NothingToDo)));
        assert!(owned.replay(&graph, Backward).is_err());
        let (kept, mut group) = change(&owned, set(Authored));
        assert_eq!(kept, doc);
        group.extend(graph.clone().map(|w| match w {
            Write::Made(r) => Write::Removed(r),
            Write::Removed(_) | Write::Own { .. } | Write::List { .. } => {
                unreachable!("fixture creation")
            }
        }));
        let released = owned.replay(&group, Forward).expect("promote and remove");
        assert_eq!(released.snapshot().rows, plain().snapshot().rows);
        assert_eq!(Document::open(released.snapshot()), Ok(released.clone()));
        let restored = released.replay(&group, Backward).expect("undo");
        assert_eq!(restored, owned);
        assert_eq!(restored.replay(&group, Forward), Ok(released));
    }
}

fn refused(doc: &Document, role: PageRole) {
    assert!(doc.apply(set(role.clone())).is_err());
    let mut snapshot = doc.snapshot();
    let row = &mut snapshot.rows[3];
    let earlier = row.own.clone();
    let Own::Page(page) = &mut row.own else {
        unreachable!("page")
    };
    page.role = role;
    let write = Write::Own {
        id: row.id,
        earlier,
        new: row.own.clone(),
    };
    assert!(Document::open(snapshot).is_err());
    assert!(doc.replay(&[write], Forward).is_err());
}
#[test]
fn roles_bad_links_fail_in_commands_open_and_untrusted_replay() {
    let (doc, _) = graph();
    for owner in [id(3), id(4), id(102), id(103), id(104)] {
        refused(&doc, Continuation { owner });
        refused(
            &doc,
            Reserved {
                purpose: None,
                allowed_owner: Some(owner),
            },
        );
    }
    let empty = plain();
    refused(&empty, generated());
    refused(&empty, assigned());
    for label in [
        String::new(),
        " leading".into(),
        "a\nb".into(),
        "x".repeat(201),
    ] {
        refused(
            &empty,
            Reserved {
                purpose: Some(label),
                allowed_owner: None,
            },
        );
    }
    assert!(matches!(
        doc.apply(Change::SetPageRole(id(101), Authored)),
        Err(Refusal::WrongKind(_))
    ));
}

#[test]
fn roles_round_trip_journal_backup_and_publication() {
    let folder = Folder::new("page-roles");
    let path = folder.path();
    let (mut doc, _) = graph();
    let parts = magazine::Parts::new();
    let mut prior = magazine::base(&doc, &parts).expect("base");
    fs::write(&path, &prior).expect("start");
    let mut writer = RecordSession::open_magazine(&path, fingerprint(&prior)).expect("open");
    for role in [
        generated(),
        assigned(),
        Reserved {
            purpose: None,
            allowed_owner: None,
        },
        Authored,
    ] {
        doc = change(&doc, set(role)).0;
        assert_eq!(doc.page_format(id(3)), Ok(Some(id(4))));
        writer.save_magazine(&doc, parts.clone()).expect("save");
        assert_eq!(
            fs::read(folder.0.join("project.verity.bak")).expect("backup"),
            prior
        );
        prior = fs::read(&path).expect("read");
        assert_eq!(magazine::read(&prior).expect("journal").0, doc);
        let bytes = publication::encode(&doc, b"meta");
        assert_eq!(
            publication::decode(&bytes),
            Some((doc.clone(), b"meta".as_slice()))
        );
    }
}

#[test]
fn roles_legacy_format_and_malformed_extensions() -> Result<(), String> {
    use FieldValue::{Group, Nothing, Whole};
    let (doc, _) = graph();
    let fields = document_fields(&doc);
    let Group(row) = &fields.rows[3] else {
        return Err("page".into());
    };
    let Group(own) = &row[2] else {
        return Err("fields".into());
    };
    assert_eq!(own[3], Whole(4));
    assert_eq!(open_document(fields).expect("legacy"), doc);
    for bad in [
        vec![Whole(2), Nothing, Whole(1), Whole(101)],
        vec![Whole(1), Nothing, Whole(9), Whole(101)],
        vec![Whole(1), Nothing, Whole(1), Nothing],
        vec![Whole(1), Nothing, Whole(1), Whole(101), Nothing],
        vec![Whole(1), Nothing, Whole(2), Nothing],
        vec![Whole(1), Nothing, Whole(2), Whole(4), Nothing],
        vec![Whole(1), Nothing, Whole(2), Nothing, Whole(-1)],
    ] {
        let mut fields = document_fields(&doc);
        let Group(row) = &mut fields.rows[3] else {
            return Err("page".into());
        };
        let Group(own) = &mut row[2] else {
            return Err("fields".into());
        };
        own[3] = Group(bad);
        assert!(open_document(fields).is_err());
    }
    Ok(())
}

#[test]
fn paragraph_rules_preserve_legacy_bytes_and_reject_bad_extensions() -> Result<(), String> {
    use FieldValue::{Group, List, Whole};
    use verity_document::story::ParagraphRules;
    let (doc, _) = graph();
    let key = id(102);
    let Own::Paragraph(p) = &doc.row(key).ok_or("paragraph")?.own else {
        return Err("kind".into());
    };
    let legacy = publication::paragraph(p.clone());
    let Group(old) = &legacy else {
        return Err("legacy".into());
    };
    assert_eq!(old.len(), 5);
    assert_eq!(
        publication::paragraph(publication::read_paragraph(&legacy).ok_or("read")?),
        legacy
    );
    let mut next = p.clone();
    next.rules = ParagraphRules::read([2, 1, 1, 3, 2]).ok_or("rules")?;
    let (new, writes) = change(&doc, Change::SetParagraph(key, Box::new(next.clone())));
    let bytes = publication::encode(&new, b"");
    assert_eq!(publication::decode(&bytes).ok_or("decode")?.0, new);
    assert_eq!(new.replay(&writes, Backward), Ok(doc));
    let Group(mut stored) = publication::paragraph(next) else {
        return Err("extension".into());
    };
    assert_eq!(stored.len(), 7);
    for bad in [
        [3, 0, 0, 1, 1],
        [1, 2, 0, 1, 1],
        [0, 1, 2, 1, 1],
        [2, 0, 0, 0, 1],
        [2, 0, 0, 1, 256],
        [0, 0, 0, 1, 1],
    ] {
        stored[6] = List(bad.into_iter().map(Whole).collect());
        assert!(publication::read_paragraph(&Group(stored.clone())).is_none());
    }
    Ok(())
}

#[path = "roles/durable.rs"]
mod durable;

#[path = "roles/branch.rs"]
mod branch;
