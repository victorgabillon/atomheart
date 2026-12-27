//! Immutable Morpion Solitaire 5T/5D, exact coordinate identity and rooted D4.
//! Raw numeric action order is explicit; representative enumeration is opt-in.
mod codec;
mod geometry;
use geometry::offset;
pub use geometry::{Action, Direction, Line, Point, Symmetry};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};
use valanga::{Game, Solo, Status, Transition};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Variant {
    Touching5T,
    Disjoint5D,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MorpionError {
    InvalidAction,
    InvalidGeometry,
    InvalidEncoding,
}
impl fmt::Display for MorpionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidAction => "illegal Morpion action",
            Self::InvalidGeometry => "inconsistent Morpion geometry",
            Self::InvalidEncoding => "invalid Morpion state encoding",
        })
    }
}
impl Error for MorpionError {}

/// Exact identity, never just dots or a digest. Fields are read through accessors.
/// Ordering is variant, played lines, then points; rooted canonicalization uses
/// this order so reachable fixed-start canonical lines agree with Python.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Identity {
    variant: Variant,
    lines: Vec<Line>,
    points: Vec<Point>,
}
impl Identity {
    pub fn variant(&self) -> Variant {
        self.variant
    }
    pub fn points(&self) -> &[Point] {
        &self.points
    }
    pub fn played_lines(&self) -> &[Line] {
        &self.lines
    }
}

/// Derived usage and ordered legal inventory belong to this immutable value.
/// No hidden shared caches, mutation or global coordinates are used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    identity: Identity,
    usage: BTreeMap<(Point, Direction), u8>,
    legal: Vec<Action>,
}
#[derive(Debug)]
pub struct CanonicalState {
    pub state: State,
    pub to_canonical: Symmetry,
}

