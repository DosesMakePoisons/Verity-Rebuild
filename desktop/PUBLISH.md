# Reading editions and a 1:50 detail

Use the separate desktop trial. The following commands run without opening an editor window. Use an unused name for each output. Check the process status before using any output. If storage fails midway through a publication, an incomplete directory can remain.

    verity-c11.exe --publish reading.v11 whole
    verity-c11.exe --publish-range reading.v11 2 6 "Dynamic pressure and span" handout
    verity-c11.exe --place-detail magazine.v11 5 samples/detail.dxf placed.v11
    verity-c11.exe --revise-detail placed.v11 5 samples/revised.dxf revised.v11

Both editions come from the loaded journal. The EPUB has one script-free XHTML spine document, linked equation numbers, chart data and scaled SVG. Its identifier includes hashes of the reading document and the native body. The browser edition allows temporary changes to named whole millimetres. Reset restores the saved value. File writes use the separate reviewed measurement command. A range includes both endpoints in visible page order. It omits running and page number fields and rejects a split linked story or an equation reference with a target outside the excerpt. A story reads once, at its first frame, ordered with other blocks by top and left. That rule can require editorial intervention for overlapping or multicolumn pages. This English reading profile uses captions for photographs and source notation for equations. Graphs include computed rows and simple nonnegative integer bar series include proportional bars.

The detail commands handle the exact ASCII DXF layout shown in samples. They accept a single horizontal LINE in millimetres, from the origin to an integer endpoint of 2 through 3175. Place creates a 180 by 36 point frame at (80,240). Check for overlap. Revise requires one independent detail on that page. It retains position, identity and caption. A changed rendition or frame size blocks revision and reading export. The new copy and recovered journals require a fresh filename, no existing backup sibling and filesystem hard links. Native preview rounds to the nearest 0.05 mm on paper. SVG width uses the exact ratio. Select actual size for printing. Printer calibration remains separate.

Run the single Python cell in samples/pressure.ipynb in a fresh directory to generate both measurement tables. Set VERITY_NOTEBOOK_CSV to that directory and VERITY_TRIAL_PROOFS to another empty directory before running cargo test --locked --offline native_reading. The test authors reading-first.v11 and reading.v11 using the native editor and graph model. The input handles this numeric notebook output only. No notebook code runs in the desktop application.
