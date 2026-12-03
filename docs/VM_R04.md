# LOGOS R0.4 — semantic virtual machine contract

An additive no_std, allocation-free, unsafe-free reference interpreter.
Prior APIs, wire formats and regression gates remain intact.

## Execution model

Eight registers hold empty, Quantity, Boolean or Path values. Registers and the
R0.3 graph persist across successful runs; there is no reset between calls.
Instructions are Rust enum values borrowed from the caller, not a wire ISA.
A program contains 1–64 instructions, exactly one HALT and HALT must be last.
No branches, loops, recursion, host calls, native instructions or user scripts.
COMPOSE delegates to the existing bounded 16-edge graph contract.
Each attempted instruction costs one fuel unit, including HALT and failed
dispatch. Fuel is an instruction counter, not a calibrated time or CPU limit.
Preflight failures have no pc and zero spent; exhaustion identifies the
next unattempted instruction. Dispatch failures identify the failing zero-based
pc and count it. All graph/register changes occur on a private clone and commit
only after successful HALT. Faults discard the clone; this is not crash recovery.

## Instructions

| Instruction | Meaning |
|---|---|
| LITERAL | Validate explicit schema and signed quantity |
| LOAD | Copy quantity from immutable object ID |
| STORE | Append new object from a quantity register |
| CONVERT | Perform exact explicit schema conversion |
| ADD | Checked same-schema addition |
| EQUIV | Compute exact dimensional equivalence |
| RELATE | Admit R0.3 checked conversion or explicit assertion |
| VERIFY | Return computed equivalence AND no refuted direct claim |
| COMPOSE | Return a structural path witness from explicit directed edges |
| ASSERT | Require Boolean true, not merely a nonzero quantity |
| HALT | End and commit the successful run |

VERIFY is a narrow local policy, not proof of truth, evidence authentication
or positive evidence requirement. Equivalent quantities with no claims pass.
False or conflicting claims may be stored explicitly; a subsequent ASSERT on
VERIFY false rejects the staged run. COMPOSE returns a Path rather than an
implicitly coercible quantity. Register aliasing is permitted; source values
are read before destination overwrite. STORE and RELATE retain immutable
graph identity and evidence rules. A successful receipt reports spent
instructions and graph counts; it has no signature, replay protection or authority.

## Acceptance

Retain all 27 previous tests and examples. Nine new VM tests cover deterministic
replay, typed arithmetic, equivalence, path composition, assertion rollback,
invalid register/type/dimension, overflow/inexact conversion, fuel/shape limits,
graph rejection, and committed register continuity. Run the four demos and
all tests on Linux and Windows under Rust 1.85. No compiler integration,
hardware acceleration, bytecode encoding or benchmark advantage is claimed.
