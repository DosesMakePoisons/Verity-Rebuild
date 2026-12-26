//! Render an explicitly requested typography preview without starting the window.
use super::*;

pub(super) fn render(
    app: &mut App,
    path: std::path::PathBuf,
    extras: &[String],
) -> Result<(), String> {
    if extras.iter().any(|a| a == "--gaps") {
        app.editor.mode(Mode::Gap);
    }
    if extras.iter().any(|a| a == "--edge") {
        app.editor.tools.edge = Some((1, (1, 0)));
    }
    let mut pixels = vec![0u32; 1120 * 788];
    app.editor.paint(
        (app.view, &mut pixels[1120 * HEIGHT as usize..]),
        false,
        false,
    )?;
    let hover = if extras.iter().any(|a| a == "--preview-hover") {
        app.editor
            .frame_at(app.view, app.view.screen(60, 175), true)
    } else {
        None
    };
    app.editor.guides(
        (app.view, &mut pixels[1120 * HEIGHT as usize..]),
        !app.bar.hide_frames,
        hover,
    );
    app.bar.paint(&app.editor, app.view, &mut pixels)?;
    let mut data = b"BM".to_vec();
    for field in [
        54i32 + 1120 * 788 * 4,
        0,
        54,
        40,
        1120,
        -788,
        0x200001,
        0,
        0,
        0,
        0,
        0,
        0,
    ] {
        data.extend(field.to_le_bytes());
    }
    data.extend(pixels.into_iter().flat_map(u32::to_le_bytes));
    use std::io::Write;
    std::fs::File::create_new(path)
        .and_then(|mut f| f.write_all(&data))
        .map_err(|e| e.to_string())
}
