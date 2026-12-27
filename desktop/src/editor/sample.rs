//! Build the sample story and its frames.
use super::*;

pub(super) const TITLE: &str = "The last ferry";
pub(super) const STORY: &str = "By six the tide had covered the steps. From the end of the pier we watched a light move across the water.";
pub(super) const SECOND: &str =
    "It winked out behind the breakwater and came back brighter. The ferry was coming home.";
pub(super) const THIRD: &str = "On the deck a boy in a blue coat held a paper boat between his hands. He waited until the ropes were tied, then leaned over the rail and let it go.";
pub(super) const FOURTH: &str = "For a little while the two boats floated side by side. Then the tide caught the little one and carried it out past the light.";
pub(super) const FIFTH: &str = "We stood there until the deck lamps went out, watching the last white fold vanish into the dark.";

/// The sample's own indent steps. No publication uses them.
const INDENT: IndentSteps = IndentSteps {
    step: 18,
    limit: 120,
    back_from_limit: 102,
};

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
    let left = make(2, 48, 162, 336, 275)?;
    let right = make(3, 432, 162, 336, 348)?;
    Ok(ok(Plan::new(vec![title, left, right], Direction::LeftToRight))?.dedicated_first(true))
}
pub fn sample(cap: &Capture) -> Result<Editor<'_>, String> {
    let font = Fonts::load()?;
    let page = Identity::new(4).ok_or("page")?;
    let owner = Identity::new(1).ok_or("owner")?;
    let body = [STORY, SECOND, THIRD, FOURTH, FIFTH];
    let mut story = ok(cap.story(
        cap.revision().ok_or("revision")?,
        owner,
        &format!("{TITLE}{}", body.concat()),
    ))?;
    let mut actions = vec![
        Action::Split(P(0, TITLE.len())),
        Action::Format(0, format(54, 56, Some(Alignment::Centre))?),
    ];
    for (i, text) in body.iter().enumerate() {
        if i + 1 < body.len() {
            actions.push(Action::Split(P(i + 1, text.len())))
        }
        let mut style = format(19, 25, Some(Alignment::Start))?;
        style.after = Some(len(5)?);
        actions.push(Action::Format(i + 1, style));
    }
    let edit = ok(story.preview(&story.stamp(), actions))?;
    let plan = frames(page)?;
    let placed = ok(story.trial_place(&edit, &plan, &font))?;
    if placed.remainder().is_some() {
        return Err("overset".into());
    }
    let camera = Camera {
        size: (816, 560),
        step: NonZeroU32::MIN,
        origin: Point::new(Length::ZERO, Length::ZERO),
    };
    ok(story.accept(edit))?;
    let first = ok(Interaction::new(&story, &plan, &font))?.focus();
    let selection = (first, first);
    Ok(Editor {
        flow: None,
        slots: vec![],
        story,
        font,
        pending: None,
        plan,
        page,
        camera,
        magazine: false,
        indent: INDENT,
        preferred: first.point.x,
        selection,
        tools: Tools::default(),
        proxy: None,
        resizing: None,
        revision: 0,
        cached: Default::default(),
        undo: vec![],
        redo: vec![],
    })
}
