# Starting a project

**John’s direction · 23 December 2026 · Product requirements · deferred.** When Verity starts without a file, let the publisher choose **New project** or **Open existing project**. New project opens the same setup from inside Verity. A requested file still opens directly, and Tideline remains an explicit example. BM03’s eight blank pages are an interim compatibility measure. They do not define a new project.

## What the publisher chooses

- **Start from a format.** Choose a preset, pick a saved format or import a format file. Show its page setups and let the publisher change them for this project. Keep the source format intact. Allow the resulting choices to be saved separately as a reusable format.
- **Start from dimensions.** Enter the page width, height and units. A single setup and a single page are enough. Allow additional named setups with their own dimensions and layout choices. No Book or Magazine selection is required.
- **Arrange the project.** Keep the number of distinct setups separate from the number of pages. Let the publisher specify how many pages use each setup, in what order, and reuse the same setup in different places. Show a preview with the resulting count and dimensions. Allow a small start and later additions.
- **Create deliberately.** Only Create makes the project. Back and Cancel leave existing work untouched. Invalid dimensions, counts or an unsupported imported format must explain the problem and keep the other choices available for correction. No sample substitution, hidden filler pages, compulsory story or automatic folio.

For example, a gallery programme could have three setups and twelve pages. Start with one 210 × 297 mm cover, follow it with nine 148 × 210 mm inside pages and a 296 × 210 mm foldout, then reuse the cover setup for the back. A photographer could instead start with one 420 × 594 mm poster and no text. Use these as test examples only.

## Acceptance checks for product work

The BM numbers below refer to the original [test plan](BOOK_AND_MAGAZINE_TESTS.md) for context. They do not schedule work. Keep these requirements for a separately authorised product programme, with tests first and independent review. The [cleanup](CLEANUP_TRACKER.md) preserves the current behaviour and has its own checks.

| Where to prove it | Required result |
|---|---|
| **BM04–08 · Publication and storage** | Keep setup choices separate from accepted work. Cancelling, failing or retrying creation cannot replace live work, write a file, duplicate the project or add history to the previous project. Respect existing unsaved-work decisions. |
| **BM09–10 · Formats** | Preset, saved, imported and manually entered values reach one resolver. Check equal geometry from equivalent choices, the source of each value and safe rejection of unsupported data. Reopen without the originating catalogue or format file. |
| **BM11–13 · Pages** | Create the one-page poster and the twelve-page programme above. Verify count, order, repeated setup use and each page’s actual dimensions through Save and reopen. Add a later page using a chosen setup. Keep legacy checks on their own path. |
| **BM20–22 · Desktop, proof and custom projects** | Exercise ordinary launch, New project and Open. Verify preview against created and exported pages. Import a format, customise it, save it separately and use it again. Repeat custom creation with both built-ins removed. |
| **BM23–24 · Presets** | Book and Magazine appear as editable starting choices on that same route. Neither creates sample content or supplies special permissions. |
| **BM25–26 · Retirement and verification** | Retire the automatic eight-page start. Confirm direct file opening, failure reporting and explicit Tideline still work. Repeat all four creation routes on one build and trace a wrong foldout width from input through resolution to output. |
