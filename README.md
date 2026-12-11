# Q-JSON: High-Performance Quaternary JSON Library

Q-JSON is an advanced, high-performance JSON processing and compression library written in **Rust**. It implements **quaternary logic** by packing 2 bits into a single quaternary digit ("quat": `00`, `01`, `10`, `11`), compressing 4 quats into a single standard `u8` byte for optimal memory density. 

Designed for enterprise workloads, it features robust Abstract Syntax Tree (AST) parsing, comprehensive error management, and a safe C-compatible Foreign Function Interface (FFI) to seamlessly integrate with C, Python, Go, and TypeScript/JavaScript.

---

## README Summary (`README.md`)

### QJSON Advanced FFI & Safety Overview

`quat_json/src/ffi.rs` exposes C-compatible (`extern "C"`) functions for encoding JSON into quaternary buffers and freeing allocated buffer/result memory (`qjson_advanced_encode`, `qjson_advanced_free`, `qjson_advanced_free_result`).

- **Encoding**: `qjson_advanced_encode` parses a C string, encodes JSON into a raw buffer (`AdvancedQJsonResult`), and prevents normal Rust drops of the buffer via `std::mem::forget` so callers can manage or free it explicitly.
- **Memory cleanup**: `qjson_advanced_free` frees raw `Vec<u8>` buffer parts (`data`, `size`, `capacity`), and `qjson_advanced_free_result` frees the buffer inside `AdvancedQJsonResult` and resets its fields.
- **Safety model**: Functions catch panics via `std::panic::catch_unwind` to avoid unwinding across FFI and require callers to uphold pointer non-nullness/alignment, valid C strings and raw vector parts, exclusive access where mutating, and single-free semantics. See [`SAFETY.md`](SAFETY.md) for the full `unsafe` block documentation.

---

## Features

* **Quaternary Data Types (`Quat` & `QuatLogicState`)**
  * **Core Quaternary Enum (`Quat`)**: Represents 4-valued states (`Q0`, `Q1`, `Q2`, `Q3`) packed into a compact `#[repr(u8)]` layout.
  * **4-Valued Logic (`QuatLogicState`)**: Implements conservative minimum logic operations including Quaternary `NOT`, `AND`, and `OR` for multi-valued logic evaluations.

* **Bit-Packed Storage (`QuatBuffer`)**
  * **Ultra-Compact Compression**: Packs 4 quaternary values into a single byte (`u8`) using 2 bits per value via bitwise shift (`<<` and `>>`) and masking operations.
  * **Serialization & Deserialization**: Efficient `pack_quats` and `unpack_quats` methods to convert between raw byte buffers and quaternary tokens.
  * **Fast Unrolled Decoding**: Optimized unrolled bit-extraction routines for high-speed buffer unpacking.

* **JSON AST Integration & Parsing (`ast.rs` & `codec.rs`)**
  * **JSON to Quaternary Mapping**: Traverses standard `serde_json::Value` trees and maps object boundaries, array boundaries, separators, and scalar values into quaternary streams.
  * **Advanced Codec Error Handling**: Custom `AdvancedCodecError` type with robust formatting, syntax error catching, and buffer integrity validation.

* **Enterprise Safety & Robustness (`safety.rs`)**
  * **Memory Guardrails**: Implements `RobustnessValidator` to protect against buffer underflows, corrupted length declarations, and illogical allocations.
  * **Allocation Limits**: Enforces a strict maximum allowed allocation threshold (`MAX_ALLOWED_QUATS`) to prevent Denial of Service (DoS) attacks via memory exhaustion.
  * **Thread Safety Checks**: Compile-time helpers (`assert_send_sync`) ensuring core structures meet enterprise multithreading standards (`Send` + `Sync`).

