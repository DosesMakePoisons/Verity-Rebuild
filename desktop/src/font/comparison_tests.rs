//! Set the same paragraphs with Verity's earlier line breaking and with the new breaker, using the
//! real fonts, and draw the two next to each other.
use super::{pieces::SetLine, *};
use verity_door::story::{Action, Identity, Overrides};

mod fallbacks;

type R<T> = Result<T, String>;

fn text<E: std::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

/// One paragraph to set. Sizes and widths are in window counts.
#[derive(Clone, Copy)]
struct Sample<'a> {
    name: &'a str,
    text: &'a str,
    family: u8,
    size: i64,
    width: i64,
    first_indent: i64,
    justify: bool,
}

impl Sample<'_> {
    /// How far in the line with this number starts.
    fn indent(&self, line: usize) -> i64 {
        if line == 0 { self.first_indent } else { 0 }
    }
}

const FERRY: &str = "By six the tide had covered the steps. From the end of the pier we watched a light move across the water. It winked out behind the breakwater and came back brighter. The ferry was coming home. On the deck a boy in a blue coat held a paper boat between his hands. He waited until the ropes were tied, then leaned over the rail and let it go. For a little while the two boats floated side by side. Then the tide caught the little one and carried it out past the light.";
const TOWER: &str = "Above us, the white tower appears one piece at a time. First a needle, then a red roof, then a narrow window catching the afternoon sun. From here the whole building looks small enough to slip into a coat pocket.";
const TRAIL: &str = "By the time we reach the bend in the trail, the harbour has disappeared. We can still hear the clink of rope against a mast. Then the path dips between two walls of grass, and even that little sound is gone.";
const LONG_WORDS: &str = "The commissioners\u{2019} recommendations emphasised interdepartmental communication, environmental accountability and straightforward administrative responsibilities throughout the redevelopment, notwithstanding considerable disagreement.";
const ADDRESS: &str = "The full tables are at https://www.example.org/harbour/records/1904/tide-tables/north-pier.html and may be copied freely by anyone who asks at the office.";
const GERMAN: &str = "Die Donaudampfschifffahrtsgesellschaft und die Rechtsschutzversicherungsgesellschaften ver\u{f6}ffentlichten gemeinsam eine Geschwindigkeitsbegrenzungsverordnung f\u{fc}r den Hafen.";
const TABS: &str = "Ferry\t6.10\tNorth pier, calling at the island and the old lighthouse on request\tDaily\tFares are taken on board";

const NOTICE: &str = "The harbour office opens at nine on weekdays. Ask there about moorings, tides and the island ferry. The new environmental recommendations apply from May, and every boat staying overnight must have a permit. Dogs are welcome on the upper deck. Please keep them on a lead near the ropes, and mind the step as you come ashore.";

const GEORGIA: u8 = 0;
const ARIAL: u8 = 2;
const CALIBRI: u8 = 4;
const TIMES: u8 = 10;

fn sample<'a>(name: &'a str, text: &'a str, (family, size): (u8, i64), width: i64) -> Sample<'a> {
    Sample {
        name,
        text,
        family,
        size,
        width,
        first_indent: 0,
        justify: true,
    }
}

fn samples() -> Vec<Sample<'static>> {
    let ragged = |sample: Sample<'static>| Sample {
        justify: false,
        ..sample
    };
    let indented = |sample: Sample<'static>| Sample {
        first_indent: 24,
        ..sample
    };
    vec![
        sample("page", FERRY, (GEORGIA, 18), 552),
        indented(sample("book", FERRY, (TIMES, 14), 330)),
        sample("magazine", FERRY, (GEORGIA, 12), 170),
        indented(sample("newspaper", TRAIL, (TIMES, 12), 130)),
        sample("narrow", TOWER, (GEORGIA, 14), 110),
        sample("notice", NOTICE, (GEORGIA, 13), 140),
        ragged(sample("ragged-page", TRAIL, (GEORGIA, 21), 550)),
        ragged(sample("ragged-column", TOWER, (CALIBRI, 14), 180)),
        sample("long-words", LONG_WORDS, (ARIAL, 13), 210),
        sample("address", ADDRESS, (GEORGIA, 13), 190),
        sample("german", GERMAN, (TIMES, 14), 170),
        ragged(sample("tabs", TABS, (CALIBRI, 14), 300)),
    ]
}

