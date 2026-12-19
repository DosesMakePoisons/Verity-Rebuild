# H9 independent file reviews

A Rust file above 700 code lines needs both the [header explanation](CODE_STANDARD.md#7-files-and-modules)
and a review by someone independent of the author. Keep the review with the change.
Record why retaining one file makes the subject easier to verify and what alternatives
the reviewer considered. Include a date and a reference to the review in the last cell.

Use one row per file below, with its exact repository-relative path, forward slashes
and no backticks or wildcards. Use the size the reviewer approved as the ceiling.
A move or further growth past that ceiling requires a fresh review. Remove the entry
when the file no longer needs an exception. Revisit it when the subject changes.

The gate checks for a unique matching row, a sufficient numeric ceiling, different
author and reviewer names and a nonempty review reference. The lead verifies identity,
independence and the substance of the review. A comment in the source alone cannot
waive the limit.

| File | Approved code lines | Author | Reviewer | Review evidence |
| --- | --- | --- | --- | --- |
