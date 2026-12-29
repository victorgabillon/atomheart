# Choose a game

Start with [Nim](getting_started.md) for a small two-player game, or
[Morpion Solitaire](morpion.md) for a grid puzzle. Both work with the base Python
installation. Choose chess extras only if you need them.

## Python games

| Game | Rules and starting point |
| --- | --- |
| Nim | One pile; take 1–3 stones, last stone wins. `NimState(stones=5, turn=Color.WHITE)`. |
| Integer reduction | Start from an integer ≥ 1. Subtract one or halve an even number; one is terminal. `IntegerReductionState(10)`. |
| Morpion Solitaire | Start with the 36-dot cross. Add a dot and a five-point line under 5T or 5D rules. `initial_state()`. |
| Checkers | 8×8 board, mandatory captures and multi-jumps. `CheckersState.standard()`. The implemented rules define the supported variant. |
| Chess | Python and optional Rust-backed boards; see below. `create_board()`. |

Nim, integer reduction, Morpion and checkers provide Valanga `Dynamics`
adapters: ask for legal actions, apply one with `step()`, inspect the result.
See [API entrypoints](api.rst) for imports and source definitions. Some games also
have reversible adapters for consumers that explicitly support play/undo.

## Chess

Choose the Python board:

```bash
python -m pip install 'atomheart[chess]'
```

Then run this complete example:

```python
from atomheart.games.chess.board import create_board

board = create_board()
board.play_move_key(board.get_move_key_from_uci("e2e4"))
print("Played e2e4")
```

For the Rust-backed chess board:

```bash
python -m pip install 'atomheart[chess-rust]'
```

Use `create_board(use_rust_boards=True)` in the example. This extra includes
`shakmaty_python_binding`; a compatible wheel may not exist for every Python
version and platform. A source build needs the binding's native toolchain.
`atomheart[all]` installs both optional backends.

Chess also exposes FEN, legal moves and board modification tracking. The board
interface is distinct from the small games' immutable state examples; consult
its {source}`factory <src/atomheart/games/chess/board/factory.py>` and
{source}`interface <src/atomheart/games/chess/board/iboard.py>` when integrating it.

## Connect rules to search

Atomheart does not supply a game-playing policy or a neural evaluator. Your
program can choose from the legal actions directly, or provide the game and an
evaluator to [Anemone](https://algorhino-anemone.readthedocs.io/en/latest/).
[Valanga](https://valanga.readthedocs.io/en/latest/) defines their common
interfaces. Begin with Anemone's executable tutorial before composing a search.

## Independent native Rust

The [native crate](native_rust.md) is a separate, **unpublished 0.1.0**
implementation of integer reduction, Nim and Morpion, requiring Rust 1.99+.
It is not the optional chess binding and is not included by a Python extra.
Its guide describes the supported interfaces and sibling-checkout build setup.

The published Python version is 0.3.2. Development-only implementation details,
such as the incremental Python Morpion inventory, are documented under
[advanced concepts](concepts.md#incremental-morpion-actions-development).
Use documentation matching the source or package you actually run.
