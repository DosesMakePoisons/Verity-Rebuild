//! X2. Report every independent failing row in a Record test.
//! Used by the append, recovery, refusal and native file cases.
use std::panic::{UnwindSafe, catch_unwind};

#[derive(Default)]
pub(crate) struct Table {
    failures: Vec<String>,
}

impl Table {
    /// Keep the original assertion details in the test output and name all failed rows.
    pub(crate) fn finish(self) -> Result<(), String> {
        if self.failures.is_empty() {
            Ok(())
        } else {
            Err(format!("Failed rows: {}", self.failures.join(", ")))
        }
    }

    /// Continue only with independent inputs. Unwinding releases the failed row's files.
    pub(crate) fn check(&mut self, name: impl Into<String>, check: impl FnOnce() + UnwindSafe) {
        if catch_unwind(check).is_err() {
            self.failures.push(name.into());
        }
    }
}
