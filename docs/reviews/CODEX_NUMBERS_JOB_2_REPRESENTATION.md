# Job 2 | Second opinion on Verity’s decimal representation

**Keep N8 and today’s saved pair. Approve the design direction of a bounded, one-operation exact intermediate only when a consumer needs it. Resolve the separate question of saved trailing zeros before public format compatibility is promised.** Alternative 3 alone cannot make 18 nines with one fractional zero a valid saved Decimal. If that is the specific goal, 1b is the closest fit and requires a new owner ruling.

This is a paper review. There is no implementation, benchmark, change of rule or implicit approval. References to lines below identify DECIMAL_REPRESENTATION_COMPARISON.md. M means 10¹⁸ − 1. A coefficient d at p places means d × 10⁻ᵖ. The written place count belongs to identity. It is independent of measurement uncertainty, significant-figure metadata and a separate authored scientific power.

## Three claims under challenge

### 1. Narrow alternative 1b preserves old values, with qualifications

**True for the set of existing values and mathematically equivalent successful answers. False for complete API, representation, refusal and replay compatibility.** Lines 37–52, 74–82, 94–103 and 154–158 need that distinction.

Define a canonical triple (c,s,p). Here p is the original written count, s the least nonnegative fractional count that can express the amount, and c the signed coefficient at s. Require 0 ≤ s ≤ p ≤ 18, |c| ≤ M and either s = 0 or c not divisible by 10. The retained form expands to (c × 10^(p−s), p). Count only removable fractional zeros. For example 12000 remains 12000 at s = 0. The phrase “real digits” is ambiguous. Even 10¹⁸ as an integer remains outside 1b although it has only one nonzero digit.

**Proof.** For a valid old pair start with s = p and c = d. While s is positive and 10 divides c, divide c by 10 and decrement s. Magnitude never increases and the loop takes at most 18 steps. Each step preserves amount and p. Two different minimal s for the same amount are impossible since the larger would have a coefficient divisible by ten. Recovering an old pair by expansion returns d exactly. This also preserves ordering by amount then p. Every successful old arithmetic answer has this embedding if result places are computed from written counts and the exact coefficient is reduced only after the result is determined. The old scale must still govern rounding and loss units.

**Zero needs no arithmetic exception.** Ten divides zero, so the same bounded loop yields c = 0 and s = 0 for every zero. The written p still distinguishes 0 from 0.00. Avoid an unbounded “strip while divisible” loop or a valuation of zero with no defined endpoint. This encoding rule is compatible with the owner's prohibition on zero shortcuts. Changing the set of accepted results remains a separate N8 decision.

**Counterexamples and qualifications.**

- An old call to digits() for 1.20 returns 120. Returning 12 would break callers. A new value M at 18 places expands to M × 10¹⁸, beyond i64. No single i64 accessor can promise all expanded coefficients. Define reduced access, written access and fallible legacy export separately. Do not silently repurpose the current method.
- A compact computation using s instead of p for exact multiply would wrongly accept (0,18) × (0,1). Written places add to 19, so even 1b must refuse. Conversely, M + 0.0 would become a success. Previously authored formulas that depended on a refusal could change their outcome or first error on reopen, without any new literal in the file. Version arithmetic semantics separately from storage.
- Current bounds cannot simply be copied. M at 18 retained places multiplied by itself has a literal expanded coefficient M² × 10³⁶, up to 72 digits. Work with c and s, carry p separately, and check the requested result. Even for a successful sum M at 18 places plus 0 at 18 places, testing the expanded coefficient against M before reducing would give the old, wrong-for-1b refusal.
- The existing “stop when scaling would overflow” proof for division needs revision. Divide M by 0.1 to 18 places and compare with M by 1 to 18 places. One exceeds the integral range and the other fits 1b. More sharply, 10¹⁷ divided by 0.200000000000000001 to 18 places has an unscaled numerator of 10⁵³ after aligning powers. A 128-bit numerator alone cannot support that direct formula. Use a bounded quotient/remainder algorithm or prove an early refusal. The mathematical denominator for decimal division with negative scale adjustment is at most M × 10¹⁸. That bound on loss is distinct from a bound on the scaled numerator.

**Correction to lines 139–141.** A later 1b is not automatically transparent to a wide intermediate. The raw product example above breaks an expanded 36-digit representation. A future intermediate could carry the reduced product c₁c₂, its fractional count s₁+s₂ and written p₁+p₂, with separate treatment for aligned sums. Keep its internal encoding private and do not promise an expanded i128 coefficient for future 1b inputs.

### 2. Alternative 3 fits in 128 bits only with a specified operation set

**True with the following contract.** The 37-digit statements at lines 60, 71 and 135 are loose and conflict with the stated 36-digit range. The sharp maximum is exactly 36 digits.

