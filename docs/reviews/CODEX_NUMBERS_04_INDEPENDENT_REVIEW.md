# Verity Rebuild | Independent review of the exact decimal tests

**Recommendation.** Advance the longer-term scan with five new named examples to the case writer. Keep the existing cases, including cancellation at different scales. Hold integration until the case provenance is accurate and project checks are complete. The short-term patch remains a fallback if the scan must wait. Neither patch changes production arithmetic.

## One new finding

The longer-term suite accepted a faulty multiplication path. Consider an implementation that handles 0 and ±1 separately, then checks the magnitude of the general product. I simulated rejecting the inclusive upper bound in that general path. In Decimal::multiply, immediately after computing product, I inserted the equivalent of this condition.

```rust
if self.digits.unsigned_abs() > 1
    && other.digits.unsigned_abs() > 1
    && product.unsigned_abs() >= 999_999_999_999_999_999
{
    return Err(Refusal::DecimalRange);
}
```

All 66 tests passed with the error. The scan’s boundary coefficients are 0, ±1 and ±M, where M is 18 nines. The only ways those endpoints produce a product of magnitude M use a unit coefficient. The current random sample also missed the general path at exactly M.

**A single Dec 4 case closes this gap.** At zero places, (10⁹ − 1) × (10⁹ + 1) = 10¹⁸ − 1. Both coefficients exceed one. The result must be accepted as (999999999999999999, 0). The five-line supplemental patch caught this refusal and preserved both the original implementation and a checked 64-bit product. It adds no production code. The fix addresses the specific gap, with no claim of exhaustive coverage.

## Evidence

| Check | Independent result |
|---|---|
| Uploaded ZIP | SHA-256 2d02d2c2bdddbb73287149255312363412c0a76ee6635c6f32807dfea0c6fbb9. All 87 listed digests matched |
| Baseline | Numbers tree 7215ce381ac042db43105bedd91ff6936b4d0896 in both disposable copies. Patched files matched the returned candidate files byte for byte |
| Short and long packages | 65 and 66 tests respectively in both debug and release. Numbers formatting, strict Clippy and spelling passed |
| Original longer-term candidate | Replayed the 134 substitutions and six controls in separate Cargo test runs using an independent driver. The scan failed on all 134 planted entries. All six controls passed the full cases target |
| Reconciliation | 112 distinct substitution lists. 100 distinct stored failure-line digests on the combined harness. These are observed signatures, not proof of global semantic equivalence. I counted the stored digests without regenerating the historical combined harness |
| Independent arithmetic | Captured the actual Rust scan inputs. Asserted the Rust helper agreed with production and compared the printed results with Python Decimal at 100-digit precision, using the resulting exponent for places. All 33,075 agreed, including 16,328 refusals |
| Extra probes | Seven challenge variants on the original longer-term candidate. Six detected by the suite, five by the scan itself. One missed, described above. Direct subtraction and a zero-product shortcut both passed |
| Five-example candidate | Clean debug and release, strict Numbers Clippy, spelling and formatting passed. The new fault failed exactly one named case. Checked 64-bit multiplication passed. The 140-run replay was on Fable’s unchanged longer-term candidate |

The scan caught wrapping multiplication. The separate literal cancellation examples caught a fault in cancellation at differing places that the scan missed. The general product limit needs a different example from wrapping. I favor the exact-limit example over adding another wrapping row for now.

## Maintainability and acceptance

1. Correct the claims in tests/cases.rs that every expected number is literal and that all cases came from someone who had seen neither build. The scan computes expected answers. Its module introduction also attributes authorship to the case writer prematurely. Preserve the case writer’s independent derivation and record contributors in the review record. X7 concerns saved expectations. It does not itself prohibit a run-time oracle. Have the case writer validate the rules, fixed examples and generator separately.
2. The scan’s bounds are safe. Coefficients below 10¹⁸ aligned by at most 10¹⁸ stay below 10³⁶. The sum stays below 2 × 10³⁶, within i128. The reference uses similar logic to the implementation, especially in subtraction. Keep direct examples independent of that logic. Do not call the sample a proof for every legal decimal.
3. Diagnostic output shows at most two mismatches per operation, but the code collects every mismatch before truncating the display and evaluates the rule again to count refusals. Optional cleanup can count refusals and differences and retain only the first two in one pass. This affects tests only. There is no evidence this is a product bottleneck.
4. Record the new probe under K-Dec4 and in the fault list. Keep Dec 3’s passing and refusing examples together in any brief clarification. Require the usual case-writing, review and project gates. I saw the design rationale before this review. It is technical verification outside formal W3. I did not run Quick, Full or Deep, reproduce the nine shared-misreading pairs, or touch the Windows checkout.

## Package use

The archive contains the two original alternative patches, a supplemental patch and a single combined candidate. From the matching baseline apply either scan-with-five.patch alone or preferred-longer-term.patch followed by 05-inclusive-product.patch. Do not stack the short-term alternative with the scan. All are review proposals. The combined candidate preserves Fable’s comments for review. The provenance edits remain outstanding.

The evidence files include intentionally failing tests. In replay.log the last column indicates whether the observed result matched the intended fault or control. The supplemental five.log starts with the deliberately broken multiplication, followed by the valid checked product and clean builds. The extended branch in challenge.py was an exploratory four-case experiment. Only its exact-boundary example is included in the proposal.
