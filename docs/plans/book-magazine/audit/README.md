# CL23 · Find a function or a writer

Use the [three debugging routes](routes.md) for an Add that appeared to fail, an incomplete Save or a wrong folio. The [assembly audit](assembly.md) explains the remaining dependencies on the desktop, the sample and the stored file format. The [state table](state.tsv) gives the lifetime, authority and evidence for every Book field. Use [writers](writers.tsv) for the function and line number.

## Find both ends of a call

Run these from the project root. The first command also accepts a path, test name or PUB number. With no search term it prints all definitions as tab-separated rows.

```text
python -B docs/plans/book-magazine/audit/lookup.py mark_saved
python -B docs/plans/book-magazine/inventory.py --trace PUB-37
python -B docs/plans/book-magazine/audit/lookup.py --check
python -B docs/plans/book-magazine/inventory.py --check
```

Read the registered roles first. Owner and caller links use the path and function name. Test links use a test name. A family reference only points to related decisions. The [family list](groups.tsv) uses the longest matching path prefix and gives the reason helpers stay together in this audit. A helper without a registered role still needs its caller inspected before a move. Test-only helpers can appear as functions. Duplicate names, macro expansion, callbacks and feature switches need separate checks.

## What the compiler established

The existing index found 7,775 definitions across 888 Rust and PowerShell sources, including 2,043 test entries. Of these definitions, 637 carry at least one named role in the 185 registered decisions. Other definitions have a family disposition, including linked libraries, scripts, controls and build checks. These counts extend beyond the 466 paths in the historical tracker. A family assignment does not establish exclusive authority.

In the default Windows desktop build the compiler exposed 5,957 direct call sites to Verity code after grouping identical source locations. The registered caller sets matched for 172 of 176 desktop decisions. Six additional entries in four rows have separate explanations.

| Decision | Why the production call list is shorter |
|---|---|
| PUB-04 | Invoke-VerityRun is a PowerShell entry through the executable. |
| PUB-35 | The native combined journal install helper is compiled only for tests. |
| PUB-64 | private_editor and restore_for are test helpers. |
| PUB-134 | next_trial and the combined journal snapshot are test-only. |

Nine other decisions belong to linked crates. Their paths are included in the lexical inventory and their named checks are cross-references. The desktop compiler pass does not resolve calls inside those crates. The evidence includes the actual direct calls, separate wildcard list and comparison for every desktop row. It excludes dynamic targets, unexpanded alternatives and other platforms. No claim of complete semantic coverage follows from an empty search.

## Follow a state change

Start with opening.rs and Stored::bind for initialisation. Then look up the field in writers.tsv. The 225 assignment sites include compound assignments. The 206 mutable borrow sites show where a write is possible. A compiler span may include a closure capture and the actual access. For example journal.rs lines 194 and 197 describe the storage borrow and its surrounding closure. A writer can also change a whole value or use interior mutability. In particular live_table fills destinations through OnceCell and the preview cache uses RefCell. Replacement of an entire Book during Open or recovery changes all field values together.

The table covers the 45 production fields. The test interruption field is listed separately in state.tsv. These are dated observations. The check validates field names and recorded writer symbols. Regenerate compiler evidence after any code change before relying on line numbers or absence of a writer. The evidence folder contains typed.py, typed-writes.tsv, typed-uses.tsv, typed-calls.tsv, span-exceptions.txt, call-review.tsv, wildcard listings and functions.tsv.
