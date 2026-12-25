# Concepts and ownership

Atomheart owns game rules, legal actions, canonicalization and replay.

A state describes a position; an action retains full move geometry. Matching
score or added point does not prove equal actions or positions. Morpion starts
from 36 points; state.moves counts added points. Rooted symmetry reduction differs
from the full raw legal action inventory. Keep 5T and 5D rules distinct and use
the domain checkpoint codec for legal reconstruction.
