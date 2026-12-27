# Morpion geometry and native interoperability, v1

This specification covers immutable 5T and 5D positions, full raw actions and
rooted symmetries. Python and native Rust consume the same
[fixture](fixtures/morpion-v1.json). Search policy belongs to Anemone.

## State and legal transitions

The standard initial state is the 36 lattice points on the Greek-cross outline.
The fixture gives their exact coordinates. A native `State` owns sorted occupied
points, sorted played lines, its variant, derived directional usage and a sorted
legal inventory. Exact identity includes **variant, played lines and points**;
neither the dot set nor a hash alone identifies a state. Derived caches and the
order in which lines were played do not enter identity.

An action is the numeric tuple `(direction, x0, y0, missing_index)`. Directions
0–3 are `(1,0)`, `(0,1)`, `(1,1)`, `(1,-1)`; missing indices are 0–4.
Exactly that point must be absent and the other four present. The line contains
all five points and four consecutive unit segments. Endpoints are normalized
lexicographically. Same-direction segment reuse is forbidden. In 5T, two lines
may share an endpoint of both lines; neither may contain that shared point in
its interior. In 5D, same-direction lines may share no point. Different
directions may intersect. These intersection rules also imply segment exclusion,
so Rust need not store a second segment collection.

`State::play` returns a new state and leaves its parent unchanged. It rejects an
incorrect missing index, occupied missing point or incompatible line. Terminal
means the **complete raw inventory** is empty. The outcome records the number of
played lines; scoring that outcome is the search consumer's responsibility.

Native coordinates are signed 32-bit lattice coordinates. Actions extending
outside that domain are invalid; Python's unbounded integer API is broader.
`State::from_geometry` checks duplicates, line geometry, occupied line points and
sharing consistency. It supports handbuilt positions and does **not** certify
reachability from the standard cross. Reachability is established by legal replay.

## Ordering, symmetry and witnesses

`State::legal_actions()` and `ActionMode::Raw` enumerate every raw action in
numeric tuple order, matching Python `MorpionDynamics.all_legal_actions`.
`ActionMode::Representatives` explicitly selects the least numeric action in each
orbit of the state's stabilizer. Python `unique_legal_actions` has the same
numeric representative order; its `legal_actions().get_all()` wrapper instead
uses representation-string order. These profiles must not be conflated.

The eight rooted D4 maps rotate/reflect about `(-1/2,-1/2)`. Their indices match
Python; no translation is factored out. `Symmetry::then(next)` applies self,
then next. Inverses transport both full line geometry and the missing point.
Stabilizers preserve the **entire** point/line geometry. This remains sound for
handbuilt interior states, where a played-line-only tag would be insufficient.

Canonicalization minimizes `(sorted played lines, sorted points)` over those
eight maps, breaking equal-map ties by the lowest symmetry index. For positions
legally reached from the fixed cross, canonical lines match Python's rooted tag.
Variant remains part of identity. Raw and canonical modes are explicit choices.

`Morpion::identity` always identifies the state's actual stored coordinates.
In canonical mode, each **transition** normalizes its successor, rather than
merely assigning a canonical key to an untransformed state. Canonicalize an
arbitrary initial state before passing it to search. The standard cross is
already canonical.

`transition_with_witness(parent, action)` returns the stored successor plus
`to_child`, mapping the concrete successor in the parent's frame to that stored
frame. Thus every incoming action edge remains legally replayable. In an
original-coordinate replay, maintain a mapping `frame` from physical coordinates
to stored coordinates: play `frame.inverse().action(stored_action)`, then set
`frame = frame.then(to_child)`. Anemone can recompute this witness through the
game; it needs no Morpion-specific edge fields. Distinct actions remain distinct
edges even when they reach the same canonical child.

Canonical merging and representative selection require symmetry-invariant
scoring/evaluation semantics. They are opt-in game modes, not a claim that an
arbitrary coordinate-sensitive evaluator is interchangeable with raw search.

## Independent checks and acceleration

