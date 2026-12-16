//! X2. Report every independent failing row in a Record test.
//! Used by the independent case tables throughout Record.
use std::panic::{RefUnwindSafe, UnwindSafe, catch_unwind};

#[derive(Default)]
pub(crate) struct Table {
    failures: Vec<String>,
}

impl Table {
    /// Run every named row, keeping the input and its assertions inside one failure boundary.
    pub(crate) fn each<T: UnwindSafe>(
        &mut self,
        cases: impl IntoIterator<Item = T>,
        name: impl Fn(&T) -> String,
        check: impl Fn(T) + RefUnwindSafe,
    ) {
        for row in cases {
            self.check(name(&row), || check(row));
        }
    }

    /// For raw or very large inputs identify each row by its position in the source table.
    pub(crate) fn numbered<T: UnwindSafe>(
        &mut self,
        subject: &str,
        cases: impl IntoIterator<Item = T>,
        check: impl Fn(T) + RefUnwindSafe,
    ) {
        for (index, row) in (1..).zip(cases) {
            self.check(format!("{subject} {index}"), || check(row));
        }
    }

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
