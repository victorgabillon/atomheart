use atomheart::integer_reduction::{Action, IntegerReduction, State};
use valanga::{Game, Status};

#[test]
fn shared_integer_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../specs/fixtures/integer-reduction-v1.json"
    ))
    .unwrap();
    let game = IntegerReduction;
    for case in fixture["cases"].as_array().unwrap() {
        let n = case["state"].as_str().unwrap().parse().unwrap();
        let state = State::new(n).unwrap();
        assert_eq!(game.identity(&state), n);
        assert_eq!(
            matches!(game.status(&state), Status::Terminal(_)),
            case["terminal"].as_bool().unwrap()
        );
        let mut actions = vec![Action::Half];
        game.legal_actions(&state, &mut actions).unwrap();
        let actual: Vec<_> = actions
            .iter()
            .map(|action| {
                let next = game.transition(&state, action).unwrap().state;
                vec![action.to_string(), next.value().to_string()]
            })
            .collect();
        assert_eq!(serde_json::to_value(actual).unwrap(), case["transitions"]);
        assert_eq!(state.value(), n);
    }
    assert!(State::new(0).is_err());
    assert!(
        game.transition(&State::new(3).unwrap(), &Action::Half)
            .is_err()
    );
    assert!(
        game.transition(&State::new(1).unwrap(), &Action::Dec1)
            .is_err()
    );
}
