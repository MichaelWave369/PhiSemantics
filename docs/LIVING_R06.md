# LOGOS R0.6 — living information witness

Pinned upstream references:
- PhiGenesis 8f53e37389cd82c50fff6378840dff06a130d379, experiments/phi_genesis_007.py
- PhiMemory9 d6e5ab1bead458d9af37636d2e81782bf4314276, src/phimemory9/core.py

Native PhiGenesis infer/program functions learn and compose invertible affine
maps over F31. Rust independently reconstructs the unique map from two distinct
anchors by searching all 930 possible invertible affine maps. Canonical 8-byte
wire: DB, version 1, a, b, x0, y0, x1, y1; ascending distinct x values, all
coefficients and coordinates in 0..30, a nonzero. Reject malformed or inconsistent
relations. An alternative internally consistent packet is not authenticated.
The separate affine executor is not a new quantity VM instruction or generic
knowledge representation. Domain and model family are predefined.

CI witness uses 9 seeded synthetic worlds, 3 learned primitives per world and
9-step composed relations. It writes the canonical packet hex and pinned
source pointer through actual MemoryEngine enter, closes the database, starts
a separate Python process, checks active status, source pointer, fingerprint,
external expected digest and ENTER/BIRTH lifecycle before retrieving the packet.
The oracle independently applies original world maps sequentially; Rust
executes all 31 points per restored relation (261 held-out points across 9).
Each modified slope must be refused; retired records and altered stored content
are separate negative controls. The external manifest is trusted fixture data,
not authenticated evidence. Store access is a disposable synthetic base
MemoryEngine exercise, not the production LivingStore consent/withdrawal layer.
No existing DB, store migration, source changes, external actions or authority.
No claim of crash recovery, generalized learning or novel algebra.

Nine additional Rust tests: domain, canonical order, ambiguity, wire, tampering,
930-map roundtrip with 28,830 evaluations, composition and consistent relabeling.
All prior regressions and pinned Vibe witness remain required.