/// The give the breaker's later tries add, as a part of the narrowest width: the one its
/// guidance asks for, and a gentler one to judge it against.
const GUIDED: (i64, i64) = plans::EXTRA_GIVE;
const GENTLER: (i64, i64) = (1, 100);

/// A paragraph measured once and set by the earlier line breaking and by the new one.
struct Pair {
    units: Vec<Unit>,
    old: Vec<SetLine>,
    new: Vec<SetLine>,
    gentler: Vec<SetLine>,
    /// How the new breaker reached its lines, under its published names.
    method: String,
    /// The page's lines that carry a fallback, each by its published name.
    fallbacks: Vec<&'static str>,
}

fn set_both(cap: &verity_door::Capture, fonts: &Fonts, sample: Sample<'_>) -> R<Pair> {
    let owner = Identity::new(1).ok_or("owner")?;
    let revision = cap.revision().ok_or("revision")?;
    let mut story = cap.story(revision, owner, sample.text).map_err(text)?;
    let count = |n| Length::new(n).map(Some).map_err(text);
    let format = Overrides {
        composition: Composition::KnuthPlass,
        alignment: Some(if sample.justify {
            Alignment::Justified
        } else {
            Alignment::Start
        }),
        size: count(sample.size)?,
        leading: count(sample.size * 5 / 4)?,
        start: count(0)?,
        end: count(0)?,
        first: count(sample.first_indent)?,
        before: count(0)?,
        after: count(0)?,
    };
    let ink = Ink {
        family: sample.family,
        ..Ink::default()
    };
    let actions = [
        Action::Format(0, format),
        Action::Ink(0, 0, sample.text.len(), ink),
    ];
    let plan = story.preview(&story.stamp(), actions).map_err(text)?;
    story.accept(plan).map_err(text)?;
    let view = story.read(&story.stamp()).map_err(text)?;
    let question = view.measure(0).map_err(text)?;
    fonts
        .supports(&question, Direction::LeftToRight)
        .map_err(text)?;
    let units = fonts
        .units(question.paragraph(), (0, sample.text.len()), sample.size)
        .map_err(text)?;
    let widths = (sample.width - sample.first_indent, sample.width);
    let old = set_old(fonts, &question, &units, widths)?;
    let (new, answer) = pieces::set(&units, widths, sample.justify, GUIDED)?;
    let (gentler, _) = pieces::set(&units, widths, sample.justify, GENTLER)?;
    let reason = answer.fallback_reason().map_or("", |reason| reason.name());
    let method = format!("{} {reason}", answer.method().name());
    let fallbacks = fallbacks::page_fallbacks(fonts, &question, widths)?;
    Ok(Pair {
        units,
        old,
        new,
        gentler,
        method,
        fallbacks,
    })
}

/// Asks the earlier line breaking for one line after another, as the page does.
fn set_old(
    fonts: &Fonts,
    question: &Question<'_>,
    units: &[Unit],
    (first, body): (i64, i64),
) -> R<Vec<SetLine>> {
    let mut lines = vec![];
    let mut start = 0;
    loop {
        let width = if start == 0 { first } else { body };
        let width = Length::new(width).map_err(text)?;
        let run = composition::earlier::line(fonts, question, start, width).map_err(text)?;
        let from = units.partition_point(|unit| unit.end <= start);
        start = run.stops.last().ok_or("no stops")?.byte;
        lines.push(SetLine {
            units: (from, from + run.stops.len() - 1),
            stops: run
                .stops
                .iter()
                .map(|stop| stop.advance.result().count())
                .collect(),
            splits_word: run.end == End::Cut,
            overruns: run.overrun.is_some(),
        });
        if run.end == End::Paragraph {
            return Ok(lines);
        }
    }
}

/// How wide a line's spaces are drawn, in hundredths of their usual width, from the places
/// of its glyphs. None for a line that has no space between words.
fn space_width(units: &[Unit], line: &SetLine) -> Option<i64> {
    let units = &units[line.units.0..line.units.0 + words_end(units, line)];
    let spaces = || units.iter().enumerate().filter(|(_, unit)| unit.space);
    let usual: i64 = spaces().map(|(_, unit)| unit.advance).sum();
    let drawn: i64 = spaces()
        .map(|(i, _)| line.stops[i + 1] - line.stops[i])
        .sum();
    (usual > 0).then(|| drawn * Q * 100 / usual)
}

