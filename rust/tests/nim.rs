use atomheart::nim::{Action, Nim, Player, State, Winner};
use valanga::{Game, Status};

#[test]
fn shared_rules_and_side_qualified_identity() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../specs/fixtures/nim-v1.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let stones = case["stones"].as_str().unwrap().parse().unwrap();
        let turn = if case["turn"] == "white" {
            Player::White
        } else {
            Player::Black
        };
        let state = State::new(stones, turn);
        assert_ne!(
            Nim.identity(&state),
            Nim.identity(&State::new(stones, turn.other()))
        );
        let mut actions = vec![];
        Nim.legal_actions(&state, &mut actions).unwrap();
        assert_eq!(
            serde_json::to_value(actions.iter().map(|a| a.amount()).collect::<Vec<_>>()).unwrap(),
            case["actions"]
        );
        for action in actions {
            let next = Nim.transition(&state, &action).unwrap().state;
            assert_eq!(
                Nim.identity(&next),
                (stones - action.amount(), turn.other())
            );
            if next.stones() == 0 {
                assert_eq!(Nim.status(&next), Status::Terminal(Winner(turn)));
            }
        }
        if stones == 0 {
            assert_eq!(Nim.status(&state), Status::Terminal(Winner(turn.other())));
        }
        assert_eq!(state, State::new(stones, turn));
    }
    assert!(
        Nim.transition(&State::new(0, Player::White), &Action::Take1)
            .is_err()
    );
    assert!(
        Nim.transition(&State::new(1, Player::Black), &Action::Take2)
            .is_err()
    );
    assert_eq!(
        Nim.transition(&State::new(u64::MAX, Player::Black), &Action::Take3)
            .unwrap()
            .state
            .stones(),
        u64::MAX - 3
    );
}
