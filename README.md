# Atomheart

Game environments and Valanga adapters for Morpion Solitaire, chess and small
reference games: Nim, integer reduction and checkers. Atomheart supplies legal
actions and state transitions so you can build a player or experiment with search
without reimplementing the game rules. The base installation supports Morpion;
chess backends are optional.

[First legal move](#quick-start) ·
[Development documentation](https://atomheart.readthedocs.io/en/latest/) ·
[PyPI](https://pypi.org/project/atomheart/) ·
[Build and contribute](https://github.com/victorgabillon/atomheart/blob/main/docs/README.md)

[![PyPI](https://img.shields.io/pypi/v/atomheart)](https://pypi.org/project/atomheart/)
[![CI](https://github.com/victorgabillon/atomheart/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/victorgabillon/atomheart/actions/workflows/ci.yaml?query=branch%3Amain)
[![Documentation: latest](https://img.shields.io/badge/docs-latest-blue)](https://atomheart.readthedocs.io/en/latest/)
[![Python compatibility](https://img.shields.io/badge/Python-3.14%2B-blue)](https://pypi.org/project/atomheart/)

## Installation

Requires **Python 3.14+** and **Valanga 0.3.0**. Install and import `atomheart`.

```bash
python -m pip install atomheart
```

## Quick Start

Create a Morpion 5T position with the base installation.

```python
from atomheart.games.morpion import MorpionDynamics, Variant, initial_state

dynamics = MorpionDynamics()
position = initial_state(Variant.TOUCHING_5T)
actions = dynamics.legal_actions(position).get_all()
transition = dynamics.step(position, actions[0])
assert position.moves == 0
assert transition.next_state.moves == 1
```

`legal_actions` returns one representative per rooted symmetry orbit;
`all_legal_actions` returns the full raw action set. Use `step` for transition
metadata, including terminality, and `next_state` for a validated successor
without enumerating its successors.

### Optional chess backends

Choose a chess extra only if you need that backend:

```bash
python -m pip install 'atomheart[chess]'       # Python backend
python -m pip install 'atomheart[chess-rust]'  # Rust backend
# 'atomheart[all]' also installs both optional backends.
```

The Rust binding may require a native source build on Python 3.14. Check wheels
for your platform first; the recorded Linux source-build acceptance is not a
cross-platform wheel guarantee.

With the `chess` extra, play an opening move using the Python backend.

```python
from atomheart.games.chess.board import create_board

board = create_board()
board.play_move_key(board.get_move_key_from_uci("e2e4"))
```

For the Rust backend, install the `chess-rust` extra and pass
`use_rust_boards=True` to `create_board`.

## Games and integration

Morpion supports both touching (5T) and disjoint (5D) variants, including rooted
symmetry handling and checkpoint replay. Chess provides move generation, FEN,
board modification tracking and Python/Rust backends. Nim, integer reduction and
checkers provide smaller reference environments; their implemented rules define
the supported variants.

## Related projects

[Valanga](https://github.com/victorgabillon/valanga) defines game protocols.
[Anemone](https://github.com/victorgabillon/anemone) implements tree search.
[Chipiron](https://github.com/victorgabillon/chipiron) combines game environments,
search and learning. See [agent guidance](https://github.com/victorgabillon/atomheart/blob/main/AGENTS.md) for the tests that
protect the game rules and checkpoint formats.

## Release notes

See [GitHub Releases](https://github.com/victorgabillon/atomheart/releases) for
published versions. The following notes retain the 0.3.x compatibility context.

### Release 0.3.2

Morpion checkpoint replay now shares move legality and successor construction
with search, avoiding intermediate terminality calculations during replay.
Full search transitions, final terminality checks, canonical checkpoint bytes
and reconstructed states are preserved for both 5T and 5D.

The Python chess board also passes `promoted` by keyword, preserving compatibility
with both `chess==1.11.2` and `chess==2.0.0`.

See [PR #8](https://github.com/victorgabillon/atomheart/pull/8) for regression
coverage and the paired export/recalculation measurements. Those measurements
do not establish a complete-activation or whole-run speedup.

### Release 0.3.1

Morpion candidate occupancy now stops after the second missing point. Ordered
legal actions, symmetry orbits, terminality, successors, and the Valanga 0.3.0
dependency remain unchanged.

### Release 0.3.0

This release requires Python 3.14 and the published `valanga==0.3.0`. It preserves
the validated Morpion rules, canonical identities, checkpoints, and core game
behavior, with precise generic state and undo-token contracts. The base package
remains installable without either optional chess backend.


## Python 3.14 development

Use a compatible existing Python 3.14 development environment where possible.
The [Tox configuration](https://github.com/victorgabillon/atomheart/blob/main/pyproject.toml) defines the same four environments used
by [CI](https://github.com/victorgabillon/atomheart/blob/main/.github/workflows/ci.yaml):

```bash
tox -e py314     # tests, including both optional chess backends
tox -e lint      # Ruff and Pylint
tox -e typecheck # mypy and Pyright
tox -e build    # wheel and source distribution
```

Tox may install dependencies and build the package. Inspect the declared extras
and local wheel availability before creating environments or invoking the chess
suite; the native Rust backend is required for that suite.

Core annotations use Python 3.14 deferred evaluation with runtime imports needed
by `typing.get_type_hints`. The lazy chess/Rust factories retain string
annotations so optional native types need not be imported. For these factories,
`annotationlib.get_annotations(..., format=annotationlib.Format.STRING)` can
inspect annotations without loading the optional backend.

The acting-role state classes retain their type-checking-only protocol bases to
preserve slotted dataclass layout. Morpion rules, canonical move identities,
checkpoint payloads and stable hashing are unchanged.

Tests, lint and type checking use the published Valanga version specified in
[pyproject.toml](https://github.com/victorgabillon/atomheart/blob/main/pyproject.toml). The complete chess suite exercises the
compiled binding. Check wheel availability for the selected Python version,
platform and binding release before planning a source build.

## Independent native Rust

The `rust/` crate is an unpublished native 0.1.0 implementation requiring Rust
1.99+, independent of Python and neural libraries. Python packaging is unchanged.
See [native Rust setup and supported scope](docs/native_rust.md) for sibling-checkout
build instructions, focused checks and the shared behavioral specification.
It now includes immutable Morpion 5T/5D, rooted symmetry witnesses and incremental
legal actions alongside integer reduction and Nim. See the
[Morpion contract and independent conformance counts](specs/morpion-v1.md).
