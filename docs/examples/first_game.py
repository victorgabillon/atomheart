"""Play a scripted game of single-pile Nim with Atomheart."""

from valanga import Color

from atomheart.games.nim import NimDynamics, NimState

game = NimDynamics()
position = NimState(stones=5, turn=Color.WHITE)

print("Start:", position.pprint())
print("Legal moves:", game.legal_actions(position).get_all())

for take in (1, 1, 3):
    result = game.step(position, take)
    position = result.next_state
    print(f"Take {take}: {position.pprint()}")

print("Game over:", result.is_over)
event = result.over_event
print("White won:", event is not None and event.is_win_for(Color.WHITE))
