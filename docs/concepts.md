(concepts-and-ownership)=
# Positions, moves and results

In the [first game](getting_started.md), you began with five stones, chose to
take one, and got a four-stone position back. That small sequence explains the
three objects you will use across Atomheart.

## Keep the position separate from the rules

A **state** describes what is on the board or in the pile. In a two-player game,
it also records whose turn comes next. A **dynamics** object supplies the rules:
which actions are legal and what each action does.

An **action** is a game-specific key. Nim uses integers; Morpion uses line geometry.
Do not assume the same key means the same move in another game, or even in another
position. Ask for legal actions at the position you are about to play.

## Read the result

`step(state, action)` returns a **transition**. `next_state` is the resulting
position; `is_over` reports whether the move ended the game. If an outcome was
determined, `over_event` describes it. Other metadata can describe the move or
board changes, depending on the game.

For immutable games such as Nim and Morpion, the input state remains available.
This lets a search compare several possible moves from the same position.
Check the specific adapter before assuming that every chess or reversible
interface has the same mutation behavior.

## A legal move is not a recommendation

Knowing what you *can* play does not tell you what you *should* play. Atomheart
owns the rules. A program, a human, or a search library chooses an action.
An evaluator scores positions; that scoring policy belongs in the consumer.
[Anemone](https://algorhino-anemone.readthedocs.io/en/latest/) can look ahead using
Atomheart's Valanga-compatible adapters.

## Identity and replay

Two positions can share a score without being the same position. In Nim, both
the stone count and next player matter. In Morpion, the played lines and variant
matter; a shared added point does not prove equal moves. Morpion begins with
36 points, and `state.moves` counts the additional points played.

Morpion can identify rotated or reflected equivalents relative to the fixed
starting cross. Its symmetry-reduced actions differ from the full raw inventory;
[the Morpion tutorial](morpion.md#why-are-there-two-lists-of-legal-moves) shows why.
Keep 5T and 5D distinct and use the domain checkpoint codec for legal reconstruction.
Game-state replay does not replace a search or training checkpoint.

## Incremental Morpion actions (development)

The following implementation is present on `main` after 0.3.2. It describes
how the current Python backend avoids repeating work, not a new game rule or a
claim about a released package's performance.

Python Morpion keeps a derived, ordered raw legal-action inventory after its
first legal-action query. A validated successor filters its parent's inventory
and checks only the 20 five-point lines through the added dot for new actions.
Unchanged action tuples are shared between states. There is one tuple of action
references per materialized state; symmetry orbits and representatives have no
additional per-state cache. Their existing numeric ordering, and the public
generator's `repr` ordering, are preserved.

`MorpionDynamics.reference_legal_actions(state)` retains the simple bounding-box
scan for differential checks. Handcrafted states, dataclass replacements, pickle
restoration and domain checkpoint replay start without a derived inventory.
Replay using `next_state` does not generate successors merely to restore a state.
The inventory is excluded from equality, canonical identity, repr and pickle
payloads, and never changes the checkpoint format. Terminal queries reuse a
materialized inventory; otherwise they stop the reference scan at its first move.
