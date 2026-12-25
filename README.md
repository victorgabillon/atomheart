# atomheart

[Documentation](index.rst) · [Build and contribute](docs/README.md)

Game environments and Valanga adapters for Morpion Solitaire, chess and small
reference games (Nim, integer reduction and checkers). The base installation
supports Morpion. Chess backends are optional.

## Release 0.3.2

Morpion checkpoint replay now shares move legality and successor construction
with search, avoiding intermediate terminality calculations during replay.
Full search transitions, final terminality checks, canonical checkpoint bytes
and reconstructed states are preserved for both 5T and 5D.

The Python chess board also passes `promoted` by keyword, preserving compatibility
with both `chess==1.11.2` and `chess==2.0.0`.

See [PR #8](https://github.com/victorgabillon/atomheart/pull/8) for regression
coverage and the paired export/recalculation measurements. Those measurements
do not establish a complete-activation or whole-run speedup.

## Release 0.3.1

Morpion candidate occupancy now stops after the second missing point. Ordered
legal actions, symmetry orbits, terminality, successors, and the Valanga 0.3.0
dependency remain unchanged.

## Release 0.3.0

This release requires Python 3.14 and the published `valanga==0.3.0`. It preserves
the validated Morpion rules, canonical identities, checkpoints, and core game
behavior, with precise generic state and undo-token contracts. The base package
remains installable without either optional chess backend.

## Features

- Chess board representation and manipulation
- Move generation and validation
- Board modification tracking
- Support for both Python-chess and Rust-based backends
- FEN notation support
- Morpion Solitaire environment (5T and 5D variants)

## Related projects

[Valanga](https://github.com/victorgabillon/valanga) defines game protocols.
[Anemone](https://github.com/victorgabillon/anemone) implements tree search.
[Chipiron](https://github.com/victorgabillon/chipiron) combines game environments,
search and learning. See [contributor guidance](AGENTS.md) for the tests that
protect the game rules and checkpoint formats.

## Installation

```bash
pip install atomheart==0.3.2
pip install 'atomheart[chess]==0.3.2'
pip install 'atomheart[chess-rust]==0.3.2'
pip install 'atomheart[all]==0.3.2'
```

The base install keeps the lightweight core games available. Chess support is
optional, and the Rust-backed chess board is enabled by the `chess-rust` extra.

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

With the `chess` extra, play an opening move using the Python backend.

```python
from atomheart.games.chess.board import create_board

board = create_board()
board.play_move_key(board.get_move_key_from_uci("e2e4"))
```

For the Rust backend, install the `chess-rust` extra and pass
`use_rust_boards=True` to `create_board`.

## Python 3.14 development

Use a compatible existing Python 3.14 development environment where possible.
The [Tox configuration](pyproject.toml) defines the same four environments used
by [CI](.github/workflows/ci.yaml):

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
[pyproject.toml](pyproject.toml). The complete chess suite exercises the
compiled binding. Check wheel availability for the selected Python version,
platform and binding release before planning a source build.