impl State {
    pub fn initial(variant: Variant) -> Self {
        let corners: [Point; 12] = [
            (-2, 4),
            (1, 4),
            (1, 1),
            (4, 1),
            (4, -2),
            (1, -2),
            (1, -5),
            (-2, -5),
            (-2, -2),
            (-5, -2),
            (-5, 1),
            (-2, 1),
        ];
        let mut points = BTreeSet::new();
        for i in 0..corners.len() {
            let (x, y) = corners[i];
            let (xx, yy) = corners[(i + 1) % corners.len()];
            let (dx, dy) = ((xx - x).signum(), (yy - y).signum());
            for step in 0..4 {
                points.insert((x + step * dx, y + step * dy));
            }
        }
        Self::from_geometry(variant, points, []).expect("valid standard cross")
    }
    /// Validate complete geometry and derive legal actions. This accepts handbuilt
    /// positions; it does not claim that they are reachable from the Greek cross.
    /// Duplicate dots/lines, absent line dots and incompatible line sharing fail.
    pub fn from_geometry(
        variant: Variant,
        points: impl IntoIterator<Item = Point>,
        lines: impl IntoIterator<Item = Line>,
    ) -> Result<Self, MorpionError> {
        let mut points: Vec<_> = points.into_iter().collect();
        points.sort_unstable();
        let mut lines: Vec<_> = lines.into_iter().collect();
        lines.sort_unstable();
        if points.windows(2).any(|p| p[0] == p[1]) || lines.windows(2).any(|p| p[0] == p[1]) {
            return Err(MorpionError::InvalidGeometry);
        }
        let mut state = Self {
            identity: Identity {
                variant,
                lines,
                points,
            },
            usage: BTreeMap::new(),
            legal: Vec::new(),
        };
        for line in &state.identity.lines {
            if line
                .points()
                .iter()
                .any(|point| state.identity.points.binary_search(point).is_err())
                || !compatible_usage(variant, &state.usage, *line)
            {
                return Err(MorpionError::InvalidGeometry);
            }
            add_usage(&mut state.usage, *line);
        }
        // Point anchors bound work by geometry size even for very sparse coordinates.
        for (direction, start) in anchored_candidates(state.points().iter().copied()) {
            if let Some(action) = state.candidate(direction, start) {
                state.legal.push(action);
            }
        }
        state.legal.sort_unstable();
        Ok(state)
    }
    pub fn identity(&self) -> Identity {
        self.identity.clone()
    }
    pub fn variant(&self) -> Variant {
        self.identity.variant
    }
    pub fn points(&self) -> &[Point] {
        &self.identity.points
    }
    pub fn played_lines(&self) -> &[Line] {
        &self.identity.lines
    }
    pub fn move_count(&self) -> usize {
        self.identity.lines.len()
    }
    pub fn legal_actions(&self) -> &[Action] {
        &self.legal
    }
    pub fn is_terminal(&self) -> bool {
        self.legal.is_empty()
    }
    fn candidate(&self, direction: Direction, start: Point) -> Option<Action> {
        let line = Action::new(direction, start, 0).ok()?.line();
        let mut missing = None;
        for (i, p) in line.points().into_iter().enumerate() {
            if self.points().binary_search(&p).is_err() {
                if missing.is_some() {
                    return None;
                }
                missing = Some(i as u8);
            }
        }
        if !compatible_usage(self.variant(), &self.usage, line) {
            return None;
        }
        Action::new(direction, start, missing?).ok()
    }
    /// Independent legality oracle: occupied-point membership and pairwise line
    /// intersections, without the directional-usage cache or legal inventory.
    pub fn is_legal_reference(&self, action: Action) -> bool {
        let points = action.points();
        if points.iter().enumerate().any(|(i, p)| {
            self.points().binary_search(p).is_ok() == (i == usize::from(action.missing_index()))
        }) {
            return false;
        }
        self.played_lines().iter().all(|line| {
            if line.direction() != action.direction() {
                return true;
            }
            let previous = line.points();
            points.iter().enumerate().all(|(i, p)| {
                previous.iter().enumerate().all(|(j, q)| {
                    p != q || (self.variant() == Variant::Touching5T && endpoint(i) && endpoint(j))
                })
            })
        })
    }
    /// Complete slow reference, scanning the bounding rectangle for ordinary
    /// positions. Above one million starts it switches to all occupied-point
    /// anchors, retaining independent line-intersection legality. Candidate lines
    /// extending outside i32 are excluded from this finite-coordinate profile.
    pub fn reference_actions(&self) -> Vec<Action> {
        if self.points().is_empty() {
            return Vec::new();
        }
        let minx = i64::from(self.points().iter().map(|p| p.0).min().unwrap()) - 4;
        let maxx = i64::from(self.points().iter().map(|p| p.0).max().unwrap()) + 4;
        let miny = i64::from(self.points().iter().map(|p| p.1).min().unwrap()) - 4;
        let maxy = i64::from(self.points().iter().map(|p| p.1).max().unwrap()) + 4;
        let mut result = Vec::new();
        let mut inspect = |direction, start| {
            let Ok(candidate) = Action::new(direction, start, 0) else {
                return;
            };
            let missing: Vec<_> = candidate
                .points()
                .into_iter()
                .enumerate()
                .filter(|(_, p)| self.points().binary_search(p).is_err())
                .map(|(i, _)| i as u8)
                .collect();
            if missing.len() == 1 {
                let action = Action::new(direction, start, missing[0]).expect("checked geometry");
                if self.is_legal_reference(action) {
                    result.push(action);
                }
            }
        };
        if (maxx - minx + 1) as u128 * (maxy - miny + 1) as u128 <= 1_000_000 {
            for direction in Direction::ALL {
                for x in minx..=maxx {
                    for y in miny..=maxy {
                        if let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) {
                            inspect(direction, (x, y));
                        }
                    }
                }
            }
        } else {
            for (direction, start) in anchored_candidates(self.points().iter().copied()) {
                inspect(direction, start);
            }
        }
        result.sort_unstable();
        result
    }
    pub fn play(&self, action: Action) -> Result<Self, MorpionError> {
        if self.legal.binary_search(&action).is_err() {
            return Err(MorpionError::InvalidAction);
        }
        let mut next = Self {
            identity: self.identity.clone(),
            usage: self.usage.clone(),
            legal: Vec::new(),
        };
        next.identity.points.push(action.missing_point());
        next.identity.points.sort_unstable();
        next.identity.lines.push(action.line());
        next.identity.lines.sort_unstable();
        add_usage(&mut next.usage, action.line());
        // A new line can invalidate old actions; a new dot can create actions
        // only on the 20 five-point lines containing that dot.
        next.legal = self
            .legal
            .iter()
            .copied()
            .filter(|a| next.candidate(a.direction(), a.start()) == Some(*a))
            .collect();
        for (direction, start) in anchored_candidates([action.missing_point()]) {
            if let Some(candidate) = next.candidate(direction, start) {
                next.legal.push(candidate);
            }
        }
        next.legal.sort_unstable();
        next.legal.dedup();
        Ok(next)
    }
    /// Full reconstruction/reference generation for differential checks.
    pub fn play_reference(&self, action: Action) -> Result<Self, MorpionError> {
        if !self.is_legal_reference(action) {
            return Err(MorpionError::InvalidAction);
        }
        let mut points = self.points().to_vec();
        points.push(action.missing_point());
        let mut lines = self.played_lines().to_vec();
        lines.push(action.line());
        points.sort_unstable();
        lines.sort_unstable();
        let mut usage = BTreeMap::new();
        for line in &lines {
            add_usage(&mut usage, *line);
        }
        let mut next = Self {
            identity: Identity {
                variant: self.variant(),
                points,
                lines,
            },
            usage,
            legal: Vec::new(),
        };
        next.legal = next.reference_actions();
        Ok(next)
    }
    fn transformed_identity(&self, symmetry: Symmetry) -> Identity {
        let mut result = self.identity.clone();
        result
            .points
            .iter_mut()
            .for_each(|p| *p = symmetry.point(*p));
        result.points.sort_unstable();
        result.lines.iter_mut().for_each(|l| *l = symmetry.line(*l));
        result.lines.sort_unstable();
        result
    }
    pub fn transformed(&self, symmetry: Symmetry) -> Self {
        let identity = self.transformed_identity(symmetry);
        let mut usage = BTreeMap::new();
        for line in &identity.lines {
            add_usage(&mut usage, *line);
        }
        let mut legal: Vec<_> = self.legal.iter().map(|a| symmetry.action(*a)).collect();
        legal.sort_unstable();
        Self {
            identity,
            usage,
            legal,
        }
    }
    pub fn canonicalize(&self) -> CanonicalState {
        let symmetry = Symmetry::ALL
            .into_iter()
            .min_by_key(|s| self.transformed_identity(*s))
            .expect("eight symmetries");
        CanonicalState {
            state: self.transformed(symmetry),
            to_canonical: symmetry,
        }
    }
    pub fn stabilizer(&self) -> Vec<Symmetry> {
        Symmetry::ALL
            .into_iter()
            .filter(|s| self.transformed_identity(*s) == self.identity)
            .collect()
    }
    pub fn action_orbits(&self) -> Vec<Vec<Action>> {
        let stabilizer = self.stabilizer();
        let mut groups: BTreeMap<Action, Vec<Action>> = BTreeMap::new();
        for action in &self.legal {
            let key = stabilizer
                .iter()
                .map(|s| s.action(*action))
                .min()
                .expect("identity stabilizes state");
            groups.entry(key).or_default().push(*action);
        }
        groups.into_values().collect()
    }
    pub fn representatives(&self) -> Vec<Action> {
        self.action_orbits()
            .into_iter()
            .map(|orbit| orbit[0])
            .collect()
    }
}
fn endpoint(i: usize) -> bool {
    i == 0 || i == 4
}
fn compatible_usage(
    variant: Variant,
    usage: &BTreeMap<(Point, Direction), u8>,
    line: Line,
) -> bool {
    line.points()
        .iter()
        .enumerate()
        .all(|(i, p)| match usage.get(&(*p, line.direction())) {
            None => true,
            Some(have) => variant == Variant::Touching5T && *have == 1 && endpoint(i),
        })
}
fn add_usage(usage: &mut BTreeMap<(Point, Direction), u8>, line: Line) {
    for (i, p) in line.points().into_iter().enumerate() {
        *usage.entry((p, line.direction())).or_default() |= if endpoint(i) { 1 } else { 2 };
    }
}
fn anchored_candidates(points: impl IntoIterator<Item = Point>) -> BTreeSet<(Direction, Point)> {
    let mut candidates = BTreeSet::new();
    for p in points {
        for direction in Direction::ALL {
            for i in 0..5 {
                if let Some(start) = offset(p, direction, -i) {
                    candidates.insert((direction, start));
                }
            }
        }
    }
    candidates
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateMode {
    Raw,
    Canonical,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionMode {
    Raw,
    Representatives,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finished {
    pub moves: usize,
}
#[derive(Debug, Clone, Copy)]
pub struct Morpion {
    coordinates: CoordinateMode,
    actions: ActionMode,
}
#[derive(Debug)]
pub struct MappedTransition {
    pub state: State,
    pub to_child: Symmetry,
}
impl Morpion {
    pub fn new(coordinates: CoordinateMode, actions: ActionMode) -> Self {
        Self {
            coordinates,
            actions,
        }
    }
    pub fn coordinate_mode(self) -> CoordinateMode {
        self.coordinates
    }
    pub fn action_mode(self) -> ActionMode {
        self.actions
    }
    /// Accept any raw legal action, even when enumeration selects representatives.
    /// `to_child` maps the concrete successor into the stored child coordinates.
    pub fn transition_with_witness(
        &self,
        state: &State,
        action: &Action,
    ) -> Result<MappedTransition, MorpionError> {
        let state = state.play(*action)?;
        match self.coordinates {
            CoordinateMode::Raw => Ok(MappedTransition {
                state,
                to_child: Symmetry::IDENTITY,
            }),
            CoordinateMode::Canonical => {
                let canonical = state.canonicalize();
                Ok(MappedTransition {
                    state: canonical.state,
                    to_child: canonical.to_canonical,
                })
            }
        }
    }
}
impl Default for Morpion {
    fn default() -> Self {
        Self::new(CoordinateMode::Raw, ActionMode::Raw)
    }
}
impl Game for Morpion {
    type State = State;
    type Action = Action;
    type Key = Identity;
    type Player = Solo;
    type Outcome = Finished;
    type Error = MorpionError;
    fn identity(&self, state: &State) -> Identity {
        state.identity()
    }
    fn legal_actions(&self, state: &State, out: &mut Vec<Action>) -> Result<(), MorpionError> {
        out.clear();
        match self.actions {
            ActionMode::Raw => out.extend_from_slice(state.legal_actions()),
            ActionMode::Representatives => out.extend(state.representatives()),
        };
        Ok(())
    }
    fn status(&self, state: &State) -> Status<Solo, Finished> {
        if state.is_terminal() {
            Status::Terminal(Finished {
                moves: state.move_count(),
            })
        } else {
            Status::Active(Solo)
        }
    }
    fn transition(
        &self,
        state: &State,
        action: &Action,
    ) -> Result<Transition<State>, MorpionError> {
        Ok(Transition {
            state: self.transition_with_witness(state, action)?.state,
        })
    }
}