* **Foreign Function Interface (FFI) (`ffi.rs`)**
  * **C-Compatible API**: Exposes safe C-bindings (`#[no_mangle]`, `extern "C"`) allowing seamless integration with C and other host languages.
  * **Panic Safety**: Wraps FFI operations with `std::panic::catch_unwind` to intercept catastrophic Rust panics and safely return error codes across the FFI boundary.
  * **Manual Memory Management**: Safe raw pointer reconstruction and memory deallocation utilities (`qjson_advanced_free`) to prevent memory leaks.

* **Scalar Compression (`compression.rs`)**
  * **Direct Scalar Processing**: `ScalarCompressor` utility for compressing slices of small integer scalars (`0` to `3`) directly into compact `QuatBuffer` instances without full JSON parsing overhead.

* **Structural Validation & Depth Inspection (`ast.rs` & `safety.rs`)**
  * **Token Balance & Nesting Depth**: `validate_quat_structure` verifies structural token balance and computes maximum nesting depth.
  * **Version & Integrity Verification**: `RobustnessValidator::validate_decoded_structure` validates buffer version (`1`), byte integrity, and decoded token structure together.

* **Zero-Copy Query & Container Navigation (`query.rs`)**
  * **Container Counting & Skipping**: `container_count` and `skip_container` allow counting and skipping nested structures without building a full DOM.
  * **Zero-Copy Subslices**: `slice_from` returns borrowed `&[QuatTokenType]` views without extra heap allocations.

* **Tracked FFI Capacity & Struct Cleanup (`ffi.rs`)**
  * **Explicit Buffer Capacity**: `AdvancedQJsonResult` tracks `capacity` alongside `size` so foreign callers can safely reconstruct and release Rust-allocated buffers.
  * **Struct-Level Deallocation**: `qjson_advanced_free_result` frees result buffer memory and resets fields cleanly.

---

### Core Modules:
- **`quat.rs`**: Handles low-level bit operations, packing 4 quats (`Q0`, `Q1`, `Q2`, `Q3`) into an 8-bit byte with inline optimizations.
- **`ast.rs`**: Uses `serde_json` to traverse JSON syntax trees and map structural boundaries (objects, arrays, separators, values) into quaternary states.
- **`codec.rs`**: Manages high-level encoding and decoding pipelines alongside custom `std::error::Error` implementations.
- **`ffi.rs`**: Exposes a safe C ABI boundary protected by `std::panic::catch_unwind` to prevent undefined behavior across language borders.

---

## Project Structure

```text
quat_json/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── quat.rs
│   ├── ast.rs
│   ├── logic.rs
│   ├── stream.rs
│   ├── compression.rs
│   ├── codec.rs
│   ├── safety.rs
│   ├── query.rs
│   └── ffi.rs
├── tests/
│   └── prop.rs
└── examples/
    ├── json_codec_and_query.rs
    └── stream_and_logic.rs
```

## Module & File Overview

