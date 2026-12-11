# Safety Documentation (`quat_json/src/ffi.rs`)

This document provides a detailed breakdown of the `unsafe` contracts, pointer/ownership invariants, aliasing rules, panic handling, and error codes in `quat_json/src/ffi.rs`.

## 1. `qjson_advanced_encode`

### Caller Preconditions
- When `json_ptr` is non-null, it must point to a valid, properly aligned, null-terminated C string (`\0`-terminated) in memory that remains valid for reads with **no concurrent mutable writes** for the duration of the call.
- Any buffer returned via `AdvancedQJsonResult` (`data`, `size`, `capacity`) must be freed **at most once** using `qjson_advanced_free` or `qjson_advanced_free_result` (never freed manually with an incompatible allocator or freed twice).

### Inside `unsafe` & Ownership Behavior
- **Null check (`json_ptr.is_null()`)**: Happens first inside `catch_unwind`; if null, returns `AdvancedQJsonResult` with null `data`, zeroed counts (`size: 0`, `total_quats: 0`, `capacity: 0`), and `error_code: -1`.
- **C string conversion (`CStr::from_ptr(json_ptr)`)**: Executed inside `unsafe` only after confirming `json_ptr` is non-null. Relies on the caller guaranteeing a valid null-terminated byte sequence without concurrent mutation. Converting via `to_str()` returns `error_code: -2` on invalid UTF-8.
- **Encoding & error mapping (`encode_json`)**: If encoding fails, returns `error_code: -3` with null `data` and zeroed sizes. On success (`error_code: 0`), extracts `len`, `total_quats`, `capacity`, and `as_mut_ptr()` from `buf.data`.
- **Preventing premature drop (`std::mem::forget(buf.data)`)**: Called immediately after extracting the raw pointer and metadata so Rust does not drop `buf.data` at the end of the `Ok(buf)` arm while handing the raw pointer (`data`) and capacity (`capacity`) out in `AdvancedQJsonResult`.
- **Panic boundary (`catch_unwind`)**: Wraps the encoding logic so a Rust panic does not unwind across the FFI boundary; if a panic is caught, returns `error_code: -99` with null `data` and zeroed sizes.

---

## 2. `qjson_advanced_free`

### Caller Preconditions
- When `data` is non-null and `capacity > 0`, `data`, `size`, and `capacity` must originate from a valid `Vec<u8>` allocation (such as `Vec::into_raw_parts` or a leaked `Vec<u8>`) with matching `size` (length) and `capacity`.
- The buffer must be reconstructed and freed **at most once** (no double-free) and must not have active Rust references or other live owners aliasing the allocation.

### Inside `unsafe` & Ownership Behavior
- **Guard condition (`data.is_null() || capacity == 0`)**: Returns early without reconstructing a vector if `data` is null or `capacity` is `0`.
- **Vector reconstruction & drop (`Vec::from_raw_parts`)**: Inside `unsafe`, reconstructs the `Vec<u8>` from `(data, size, capacity)` and drops it at the end of the block to reclaim the heap allocation. Note that this function does **not** wrap `Vec::from_raw_parts` in `catch_unwind`, so invalid raw parts that trigger a panic would unwind within this function.

---

## 3. `qjson_advanced_free_result`

### Caller Preconditions
- `result` must be non-null, properly aligned for `AdvancedQJsonResult`, and exclusively accessible for mutable field updates for the duration of the call (no conflicting shared or mutable aliases).
- If `res.data` is non-null and `res.capacity > 0`, `(res.data, res.size, res.capacity)` must form valid `Vec<u8>` raw parts that have not already been freed.

### Inside `unsafe` & Ownership Behavior
- **Null check (`result.is_null()`)**: Returns immediately if `result` is null.
- **Panic boundary & exclusive reference (`catch_unwind` + `unsafe`)**: Runs inside `catch_unwind` and an `unsafe` block; dereferences `result` into a mutable reference (`&mut *result`) under the caller's exclusive-access guarantee.
- **Conditional buffer deallocation**: Checks `!res.data.is_null() && res.capacity > 0` before calling `Vec::from_raw_parts(res.data, res.size, res.capacity)` and dropping the reconstructed `Vec<u8>` to free the underlying buffer.
- **Field reset / post-state**: Sets `res.data` to null (`std::ptr::null_mut()`) and resets `res.size = 0`, `res.capacity = 0`, and `res.total_quats = 0` so stale pointers and lengths are cleared on the struct (with `res.capacity = 0` assigned at the end of the block).