//! Build the catalog once. Check live destinations before dispatching a saved row.
use super::*;
use verity_studio::Selection;
const CHANGED: &str = "Search target changed. Reopen search.";

pub(super) struct Focus {
    page: String,
    story: String,
    selecting: bool,
    targets: Selection,
}

impl Focus {
    pub(super) fn capture(b: &Book) -> Self {
        Self {
            page: b.doc.pages[b.page].id.clone(),
            story: b.doc.stories[b.active].id.clone(),
            selecting: b.transform.enabled,
            targets: b.selected_targets().clone(),
        }
    }
    pub(super) fn check(&self, b: &Book) -> R<()> {
        if b.doc.pages.get(b.page).is_some_and(|p| p.id == self.page)
            && b.doc
                .stories
                .get(b.active)
                .is_some_and(|s| s.id == self.story)
            && self.selecting == b.transform.enabled
            && self.targets == *b.selected_targets()
        {
            Ok(())
        } else {
            Err(CHANGED.into())
        }
    }
}

pub(super) struct ResultRow {
    pub(super) entry: Entry,
    target: Destination,
}

#[derive(PartialEq)]
enum Destination {
    Current,
    Page(String),
    Story(String, Option<u64>),
    Definition(String),
}

impl Destination {
    fn lookup(b: &Book, cmd: Do, definitions: &[&str]) -> Option<Self> {
        use fields::Action::{Continue, Paragraph, Reference};
        use library::Action::{Bind, Place, Source};
        let threads::Dest(i, paragraph) = match cmd {
            Do::Visit(i) => return Some(Self::Page(b.doc.pages.get(i)?.id.clone())),
            Do::Library(Source(i) | Place(i) | Bind(i)) => {
                return Some(Self::Definition(definitions.get(i)?.to_string()));
            }
            Do::Outline(i) | Do::Assign(Reference(i, _) | Continue(i)) => threads::Dest(i, None),
            Do::Jump(d) | Do::Inline(d) | Do::Assign(Paragraph(d, _)) => d,
            _ => return Some(Self::Current),
        };
        let story = b.doc.stories.get(i)?;
        let serial = match paragraph {
            Some(j) => Some(story.paragraphs.get(j)?.serial),
            None => None,
        };
        Some(Self::Story(story.id.clone(), serial))
    }
}

impl ResultRow {
    pub(super) fn bind(b: &Book, entries: Vec<Entry>) -> Vec<Self> {
        let ids = if entries.iter().any(|(_, cmd)| matches!(cmd, Do::Library(_))) {
            b.definition_ids().collect()
        } else {
            Vec::new()
        };
        entries
            .into_iter()
            .filter_map(|entry| {
                let target = Destination::lookup(b, entry.1, &ids)?;
                Some(Self { entry, target })
            })
            .collect()
    }
    pub(super) fn resolve(&self, b: &Book) -> R<Do> {
        let cmd = self.entry.1;
        if let Do::Visit(i) = cmd
            && !b.order.contains(&i)
        {
            return Err(CHANGED.into());
        }
        let ids = if matches!(self.target, Destination::Definition(_)) {
            b.definition_ids().collect()
        } else {
            Vec::new()
        };
        if Destination::lookup(b, cmd, &ids).as_ref() != Some(&self.target) {
            return Err(CHANGED.into());
        }
        Ok(cmd)
    }
}

pub(super) fn file_commands() -> Vec<Entry> {
    [
        ("Open publication    Ctrl+O", Do::Open),
        ("Save    Ctrl+S", Do::Save),
        ("Save as    Ctrl+Shift+S", Do::SaveAs),
        ("Add text frame", Do::AddText),
        ("Place image", Do::Asset(assets::Action::Place)),
        ("Page colour", Do::PageColor),
        ("Fit page", Do::Tool(Tool::Zoom(0))),
        ("Export PNG", Do::Export),
    ]
    .map(|(s, a)| (s.into(), a))
    .into()
}
pub(super) fn catalog(b: &Book) -> Vec<Entry> {
    let mut rows = file_commands();
    rows.push((
        "Components and shared styles".into(),
        Do::Library(library::Action::Open),
    ));
    rows.extend(
        b.library_rows()
            .into_iter()
            .filter_map(|(s, c)| Some((format!("Library   /   {s}"), c?))),
    );
    rows.extend(insert::commands(b));
    rows.push(("Insert menu".into(), Do::Palette(Picker::Inserts)));
    rows.extend(pages::COMMANDS.map(|(label, cmd)| (format!("{label} page"), Do::Page(cmd))));
    if b.selected_picture().is_some() {
        use assets::{Action, Caption};
        rows.extend(
            [
                ("Image metadata", Action::Metadata),
                ("Automatic caption", Action::Caption(Caption::Title)),
                ("Remove automatic caption", Action::Caption(Caption::Off)),
            ]
            .map(|(s, c)| (s.into(), Do::Asset(c))),
        );
    }
    if let Some(i) = b.single_art() {
        rows.extend(
            b.object_actions(i)
                .filter(|&a| a != ObjectAction::EditInsert)
                .map(|a| (a.label().into(), Do::Object(a))),
        );
    }
    rows.extend([
        ("Undo    Ctrl+Z".into(), Do::Tool(Tool::Undo)),
        ("Redo    Ctrl+Y".into(), Do::Tool(Tool::Redo)),
        ("Facing pages / Spreads".into(), Do::Spreads),
        ("Show or hide panels".into(), Do::Panels),
        ("Preview publication".into(), Do::Preview),
        ("Zoom in".into(), Do::Tool(Tool::Zoom(1))),
        ("Zoom out".into(), Do::Tool(Tool::Zoom(-1))),
        ("Save workspace to Custom".into(), Do::SaveLayout),
        ("Reset workspace".into(), Do::Reset),
        (
            if b.docks.locked() {
                "Unlock docks"
            } else {
                "Lock docks"
            }
            .into(),
            Do::Lock,
        ),
        ("Type tool".into(), Do::Deselect),
        ("Rotate tool".into(), Do::Pick(transform::Pick::Rotate)),
        ("Toggle frames".into(), Do::Tool(Tool::Frames)),
        ("Move frame".into(), Do::Tool(Tool::Mode(Mode::Grab))),
        ("Resize frame".into(), Do::Tool(Tool::Mode(Mode::Extend))),
    ]);
    for (i, name) in docks::NAMES.iter().enumerate() {
        rows.push((format!("Workspace   /   {name}"), Do::Preset(i)));
    }
    for id in docks::ALL {
        rows.push((format!("Show panel   /   {}", id.name()), Do::Show(id)));
    }
    rows.push((
        "Fields   /   Configure text frame".into(),
        Do::Palette(Picker::Fields),
    ));
    rows.extend(b.outline());
    rows.extend(b.field_commands());
    for i in 0..b.total() {
        rows.push((
            format!("Page {}   /   {}", i + 1, b.page_name(b.order[i])),
            Do::Visit(b.order[i]),
        ));
    }
    let mut commands = docks::rows::arrange_rows();
    if b.selected().is_none() && !b.transform.enabled {
        commands.extend(docks::rows::type_rows());
        for (i, name) in ["Bold", "Italic", "Underline", "Strike", "Highlight"]
            .iter()
            .enumerate()
        {
            rows.push((name.to_string(), Do::Tool(Tool::Set(Format::Flag(1 << i)))));
        }
    }
    rows.extend(
        commands
            .into_iter()
            .filter_map(|(name, cmd)| Some((name, cmd?))),
    );
    rows
}