* `Cargo.toml`: Configures the crate metadata, edition, dependencies, development dependencies (such as `proptest`), and test/example targets.
* `src/lib.rs`: Defines the crate root, declares internal and public modules, and exposes the library's public interface.
* `src/quat.rs`: Defines the 2-bit `Quat` enum (`00`, `01`, `10`, `11`), versioned `QuatBuffer` container, packing/unpacking routines (`pack_quats`, `unpack_quats`, `fast_unpack`), and zero-allocation iteration via `QuatIter`.
* `src/ast.rs`: Maps quaternary values to structural AST token types (`ObjectStart`, `ArrayStart`, `Separator`, `ValueNode`), traverses JSON values into quats, and validates nesting structure and depth.
* `src/logic.rs`: Implements 4-valued quaternary logic (`QuatLogicState`) with conversions to/from `Quat` along with `quat_not`, `quat_and`, and `quat_or` operations.
* `src/stream.rs`: Provides incremental streaming encoding (`QuatStreamEncoder`) to push quaternary values one at a time and finalize into packed bytes or a `QuatBuffer`.
* `src/compression.rs`: Wraps scalar compression and decompression (`ScalarCompressor`) between small integer slices and packed quaternary buffers.
* `src/codec.rs`: Defines `AdvancedCodecError` and handles encoding JSON strings into `QuatBuffer` (`encode_json`) as well as decoding and validating quaternary buffers (`decode_quats`, `decode_buffer`).
* `src/safety.rs`: Enforces buffer length, allocation limits, version checks, structural integrity (`RobustnessValidator`), and thread-safety assertions.
* `src/query.rs`: Provides lightweight token-slice inspection (`QuatQueryEngine`) for counting tokens and containers, locating value nodes, slicing token ranges, and skipping containers.
* `src/ffi.rs`: Exposes `#[repr(C)]` FFI structs and `extern "C"` functions with panic catching, error codes, safety documentation, and explicit memory cleanup helpers.
* `tests/prop.rs`: Contains `proptest` property-based tests verifying round-trip packing/unpacking, stream equivalence, buffer integrity checks, logic laws, and query bounds.
* `examples/json_codec_and_query.rs`: Demonstrates end-to-end JSON encoding, buffer validation, token decoding, and container inspection/skipping with console output.
* `examples/stream_and_logic.rs`: Demonstrates streaming quaternary values, unpacking via iterator and fast unpacking, and evaluating 4-valued logic operations.

---

## Benchmark

| # | Test Name | Status | Execution Time | Category / Scope |
| :- | :--- | :---: | :---: | :--- |
| 1 | `test_01_quat_enum_mapping` | `ok` | `2.8µs` | `Quat` enum mapping (`00`, `01`, `10`, `11`) |
| 2 | `test_02_basic_quat_packing` | `ok` | `53.2µs` | Bit-packing 4 quats into a single byte |
| 3 | `test_03_basic_quat_unpacking` | `ok` | `2.2µs` | Unpacking bytes back to `Quat` values |
| 4 | `test_04_empty_json_object` | `ok` | `35.4µs` | Encoding an empty JSON object (`{}`) |
| 5 | `test_05_simple_json_array` | `ok` | `24.4µs` | Encoding and decoding a flat JSON array |
| 6 | `test_06_key_value_json_object` | `ok` | `51.6µs` | Encoding and decoding a simple key-value JSON object |
| 7 | `test_07_malformed_json_error` | `ok` | `36.2µs` | Error handling for invalid/malformed JSON |
| 8 | `test_08_empty_input_error` | `ok` | `1.3µs` | Error handling for empty string input |
| 9 | `test_09_nested_objects_and_arrays` | `ok` | `21.7µs` | Nested JSON objects and arrays round-trip |
| 10 | `test_10_deeply_nested_json_stress` | `ok` | `384.4µs` | Deeply nested JSON stress test (50 levels) |
| 11 | `test_11_massive_payload_memory_stress` | `ok` | `14.6911ms` | Large payload stress test (5,000+ items) |
| 12 | `test_roundtrip_json` | `ok` | `16.8µs` | JSON encode & decode round-trip |
| 13 | `test_corrupted_buffer_handling` | `ok` | `700ns` | Corrupted / truncated buffer rejection |
| 14 | `test_query_engine_with_benchmark` | `ok` | `1.1µs` | Token counting and lookup in `QuatQueryEngine` |
| 15 | `test_stream_encoder_with_benchmark` | `ok` | `400ns` | Streaming quat encoder (`QuatStreamEncoder`) |
| 16 | `test_fast_unpack_with_benchmark` | `ok` | `500ns` | Unrolled buffer unpacking (`QuatBuffer::fast_unpack`) |
| 17 | `test_quaternary_logic_with_benchmark` | `ok` | `200ns` | 4-valued logic operations (`quat_and`, `quat_or`, `quat_not`) |
| 18 | `test_scalar_compression_with_benchmark` | `ok` | `3µs` | Scalar slice compression & decompression (`0..=3`) |
| 19 | `test_safety_and_robustness_with_benchmark` | `ok` | `100ns` | Thread-safety & buffer integrity validation |
| 20 | `test_structural_validation_with_benchmark` | `ok` | `26.2µs` | Structural balance and nesting depth validation |
| 21 | `test_query_container_navigation_with_benchmark` | `ok` | `26.5µs` | Container count, skip, and slice navigation |
| 22 | `test_ffi_capacity_and_free_result_with_benchmark` | `ok` | `22.2µs` | C FFI `capacity` tracking & `qjson_advanced_free_result` |

