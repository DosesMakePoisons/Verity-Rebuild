use std::cell::Cell;
use std::num::NonZeroU64;
use std::path::Path;
use std::time::Instant;

use verity_document::{
    Alignment, BaseStyle, Change, DocketFacts, Document, Facing, Formats, Identity, Outcome,
    PageFormat, PageSize, ProjectFacts, ProjectStart, Slant,
};
use verity_door::Capture;
use verity_numbers::{
    angle::Angle,
    child_steps::ChildSteps,
    length::Length,
    ratio::Ratio,
    rounding::{Cause, Direction as RoundDir, Rounding},
    skew::Skew,
    unrounded::{UnroundedChildSteps, UnroundedLength},
};
use verity_placement::{Frame, Plan as PlacePlan};
use verity_shapes::{
    Chain, Coordinates, Failure as ShapeFailure, Fill, GridLevel, Level, Obstacle,
    Path as ShapePath, Piece, Point, Size, place_across,
};
use verity_stand_in::StandIn;
use verity_text_seam::{Direction as TextDir, Engine, Failure as SeamFailure, Question, Room, Run};
use verity_window::{Command as WinCommand, Interaction, Overflow};

fn len(v: i64) -> Length {
    Length::new(v).unwrap()
}

fn experiment_e1_shapes_isometric_and_uncertain() {
    println!("=== CARBON-E1: Shapes Chain::place & Obstacle::new Isometric/Skew Failure Probe ===");
    let one = Ratio::new(1, 1).unwrap();
    let half = Ratio::new(1, 2).unwrap();
    let zero_skew = Skew::new(0).unwrap();

    for deg in [-150_i64, -120, -60, -30, 30, 60, 120, 150] {
        let level = Level {
            x: one,
            y: one,
            angle: Angle::new(deg * 1_000_000_000).unwrap(),
            skew: zero_skew,
            offset: (Length::ZERO, Length::ZERO),
        };
        let levels = [level];
        let chain = Chain::new(&levels).unwrap();
        let mut uncertain_x = 0;
        let mut uncertain_y = 0;
        for coord in 0..1000_i64 {
            if matches!(chain.place(Point::new(len(coord), len(0))), Err(ShapeFailure::Uncertain)) {
                uncertain_x += 1;
            }
            if matches!(chain.place(Point::new(len(0), len(coord))), Err(ShapeFailure::Uncertain)) {
                uncertain_y += 1;
            }
        }
        // Test Obstacle::new on a simple 100pt + 1 unit square rotated by `deg`
        let w = len(5_080_001);
        let h = len(2_540_001);
        let pieces = [
            Piece::Line(Point::new(w, Length::ZERO)),
            Piece::Line(Point::new(w, h)),
            Piece::Line(Point::new(Length::ZERO, h)),
        ];
        let path = ShapePath::new(Point::new(Length::ZERO, Length::ZERO), &pieces, true).unwrap();
        let obs = Obstacle::new(&[path], Fill::NonZero, &chain, Length::ZERO, len(50_800));
        println!(
            "angle={deg:>4} deg: place(x,0) uncertain={uncertain_x}/1000, place(0,y) uncertain={uncertain_y}/1000, Obstacle::new={:?}",
            obs.err()
        );
    }

    // 45-degree skew with y scale 1/2
    let skew_level = Level {
        x: one,
        y: half,
        angle: Angle::new(0).unwrap(),
        skew: Skew::new(45_000_000_000).unwrap(),
        offset: (Length::ZERO, Length::ZERO),
    };
    let skew_levels = [skew_level];
    let skew_chain = Chain::new(&skew_levels).unwrap();
    let mut skew_uncertain = 0;
    for y in 0..1000_i64 {
        if matches!(skew_chain.place(Point::new(Length::ZERO, len(y))), Err(ShapeFailure::Uncertain)) {
            skew_uncertain += 1;
        }
    }
    println!("skew=  45 deg (scale_y=1/2): place(0,y) uncertain={skew_uncertain}/1000");

    // Arbitrary generic angles at large valid coordinates (e.g. 2 * 10^13 units, well within 2^53 - 1 = 9 * 10^15)
    let mut large_uncertain = 0;
    let mut large_total = 0;
    let base_coord = 20_000_000_000_000_i64; // ~3.93e8 pt, < 0.23% of Length max
    for deg in 1..180_i64 {
        if deg % 90 == 0 {
            continue;
        }
        let level = Level {
            x: one,
            y: one,
            angle: Angle::new(deg * 1_000_000_000 + 123_456_789).unwrap(),
            skew: zero_skew,
            offset: (Length::ZERO, Length::ZERO),
        };
        let levels = [level];
        let chain = Chain::new(&levels).unwrap();
        for dx in 0..200_i64 {
            large_total += 1;
            if matches!(
                chain.place(Point::new(len(base_coord + dx), len(base_coord - dx))),
                Err(ShapeFailure::Uncertain)
            ) {
                large_uncertain += 1;
            }
        }
    }
    println!(
        "generic non-special angles at 2e13 units: uncertain={large_uncertain}/{large_total} ({:.3}%)",
        100.0 * (large_uncertain as f64) / (large_total as f64)
    );

    // Near top of advertised N1 range (1e15 units < 9.007e15 max):
    let mut near_max_uncertain = 0;
    let mut near_max_total = 0;
    let high_coord = 1_000_000_000_000_000_i64;
    for deg in [15_i64, 37, 45, 73, 112] {
        let level = Level {
            x: one,
            y: one,
            angle: Angle::new(deg * 1_000_000_000).unwrap(),
            skew: zero_skew,
            offset: (Length::ZERO, Length::ZERO),
        };
        let levels = [level];
        let chain = Chain::new(&levels).unwrap();
        for dx in 0..200_i64 {
            near_max_total += 1;
            if matches!(
                chain.place(Point::new(len(high_coord + dx), Length::ZERO)),
                Err(ShapeFailure::Uncertain)
            ) {
                near_max_uncertain += 1;
            }
        }
    }
    println!(
        "generic angles at 1e15 units (within N1 9e15 max): uncertain={near_max_uncertain}/{near_max_total} ({:.1}%)",
        100.0 * (near_max_uncertain as f64) / (near_max_total as f64)
    );
}

