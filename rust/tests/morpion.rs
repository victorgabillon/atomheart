use atomheart::morpion::{
    Action, ActionMode, CoordinateMode, Direction, Line, Morpion, State, Symmetry, Variant,
};
use std::collections::BTreeSet;
use valanga::{Game, StateCodec, Status};

fn action(d: u8, x: i32, y: i32, m: u8) -> Action {
    Action::from_tuple((d, x, y, m)).unwrap()
}

#[test]
fn complete_two_ply_geometry_and_symmetry_counts() {
    for (variant, expected) in [
        (Variant::Touching5T, (748, 374, 382, 56)),
        (Variant::Disjoint5D, (740, 374, 374, 55)),
    ] {
        let root = State::initial(variant);
        assert_eq!(root.points().len(), 36);
        assert_eq!(root.legal_actions(), root.reference_actions());
        assert_eq!(root.legal_actions().len(), 28);
        assert_eq!(root.stabilizer(), Symmetry::ALL);
        let mut sizes: Vec<_> = root.action_orbits().iter().map(Vec::len).collect();
        sizes.sort_unstable();
        assert_eq!(sizes, [4, 8, 8, 8]);
        let mut count = 0;
        let mut dots = BTreeSet::new();
        let mut exact = BTreeSet::new();
        let mut canonical = BTreeSet::new();
        for first in root.legal_actions() {
            let child = root.play(*first).unwrap();
            assert_eq!(child, root.play_reference(*first).unwrap());
            for second in child.legal_actions() {
                let grandchild = child.play(*second).unwrap();
                assert_eq!(grandchild.legal_actions(), grandchild.reference_actions());
                count += 1;
                dots.insert(grandchild.points().to_vec());
                exact.insert(grandchild.identity());
                canonical.insert(grandchild.canonicalize().state.identity());
            }
        }
        assert_eq!((count, dots.len(), exact.len(), canonical.len()), expected);
    }
}

#[test]
fn line_identity_sharing_and_rejected_geometry() {
    let points: Vec<_> = (0..8).map(|x| (x, 0)).collect();
    let line = Line::new((0, 0), (4, 0)).unwrap();
    let action = action(0, 4, 0, 4);
    let t = State::from_geometry(Variant::Touching5T, points.clone(), [line]).unwrap();
    let d = State::from_geometry(Variant::Disjoint5D, points.clone(), [line]).unwrap();
    assert!(t.play(action).is_ok());
    assert!(d.play(action).is_err());
    assert_ne!(t.identity(), d.identity());
    assert_ne!(
        t.identity(),
        State::from_geometry(Variant::Touching5T, points.clone(), [])
            .unwrap()
            .identity()
    );
    assert!(State::from_geometry(Variant::Touching5T, [(0, 0)], [line]).is_err());
    assert!(State::from_geometry(Variant::Touching5T, points.clone(), [line, line]).is_err());
    assert!(
        State::from_geometry(
            Variant::Touching5T,
            points,
            [line, Line::new((1, 0), (5, 0)).unwrap()]
        )
        .is_err()
    );
    assert!(Action::new(Direction::Horizontal, (i32::MAX, 0), 0).is_err());
    assert!(Action::from_tuple((4, 0, 0, 0)).is_err());
    assert!(Action::from_tuple((0, 0, 0, 5)).is_err());
    assert!(Line::new((i32::MIN, 0), (i32::MAX, 0)).is_err());
    let root = State::initial(Variant::Touching5T);
    let first = root.play(action_from((0, -5, -2, 4))).unwrap();
    let a = first.play(action_from((0, -1, -2, 1))).unwrap();
    let b = first.play(action_from((0, 0, -2, 0))).unwrap();
    assert_eq!(a.points(), b.points());
    assert_ne!(a.identity(), b.identity());
}
fn action_from(tuple: (u8, i32, i32, u8)) -> Action {
    Action::from_tuple(tuple).unwrap()
}

