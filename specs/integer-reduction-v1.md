# Integer reduction v1

Atomheart owns rules and the [shared fixture](fixtures/integer-reduction-v1.json).
The underlying vocabulary belongs to
[Valanga](https://github.com/victorgabillon/valanga/blob/main/specs/game-core-v1.md).

The shared domain is integers `1..=u64::MAX`. Python additionally supports arbitrary
precision integers; Rust 0.1 does not claim that extension. State 1 is terminal
success (`reached_one`, no role winner). Otherwise `dec1` is legal; `half` follows
it only for even states. These are distinct actions even at 2, where both produce
1. Successors are immutable and identity is the integer itself. Invalid states or
illegal actions are rejected. Enum actions make unknown action strings a parsing
concern outside the native transition API.

| Feature | Python | Rust 0.1 |
|---|---|---|
| Integer rules, ordered actions, identity, terminality | Supported | Supported in shared domain |
| Reversible integer dynamics | Supported | Immutable transitions only |
| Arbitrary precision states | Supported | Unsupported |
| Nim and Morpion | Supported | Supported in their declared shared domains |
| Chess and Checkers | Supported (Chess optional) | Not implemented in the independent native game crate |
| Historical checkpoint formats | Existing game-specific capabilities | Unsupported |

For a rule change, review `src/atomheart/games/integer_reduction/`,
`rust/src/integer_reduction.rs`, this document and the fixture together. Both
`tests/games/integer_reduction/test_bilingual_fixture.py` and
`rust/tests/conformance.rs` consume that one fixture. Native boundary/refusal tests
remain native; Python's broader type and action-name tests remain Python-specific.
Anemone owns search edge-count/transposition tests, so game rules are not repeated
in its specification.

The authoritative maintained support inventory is [capabilities.json](capabilities.json).
See [contributor guidance](../CONTRIBUTING.md) for paired checks and source/dependency
evidence boundaries.
