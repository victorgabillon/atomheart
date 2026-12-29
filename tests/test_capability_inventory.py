"""Require explicit support decisions when actual owned extension points change."""

import json
import runpy
from pathlib import Path

import pytest

_DISCOVERY = runpy.run_path(
    str(Path(__file__).resolve().parents[1] / "scripts/capability_inventory.py")
)
discover = _DISCOVERY["discover"]
python_surface = _DISCOVERY["python_surface"]
rust_surface = _DISCOVERY["rust_surface"]


def test_owned_capability_inventory() -> None:
    """Fence new modules/APIs against reviewed support, limits and evidence."""
    root = Path(__file__).resolve().parents[1]
    inventory = json.loads((root / "specs/capabilities.json").read_text())
    features = {feature["id"]: feature for feature in inventory["features"]}
    assert len(features) == len(inventory["features"]), "duplicate feature ID"
    assert inventory["schema"] == 1
    for feature in features.values():
        for field in (
            "python",
            "rust",
            "owner",
            "reason",
            "follow_up",
            "domain",
            "numerical",
            "evidence",
        ):
            assert feature[field], (feature["id"], field)
        for evidence in feature["evidence"]:
            assert (root / evidence.split("::")[0]).is_file(), evidence
    actual = discover(root)
    reviewed = inventory["discovery"]
    assert actual.keys() == reviewed.keys(), (
        "New/removed source module needs a capability support decision"
    )
    for path, digest in actual.items():
        decision = reviewed[path]
        assert decision["features"], path
        assert set(decision["features"]) <= features.keys(), path
        assert digest == decision["surface_sha256"], (
            f"Public contract changed: {path}; review capabilities/support limits and "
            "paired evidence before updating the fingerprint (scripts/capability_inventory.py)"
        )
    assert set(features) == {
        feature for decision in reviewed.values() for feature in decision["features"]
    }


@pytest.mark.parametrize(
    "before,after",
    [
        (
            "class Game:\n def legal(self): ...\n",
            "class Game:\n def legal(self): ...\n def reversible(self): ...\n",
        ),
        (
            "class Variant:\n FIVE_T = '5T'\n",
            "class Variant:\n FIVE_T = '5T'\n FIVE_D = '5D'\n",
        ),
        ("__all__ = ['Game']\n", "__all__ = ['Game']\n__all__.extend(['NewGame'])\n"),
        ("type State = int\n", "type State = tuple[int, int]\n"),
        ("from .game import Game\n", "from .game import Game, NewGame\n"),
    ],
)
def test_python_discovery_rejects_unreviewed_extension(before: str, after: str) -> None:
    """Actual new protocol members, variants, exports and aliases change the guard."""
    assert python_surface(before) != python_surface(after)


@pytest.mark.parametrize(
    "before,after",
    [
        (
            "pub trait Game { fn legal(&self); }",
            "pub trait Game { fn legal(&self); fn reverse(&self); }",
        ),
        ("pub enum Variant { T }", "pub enum Variant { T, D }"),
        ("pub mod nim;", "pub mod nim; pub mod new_game;"),
        ("pub use geometry::{Action};", "pub use geometry::{Action, Point};"),
        ("impl Game for Nim {}", "impl Game for Nim {}\nimpl Game for NewGame {}"),
    ],
)
def test_rust_discovery_rejects_unreviewed_extension(before: str, after: str) -> None:
    """Actual Rust contracts and game implementations require a support decision."""
    assert rust_surface(before) != rust_surface(after)


def test_function_body_change_does_not_invent_new_capability() -> None:
    """Behavioral fixtures own implementation changes; the inventory owns the API."""
    assert python_surface("def value(): return 1") == python_surface(
        "def value(): return 2"
    )
    assert rust_surface("pub fn value() -> u8 { 1 }") == rust_surface(
        "pub fn value() -> u8 { 2 }"
    )
