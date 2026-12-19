//! Create the long linked story and its publication.
use super::*;

pub(super) fn issue(n: usize, rooms: usize) -> Text {
    let paragraphs = (0..n)
        .map(|i| {
            let samples = [STORY, SECOND, THIRD, FOURTH, FIFTH];
            let text = format!(
                "Log {}. {} {}{}",
                i + 1,
                samples[i % 5],
                samples[(i / 5 + 2) % 5],
                if i % 3 == 1 {
                    " By evening, the café at the quay was full."
                } else {
                    ""
                }
            );
            let family = [0, 0, 1, 2, 0, 1, 0][i % 7];
            let style = [2, 3, 18, 23, 0, 0, if i % 4 == 0 { 24 } else { 0 }, 0, 8];
            ParagraphData {
                rules: None,
                serial: 0,
                origins: vec![],
                text: text.clone(),
                style,
                runs: vec![
                    (3, family, 0, 1, 10, 0),
                    (
                        text.len(),
                        family,
                        0,
                        if i % 13 == 0 { 2 } else { 0 },
                        10,
                        0,
                    ),
                ],
                heights: vec![],
                advance: vec![],
            }
        })
        .collect();
    let frames = (0..rooms)
        .map(|i| Room {
            id: format!("frame{i}"),
            page: i,
            rect: [48, 60, 544, 720],
            anchor: None,
        })
        .collect();
    Text {
        id: "coast".into(),
        frames,
        paragraphs,
    }
}

pub(super) fn fixture(n: usize) -> R<(Capture, Vec<Identity>)> {
    use verity_document::{Change, Own, PageSize, ProjectStart};
    use verity_record::{ActorKind, AppendOutcome, GroupEdit, RecordSession};
    let doc = crate::capture()?.publication_base();
    let get = |id| doc.row(id).unwrap().own.clone();
    let Own::Project(project) = get(Identity::PROJECT) else {
        unreachable!()
    };
    let Own::Docket(docket) = get(Identity::STARTING_DOCKET) else {
        unreachable!()
    };
    let Own::Style(style) = get(Identity::BASE_STYLE) else {
        unreachable!()
    };
    let path = std::env::temp_dir().join(format!(
        "verity-long-{}-{:?}-{}.verity",
        std::process::id(),
        std::thread::current().id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    ok(verity_record::create_new(
        &path,
        [37; 32],
        ActorKind::Person,
        "Test",
        None,
        ProjectStart {
            project,
            docket,
            style,
        },
    ))?;
    let mut session = ok(RecordSession::open(&path))?;
    let size = PageSize {
        width: len(640)?,
        height: len(840)?,
    };
    let commands = (0..n)
        .map(|i| Change::AddPage(Identity::STARTING_DOCKET, i, size))
        .collect();
    let result = ok(session.append_group(GroupEdit {
        expected: session.head().unwrap(),
        actor: 1,
        time: None,
        commands,
        worked_from: vec![],
    }))?;
    assert!(
        matches!(result, AppendOutcome::Accepted { .. }),
        "{result:?}"
    );
    let ids = session.document().pages().collect::<Vec<_>>();
    drop(session);
    let cap = ok(Capture::open(&path))?.with_page_links();
    assert_eq!(cap.publication_base().pages().collect::<Vec<_>>(), ids);
    ok(std::fs::remove_file(path))?;
    Ok((cap, ids))
}