/// How many of a line's glyphs come before the spaces that end it.
fn words_end(units: &[Unit], line: &SetLine) -> usize {
    let units = &units[line.units.0..line.units.1];
    units
        .iter()
        .rposition(|unit| !unit.space)
        .map_or(0, |i| i + 1)
}

/// The narrowest and widest spaces of a justified paragraph, its last line left out.
fn space_range(units: &[Unit], lines: &[SetLine]) -> Option<(i64, i64)> {
    let judged = lines.split_last().map_or(&[][..], |(_, rest)| rest);
    let widths = judged.iter().filter_map(|line| space_width(units, line));
    widths.fold(None, |range, w| {
        let (least, most) = range.unwrap_or((w, w));
        Some((w.min(least), w.max(most)))
    })
}

fn check_lines(name: &str, pair: &Pair, sample: Sample<'_>) {
    for lines in [&pair.new, &pair.gentler] {
        check_setting(name, (&pair.units, lines), sample);
    }
}

fn check_setting(name: &str, (units, lines): (&[Unit], &[SetLine]), sample: Sample<'_>) {
    let mut next = 0;
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(line.units.0, next, "{name}: line {i} drops or repeats text");
        next = line.units.1;
        let end = words_end(units, line);
        let reach = line.stops[end];
        let room = sample.width - sample.indent(i);
        assert!(
            reach <= room || line.overruns,
            "{name}: line {i} runs past its edge"
        );
        let climbs = line.stops[..=end].is_sorted_by(|a, b| a < b);
        assert!(climbs, "{name}: line {i} has glyphs on top of each other");
        let words = &units[line.units.0..line.units.0 + end];
        let after_tab = words.iter().rposition(|unit| unit.tab).map_or(0, |i| i + 1);
        let stretches = sample.justify && words[after_tab..].iter().any(|unit| unit.space);
        let last = i + 1 == lines.len();
        // One count is kept for the caret after the space that ends a line.
        let caret = i64::from(line.stops.len() - 1 > end);
        assert!(
            last || !stretches || reach >= room - caret,
            "{name}: line {i} stops short of its edge"
        );
    }
    assert_eq!(next, units.len(), "{name}: text is left over");
}

#[test]
fn new_breaker_sets_real_type_inside_its_lines() -> R<()> {
    let cap = crate::capture()?;
    let fonts = Fonts::load()?;
    for sample in samples() {
        for width in [sample.width, sample.width * 2 / 3, sample.width * 3 / 2] {
            let sample = Sample { width, ..sample };
            let pair = set_both(&cap, &fonts, sample)?;
            check_lines(sample.name, &pair, sample);
        }
    }
    compare_many(&fonts, &cap, (40, 14))?;
    Ok(())
}

/// Picks from a list by a fixed sequence, so every run sets the same paragraphs.
struct Picks(u64);

impl Picks {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % limit
    }
}

/// What one engine did over many justified paragraphs, its last lines left out. Each line
/// counts once, by how wide its spaces are drawn against their usual width: `tight` is under
/// two thirds. A `lone` line has no space. `split` counts lines that split a word, again.
#[derive(Debug, Default)]
struct Tally {
    lines: usize,
    judged: usize,
    tight: usize,
    good: usize,
    over_2: usize,
    over_3: usize,
    over_5: usize,
    lone: usize,
    split: usize,
}

impl Tally {
    fn add(&mut self, units: &[Unit], lines: &[SetLine]) {
        self.lines += lines.len();
        for line in &lines[..lines.len() - 1] {
            self.judged += 1;
            self.split += usize::from(line.splits_word);
            match space_width(units, line) {
                None => self.lone += 1,
                Some(..66) => self.tight += 1,
                Some(66..=200) => self.good += 1,
                Some(201..=300) => self.over_2 += 1,
                Some(301..=500) => self.over_3 += 1,
                Some(501..) => self.over_5 += 1,
            }
        }
    }
}

