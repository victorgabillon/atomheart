.. _atomheart-public-api-entrypoints:

Python API reference
====================

Use the :doc:`first game <getting_started>` for a complete program. This page
summarizes the public entrypoints and links their definitions for full signatures,
return types and docstrings. Signature blocks describe calls; they are not programs.

Nim
---

Import from ``atomheart.games.nim``; import ``Color`` from ``valanga``.

.. py:class:: NimState(stones, turn)

   An immutable single-pile position. ``stones`` must be an integer ≥ 0;
   ``turn`` must be ``Color.WHITE`` or ``Color.BLACK``. ``pprint()`` returns
   a string such as ``W:5``. ``tag`` includes both stones and next player.
   :source:`Definition <src/atomheart/games/nim/state.py>`.

.. py:class:: NimDynamics()

   Rules for taking 1–3 stones, with the last stone winning.
   :source:`Definition <src/atomheart/games/nim/dynamics.py>`.

   .. py:method:: legal_actions(state)

      Return a generator of legal integer actions in increasing order.
      ``.get_all()`` returns the complete list; an empty pile has no actions.

   .. py:method:: step(state, action)

      Return a Valanga transition, including ``next_state``, ``is_over`` and
      ``over_event``. Leave the input unchanged. At the end, ``over_event.winner``
      is the player who just moved, while ``next_state.turn`` names the opponent.
      An action outside the supported key type (including ``4`` or ``True``)
      raises ``TypeError``. A supported key that exceeds the remaining pile
      raises ``ValueError``.

   .. py:method:: action_name(state, action)
   .. py:method:: action_from_name(state, name)

      Convert between integer action keys and names ``"1"``, ``"2"`` and ``"3"``.
      Parsing also checks legality in the supplied position.

``NimReversibleDynamics`` and ``NimUndo`` provide the corresponding play/undo
adapter for consumers using Valanga's reversible interface.
:source:`Definition <src/atomheart/games/nim/reversible.py>`.

Morpion Solitaire
------------------

Import ``MorpionDynamics``, ``Variant`` and ``initial_state`` from
``atomheart.games.morpion``. Start with the :doc:`Morpion tutorial <morpion>`.

.. py:function:: initial_state(variant=Variant.TOUCHING_5T)

   Return the standard 36-dot Greek-cross state. ``Variant.DISJOINT_5D`` selects
   the other rule set. ``state.moves`` starts at zero; it counts added dots.
   :source:`State and variants <src/atomheart/games/morpion/state.py>`.

.. py:class:: MorpionDynamics()

   Validate game moves and produce immutable successors.
   :source:`Definition <src/atomheart/games/morpion/dynamics.py>`.

   .. py:method:: all_legal_actions(state)

      Return every concrete legal action in the state's coordinates. An action
      is a tuple identifying direction, line origin and missing-point index.

   .. py:method:: legal_actions(state)

      Return a generator of rooted-symmetry representatives. At the initial 5T
      cross, the full list has 28 actions and the reduced list has 4.

   .. py:method:: step(state, action)

      Validate a move and return a transition, including terminality.

   .. py:method:: next_state(state, action)

      Validate and return only the successor, without enumerating its legal moves
      to determine terminality.

   .. py:method:: is_terminal_state(state)

      Return whether no legal move remains. Use this method or a transition's
      ``is_over``; Morpion's ``state.is_game_over()`` conservatively returns False.

   .. py:method:: action_name(state, action)
   .. py:method:: action_from_name(state, name)

      Convert geometry to and from a name. Unlike Nim's parser, Morpion's
      ``action_from_name`` does not check legality in the supplied state;
      ``step`` and ``next_state`` do that.

``MorpionState.canonical_tag`` and ``canonical_hash`` describe rooted canonical
identity. Preserve full move geometry and the variant when comparing states.
:source:`Symmetry and identity <src/atomheart/games/morpion/canonical.py>`.

.. _morpion-checkpoints:

Morpion checkpoints
~~~~~~~~~~~~~~~~~~~

Import ``MorpionStateCheckpointCodec`` from ``atomheart.games.morpion.checkpoints``.
These methods serialize game state; they do not capture a search or a learner.
:source:`Codec and errors <src/atomheart/games/morpion/checkpoints.py>`.

.. py:class:: MorpionStateCheckpointCodec(*, profile_checkpoint=False)

   .. py:method:: dump_anchor_ref(state)

      Return a compact payload for reconstructing the position by legal replay.

   .. py:method:: load_anchor_ref(payload)

      Validate the payload and reconstruct its game state. Malformed or illegal
      replay is rejected; do not treat an arbitrary point set as a valid history.

   .. py:method:: dump_delta_from_parent(*, parent_state, child_state, branch_from_parent=None)

      Create a child delta after checking the parent, branch and child agree.
      Consult the definition for the corresponding child-loading arguments.

Integer reduction
-----------------

Import ``IntegerReductionState`` and ``IntegerReductionDynamics`` from
``atomheart.games.integer_reduction``. ``IntegerReductionState(value)`` requires
an integer ≥ 1. Actions are ``"dec1"`` and ``"half"``; halving is legal only
for even values, and no move is legal at 1. The adapter exposes ``legal_actions``,
``step``, ``action_name`` and ``action_from_name``. Reversible variants are exported
from the same package.
:source:`State <src/atomheart/games/integer_reduction/state.py>` ·
:source:`Dynamics <src/atomheart/games/integer_reduction/dynamics.py>` ·
:source:`Reversible adapter <src/atomheart/games/integer_reduction/reversible.py>`.

Checkers
--------

Import ``CheckersState``, ``CheckersDynamics`` and ``CheckersRules`` from
``atomheart.games.checkers``. ``CheckersState.standard()`` creates the initial
position. Actions encode complete moves, including multi-jumps; use the
adapter's action-name conversion instead of inventing keys.
:source:`State <src/atomheart/games/checkers/state.py>` ·
:source:`Dynamics <src/atomheart/games/checkers/dynamics.py>` ·
:source:`Rules <src/atomheart/games/checkers/rules.py>`.

Chess
-----

Import ``create_board`` from ``atomheart.games.chess.board`` after installing
an :doc:`optional chess extra <games>`. ``create_board()`` uses the Python backend;
``create_board(use_rust_boards=True)`` selects the compiled binding.
``get_move_key_from_uci("e2e4")`` identifies a move; ``play_move_key(key)`` plays it.
The board interface also covers FEN, legal moves and modification tracking.
:source:`Factory <src/atomheart/games/chess/board/factory.py>` ·
:source:`Board interface <src/atomheart/games/chess/board/iboard.py>`.

Shared interfaces
-----------------

Valanga defines ``Dynamics``, ``State``, ``Transition``, ``OverEvent`` and reversible
interfaces. See `Valanga's reference <https://valanga.readthedocs.io/en/latest/docs/api.html>`_
for the game-independent contracts, and :doc:`concepts` for their role in Atomheart.
