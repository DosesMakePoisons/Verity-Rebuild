//! Draw a synthetic page on the shared Door fixture into a new BMP file.
//! Used by: manual inspection of processor output.
use std::{
    fs::File,
    io::{BufWriter, Write},
    num::{NonZeroU32, NonZeroU64},
    path::Path,
};
use verity_door::{
    Capture,
    story::{
        Action, Identity, Overrides, Position as P, Span,
        measure::{Direction, Length},
        placement::{Frame, Plan, Point, Size},
    },
};
use verity_stand_in::StandIn;
use verity_window::{Camera, Image, Marks};

const TITLE: &str = "The last ferry";
const STORY: &str = concat!(
    "By six the tide had covered the steps. From the end of the pier we watched a light move across the water. ",
    "It winked out behind the breakwater and came back brighter. The ferry was coming home. ",
    "On the deck a boy in a blue coat held a paper boat between his hands. He waited until the ropes were tied, ",
    "then leaned over the rail and let it go. For a little while the two boats floated side by side."
);
fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|e| format!("{e:?}"))
}
fn len(n: i64) -> Result<Length, String> {
    ok(Length::new(n))
}
fn format(size: i64, leading: i64) -> Result<Overrides, String> {
    Ok(Overrides {
        composition: verity_door::story::Composition::default(),
        alignment: None,
        size: Some(len(size)?),
        leading: Some(len(leading)?),
        start: Some(Length::ZERO),
        end: Some(Length::ZERO),
        first: Some(Length::ZERO),
        before: Some(Length::ZERO),
        after: Some(Length::ZERO),
    })
}
fn frames(page: Identity) -> Result<Plan<'static>, String> {
    let make = |key, x, y, w, h| -> Result<Frame<'static>, String> {
        Ok(Frame {
            key: NonZeroU64::new(key).ok_or("key")?,
            page,
            origin: Point::new(len(x)?, len(y)?),
            size: ok(Size::new(len(w)?, len(h)?))?,
            obstacles: &[],
        })
    };
    let title = make(1, 48, 42, 720, 72)?;
    let left = make(2, 48, 162, 336, 216)?;
    let right = make(3, 432, 162, 336, 216)?;
    ok(Plan::new(vec![title, left, right], Direction::LeftToRight))
}

fn draw(edited: bool) -> Result<Image, String> {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../door/tests/fixtures/shared.bin");
    let cap = ok(Capture::open(&fixture))?;
    let page = Identity::new(4).ok_or("page")?;
    let owner = Identity::new(1).ok_or("owner")?;
    let mut story = ok(cap.story(
        cap.revision().ok_or("revision")?,
        owner,
        &format!("{TITLE}{STORY}"),
    ))?;
    let edit = ok(story.preview(
        &story.stamp(),
        [
            Action::Split(P(0, TITLE.len())),
            Action::Format(0, format(72, 54)?),
            Action::Format(1, format(24, 27)?),
        ],
    ))?;
    let plan = frames(page)?;
    let placed = ok(story.trial_place(&edit, &plan, &StandIn))?;
    if placed.remainder().is_some() {
        return Err("overset".into());
    }
    let camera = Camera {
        size: (816, 432),
        step: NonZeroU32::MIN,
        origin: Point::new(Length::ZERO, Length::ZERO),
    };
    let start = STORY.find("a light").ok_or("start")?;
    let end = STORY
        .find("water.")
        .ok_or("end")?
        .checked_add(5)
        .ok_or("end")?;
    let marks = Marks {
        selection: Some(Span(P(1, start), P(1, end))),
        cursor: ok(placed.carets(P(1, end)))?.first().copied(),
    };
    let image = ok(camera.draw(&placed, page, marks))?;
    ok(story.accept(edit))?;
    let current = ok(story.place(&story.stamp(), &plan, &StandIn))?;
    if ok(camera.draw(&current, page, marks))? != image {
        return Err("preview changed".into());
    }
    if edited {
        return change(&mut story, &plan, page, &camera);
    }
    Ok(image)
}

fn change(
    story: &mut verity_door::story::Story<'_>,
    plan: &Plan<'_>,
    page: Identity,
    camera: &Camera,
) -> Result<Image, String> {
    use verity_window::{Command, InputError, Interaction, Overflow};
    let mut ui = ok(Interaction::new(story, plan, &StandIn))?;
    for (pixel, extend) in [((294, 229), false), ((318, 258), true)] {
        let choices = ok(ui.targets(camera, page, pixel))?;
        let [hit] = choices.as_slice() else {
            return Err("ambiguous frame".into());
        };
        ok(ui.point(hit.caret.ok_or("empty")?, extend))?;
    }
    if ok(ui.fragments())? != [["a light move across the water"]] {
        return Err("unexpected range".into());
    }
    let (review, preview) = ok(ui.review_with(
        Command::Text("a lantern drift toward the pier"),
        |trial| {
            camera
                .draw(trial, page, Marks::default())
                .map_err(InputError::View)
        },
    ))?
    .ok_or("unchanged")?;
    let edit = ok(review.finish(Overflow::RequireFit))?;
    ok(story.accept(edit))?;
    let after = ok(story.place(&story.stamp(), plan, &StandIn))?;
    if ok(camera.draw(&after, page, Marks::default()))? != preview {
        return Err("edit mismatch".into());
    }
    Ok(preview)
}

fn main() -> Result<(), String> {
    let path = std::env::args_os().nth(1).ok_or("provide a new BMP path")?;
    let image =
        draw(std::env::args_os().nth(2).as_deref() == Some(std::ffi::OsStr::new("--edited")))?;
    let mut out = BufWriter::new(ok(File::create_new(path))?);
    ok(bitmap(&image, &mut out))?;
    ok(out.flush())
}

fn bitmap(image: &Image, out: &mut impl Write) -> std::io::Result<()> {
    use std::io::Error;
    let height = i32::try_from(image.rows().len()).map_err(Error::other)?;
    let width = i32::try_from(image.rows().next().ok_or(Error::other("empty"))?.len())
        .map_err(Error::other)?;
    let size = height
        .checked_mul(width)
        .and_then(|n| n.checked_mul(4))
        .and_then(|n| n.checked_add(54))
        .ok_or(Error::other("size"))?;
    out.write_all(b"BM")?;
    for field in [
        size,
        0,
        54,
        40,
        width,
        height.checked_neg().ok_or(Error::other("height"))?,
    ] {
        out.write_all(&field.to_le_bytes())?;
    }
    out.write_all(&[1, 0, 32, 0])?;
    out.write_all(&[0; 24])?;
    for row in image.rows() {
        for &[r, g, b] in row {
            out.write_all(&[b, g, r, 0])?;
        }
    }
    Ok(())
}
