"""State objects for Morpion Solitaire (5T / 5D)."""

from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from enum import StrEnum

import valanga

from .canonical import (
    Move,
    canonical_move_set_tag,
    canonical_state_hash,
    stable_json_int_hash,
)

Point = tuple[int, int]
Dir = tuple[int, int]
Segment = tuple[Point, Point]


class Variant(StrEnum):
    """Morpion Solitaire ruleset variant."""

    TOUCHING_5T = "5T"
    DISJOINT_5D = "5D"


class NonAxisAlignedSegmentError(ValueError):
    """Raised when a segment is not horizontal or vertical."""

    def __init__(self) -> None:
        """Initialize the error with the canonical Morpion constraint message."""
        super().__init__("Classic Morpion start only uses axis-aligned segments.")


def norm_seg(a: Point, b: Point) -> Segment:
    """Return a normalized unit segment with deterministic endpoint ordering."""
    return (a, b) if a <= b else (b, a)


def _points_on_axis_aligned_segment(start: Point, end: Point) -> set[Point]:
    """Enumerate all lattice points on one horizontal or vertical segment."""
    x0, y0 = start
    x1, y1 = end
    if x0 == x1:
        return {(x0, y) for y in range(min(y0, y1), max(y0, y1) + 1)}
    if y0 == y1:
        return {(x, y0) for x in range(min(x0, x1), max(x0, x1) + 1)}
    raise NonAxisAlignedSegmentError


def standard_initial_points_classic() -> frozenset[Point]:
    """Return the canonical 36-point Greek-cross start position."""
    outline_segments: tuple[Segment, ...] = (
        ((-2, 4), (1, 4)),
        ((1, 4), (1, 1)),
        ((1, 1), (4, 1)),
        ((4, 1), (4, -2)),
        ((4, -2), (1, -2)),
        ((1, -2), (1, -5)),
        ((1, -5), (-2, -5)),
        ((-2, -5), (-2, -2)),
        ((-2, -2), (-5, -2)),
        ((-5, -2), (-5, 1)),
        ((-5, 1), (-2, 1)),
        ((-2, 1), (-2, 4)),
    )
    points: set[Point] = set()
    for segment in outline_segments:
        points.update(_points_on_axis_aligned_segment(*segment))
    return frozenset(points)


def standard_initial_points_a4() -> frozenset[Point]:
    """Return the standard 36-point ``A4`` Greek-cross start position."""
    return standard_initial_points_classic()


@dataclass(frozen=True, slots=True)
class MorpionState(valanga.State):
    """Immutable Morpion state."""

    points: frozenset[Point]
    used_unit_segments: frozenset[Segment]
    dir_usage: Mapping[tuple[Point, int], int]
    played_moves: frozenset[Move] = field(default_factory=frozenset[Move])
    moves: int = 0
    variant: Variant = Variant.TOUCHING_5T
    # Derived raw actions only: never part of identity, repr or checkpoint data.
    # Tuples retained from the parent share their action objects with children.
    _legal_actions: tuple[tuple[int, int, int, int], ...] | None = field(
        default=None, init=False, repr=False, compare=False
    )

    def __getstate__(self) -> list[object]:
        """Keep the original six-field pickle shape, excluding derived actions."""
        return [
            self.points,
            self.used_unit_segments,
            self.dir_usage,
            self.played_moves,
            self.moves,
            self.variant,
        ]

    def __setstate__(self, values: Sequence[object]) -> None:
        """Restore old and new pickles with an unmaterialized action inventory."""
        for name, value in zip(
            (
                "points",
                "used_unit_segments",
                "dir_usage",
                "played_moves",
                "moves",
                "variant",
            ),
            values,
            strict=True,
        ):
            object.__setattr__(self, name, value)
        object.__setattr__(self, "_legal_actions", None)

    @property
    def tag(self) -> int:
        """Return the D4-invariant state tag for the fixed start."""
        return self.canonical_hash

    @property
    def canonical_tag(self) -> tuple[Move, ...]:
        """Return the rooted D4-invariant move-set tag for the fixed start."""
        return canonical_move_set_tag(self.played_moves)

    @property
    def canonical_hash(self) -> int:
        """Return the stable hash of the canonical rooted state identity."""
        return canonical_state_hash(
            variant_value=self.variant.value,
            canonical_tag=self.canonical_tag,
        )

    @property
    def _legacy_geometry_tag(self) -> int:
        """Return the stable pre-refactor geometry-based state hash."""
        return stable_json_int_hash(
            {
                "dir_usage": tuple(sorted(self.dir_usage.items())),
                "moves": self.moves,
                "points": tuple(sorted(self.points)),
                "used_unit_segments": tuple(sorted(self.used_unit_segments)),
                "variant": self.variant.value,
            }
        )

    def is_game_over(self) -> bool:
        """Return a conservative game-over flag.

        Dynamics computes terminal state exactly by checking legal actions.
        """
        return False

    def pprint(self) -> str:
        """Pretty-print the occupied-point grid."""
        if not self.points:
            return "<empty>"

        xs = [p[0] for p in self.points]
        ys = [p[1] for p in self.points]
        minx, maxx = min(xs), max(xs)
        miny, maxy = min(ys), max(ys)

        lines: list[str] = []
        for y in range(maxy, miny - 1, -1):
            row = ["X" if (x, y) in self.points else "." for x in range(minx, maxx + 1)]
            lines.append("".join(row))
        return "\n".join(lines)


def initial_state(variant: Variant = Variant.TOUCHING_5T) -> MorpionState:
    """Build the default Morpion initial state."""
    return MorpionState(
        points=standard_initial_points_a4(),
        used_unit_segments=frozenset(),
        dir_usage={},
        played_moves=frozenset[Move](),
        moves=0,
        variant=variant,
    )
