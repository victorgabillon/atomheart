# Native Rust Atomheart

`rust/` contains independent immutable integer-reduction, single-pile Nim and
Morpion 5T/5D games. It uses no
Python, chess backend, neural library or search implementation. Rust 1.99+ is
required. Native 0.1.0 is unpublished; Python 0.3.2 and its installation remain
unchanged. The library import is `atomheart`, package `algorhino-atomheart`.

For this first local milestone, keep compatible Valanga and Atomheart checkouts
as siblings. The native manifest uses a versioned path to `../../valanga/rust`.

```bash
cargo test --manifest-path rust/Cargo.toml --offline
cargo clippy --manifest-path rust/Cargo.toml --offline --all-targets -- -D warnings
cargo fmt --manifest-path rust/Cargo.toml --check
```

Normal dependencies contain only Valanga. `serde_json` is a development dependency
for the shared fixture; offline tests require its locked dependencies in Cargo's
cache. No tool downloads are initiated by these commands. With a compatible
prepared Python environment, the other fixture adapter is:

```bash
python -m pytest -q -x --no-cov tests/games/integer_reduction/test_bilingual_fixture.py
```

See [rules and the support inventory](../specs/integer-reduction-v1.md). Native
Chess and reversible dynamics remain future work. Anemone's
`first_search` example demonstrates this game through native search, including the
two actions from 2 sharing one successor.

Nim supports both players with side-qualified identities and taking 1–3 stones.
See [Nim rules and the shared oracle fixture](../specs/nim-v1.md). Run
`cargo test --manifest-path rust/Cargo.toml --offline --test nim` for its focused
rule checks; Anemone supplies the two-player search example.

All three game families implement the optional Valanga `StateCodec` with explicit,
versioned, little-endian encodings. Nim includes side to move; malformed lengths,
unknown player tags and invalid integer states are rejected. Anemone owns graph
recovery and validates these encodings against identities, actions and transitions.

## Native Morpion

```rust
use atomheart::morpion::{State, Variant};

let parent = State::initial(Variant::Touching5T);
assert_eq!(parent.points().len(), 36);
assert_eq!(parent.legal_actions().len(), 28);
let child = parent.play(parent.legal_actions()[0]).unwrap();
assert_eq!(child.move_count(), 1);
assert_eq!(parent.move_count(), 0);
```

Actions use numeric `(direction, x, y, missing_index)` order. `State::play` maintains
a complete inventory incrementally; `reference_actions` and `play_reference` retain
the slow independent implementation. `Morpion::default()` integrates raw actions
and raw coordinates through Valanga. Explicit `CoordinateMode::Canonical` normalizes
successors under rooted D4; `ActionMode::Representatives` separately opts into orbit
reduction. Canonical merging requires a symmetry-invariant evaluation profile.

For canonical search, retain or recompute `transition_with_witness` when replaying
actions: an action belongs to its parent's coordinate frame. The resulting
`to_child` symmetry and its inverse transport subsequent actions correctly.
Read [the geometry, ordering and recovery contract](../specs/morpion-v1.md).

```bash
cargo +1.99.0 test --manifest-path rust/Cargo.toml --offline --test morpion --test morpion_fixtures
python -m pytest -q -x --no-cov tests/morpion/test_native_morpion.py
```

The Python adapter compares actual rules and historical checkpoint replay with
an independent whole-line oracle. Rust consumes the same fixture and also checks
incremental/reference equivalence, all-parent coordinate witnesses and terminal
trajectories. Anemone supplies `cargo +1.99.0 run --manifest-path rust/Cargo.toml
--offline --example morpion_search` from its sibling checkout.
