# Native Rust Atomheart

`rust/` contains the independent immutable integer-reduction game. It uses no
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
Morpion, Chess, Nim and reversible dynamics are deliberately absent. Anemone's
`first_search` example demonstrates this game through native search, including the
two actions from 2 sharing one successor.
