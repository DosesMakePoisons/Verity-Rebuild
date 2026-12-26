//! Request policy. Dispatch admits a route, never the operation behind it.
use super::pending::{Scope, Work};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Page,
    File,
    Retry,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Request {
    File,
    Page,
    Retry,
}

/// The first applicable private owner, in desktop precedence order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Private {
    None,
    Docket,
    Rotation,
    Drag,
    LinkedResize,
    Field,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    Pending,
    Preview,
    NoRetry,
    Docket,
    CancelDocket,
    Rotation,
    Drag,
    Field,
    LinkedResize,
    Composition,
    Changed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Proceed,
    Settle,
    // Validate the original refusal before starting ordinary acceptance.
    CheckRetry,
    // Verify the last completed effect. Never restart ordinary acceptance.
    CheckResume,
    Block(Reason),
}

fn private_reason(owner: Private, work: Work) -> Option<Reason> {
    match owner {
        Private::None => None,
        Private::Docket if matches!(work, Work::Stopped(_)) => Some(Reason::CancelDocket),
        Private::Docket => Some(Reason::Docket),
        Private::Rotation => Some(Reason::Rotation),
        Private::Drag | Private::LinkedResize => Some(Reason::Drag),
        Private::Field => Some(Reason::Field),
    }
}

pub(crate) fn publication(scope: Option<Scope>) -> Decision {
    if scope.is_some() {
        Decision::Block(Reason::Pending)
    } else {
        Decision::Proceed
    }
}

pub(crate) fn dispatch(command: Command, scope: Option<Scope>, held: bool) -> Decision {
    match command {
        Command::Page | Command::Retry | Command::File => Decision::Proceed,
        Command::Other if scope.is_none() && held => Decision::Block(Reason::Preview),
        Command::Other => publication(scope),
    }
}

pub(crate) fn decide(request: Request, work: Work, owner: Private) -> Decision {
    use Decision::*;
    use Request::*;
    match request {
        Retry => return retry(work, owner),
        File => {
            if let Some(reason) = private_reason(owner, work) {
                return Block(reason);
            }
        }
        Page if matches!(work, Work::Stopped(_)) => {
            if let Some(reason) = private_reason(owner, work) {
                return Block(reason);
            }
            if work == Work::Stopped(Scope::Unadopted) {
                return CheckRetry;
            }
        }
        Page => {}
    }
    match work {
        Work::Clean => Proceed,
        Work::Ordinary => Settle,
        Work::Stopped(_) => Block(Reason::Pending),
    }
}

fn retry(work: Work, owner: Private) -> Decision {
    let Work::Stopped(scope) = work else {
        return Decision::Block(Reason::NoRetry);
    };
    match owner {
        Private::Docket => Decision::Block(Reason::CancelDocket),
        Private::LinkedResize => Decision::Block(Reason::LinkedResize),
        _ if scope == Scope::Uncertain => Decision::Block(Reason::Pending),
        _ if scope == Scope::Partial => Decision::CheckResume,
        _ => Decision::CheckRetry,
    }
}
