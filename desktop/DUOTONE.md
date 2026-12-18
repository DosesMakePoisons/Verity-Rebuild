# Offline Duotone package trial

Use this desktop source beside the matching Round D core on Windows. From desktop build with cargo build --locked --offline. Use a fresh installation directory for this experiment. Copy the debug executable and ../crates/door/tests/fixtures/shared.bin there. No network or native plugin code is needed to run the package.

## Inspect and install

Use a PowerShell prompt in the desktop directory. Replace the example executable path if you use a different target directory. Inspection prints the complete interpreted data and the SHA-256 digest of the original file. Review both before supplying that digest. The digest detects changes between inspection and installation. It does not authenticate the author.

    $app = ".\target\debug\verity-c11.exe"
    & $app --inspect-package .\packages\duotone.vpkg
    & $app --install-package .\packages\duotone.vpkg DIGEST
    & $app --package-example .\trial-document

The last command requires a new folder. It materializes example.verity from the package's declarative example and the exact bundled Tideline template. A different template hash is refused. The example names its one-based page, picture position and starting strength. The package never supplies a path to open or execute.

Open the example and select the picture in Assets. Choose Duotone package and enter a strength of 0 through 100. Only confirmation applies the chosen version. An image replaced by hand cannot be regenerated through this action. Detach a library picture before applying. The package is one JSON file, at most 8192 bytes. It supplies data for the host's registered RGBA8 operator. It cannot install other operators or run a script.

## Upgrade and return

A second executable with shared.bin and no packages directory opens the ordinary full-size PNG. Edit the caption, move or reuse the image and save. Each copy retains its own settings. Keep the original asset available. A required object-extension marker prevents older strict readers from rewriting a journal whose fields they would lose. It stays present across undo and redo.

For the upgrade test make a new copy of the manifest with version 2 and shadow [115,20,8]. Inspect that new file and explicitly install its new digest. A new release is published beside the old file with a no-replace hard link. The installation folder must support hard links. Discovery selects the highest compatible installed version and refuses inconsistent manifests. Merely opening a document never re-renders it. An update requires applying the selected operation again. Embedded PNGs accumulate across revisions.

The package uses the retained source at full resolution, mixes 8-bit encoded RGB channels with integer rounding and preserves alpha. This is a screen operation. It does not provide calibrated CMYK conversion or a print color guarantee. The packaged test creates two separate test installations. Run cargo test --offline --locked package_return -- --nocapture. Tests exercise the native edit and save methods directly and bypass the interactive dialog.