fn experiment_e2_shapes_grid_crossing_vs_numbers() {
    println!("\n=== CARBON-E2: Shapes::place_across vs Numbers N7 Grid-Crossing Discrepancy ===");
    let scale = Ratio::new(1_i64 << 60, (1_i64 << 60) + 1).unwrap();
    let rounding = Rounding {
        direction: RoundDir::Nearest,
        cause: Cause::ParentGrid,
    };

    // 1. Units -> ChildSteps
    let u_len = UnroundedLength::new(len(1)).scale_to_child_steps(scale).unwrap();
    let numbers_to_child = u_len.round(ChildSteps::ZERO, rounding).unwrap();
    let direct_to_child = len(1).scale_to_child_steps(scale, rounding).unwrap();

    let shapes_to_child = place_across(
        Coordinates::Units(len(1), Length::ZERO),
        &[GridLevel {
            scale: (scale, Ratio::new(1, 1).unwrap()),
            angle: Angle::new(0).unwrap(),
            skew: Skew::new(0).unwrap(),
            offset: Coordinates::Child(ChildSteps::ZERO, ChildSteps::ZERO),
        }],
    );

    println!(
        "Units(1) -> Child at scale 2^60/(2^60+1): Numbers Unrounded={:?}, Numbers Direct={:?}, Shapes place_across={:?}",
        numbers_to_child.result(),
        direct_to_child.result(),
        shapes_to_child.err()
    );

    // 2. ChildSteps -> Units
    let c1000 = ChildSteps::new(1000).unwrap();
    let u_child = UnroundedChildSteps::new(c1000).scale_to_length(scale).unwrap();
    let numbers_to_units = u_child.round(Length::ZERO, rounding).unwrap();
    let direct_to_units = c1000.scale_to_length(scale, rounding).unwrap();

    let shapes_to_units = place_across(
        Coordinates::Child(c1000, ChildSteps::ZERO),
        &[GridLevel {
            scale: (scale, Ratio::new(1, 1).unwrap()),
            angle: Angle::new(0).unwrap(),
            skew: Skew::new(0).unwrap(),
            offset: Coordinates::Units(Length::ZERO, Length::ZERO),
        }],
    );

    println!(
        "Child(1000) -> Units at scale 2^60/(2^60+1): Numbers Unrounded={:?}, Numbers Direct={:?}, Shapes place_across={:?}",
        numbers_to_units.result(),
        direct_to_units.result(),
        shapes_to_units.err()
    );
}

