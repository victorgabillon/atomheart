# Concepts and ownership

Atomheart owns game rules, legal actions, canonicalization and replay.

A state describes a position; an action retains full move geometry. Matching
score or added point does not prove equal actions or positions. Morpion starts
from 36 points; state.moves counts added points. Rooted symmetry reduction differs
from the full raw legal action inventory. Keep 5T and 5D rules distinct and use
the domain checkpoint codec for legal reconstruction.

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
