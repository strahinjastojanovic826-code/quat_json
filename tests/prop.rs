use proptest::prelude::*;
use quat_json::ast::QuatTokenType;
use quat_json::logic::QuatLogicState;
use quat_json::query::QuatQueryEngine;
use quat_json::quat::{pack_quats, unpack_quats, Quat, QuatBuffer, QuatIter};
use quat_json::safety::RobustnessValidator;
use quat_json::stream::QuatStreamEncoder;

fn arb_quat() -> impl Strategy<Value = Quat> {
    prop_oneof![
        Just(Quat::Q0),
        Just(Quat::Q1),
        Just(Quat::Q2),
        Just(Quat::Q3),
    ]
}

fn arb_logic_state() -> impl Strategy<Value = QuatLogicState> {
    prop_oneof![
        Just(QuatLogicState::False),
        Just(QuatLogicState::True),
        Just(QuatLogicState::Unknown),
        Just(QuatLogicState::Error),
    ]
}

fn arb_token() -> impl Strategy<Value = QuatTokenType> {
    prop_oneof![
        Just(QuatTokenType::ObjectStart),
        Just(QuatTokenType::ArrayStart),
        Just(QuatTokenType::Separator),
        Just(QuatTokenType::ValueNode),
    ]
}

proptest! {
    #[test]
    fn prop_pack_unpack_roundtrip(quats in prop::collection::vec(arb_quat(), 0..4096)) {
        let buf: QuatBuffer = pack_quats(&quats);
        prop_assert_eq!(buf.total_quats, quats.len());

        let unpacked = unpack_quats(&buf.data, buf.total_quats);
        prop_assert_eq!(&unpacked, &quats);

        let fast = buf.fast_unpack();
        prop_assert_eq!(&fast, &quats);

        let iterated: Vec<Quat> = QuatIter::new(&buf.data, buf.total_quats).collect();
        prop_assert_eq!(&iterated, &quats);
    }

    #[test]
    fn prop_stream_matches_pack_quats(quats in prop::collection::vec(arb_quat(), 0..2048)) {
        let mut encoder = QuatStreamEncoder::new();
        for &q in &quats {
            encoder.push_quat(q);
        }
        let stream_buf = encoder.into_buffer();
        let packed_buf = pack_quats(&quats);

        prop_assert_eq!(stream_buf.version, packed_buf.version);
        prop_assert_eq!(stream_buf.total_quats, packed_buf.total_quats);
        prop_assert_eq!(stream_buf.data, packed_buf.data);
    }

    #[test]
    fn prop_buffer_integrity_valid_and_truncated(
        quats in prop::collection::vec(arb_quat(), 1..2048),
        truncate_by in 1usize..64usize
    ) {
        let buf = pack_quats(&quats);
        prop_assert!(RobustnessValidator::validate_buffer_integrity(&buf).is_ok());

        let mut short_data = buf.data.clone();
        let new_len = short_data.len().saturating_sub(truncate_by);
        short_data.truncate(new_len);

        let expected_min = (buf.total_quats + 3) / 4;
        let bad_buf = QuatBuffer {
            version: buf.version,
            data: short_data,
            total_quats: buf.total_quats,
        };

        if bad_buf.data.len() < expected_min {
            prop_assert!(RobustnessValidator::validate_buffer_integrity(&bad_buf).is_err());
        }
    }

    #[test]
    fn prop_logic_error_propagation_and_commutativity(
        a in arb_logic_state(),
        b in arb_logic_state()
    ) {
        let and_ab = QuatLogicState::quat_and(a, b);
        let and_ba = QuatLogicState::quat_and(b, a);
        prop_assert_eq!(and_ab, and_ba);

        let or_ab = QuatLogicState::quat_or(a, b);
        let or_ba = QuatLogicState::quat_or(b, a);
        prop_assert_eq!(or_ab, or_ba);

        if a == QuatLogicState::Error || b == QuatLogicState::Error {
            prop_assert_eq!(and_ab, QuatLogicState::Error);
            prop_assert_eq!(or_ab, QuatLogicState::Error);
        }

        // Quat::Q0..Q3 round-trip through QuatLogicState
        let q = a.to_quat();
        prop_assert_eq!(QuatLogicState::from_quat(q), a);
        let _ = a.quat_not();
    }

    #[test]
    fn prop_skip_container_bounds(
        tokens in prop::collection::vec(arb_token(), 0..512),
        start_idx in 0usize..600usize
    ) {
        let engine = QuatQueryEngine::new(&tokens);
        let next_idx = engine.skip_container(start_idx);

        prop_assert!(next_idx <= tokens.len());
        if start_idx < tokens.len() {
            prop_assert!(next_idx >= start_idx);
        }
    }
}