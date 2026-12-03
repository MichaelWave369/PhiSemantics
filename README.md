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

See [Operation LOGOS](docs/LOGOS.md) for scope, ecosystem boundaries and comparative benchmarks. R0.1 is an intentionally small prototype. No upstream integrations, VM, schema registry, hardware execution or performance advantage are claimed.
