# Desktop image caption exchange

This proposed E1/V2 companion profile supports one visible picture placement in a C11-3
desktop journal. Choose **Title** in Assets, leave credit blank, save and close. Use an
independent picture without component or style links. Number all pictures starting at 1
in Assets order, including pictures in other caption modes. The number identifies the
placement only within the sealed revision. A blank title initially displays the filename
stem. Acceptance writes explicit title metadata, leaving the embedded image intact.

Run the desktop executable with these arguments. Use fresh names for both output files.

    verity-c11.exe --caption-view book.v11 1 original.tsv
    verity-c11.exe --caption-preview book.v11 proposal.tsv Editor review.txt
    verity-c11.exe --caption-accept book.v11 proposal.tsv Editor TOKEN

Wait for exit status 0 at each step. Between view and preview, use another tool to edit
the companion as described below. Inspect review.txt for the actor, placement, previous
caption and proposed caption. Stop here to decline. To approve, substitute the value
following the tab on the confirm line for TOKEN. This binds the absolute journal path,
declared actor and exact proposal. Actor labels are self-reported. Consent is an explicit
command, with no authentication. Ordinary Open ignores companions.

## Companion bytes

Use the journal layout in [Caption exchange](../docs/CAPTION_EXCHANGE.md). Keep the
journal opaque. The three ASCII lines below use TAB for byte 9 and LF for byte 10.
RECORDS is lowercase hexadecimal SHA-256 of the entire journal. BODY uses the same hash
on the original second and third lines including both LF bytes.

    verity-image-caption-1 TAB RECORDS TAB BODY LF
    writable TAB caption.1 TAB Lantern Point LF
    computed TAB bytes.1 TAB 13 LF

Copy original.tsv to proposal.tsv changing only the displayed caption in the second
line. Preserve both seals and the original computed byte count. Both captions and the
actor require 1 to 180 printable ASCII characters with single interior spaces. For
example, use this Python snippet for placement 1.

    from pathlib import Path
    header, field, count, end = Path("original.tsv").read_bytes().split(b"\n")
    assert not end and field.startswith(b"writable\tcaption.1\t")
    with Path("proposal.tsv").open("xb") as out:
        out.write(b"\n".join([header, b"writable\tcaption.1\tOuter harbour", count, end]))

Acceptance reloads the journal, compares the original view and claims the revision for
normal desktop Save. It appends one artwork edit with an actor attachment keyed by
optional/exchange/image/N/RECORDS. Select mode Undo reverses the title. Attribution
remains in the file. Reopen after a write error to check the result. Regenerate the
view after any revision. An old proposal cannot be accepted twice.

## Recovery

A .bak file and any path resolving to it are read-only for caption acceptance.
Open the backup in the editor and use Save As with a fresh name, leaving the
interrupted journal in place. Pick a destination with no existing .bak sibling
on a filesystem that supports hard links. Generate a new view from that copy.
