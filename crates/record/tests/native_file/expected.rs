//! Typed Document expectations from the independent Atlas and Tidal case rows.

use std::io::{self, Error};
use verity_document::{
    Alignment, BaseStyle, DocketFacts, Facing, Formats, Identity, Own, PageFacts, PageFormat,
    PageSize, ProjectFacts, ProjectStart, Row, Slant, Snapshot,
};
use verity_numbers::length::Length;

use super::support::{digest, unexpected};

pub(super) const ATLAS_PROJECT: &str =
    "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
pub(super) const ATLAS_HEAD: &str =
    "f3c8b3768500d56ee44a8ba5d2f367004a905efacd777d7b3bfc340de304a48f";
pub(super) const ATLAS_TIME: i64 = 1_796_904_000;
pub(super) const TIDAL_PROJECT: &str =
    "1f1e1d1c1b1a191817161514131211100f0e0d0c0b0a09080706050403020100";
pub(super) const ORIGINAL: &str =
    "b1a5690f6aff9d0ba4fbe19a7ef070c710013757f014c9604d050c48fad5aa0d";

fn length(count: i64) -> io::Result<Length> {
    Length::new(count).map_err(unexpected)
}

pub(super) fn atlas_start() -> io::Result<ProjectStart> {
    Ok(ProjectStart {
        project: ProjectFacts {
            title: "Atlas".into(),
            author: "Ada".into(),
            language: "en".into(),
        },
        docket: DocketFacts {
            name: "Main".into(),
            pagination: verity_document::DocketPagination::legacy(Facing::Single, 1),
        },
        style: BaseStyle {
            name: "Body".into(),
            formats: Formats {
                family: "Serif".into(),
                size: length(609_600)?,
                weight: 400,
                slant: Slant::Upright,
                language: "en".into(),
                alignment: Alignment::Start,
                leading: length(711_200)?,
                start_indent: length(0)?,
                end_indent: length(0)?,
                first_indent: length(0)?,
                space_before: length(0)?,
                space_after: length(0)?,
                hyphenation: false,
            },
        },
    })
}

pub(super) fn tidal_start() -> io::Result<ProjectStart> {
    Ok(ProjectStart {
        project: ProjectFacts {
            title: "Tidal atlas".into(),
            author: "Irène".into(),
            language: "fr".into(),
        },
        docket: DocketFacts {
            name: "Feuilles".into(),
            pagination: verity_document::DocketPagination::legacy(Facing::FirstLeft, 172),
        },
        style: BaseStyle {
            name: "Légende".into(),
            formats: Formats {
                family: "Garamond".into(),
                size: length(558_800)?,
                weight: 600,
                slant: Slant::Slanted,
                language: "fr".into(),
                alignment: Alignment::Centre,
                leading: length(660_400)?,
                start_indent: length(101_600)?,
                end_indent: length(152_400)?,
                first_indent: length(-50_800)?,
                space_before: length(25_400)?,
                space_after: length(76_200)?,
                hyphenation: true,
            },
        },
    })
}

fn identity(number: u64) -> io::Result<Identity> {
    Identity::new(number).ok_or_else(|| Error::other("Fixture identity is out of range"))
}

fn row(number: u64, own: Own, order: &[u64]) -> io::Result<Row> {
    Ok(Row {
        id: identity(number)?,
        own,
        order: order
            .iter()
            .copied()
            .map(identity)
            .collect::<io::Result<_>>()?,
    })
}

fn page(number: u64, width: Length, height: Length, working: Option<Identity>) -> io::Result<Row> {
    row(
        number,
        Own::Page(PageFacts {
            role: verity_document::PageRole::Authored,
            size: PageSize { width, height },
            working,
        }),
        &[],
    )
}

pub(super) fn populated() -> io::Result<Snapshot> {
    let start = tidal_start()?;
    let narrow = length(5_080_000)?;
    let wide = length(7_620_000)?;
    Ok(Snapshot {
        counter: 17,
        rows: vec![
            row(0, Own::Project(start.project), &[9, 1])?,
            row(1, Own::Docket(start.docket), &[12, 4])?,
            row(2, Own::Style(start.style), &[])?,
            page(4, narrow, wide, Some(identity(8)?))?,
            row(
                6,
                Own::Asset {
                    fingerprint: digest(ORIGINAL)?,
                    label: "Fuente original".into(),
                },
                &[],
            )?,
            row(
                7,
                Own::Original {
                    asset: identity(6)?,
                    hidden: true,
                },
                &[],
            )?,
            row(
                8,
                Own::Format {
                    original: Some(identity(7)?),
                    definition: PageFormat {
                        border_width: length(25_400)?,
                    },
                },
                &[],
            )?,
            row(
                9,
                Own::Docket(DocketFacts {
                    name: "Anexo".into(),
                    pagination: verity_document::DocketPagination::legacy(Facing::FirstRight, 31),
                }),
                &[],
            )?,
            page(12, wide, narrow, None)?,
        ],
    })
}