fn make_start() -> ProjectStart {
    ProjectStart {
        project: ProjectFacts {
            title: "Carbon Audit".into(),
            author: "Carbon".into(),
            language: "en".into(),
        },
        docket: DocketFacts {
            name: "Main".into(),
            facing: Facing::Single,
            first_number: 1,
        },
        style: BaseStyle {
            name: "Body".into(),
            formats: Formats {
                family: "Serif".into(),
                size: len(12 * 50_800),
                weight: 400,
                slant: Slant::Upright,
                language: "en".into(),
                alignment: Alignment::Start,
                leading: len(15 * 50_800),
                start_indent: Length::ZERO,
                end_indent: Length::ZERO,
                first_indent: Length::ZERO,
                space_before: Length::ZERO,
                space_after: len(6 * 50_800),
                hyphenation: true,
            },
        },
    }
}

fn experiment_e3_document_validation_cliff() {
    println!("\n=== CARBON-E3: Document::apply Local-vs-Global Validation & 8-Level Trie Scaling ===");
    let page_size = PageSize {
        width: len(612 * 50_800),
        height: len(792 * 50_800),
    };
    let fmt = PageFormat {
        border_width: len(50_800),
    };

    println!("pages,build_ms,lookup_all_us,SetTitle_us,AddPage_us,MakeFormat_us,RenameDocket_us");
    for &n in &[100_usize, 1_000, 4_000, 16_000] {
        let t_build = Instant::now();
        let mut doc = Document::new(make_start()).unwrap();
        for i in 0..n {
            if let Outcome::Done(next, _, _) = doc
                .apply(Change::AddPage(Identity::STARTING_DOCKET, i, page_size))
                .unwrap()
            {
                doc = next;
            }
        }
        let build_ms = t_build.elapsed().as_secs_f64() * 1000.0;

        // Time looking up all rows in the 8-level BTreeMap<u8, Arc<Rows>> trie
        let t_lookup = Instant::now();
        let mut found = 0_usize;
        for raw in 0..=(n as u64 + 2) {
            if doc.row(Identity::new(raw).unwrap()).is_some() {
                found += 1;
            }
        }
        assert_eq!(found, n + 3);
        let lookup_us = t_lookup.elapsed().as_micros();

        // 1. SetTitle (holds_locally == true)
        let t1 = Instant::now();
        let _ = doc.apply(Change::SetTitle("Updated Title".into())).unwrap();
        let set_title_us = t1.elapsed().as_micros();

        // 2. AddPage at end (holds_locally == true)
        let t2 = Instant::now();
        let _ = doc
            .apply(Change::AddPage(Identity::STARTING_DOCKET, n, page_size))
            .unwrap();
        let add_page_us = t2.elapsed().as_micros();

        // 3. MakeFormat (Write::Made(Format) -> holds_locally == false -> full O(N log N) check!)
        let t3 = Instant::now();
        let _ = doc.apply(Change::MakeFormat(fmt)).unwrap();
        let make_format_us = t3.elapsed().as_micros();

        // 4. RenameDocket (key.is_some() -> holds_locally == false -> full O(N log N) check!)
        let t4 = Instant::now();
        let _ = doc
            .apply(Change::RenameDocket(Identity::STARTING_DOCKET, "Renamed".into()))
            .unwrap();
        let rename_docket_us = t4.elapsed().as_micros();

        println!(
            "{n},{build_ms:.2},{lookup_us},{set_title_us},{add_page_us},{make_format_us},{rename_docket_us}"
        );
    }
}

