"""Incremental raw inventories preserve full-scan rules and replay behavior."""

import pickle
from dataclasses import replace
from random import Random

import pytest

from atomheart.games.morpion import (
    MorpionDynamics,
    MorpionState,
    MorpionStateCheckpointCodec,
    Variant,
    initial_state,
)
from tests.morpion import slow_oracle as oracle


@pytest.mark.parametrize("variant", list(Variant))
@pytest.mark.parametrize("seed", [0, 17])
def test_incremental_paths_match_reference_until_terminal(
    variant: Variant, seed: int
) -> None:
    """Check every addition/invalidation on deterministic, fully legal games."""
    dynamics = MorpionDynamics()
    state = initial_state(variant)
    random = Random(seed)
    additions = invalidations = 0
    for _ in range(160):
        actions = dynamics.all_legal_actions(state)
        assert actions == dynamics.reference_legal_actions(state)
        assert dynamics.is_terminal_state(state) == (not actions)
        if state.moves % 10 == 0 or not actions:
            reference = oracle.State(variant.value, state.points, state.played_moves)
            assert actions == oracle.actions(reference)
            assert dynamics.unique_legal_actions(state) == tuple(
                orbit[0] for orbit in oracle.orbits(reference)
            )
            assert state.canonical_tag == oracle.canonical_lines(reference)
        if not actions:
            assert additions and invalidations
            return
        action = random.choice(actions)
        transition = dynamics.step(state, action)
        child = transition.next_state
        child_actions = dynamics.all_legal_actions(child)
        additions += len(set(child_actions) - set(actions))
        invalidations += len(set(actions) - set(child_actions))
        assert transition.is_over == (not child_actions)
        # The inventory is immutable, and surviving action objects are shared.
        assert dynamics.all_legal_actions(state) is actions
        old_objects = {action: action for action in actions}
        for survivor in child_actions:
            if survivor in old_objects:
                assert survivor is old_objects[survivor]
        state = child
    pytest.fail("The deterministic path must reach terminality within 160 moves")


@pytest.mark.parametrize("variant", list(Variant))
def test_inventory_does_not_change_identity_or_restoration(variant: Variant) -> None:
    """Transpositions, dataclass copies, old pickles and codecs recompute safely."""
    dynamics = MorpionDynamics()
    codec = MorpionStateCheckpointCodec()
    root = initial_state(variant)
    dynamics.all_legal_actions(root)
    first, second = (0, -3, 4, 0), (0, -3, -5, 0)
    left = dynamics.next_state(dynamics.next_state(root, first), second)
    right = dynamics.next_state(dynamics.next_state(root, second), first)
    assert left == right
    assert left.tag == right.tag
    assert dynamics.all_legal_actions(left) == dynamics.all_legal_actions(right)
    assert left._legal_actions is not None
    for restored in (
        replace(left),
        pickle.loads(pickle.dumps(left)),
        codec.load_anchor_ref(codec.dump_anchor_ref(left)),
    ):
        assert restored == left
        assert restored._legal_actions is None
        before = repr(restored)
        assert restored.tag == left.tag
        assert dynamics.all_legal_actions(restored) == dynamics.all_legal_actions(left)
        assert repr(restored) == before
        action = dynamics.all_legal_actions(left)[0]
        assert dynamics.step(restored, action) == dynamics.step(left, action)

    # This is the six-field __getstate__ shape emitted before the cache existed.
    legacy = object.__new__(MorpionState)
    legacy.__setstate__(left.__getstate__())
    assert legacy == left
    assert legacy._legal_actions is None
    assert dynamics.all_legal_actions(legacy) == dynamics.all_legal_actions(left)


@pytest.mark.parametrize("variant", list(Variant))
def test_handcrafted_and_replaced_geometry_has_no_stale_inventory(
    variant: Variant,
) -> None:
    """Only a validated successor inherits an inventory; geometry copies do not."""
    dynamics = MorpionDynamics()
    root = initial_state(variant)
    actions = dynamics.all_legal_actions(root)
    missing = (actions[0][1] + actions[0][3], actions[0][2])
    changed = replace(root, points=root.points | {missing})
    assert changed._legal_actions is None
    assert dynamics.all_legal_actions(changed) == dynamics.reference_legal_actions(
        changed
    )
    assert actions[0] not in dynamics.all_legal_actions(changed)
    empty = MorpionState(frozenset(), frozenset(), {}, variant=variant)
    assert dynamics.all_legal_actions(empty) == ()
    assert dynamics.is_terminal_state(empty)


@pytest.mark.parametrize("variant", list(Variant))
def test_materialized_successors_do_not_full_scan(
    variant: Variant, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Expansion, raw lookup and terminality reuse the incremental inventory."""
    dynamics = MorpionDynamics()
    state = initial_state(variant)
    dynamics.all_legal_actions(state)

    def forbidden(*_args: object, **_kwargs: object) -> None:
        pytest.fail("Incremental expansion performed a bounding-box scan")

    monkeypatch.setattr(MorpionDynamics, "_enumerate_raw_actions", forbidden)
    for _ in range(8):
        action = dynamics.all_legal_actions(state)[0]
        transition = dynamics.step(state, action)
        state = transition.next_state
        assert transition.is_over == dynamics.is_terminal_state(state)
