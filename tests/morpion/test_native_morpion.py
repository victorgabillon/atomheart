"""One bilingual fixture checked by Python and independent whole-line geometry."""

import json
from pathlib import Path
from typing import Any

import pytest

from atomheart.games.morpion import (
    MorpionDynamics,
    MorpionState,
    MorpionStateCheckpointCodec,
    Variant,
    initial_state,
)
from atomheart.games.morpion.dynamics import transform_action_rooted
from tests.morpion import slow_oracle as oracle


def _fixture() -> Any:
    """Load the language-independent fixture consumed by native tests too."""
    return json.loads(
        (
            Path(__file__).resolve().parents[2] / "specs/fixtures/morpion-v1.json"
        ).read_text()
    )


def _action(raw: list[int]) -> oracle.Action:
    """Read an explicitly four-component fixture action or endpoint line."""
    assert len(raw) == 4
    return (raw[0], raw[1], raw[2], raw[3])


def _actions(raw: list[list[int]]) -> tuple[oracle.Action, ...]:
    """Normalize JSON lists into immutable action tuples."""
    return tuple(_action(item) for item in raw)


def _assert_same(reference: oracle.State, actual: MorpionState) -> None:
    """Compare full geometry and rooted identity, never only score or dot count."""
    assert reference.variant == actual.variant.value
    assert reference.points == actual.points
    assert reference.lines == actual.played_moves
    assert oracle.canonical_lines(reference) == actual.canonical_tag


@pytest.mark.parametrize("variant", ["5T", "5D"])
def test_native_morpion_canonical_representative_graph_layers(variant: str) -> None:
    """Expand each rooted state once, preserving distinct representative edges."""
    expected = _fixture()["canonical_representative_graph_layers"][variant]
    dynamics = MorpionDynamics()
    reference = oracle.initial(variant)
    actual = initial_state(Variant(variant))
    frontier = {oracle.canonical_lines(reference): (reference, actual)}
    seen = set(frontier)
    edges = 0
    layers = [{"depth": 0, "nodes": len(seen), "edges": edges}]
    for depth in range(1, len(expected)):
        following: dict[tuple[oracle.Line, ...], tuple[oracle.State, MorpionState]] = {}
        for reference, actual in frontier.values():
            _assert_same(reference, actual)
            assert oracle.actions(reference) == dynamics.all_legal_actions(actual)
            representatives = tuple(orbit[0] for orbit in oracle.orbits(reference))
            assert representatives == dynamics.unique_legal_actions(actual)
            for action in representatives:
                reference_child = oracle.step(reference, action)
                actual_child = dynamics.next_state(actual, action)
                _assert_same(reference_child, actual_child)
                identity = oracle.canonical_lines(reference_child)
                edges += 1
                if identity not in seen:
                    seen.add(identity)
                    following[identity] = (reference_child, actual_child)
        frontier = following
        layers.append({"depth": depth, "nodes": len(seen), "edges": edges})
    assert layers == expected


@pytest.mark.parametrize("variant", ["5T", "5D"])
def test_native_morpion_two_ply_counts(variant: str) -> None:
    """Independently verify all owner enumeration counts and ordered raw actions."""
    fixture = _fixture()
    dynamics = MorpionDynamics()
    reference = oracle.initial(variant)
    actual = initial_state(Variant(variant))
    _assert_same(reference, actual)
    assert sorted(reference.points) == [
        tuple(point) for point in fixture["initial"]["points"]
    ]
    first = oracle.actions(reference)
    assert first == dynamics.all_legal_actions(actual)
    assert first == _actions(fixture["initial"]["raw_actions"])
    orbits = oracle.orbits(reference)
    assert orbits == dynamics.legal_action_orbits(actual)
    assert orbits == tuple(_actions(orbit) for orbit in fixture["initial"]["orbits"])
    assert sorted(map(len, orbits)) == [4, 8, 8, 8]
    dots: set[frozenset[oracle.Point]] = set()
    lines: set[frozenset[oracle.Line]] = set()
    canonical: set[tuple[oracle.Line, ...]] = set()
    sequences = 0
    for action in first:
        child = oracle.step(reference, action)
        actual_child = dynamics.next_state(actual, action)
        _assert_same(child, actual_child)
        second = oracle.actions(child)
        assert second == dynamics.all_legal_actions(actual_child)
        assert dynamics.is_terminal_state(actual_child) == (not second)
        for second_action in second:
            descendant = oracle.step(child, second_action)
            actual_descendant = dynamics.next_state(actual_child, second_action)
            _assert_same(descendant, actual_descendant)
            dots.add(descendant.points)
            lines.add(descendant.lines)
            canonical.add(oracle.canonical_lines(descendant))
            sequences += 1
    assert {
        "points": len(reference.points),
        "raw_first_moves": len(first),
        "representatives": len(orbits),
        "two_move_sequences": sequences,
        "dot_configurations": len(dots),
        "played_line_states": len(lines),
        "canonical_states": len(canonical),
    } == fixture["counts"][variant]


