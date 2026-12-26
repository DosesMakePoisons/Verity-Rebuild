# Independent planning review of Repair 4B.2

**Claude approved [Draft 4](../plans/REPAIR_4B_2_JOURNAL_RETRY.md), all J01–J13 acceptance specifications and variants, and the order of work.** No blocking review findings remain. This is planning approval only. No implementation, test execution or release sign-off.

Reviewed SHA-256 `614aea2d734a1d8f413086502ac1ef4eaabc3270542ef5a1065e038ab82d829e`.

## Scope and changes

Claude Code (`claude-fable-5-2`) read the complete draft and acceptance specifications at each round in print mode with tools disabled. Review material included excerpts from the desktop and Record code, Wri 6–7, the parent investigation and the [4A observations](REPAIR_4A_BASELINE.md). Later readings included the link and mirror checks and [4B.1 evidence](REPAIR_4B_1_ALPHA_IMPLEMENTATION.md). The verdicts concern the proposed behaviour and tests. Claude did not execute code, run trials, verify the filesystem or independently compute the manifest.

| Reading | Outcome and response |
|---|---|
| 1 | Conditional on all three. D1 and D2 required a safe exit for an interrupted backup and a specific Windows handoff. T1 and T2 required fixed variant outcomes and explicit shipping gates. S1 required a pinned baseline. Draft 2 introduced separate consent for a proven interrupted backup, identity handles and detailed outcomes. |
| 2 | Conditional on all three. Claude closed D1, D2, T1 and T2. D3 required fresh writer handles and refusal if the interrupted prefix could not be read. T3 required counts and choices for each repair trial and an extended ancestor. S2 completed S1 with labelled source and document lists. Draft 3 incorporated those changes. |
| 3 | Design and order approved. D3, T3 and S2 closed. T4 required the J05 refusal after creating an empty sibling but before writing its first byte. Draft 4 counts creation separately, routes this case through J04 and spells out the publisher decision in the implementation order. |
| 4 | All three approved. T4 closed. An owned empty backup counts as one creation and zero writes to either file. Ordinary Save stays blocked until separate verified completion or adoption of a fresh copy. |

### Before implementation

John still needs to decide whether Verity may prevent other programs from renaming or deleting an open journal on Windows before the first Save. That behaviour is proposed to keep a reliable connection to the same file. If declined, revisit the proof of identity and J08. Approval of the plan does not settle this choice.

Claude also recommended exercising J08 sibling loss specifically at J04 consent. If missing, freeze and create nothing. The path-based resume helper can create a missing sibling. Check that the 4B.1 installation handle does not obstruct the first journal claim. These are implementation reminders under the existing decisions. Separately verify Record against the pinned commit in step 1.

Keep possible repeat caption attribution on a separate command-line invocation, link checks during handoff and modified-time changes after a failed append on the implementation watch list. These were review questions. The observed failure remains the 4A locked-journal case. Actual Windows behaviour, including the wait for consent and manual window checks, remains to be demonstrated.

### Review references

SHA-256 of Drafts 1–3 in reading order

```text
2c88d4b1cbbc37918633473cfde6fefacb0b7cf55a49e900fdc258473d899d3f
eb8237b84d623b28633e7d17d10da9943d4d087a834e830554a0e69bfd5c8272
6e40e27b9090f367a4468cf318dc80a0837fa6e00cc6bac6b177cfbeac84b8a5
```

Main `48e827182e92e74628a7e1024b5d2003d90b4eee` pins the unchanged Record and root Cargo files. The source list covers the modified and untracked desktop inputs. The second list pins the reviewed draft and relevant documents. Each file digest covers actual workspace bytes. Each list digest covers sorted paths in the displayed lines, with two spaces after the digest and a single LF after every row. Exclude headings and totals. Verify these again before reproducing J02.

