# LOGOS R0.2 — semantic registry contract

An additive, dependency-free no_std experiment. R0.1 atoms and wire remain unchanged.

| Local ID | Revision | Symbol | Dimension | Base scale |
|---|---|---|---|---|
| 1 | 1 | m | length | 1000 |
| 2 | 1 | cm | length | 10 |
| 3 | 1 | mm | length | 1 |
| 4 | 1 | s | duration | 1000 |
| 5 | 1 | ms | duration | 1 |

Base units are millimetres and milliseconds respectively. Negative counts are permitted as signed differences; this model has no absolute position or timestamp semantics. No fractional counts, offset units, compound dimensions, custom schemas, or dynamic registration. Each exact ID/revision binds one immutable definition. Unknown IDs and revisions are rejected, not guessed. Future revisions must not silently replace existing definitions; migration is explicit and requires its own contract. IDs are scoped to this experimental registry, not globally unique.

Structural equality compares schema and value; semantic equivalence compares exact scaled values within the same dimension using i128. The largest intermediate is bounded by 1000 times the magnitude of i64::MIN. Conversion must be exactly divisible and fit i64. Addition requires the same key; cross-unit addition needs explicit conversion. Conversion witnesses are in-memory before/after values, not authenticated evidence or a persistent ledger.

Wire v1 is exactly 14 bytes: DA, 01, big-endian u16 schema ID, big-endian u16 revision, big-endian signed i64 count. There is no checksum, namespace envelope, signature or authorization. Valid relabeling is not detectable; callers must establish provenance independently. Decoding is structural admission only.

Test gates: original atom regressions; key uniqueness, revision rejection, equality vs representation, mixed-dimension refusal, exact conversion and overflow, 50,025 schema-pair/value cases, canonical signed codec and malformed input. Run cargo test --offline --locked and the registry example on Linux and Windows. No benchmark or external integration claims.
