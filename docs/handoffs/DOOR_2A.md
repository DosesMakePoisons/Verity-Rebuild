# Door 2A | Written reads

Candidate for review on 1D. No stable CLI or script entry is published here.
Door owns the grammar and answer lines. The host chooses the capture or lends a
docket view, supplies the expected project revision and controls access to files.
The text grants no authority. Native readers retain their direct, typed path.

## One operation under test

    read-format-users scope=project formats=[23 8 23]
    read-format-users scope=9 formats=[8]

The spelling is a proposed addition to Wfm 3. It lists working-format users.
The draft read-format asks about formatting in a paragraph. It cannot answer
this question.

Use UTF-8 with no terminator, one ASCII space between fields and between list
items, and the two required fields in the order shown. Scope is project or a
docket identity. Identity uses canonical unsigned decimal digits in Document's
range 0 through 9007199254740991. Zero parses and remains subject to kind and
grant checks. No sign, abbreviation, made reference or leading zero is accepted.
The empty list selects nothing. The request preserves order and repetitions.
Matching pages occur once, in author order. The reader and typed constructor enforce
the same 67,108,864 byte limit from draft decision 21. The constructor counts
the canonical writer's bytes before returning an immutable request. A reference
like made:1:1 names an earlier creation and gives made_not_earlier outside a
request file. Invalid references such as made:0:1 give value_not_read.
A missing equals sign never consumes a later field when naming the first error.

Hosts should bound transport before buffering and account for expanded lists
when setting their own budgets. A near-limit list of repeated single-digit
subjects can retain 256 MiB of identities. A restricted read inserts subjects
into a set incrementally to avoid sorting another copy of that list.

The whole-project entry uses a Capture with the expected project and applied seal.
The restricted entry uses a DocketView already pinned to its state and replay
policy. A mismatched scope fails even on an empty request. A mixed request outside
the grant gives one outside_grant without identifying the failing item. Parsing
succeeds independently of authority. To use a result in a decision, keep the
native answer from in_project or in_docket and explicitly record its use.

### Answer lines

Each line ends in LF. The first three give answer version 1, outcome and trial
(no). The project writer requires complete replay. It names the applied record
number and lowercase seal when present. The restricted writer leaves the global
seal with the host, which must associate the answer with its pinned view.
A host transporting replies outside that view needs an opaque state binding
before it can offer the same guarantee. A docket response for the second request
on the shared fixture is

    answer: 1
    outcome: done
    trial: no
    complete-in: 9
    replay: complete
    user: 18 8

Each user line names page then working format. Complete-in survives zero matches.
Replay may be prefix on a view expressly opened for recovery. Decision evidence
still requires complete replay. No line promises asset bytes or permission to edit.
A syntax problem produces not-asked, name and quoted word. A refusal preserves
part, name, any offending Document identity and a quoted sentence. Adapters use
part and name for control flow. Discard incomplete output if the sink fails.

## Reconciliation with Script Host

Door decisions 2b and 28 and Host Ask 2 assign one reader and writer to Door.
Keep shell quoting, files, execution and the grant outside it. Host Ask 5 may
end a script as request_unreadable, preserving Door's cause. Host Ask 3 needs
the working state of a grouped edit. This pilot observes only an applied state.
Host Rds 2 bars journal, supplied input history, roll, opening findings, raw
assets and unrelated projects. Rds 3 limits future extension reads to labels
and byte counts. A separate host must decide whether to offer this new operation.

The old blanket listing exemption in Wfm 4 and Rds 4 is too broad for saved
decisions. Browsing adds nothing. Explicit use binds membership, absence, order
or count to the exact base, subjects and scope. A result can change when a new
page joins the set even though every previous member survives. Door 1D keeps
this in memory. Persistence, grouped edits and script policy remain open.

## Decision 28a | Document inventory

These are proposed field names in argument order, outside the dispatch table.
No change in this inventory is accepted as a written command.

| Document change | Candidate spelling | Fields in order |
|---|---|---|
| SetTitle | set-title | title |
| SetAuthor | set-author | author |
| SetLanguage | set-language | language |
| AddDocket | add-docket | facts, place |
| RenameDocket | rename-docket | docket, name |
| MoveDocket | move-docket | docket, place |
| DeleteDocket | delete-docket | docket |
| AddPage | add-page | docket, place, size |
| MovePage | move-page | page, place |
| DeletePage | delete-page | page |
| AddAsset | add-asset | fingerprint, label |
| ImportFormat | import-format | asset, definition |
| MakeFormat | make-format | definition |
| LinkFormat | link-format | pages, working or none |
| SetFormat | set-format | format, definition |
| VaryFormat | vary-format | format, pages, definition |
| HideOriginal | hide-original | original, hidden |

## Decision 28b | Complete row inventory

A future full row needs identity, kind, own facts and authored order where
applicable. These shapes remain internal until the complete projections exist.

| Own | Facts and order |
|---|---|
| Project | title, author, language, ordered dockets |
| Docket | name, facing, first-number, ordered pages |
| Style | name and all thirteen base formats |
| Page | size (width, height), working or none |
| Asset | verified fingerprint and label |
| Original | asset and hidden |
| Format | original or none, definition (border-width) |

Keep dimensions as signed whole grid units. Preserve decimal digits and places
separately, including trailing zeroes. Preserve identities as exact integers.
Only identities occur in this read. Future dimensions and decimal fields need
their own written round-trip cases before publication.

## Wfm 3 | All fifteen draft reads

| Draft name | Current boundary |
|---|---|
| read-state | Native revision on a capture, no written operation |
| read-things | No general listing |
| read-thing | Title alone is a partial project projection |
| read-anchor | No anchor query |
| read-check | No complete check response |
| read-page-number | Locate gives a docket position, not a printed number |
| read-footnote-number | No numbering query |
| read-formula | No evaluator |
| read-shown | No shown-text query |
| read-format | Paragraph formatting is separate from working-format users |
| read-lost-notes | No note query |
| read-empty-references | No citation query |
| read-undo-steps | Journal access excluded from script reads |
| read-roll | Actor access excluded from script reads |
| read-report | Trusted native report only, excluded from script reads |

Door's initial Title, Locate, FormatUsers and AssetSources reads have no exact
draft spelling. CountFormatUsers arrived in 1C. Only FormatUsers has a written
candidate here. Discovery must list only reviewed operations usable by the caller.
