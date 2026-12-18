# Architecture map

Made by `cargo xtask maps`. Do not edit by hand.

## The parts table

| Part | May use |
|---|---|
| verity-numbers | nothing |
| verity-document | verity-numbers |
| verity-record | verity-numbers, verity-document |
| verity-shapes | verity-numbers, verity-document |
| verity-text-seam | verity-numbers, verity-document |
| verity-text-engine | verity-numbers, verity-document, verity-shapes, verity-text-seam |
| verity-stand-in | verity-numbers, verity-document, verity-text-seam |
| verity-placement | verity-numbers, verity-document, verity-shapes, verity-text-seam |
| verity-door | verity-numbers, verity-document, verity-record, verity-shapes, verity-text-seam, verity-placement |
| verity-script-host | verity-numbers, verity-document, verity-door |
| verity-studio | verity-numbers, verity-document |
| verity-window | verity-numbers, verity-document, verity-door |
| xtask | nothing |

## The crates that exist

| Crate | Uses | Tests also use |
|---|---|---|
| verity-out-cli | verity-door | nothing |
| verity-document | verity-numbers | nothing |
| verity-door | verity-placement, verity-text-seam, verity-document, verity-record | verity-stand-in, verity-numbers |
| verity-numbers | nothing | nothing |
| verity-placement | verity-document, verity-text-seam, verity-shapes | verity-stand-in |
| verity-record | verity-document, verity-numbers, rustix | nothing |
| verity-shapes | verity-numbers | nothing |
| verity-stand-in | verity-numbers, verity-document, verity-text-seam | nothing |
| verity-studio | verity-numbers, verity-document | verity-document |
| verity-text-seam | verity-numbers, verity-document | nothing |
| verity-window | verity-door | verity-stand-in |
| verity-c11 | typst, typst-layout, typst-render, typst-kit, rust_decimal, verity-studio, verity-document, verity-record, serde, serde_json, image, base64, winit, softbuffer, verity-door, verity-window, verity-numbers, rustybuzz, ab_glyph | nothing |
| carbon20-probe | verity-numbers, verity-shapes, verity-document, verity-record, verity-text-seam, verity-stand-in, verity-placement, verity-door, verity-window | nothing |
| xtask | nothing | nothing |