# With release:

| Benchmark / Operation | Test / Details | Execution Time | Status |
| :--- | :--- | :--- | :---: |
| **Quat Enum Mapping** | `test_01_quat_enum_mapping` | `0ns` | `ok` |
| **Basic Quat Packing** | `test_02_basic_quat_packing` | `0ns` | `ok` |
| **Basic Quat Unpacking** | `test_03_basic_quat_unpacking` | `400ns` | `ok` |
| **Empty JSON Object** | `test_04_empty_json_object` | `25.1µs` | `ok` |
| **Key-Value JSON Object** | `test_06_key_value_json_object` | `13.5µs` | `ok` |
| **Malformed JSON Error** | `test_07_malformed_json_error` | `12.2µs` | `ok` |
| **Empty Input Error** | `test_08_empty_input_error` | `100ns` | `ok` |
| **Nested Objects and Arrays** | `test_09_nested_objects_and_arrays` | `11.1µs` | `ok` |
| **Simple JSON Array** | `test_05_simple_json_array` | `7.1µs` | `ok` |
| **Deeply Nested JSON Stress** | `test_10_deeply_nested_json_stress` | `64.9µs` | `ok` |
| **Corrupted Buffer Handling** | `test_corrupted_buffer_handling` | `100ns` | `ok` |
| **Fast Unpack** | `test_fast_unpack_with_benchmark` | `100ns` | `ok` |
| **FFI Capacity and Free Result** | `test_ffi_capacity_and_free_result_with_benchmark` | `4.7µs` | `ok` |
| **Quaternary Logic** | `test_quaternary_logic_with_benchmark` | `0ns` | `ok` |
| **Query Container Navigation** | `test_query_container_navigation_with_benchmark` | `3.5µs` | `ok` |
| **Query Engine** | `test_query_engine_with_benchmark` | `200ns` | `ok` |
| **Roundtrip JSON** | `test_roundtrip_json` | `3.1µs` | `ok` |
| **Safety & Robustness Validation** | `test_safety_and_robustness_with_benchmark` | `0ns` | `ok` |
| **Scalar Compression & Decompression** | `test_scalar_compression_with_benchmark` | `500ns` | `ok` |
| **Stream Encoder** | `test_stream_encoder_with_benchmark` | `300ns` | `ok` |
| **Structural Validation** | `test_structural_validation_with_benchmark` | `4.3µs` | `ok` |
| **Massive Payload Memory Stress** | `test_11_massive_payload_memory_stress` | `4.4351ms` | `ok` |
| **Full Test Suite (`cargo test`)** | `22` tests | `0.01s` | `22 passed`, `0 failed`, `0 ignored` |

---

## Practical Examples

Run the runnable examples under `examples/` from the repository root:

```bash
cargo run --example json_codec_and_query
cargo run --example stream_and_logic
```

### `examples/json_codec_and_query.rs`

Demonstrates end-to-end JSON encoding into `QuatBuffer`, integrity and decoded structure validation, AST token inspection via `QuatQueryEngine`, and container skipping (`skip_container`) with remaining token slices (`slice_from`).

* **Encode & footprint:** Encodes a JSON payload into a versioned `QuatBuffer` (`version`, `total_quats`, packed `data` bytes) and reports packed size relative to raw JSON bytes.
* **Validation & decode:** Runs `RobustnessValidator::validate_buffer_integrity(&buffer)` and decodes tokens along with maximum nesting depth via `decode_buffer(&buffer)`.
* **Queries & container traversal:** Counts `ObjectStart`, `ArrayStart`, `Separator`, and `ValueNode` tokens, reports `container_count()` and `find_keys()`, and steps past container spans with `skip_container` and `slice_from`.

