//! A fixture interpreter for one written caller, with no access to files or saving.
//! Used by: private draft tests only.

use super::{Check, Draft, Edit, Identity, check_book, docket, format, ok, page, project};
use verity_door::DraftItem;

fn number(text: &str) -> Result<usize, String> {
    let n = ok(text.parse::<usize>())?;
    if text != n.to_string() {
        return Err("invalid number".into());
    }
    Ok(n)
}

fn item(draft: &Draft, name: &str) -> Result<DraftItem, String> {
    if name == "first" {
        return ok(draft.original(Identity::STARTING_DOCKET));
    }
    let (left, right) = name
        .strip_prefix("made:")
        .and_then(|s| s.split_once(':'))
        .ok_or("expected a reference")?;
    ok(draft.made(number(left)?, number(right)?))
}

fn run(program: &str) -> Result<Draft, String> {
    let mut draft = ok(Draft::new(project()?))?;
    for line in program.lines() {
        let fields = line.split(' ').collect::<Vec<_>>();
        let subject;
        let pages;
        let change = match fields.as_slice() {
            ["add-docket", name, at] => Edit::AddDocket(docket(name), number(at)?),
            ["add-page", target, at] => {
                subject = item(&draft, target)?;
                Edit::AddPage(&subject, number(at)?, page()?)
            }
            ["make-format"] => Edit::MakeFormat(format()?),
            ["link-format", style, targets @ ..] => {
                subject = item(&draft, style)?;
                pages = targets
                    .iter()
                    .map(|name| item(&draft, name))
                    .collect::<Result<Vec<_>, _>>()?;
                Edit::LinkFormat(&pages, Some(&subject))
            }
            ["move-page", target, at] => {
                subject = item(&draft, target)?;
                Edit::MovePage(&subject, number(at)?)
            }
            _ => return Err("unknown instruction".into()),
        };
        draft = ok(draft.apply(change))?;
    }
    Ok(draft)
}

#[test]
fn written_caller_observes_the_same_order_and_users_as_native() -> Check {
    check_book(&run(include_str!("../fixtures/construct.txt"))?)
}

#[test]
fn written_references_need_a_real_earlier_creation() {
    for (program, reason) in [
        ("add-page made:1:1 0", "NotEarlier"),
        ("make-format\nmove-page made:1:2 0", "NothingThere"),
        ("move-page 4 0", "expected a reference"),
        ("add-page made:01:1 0", "invalid number"),
    ] {
        assert_eq!(run(program).err().as_deref(), Some(reason));
    }
}
