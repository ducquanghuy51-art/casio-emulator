#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

//! Zero-dependency WebAssembly linear-memory ABI for embedding `casio-core`
//! directly in Web browsers, Web Workers, and Node.js via `WebAssembly.instantiate()`.

use std::alloc::{Layout, alloc, dealloc};
use std::ptr;

use casio_core::conformance::ConformanceSession;

pub struct WasmHandle {
    session: ConformanceSession,
    last_response: Vec<u8>,
}

#[unsafe(no_mangle)]
pub extern "C" fn casio_wasm_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return ptr::null_mut();
    }
    let Ok(layout) = Layout::from_size_align(len, 1) else {
        return ptr::null_mut();
    };
    // SAFETY: layout has non-zero size and alignment 1.
    unsafe { alloc(layout) }
}

/// # Safety
/// `ptr` and `len` must match an active allocation returned by `casio_wasm_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_wasm_dealloc(ptr_buf: *mut u8, len: usize) {
    if ptr_buf.is_null() || len == 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(len, 1) {
        // SAFETY: caller guarantees `ptr_buf` was allocated with `casio_wasm_alloc(len)`.
        unsafe { dealloc(ptr_buf, layout) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn casio_wasm_new() -> *mut WasmHandle {
    Box::into_raw(Box::new(WasmHandle {
        session: ConformanceSession::new(),
        last_response: Vec::new(),
    }))
}

/// # Safety
/// `handle` must be null or a valid pointer returned by `casio_wasm_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_wasm_free(handle: *mut WasmHandle) {
    if !handle.is_null() {
        // SAFETY: caller guarantees handle came from `casio_wasm_new` and is freed once.
        let _ = unsafe { Box::from_raw(handle) };
    }
}

/// Executes a UTF-8 JSON command stored in WASM linear memory at `(req_ptr, req_len)`
/// and returns the byte length of the UTF-8 response accessible via `casio_wasm_response_ptr`.
///
/// # Safety
/// `handle` must be valid; `(req_ptr, req_len)` must point to readable memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_wasm_dispatch(
    handle: *mut WasmHandle,
    req_ptr: *const u8,
    req_len: usize,
) -> usize {
    let Some(h) = (unsafe { handle.as_mut() }) else {
        return 0;
    };
    let req_bytes = if req_ptr.is_null() || req_len == 0 {
        &[][..]
    } else {
        // SAFETY: caller guarantees valid linear-memory slice `(req_ptr, req_len)`.
        unsafe { std::slice::from_raw_parts(req_ptr, req_len) }
    };
    let resp = match std::str::from_utf8(req_bytes) {
        Ok(req) => h.session.dispatch_json(req),
        Err(_) => {
            r#"{"status":"error","errorCode":"Syntax ERROR","detail":"invalid UTF-8"}"#.to_string()
        }
    };
    h.last_response = resp.into_bytes();
    h.last_response.len()
}

/// # Safety
/// `handle` must be null or a valid pointer returned by `casio_wasm_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_wasm_reset_all(handle: *mut WasmHandle) {
    if let Some(h) = unsafe { handle.as_mut() } {
        h.session.reset_all();
        h.last_response.clear();
    }
}

/// Hot-path keystroke entry point by SSOT enum code (`0..50`).
/// Returns the byte length of the UTF-8 JSON response accessible via `casio_wasm_response_ptr`.
///
/// # Safety
/// `handle` must be a valid pointer returned by `casio_wasm_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_wasm_press_key(handle: *mut WasmHandle, key_code: u8) -> usize {
    let Some(h) = (unsafe { handle.as_mut() }) else {
        return 0;
    };
    let resp = h.session.press_key_code(key_code);
    h.last_response = resp.into_bytes();
    h.last_response.len()
}

/// # Safety
/// `handle` must be null or a valid pointer returned by `casio_wasm_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_wasm_response_ptr(handle: *const WasmHandle) -> *const u8 {
    match unsafe { handle.as_ref() } {
        Some(h) => h.last_response.as_ptr(),
        None => ptr::null(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_abi_dispatch_roundtrip() {
        let h = casio_wasm_new();
        let req = br#"{"cmd":"ssot_summary"}"#;
        let out_len = unsafe { casio_wasm_dispatch(h, req.as_ptr(), req.len()) };
        assert!(out_len > 0);
        let ptr = unsafe { casio_wasm_response_ptr(h) };
        let bytes = unsafe { std::slice::from_raw_parts(ptr, out_len) };
        let text = std::str::from_utf8(bytes).unwrap();
        assert!(text.contains("\"keys\":50"));
        assert!(text.contains("\"modes\":12"));

        // Hot-path press_key by enum code (0 = KEY_SHIFT) & reset_all
        let pk_len = unsafe { casio_wasm_press_key(h, 0) };
        assert!(pk_len > 0);
        let pk_ptr = unsafe { casio_wasm_response_ptr(h) };
        let pk_bytes = unsafe { std::slice::from_raw_parts(pk_ptr, pk_len) };
        let pk_text = std::str::from_utf8(pk_bytes).unwrap();
        assert!(pk_text.contains("\"status\":\"ok\""));

        // Out-of-range key code returns Argument ERROR without panic
        let bad_len = unsafe { casio_wasm_press_key(h, 255) };
        let bad_ptr = unsafe { casio_wasm_response_ptr(h) };
        let bad_bytes = unsafe { std::slice::from_raw_parts(bad_ptr, bad_len) };
        let bad_text = std::str::from_utf8(bad_bytes).unwrap();
        assert!(bad_text.contains("Argument ERROR"));

        unsafe { casio_wasm_reset_all(h) };
        unsafe { casio_wasm_free(h) };
    }
}
