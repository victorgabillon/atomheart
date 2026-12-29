# Contributing to Atomheart

Python and native Rust are independent maintained implementations. Start with
[capabilities](specs/capabilities.json): it records the supported domain, explicit
one-sided features and evidence owned here. Valanga owns contracts, Atomheart
owns game rules, Anemone owns search/evaluation/propagation/recovery and Chipiron
owns learning/scientific acceptance. Do not duplicate those owners' inventories.

For one logical feature, update both implementations and the shared behavioral
specification in one PR, or record an intentional support difference with reason,
owner and follow-up. Include a normal case and a refusal/interruption boundary.
Keep existing oracles independent. Compare inputs, ordered decisions, state
identity, terminal/certainty evidence and restored continuation; equal final
scores are insufficient. Preserve the smallest first-divergence witness when
semantics are uncertain and seek the scientific owner's decision.

Run the inventory guard and affected existing fixtures locally:

```sh
python -m pytest -q -x --no-cov tests/test_capability_inventory.py
python scripts/capability_inventory.py  # inspect only; never auto-approves changes
cargo +1.99.0 test --manifest-path rust/Cargo.toml --locked --offline
```

Use the existing pinned Tox tools and relevant explicit test IDs for routine
work. Python CI and Native Rust CI both run for implementation/specification/test
changes in either language; docs-only changes retain the documentation lane.
No second full Python suite or performance campaign is needed for parity.
Hosted qualification remains the existing runtime/lint/type/build/native lanes.

A source-overlay run tests the candidate source with its stated dependencies.
The native workflow checks consumers against exact dependency commits; Python
Tox uses its declared published dependency pins. Neither proves an installed
consumer adopts a new upstream candidate. Record source commit, dependency pins,
import origin and execution mode when handing off evidence. Update dependency
pins only in an explicitly authorized integration/adoption task. Optional chess,
bridge and neural claims require real execution in their owning qualified lane;
missing dependencies or skips do not count as passing evidence.
