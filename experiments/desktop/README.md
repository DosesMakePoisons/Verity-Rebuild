# Isolated desktop trials

C10-AAAF exercises the native window using the C9 stand-in. C11-N is the current editable typography and frame trial. Both are independent Cargo workspaces. The local core under C11-N preserves the reviewed input snapshot for reproducibility. It is frozen trial code. Make production changes in the repository's root crates only. No trial dependency has production approval.

The base is becf343ea09d396e6709543644fec97a308713be. The C11-N app source and local core match the December 16 audit snapshot. Standalone workspace declarations keep the desktop manifests outside the production workspace. C10 paths refer to the C9 crates in this checkout.

On Windows, use the installed sample fonts. From either C10-AAAF or C11-N/app run the following commands with the approved packages cached.

```powershell
cargo test --release --locked --offline
cargo run --release --locked --offline -- --smoke
cargo run --release --locked --offline
```

C11-N uses winit 0.30.13, softbuffer 0.4.8, rustybuzz 0.20.1 and ab_glyph 0.2.32. The one-page sample has no save function. Close the window to discard the draft. Test files and sample fixtures are included. Installed fonts, build products and private evidence logs are excluded.