| Standard-cross enumeration | 5T | 5D |
|---|---:|---:|
| Initial points | 36 | 36 |
| Raw first moves | 28 | 28 |
| Representatives | 4 | 4 |
| Ordered two-move sequences | 748 | 740 |
| Distinct dot configurations | 374 | 374 |
| Distinct played-line states | 382 | 374 |
| Rooted D4 canonical states | 56 | 55 |

Initial orbit sizes are 4, 8, 8, 8. The shared fixture includes a same-dot,
different-line witness, all eight additional 5T two-move sequences, and four
16-move interior paths with complete final inventories and inventory changes.

The fixture also records cumulative graph layers from the standard cross using
rooted D4 identities and one least numeric action per stabilizer orbit. At depth
`d`, nodes include all states through `d` and edges include each representative
action from every distinct parent below `d`, including distinct actions reaching
the same child. Parents at depth `d` remain unexpanded.

| Complete depth | 5T nodes / edges | 5D nodes / edges |
|---|---:|---:|
| 0 | 1 / 0 | 1 / 0 |
| 1 | 5 / 4 | 5 / 4 |
| 2 | 61 / 98 | 60 / 97 |
| 3 | 489 / 1317 | 464 / 1268 |

Python dynamics and the independent oracle check every transition in these layers;
native `State` separately checks the same fixture with canonical successor geometry.

The Python test oracle uses direct whole-line intersections and occupied-point
anchors, importing no production rules. Rust's slow `reference_actions` scans
the bounding rectangle and tests direct intersections, independently of cached
usage and actions. Extremely sparse geometry uses complete occupied-point anchors
when the rectangle exceeds one million cells. Both oracles remain available.
Python additionally retains `MorpionDynamics.reference_legal_actions`, the
original bounding-box generator independent of its derived action inventory.

The optimized transition rechecks retained actions for invalidation, then tests
the 20 candidate lines through the new point for creation. A legal action newly
created by adding a point must contain that point; added constraints cannot
create legality elsewhere. Sorting/deduplication preserves raw ordering. This
removes ordinary whole-board scans, but still clones state collections and
rechecks the complete previous legal inventory. It is not a fully local reverse
incidence index or a reversible push/pop implementation.

Python materializes its inventory lazily on the first `all_legal_actions` query.
Successors derive it only when their parent already has an inventory, so
checkpoint replay through `next_state` need not generate actions. Unchanged
action tuples are shared; a materialized state retains one ordered tuple of
action references and no additional representative/orbit cache. Derived actions
are excluded from identity, equality, repr and serialized state. Handcrafted
states, dataclass replacements, pickle restoration and domain checkpoint replay
can regenerate the inventory without changing the historical formats.

## Recovery and support boundary

The optional native `StateCodec` serializes `MRP1`, variant, little-endian u64
point/line counts, sorted i32 point coordinates and sorted normalized i32 line
endpoints. Actions encode direction, two i32 start coordinates and missing index.
Codec IDs distinguish raw/canonical coordinates and raw/representative actions.
Decode rejects malformed lengths, tags, ordering and inconsistent geometry and
rebuilds derived caches. Exact identity encodes the same full geometry. Native
snapshots do not read Python historical checkpoints or certify historical
provenance; the Python fixture separately checks existing checkpoint replay.

| Feature | Python | Native |
|---|---|---|
| 5T/5D rules, standard cross, immutable raw transitions | Supported | Supported |
| Rooted D4, stabilizers and numeric representatives | Supported | Supported, explicit modes |
| Exact geometry, action-frame witnesses | Existing geometry/transform APIs | Typed geometry and transition witness |
| Legal-action inventory | Lazy incremental plus retained slow reference | Incremental plus retained slow reference |
| Unbounded coordinates | Python integers | i32 profile |
| Historical Python checkpoint replay | Supported | No importer; independent native codec |
| Reversible push/pop, Chess, Checkers | Game-specific Python facilities | Not part of this milestone |
