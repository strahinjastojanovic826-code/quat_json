use std::ffi::CStr;
use std::os::raw::c_char;
use std::panic::catch_unwind;
use crate::codec::encode_json;

pub const QJSON_OK: i32 = 0;
pub const QJSON_ERR_NULL_PTR: i32 = -1;
pub const QJSON_ERR_INVALID_UTF8: i32 = -2;
pub const QJSON_ERR_CODEC: i32 = -3;
pub const QJSON_ERR_PANIC: i32 = -99;

#[repr(C)]
pub struct AdvancedQJsonResult {
    pub data: *mut u8,
    pub size: usize,
    pub total_quats: usize,
    pub error_code: i32, // 0 = Success, Negative = Error Code, -99 = Panic caught
    pub capacity: usize,
}

// # Safety
// - `json_ptr` must be non-null and point to a valid null-terminated C string (`CStr`)
//   for the duration of the call.
// - Returned `data` pointer (when non-null and `capacity > 0`) must eventually be freed
//   via `qjson_advanced_free` or `qjson_advanced_free_result`.
#[unsafe(no_mangle)]
pub extern "C" fn qjson_advanced_encode(json_ptr: *const c_char) -> AdvancedQJsonResult {
    let result = catch_unwind(|| {
        if json_ptr.is_null() {
            return AdvancedQJsonResult {
                data: std::ptr::null_mut(),
                size: 0,
                total_quats: 0,
                error_code: -1,
                capacity: 0,
            };
        }

        // SAFETY: `json_ptr` was checked for null; caller guarantees it points to a valid
        // null-terminated C string with no concurrent mutable writes.
        let c_str = unsafe { CStr::from_ptr(json_ptr) };
        let json_str = match c_str.to_str() {
            Ok(s) => s,
            Err(_) => return AdvancedQJsonResult {
                data: std::ptr::null_mut(),
                size: 0,
                total_quats: 0,
                error_code: -2,
                capacity: 0,
            },
        };

        match encode_json(json_str) {
            Ok(mut buf) => {
                let size = buf.data.len();
                let total_quats = buf.total_quats;
                let capacity = buf.data.capacity();
                let ptr = buf.data.as_mut_ptr();
                std::mem::forget(buf.data);

                AdvancedQJsonResult {
                    data: ptr,
                    size,
                    total_quats,
                    error_code: 0,
                    capacity,
                }
            }
            Err(_) => AdvancedQJsonResult {
                data: std::ptr::null_mut(),
                size: 0,
                total_quats: 0,
                error_code: -3,
                capacity: 0,
            },
        }
    });

    match result {
        Ok(res) => res,
        Err(_) => AdvancedQJsonResult {
            data: std::ptr::null_mut(),
            size: 0,
            total_quats: 0,
            capacity: 0,
            error_code: -99, // Intercepted catastrophic Rust panic
        },
    }
}

// # Safety
// - If `capacity > 0`, `data` must be non-null, properly aligned, and have originated from a `Vec<u8>`
//   allocation (e.g. via `Vec::into_raw_parts` or `std::mem::forget`) with matching `size` (length) and `capacity`.
// - The caller must ensure `data` is not accessed again after this call and is freed at most once.
#[unsafe(no_mangle)]
pub extern "C" fn qjson_advanced_free(data: *mut u8, size: usize, capacity: usize) {
    if data.is_null() || capacity == 0 {
        return;
    }
    // SAFETY: `data` is non-null and `capacity > 0`; caller guarantees `data`, `size`, and
    // `capacity` describe a valid `Vec<u8>` allocation that is only reconstructed once.
    unsafe {
        // Safely reconstruct the vector and let Rust drop it out of scope
        let _ = Vec::from_raw_parts(data, size, capacity);
    }
}

// # Safety
// - If non-null, `result` must point to a valid, properly aligned, writable `AdvancedQJsonResult` with no
//   concurrent readers or writers (exclusive mutable access for the duration of the call).
// - If `result.data` is non-null and `result.capacity > 0`, they must describe a valid `Vec<u8>` allocation
//   (with matching `result.size`) that has not yet been freed and will not be used after this call.
#[unsafe(no_mangle)]
pub extern "C" fn qjson_advanced_free_result(result: *mut AdvancedQJsonResult) {
    if result.is_null() {
        return;
    }
    let _ = catch_unwind(|| unsafe {
        // SAFETY: `result` was checked for null; caller guarantees exclusive mutable access.
        let res = &mut *result;
        if !res.data.is_null() && res.capacity > 0 {
            // SAFETY: `res.data` is non-null and `res.capacity > 0`; caller guarantees valid
            // `Vec<u8>` raw parts matching `res.size` and `res.capacity` with no double-free.
            let _ = Vec::from_raw_parts(res.data, res.size, res.capacity);
        }
        res.data = std::ptr::null_mut();
        res.size = 0;
        res.capacity = 0;
        res.total_quats = 0;
        res.capacity = 0;
    });
}