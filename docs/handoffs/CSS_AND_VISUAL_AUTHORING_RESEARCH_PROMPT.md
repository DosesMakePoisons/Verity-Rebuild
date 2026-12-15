# Deep research prompt — What CSS gets right, where visual editors lose people, and what Verity should learn

I’m designing Verity, a desktop publishing system. I want to understand two things. **Which parts of CSS do different practitioners want to keep or escape, and why? When tools have let people point between a design and its source, see dependencies, or drag the design to edit its rules, which ideas became everyday tools and which stalled?** Test my suspicion that these ideas fell short of their potential. Find the strongest counterexample. A feature can be indispensable in CAD, obscure in web design, and a poor fit for print.

## 1. Who likes which parts of CSS?

Compare CSS specialists and design-system maintainers, application programmers who encounter CSS occasionally, visual and interaction designers, production typographers and page-layout operators, and CAD/BIM or parametric modelers. Where a community seldom uses CSS directly, describe its experience with an analogous mechanism and label the analogy. Look for disagreement *within* each group, particularly between occasional and daily users and between people making one design and people maintaining hundreds.

Organize the findings around tasks. When does a shared rule save someone an afternoon? When does it take twenty minutes to explain one misplaced object? Examine selectors, cascade and inheritance, source order, local overrides, normal flow, constraints, responsive layout and exact placement. Attribute each frustration to the narrowest cause the evidence supports. A complaint about a particular framework, a browser inspector or a team’s stylesheet may tell a different story from a complaint about CSS itself. Give a concrete example of the same mechanism helping one practitioner and frustrating another.

## 2. What did people actually build, and what happened to it?

Trace several distinct lineages. Starting leads include browser inspectors and Grid overlays, Dreamweaver and Webflow, Typst’s source/preview navigation, Inkscape’s XML editor, InDesign styles and overrides, SOLIDWORKS dependency arrows, and Sketch-n-Sketch. Replace weak examples with better-documented ones. Include a daily-use success, a shipped feature with limited or disputed uptake, and a research prototype. Follow an idea into later tools if it survived its original product.

For each strong case, reconstruct one real gesture from a manual, demonstration, study or firsthand account. Could you click a rendered object to find the **declaration responsible for one property**, or only find the object? Could selecting a declaration reveal every affected object, including ones outside the viewport? Could you see what would change *before* dropping a handle? After the drag, what did the tool actually write to the saved source? Could the author inspect, undo, reopen and continue editing that result by hand? Record unknowns. Give particular attention to a source-preserving round trip and to a case where a convincing preview concealed a surprising source edit.

Investigate adoption at the **feature** level. Distinguish what shipped, what people could discover, what they repeatedly used, and what was eventually removed or absorbed elsewhere. For underused ideas, test competing explanations such as ambiguous edit scope, arrow clutter, poor discoverability, slow feedback, generated source, collaboration costs or commercial changes. What evidence favors one explanation? What evidence cuts against it? If arguing that a feature *could* have spread further, identify a comparable tool or user population that makes that claim plausible.

## 3. Put the evidence to work on Verity

Verity’s **docket** is a readable, continuous file that describes pages, shared formats, placements and relationships. An author can work on the canvas with the docket closed. With it open on the left, clicking a picture or placing the caret in its docket entry should highlight the corresponding item. We’re considering optional arrows, a summary of affected items on other pages, a temporary “this placement only” gesture, and a way to select a group minus one member. These are candidates to test. Use Lea Verou’s writing on user effort as one design lens. Avoid attributing a view of Verity to her.

Use this exact trial. Three pictures A, B and C are each 6 mm wide. Their left edges are at 10, 20 and 30 mm, leaving two 4 mm gaps. The author drags B to 23 mm. Four intentions fit the very same pointer movement.

| Intended edit | Final left edges A / B / C | Final clear gaps |
| --- | --- | --- |
| Move only B | 10 / 23 / 30 mm | 7 / 1 mm |
| Move the entire row | 13 / 23 / 33 mm | 4 / 4 mm |
| Repeat B’s movement on C | 10 / 23 / 33 mm | 7 / 4 mm |
| Make the second gap match the first | 10 / 23 / 36 mm | 7 / 7 mm |

Walk through the best precedents on this trial. What information distinguishes the four intentions before release? Which source values or relationships get written? Resize A afterward to distinguish “match gaps once” from “keep gaps equal.” Consider what an exact fixed-point grid settles and what still requires a choice. Verity’s Witness Diary can preserve an observed gap at an earlier revision. Explore when that evidence helps recover spacing and when an author still has to choose a constraint.

Then try a magazine photograph crossing a spine, with an attached caption, text wrapping around its frame, and another placement of the same image on the cover. Compare dragging the frame, dragging the image within its crop, and changing a shared rule. Show which authored values change, which visible items follow, and what the author can predict with arrows off and the docket closed. Verity has one chronological command journal with page and asset history views. A group edit has one inverse. How could Undo from the photograph disclose its full reach? Check keyboard-only use, touch, non-color cues and a spread crowded enough for persistent arrows to obscure the work.

## Deliverable

Write a decision memo for a designer and an engineer. Open with the strongest finding for Verity and the strongest reason to doubt it. Include a compact comparison of practitioner groups, a feature-by-feature precedent table, and two illustrated or precisely described gesture walkthroughs with source links or video timestamps. Close with what to adopt, what to prototype and what to defer. Give a small usability test that could **change the recommendation**. For example, ask authors to predict C’s position and identify the declaration that will change before they release the drag. Compare errors with the docket open and closed.

Prefer original papers, archived manuals and demos, version histories, issue discussions, user studies, practitioner surveys and named firsthand accounts. Date the evidence. State each survey’s population and recruitment limits. Cite practitioner anecdotes as anecdotes and label causal inferences. Product-wide sales, stars and a discontinued product alone tell us little about why someone kept or abandoned one gesture. Where feature-level usage data is unavailable, say exactly what is known and what would settle the question.
