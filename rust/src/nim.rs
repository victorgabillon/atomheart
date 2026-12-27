//! Single-pile normal-play Nim: take one, two or three; the last mover wins.
use std::{error::Error, fmt};
use valanga::{Game, Status, Transition};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Player {
    White,
    Black,
}
impl Player {
    pub fn other(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

/// The turn is part of exact state identity, including at the empty pile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct State {
    stones: u64,
    turn: Player,
}
impl State {
    pub fn new(stones: u64, turn: Player) -> Self {
        Self { stones, turn }
    }
    pub fn stones(self) -> u64 {
        self.stones
    }
    pub fn turn(self) -> Player {
        self.turn
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Take1 = 1,
    Take2 = 2,
    Take3 = 3,
}
impl Action {
    pub fn amount(self) -> u64 {
        self as u64
    }
}
impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.amount())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Winner(pub Player);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllegalAction;
impl fmt::Display for IllegalAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("cannot take more stones than remain")
    }
}
impl Error for IllegalAction {}
#[derive(Debug, Default)]
pub struct Nim;
impl Game for Nim {
    type State = State;
    type Action = Action;
    type Key = (u64, Player);
    type Player = Player;
    type Outcome = Winner;
    type Error = IllegalAction;
    fn identity(&self, state: &State) -> Self::Key {
        (state.stones, state.turn)
    }
    fn status(&self, state: &State) -> Status<Player, Winner> {
        if state.stones == 0 {
            Status::Terminal(Winner(state.turn.other()))
        } else {
            Status::Active(state.turn)
        }
    }
    fn legal_actions(&self, state: &State, out: &mut Vec<Action>) -> Result<(), IllegalAction> {
        out.clear();
        out.extend(
            [Action::Take1, Action::Take2, Action::Take3]
                .into_iter()
                .filter(|a| a.amount() <= state.stones),
        );
        Ok(())
    }
    fn transition(
        &self,
        state: &State,
        action: &Action,
    ) -> Result<Transition<State>, IllegalAction> {
        let stones = state
            .stones
            .checked_sub(action.amount())
            .ok_or(IllegalAction)?;
        Ok(Transition {
            state: State::new(stones, state.turn.other()),
        })
    }
}

impl valanga::StateCodec for Nim {
    type DecodeError = IllegalAction;
    fn codec_id(&self) -> &'static str {
        "atomheart/nim/take-1-3/u64/v1"
    }
    fn encode_state(&self, state: &State) -> Vec<u8> {
        self.encode_identity(&self.identity(state))
    }
    fn decode_state(&self, bytes: &[u8]) -> Result<State, IllegalAction> {
        if bytes.len() != 9 {
            return Err(IllegalAction);
        }
        let turn = match bytes[8] {
            0 => Player::White,
            1 => Player::Black,
            _ => return Err(IllegalAction),
        };
        Ok(State::new(
            u64::from_le_bytes(bytes[..8].try_into().map_err(|_| IllegalAction)?),
            turn,
        ))
    }
    fn encode_identity(&self, key: &(u64, Player)) -> Vec<u8> {
        let mut bytes = key.0.to_le_bytes().to_vec();
        bytes.push(match key.1 {
            Player::White => 0,
            Player::Black => 1,
        });
        bytes
    }
    fn encode_action(&self, action: &Action) -> Vec<u8> {
        vec![action.amount() as u8]
    }
}
