//! The trial inspector and Link reader offer the same choices.
//! Used by: visual pair selection, hints and Docket instructions.
use super::Relation;

/// A property that can be shared by a pair. Used by: trial readers and selection controls.
#[derive(Debug)]
pub struct RelationshipTerm {
    /// The corresponding visual choice.
    pub relation: Relation,
    /// The same name works with Link, Follow, Lock, Unlock and Unlink.
    pub name: &'static str,
    /// How Link works. Follow takes changes from the first picture only.
    pub help: &'static str,
}

/// Choices that can appear together on one line. Used by: link comparisons.
pub const RELATIONS: &[RelationshipTerm] = &[
    RelationshipTerm {
        relation: Relation::Placement,
        name: "Placement",
        help: "Move either picture to move the pair. Add &!Y to let each move up and down on its own.",
    },
    RelationshipTerm {
        relation: Relation::Gap,
        name: "Gap",
        help: "Measure the space between facing edges and keep it when either picture changes size.",
    },
    RelationshipTerm {
        relation: Relation::Color,
        name: "Color",
        help: "Start with the first picture’s color. Change either swatch to change both.",
    },
    RelationshipTerm {
        relation: Relation::Fill,
        name: "Fill",
        help: "Change either frame's fill to update both. Picture colors stay independent.",
    },
    RelationshipTerm {
        relation: Relation::Stroke,
        name: "Stroke",
        help: "Change either outline color to update both. Choose none to hide both.",
    },
    RelationshipTerm {
        relation: Relation::StrokeWidth,
        name: "Stroke-width",
        help: "Keep both outlines the same thickness, even with different colors.",
    },
    RelationshipTerm {
        relation: Relation::Size,
        name: "Size",
        help: "Start with the first picture’s width and height. Resize either picture to resize both.",
    },
    RelationshipTerm {
        relation: Relation::Ratio,
        name: "Ratio",
        help: "Keep separate widths and share proportions. Stretch either picture to change both proportions.",
    },
    RelationshipTerm {
        relation: Relation::Rotate,
        name: "Rotate",
        help: "Start at the first picture’s angle. Turn either picture to turn both.",
    },
];
