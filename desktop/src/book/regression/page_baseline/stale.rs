use super::*;
mod guard;

#[test]
fn r1_04_real_reflow_moves_visible_target() -> R<()> {
    reflow(Add)
}
#[test]
fn r1_04_real_reflow_moves_source() -> R<()> {
    reflow(Move(2, 0, false))
}
#[test]
fn r1_04_real_reflow_moves_destination() -> R<()> {
    reflow(Move(0, 2, false))
}

fn reflow(cmd: Action) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    let story = linked(&mut a, &path)?;
    let b = a.book.as_mut().unwrap();
    if matches!(cmd, Add) {
        b.viewing.browse = Some(2);
    }
    let prior = history(b)?;
    INPUT.set(Some(checkpoint));
    let result = a.execute(Do::Page(cmd));
    let b = a.book.as_ref().unwrap();
    let c = CHECKPOINT.take().unwrap();
    assert_eq!(c.orders.display, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    println!("After reflow {result:?}, {:?}", orders(b));
    assert!(result.unwrap_err().contains("Choose the target again"));
    assert_eq!(orders(b), c.orders);
    assert_eq!(history(b)?, prior);
    assert_eq!(b.work.live.slots, c.slots);
    assert!(b.changes.dirty && b.changes.history_dirty);
    assert_eq!(
        b.work.doc.stories[story].paragraphs[0].text,
        "Hello Hello Hello"
    );
    assert!(ok(serde_json::to_vec(&b.work.doc.stories))? == c.stories);
    if matches!(cmd, Add) {
        a.visit(2)?;
        add(&mut a, &path, false, false)?;
    } else {
        a.execute(Do::Page(cmd))?;
        let b = a.book.as_ref().unwrap();
        let mut expected = c.orders.display;
        let Move(from, to, _) = cmd else {
            unreachable!()
        };
        expected.retain(|&i| i != from);
        expected.insert(expected.iter().position(|&i| i == to).unwrap(), from);
        assert_eq!(b.work.paging.order, expected);
        assert_eq!(history(b)?, [prior[0] + 1, 0]);
    }
    Ok(())
}

fn replace_endpoint(b: &mut Book, e: &Editor) -> R<()> {
    b.work.doc.pages[0].id = uid();
    checkpoint(b, e)
}

#[test]
fn r1_04_move_endpoint_replaced() -> R<()> {
    interrupted(Move(1, 0, false), false, replace_endpoint)
}

#[test]
fn r1_04_late_move_endpoint_replaced() -> R<()> {
    interrupted(Move(1, 0, false), true, replace_endpoint)
}

fn last_manual(b: &mut Book, e: &Editor) -> R<()> {
    let source = b.visible_page();
    let mut seq = b.work.sequence();
    seq.removed = seq.pages.iter().copied().filter(|&p| p != source).collect();
    seq.pages = vec![source];
    b.work.doc.pages[0].sequence = Some(seq);
    b.reset_order()?;
    b.publish(e)?;
    assert!(b.check_page(Delete, false).is_err());
    checkpoint(b, e)
}

#[test]
fn r1_04_delete_eligibility() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let trial = Trial::new()?;
    save(&mut a, &trial.path())?;
    a.visit(0)?;
    INPUT.set(Some(last_manual));
    let result = a.execute(Do::Page(Delete));
    let c = CHECKPOINT.take().unwrap();
    let b = a.book.as_ref().unwrap();
    println!("After eligibility change {result:?}, {:?}", orders(b));
    assert!(result.is_err());
    assert_eq!(orders(b), c.orders);
    assert_eq!(history(b)?, c.history);
    assert_eq!(b.work.live.slots, c.slots);
    Ok(())
}

// Act on a linked story with unpublished growth. Each probe changes one
// assumption about the requested page, once, before or after the old check.
fn interrupted(cmd: Action, late: bool, probe: Probe) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    let story = linked(&mut a, &path)?;
    let original = ok(fs::read(&path))?;
    if late {
        CHANGE.set(Some(probe))
    } else {
        INPUT.set(Some(probe))
    }
    let result = a.execute(Do::Page(cmd));
    let c = CHECKPOINT.take().ok_or("probe not reached")?;
    let b = a.book.as_ref().unwrap();
    println!(
        "late={late} result={result:?}, visible {} -> {}, {:?} -> {:?}, history {:?} -> {:?}",
        c.source,
        b.visible_page(),
        c.orders,
        orders(b),
        c.history,
        history(b)?
    );
    assert_eq!(
        b.work.doc.stories[story].paragraphs[0].text,
        "Hello Hello Hello"
    );
    assert!(b.changes.dirty && b.changes.history_dirty);
    assert!(ok(fs::read(&path))? == original);
    assert!(result.is_err(), "A stale page request was accepted");
    assert_eq!(orders(b), c.orders);
    assert_eq!(history(b)?, c.history);
    assert_eq!(b.visible_page(), c.source);
    assert_eq!(b.work.live.slots, c.slots);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories))? == c.stories);
    assert!(!a.transforming());
    Ok(())
}

fn switch_focus(b: &mut Book, e: &Editor) -> R<()> {
    assert_eq!(b.visible_page(), 1);
    assert_eq!(b.work.rank(8), 2);
    b.viewing.browse = Some(8);
    checkpoint(b, e)
}

fn hide(b: &mut Book, e: &Editor, slot: usize) -> R<()> {
    let mut seq = b.work.sequence();
    seq.pages.retain(|&p| p != slot);
    seq.removed.push(slot);
    b.work.doc.pages[0].sequence = Some(seq);
    b.reset_order()?;
    b.publish(e)?;
    assert!(!b.work.paging.order.contains(&slot));
    checkpoint(b, e)
}

#[test]
fn r1_04_focus_follows_continuation() -> R<()> {
    interrupted(Add, false, switch_focus)
}

#[test]
fn r1_04_target_replaced_at_same_rank() -> R<()> {
    interrupted(Add, false, |b, e| {
        let n = b.visible_page();
        b.work.doc.pages[n].id = uid();
        checkpoint(b, e)
    })
}

#[test]
fn r1_04_target_hidden() -> R<()> {
    interrupted(Add, false, |b, e| hide(b, e, b.visible_page()))
}

#[test]
fn r1_04_late_add_focus_change() -> R<()> {
    interrupted(Add, true, switch_focus)
}

#[test]
fn r1_04_late_move_endpoint_hidden() -> R<()> {
    // 0 and 1 precede the new continuation. Neither moves during reflow.
    interrupted(Move(1, 0, false), true, |b, e| hide(b, e, 0))
}

#[test]
fn r1_04_delete_new_library_source() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let i = a.book.as_ref().unwrap().active;
    INPUT.set(Some(|b, e| {
        let page = &mut b.work.doc.pages[2];
        let id = page.objects[1].id.clone();
        let link = ok(serde_json::from_value(serde_json::json!({
            "source":id,"style":false,"name":"Cover photograph"
        })))?;
        page.shared.insert(id, link);
        library::validate(&b.work.doc)?;
        b.publish(e)?;
        assert!(b.check_page(Delete, false).is_err());
        checkpoint(b, e)
    }));
    let result = a.execute(Do::Page(Delete));
    let c = CHECKPOINT.take().unwrap();
    let b = a.book.as_ref().unwrap();
    println!("New library source {result:?}, {:?}", orders(b));
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[i]))? == text);
    assert!(b.work.doc.pages[2].defines());
    assert!(result.is_err(), "Deleted a newly protected source");
    assert_eq!(orders(b), c.orders);
    assert_eq!(history(b)?, c.history);
    Ok(())
}
