# Technical inserts for Studio

Proposed sequence after Smart Assets 2. These features are pending. Build on the shared Studio command system. Each enabled command should have a ribbon button, keyboard binding and slash alias in Type, and appear in Ctrl+K. Check existing bindings and keyboard layouts before shipping. Keep literal slash typing, URLs, fractions and IME composition intact. Escape dismisses suggestions without consuming typed text.

## M3 tables and references

Start with a table grid picker, CSV and clipboard paste, editable cells, Tab navigation, draggable column dividers and row or column insertion. Then add merged cells, borders, fills, padding, repeated header rows and page splitting. Preserve cell identity through moves. Introduce exact decimal cell formulas with dependency tracking and cycle diagnostics when the shared calculation engine is available. Extend existing reference insertion to target numbered objects. Build anchored footnotes, index entries and glossary terms on durable occurrence anchors.

## M4 equations and graphs

Provide a visual palette and editable shorthand for fractions, scripts, roots, sums, integrals, Greek symbols, matrices and brackets. Measure real math font metrics, inline baseline and line extents. Give display equations stable targets and derived numbers. Add table-bound line, bar, scatter, area and polar plots and a function plotter. Use shared label styles and swatches. Keep axes, labels and paths in vector form. Add parameter readouts, threshold lines and interactive cursors when document parameters land.

| Button | Slash input | Proposed shortcut |
| --- | --- | --- |
| Table | /table | Ctrl+Alt+T |
| Inline equation | /math | Alt+M |
| Display equation | /eq | Ctrl+Shift+M |
| Graph | /graph or /plot | Ctrl+Alt+G |
| Reference | /ref | Ctrl+Alt+R |
| Footnote | /footnote | Ctrl+Alt+F |
| Index or glossary | /index or /glossary | Ctrl+Shift+I or Ctrl+Shift+G |
| Callout | /callout | Ctrl+Alt+B |
| Code | /code | Ctrl+Alt+C |
| Reader controls | /slider or /toggle | Pending |

For each specialist, define measurement, rendering into the display list, validation and dependency reporting. Test all entry points for equivalent durable output. Include linked-frame reflow, Undo and Redo, reopening, malformed input, unavailable fonts, cycles, export fidelity and incremental update costs. Measure latency on real publications before setting performance claims.