For an addition or subtraction let P be the greater place count. At least one operand has multiplier 1. Even with opposite signs for subtraction, the result magnitude is at most

M × 10¹⁸ + M = (10¹⁸ − 1)(10¹⁸ + 1) = 10³⁶ − 1.

Equality occurs for (M,0) + (M,18). Exact multiplication gives at most M² < 10³⁶ and 36 places. Both fit a signed i128. These are bounds for one operation on two current inputs. They do not mean every possible wide pair is reachable.

| Offered step | Safe method and limit |
|---|---|
| Exact add, subtract, multiply of two current Decimals | Above bounds. No decimal-range refusal at the wide step |
| Narrow at unchanged places | Check both ordinary N8 limits. Never strip zeros to force success |
| Explicit target q from 0 to 18, q greater than p | Before scaling test absolute digits ≤ floor(M / 10^(q−p)). Otherwise refuse. On success the product fits M |
| Explicit target q less than p | Divide by D = 10^(p−q) ≤ 10³⁶. Use signed quotient and remainder, test the direction and half away from zero, then check the rounded coefficient. Twice the absolute remainder fits i128 |
| Loss | With truncation remainder r and rounding increment k in {−1,0,1}, loss is (kD−r)/D in target steps. Reduce it. Exact zero is 0/1. Retain the requested cause where a rounding occurs |

**Overflow example.** (M,0) × (M,0) gives M², which fits in i128. Asking to express that at 18 places naively forms M² × 10¹⁸, almost 10⁵⁴. It must yield decimal_range through the precheck, never working_fault. A decrease in places can also carry into refusal. For instance (M,0) + (5,1) rounded to zero places nearest gives 10¹⁸. Down gives M and loss −1/2.

**Do not allow even one arbitrary wide operand.** The table’s “if two wide results are never combined” is insufficient. Multiplying M² by the ordinary Decimal M yields about 10⁵⁴. Even adding ordinary M to a wide (1,36) requires M × 10³⁶ + 1. The latter wide input is reachable as (1,18) squared. Do not promise wide-to-wide arithmetic, wide-to-narrow mixed arithmetic, general comparisons by naive cross-scaling, division, conversion to ratios or geometry, or a publicly constructible arbitrary wide pair under this proof.

**Define exactness at the boundary.** Narrowing without a target must preserve identity or refuse. Explicitly requesting fewer places is a distinct Dec 5 operation, even if only zeros go away. Do not manufacture a loss event for exact increases in places. Never fuse existing exact formula nodes. (M × 10) ÷ 10 refuses at the first step in the current formula contract. A future chain mode would have to define intermediate types, loss ordering, permitted branches, budgets, first refusal, cache keys and a version. The proposed wide result alone cannot run this chain.

### 3. No current brief requires a saved Decimal with more than 18 meaningful coefficient digits

**Supported in the reviewed material, with limited scope.** No proof of future demand or its absence. A 19-digit identifier, integer, ratio denominator or exact loss component is not a 19-digit Decimal requirement. Neither a separate power nor a label can create additional significant coefficient digits. A requirement to preserve 123456789012.12345678 exactly as a decimal would defeat 1b and would be new evidence for 2. Comparing with binary64 precision is not an adequate product requirement.

| Source checked | What matters |
|---|---|
| Numbers brief §§3.1, 3.5, Dec 1–7, Rat 7 and guide N2–N4, N8 | Limits, exact ratio conversion and exact losses. Only a double can currently yield a mark |
| Document decisions 19c, 20, 28d, 29, 30, 41 and Val 5–6, 10–13 | Decision 20 is ruled. The Val 10 text even specifies refusal for the 19-digit whole 2⁶³−1 converted to Decimal. A 19-digit ratio denominator can generate an 18-place coefficient of one. Significant figures are metadata. The supplied ruling sheet does not mark 19c and 29 individually ruled. Treat the separate power and its arithmetic as design dependencies pending confirmation |
| Record Sea 1–3 | Signed 64-bit whole items and one canonical spelling. Decimal currently specified as a two-whole group. A brief is not a tested persistence round trip |
| Door Cli 4–5 and Xht 17 | Canonical command integers and point-form export have different spelling requirements. Both must preserve the intended places. Check lengths, refusal names, round trips and version negotiation |
| Script Host decision 5 and numerical boundary | The proposed script boundary uses Door spelling without a double. Host bindings must parse wide integer strings exactly, account for conversion cost and negotiate capability before editing |
| Shape Work, Placement Work and Text Seam | Found no Decimal demand above 18 digits. Historical decimal approximations, positions and layout counts do not establish one |
| Cross-brief ruling sheet question 12 | The published additions list names other items. It supports waiting for a first consumer. It is not blanket authorization for new wide operations |
| Earlier Package brief | No larger decimal contract found. Not verified as current |

