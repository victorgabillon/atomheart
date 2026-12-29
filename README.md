# Atomheart

<p align="center">
  <img src="https://raw.githubusercontent.com/victorgabillon/atomheart/main/docs/_static/brand/Atomheart-horizontal.png" alt="Atomheart — a checkered cow with a heart-shaped tail" width="460">
</p>

**Game rules, ready to use in Python.** Atomheart tells you which moves you can
make, applies them, and reports what happened. Build a player or experiment with
search without reimplementing the rules of Morpion Solitaire, chess or the
smaller reference games.

[Start playing](https://atomheart.readthedocs.io/en/latest/docs/getting_started.html) ·
[Documentation](https://atomheart.readthedocs.io/en/latest/) ·
[API reference](https://atomheart.readthedocs.io/en/latest/docs/api.html)

[![PyPI](https://img.shields.io/pypi/v/atomheart)](https://pypi.org/project/atomheart/)
[![CI](https://github.com/victorgabillon/atomheart/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/victorgabillon/atomheart/actions/workflows/ci.yaml?query=branch%3Amain)
[![Documentation: latest](https://img.shields.io/badge/docs-latest-155340)](https://atomheart.readthedocs.io/en/latest/)
[![Python compatibility](https://img.shields.io/badge/Python-3.14%2B-155340)](https://pypi.org/project/atomheart/)

## Installation

Requires **Python 3.14+**. Install `atomheart`; import `atomheart`.
Valanga 0.3.0 is a required dependency. Chess backends are optional.

```bash
python -m pip install "atomheart==0.3.2"
```

## Quick Start

Five stones. Two players take turns removing **one, two or three** stones.
Whoever takes the last stone wins. Here, White takes two:

```python
from valanga import Color
from atomheart.games.nim import NimDynamics, NimState

game = NimDynamics()
before = NimState(stones=5, turn=Color.WHITE)
after = game.step(before, 2).next_state
print(before.pprint(), "->", after.pprint())
```

```text
W:5 -> B:3
```

Three stones remain, and Black moves next. The original position is unchanged.
Atomheart checks whether a move is legal; your program chooses the move.
[Run a complete game and inspect the winner](https://atomheart.readthedocs.io/en/latest/docs/getting_started.html).

## Games and integration

| Game | What you can do |
| --- | --- |
| **Morpion Solitaire** | Add dots and five-point lines; use 5T or 5D rules, symmetry-aware moves and checkpoint replay. |
| **Chess** | Generate and play moves, read FEN, and track board modifications with optional Python or Rust-backed boards. |
| **Nim** | Explore a two-player, single-pile game with one-to-three-stone moves. |
| **Integer reduction** | Explore a single-player game: subtract one, or halve an even number, until you reach one. |
| **Checkers** | Use the implemented 8×8 rules, mandatory captures, multi-jumps and kings. |

[Choose a game and backend](https://atomheart.readthedocs.io/en/latest/docs/games.html),
or [draw your first Morpion line](https://atomheart.readthedocs.io/en/latest/docs/morpion.html).

### Optional chess backends

```bash
python -m pip install 'atomheart[chess]'       # Python backend
python -m pip install 'atomheart[chess-rust]'  # Rust backend
```

`atomheart[all]` includes both. The Rust chess binding may require a native source
build on Python 3.14; check wheel availability for your platform.
[Chess setup and a complete example](https://atomheart.readthedocs.io/en/latest/docs/games.html#chess).

## Related projects

[Valanga](https://github.com/victorgabillon/valanga) defines the game interfaces.
[Anemone](https://github.com/victorgabillon/anemone) uses them to search for moves.
[Chipiron](https://github.com/victorgabillon/chipiron) brings game environments,
search and learning together. Atomheart supplies the rules and remains usable
on its own.

## Release notes

The examples above use APIs available in **0.3.2**.
[Latest documentation](https://atomheart.readthedocs.io/en/latest/) follows `main`;
[released source](https://github.com/victorgabillon/atomheart/tree/v0.3.2) is retained
at its versioned tag. A hosted `stable` guide is not currently available.
Development changes are identified in the relevant guides.

<a id="release-032"></a>
<a id="release-031"></a>
<a id="release-030"></a>

[Retained 0.3.x release notes](https://atomheart.readthedocs.io/en/latest/docs/releases.html)
cover Morpion replay, action generation and compatibility.
[GitHub Releases](https://github.com/victorgabillon/atomheart/releases) lists published versions.

## Python 3.14 development

The [development and documentation guide](https://github.com/victorgabillon/atomheart/blob/main/docs/README.md)
covers tests, typing, optional backends and strict documentation builds.
[Agent guidance](https://github.com/victorgabillon/atomheart/blob/main/AGENTS.md)
identifies the invariants and focused checks. Licensed under
[GPL-3.0-only](https://github.com/victorgabillon/atomheart/blob/main/LICENSE).

## Independent native Rust

The independent native crate implements integer reduction, Nim and Morpion
5T/5D. It is **unpublished**, requires Rust 1.99+, and is separate from the
optional Rust chess binding. It is not installed by `pip install atomheart`.
See the [native guide](https://atomheart.readthedocs.io/en/latest/docs/native_rust.html)
and [Morpion contract](https://atomheart.readthedocs.io/en/latest/specs/morpion-v1.html).
