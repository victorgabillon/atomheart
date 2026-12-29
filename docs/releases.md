# Release notes

See [GitHub Releases](https://github.com/victorgabillon/atomheart/releases) for
published versions. The following notes retain the 0.3.x compatibility context.

## Release 0.3.2

Morpion checkpoint replay now shares move legality and successor construction
with search, avoiding intermediate terminality calculations during replay.
Full search transitions, final terminality checks, canonical checkpoint bytes
and reconstructed states are preserved for both 5T and 5D.

The Python chess board also passes `promoted` by keyword, preserving compatibility
with both `chess==1.11.2` and `chess==2.0.0`.

See [PR #8](https://github.com/victorgabillon/atomheart/pull/8) for regression
coverage and the paired export/recalculation measurements. Those measurements
do not establish a complete-activation or whole-run speedup.

## Release 0.3.1

Morpion candidate occupancy now stops after the second missing point. Ordered
legal actions, symmetry orbits, terminality, successors, and the Valanga 0.3.0
dependency remain unchanged.

## Release 0.3.0

This release requires Python 3.14 and the published `valanga==0.3.0`. It preserves
the validated Morpion rules, canonical identities, checkpoints, and core game
behavior, with precise generic state and undo-token contracts. The base package
remains installable without either optional chess backend.
