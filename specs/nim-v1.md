# Single-pile Nim v1

Atomheart owns this game specification and `fixtures/nim-v1.json`. Python lives in
`src/atomheart/games/nim/`; native Rust lives in `rust/src/nim.rs`. Both adapters
check the same ordered actions, transitions, terminality and side-qualified identity.

A state has a nonnegative stone count and a side to move (White or Black). Legal
actions take 1, 2 or 3 stones in that order, bounded by the remaining pile. Each
transition flips the turn. Taking the last stone wins for the mover; a terminal
zero state therefore has the opposite winner to its stored turn. Both starting
players are supported. Native counts use `u64`; Python's larger integers are not
part of this shared profile.

Under perfect play, counts divisible by four lose for the side to move. A positive
multiple of four has all legal moves in its optimal action set; otherwise the
unique optimal action is the remainder modulo four. This mathematical oracle is
independent of either search implementation. The rule fixture records both starting
players for 0–12 stones. Search policies, search-result fixtures and fixed-perspective scoring belong to
Anemone, not to the game.

Contributors changing rules or identity must consider both implementations,
`tests/games/nim/test_bilingual_fixture.py`, `rust/tests/nim.rs`, this fixture and
Anemone's separately owned search fixtures. Do not copy the fixture into another repository.