/// Sets `count` paragraphs of mixed sample sentences at one width in ems, checks the new
/// lines, and tallies both engines.
fn compare_many(
    fonts: &Fonts,
    cap: &verity_door::Capture,
    (count, ems): (usize, i64),
) -> R<[Tally; 3]> {
    let mut picks = Picks(7);
    let sources = [FERRY, TOWER, TRAIL, LONG_WORDS].join(" ");
    let words: Vec<_> = sources.split(' ').collect();
    let mut tallies = <[Tally; 3]>::default();
    for _ in 0..count {
        let length = 20 + picks.below(80);
        let chosen: Vec<_> = (0..length)
            .map(|_| words[picks.below(words.len())])
            .collect();
        let family = [GEORGIA, ARIAL, CALIBRI, TIMES][picks.below(4)];
        let size = 10 + picks.below(9) as i64;
        let paragraph = chosen.join(" ");
        let sample = sample("mixed", &paragraph, (family, size), size * ems);
        let pair = set_both(cap, fonts, sample)?;
        check_lines(sample.name, &pair, sample);
        for (tally, lines) in tallies
            .iter_mut()
            .zip([&pair.old, &pair.new, &pair.gentler])
        {
            tally.add(&pair.units, lines);
        }
    }
    Ok(tallies)
}

/// The tallies at one width, with fonts loaded for it alone.
fn tally_width(ems: i64) -> R<[Tally; 3]> {
    compare_many(&Fonts::load()?, &crate::capture()?, (400, ems))
}

/// Prints how both engines did at each width. Run by hand.
#[test]
#[ignore = "prints figures for a person to judge"]
fn tally_old_and_new_lines() -> R<()> {
    let widths = [8, 12, 16, 24, 32, 40];
    // Each width on its own thread, with its own fonts: one after another they take a minute.
    let tallies = std::thread::scope(|scope| {
        let runs = widths.map(|ems| scope.spawn(move || tally_width(ems)));
        runs.map(|run| run.join().unwrap())
    });
    for (ems, tally) in widths.iter().zip(tallies) {
        let [old, new, gentler] = tally?;
        println!("{ems} ems\n  now {old:?}\n  new {new:?}\n  new, gentler {gentler:?}");
    }
    Ok(())
}

/// Picture pixels in one window count.
const ZOOM: i64 = 2;
const MARGIN: i64 = 20;
const HEADING: i64 = 34;

struct Picture {
    size: (i64, i64),
    pixels: Vec<u32>,
}

impl Picture {
    fn new(size: (i64, i64)) -> Self {
        Self {
            size,
            pixels: vec![0x00ff_ffff; (size.0 * size.1) as usize],
        }
    }

    fn fill(&mut self, [left, top, right, bottom]: [i64; 4], color: u32) {
        for y in top.max(0)..bottom.min(self.size.1) {
            let row = y * self.size.0;
            let range = row + left.max(0)..row + right.min(self.size.0);
            self.pixels[range.start as usize..range.end as usize].fill(color);
        }
    }

    fn view(&self) -> View {
        View {
            paper_size: self.size,
            size: (self.size.0 as u32, self.size.1 as u32),
            scale: 100,
            offset: (0, 0),
        }
    }

    fn save(&self, path: &std::path::Path) -> R<()> {
        let bytes = self.pixels.iter().flat_map(|p| {
            let [_, r, g, b] = p.to_be_bytes();
            [r, g, b]
        });
        let (w, h) = (self.size.0 as u32, self.size.1 as u32);
        let picture = image::RgbImage::from_raw(w, h, bytes.collect()).ok_or("picture size")?;
        picture.save(path).map_err(text)
    }
}

