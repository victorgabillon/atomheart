(installation-and-quickstart)=
# Play your first game

Five stones. Two players. On each turn, take **one, two or three** stones.
Whoever takes the last stone wins. You'll play a short, scripted game using
Atomheart, then inspect the result.

## Install

With **Python 3.14+**, install the package:

```bash
python -m pip install "atomheart==0.3.2"
```

Install and import `atomheart`. Its required Valanga 0.3.0 dependency supplies the
shared game interfaces. This example needs no optional chess or neural packages.

## Run

Download {download}`first_game.py <examples/first_game.py>`, then run:

```bash
python first_game.py
```

Or save this complete program as `first_game.py`:

```{literalinclude} examples/first_game.py
:language: python
:class: copyable
```

You should see:

```text
Start: W:5
Legal moves: [1, 2, 3]
Take 1: B:4
Take 1: W:3
Take 3: B:0
Game over: True
White won: True
```

`W` and `B` name the player whose turn comes next. White takes one, Black takes
one, then White takes the last three. The final position says `B:0`, but **White
won**: the next player has no stones left to take. Read the winner from the
reported result, not from the next turn.

## Understand the three objects

You have already used the basic vocabulary:

| In the game | In Python | Meaning |
| --- | --- | --- |
| Five stones, White to move | `NimState(5, Color.WHITE)` | A **state** describes the position. |
| Take one stone | `1` | An **action** identifies a move. |
| Four stones, Black to move | `game.step(position, 1)` | A **transition** contains the next state and information about the move. |

`legal_actions(position).get_all()` lists the choices. `step()` checks a choice
and returns a new position; it does not change the original. `is_over` tells
you whether the move ended the game. `over_event` gives the outcome when there is one.

The sequence `(1, 1, 3)` is chosen in the script. Atomheart does not choose a
strategy for you. [Anemone](https://algorhino-anemone.readthedocs.io/en/latest/)
can use game rules to search for a move.

## Try a different move

Change the sequence to `(2, 3)`. Black now takes the last three stones, so the
last line becomes `White won: False`. Change the first move to `4` and
`step()` raises `TypeError`: this game's rules allow at most three.

This is **single-pile subtraction Nim**, not the multi-pile version. It also
differs from Anemone's build-your-own-game tutorial, which allows only one or
two stones per move.

## If something goes wrong

- **An import or syntax error:** check `python --version` is at least 3.14,
  and use that same interpreter for `python -m pip` and the script.
- **An illegal move:** ask `legal_actions` for the current position. Once the
  pile is empty, the game has ended.
- **A type error:** use `Color.WHITE` or `Color.BLACK` for the turn and an integer
  action, not the strings `"WHITE"` or `"1"`.

Continue with [your first Morpion move](morpion.md), or learn how
[positions and results fit together](concepts.md).
