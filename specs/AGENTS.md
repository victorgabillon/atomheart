# Maintaining bilingual specifications

`capabilities.json` is this repository's authoritative support inventory. Keep
feature IDs stable and record Python/Rust support, owner, reason, follow-up,
domain, numerical limits and existing evidence. An intentional one-sided feature
is a reviewed support decision, not a skipped parity test.

`tests/test_capability_inventory.py` discovers every Python/native source module
and fingerprints its actual public definitions, protocol members, enum variants,
aliases and exports. A new module or changed public surface must update its
capability mapping after review. `python scripts/capability_inventory.py` displays
current fingerprints; it never edits or approves the inventory. Keep the
adversarial discovery tests when extending the scanner.

The scanner is a conservative source guard, not a type checker or semantic oracle.
Current native declarations are explicit; generated APIs/macros or dynamic Python
exports need a deliberate discovery extension before use. Behavioral changes
inside existing functions are covered by owned fixtures and normal review, not
by pretending fingerprints prove semantics. Do not change symmetry, physical
frames, ordering, RNG or objectives to obtain a green comparison.