### `examples/stream_and_logic.rs`

Demonstrates incremental quaternary streaming via `QuatStreamEncoder`, unpacking equivalence between `QuatIter` and `fast_unpack`, and 4-valued `QuatLogicState` conversions and truth/error propagation (`quat_not`, `quat_and`, `quat_or`).

* **Streaming & packing:** Pushes individual `Quat` values (`Q0`–`Q3`) into `QuatStreamEncoder` and finalizes them into a `QuatBuffer`.
* **Unpacking verification:** Reads back elements with both `QuatIter` and `buffer.fast_unpack()` and confirms exact round-trip equality against the input sequence.
* **4-valued logic:** Maps `False`, `True`, `Unknown`, and `Error` states to/from `Quat` and evaluates `quat_not`, `quat_and`, and `quat_or`, including `Error` dominance.

### Observed Output Summary (`quat_json v0.7.0`)

* **`json_codec_and_query`:** Encodes a `216`-byte JSON input into a `QuatBuffer` (`version: 1`, `total_quats: 22`, `6` packed bytes — `2.78%` of raw JSON size), passes integrity validation, decodes `22` AST tokens with max nesting depth `3`, reports `3` containers (`ObjectStart` at `0` -> skip to `3`, `ArrayStart` at `3` -> skip to `9`, `ObjectStart` at `9` -> skip to `12`), and finds `13` `ValueNode` tokens.
* **`stream_and_logic`:** Streams `7` quats (`[Q0, Q1, Q2, Q3, Q1, Q0, Q2]`) into a `QuatBuffer` (`version: 1`, `total_quats: 7`, `bytes: [228, 33]`), matches output across `QuatIter` and `fast_unpack()`, and verifies `QuatLogicState` conversions (`False -> Q0`, `True -> Q1`, `Unknown -> Q2`, `Error -> Q3`), `quat_not`, and `Error` propagation in `AND`/`OR`.

---

## Licensing

This project is dual-licensed:

* **Open Source (AGPLv3):** Free to use for open-source projects. If you use or modify this library in your software or network service, your source code must also be open-source under AGPLv3.
* **Commercial License:** Required if you want to use `quat_json` in closed-source or proprietary commercial software without AGPLv3 restrictions.

For commercial licensing, contact: **strahinjastojanovic826@gmail.com**

---

To compile the release dynamic library for cross-language binding:
```bash
cargo build --release
```

---

## FFI Usage & Safety

The library exports standard C functions designed for external bindings:

- **`quat_json_advanced_encode(const char* json_ptr) -> AdvancedQJsonResult`**: Encodes a null-terminated JSON string into a packed quaternary buffer.
- **`quat_json_advanced_free(uint8_t* data, size_t size)`**: Safely deallocates memory allocated by Rust.

### Error Codes:
- `0`: Success
- `-1` / `-2`: Invalid pointer or string conversion error
- `-3`: Encoding or parsing failure
- `-99`: Catastrophic panic intercepted safely via FFI boundary

---

## Testing

The library includes an extensive test suite ranging from basic bit-level unit tests to deep nesting and massive payload memory stress tests. 

Run tests via Cargo:
```bash
cargo test
```

### Importing and Using in a Rust Project

Here is the complete example of how to import and use the library directly inside another **Rust** project, written in English.

#### 1. Configuration in `Cargo.toml`

If the library is located locally on your machine, add the path to the consumer's `Cargo.toml` file:

```toml
[dependencies]
quat_json = 0.7.0
```

#### 2. Usage in Rust Code (`main.rs`)

