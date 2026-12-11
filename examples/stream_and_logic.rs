use quat_json::logic::QuatLogicState;
use quat_json::quat::{Quat, QuatIter};
use quat_json::stream::QuatStreamEncoder;

fn main() {
    println!("=== 1. Streaming Quats into QuatStreamEncoder ===");
    let mut encoder = QuatStreamEncoder::new();
    let input_quats = [
        Quat::Q0,
        Quat::Q1,
        Quat::Q2,
        Quat::Q3,
        Quat::Q1,
        Quat::Q0,
        Quat::Q2,
    ];

    for (idx, &q) in input_quats.iter().enumerate() {
        encoder.push_quat(q);
        println!("Pushed quat #{idx}: {:?} (bits: {:02b})", q, q as u8);
    }

    let buffer = encoder.into_buffer();
    println!(
        "Finalized into QuatBuffer -> version: {}, total_quats: {}, bytes: {:?}",
        buffer.version, buffer.total_quats, buffer.data
    );

    println!("\n=== 2. Unpacking via QuatIter and fast_unpack ===");
    let iter_quats: Vec<Quat> = QuatIter::new(&buffer.data, buffer.total_quats).collect();
    let fast_quats: Vec<Quat> = buffer.fast_unpack();

    println!("Iterated quats ({}): {:?}", iter_quats.len(), iter_quats);
    println!("Fast-unpacked quats ({}): {:?}", fast_quats.len(), fast_quats);
    println!(
        "Do QuatIter and fast_unpack match input sequence? {}",
        iter_quats == input_quats && fast_quats == input_quats
    );

    println!("\n=== 3. Quaternary Logic Truth & Error Propagation ===");
    let states = [
        QuatLogicState::False,
        QuatLogicState::True,
        QuatLogicState::Unknown,
        QuatLogicState::Error,
    ];

    for &state in &states {
        let q = state.to_quat();
        let roundtrip = QuatLogicState::from_quat(q);
        let negated = state.quat_not();
        println!(
            "State {:?} -> Quat::{:?} -> Back to {:?} | NOT: {:?}",
            state, q, roundtrip, negated
        );
    }

    println!("\nPairwise AND / OR samples (including Error dominance):");
    let pairs = [
        (QuatLogicState::True, QuatLogicState::False),
        (QuatLogicState::True, QuatLogicState::Unknown),
        (QuatLogicState::False, QuatLogicState::Unknown),
        (QuatLogicState::True, QuatLogicState::Error),
        (QuatLogicState::False, QuatLogicState::Error),
        (QuatLogicState::Unknown, QuatLogicState::Error),
    ];

    for (a, b) in pairs {
        let and_res = QuatLogicState::quat_and(a, b);
        let or_res = QuatLogicState::quat_or(a, b);
        println!(
            "  {:?} AND {:?} = {:?} | {:?} OR {:?} = {:?}",
            a, b, and_res, a, b, or_res
        );
    }
}