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
| verity-breaker | verity-numbers |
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
| verity-breaker | verity-numbers | nothing |
| verity-out-cli | verity-door | nothing |
| verity-document | verity-numbers | nothing |
| verity-door | verity-placement, verity-text-seam, verity-document, verity-record | verity-stand-in, verity-numbers, verity-document |
| verity-numbers | nothing | nothing |
| verity-out-package | nothing | nothing |
| verity-placement | verity-document, verity-text-seam, verity-shapes | verity-stand-in |
| verity-record | verity-document, verity-numbers, rustix | nothing |
| verity-shapes | verity-numbers | nothing |
| verity-stand-in | verity-numbers, verity-document, verity-text-seam | nothing |
| verity-studio | verity-numbers, verity-document | verity-document |
| verity-text-seam | verity-numbers, verity-document | nothing |
| verity-window | verity-door | verity-stand-in |
| verity-c11 | verity-breaker, verity-document, verity-door, verity-numbers, verity-out-package, verity-record, verity-studio, verity-window, ab_glyph, base64, image, rust_decimal, rustybuzz, serde, serde_json, softbuffer, time, typst, typst-kit, typst-layout, typst-render, winapi-util, winit, zip | nothing |
| xtask | nothing | nothing |
