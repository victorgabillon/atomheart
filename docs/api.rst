Atomheart public API entrypoints
================================

This is a curated source reference, not an automatically generated inventory of
private modules. Follow the linked definitions for signatures and docstrings.
The documentation builder does not import these modules or mock missing scientific
dependencies. Existing runtime/typing/installed-package CI validates imports and
behavior separately; a successful prose build does not replace those checks.

``MorpionDynamics``
  Legal actions and validated transitions.
  :source:`Source <src/atomheart/games/morpion/dynamics.py>`.

``MorpionState / Variant / initial_state``
  5T/5D state and initial Greek cross.
  :source:`Source <src/atomheart/games/morpion/state.py>`.

``MorpionStateCheckpointCodec``
  Exact compact state replay; not scientific producer admission.
  :source:`Source <src/atomheart/games/morpion/checkpoints.py>`.

``rooted symmetry``
  Full move geometry and rooted canonical identities.
  :source:`Source <src/atomheart/games/morpion/canonical.py>`.
