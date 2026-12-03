# Planted faults: the gate program

The list rule X6 asks for (code standard, section 2). Each fault was planted, the tests were
run, and the code was put back. Planted on 2026-12-03 by the lead, by script.

| Rule | Fault planted | Caught by |
|---|---|---|
| H8 | a part's build may use the stand-in engine, not only its tests | parts_table_cases -- H8 placement may not build against the stand-in |
| H14 | outside code is reported only when it HAS a ruling | parts_table_cases -- H14 outside code needs a ruling |
| standard s2 | a crate that does not take the shared lints is not reported | lint_inheritance_cases -- standard s2 a crate must take the shared lints |
| H8 | test-only uses are read as build uses | manifest_reading_cases -- H8 a manifest is read in all three layouts |
| H9 | the file length limit is raised to 500 | hygiene_cases -- H9 a source file over 400 lines is found |
| H13 | Windows line endings are not looked for | hygiene_cases -- H13 Windows line endings are found |
| H12 | only lines WITHOUT a leftover word are reported | hygiene_cases -- H13 a clean file passes; H13 Windows line endings are found; H9 a source file over 400 lines is found |
| M1 | the file map lists only the maps themselves | map_cases -- M1 the file map leaves out the maps themselves; M1 the file map counts lines |
| M1 | private items are listed as public | map_cases -- M1 public items are listed and private ones are not |
| A2 | the old-code guard is case-sensitive | old_code_guard_cases -- A2 a forward-slash path into the old repository is blocked; A2 a doubled-backslash path is blocked; A2 capital letters do not get past the guard |
| A2 | the old-code guard ignores backslash paths | old_code_guard_cases -- A2 a doubled-backslash path is blocked |
