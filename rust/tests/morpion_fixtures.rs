use atomheart::morpion::{Action, Line, State, Variant};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn canonical_representative_graph_layers() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../specs/fixtures/morpion-v1.json")).unwrap();
    for (name, variant) in [("5T", Variant::Touching5T), ("5D", Variant::Disjoint5D)] {
        let initial = State::initial(variant).canonicalize().state;
        let mut frontier = BTreeMap::from([(initial.identity(), initial)]);
        let mut seen: BTreeSet<_> = frontier.keys().cloned().collect();
        let mut edges = 0_u64;
        let expected = fixture["canonical_representative_graph_layers"][name]
            .as_array()
            .unwrap();
        for (depth, layer) in expected.iter().enumerate() {
            if depth > 0 {
                let mut following = BTreeMap::new();
                for state in frontier.values() {
                    assert_eq!(state.legal_actions(), state.reference_actions());
                    for action in state.representatives() {
                        let child = state.play(action).unwrap().canonicalize().state;
                        edges += 1;
                        if seen.insert(child.identity()) {
                            following.insert(child.identity(), child);
                        }
                    }
                }
                frontier = following;
            }
            assert_eq!(layer["depth"].as_u64().unwrap(), depth as u64);
            assert_eq!(layer["nodes"].as_u64().unwrap(), seen.len() as u64);
            assert_eq!(layer["edges"].as_u64().unwrap(), edges);
        }
    }
}

fn actions(value: &Value) -> Vec<Action> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            Action::from_tuple((
                a[0].as_u64().unwrap() as u8,
                a[1].as_i64().unwrap() as i32,
                a[2].as_i64().unwrap() as i32,
                a[3].as_u64().unwrap() as u8,
            ))
            .unwrap()
        })
        .collect()
}
fn lines(value: &Value) -> Vec<Line> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            Line::new(
                (l[0].as_i64().unwrap() as i32, l[1].as_i64().unwrap() as i32),
                (l[2].as_i64().unwrap() as i32, l[3].as_i64().unwrap() as i32),
            )
            .unwrap()
        })
        .collect()
}
#[test]
fn shared_python_oracle_fixtures() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../specs/fixtures/morpion-v1.json")).unwrap();
    let points: Vec<_> = fixture["initial"]["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p[0].as_i64().unwrap() as i32, p[1].as_i64().unwrap() as i32))
        .collect();
    for (name, variant) in [("5T", Variant::Touching5T), ("5D", Variant::Disjoint5D)] {
        let initial = State::initial(variant);
        assert_eq!(initial.points(), points);
        assert_eq!(
            initial.legal_actions(),
            actions(&fixture["initial"]["raw_actions"])
        );
        let orbits: Vec<_> = fixture["initial"]["orbits"]
            .as_array()
            .unwrap()
            .iter()
            .map(actions)
            .collect();
        assert_eq!(initial.action_orbits(), orbits);
        assert_eq!(
            initial.points().len() as u64,
            fixture["counts"][name]["points"].as_u64().unwrap()
        );
        assert_eq!(
            initial.legal_actions().len() as u64,
            fixture["counts"][name]["raw_first_moves"].as_u64().unwrap()
        );
        assert_eq!(
            initial.representatives().len() as u64,
            fixture["counts"][name]["representatives"].as_u64().unwrap()
        );
    }
    let witness = &fixture["witnesses"]["same_dots_different_lines"];
    let replay = |sequence: &Value| {
        actions(sequence)
            .into_iter()
            .fold(State::initial(Variant::Touching5T), |state, action| {
                state.play(action).unwrap()
            })
    };
    let a = replay(&witness["sequence_a"]);
    let b = replay(&witness["sequence_b"]);
    assert_eq!(a.points(), b.points());
    assert_ne!(a.identity(), b.identity());
    assert_eq!(a.played_lines(), lines(&witness["lines_a"]));
    assert_eq!(b.played_lines(), lines(&witness["lines_b"]));
    assert_eq!(
        a.canonicalize().state.played_lines(),
        lines(&witness["canonical_lines_a"])
    );
    assert_eq!(
        b.canonicalize().state.played_lines(),
        lines(&witness["canonical_lines_b"])
    );
    for sequence in fixture["witnesses"]["all_5T_only_two_move_sequences"]
        .as_array()
        .unwrap()
    {
        let sequence = actions(sequence);
        assert!(
            State::initial(Variant::Touching5T)
                .play(sequence[0])
                .unwrap()
                .play(sequence[1])
                .is_ok()
        );
        assert!(
            State::initial(Variant::Disjoint5D)
                .play(sequence[0])
                .unwrap()
                .play(sequence[1])
                .is_err()
        );
    }
    for path in fixture["interior_paths"].as_array().unwrap() {
        let variant = match path["variant"].as_str().unwrap() {
            "5T" => Variant::Touching5T,
            "5D" => Variant::Disjoint5D,
            _ => panic!("fixture variant"),
        };
        let mut state = State::initial(variant);
        for (i, action) in actions(&path["actions"]).into_iter().enumerate() {
            let next = state.play(action).unwrap();
            let created = next
                .legal_actions()
                .iter()
                .filter(|a| state.legal_actions().binary_search(a).is_err())
                .count();
            let removed = state
                .legal_actions()
                .iter()
                .filter(|a| next.legal_actions().binary_search(a).is_err())
                .count();
            assert_eq!(
                created as u64,
                path["inventory_changes"][i]["created"].as_u64().unwrap()
            );
            assert_eq!(
                removed as u64,
                path["inventory_changes"][i]["removed"].as_u64().unwrap()
            );
            assert_eq!(next.legal_actions(), next.reference_actions());
            state = next;
        }
        assert_eq!(state.legal_actions(), actions(&path["final_legal_actions"]));
        assert_eq!(
            state.canonicalize().state.played_lines(),
            lines(&path["canonical_lines"])
        );
        assert_eq!(
            state
                .stabilizer()
                .iter()
                .map(|s| u64::from(s.index()))
                .collect::<Vec<_>>(),
            path["stabilizer"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i.as_u64().unwrap())
                .collect::<Vec<_>>()
        );
    }
}
