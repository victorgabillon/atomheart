"""Independent fixed-start Morpion reference using direct line intersections.

This module deliberately imports no production game code. Candidate completeness
comes from anchoring every line at each occupied point in all five offsets.
Whole-line intersections implement the sharing rules independently of the
production engine's segment inventory and directional-usage bitmasks.
"""

from dataclasses import dataclass

type Point = tuple[int, int]
type Action = tuple[int, int, int, int]
type Line = tuple[int, int, int, int]
type Points5 = tuple[Point, Point, Point, Point, Point]

DIRECTIONS: tuple[Point, ...] = ((1, 0), (0, 1), (1, 1), (1, -1))
# Matrices act on odd doubled coordinates about (-1/2, -1/2).
MATRICES: tuple[tuple[int, int, int, int], ...] = (
    (1, 0, 0, 1),
    (0, -1, 1, 0),
    (-1, 0, 0, -1),
    (0, 1, -1, 0),
    (1, 0, 0, -1),
    (-1, 0, 0, 1),
    (0, 1, 1, 0),
    (0, -1, -1, 0),
)


@dataclass(frozen=True)
class State:
    """Immutable point and whole-line sets with an explicit variant."""

    variant: str
    points: frozenset[Point]
    lines: frozenset[Line]


def initial(variant: str) -> State:
    """Build the cross outline from independent centered-coordinate inequalities."""
    assert variant in ("5T", "5D")
    points: set[Point] = set()
    for x in range(-5, 5):
        for y in range(-5, 5):
            low, high = sorted((abs(2 * x + 1), abs(2 * y + 1)))
            if (high == 9 and low <= 3) or (low == 3 and high <= 9):
                points.add((x, y))
    return State(variant, frozenset(points), frozenset())


def geometry(action: Action) -> Points5:
    """Expand a canonical action to its five ordered lattice points."""
    direction, x, y, missing = action
    assert direction in range(4) and missing in range(5)
    dx, dy = DIRECTIONS[direction]
    return (
        (x, y),
        (x + dx, y + dy),
        (x + 2 * dx, y + 2 * dy),
        (x + 3 * dx, y + 3 * dy),
        (x + 4 * dx, y + 4 * dy),
    )


def line_points(line: Line) -> Points5:
    """Expand canonical endpoints, rejecting non-Morpion geometry."""
    x, y, ex, ey = line
    dx, dy = (ex - x) // 4, (ey - y) // 4
    assert (dx, dy) in DIRECTIONS and (ex - x, ey - y) == (4 * dx, 4 * dy)
    return geometry((DIRECTIONS.index((dx, dy)), x, y, 0))


def legal(state: State, action: Action) -> bool:
    """Require one missing point and variant-correct whole-line intersections."""
    points = geometry(action)
    missing = [i for i, point in enumerate(points) if point not in state.points]
    if missing != [action[3]]:
        return False
    direction = DIRECTIONS[action[0]]
    for line in state.lines:
        old = line_points(line)
        old_direction = (old[1][0] - old[0][0], old[1][1] - old[0][1])
        if old_direction != direction:
            continue
        common = set(points).intersection(old)
        if not common:
            continue
        if state.variant == "5D":
            return False
        # 5T permits one shared endpoint, never shared interiors or segments.
        endpoints = {points[0], points[-1]} & {old[0], old[-1]}
        if len(common) != 1 or not common <= endpoints:
            return False
    return True


def actions(state: State) -> tuple[Action, ...]:
    """Enumerate all candidates incident to occupied points and test exactly."""
    candidates: set[tuple[int, int, int]] = set()
    for direction, (dx, dy) in enumerate(DIRECTIONS):
        for x, y in state.points:
            for offset in range(5):
                candidates.add((direction, x - offset * dx, y - offset * dy))
    result: list[Action] = []
    for direction, x, y in candidates:
        points = geometry((direction, x, y, 0))
        missing = [i for i, point in enumerate(points) if point not in state.points]
        if len(missing) == 1:
            action = (direction, x, y, missing[0])
            if legal(state, action):
                result.append(action)
    return tuple(sorted(result))


def step(state: State, action: Action) -> State:
    """Apply one verified action without mutating its parent."""
    assert legal(state, action)
    points = geometry(action)
    line = (*points[0], *points[-1])
    return State(
        state.variant,
        state.points | {points[action[3]]},
        state.lines | {line},
    )


def transform_point(point: Point, symmetry: int) -> Point:
    """Transform about the fixed half-integer center using a matrix."""
    x, y = (2 * point[0] + 1, 2 * point[1] + 1)
    a, b, c, d = MATRICES[symmetry]
    return ((a * x + b * y - 1) // 2, (c * x + d * y - 1) // 2)


def transform_line(line: Line, symmetry: int) -> Line:
    """Transform and lexicographically normalize whole-line endpoints."""
    ends = sorted(
        (
            transform_point((line[0], line[1]), symmetry),
            transform_point((line[2], line[3]), symmetry),
        )
    )
    return (*ends[0], *ends[1])


def transform_action(action: Action, symmetry: int) -> Action:
    """Transport the line and its missing point through one rooted symmetry."""
    old = geometry(action)
    points = {transform_point(point, symmetry) for point in old}
    missing = transform_point(old[action[3]], symmetry)
    x, y = min(points)
    candidates: list[Action] = []
    for direction in range(4):
        ordered = geometry((direction, x, y, 0))
        if set(ordered) == points:
            candidates.append((direction, x, y, ordered.index(missing)))
    assert len(candidates) == 1
    return candidates[0]


def canonical_lines(state: State) -> tuple[Line, ...]:
    """Return the least rooted transformed whole-line set without translation."""
    return min(
        tuple(sorted(transform_line(line, symmetry) for line in state.lines))
        for symmetry in range(8)
    )


def stabilizer(state: State) -> tuple[int, ...]:
    """Keep precisely the rooted transforms preserving both points and lines."""
    return tuple(
        symmetry
        for symmetry in range(8)
        if frozenset(transform_point(point, symmetry) for point in state.points)
        == state.points
        and frozenset(transform_line(line, symmetry) for line in state.lines)
        == state.lines
    )


def orbits(state: State) -> tuple[tuple[Action, ...], ...]:
    """Partition raw legal actions by the state's exact rooted stabilizer."""
    groups: dict[Action, list[Action]] = {}
    symmetries = stabilizer(state)
    for action in actions(state):
        key = min(transform_action(action, symmetry) for symmetry in symmetries)
        groups.setdefault(key, []).append(action)
    return tuple(tuple(sorted(group)) for _, group in sorted(groups.items()))
