//! Definitions shared by the insertion rail, command search, slash and keyboard.
use super::*;
use workspace::{Do, Picker};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::book) enum Kind {
    Table,
    Equation,
    Graph,
    Plot,
    Callout,
    Code,
}

impl Kind {
    // Existing publication and dialog spelling.
    pub(in crate::book) fn name(self) -> &'static str {
        match self {
            Self::Table => "Table",
            Self::Equation => "Equation",
            Self::Graph => "Graph",
            Self::Plot => "Plot",
            Self::Callout => "Callout",
            Self::Code => "Code",
        }
    }
}

#[derive(Clone, Copy)]
enum Binding {
    CtrlAlt(char),
    Alt(char),
    CtrlShift(char),
    Ctrl(char),
    F2,
}
impl Binding {
    fn matches(self, key: &K, mods: ModifiersState) -> bool {
        use ModifiersState as M;
        let (ch, enabled) = match self {
            Self::CtrlAlt(ch) => (ch, mods == M::CONTROL | M::ALT),
            Self::Alt(ch) => (ch, mods == M::ALT),
            Self::CtrlShift(ch) => (ch, mods == M::CONTROL | M::SHIFT),
            Self::Ctrl(ch) => (ch, mods == M::CONTROL),
            Self::F2 => return matches!(key, K::Named(N::F2)) && mods.is_empty(),
        };
        enabled
            && matches!(key.as_ref(), K::Character(s) if s.len() == 1 && s.starts_with([ch, ch.to_ascii_lowercase()]))
    }
    fn label(self) -> String {
        match self {
            Self::CtrlAlt(c) => format!("Ctrl+Alt+{c}"),
            Self::Alt(c) => format!("Alt+{c}"),
            Self::CtrlShift(c) => format!("Ctrl+Shift+{c}"),
            Self::Ctrl(c) => format!("Ctrl+{c}"),
            Self::F2 => "F2".into(),
        }
    }
}

struct Entry {
    alias: &'static str,
    label: &'static str,
    action: Do,
    key: Option<Binding>,
}

const fn entry(
    alias: &'static str,
    label: &'static str,
    action: Do,
    key: Option<Binding>,
) -> Entry {
    Entry {
        alias,
        label,
        action,
        key,
    }
}

use Binding::*;
use Kind::*;
const EDIT: Entry = entry(
    "edit",
    "Edit selected insert",
    Do::Object(ObjectAction::EditInsert),
    Some(F2),
);
const TABLE: Entry = entry("table", "Table", Do::Insert(Table), Some(CtrlAlt('T')));
const MATH: Entry = entry("math", "Equation", Do::Insert(Equation), Some(Alt('M')));
const GRAPH: Entry = entry("graph", "Data chart", Do::Insert(Graph), Some(CtrlAlt('G')));
const TEXT: Entry = entry("text", "Text frame", Do::AddText, None);
const IMAGE: Entry = entry(
    "image",
    "Place image",
    Do::Asset(assets::Action::Place),
    None,
);
const MENU: Entry = entry(
    "",
    "Insert menu",
    Do::Palette(Picker::Inserts),
    Some(Ctrl('/')),
);

const ALL: &[Entry] = &[
    EDIT,
    TABLE,
    MATH,
    entry(
        "eq",
        "Display equation",
        Do::Insert(Equation),
        Some(CtrlShift('M')),
    ),
    GRAPH,
    entry("plot", "Function plot", Do::Insert(Plot), None),
    entry(
        "ref",
        "Cross-reference",
        Do::Palette(Picker::References),
        Some(CtrlAlt('R')),
    ),
    entry(
        "callout",
        "Callout",
        Do::Insert(Callout),
        Some(CtrlAlt('B')),
    ),
    entry("code", "Code block", Do::Insert(Code), Some(CtrlAlt('C'))),
    TEXT,
    IMAGE,
    entry(
        "page",
        pages::Action::<usize>::Add.labels().1,
        Do::Page(pages::Action::Add),
        None,
    ),
    entry(
        "fields",
        "Page numbers and contents",
        Do::Palette(Picker::Fields),
        None,
    ),
    entry(
        "library",
        "Components",
        Do::Library(library::Action::Open),
        None,
    ),
    MENU,
];

impl Entry {
    fn enabled(&self, b: &Book) -> bool {
        match self.action {
            Do::Object(action) => b.object_target(action).is_ok(),
            _ => true,
        }
    }
}

pub(in crate::book) const TOOLS: [(&str, Do); 7] = [
    ("+ Text", TEXT.action),
    ("+ Image", IMAGE.action),
    ("Table", TABLE.action),
    ("Math", MATH.action),
    ("Graph", GRAPH.action),
    ("Edit", EDIT.action),
    ("Insert /", MENU.action),
];
pub(in crate::book) fn shortcut(b: &Book, key: &K, mods: ModifiersState) -> Option<Do> {
    ALL.iter()
        .find(|e| e.key.is_some_and(|k| k.matches(key, mods)) && e.enabled(b))
        .map(|e| e.action)
}
pub(in crate::book) fn commands(b: &Book) -> Vec<(String, Do)> {
    ALL.iter()
        .filter(|e| !e.alias.is_empty() && e.enabled(b))
        .map(|e| {
            let hint = e
                .key
                .map_or_else(String::new, |k| format!("   {}", k.label()));
            (format!("/{}   {}{hint}", e.alias, e.label), e.action)
        })
        .collect()
}
