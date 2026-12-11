use quat_json::ast::QuatTokenType;
use quat_json::codec::{decode_buffer, encode_json};
use quat_json::query::QuatQueryEngine;
use quat_json::safety::RobustnessValidator;

fn main() {
    let sample_json = r#"{
        "service": "quat_json",
        "version": 1,
        "features": ["2bit-packing", "4-valued-logic", "zero-dom-query"],
        "meta": {
            "active": true,
            "retries": 3
        }
    }"#;

    println!("=== 1. JSON Encode & Memory Footprint ===");
    println!("Original JSON byte length: {} bytes", sample_json.len());

    let buffer = match encode_json(sample_json) {
        Ok(buf) => buf,
        Err(err) => {
            eprintln!("Failed to encode JSON: {err}");
            return;
        }
    };

    println!(
        "Encoded QuatBuffer -> version: {}, total_quats: {}, packed_bytes: {} bytes",
        buffer.version,
        buffer.total_quats,
        buffer.data.len()
    );
    if !sample_json.is_empty() {
        let ratio = (buffer.data.len() as f64 / sample_json.len() as f64) * 100.0;
        println!(
            "Packed buffer size relative to raw JSON string: {:.2}%",
            ratio
        );
    }

    println!("\n=== 2. Buffer Integrity & Decoded Structure Validation ===");
    match RobustnessValidator::validate_buffer_integrity(&buffer) {
        Ok(()) => println!("Buffer integrity check: PASSED"),
        Err(err) => {
            eprintln!("Buffer integrity check: FAILED ({err})");
            return;
        }
    }

    let (tokens, max_depth) = match decode_buffer(&buffer) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("Failed to decode QuatBuffer: {err}");
            return;
        }
    };

    println!(
        "Decoded {} AST tokens; validated max nesting depth: {}",
        tokens.len(),
        max_depth
    );

    println!("\n=== 3. Token Breakdown & Container Navigation ===");
    let engine = QuatQueryEngine::new(&tokens);

    println!(
        "Token counts -> ObjectStart: {}, ArrayStart: {}, Separator: {}, ValueNode: {}",
        engine.count_token_type(QuatTokenType::ObjectStart),
        engine.count_token_type(QuatTokenType::ArrayStart),
        engine.count_token_type(QuatTokenType::Separator),
        engine.count_token_type(QuatTokenType::ValueNode),
    );
    println!("Container start count: {}", engine.container_count());

    let value_indices = engine.find_keys();
    println!(
        "Found {} ValueNode token(s) at indices: {:?}",
        value_indices.len(),
        value_indices
    );

    for (idx, tok) in tokens.iter().enumerate() {
        if matches!(tok, QuatTokenType::ObjectStart | QuatTokenType::ArrayStart) {
            let next_idx = engine.skip_container(idx);
            let skipped_span = next_idx.saturating_sub(idx);
            println!(
                "Container {:?} at index {} -> next index after skip: {} (skipped {} tokens)",
                tok, idx, next_idx, skipped_span
            );
            let tail = engine.slice_from(next_idx);
            println!("Remaining tokens from index {}: {}", next_idx, tail.len());
        }
    }
}