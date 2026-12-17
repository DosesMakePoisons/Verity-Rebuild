use super::*;

#[test]
fn assets_previous_layout_upgrade() {
    let mut layout = preset(0);
    layout.take(Assets);
    let old = layout.clone();
    upgrade(&mut layout);
    upgrade(&mut layout);
    assert!(layout.valid());
    layout.take(Assets);
    assert_eq!(layout, old);
}
#[test]
fn dock_validates_and_reorders() {
    let mut layout = preset(0);
    layout.dock(Inspect, Right, Some(Output));
    assert_eq!(layout.groups[1].tabs, vec![Type, Arrange, Inspect, Output]);
    assert!(layout.valid());
    layout.groups[0].tabs.push(Inspect);
    assert!(!layout.valid());
    let mut layout = preset(1);
    layout.groups[0].open = Some(Output);
    assert!(!layout.valid());
}