```text
Source delta SHA-256 (48e8271 plus desktop changes, Record and root Cargo unchanged)
e556d66df3e602b81bc92147a3c8fe3af536fbb242e40d6cce5b135a1db404df  desktop/Cargo.lock
c2f3eaa79ee2f8e0b74863f0530c87da9c5531368a3e5858bbbec143154022af  desktop/Cargo.toml
84f848255f70bafc7535915c08d465f09f5feabee0ac3d2b5503fb515e6ad658  desktop/README.md
1cec46e02811b4a0a98ebe6b0d5a226d205e02cf1185d452f656585d464863f6  desktop/src/book.rs
20fcf1663b1a334892b55c3b0fb5edd58c418bd0a00f7587409e248284097a66  desktop/src/book/dialogs.rs
e5d74cf8cf2c3c9633c51eaf77e2186ec9a78c6aaa5404eec446612bb5cd6dba  desktop/src/book/native/combined/journal.rs
e5d94c1f414544551d1538b1f352f0d4f63ee9a9a9a165eb2e84b447406e82e9  desktop/src/book/opening.rs
1faf03dd73f7321295dc7b3c5a65012fefb1d338e9cba1e538e2113483f353ee  desktop/src/book/package/tests.rs
5e629845cc8ac1034a77bd411bf684a2498dddc92c5955c513e947943ddb7a87  desktop/src/book/recovery.rs
d87535a8e0c960c73fb9ac854ccdc4aee04f7b675a814a5b5fe80fc63fbd45d8  desktop/src/book/recovery/directory.rs
58dd8788bf0c846c5ed054266d032491515b1c329f53753a4e2493a2eb789cf7  desktop/src/book/recovery/failures.rs
0d491f96570860a7b24ff81ab4c942e73e6db3edf68e8d6de3ef227a792f52c5  desktop/src/book/regression.rs
9e233e0df03130c5ecabc1a6e0d3298848af7df9b5decd2f315ca1eec0cdc21c  desktop/src/book/regression/growth/release/regrowth.rs
6b258ba07b86cd260b796f52768d5bf814ace11290e3156ab88ef929c401b168  desktop/src/book/regression/growth/release/regrowth/views.rs
649f27d20ba101da7aae70c7304abb1d2a9d84df8a2a98081d1aaf6d7b152a3d  desktop/src/book/regression/installation.rs
9810bc01d1a43979991b90cdea73225a772e3dbcf45e2e3cf2fb5cb36ce69387  desktop/src/book/regression/installation_dialogs.rs
5492318953e7f65cb1d572791cab99767aa48d68e768abf3c12becddbae76b08  desktop/src/book/regression/installation_paths.rs
6f4fed4e83d6eccc3959469cadcfcf07c03e4adb660b429017ad26cd6e6fc88d  desktop/src/book/regression/installation_race.rs
0f38e9c849b21956440c3ebca198ccdff99ac587e9498d0e418f39e2d7f7c733  desktop/src/book/save.ps1
91c1c428880cb51d9d667447f6c9a354f4a85b3ad03ea0061a2dc66a4ba69d24  desktop/src/book/saving.rs
Source list SHA-256 e78b6b0cf480a1dea088731cc9fd5081fb8481c84b7ef6fb456bbe4cf36eb4ed
Planning and evidence SHA-256
2dbc21baf9f993893a1835aff2363df99a0abc5b2b6a05eb0129cdddeab8930f  docs/TECH_DEBT.md
c57e81f8709c50b75a319605f7c82cb0aa948e65aad3d4226224d9bdec8bdd95  docs/briefs/RECORD_BRIEF.md
26746e82bffb1a05cc3f4e60b007ed2abb2d2438f64d61f2a6a28cdfe3462608  docs/plans/REPAIR_4B_1_SAFE_FILE_INSTALLATION.md
614aea2d734a1d8f413086502ac1ef4eaabc3270542ef5a1065e038ab82d829e  docs/plans/REPAIR_4B_2_JOURNAL_RETRY.md
cd0671c1d853337aceb1f933d01bd3074560ec7befc44120c2f5e5b9cc9cba1c  docs/plans/REPAIR_4_SAVING_AND_RECOVERY.md
c9740a3a71532862cb56c8a40260c4aafde316d101dae2daf7c9850abb346608  docs/reviews/REPAIR_4A_BASELINE.md
4e77ce959c5a5810bede66300c4b46a6ac5ba998dc721da2e3d12e87e161cc16  docs/reviews/REPAIR_4B_1_ALPHA_IMPLEMENTATION.md
7ead2bcd5c7b6497223be5b450adaa5a6fd73e4d1127980a929d8efb0804f275  docs/reviews/REPAIR_4B_1_SAFE_FILE_INSTALLATION_REVIEW.md
Document list SHA-256 1ceaf45781b97114ef931aa828a5533afe7058d7243b2c4b5e9f4c700936a2bc
```
