# LOGOS R0.3 — bounded relational contract

Additive no_std, allocation-free, unsafe-free experiment. R0.1 and R0.2
APIs and wire formats are unchanged.

## Identity and admission

A nonzero caller-supplied scope identifies the graph locally. Each immutable
quantity has a nonzero caller-supplied object ID. There are no updates, deletion,
ID reuse or implicit identity merges. Equal quantities do not imply identical
objects. Graphs can be cloned and caller scopes can collide; IDs are not
authenticated or globally unique. No persistence or serialized graph protocol
is supplied. A future storage adapter must establish namespace and durability.

Maximum 32 objects, 64 relations, 16 edges per explicit path. Fixed arrays and
linear bounded scans. Each relation has a nonzero unique graph-local ID,
two distinct existing endpoints, a kind and a nonzero opaque evidence reference.
No reference resolves evidence bytes or validates a real source. Duplicate
assertions with the same kind, endpoints and evidence are refused; claims
normalize endpoint order, conversions remain directed. Distinct references
do not prove source independence. Failed admissions leave graph state unchanged.

## Relation types

- ClaimsEquivalent and ClaimsDifferent: caller assertions about quantities
  in the same dimension, admitted even when inconsistent with the model.
- ExactConversion: source must convert exactly to the target schema and
  produce its full target value. Direction matters; no implicit reciprocal edge.

Assessment computes exact quantity equivalence independently and counts direct
claims and conversions for the unordered pair. Opposing claims are flagged;
claims inconsistent with the model are flagged separately. Neither a count
nor a conversion verifies real-world measurements. Incompatible dimensions
are rejected rather than interpreted as unequal. No majority rule, transitive
claim inference, implicit resolution, or conversion edge creation.

## Composition

An explicit list of 1–16 conversion edge IDs is checked for adjacency, type,
existing endpoints and exact conversion at every step. The endpoint is checked
again against a direct conversion from the original value. Repeated edges
and cycles are permitted within the bound. The structural witness includes
scope, endpoint objects and ordered edge IDs; individual evidence references
remain in the graph. No execution authority, durable receipt or cryptographic
authentication is implied. Failure leaves the graph unchanged.

## Gates

Preserve all 18 prior test functions; nine new tests cover identity,
scope and no overwrite, conflicting/refuted claims, no voting, conversion
composition, mismatch and incompatible dimensions, duplicate/dangling IDs,
invalid paths, capacities and bounded cycles. Run all tests and three demos
under pinned Rust 1.85 Linux and Windows CI. No integrations, benchmark,
general graph reasoner, or hardware behavior are claimed.
