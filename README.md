# PhiSemantics | Operation LOGOS

Meaning-aware computation from software to silicon. An MIT-licensed research project, not a claim of novel hardware, general intelligence, or performance superiority.

## R0.1: Semantic Atom

The same byte 0x41 can represent ASCII A, unsigned integer 65, or grayscale intensity 65. A raw atom has no declared meaning. A typed atom has a caller-declared interpretation with structural validation. Unknown or incompatible interpretations cannot silently enter typed operations.

The Rust library is dependency-free, no_std, allocation-free and forbids unsafe code. It includes a bounded atom, explicit reinterpretation witness, checked unsigned addition, and canonical four-byte wire codec. No external services are required.

```sh
cargo test --offline --locked
cargo run --offline --locked --example meaning
```

Wire v1: magic D9, version 01, kind (00 unknown, 01 unsigned, 02 ASCII, 03 Gray8), one payload byte. Exact length is mandatory. ASCII accepts 0–127 including controls. Gray8 maps to three equal RGB channels, not calibrated perceptual luminance. Unknown tags and versions are rejected.

A structurally valid tag does not prove meaning, source identity, data integrity, authorization or truth. The witness records before/after values only; it does not authenticate provenance. The wire has no signature or checksum, and valid tag changes are not detectable by structural checks alone. No capability or authority is granted.

## Research plan

See [Operation LOGOS](docs/LOGOS.md) for scope, ecosystem boundaries and comparative benchmarks. R0.1 is an intentionally small prototype. No upstream integrations, hardware execution or performance advantage are claimed.

## R0.2: Semantic Registry

Five immutable built-in schema keys (metre, centimetre, millimetre, second, millisecond), each revision 1. Quantities are signed integer counts. Equality uses exact dimensional comparison; addition requires identical schema keys; explicit conversion refuses rounding, overflow and incompatible dimensions. The original Atom wire remains unchanged.

```sh
cargo run --offline --locked --example registry
```

See [registry contract](docs/REGISTRY_R02.md). Built-in keys are local experimental identifiers; labels are not evidence of physical measurements or authorization.

## R0.3: Relational Architecture

A bounded, append-only quantity graph with immutable graph-local object IDs,
typed directed conversion edges, symmetric equivalence/difference claims, and
opaque evidence references. Model-computed equality stays separate from claims.
Opposing or refuted same-dimension claims remain visible. Explicit conversion
paths are checked edge by edge and end to end. No graph search or implicit inference.

```sh
cargo run --offline --locked --example relations
```

See [relational contract](docs/RELATIONS_R03.md). IDs are stable only within a graph lifetime;
there is no durable storage, authenticated evidence, cross-graph identity, or VM.

## R0.4: Semantic Virtual Machine

An eight-register typed interpreter with eleven instructions, bounded straight-line
programs and explicit fuel. All graph and register writes are staged; only a
successful final HALT commits the snapshot. The interpreter delegates quantity
and relation checks to R0.2/R0.3. No native code, bytecode loader, host calls or
external effects are supported.

```sh
cargo run --offline --locked --example vm
```

See [VM contract](docs/VM_R04.md). In-memory transactional execution is not
crash-safe persistence, an authenticated receipt, or an authorization system.

## R0.5: Vibe Intent Bridge (bounded identity subset)

Parses Vibe's native contract v1 numeric identity projection, binds explicit
registered units to finite exactly representable integer f64 inputs, lowers
to VM literals, independently checks candidate instructions and verifies
actual output values and schema keys in declared output order. Rejects other
types, fractions, negative zero, nonfinite values and out-of-domain numbers.

```sh
cargo run --offline --locked --example intent
```

See [intent bridge contract](docs/INTENT_R05.md). CI additionally exports the
fixture using a pinned Vibe checkout and checks its native artifact. This
does not establish arbitrary source semantics, authentication, full f64
identity, PhiThon integration or action authority.

## R0.6: Living Information

Independent bounded F31 affine relation codec and executor. A pinned
PhiGenesis/PhiMemory9 CI witness learns and composes synthetic relations,
persists through the actual MemoryEngine API, recovers in a separate process
and compares Rust execution to an independent finite oracle. See
[contract and boundaries](docs/LIVING_R06.md). Not general learning, production
memory integration or authenticated provenance.

```sh
cargo run --offline --locked --example living
```
