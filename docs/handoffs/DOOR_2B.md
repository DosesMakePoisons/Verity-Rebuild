# Door 2B, read-only CLI and discovery

Run these from the workspace root after building the verity-out-cli package.
The example fixture has three pages that use format 8.

~~~powershell
$book = 'crates\door\tests\fixtures\shared.bin'
$tool = '.\target\debug\verity.exe'
& $tool inspect $book
& $tool discover $book
& $tool discover $book read-format-users
& $tool read $book 'read-format-users scope=project formats=[8]' --count
& $tool batch $book 'read-format-users scope=project formats=[8]' 'read-format-users scope=project formats=[23]' --lines
~~~

Discovery version 1 lists only operations the handle supports and permits.
Availability depends on the opened file. Inspection can show a recovered
prefix with its warning. The project query requires complete replay.
Discovery never grants access. A native docket view only advertises its
local query. Each request still checks scope and subjects. The CLI assumes
a trusted local caller opening a project. It cannot issue docket grants.

Each quoted request is one argument, subject to the platform command length
limit. Put options last. A batch parses all arguments before opening the
file and answers in order against one capture. A refused batch emits no
successful answers. Memory for rows scales with the combined results until
all requests pass. Use --count to count distinct pages without building
the row lists. Native callers use Capture::ask_batch with borrowed
Question::FormatUsers and Question::CountFormatUsers. That path never
formats or parses a request. Capture::written_batch adapts the written
grammar, whose constructor checks the canonical byte limit.

Unknown detail names are rejected before file access. Fixed lines include
opening findings once per invocation. Recovery warnings appear in both
output modes even when replay completes. A refusal still returns no rows. Missing asset findings identify the
fingerprint so two absent payloads at the same byte can be distinguished.

Use --lines for versioned answers and refusals. Exit codes are 0 for success,
1 for a refused read, 2 for syntax and 3 for file or output failure. Discard
partial output after an output failure. A diagnostic echoes at most 1,024
UTF-8 bytes of an offending word (up to 6,144 bytes when escaped). Longer
words are omitted in full, with an explicit marker. This provisional limit
does not change the Door request size limit or the native error value.
