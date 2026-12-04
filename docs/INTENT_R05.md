# LOGOS R0.5 — Vibe intent bridge

Vibe pin: https://github.com/MichaelWave369/Vibe/tree/b5a0829b5eb13f342be4c8bfeb4d72213831c237
Source contracts: vibe/native_contract.py, native/verifier/src/lib.rs,
vibe/generator_rust.py at that revision. No upstream modifications or copied
implementation; the adapter implements the published projection format.

Accept ASCII LF canonical header, function, identity goal, 1–8 unique
number inputs and matching unique number outputs in declared order, max
4096 bytes and 128-character identifiers. This is a strict subset of Vibe
native contract v1. Other types/goals and malformed fields are refused.
Explicit named caller bindings supply registered schema keys and finite
f64 values in the inclusive range ±2^53. Conversion to i64 and back must
preserve bits exactly, so fractions, negative zero, nonfinite and larger
numbers are refused. This checks the supplied f64, not any original decimal
before rounding. No Vibe unit semantics are inferred; a different caller
binding yields a different semantic plan. Labels and projections are not
authenticated.

Lower one literal into each input-order register then HALT. Independent
candidate inspection requires exact instructions, key, value and destination;
no substitutions, extra operations or alternate equivalent programs.
Execute on a fresh graph and verify each returned quantity against the named
binding and bit-exact numeric value, in output declaration order. No host
effects, external state or authority. Fuel failure yields no result.
No general intent compilation, strings, booleans, borrowed references,
full IEEE-754 support, or PhiThon integration. The supplied projection
does not prove its source or Vibe bridge score.

CI: retain all 36 prior tests and four demos, add nine tests and intent demo.
Separate Ubuntu witness checks out the exact Vibe pin with read-only access,
uses the real exporter and compiler on the fixture, compares projection bytes,
runs upstream independent artifact checker, then executes the projection on
PhiSemantics VM. Also compile and run the Vibe Rust identity witness and
compare its output numerics to VM demo. No credentials or upstream writes.
No claim beyond this fixture and bounded contract tests.
