//! Checked heights, sizes and page order across splices of retained AVL trees.
//! Used by: the Document builder cases for shared page runs.

// Compile the private tree here so the single test program can inspect its nodes.
include!("../../src/order.rs");

fn balanced_orders(items: &[Identity]) -> Vec<Order> {
    if items.is_empty() {
        return vec![Order::default()];
    }
    let mut orders = Vec::new();
    for (place, &item) in items.iter().enumerate() {
        let (before, rest) = items.split_at(place);
        let (_, after) = rest.split_at(1);
        let rights = balanced_orders(after);
        for left in balanced_orders(before) {
            let compatible = rights
                .iter()
                .filter(|right| left.height().abs_diff(right.height()) <= 1);
            orders.extend(compatible.map(|right| Order::branch(left.clone(), item, right.clone())));
        }
    }
    orders
}

fn checked_size_and_height(order: &Order) -> (usize, usize) {
    let Some(node) = order.0.as_deref() else {
        return (0, 0);
    };
    let (left_size, left_height) = checked_size_and_height(&node.left);
    let (right_size, right_height) = checked_size_and_height(&node.right);
    assert!(
        left_height.abs_diff(right_height) <= 1,
        "page {:?} has subtree heights {left_height} and {right_height}",
        node.item
    );
    let size = left_size.saturating_add(1).saturating_add(right_size);
    let height = left_height.max(right_height).saturating_add(1);
    assert_eq!((node.count, node.height), (size, height));
    (size, height)
}

fn check_order(order: &Order, items: &[Identity]) {
    assert_eq!(checked_size_and_height(order).0, items.len());
    assert!(order.iter().eq(items.iter().copied()));
    for (position, &item) in items.iter().enumerate() {
        assert_eq!(order.at(position), Some(item));
    }
    assert_eq!(order.at(items.len()), None);
    assert_eq!(order.at(usize::MAX), None);
    assert_eq!(*order, Order::from_slice(items));
}

fn check_single_splices(
    original: &Order,
    pages: &[Identity],
    added: Identity,
) -> Result<(), &'static str> {
    for place in 0..=pages.len() {
        let edited = original.spliced(place, &[], &[added]).ok_or("insertion")?;
        let mut expected = pages.to_vec();
        expected.insert(place, added);
        check_order(&edited, &expected);
    }
    for (place, page) in pages.iter().enumerate() {
        let edited = original
            .spliced(place, std::slice::from_ref(page), &[])
            .ok_or("deletion")?;
        let mut expected = pages.to_vec();
        expected.remove(place);
        check_order(&edited, &expected);
    }
    check_order(original, pages);
    Ok(())
}

#[test]
fn every_single_page_splice_preserves_balance_and_the_retained_order() -> Result<(), &'static str> {
    let mut pages = Vec::new();
    // Eight pages suffice for deletion to rebalance a parent with an equal-height child pair.
    for value in 3..=11 {
        let added = Identity::new(value).ok_or("page identity")?;
        for original in balanced_orders(&pages) {
            check_single_splices(&original, &pages, added)?;
        }
        pages.push(added);
    }
    Ok(())
}

#[test]
fn two_equal_length_dockets_can_have_different_page_orders() -> Result<(), String> {
    use super::pages::{done, id, page, start};
    use verity_document::Change;

    let owner = Identity::STARTING_DOCKET;
    let (first, _) = done(&start()?, Change::AddPage(owner, 0, page()?))?;
    let (before, _) = done(&first, Change::AddPage(owner, 1, page()?))?;
    let (after, _) = done(&before, Change::MovePage(id(4)?, 0))?;
    assert_ne!(before.row(owner), after.row(owner));
    assert_ne!(before, after);
    assert_eq!(done(&after, Change::MovePage(id(4)?, 1))?.0, before);
    Ok(())
}