```rust
use quat_json::codec::encode_json;
use quat_json::quat::unpack_quats;

fn main() {
    let json_input = r#"{
        "name": "qjson",
        "language": "rust",
        "supported": true
    }"#;

    // Encode JSON into quaternary buffer
    match encode_json(json_input) {
        Ok(buffer) => {
            println!("Successfully encoded JSON!");
            println!("Total quaternary digits: {}", buffer.total_quats);
            println!("Packed bytes length: {}", buffer.data.len());

            // Optional: Unpack quats back to verify
            let unpacked = unpack_quats(&buffer.data, buffer.total_quats);
            println!("Unpacked quats count: {}", unpacked.len());
        }
        Err(e) => {
            eprintln!("Failed to encode JSON: {}", e);
        }
    }
}
```

### 💡 Advanced Usage in Rust Code (`main.rs`)

If you want to use the advanced features of the library—such as direct scalar compression without JSON parsing and 4-valued quaternary logic operations—you can use the following example:

```rust
use quat_json::compression::ScalarCompressor;
use quat_json::logic::QuatLogicState;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Direct scalar compression (values 0 to 3) without full JSON overhead
    let raw_scalars = vec![0, 1, 2, 3, 1, 0];
    println!("Compressing raw scalar slice: {:?}", raw_scalars);

    // Compress into a compact QuatBuffer
    let buffer = ScalarCompressor::compress_scalars(&raw_scalars)?;
    println!("Packed total quats: {}", buffer.total_quats);
    println!("Packed bytes length: {}", buffer.data.len());

    // Decompress back to scalars
    let decompressed = ScalarCompressor::decompress_scalars(&buffer);
    println!("Decompressed scalars: {:?}", decompressed);

    // 2. Using 4-Valued Quaternary Logic (QuatLogicState)
    let state_a = QuatLogicState::True;
    let state_b = QuatLogicState::False;

    // Perform conservative minimum logic operations
    let and_result = QuatLogicState::quat_and(state_a, state_b);
    let not_result = state_a.quat_not();

    println!("Logic operation (True AND False): {:?}", and_result);
    println!("Logic operation (NOT True): {:?}", not_result);

    Ok(())
}
```

### Structural Validation & Container Queries

```rust
use quat_json::ast::{validate_quat_structure, QuatTokenType};
use quat_json::codec::{decode_quats, encode_json};
use quat_json::query::QuatQueryEngine;
use quat_json::safety::RobustnessValidator;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json_str = r#"{"user": {"id": 1, "roles": ["admin", "dev"]}, "active": true}"#;
    let buffer = encode_json(json_str)?;
    let tokens = decode_quats(&buffer.data, buffer.total_quats)?;

    let max_depth = RobustnessValidator::validate_decoded_structure(&buffer, &tokens)?;
    let _depth_check = validate_quat_structure(&tokens)?;

    let engine = QuatQueryEngine::new(&tokens);
    let containers = engine.container_count();
    let next_idx = engine.skip_container(0);
    let remaining = engine.slice_from(next_idx);

    println!("Max depth: {}, containers: {}, remaining tokens: {}", max_depth, containers, remaining.len());
    Ok(())
}
```

---

### 1. C Integration (`main.c`)

```c
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>

typedef struct {
    uint8_t* data;
    size_t size;
    size_t capacity;
    size_t total_quats;
    int32_t error_code;
} AdvancedQJsonResult;

extern AdvancedQJsonResult qjson_advanced_encode(const char* json_ptr);
extern void qjson_advanced_free_result(AdvancedQJsonResult* result);

int main() {
    const char* json_data = "{\"name\": \"qjson\", \"version\": 2}";
    AdvancedQJsonResult res = qjson_advanced_encode(json_data);

    if (res.error_code != 0) {
        printf("Encoding failed with error code: %d\n", res.error_code);
        return 1;
    }

    printf("Encoded successfully! Total quats: %zu, Bytes size: %zu, Capacity: %zu\n",
           res.total_quats, res.size, res.capacity);

    qjson_advanced_free_result(&res);
    return 0;
}
```

---

### 2. Python Integration (`main.py`)

