.. _atomheart-documentation:

Every game starts with a legal move
====================================

**Atomheart is a Python library of game rules.** It tells you which moves you
can make, applies them, and reports what happened. Use it to build a player or
explore a game without implementing the rules yourself.

Take two stones. What changes?
------------------------------

Imagine a pile of five stones. Two players take turns removing **one, two or
three** stones. Whoever takes the last stone wins. This is the small version
of Nim included in Atomheart.

.. raw:: html

   <figure class="move-demo" aria-label="White takes two stones from five, leaving three and Black to move.">
     <div class="move-stage">
       <span class="step-label">Before</span>
       <div class="stones" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></div>
       <strong>5 stones</strong><span>White to move</span>
     </div>
     <div class="move-action"><span>Take 2</span><span class="move-arrow" aria-hidden="true">→</span></div>
     <div class="move-stage">
       <span class="step-label">After</span>
       <div class="stones" aria-hidden="true"><i></i><i></i><i></i></div>
       <strong>3 stones</strong><span>Black to move</span>
     </div>
     <figcaption>Atomheart checks the move and returns the new position. The original position stays available.</figcaption>
   </figure>

.. code-block:: python

   from valanga import Color
   from atomheart.games.nim import NimDynamics, NimState

   game = NimDynamics()
   before = NimState(stones=5, turn=Color.WHITE)
   after = game.step(before, 2).next_state
   print(before.pprint(), "->", after.pprint())

.. code-block:: text

   W:5 -> B:3

``W`` and ``B`` mean White and Black **to move**. Atomheart checks the rules;
your program chooses the move.

Run your first game
-------------------

Install with **Python 3.14 or newer**:

.. code-block:: bash

   python -m pip install "atomheart==0.3.2"

:doc:`Play a complete game in Python <docs/getting_started>`: download one short
script, run it, and see who won. Then learn the three objects behind the example:
a position, a move, and its result.

Try a board game
----------------

:doc:`Add your first line in Morpion Solitaire <docs/morpion>`. Start from a
cross of dots, add a dot and draw a line through five. Both 5T and 5D variants
are included in the base package.

:doc:`Choose a game <docs/games>` for chess, checkers, integer reduction and
the available Python and native implementations.

Go from rules to a player
-------------------------

Atomheart supplies the rules. To choose a move by looking ahead, connect those
rules to `Anemone <https://algorhino-anemone.readthedocs.io/en/latest/>`_.
They share the game interfaces defined by Valanga.
:doc:`Understand positions, moves and results <docs/concepts>` before exploring
the :doc:`API reference <docs/api>`.

About this version
------------------

The Python examples use APIs available in **0.3.2**. ``latest`` follows ``main``.
For release-specific material, use the
`versioned source <https://github.com/victorgabillon/atomheart/tree/v0.3.2>`_;
a hosted ``stable`` guide is not currently available. Development-only features,
including the independent native Rust crate, are identified in their guides.
See the :doc:`release notes <docs/releases>`.

`GitHub <https://github.com/victorgabillon/atomheart>`_ ·
`PyPI <https://pypi.org/project/atomheart/>`_ ·
:doc:`Contribute <docs/README>`

.. toctree::
   :caption: Learn
   :maxdepth: 1
   :hidden:

   docs/getting_started
   docs/morpion
   docs/concepts

.. toctree::
   :caption: Use Atomheart
   :maxdepth: 1
   :hidden:

   docs/games
   docs/api
   docs/releases
   docs/ecosystem

.. toctree::
   :caption: Native Rust · development
   :maxdepth: 1
   :hidden:

   docs/native_rust
   specs/integer-reduction-v1
   specs/nim-v1
   specs/morpion-v1

.. toctree::
   :caption: Contribute
   :maxdepth: 1
   :hidden:

   docs/README
   docs/history
