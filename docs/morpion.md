# Draw your first Morpion line

Morpion Solitaire is a one-player game on a grid. Start with **36 dots** arranged
in a cross. On each move, add one dot and draw a straight line through **five
consecutive dots**, including the new one. Lines may be horizontal, vertical or
diagonal. Try to make as many moves as you can before no legal line remains.

```{figure} _static/morpion-first-move.svg
:alt: The 36-dot starting cross, with one added dot circled and a legal five-point line highlighted.
:class: morpion-board

A real first move from Atomheart's 5T rules. The ring marks the new dot; the
highlighted line passes through it and four existing dots.
```

## Add a dot and a line

The base [installation](getting_started.md#install) includes Morpion.
Download {download}`first_morpion_move.py <examples/first_morpion_move.py>` and run:

```bash
python first_morpion_move.py
```

This is the complete program:

```{literalinclude} examples/first_morpion_move.py
:language: python
:class: copyable
```

```text
Points before: 36
Points after: 37
Moves played: 1
```

`all_legal_actions()` gives every concrete move. We choose its first entry,
then `step()` validates it and returns the new state. The original state still
has 36 dots. A move records the entire line and its new point: two lines adding
at the same point are not necessarily the same move.

## Choose 5T or 5D

The example uses `Variant.TOUCHING_5T`. For `Variant.DISJOINT_5D`, replace that
value in `initial_state()`.

- **5T (touching):** lines in the same direction may share an endpoint, but may
  not overlap along a segment.
- **5D (disjoint):** lines in the same direction may not share a point.

Lines in different directions can cross. “Disjoint” does not forbid every
intersection. The game checks these rules for you.

## Why are there two lists of legal moves?

At the initial 5T cross, there are **28 concrete legal moves**. Rotations and
reflections make many of them equivalent. `legal_actions(state).get_all()`
returns **4 representatives**, one for each group of equivalent moves.

Use `all_legal_actions()` when you want every move on the displayed board. Use
`legal_actions()` for symmetry-reduced exploration when your evaluation treats
rotated and reflected positions equivalently. The reduction is relative to the
fixed starting cross; it is called **rooted symmetry**.

Do not treat matching scores or added dots as proof that states are identical.
The played lines and game variant are part of the state identity.

## Know when to stop

Use `transition.is_over` after `step()`, or
`game.is_terminal_state(state)` to ask whether a state has any legal moves.
For Morpion, **`state.is_game_over()` is conservative and returns `False`**;
it does not enumerate legal moves.

`next_state(state, action)` validates and applies a move without calculating
terminality. It is useful when you only need the successor, such as replay.

## Save a position

`MorpionStateCheckpointCodec` can serialize and reconstruct a game position by
legal replay. It does not save a whole search or a training session. See the
[checkpoint API](api.rst#morpion-checkpoints) and the
[state identity explanation](concepts.md#identity-and-replay).
