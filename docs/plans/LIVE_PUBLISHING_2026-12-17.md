# Live editing, incremental saves and page proofs

17 December 2026. [Desktop](../../desktop) remains the single application source. The desktop shortcut Verity C11 Magazine points to the verified binary in Integration-A/Phase2/Development/Live-20261217-0853. Earlier installations and sessions remain intact.

## Editing

Door owns editable drafts, selection and reversible steps. The desktop publishes committed changes through Document::replay, retaining the checked Document between events. Only changed stories produce candidate rows. A frame drag is a preview until release. Native story namespaces survive removal of neighbours. Undo, Redo and imported history keep the high water mark for paragraph and source fragment identities, including abandoned branches.

The editor still needs an interaction draft and a page projection. It projects an entire changed story when publishing and compares its rows. Page artwork and media live in keyed publication records. Object history is session-local. Reversible text and geometry steps still contain story snapshots. Exporting history skips the retained stack prefix.

## File behaviour

The .v11 extension remains. The reader accepts Verity-C11-1, Verity-C11-2 and Verity-C11-3. New writes require this third version. Use Save As with a fresh filename when keeping a file editable in a legacy build.

The first save or Save As creates a complete checked base. For ordinary saves, RecordSession<Tip> claims the existing magazine on the first same-file save and retains the writer handle. This specialization shares Record's file locking, document fields and wire encoding. Its sealed publication journal is separate from the foundation GroupEdit grammar. Patches carry changed or removed rows, changed attachment keys and allocation metadata. Each block includes its predecessor digest and length. Disk state is checked before append, the previous sealed version is synchronized to .bak and verified, and the new tail is synchronized and read back. Uncertain writes disable that writer. Open the .bak and use Save As if the primary is damaged.

On the eight-page fixture the base was 398,263 bytes. Inserting “Écho ” added 8,636 bytes, splitting added 9,203 and a no-op save added zero. These are primary file growth measurements. The first backup copies the prior file. Save validation reads the chain, compares fields and prepares attachment data in memory. Total save time and memory still depend on file size. Save As can start a fresh journal while keeping current undo history.

## Publishing

The navigator renders all eight pages and refreshes affected previews. The inspector shows frame measurements, story counts, colour swatches, Fit and Fill for images, and paper colour. Both panels yield space to the canvas at close zoom. Export PNG uses the page renderer at 200% and creates a new folder with eight 1280 × 1680 RGB proofs. No printer profiles or PDF output are implied.

## Evidence

Integration-A/Foundation27/Runs/live-1797515638349 contains the original desktop source snapshot, failed runs, test logs, proofs and launch evidence. Core passed 649 tests. Desktop passed 65 standard tests. Independent process verification covers save, reopening, Undo, Redo, a continued edit and exact backup bytes. All 16 older-file page comparisons matched. The export test compares every pixel against the canvas with editing overlays disabled. The native smoke test presented five frames.

Regression tests cover an interrupted or damaged journal, conflicting and stale writers, a blocked backup path followed by retry, cancellation, frame identity, linked thumbnail invalidation and branch allocation. An early reopen comparison found one counter byte changing during hydration. Restoring all temporary splits before applying stored origins fixed that failure without weakening the comparison. These are local simulations. Hardware power loss and full release lint acceptance remain unverified for this build.

The final release rerun in release-final2.log passed both long real-font cases and the eight-page export check. The initial attempt to relink a running Windows test binary failed. The rerun started after that process finished.

Follow-up on 17 December 2026. The [publication review](PUBLICATION_REVIEW_2026-12-17.md) supersedes the earlier artwork history, save verification and lint findings. The desktop shortcut now uses Publication-20261217-1108.
