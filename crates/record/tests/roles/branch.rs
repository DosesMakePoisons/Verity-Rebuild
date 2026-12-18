//! Check magazine recovery and grouped replay across multiple writer sessions.
//! Used by the Record publication cases.
use super::{
    Backward, Change, Folder, Forward, RecordSession, change, durable::replace, fingerprint, fs,
    graph, magazine,
};

#[test]
fn grouped_replay_and_branch_with_opaque_data() -> std::io::Result<()> {
    let folder = Folder::new("mixed-group");
    let path = folder.path();
    let backup = folder.0.join("project.verity.bak");
    let (original, _) = graph();
    let opaque = magazine::Parts::from([("future/λ".into(), vec![7; 98_319])]);
    let mut bytes = magazine::base(&original, &opaque)?;
    fs::write(&path, &bytes)?;
    let (first, mut edits) = change(&original, replace(7));
    let (second, title) = change(&first, Change::SetTitle("Edition".into()));
    edits.extend(title);
    let (third, overwrite) = change(&second, replace(8));
    edits.extend(overwrite);
    let (branch, _) = change(&original, replace(9));
    let mut current = original.clone();
    for target in [&third, &original, &third, &original, &branch] {
        let old = fingerprint(&bytes);
        let mut writer = RecordSession::open_magazine(&path, old)?;
        assert!(RecordSession::open_magazine(&path, old).is_err());
        let direction = if current == original {
            Forward
        } else {
            Backward
        };
        let next = if target == &branch {
            branch.clone()
        } else {
            current.replay(&edits, direction).expect("whole group")
        };
        assert_eq!(&next, target);
        let (receipt, _) = writer.save_magazine(&next, magazine::Parts::new())?;
        drop(writer);
        assert_eq!(fs::read(&backup)?, bytes);
        assert!(RecordSession::open_magazine(&path, old).is_err());
        bytes = fs::read(&path)?;
        assert_eq!(fingerprint(&bytes), receipt);
        let (read, saved) = magazine::read(&bytes)?;
        assert_eq!(saved, opaque);
        assert_eq!(&read, target);
        current = read;
    }
    assert!(current.replay(&edits, Forward).is_err());
    Ok(())
}

#[test]
fn recover_valid_prefix_despite_torn_mirror_tail() -> std::io::Result<()> {
    let folder = Folder::new("mixed-damage");
    let path = folder.path();
    let (doc, _) = graph();
    let empty = magazine::Parts::new();
    let original = magazine::base(&doc, &empty)?;
    fs::write(&path, &original)?;
    let mut writer = RecordSession::open_magazine(&path, fingerprint(&original))?;
    let (next, _) = change(&doc, replace(7));
    let (receipt, _) = writer.save_magazine(&next, empty.clone())?;
    drop(writer);
    let mut primary = fs::read(&path)?;
    let mut backup = fs::read(folder.0.join("project.verity.bak"))?;
    *primary.first_mut().expect("magic") ^= 1;
    let expected = (next, empty);
    let length = primary.len();
    // R9. Either stream may hold the only surviving copy of the final generation.
    for junk in [0, 8, length] {
        backup.truncate(original.len());
        backup.extend(std::iter::repeat_n(255, junk));
        for (first, second) in [(&primary, &backup), (&backup, &primary)] {
            assert_eq!(magazine::recover(first, second, length, receipt)?, expected);
            assert!(magazine::recover(first, second, length, [0; 32]).is_err());
        }
    }
    *primary.last_mut().expect("final seal") ^= 1;
    assert!(magazine::recover(&backup, &primary, length, receipt).is_err());
    Ok(())
}

#[test]
fn distinguish_missing_busy_and_divergent_files() -> std::io::Result<()> {
    let folder = Folder::new("named-refusals");
    let path = folder.path();
    let (doc, _) = graph();
    let (next, _) = change(&doc, replace(1));
    let bytes = magazine::base(&doc, &magazine::Parts::new())?;
    let open = || RecordSession::open_magazine(&path, fingerprint(&bytes));
    let message = || open().err().expect("expected refusal").to_string();
    assert!(message().starts_with("Cannot open publication"));
    fs::write(&path, &bytes)?;
    let mut writer = open()?;
    assert!(message().starts_with("Publication already in use"));
    let backup = folder.0.join("project.verity.bak");
    fs::write(&backup, b"unrelated")?;
    let failure = writer
        .save_magazine(&next, magazine::Parts::new())
        .expect_err("divergent");
    assert!(failure.to_string().starts_with("Backup differs"));
    drop(writer);
    assert_eq!(fs::read(backup)?, b"unrelated");
    assert_eq!(fs::read(path)?, bytes);
    Ok(())
}
