# Native Rust Atomheart

`rust/` contains the independent immutable integer-reduction and single-pile Nim games. It uses no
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
Morpion, Chess and reversible dynamics are deliberately absent. Anemone's
`first_search` example demonstrates this game through native search, including the
two actions from 2 sharing one successor.

Nim supports both players with side-qualified identities and taking 1–3 stones.
See [Nim rules and the shared oracle fixture](../specs/nim-v1.md). Run
`cargo test --manifest-path rust/Cargo.toml --offline --test nim` for its focused
rule checks; Anemone supplies the two-player search example.

Both reference games implement the optional Valanga `StateCodec` with explicit,
versioned, little-endian encodings. Nim includes side to move; malformed lengths,
unknown player tags and invalid integer states are rejected. Anemone owns graph
recovery and validates these encodings against identities, actions and transitions.