/// Draws the settings side by side, today's on the left and the gentler one only where it
/// changes a line. A line is tinted when today's setting has no line of the same words, and
/// one of today's when the new setting has none.
fn draw(fonts: &Fonts, pair: &Pair, sample: Sample<'_>) -> R<Picture> {
    let leading = sample.size * 5 / 4;
    let mut panels = vec![("Now", &pair.old, &pair.new), ("New", &pair.new, &pair.old)];
    let spans = |lines: &[SetLine]| lines.iter().map(|line| line.units).collect::<Vec<_>>();
    if spans(&pair.new) != spans(&pair.gentler) {
        panels.push(("New, gentler", &pair.gentler, &pair.old));
    }
    let rows = panels.iter().map(|(_, lines, _)| lines.len()).max();
    let rows = rows.unwrap_or(0) as i64;
    let size = (
        (sample.width + MARGIN * 2) * panels.len() as i64 * ZOOM,
        (HEADING + rows * leading + MARGIN) * ZOOM,
    );
    let mut picture = Picture::new(size);
    for (i, (title, lines, other)) in panels.into_iter().enumerate() {
        let left = MARGIN + i as i64 * (sample.width + MARGIN * 2);
        let ink = Ink {
            family: 1,
            flags: 1,
            color: 1,
            ..Ink::default()
        };
        let v = picture.view();
        fonts.label(
            (v, &mut picture.pixels),
            (title, (left * ZOOM, 20 * ZOOM)),
            (12 * ZOOM, ink),
        );
        for (row, line) in lines.iter().enumerate() {
            let changed = !other.iter().any(|o| o.units == line.units);
            draw_row(&mut picture, (left, row as i64), changed, sample);
            let indent = sample.indent(row);
            let baseline = HEADING + row as i64 * leading + sample.size;
            let at = (left + indent, baseline);
            draw_line(fonts, &mut picture, (&pair.units, line), at)?;
        }
    }
    Ok(picture)
}

/// Draws what lies behind one line: a tint if it changed, and the column's two edges.
fn draw_row(picture: &mut Picture, (left, row): (i64, i64), changed: bool, sample: Sample<'_>) {
    let leading = sample.size * 5 / 4;
    let top = HEADING + row * leading;
    let right = left + sample.width;
    let mut fill = |from: i64, to: i64, color| {
        picture.fill([from, top, to, top + leading].map(|n| n * ZOOM), color);
    };
    if changed {
        fill(left, right, 0x00ff_f3c4);
    }
    fill(left - 1, left, 0x00c8_d4e6);
    fill(right, right + 1, 0x00c8_d4e6);
}

fn draw_line(
    fonts: &Fonts,
    picture: &mut Picture,
    (units, line): (&[Unit], &SetLine),
    (left, baseline): (i64, i64),
) -> R<()> {
    let v = picture.view();
    for (unit, stop) in units[line.units.0..line.units.1].iter().zip(&line.stops) {
        if unit.tab {
            continue;
        }
        let at = |count: i64, offset: i64| (count as f32 + offset as f32 / Q as f32) * ZOOM as f32;
        let position = point(at(left + stop, unit.dx), at(baseline, -unit.dy));
        fonts.get(unit.style).map_err(text)?.paint(
            (v, &mut picture.pixels),
            (unit.id, (unit.size * ZOOM) as f32, 100),
            (position, COLORS[usize::from(unit.style.color)]),
        );
    }
    Ok(())
}

fn report(name: &str, pair: &Pair, sample: Sample<'_>) -> String {
    let side = |lines: &[SetLine]| {
        let splits = lines.iter().filter(|line| line.splits_word).count();
        let overruns = lines.iter().filter(|line| line.overruns).count();
        let spaces = space_range(&pair.units, lines).filter(|_| sample.justify);
        format!(
            "{} lines, spaces {spaces:?}, {splits} split, {overruns} over",
            lines.len()
        )
    };
    let changed = pair
        .new
        .iter()
        .filter(|line| !pair.old.iter().any(|old| old.units == line.units))
        .count();
    format!(
        "{name}: now {}; new {}; gentler {}; {changed} changed; {}; fallbacks {:?}",
        side(&pair.old),
        side(&pair.new),
        side(&pair.gentler),
        pair.method,
        pair.fallbacks
    )
}

/// Writes the pictures to the folder `VERITY_LINES` names, or else to `verity-lines` in the
/// temporary folder. Run by hand.
#[test]
#[ignore = "writes pictures for a person to judge"]
fn draw_old_and_new_lines() -> R<()> {
    let folder = std::env::var_os("VERITY_LINES").map_or_else(
        || std::env::temp_dir().join("verity-lines"),
        std::path::PathBuf::from,
    );
    std::fs::create_dir_all(&folder).map_err(text)?;
    let cap = crate::capture()?;
    let fonts = Fonts::load()?;
    for sample in samples() {
        let pair = set_both(&cap, &fonts, sample)?;
        println!("{}", report(sample.name, &pair, sample));
        draw(&fonts, &pair, sample)?.save(&folder.join(format!("{}.png", sample.name)))?;
    }
    Ok(())
}
