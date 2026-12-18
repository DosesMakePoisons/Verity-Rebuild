# Caption exchange 1

This proposed E1 and V2 profile defines a single writable caption for a publication. The example is crates/door/tests/fixtures/caption.bin. Copy it into an empty directory as book.verity. The example caption has paragraph identity 5 and reads Harbour. Use a new directory for each exercise so an unrelated backup cannot interfere.

## Save and seals

The authoritative part is the binary journal book.verity. Its first bytes are ASCII Verity-C11-3 followed by LF. Each generation is the previous 32-byte block seal (all zero for the first), an unsigned eight-byte big-endian payload length, that many bytes of Record data, then SHA-256 of the preceding three fields of this generation. Reject incomplete blocks and chain mismatches. The records seal used below is SHA-256 of the entire file including its magic and all block seals. It is distinct from the final block seal. The companion book.tsv is optional and replaceable. Editing it never authorizes a direct rewrite of the journal.

An external editor needs only the companion. For this profile it must leave Record payloads opaque. The native author opts a paragraph in with an empty attachment named optional/exchange/caption/ID. A reader must not infer caption status from ordinary text. Only a single formatting run with a single origin and no custom advances or heights is supported. A journal with required editor attachments is outside this profile.

## Reader's view

Use verity view book.verity 5 to emit the original bytes of book.tsv. Capture stdout in binary mode. The three lines below show the structure using TAB and LF placeholders. Use literal byte 9 for TAB and byte 10 for LF. There is no byte order mark or carriage return.

    verity-caption-1 TAB RECORDS TAB BODY LF
    writable TAB caption.5 TAB Harbour LF
    computed TAB bytes.5 TAB 7 LF

RECORDS and BODY are each 64 lowercase hexadecimal digits. BODY is SHA-256 of the last two original lines, including their LF terminators. IDs use canonical unsigned decimal without leading zeros. The computed count is the original caption's byte length. To propose a change, replace only the third field of the writable line. Use nonblank printable ASCII, including ordinary spaces. For example replace Harbour with North pier. Preserve all other bytes including both original seals and the original count. Write the resulting bytes to a new proposal.tsv. Do not recalculate the computed field. Unknown versions or extra lines are invalid.

## Review

Run verity preview book.verity proposal.tsv OutsideEditor. The tool shows the declared actor, original caption, proposed caption and a confirm line containing a token. Inspect the change. Declining requires no write. For explicit acceptance use verity accept book.verity proposal.tsv OutsideEditor TOKEN with the exact token shown. Use the same path, actor and proposal. Actor labels are nonblank printable ASCII. The token binds the destination spelling, actor and proposal. It is a comparison aid, not proof of identity or permission.

Reopen using verity view book.verity 5. The new text and computed byte count must agree. A second acceptance of the old proposal must fail. If output fails after confirmation, reopen to learn what reached the journal before retrying. Generate a fresh view after any change. A stale proposal cannot be used to overwrite a later revision. The separate .bak file holds the prior generation after a successful append.

This profile does not describe arbitrary object editing, fully styled text, package settings or general desktop history. It is a review candidate for the exchange format.

## Named millimetres for native fields

For a whole positive measurement run verity measure book.verity span 2400 OutsideEditor. Confirm with verity apply-mm book.verity span 2400 OutsideEditor TOKEN. The preview shows the old value or absent. A confirmed change creates or updates optional/exchange/mm/span. Names contain 1 through 48 ASCII letters, digits or underscores. Values use unsigned canonical decimal, from 1 through 4294967295 inclusive, in millimetres. This command is distinct from the caption view. It never rewrites paragraph data. The original journal seal, destination, name, actor and proposed value participate in confirmation. The gate rejects stale or unchanged requests. After reopening, compatible desktop builds offer these measurements as generated fields.

## A sealed length view

The separate verity-mm-1 profile exposes one existing named positive whole
length. Use the same generation check and the same two SHA-256 seals as
above. Run the following commands, capturing stdout as bytes.

    verity view-mm FILE span
    verity preview FILE PROPOSAL ACTOR
    verity accept FILE PROPOSAL ACTOR TOKEN

The exact format is three ASCII lines. TAB is byte 9 and LF is byte 10.
RECORDS is the lowercase hash of the full journal. BODY is the lowercase
hash of both original lines following the header, including their final LF.

    verity-mm-1 TAB RECORDS TAB BODY LF
    writable TAB mm.span TAB 2400 LF
    computed TAB micrometres.span TAB 2400000 LF

Change only the writable number. Keep the old computed value and both
original seals. A length in millimetres is an integer from 1 to 4294967295
without leading zeros. Its exact count of micrometres is 1000 times that
number. Use the token following confirm and a tab in the reviewed preview.
The actor, file, current revision and proposal must all match. A direct
measurement command and a reader view have distinct confirmations.

The journal is authoritative. Only acceptance appends the named value and
actor. A repeated or stale proposal fails. Unknown object extension versions
refuse measurement changes. This profile needs no installed package.
Unrecognized attachment names and the empty optional name prevent measurement
exchange. Other optional data remains opaque and travels with the publication.
Measurement exchange recognizes native page, asset, selection, history and object extension names. Only the desktop reader validates their payloads and history relationships.
Backups are for reading and recovery. Use a new filename to recover.

An accepted write requires a single name for both the journal and its rolling
backup. An additional hard link to either blocks the append, including a link
added after preview. Save an independent copy under a new name. A preview
alone does not claim either file. The Windows candidate queries the operating
system with System32/fsutil.exe hardlink list while holding the writer handle.
If the query fails the write is refused. A process that changes the set of
links during the write itself is outside this cooperative protocol.