```python
import ctypes
import os

lib_path = os.path.abspath("./target/release/libqjson.so")  # Use .dylib on macOS, .dll on Windows
lib = ctypes.CDLL(lib_path)

class AdvancedQJsonResult(ctypes.Structure):
    _fields_ = [
        ("data", ctypes.POINTER(ctypes.c_ubyte)),
        ("size", ctypes.c_size_t),
        ("capacity", ctypes.c_size_t),
        ("total_quats", ctypes.c_size_t),
        ("error_code", ctypes.c_int32),
    ]

lib.qjson_advanced_encode.argtypes = [ctypes.c_char_p]
lib.qjson_advanced_encode.restype = AdvancedQJsonResult

lib.qjson_advanced_free_result.argtypes = [ctypes.POINTER(AdvancedQJsonResult)]
lib.qjson_advanced_free_result.restype = None

def encode_json(json_str: str) -> bytes:
    c_str = json_str.encode("utf-8")
    res = lib.qjson_advanced_encode(c_str)

    if res.error_code != 0:
        raise RuntimeError(f"Q-JSON encoding failed with code {res.error_code}")

    try:
        buffer_data = ctypes.string_at(res.data, res.size)
        return buffer_data
    finally:
        lib.qjson_advanced_free_result(ctypes.byref(res))

if __name__ == "__main__":
    packed = encode_json('{"python": true, "code": 42}')
    print("Python Packed Hex:", packed.hex())
```

---

### 3. Go Integration (`main.go`)

```go
package main

/*
#cgo LDFLAGS: -L./target/release -lqjson
#include <stdlib.h>
#include <stdint.h>

typedef struct {
    uint8_t* data;
    size_t size;
    size_t capacity;
    size_t total_quats;
    int32_t error_code;
} AdvancedQJsonResult;

extern AdvancedQJsonResult qjson_advanced_encode(const char* json_ptr);
extern void qjson_advanced_free_result(AdvancedQJsonResult* result);
*/
import "C"
import (
	"fmt"
	"unsafe"
)

func EncodeJSON(jsonStr string) ([]byte, error) {
	cStr := C.CString(jsonStr)
	defer C.free(unsafe.Pointer(cStr))

	res := C.qjson_advanced_encode(cStr)
	if res.error_code != 0 {
		return nil, fmt.Errorf("encoding error code: %d", res.error_code)
	}
	defer C.qjson_advanced_free_result(&res)

	return C.GoBytes(unsafe.Pointer(res.data), C.int(res.size)), nil
}

func main() {
	packed, err := EncodeJSON(`{"language": "go", "active": true}`)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Go Packed Hex: %x\n", packed)
}
```

---

### 4. TypeScript / JavaScript Integration (`index.ts`)

```typescript
import koffi from 'koffi';

// Load shared library
const lib = koffi.load('./target/release/libqjson.so');

// Define C structure matching AdvancedQJsonResult
const AdvancedQJsonResult = koffi.struct('AdvancedQJsonResult', {
    data: 'uint8_t *',
    size: 'size_t',
    total_quats: 'size_t',
    error_code: 'int32_t'
});

// Bind FFI functions
const qjson_advanced_encode = lib.func('AdvancedQJsonResult qjson_advanced_encode(const char* json_str)');
const qjson_advanced_free = lib.func('void qjson_advanced_free(uint8_t* data, size_t size)');

export function encodeJsonQuaternary(jsonStr: string): Buffer {
    const res = qjson_advanced_encode(jsonStr);

    if (res.error_code !== 0) {
        throw new Error(`Q-JSON error code: ${res.error_code}`);
    }

    const buffer = Buffer.from(koffi.decode(res.data, 'uint8_t', res.size));
    qjson_advanced_free(res.data, res.size);

    return buffer;
}

// Usage
const packedResult = encodeJsonQuaternary('{"framework": "typescript", "quat": true}');
console.log("TS Packed Hex:", packedResult.toString('hex'));
```