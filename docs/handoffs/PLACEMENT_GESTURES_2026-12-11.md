# Placement gestures, spacing and the Witness Diary

**Handoff for “Build non-text Document formats” · December 11, 2026.** John wants an author to be able to place or crop a picture on the canvas, see what else would change, and narrow the edit when necessary. This is design input for the editor and placement work. The current Document foundation work can continue on its existing scope. The modifier, handles, spacing commands and visual cues below are proposals for a hands-on trial.

## What the author sees

The CSS lesson is to let an author read one declaration, trace where its value came from, and see which objects will change if they edit it. A designer may recognize a local exception to a shared InDesign style. A drafter may recognize AutoCAD’s ByLayer setting. Both give the author a way back to the shared value. Keep the docket in plain, indented blocks with one property per line, shared definitions before their uses, and inherited values available on inspection. [InDesign overrides](https://helpx.adobe.com/uk/indesign/desktop/format-and-style-text/text-styles/override-text-styles.html) · [AutoCAD properties](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-DidYouKnow/files/GUID-94C065AB-FF9E-4752-B778-23D2FBB87E18.htm)

Use the same selection on the canvas and in the readable docket. With the docket open, clicking a picture points to its declaration and selecting the declaration highlights the picture. With the docket closed, the handles and highlights should still explain the edit. A page may inherit its size from a format and locally override one property. A placed picture likewise has its own identity and crop even when several placements use the same source.

Before a drag, highlight the **thing being edited**. Distinguish the frame edge, the picture inside its crop, and a shared guide. Outline things that will follow through a relationship, such as a caption attached to the frame. Indicate affected placements on other pages when relevant. Arrows are optional. A brief label such as “This placement” or “Guide · 3 followers” should convey the scope even with arrows off.

John proposed a held modifier for **this placement only**, and **negative selection** for “these pictures except that one.” Try both. An exclusion for one gesture should be visibly different from removing a placement from a saved group. Leave Ctrl, Alt or another binding open until tested. Keep the same scope choice available without a held key.

Isolating the placement specifies which authored value the gesture changes. A caption can still follow its attachment, and neighboring text can still reflow. If the author excludes the caption because it must stay on the page, preview the offset or attachment change needed to accomplish that. Grabbing the picture *inside* the crop should instead preview moving the image within its frame. In *Crossing the Cut*, the bridge across two pages is one placement, so selecting a half must identify the whole placement. [Crossing the Cut](../proofs/CROSSING_THE_CUT.html) · [Raster’s source and format demonstration](../proofs/SPREAD_AND_DOCKET.html)

## A specimen that distinguishes four intentions

Use three 6 mm-wide pictures A, B and C on one horizontal axis. Their left edges start at 10, 20 and 30 mm. Both clear gaps are 4 mm. In each example, move B until its left edge reaches 23 mm, keeping its width fixed.

| Author’s intention | Final left edges A / B / C | Clear gaps A–B / B–C |
| --- | --- | --- |
| Move B only | 10 / 23 / 30 mm | 7 / 1 mm |
| Move the whole row by the same drag | 13 / 23 / 33 mm | 4 / 4 mm |
| Move B and repeat its +3 mm movement on C | 10 / 23 / 33 mm | 7 / 4 mm |
| Move B and match the B–C gap to the new A–B gap | 10 / 23 / 36 mm | 7 / 7 mm |

A one-time **match gap** and a persistent **keep gaps equal** relationship can also look identical today. Resize A tomorrow to reveal the difference. Measure the facing visible edges along the chosen axis in this specimen. Repeat with pictures of unequal widths to catch an accidental center-to-center or left-edge measurement. Which bounds to use for rotated or irregular artwork remains open.

**Why the grid helps.** The 3 mm translation is exactly 432,000 Verity units. Each row above has an exact answer. The gesture’s selected target and scope tell Verity which answer to apply. Sketch-n-Sketch traced coordinates back to their inputs but still found multiple source edits capable of producing the dragged position. Its live mode used heuristics and its alternative mode let authors choose among updates. Typst’s click-to-source and SOLIDWORKS’ optional dependency arrows are useful precedents for showing those inputs. [Verity’s units](../BUILD_GUIDE.md#2-words) · [Sketch-n-Sketch worked example, §§3.3–3.4](https://people.cs.uchicago.edu/~rchugh/static/papers/sketch-n-sketch-draft.pdf#page=5) · [Typst](https://typst.app/blog/2023/march-update/) · [SOLIDWORKS](https://help.solidworks.com/2026/English/SolidWorks/sldworks/c_viewing_feature_relationships.htm)

## What gets recorded

**Established Undo rule.** The project command journal supplies one chronology. Asset and page histories point to the entries that affected them, with each affected identity hashed with its command using BLAKE3. Each entry carries the earlier and new values needed for reversal. For a group move performed as one command, preview every placement that will move back when Undo is invoked through one affected asset. Record the inverse once. All affected history views then reflect it. Excluding a placement before an edit and undoing an already-applied group command are different actions. [Record decision 8](../briefs/RECORD_BRIEF.md) · [Document decision 26](../briefs/DOCUMENT_BRIEF.md)

**Proposed use of the Witness Diary.** “Repeat last move” can use the recorded delta. “Match current gap” can measure the current geometry. For **“restore the gap we had before,”** inspect the last complete, comparable witness covering both placements. If it preserves their identities and the relevant edges in a common coordinate system, show the measured gap and its revision as a candidate. For example, the witness may establish that yesterday’s gap was 4 mm. It cannot establish that the author wanted an enduring 4 mm constraint. If either edge is missing, or the crop or coordinate basis cannot be compared, show what can be verified and let the author choose. An accepted correction goes through the normal journal. This proposal fits the existing witness cadence and does not require a capture on every drag. [Figure witness and retention trial](../../../verity-rebuild-worktrees/document-record-overnight/FIGURE_WITNESS.md)

**First hands-on test.** With the docket closed, can the author predict where C and the attached caption will land *before releasing the drag*? Then open the docket, follow the highlight to the field, undo from an affected asset and compare the earlier gap. Bring back the gesture or wording that caused a wrong prediction before settling a key binding or persistent spacing rule.
