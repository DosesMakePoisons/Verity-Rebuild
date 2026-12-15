# Verity Numbers | Part D independent review

14 December 2026 · Job 1 changes only · Advice for the owner and finding checker

**Keep the twelve rows and the five arithmetic functions. Correct the comments before accepting Part D.** I recommend one small check for lost operand order. The submitted loops do visit the full grid. The risk is that a later edit can change what gets checked without changing the totals. I found no production defect. The representation question stays separate.

## Findings by consequence

### D1. The count can hide a loss of 2,143,485 ordered pairs

Proposed X6, X8 and Code Standard §8. The specific promise comes from decimal_scan.rs lines 18–22 and 261. N8 and the zero ruling govern the arithmetic. In scan, lines 292–295, replace the inner call with the following.

```rust
if first.0 <= second.0 {
    tally.check(operation, *first, *second);
} else {
    tally.check(operation, *second, *first);
}
```

All 71 tests passed. Tally::check at 237 counts calls and Tally::report at 269–271 checks totals. The endpoint set remains correct. Sorting the written tuples repeats each unequal pair in one direction. It leaves 2,071 × 2,072 / 2 = 2,145,556 distinct pairs out of 4,289,041. Even repeating just the first right operand 2,071 times per left operand passed all 71.

**A wrong answer actually escaped.** In a disposable build I made minus subtract the aligned coefficients directly with checked_sub. That control passed 71. I then added a faulty shortcut to Decimal::plus. For equal positive places with positive left digits and exactly opposite right digits, return Decimal::new(0, 0). The first failure was 0.1 + (−0.1). The aligned digits sum to zero and max(1,1) is 1, so it must return (0,1). There are 54 positive endpoint coefficients × 18 positive place counts = 972 such errors.

| Run | Result |
|---|---|
| Direct subtraction, faulty addition, submitted scan | 70 passed, plus scan reported 972 differences |
| Same build, sorted pairs | 71 passed |
| Original delegated subtraction, faulty addition, sorted pairs | 70 passed, minus still exposed the error |

This distinction matters because implementing subtraction separately is valid. See mask.py, mask.log, direct_cancel.log and extra.log. Neither the shortcut nor the sorting is present in the submitted files.

**Suggested response.** Keep the loops simple. In Tally::check count calls with first.0 > second.0 using the written tuples, including places. After the grid expect 2,071 × 2,070 / 2 = 2,143,485. In guard.py this caught sorting and the repeated column in all three scans. Both the normal grid and reversed traversal passed. Replacing every diagonal pair with the first diagonal pair still passed. This is an inexpensive warning for a plausible mistake, with no claim to certify pair identity. I would skip a second full grid, a pair set or a checksum that fixes traversal order.

Suggested opening wording follows.

> The grid visits every ordered pair of the 2,071 ends. The checks verify endpoint membership and the number of comparisons in each walk. They cannot establish that every pair was visited or that the sample retained its range. Any disagreement fails the scan, even if no examples are displayed.

Also change line 261 to refer to the number of pairs. If the extra counter is adopted, describe its limited purpose.

### D2. The header reverses the origin of 21 rows

Code Standard §8 proposed, relevant to the ruled X7 review. No case of wrong arithmetic. In cases.rs lines 16–19 the phrase “later rows of the first” assigns the additions to decimal_cases.rs to described fault families. The notes at 265 and 518–520 identify those 21 rows after “0.000000001 squared” as derived from the brief alone. The described families came in Part C (636–659), then three supplied pairs and nine neighbours in D. Misclassification would make the independent evidence harder to assess. I can compare the records, but cannot certify what an author saw.

Suggested replacement for the method statement and corresponding correction to D3 in the notes follows.

> The added rows in decimal_cases.rs come from the brief alone. The rows in decimal_sum_cases.rs and decimal_edge_cases.rs target described faults. Three edge inputs were supplied for review. All three files give expected answers independently of the scan.

Keep dates and the sequence of access in the notes. At cases.rs 7 change “are the exception” to “for example”. The existing fault_sample_cases.rs, no_working_fault_cases at 208–218, also limits the examples it prints to two per group.

### D3. The sample size can stay fixed while its range collapses

Proposed X12 and §8. In decimal_scan.rs, drawn at 216–226, change only the first within(0, 18) to within(0, 2). All 71 passed. Absolute sampled coefficients are now at most 99. Places still vary over 0 through 18. This removes large interior coefficients while keeping the endpoints. It is a limit of the safeguards, already anticipated in the notes. No case of a production fault demonstrated for this change alone.

“Every ceiling is drawn as often as any other” at 219 and in D3 is false even on the clean walk. Each operation draws 40,000 operands, which leaves a remainder of 5 on division by 19. Seeded::within uses a remainder operation. Say “Each draw chooses a digit ceiling from 0 through 18, then a signed coefficient within that bound. This favours small magnitudes.” Keep the fixed seeds. If protecting that range is important, check that each side includes a large interior magnitude outside the endpoint set. Avoid promising a precise histogram.