struct CountedEngine {
    inner: StandIn,
    supports_calls: Cell<usize>,
    line_calls: Cell<usize>,
}

impl CountedEngine {
    fn new() -> Self {
        Self {
            inner: StandIn,
            supports_calls: Cell::new(0),
            line_calls: Cell::new(0),
        }
    }
    fn reset(&self) {
        self.supports_calls.set(0);
        self.line_calls.set(0);
    }
}

impl Engine for CountedEngine {
    fn identity(&self) -> (&'static str, u32) {
        self.inner.identity()
    }
    fn supports(&self, source: &Question<'_>, direction: TextDir) -> Result<(), SeamFailure> {
        self.supports_calls.set(self.supports_calls.get() + 1);
        self.inner.supports(source, direction)
    }
    fn line(&self, source: &Question<'_>, start: usize, width: Length) -> Result<Run, SeamFailure> {
        self.line_calls.set(self.line_calls.get() + 1);
        self.inner.line(source, start, width)
    }
}

fn experiment_e4_keystroke_and_compose_vs_check() {
    println!("\n=== CARBON-E4: Full Keystroke Lifecycle & compose-vs-check Breakdown ===");
    let fixture_path = Path::new("../core/crates/door/tests/fixtures/shared.bin");
    let opened = verity_record::open_file(fixture_path).unwrap();
    let page_id = opened
        .document
        .row(Identity::STARTING_DOCKET)
        .unwrap()
        .order()
        .next()
        .unwrap();
    let capture = Capture::open(fixture_path).unwrap().with_page_links();
    let rev = capture.revision().unwrap();

    println!(
        "mode,pages,paragraphs,compose_only_ms,compose_plus_check_ms,window_keystroke_cycle_ms,supports_per_keystroke,lines_per_keystroke"
    );

    // Prepare a curved Bezier obstacle on the page to measure compose vs compose+check with wrap
    let id_chain = Chain::new(&[]).unwrap();
    let curve_pieces = [
        Piece::Cubic(
            Point::new(len(120 * 50_800), len(40 * 50_800)),
            Point::new(len(180 * 50_800), len(90 * 50_800)),
            Point::new(len(160 * 50_800), len(150 * 50_800)),
        ),
        Piece::Cubic(
            Point::new(len(130 * 50_800), len(190 * 50_800)),
            Point::new(len(60 * 50_800), len(170 * 50_800)),
            Point::new(len(50 * 50_800), len(100 * 50_800)),
        ),
    ];
    let curve_path =
        ShapePath::new(Point::new(len(50 * 50_800), len(40 * 50_800)), &curve_pieces, true)
            .unwrap();
    let curved_obs = [Obstacle::new(
        &[curve_path],
        Fill::NonZero,
        &id_chain,
        Length::ZERO,
        len(4 * 50_800),
    )
    .unwrap()];

    let para_text = "Verity desktop publishing measures exact integer units without drift across revisions and transformations. ";
    for (mode, obs_slice) in [("plain", &[][..]), ("curved_wrap", &curved_obs[..])] {
        for &pages in &[40_usize, 400, 1_000] {
            let paras = pages * 6;
            let mut story = capture
                .story(rev, Identity::STARTING_DOCKET, para_text)
                .unwrap();
            {
                let stamp = story.stamp();
                let mut actions = Vec::with_capacity(paras * 2);
                for idx in 0..(paras - 1) {
                    let end_byte = para_text.len();
                    actions.push(verity_door::story::Action::Split(
                        verity_door::story::Position(idx, end_byte),
                    ));
                    actions.push(verity_door::story::Action::Replace(
                        verity_door::story::Position(idx + 1, 0),
                        verity_door::story::Position(idx + 1, 0),
                        para_text,
                    ));
                }
                let plan = story.preview(&stamp, actions).unwrap();
                story.accept(plan).unwrap();
            }

            let frames: Vec<Frame<'_>> = (0..pages)
                .map(|i| Frame {
                    key: NonZeroU64::new((i + 1) as u64).unwrap(),
                    page: page_id,
                    origin: Point::new(len(36 * 50_800), len(36 * 50_800)),
                    size: Size::new(len(400 * 50_800), len(220 * 50_800)).unwrap(),
                    obstacles: obs_slice,
                })
                .collect();
            let rooms: Vec<Room> = frames
                .iter()
                .map(|f| Room {
                    width: f.size.width(),
                    height: f.size.height(),
                })
                .collect();
            let place_plan = PlacePlan::new(frames, TextDir::LeftToRight).unwrap();
            let engine = CountedEngine::new();

            let compose_only_ms;
            let compose_plus_check_ms;
            {
                let stamp = story.stamp();
                let view = story.read(&stamp).unwrap();
                let flow = view
                    .flow(&rooms, TextDir::LeftToRight)
                    .unwrap()
                    .with_clearance(&place_plan);
                let t0 = Instant::now();
                let layout = flow.compose(&engine).unwrap();
                compose_only_ms = t0.elapsed().as_secs_f64() * 1000.0;

                let t1 = Instant::now();
                let layout2 = flow.compose(&engine).unwrap();
                flow.check(&layout2.rows, layout2.remainder).unwrap();
                compose_plus_check_ms = t1.elapsed().as_secs_f64() * 1000.0;
                assert_eq!(layout.rows.len(), layout2.rows.len());
            }


            use verity_door::story::{Action,Position as P};
            let mut prior=story.place(&story.stamp(), &place_plan, &engine).unwrap();
            let used=prior.rows().last().map(|row|row.slot.room+1);
            println!("mode={mode} frames={pages} used={used:?} remainder={:?}",prior.remainder());
            let mut count=0;
            for idx in [0,paras/2,paras-1]{
              for action in [
                Action::Replace(P(idx,0),P(idx,0),"x"),
                Action::Replace(P(idx,0),P(idx,1),""),
                Action::Split(P(idx,6)),
                Action::Replace(P(idx,6),P(idx+1,0),""),
                Action::Replace(P(idx,0),P(idx,0),"several extra words to disturb the previous line breaking and alter the room "),
              ] {
                let edit=story.preview(&story.stamp(),[action]).unwrap();
                let fast=story.trial_place_incremental(&edit,&place_plan,&engine,&prior).unwrap();
                let full=story.trial_place(&edit,&place_plan,&engine).unwrap();
                assert_eq!(fast.remainder(),full.remainder());
                assert!(fast.rows()==full.rows(),"mismatch {mode} {pages} {idx} {action:?}");
                story.accept(edit).unwrap();
                prior=fast;count+=1;
              }
            }
            println!("exact matches {count}");
            let edit=story.preview(&story.stamp(),[Action::Replace(P(0,0),P(0,0),"NEW ")]).unwrap();
            story.accept(edit).unwrap();
            let fresh=story.place(&story.stamp(),&place_plan,&engine).unwrap();
            let stale=Interaction::from_placed(&story,&place_plan,&engine,prior);
            if let Ok(ui)=stale{
              println!("previous revision admitted; stale first line = {}",ui.layout().line(0).unwrap().text!=fresh.line(0).unwrap().text);
            }

        }
    }
}

fn main() {
    experiment_e1_shapes_isometric_and_uncertain();
    experiment_e2_shapes_grid_crossing_vs_numbers();
    experiment_e3_document_validation_cliff();
    experiment_e4_keystroke_and_compose_vs_check();
}