I used the available Rebuild brief snapshots and ruling sheets, not a live checkout. I did not verify future importer demands, private extension schemas, every plan, performance or a live serializer. The current 16-byte observation is platform specific. An ordinary i128 plus a place field may take 32 bytes on a 16-aligned target, but neither that layout nor the alignment is a format guarantee.

## Is the argument against packed 128-bit storage fair?

**The storage fits. Several cost claims are too strong. The strongest objection is widening the arithmetic and loss contracts together.**

- 36 digits need 120 magnitude bits. Sign plus six place bits totals 127. Require a unique zero sign, magnitude less than 10³⁶, places at most 36 and a defined spare bit. Checking the spare bit alone accepts invalid values. Define endian order and signed interpretation. A layout using two u64 limbs can avoid mandatory 16-byte alignment, subject to target verification.
- A full product can need 240 magnitude bits. Exact multiplication with a bounded 36-digit output can first reject a place sum above 36, then use checked i128 multiplication and compare with 10³⁶−1. Overflow here proves a range refusal. No full 256-bit product is needed for this operation. Exact addition with a large gap can often precheck too. If the larger scaled magnitude is above twice the coefficient limit, the other side cannot rescue it.
- Rounded multiply is different. (1,36) × (1,36) rounded to zero places nearest gives zero and exact loss −1/10⁷². It cannot be reduced further. Even a target of 18 places leaves denominator 10⁵⁴. A mark is forbidden by current N3. A factored decimal denominator, a bounded sequence of digits or two limbs can express this exactly, but changes the public loss contract. For example rounding upward gives numerator 10⁷²−1, so changing only the denominator is inadequate. Chunked products and long division avoid a native 256-bit dependency but still require new proofs and an explicit N2 interpretation. General division can combine a 36-digit numerator with a scale increase of 72 places, so even a naive 256-bit scaled numerator is insufficient.
- Sea 1’s existing whole primitive can store a packed pair as two defined 64-bit bit patterns, or store two signed base-10¹⁸ coefficient limbs plus places. No new primitive tag is inherently needed. Sea 3’s decimal semantics still change. Use a distinct version or discriminant to prevent an old reader from silently decoding a plausible pair as old digits and places. The same issue applies to 1b. Its two counts could share one existing whole such as s + 19p, but a value that fits the old syntax must never be ambiguously decoded. Keep a single canonical spelling per version. Preserve historical seals over original bytes.
- The comparison's claim that every edge case changes is too broad. All old ordinary successes with unchanged operations can remain successes. Some previous refusals become values. In particular a 36-place coefficient at (1,36) cannot become today’s Ratio because its denominator is 10³⁶. An old Decimal-to-whole conversion that always fit upon rounding now needs an integer range check.
- 1a’s canonical exponent and Document’s authored power need not be duplicates. One can be a private encoding detail while the other is visible notation. Combining them destructively would lose provenance. A free exponent still brings cost and currently lacks a demonstrated need.

## A fourth route and a decision

**Compare an explicit add-to-places and subtract-to-places operation before exposing a general wide type.** Existing multiply_to_places already supplies the product path. A single explicitly requested operation aligns the exact sum or difference, then applies one requested scale with named rounding when required. No general wide value crosses a layer. This gives the same answer as immediately narrowing a one-use wide result and avoids adding a new long-lived type. It cannot preserve a wide authored result, share one exact result across several target scales or run an exact chain. If those are actual needs, prefer a private or opaque 3 with the bounds above. A display-only request for more zeros may instead belong to explicit formatting while preserving the stored pair and rules for authored equality.

**Correction to earlier advice.** The unused space of a measured 16-byte object does not imply cheap wider arithmetic. Changing storage does not require widening the contract, and widening a temporary does not repair the saved-value limit. Claims about “most common” refusals, speed or memory savings have no workload evidence. Measure before selecting a layout. No Job 2 implementation was made.

### Questions for the owner

1. Must M.0 be preserved as an authored value, only displayed, or accepted solely within a new explicitly rounded calculation? My recommendation is to keep N8 for existing formulas and investigate 1b only for a demonstrated authored need.
2. Should a later formula be allowed to cross an intermediate refusal? Default to no. Introduce an explicit operation with its own semantics for any exception.
3. Does a caller need to retain and reuse a wide result? Default to a direct operation if a real request needs one target. Choose 3 only when retention or reuse earns the type.
4. Is there a concrete saved 19-plus-digit coefficient that must round-trip with independent precision? If yes, compare a separate versioned type with 2 and require a complete loss and conversion design first.
5. May old documents ever recalculate under new rules without an explicit migration? Recommend no. Preserve old arithmetic, original seal bytes and refusal semantics. If editing requires unsupported rules, expose that limitation through Door before commitment.