#[test]
fn rooted_group_actions_interior_equivariance_and_witnesses() {
    for left in Symmetry::ALL {
        for p in [(0, 0), (3, -7), (i32::MIN, i32::MAX)] {
            assert_eq!(left.inverse().point(left.point(p)), p);
        }
        for right in Symmetry::ALL {
            for p in [(-17, 11), (0, 0)] {
                assert_eq!(left.then(right).point(p), right.point(left.point(p)));
            }
        }
        for direction in Direction::ALL {
            for missing in 0..5 {
                let a = Action::new(direction, (-4, 7), missing).unwrap();
                assert_eq!(left.inverse().action(left.action(a)), a);
            }
        }
    }
    for variant in [Variant::Touching5T, Variant::Disjoint5D] {
        let mut state = State::initial(variant);
        let game = Morpion::new(CoordinateMode::Canonical, ActionMode::Raw);
        for step in 0..12 {
            let selected = state.legal_actions()[(step * 7) % state.legal_actions().len()];
            for symmetry in Symmetry::ALL {
                let transformed = state.transformed(symmetry);
                let mapped = transformed.play(symmetry.action(selected)).unwrap();
                assert_eq!(mapped, state.play(selected).unwrap().transformed(symmetry));
                assert_eq!(mapped.legal_actions(), mapped.reference_actions());
                assert_eq!(
                    mapped.canonicalize().state.identity(),
                    state
                        .play(selected)
                        .unwrap()
                        .canonicalize()
                        .state
                        .identity()
                );
            }
            let witness = game.transition_with_witness(&state, &selected).unwrap();
            assert_eq!(
                state.play(selected).unwrap().transformed(witness.to_child),
                witness.state
            );
            assert_eq!(
                witness.state.transformed(witness.to_child.inverse()),
                state.play(selected).unwrap()
            );
            state = state.play(selected).unwrap();
        }
    }
    // Full geometry, unlike a move-only tag, prevents false stabilizers on handbuilt states.
    let irregular =
        State::from_geometry(Variant::Touching5T, [(8, 2), (9, 2), (10, 2), (11, 2)], []).unwrap();
    assert_eq!(irregular.stabilizer(), [Symmetry::IDENTITY]);
    let shifted = State::from_geometry(
        Variant::Touching5T,
        [(18, 2), (19, 2), (20, 2), (21, 2)],
        [],
    )
    .unwrap();
    assert_ne!(
        irregular.canonicalize().state.identity(),
        shifted.canonicalize().state.identity()
    );
}

#[test]
fn incremental_inventory_creates_removes_and_reaches_terminal() {
    for variant in [Variant::Touching5T, Variant::Disjoint5D] {
        let mut state = State::initial(variant);
        let mut created = 0;
        let mut removed = 0;
        for _ in 0..150 {
            assert_eq!(state.legal_actions(), state.reference_actions());
            let Some(action) = state.legal_actions().first().copied() else {
                break;
            };
            let next = state.play(action).unwrap();
            created += next
                .legal_actions()
                .iter()
                .filter(|a| state.legal_actions().binary_search(a).is_err())
                .count();
            removed += state
                .legal_actions()
                .iter()
                .filter(|a| next.legal_actions().binary_search(a).is_err())
                .count();
            assert_eq!(next, state.play_reference(action).unwrap());
            state = next;
        }
        assert!(created > 0 && removed > 0);
        assert!(state.is_terminal());
        assert!(matches!(
            Morpion::default().status(&state),
            Status::Terminal(_)
        ));
        for symmetry in Symmetry::ALL {
            assert!(state.transformed(symmetry).is_terminal());
        }
    }
}

#[test]
fn codec_roundtrip_malformed_and_sparse_extreme_geometry() {
    for coordinates in [CoordinateMode::Raw, CoordinateMode::Canonical] {
        for actions in [ActionMode::Raw, ActionMode::Representatives] {
            let game = Morpion::new(coordinates, actions);
            for variant in [Variant::Touching5T, Variant::Disjoint5D] {
                let root = State::initial(variant);
                let child = game
                    .transition(&root, &root.legal_actions()[0])
                    .unwrap()
                    .state;
                for state in [root, child] {
                    let bytes = game.encode_state(&state);
                    assert_eq!(game.decode_state(&bytes).unwrap(), state);
                    for n in 0..bytes.len() {
                        assert!(game.decode_state(&bytes[..n]).is_err());
                    }
                    let mut trailing = bytes.clone();
                    trailing.push(0);
                    assert!(game.decode_state(&trailing).is_err());
                    let mut bad_variant = bytes.clone();
                    bad_variant[4] = 2;
                    assert!(game.decode_state(&bad_variant).is_err());
                    let mut duplicate = bytes.clone();
                    duplicate[29..37].copy_from_slice(&bytes[21..29]);
                    assert!(game.decode_state(&duplicate).is_err());
                    let mut wrong_count = bytes.clone();
                    wrong_count[5..13].fill(255);
                    assert!(game.decode_state(&wrong_count).is_err());
                }
            }
        }
    }
    let points = [
        (i32::MIN, 0),
        (i32::MIN + 1, 0),
        (i32::MIN + 2, 0),
        (i32::MIN + 3, 0),
        (i32::MAX, i32::MAX),
    ];
    let state = State::from_geometry(Variant::Touching5T, points, []).unwrap();
    assert_eq!(state.legal_actions(), state.reference_actions());
    for symmetry in Symmetry::ALL {
        let transformed = state.transformed(symmetry);
        assert_eq!(transformed.legal_actions(), transformed.reference_actions());
    }
}