@pytest.mark.parametrize("index", range(4))
def test_native_morpion_interior_fixture(index: int) -> None:
    """Check interior inventories, symmetry action transport and checkpoint replay."""
    case = _fixture()["interior_paths"][index]
    dynamics = MorpionDynamics()
    reference = oracle.initial(case["variant"])
    actual = initial_state(Variant(case["variant"]))
    for depth, action in enumerate(_actions(case["actions"])):
        before = oracle.actions(reference)
        assert before == dynamics.all_legal_actions(actual)
        assert action in before
        previous_reference, previous_actual = reference, actual
        reference = oracle.step(reference, action)
        actual = dynamics.next_state(actual, action)
        _assert_same(reference, actual)
        _assert_same(previous_reference, previous_actual)
        after = oracle.actions(reference)
        assert after == dynamics.all_legal_actions(actual)
        assert dynamics.is_terminal_state(actual) == (not after)
        assert case["inventory_changes"][depth] == {
            "created": len(set(after) - set(before)),
            "removed": len(set(before) - set(after)),
        }
        for symmetry in range(8):
            for candidate in after:
                assert oracle.transform_action(
                    candidate, symmetry
                ) == transform_action_rooted(candidate, symmetry)
    assert oracle.actions(reference) == _actions(case["final_legal_actions"])
    assert oracle.canonical_lines(reference) == _actions(case["canonical_lines"])
    assert oracle.stabilizer(reference) == tuple(case["stabilizer"])
    codec = MorpionStateCheckpointCodec()
    assert codec.load_anchor_ref(codec.dump_anchor_ref(actual)) == actual


def test_native_morpion_same_dots_distinct_lines() -> None:
    """Equal occupied points do not imply equal played lines or canonical identity."""
    case = _fixture()["witnesses"]["same_dots_different_lines"]
    dynamics = MorpionDynamics()
    states: list[MorpionState] = []
    for suffix in ("a", "b"):
        reference = oracle.initial(case["variant"])
        actual = initial_state(Variant(case["variant"]))
        for action in _actions(case[f"sequence_{suffix}"]):
            reference = oracle.step(reference, action)
            actual = dynamics.next_state(actual, action)
        _assert_same(reference, actual)
        assert tuple(sorted(reference.lines)) == _actions(case[f"lines_{suffix}"])
        assert oracle.canonical_lines(reference) == _actions(
            case[f"canonical_lines_{suffix}"]
        )
        states.append(actual)
    assert states[0].points == states[1].points
    assert states[0].played_moves != states[1].played_moves
    assert states[0].canonical_tag != states[1].canonical_tag


def test_native_morpion_variant_endpoint_sharing() -> None:
    """Replay all eight extra 5T two-move sequences and reject their 5D suffixes."""
    fixture = _fixture()
    dynamics = MorpionDynamics()
    for raw in fixture["witnesses"]["all_5T_only_two_move_sequences"]:
        first, second = _actions(raw)
        for variant in ("5T", "5D"):
            reference = oracle.step(oracle.initial(variant), first)
            actual = dynamics.next_state(initial_state(Variant(variant)), first)
            assert oracle.legal(reference, second) == (variant == "5T")
            assert (second in dynamics.all_legal_actions(actual)) == (variant == "5T")
            if variant == "5T":
                _assert_same(
                    oracle.step(reference, second), dynamics.next_state(actual, second)
                )
            else:
                with pytest.raises(ValueError, match="5T/5D"):
                    dynamics.next_state(actual, second)
