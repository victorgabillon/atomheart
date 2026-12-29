# Working in Atomheart

Atomheart owns game rules, legal actions, transitions, state identities and
Valanga adapters. Keep search priorities and training policy in the consumer.
Start with the exact variant or backend reported by the caller.

Keep rule variations as data when their semantics permit it; share implementations
only after comparing legality, action order, canonical identity and replay. For
example, [native Morpion](rust/src/morpion/mod.rs) selects 5T/5D through `Variant`,
while [integer reduction](rust/src/integer_reduction.rs) owns its own transition
rules. Compare the same legal sequence and a rejected input before extracting
common behavior.

- For Morpion, compare [dynamics](src/atomheart/games/morpion/dynamics.py),
  [canonicalization](src/atomheart/games/morpion/canonical.py) and
  [checkpoint replay](src/atomheart/games/morpion/checkpoints.py) on the same
  legal sequence. Check 5T and 5D separately when shared logic changes.
  Distinguish raw legal actions from rooted-symmetry representatives; do not
  change action ordering or canonical identity as a side effect of optimization.
- A matching score alone cannot establish equal states. Check ordered legal
  actions, full move identity, successor state and final terminality. Use the
  [symmetry](tests/morpion/test_action_symmetry.py) and
  [checkpoint](tests/morpion/test_checkpoints.py) cases, including illegal input.
- For chess changes, identify which backend actually ran. Test the compiled
  binding when claiming chess parity; it is separate from the independent native
  game crate in `rust/`. Keep the lightweight game imports
  usable without optional chess packages. Check [package imports](tests/test_package_imports.py).
- Keep the small reference games aligned with the same Valanga contracts.
  Atomheart supplies game behavior; search, model training and scientific
  orchestration belong in their consuming libraries.
- For a performance fix, measure the affected operation with identical inputs.
  State separately whether an end-to-end search was measured.

## Review and validation

Read the caller and relevant regression before adding abstractions. Use the
smallest check that distinguishes the bug; use the [Tox configuration](pyproject.toml)
and [CI](.github/workflows/ci.yaml) for broader validation.

Preserve scientific inputs, canonical identities, checkpoint evidence and frozen
dependencies. Prefer a clean contract over speculative compatibility; justify
any bridge with a named consumer and tested need. Report the exact revision,
backend and checks exercised, distinguishing source tests from installed-package
validation and end-to-end search measurements.

## Dependency maintenance

[Dependabot](.github/dependabot.yml) proposes monthly grouped updates; security
fixes follow repository settings independently. Review scientific and internal
library changes explicitly; never update frozen consumers or automerge them.
Keep Ruff revisions in pre-commit, project extras and Tox aligned. Dependabot
can rewrite matching duplicate pins in embedded Tox configuration. Verify Tox
minimum versions, workflow shell pins, documentation requirements, hooks and
constraints explicitly; bot proposals do not establish coherent tool identities.
Whole-repository Ruff checks in Tox and pre-commit must remain non-mutating.

Use `increase-if-necessary` for pip proposals: exact tool pins remain eligible
for updates, while an already compatible runtime range keeps its supported
minimum. Raising a minimum requires an identified consumer or compatibility need.

## Bilingual capability maintenance

For a Python or Rust behavior/API change, follow [CONTRIBUTING.md](CONTRIBUTING.md)
and the owned [capability inventory](specs/capabilities.json). Run the affected
shared fixture in both languages; preserve independent oracles. A new public
contract, enum case, game or export requires an explicit support decision, domain,
numerical limits and evidence. Do not repair parity by changing scientific meaning.
Record the first differing input/decision/state, even when final scores agree.
Keep optional dependencies optional and candidate, pinned-dependency and installed
consumer receipts distinct. [Scoped guidance](specs/AGENTS.md) explains the guard.
