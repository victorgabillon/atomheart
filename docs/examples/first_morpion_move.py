"""Add a legal dot and line to the standard Morpion 5T cross."""

from atomheart.games.morpion import MorpionDynamics, Variant, initial_state

game = MorpionDynamics()
position = initial_state(Variant.TOUCHING_5T)
action = game.all_legal_actions(position)[0]
result = game.step(position, action)

print("Points before:", len(position.points))
print("Points after:", len(result.next_state.points))
print("Moves played:", result.next_state.moves)
