use atomheart::{integer_reduction as integer, nim};
use valanga::{Game, StateCodec};

#[test]
fn reference_codecs_are_canonical_and_strict() {
    for value in [1, 2, 99, u64::MAX] {
        let state = integer::State::new(value).unwrap();
        let bytes = integer::IntegerReduction.encode_state(&state);
        assert_eq!(
            integer::IntegerReduction.decode_state(&bytes).unwrap(),
            state
        );
        assert_eq!(
            bytes,
            integer::IntegerReduction.encode_identity(&integer::IntegerReduction.identity(&state))
        );
    }
    for bytes in [vec![], vec![0; 8], vec![1; 9]] {
        assert!(integer::IntegerReduction.decode_state(&bytes).is_err());
    }
    for turn in [nim::Player::White, nim::Player::Black] {
        for stones in [0, 1, 123, u64::MAX] {
            let state = nim::State::new(stones, turn);
            let bytes = nim::Nim.encode_state(&state);
            assert_eq!(nim::Nim.decode_state(&bytes).unwrap(), state);
            assert_eq!(bytes, nim::Nim.encode_identity(&nim::Nim.identity(&state)));
        }
    }
    for bytes in [vec![], vec![0; 8], vec![2; 9], vec![0; 10]] {
        assert!(nim::Nim.decode_state(&bytes).is_err());
    }
}