## Disposition of the original findings

| Job 1 | Status | Evidence |
|---|---|---|
| 1. Narrow subtraction | Closed | Edge lines 23–25 and 33–35 catch saturation. Packet also records wrapping. Widening both operands before subtraction passed all 71 here. |
| 2. Shared zero mistake | Closed for this mistake | Independent literal at 68–70 requires (0,3). Packet records failure even when the rule shares the mistake. My production-only shortcut failed all three zero rows. |
| 3. Unsigned square | Closed | Lines 48–50 require decimal_range. Reinterpreting unsigned magnitudes as signed produced 1 for the square and failed the row. Correct u64 products of u32 operands passed. |
| 4. Silent shrinkage or no displayed examples | Closed for the three original reproductions | Packet records all three. Differing is checked independently of SHOWN. New limits are D1 and D3. |
| 5. Headers and size | Partly closed | The scan names all three files, computed expectations elsewhere are acknowledged and chronology moved out. Correct D1–D3. Keep the changes reviewable in separate pieces. |

## Checks by requested item

1. **Rows.** No erroneous expectation or dependency on the rule found. I parsed the rows and recomputed digits with unbounded integers, comparing scale separately. The original three in suggested.patch agree in operation, operand order, places and expected result at lines 23, 48 and 68. Labels differ. joined at decimal_cases.rs 21 obtains the actual answer. The expected side uses literals or the named refusal. Every neighbour failed under at least one planted fault. Keep all nine. This demonstrates reachability, without claiming unique coverage.

| Edge label lines | Independent result | Local fault log |
|---|---|---|
| 23, 28 | 2,147,483,648 at 0 places | signed_sub, signed_plus |
| 33, 38 | −2,147,483,649 at 0 | signed_sub, signed_plus |
| 43 | 4,294,967,296 at 0 | unsigned_plus |
| 48, 53 | ±18,446,744,065,119,617,025 exceeds 18 digits in both signs | bad_sign |
| 58, 63 | 2,147,488,281 and 4,294,967,296 at 0 | narrow_product |
| 68, 73, 78 | zero at 1+2, 2+1 and 9+9 places | zero_both |

2. **Safeguards.** Retain the independent totals, membership checks and separate failure count. At 131–163 replacing 100,000,000 with 3 before mirroring the sign failed all scans. Making the same swap in both generators passed all 71. Mapping place 8 to 7 in the written endpoints failed all scans. At 47–56 tying PROMISED_SAMPLE to SAMPLE and reducing both to 1,000 passed. This requires changing the safeguard itself. Increasing only SAMPLE to 20,001 failed all three scans despite being sound arithmetic. That is reasonable for an exact workload promise. Change the promise and comment deliberately when expanding. Reversing the inner traversal passed. I would keep the second digit calculation, which caught a same-size substitution, and stop short of duplicating the scan.

3. **Rule.** No text changed in any of the five functions. Each moved down 21 lines. Old and new starts are kept 68→89, at_places 78→99, rule_sum 84→105, rule_difference 94→115 and rule_product 100→121. See checks.log for hashes. The prior X7 method assessment stands.

4. **Headers.** Beyond D1–D3, decimal_sum_cases.rs changed only in comments and accurately describes its purpose. decimal_cases.rs is byte-identical. Minor wording only, no case. At decimal_edge_cases.rs 4–5 say the twelve rows together would exceed 400 lines. There are 23 lines free, while the rows take 60. Parenthesize the second factor on line 53 for clarity.

5. **Standard.** No material structural break found. Proposed H9 and §§5,7 allow the flat 88-line file with its 69-line test and reasoned lint allowance. The 346-line scan stays within the cap. No excess parameters, new public API, outside dependency, unsafe code or unordered set found. H11 is ruled for public items. The new helpers are private. Minor draft §3 issue, no case. end_digits_by_hand at 144 is a noun phrase. Consider derive_end_digits. The test name decimal_edge_cases at 20 follows existing table convention. Draft §8 would favour stating that cases.rs includes the edge file. Under proposed §10 the Part D delta is 249 additions and 58 deletions. The complete patch is 963 additions and 8 deletions. Preserve the reviewed stages or split by purpose before landing. Avoid applying the full patch and the packet delta consecutively.

## Verification boundary

Part D archive SHA-256 4dde487052615f521920898c00b1a51ca08288b40ee8128da776a42543d287a3. All 23 listed files verified. Numbers baseline tree 7215ce381ac042db43105bedd91ff6936b4d0896. Full patch and previous packet plus delta matched the delivered files. Local Rust 1.98.1, 71/71 debug and release, formatting, strict Numbers Clippy and spelling passed. Probe runs used the debug cases program. The final probe source matched the clean patched copy.

I recounted 140 built entries from the supplied round-four JSONL. Each of 134 fault entries failed both a scan and a named decimal test. Six controls passed. These are entries, with possible overlap. I inspected the supplied nine checks and Full pass (14 seconds). I did not rerun that campaign or either project gate. Deep remains unverified. No live repository edits, commits or representation review.
