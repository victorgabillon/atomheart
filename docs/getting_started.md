# Installation and quickstart

The Python requirement and runtime dependencies are declared in
[project metadata](../pyproject.toml). Examples target Python 3.14; a higher version is not automatically qualified.
Select a released version deliberately; a development checkout can differ from PyPI.

```bash
python -m pip install atomheart
```

This command is installation guidance, not part of building these docs.
Inspect resolved dependencies and reuse an existing compatible environment where
possible. Preserve frozen scientific environments and record actual package origins.

A small public-API example:

```python
from atomheart.games.morpion import MorpionDynamics, initial_state

state = initial_state()
dynamics = MorpionDynamics()
action = dynamics.legal_actions(state).get_all()[0]
transition = dynamics.step(state, action)
assert state.moves == 0 and transition.next_state.moves == 1
```

The base package supports Morpion. `atomheart[chess]` and `atomheart[chess-rust]`
add optional backends; compiled chess parity is a separate validation contract.
