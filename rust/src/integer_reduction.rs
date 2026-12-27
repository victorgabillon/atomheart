//! Positive integer reduction: decrement, or halve an even value; one is terminal.
use std::{error::Error, fmt, num::NonZeroU64};
use valanga::{Game, Solo, Status, Transition};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct State(NonZeroU64);

impl State {
    pub fn new(value: u64) -> Result<Self, IllegalAction> {
        NonZeroU64::new(value).map(Self).ok_or(IllegalAction)
    }
    pub fn value(self) -> u64 {
        self.0.get()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Dec1,
    Half,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Dec1 => "dec1",
            Self::Half => "half",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReachedOne;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllegalAction;
impl fmt::Display for IllegalAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a positive state and a legal integer-reduction action")
    }
}
impl Error for IllegalAction {}

#[derive(Debug, Default)]
pub struct IntegerReduction;

impl Game for IntegerReduction {
    type State = State;
    type Action = Action;
    type Key = u64;
    type Player = Solo;
    type Outcome = ReachedOne;
    type Error = IllegalAction;

    fn identity(&self, state: &State) -> u64 {
        state.value()
    }
    fn status(&self, state: &State) -> Status<Solo, ReachedOne> {
        if state.value() == 1 {
            Status::Terminal(ReachedOne)
        } else {
            Status::Active(Solo)
        }
    }
    fn legal_actions(&self, state: &State, out: &mut Vec<Action>) -> Result<(), IllegalAction> {
        out.clear();
        if state.value() > 1 {
            out.push(Action::Dec1);
            if state.value().is_multiple_of(2) {
                out.push(Action::Half);
            }
        }
        Ok(())
    }
    fn transition(
        &self,
        state: &State,
        action: &Action,
    ) -> Result<Transition<State>, IllegalAction> {
        let next = match (state.value(), action) {
            (n, Action::Dec1) if n > 1 => n - 1,
            (n, Action::Half) if n > 1 && n.is_multiple_of(2) => n / 2,
            _ => return Err(IllegalAction),
        };
        Ok(Transition {
            state: State::new(next)?,
        })
    }
}
