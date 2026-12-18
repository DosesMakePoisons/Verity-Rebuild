//! Regression cases from the blind D11 review.
use super::*;

#[test]
fn angle_only_stays_in_artwork_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.book.as_mut().unwrap().select_art(Some(1));
    key(&mut a, N::F6)?;
    assert!(!a.transforming());
    replace(&mut a, 4, "12.3")?;
    panel(&mut a, 177, 21)?;
    assert_eq!(a.book.as_ref().unwrap().single_art(), Some(1));
    assert_eq!(result(&a, "@angle")?, "0.0");
    shortcut(&mut a, "y")?;
    assert_eq!(result(&a, "@angle")?, "12.3");
    shortcut(&mut a, "z")?;
    assert_eq!(result(&a, "@angle")?, "0.0");
    Ok(())
}

#[test]
fn last_deletion_tab_and_literal_canonicalization() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    for _ in 0..2 {
        panel(&mut a, 235, 61)?;
        key(&mut a, N::Enter)?;
    }
    assert_eq!(result(&a, "@gap2")?, "5");
    replace(&mut a, 4, "0")?;
    for i in [6, 5] {
        row(&mut a, i, 261)?;
        key(&mut a, N::Delete)?;
        key(&mut a, N::Tab)?;
        type_in(&mut a, "46")?;
        assert_eq!(result(&a, "@left")?, "46");
        key(&mut a, N::Escape)?;
    }
    assert!(!page_art(&a).has_docket());
    assert_eq!(result(&a, "@angle")?, "0.0");
    shortcut(&mut a, "z")?;
    assert!(page_art(&a).has_docket());
    Ok(())
}

#[test]
fn deleting_a_row_keeps_the_result_on_its_own_line() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    panel(&mut a, 235, 61)?;
    key(&mut a, N::Enter)?;
    panel(&mut a, 305, 61)?;
    let answer = |a: &App| -> R<Vec<u32>> {
        let w = a.view.size.0 as usize;
        let y = bar::MAGAZINE_HEIGHT as usize + 99 + 43 * 8;
        let pixels = workspace_pixels(a)?;
        Ok((y..y + 20)
            .flat_map(|i| pixels[(i + 1) * w - 139..(i + 1) * w - 25].iter().copied())
            .filter(|v| *v == crate::font::COLORS[3])
            .collect())
    };
    let before = answer(&a)?;
    assert!(!before.is_empty());
    row(&mut a, 5, 261)?;
    key(&mut a, N::Delete)?;
    assert_eq!(answer(&a)?, before);
    key(&mut a, N::Escape)?;
    Ok(())
}
