#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

//! Memory-safe, panic-free C ABI for embedding `casio-core` natively on
//! Android (NDK `.so`), iOS (`XCFramework` `.a`), Windows (`.dll`), Linux (`.so`),
//! and macOS (`.dylib` / `.a`) via `dart:ffi`, Swift, Kotlin/JNI, C, or C#.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use casio_core::conformance::ConformanceSession;

pub struct CasioHandle {
    session: ConformanceSession,
}

#[unsafe(no_mangle)]
pub extern "C" fn casio_new() -> *mut CasioHandle {
    Box::into_raw(Box::new(CasioHandle {
        session: ConformanceSession::new(),
    }))
}

/// # Safety
/// `handle` must be either null or a pointer previously returned by `casio_new` and not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_free(handle: *mut CasioHandle) {
    if !handle.is_null() {
        // SAFETY: caller guarantees `handle` came from `casio_new` and is freed at most once.
        let _ = unsafe { Box::from_raw(handle) };
    }
}

/// # Safety
/// `handle` must be either null or a valid pointer from `casio_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_reset_all(handle: *mut CasioHandle) {
    if let Some(h) = unsafe { handle.as_mut() } {
        h.session.reset_all();
    }
}

/// # Safety
/// `handle` must be a valid pointer from `casio_new`; `req_json` must be a valid NUL-terminated UTF-8 string.
/// The returned string must be released using `casio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_dispatch_json(
    handle: *mut CasioHandle,
    req_json: *const c_char,
) -> *mut c_char {
    let Some(h) = (unsafe { handle.as_mut() }) else {
        return to_c_string(
            r#"{"status":"error","errorCode":"Argument ERROR","detail":"null handle"}"#,
        );
    };
    if req_json.is_null() {
        return to_c_string(
            r#"{"status":"error","errorCode":"Argument ERROR","detail":"null request"}"#,
        );
    }
    // SAFETY: caller guarantees `req_json` is a valid NUL-terminated C string.
    let c_str = unsafe { CStr::from_ptr(req_json) };
    let Ok(req) = c_str.to_str() else {
        return to_c_string(
            r#"{"status":"error","errorCode":"Syntax ERROR","detail":"invalid UTF-8"}"#,
        );
    };
    let resp = h.session.dispatch_json(req);
    to_c_string(&resp)
}

/// Hot-path keystroke execution by SSOT key enum code (`0..50`).
/// Returns a UTF-8 JSON display frame string; caller must release with `casio_string_free`.
///
/// # Safety
/// `handle` must be either null or a valid pointer from `casio_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_press_key(
    handle: *mut CasioHandle,
    key_enum: u8,
) -> *mut c_char {
    let Some(h) = (unsafe { handle.as_mut() }) else {
        return to_c_string(
            r#"{"status":"error","errorCode":"Argument ERROR","detail":"null handle"}"#,
        );
    };
    let resp = h.session.press_key_code(key_enum);
    to_c_string(&resp)
}

/// # Safety
/// `ptr` must be either null or a string pointer returned by `casio_dispatch_json` / `casio_press_key` / `casio_version`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn casio_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: pointer was produced by `CString::into_raw`.
        let _ = unsafe { CString::from_raw(ptr) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn casio_version() -> *mut c_char {
    to_c_string(casio_core::ENGINE_VERSION)
}

fn to_c_string(s: &str) -> *mut c_char {
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => {
            let sanitized = s.replace('\0', "");
            match CString::new(sanitized) {
                Ok(cs) => cs.into_raw(),
                Err(_) => ptr::null_mut(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_abi_roundtrip_and_null_safety() {
        let handle = casio_new();
        assert!(!handle.is_null());

        let req = CString::new(r#"{"cmd":"ping"}"#).unwrap();
        let resp_ptr = unsafe { casio_dispatch_json(handle, req.as_ptr()) };
        assert!(!resp_ptr.is_null());
        let resp = unsafe { CStr::from_ptr(resp_ptr) }.to_str().unwrap();
        assert!(resp.contains("Casio fx-580VN X"));
        unsafe { casio_string_free(resp_ptr) };

        // Hot-path casio_press_key (0 = KEY_SHIFT) and invalid code (255)
        let pk_ptr = unsafe { casio_press_key(handle, 0) };
        let pk_str = unsafe { CStr::from_ptr(pk_ptr) }.to_str().unwrap();
        assert!(pk_str.contains("\"status\":\"ok\""));
        unsafe { casio_string_free(pk_ptr) };

        let bad_pk = unsafe { casio_press_key(handle, 255) };
        let bad_str = unsafe { CStr::from_ptr(bad_pk) }.to_str().unwrap();
        assert!(bad_str.contains("Argument ERROR"));
        unsafe { casio_string_free(bad_pk) };

        // Null pointer resilience
        let null_resp = unsafe { casio_dispatch_json(ptr::null_mut(), req.as_ptr()) };
        let null_str = unsafe { CStr::from_ptr(null_resp) }.to_str().unwrap();
        assert!(null_str.contains("Argument ERROR"));
        unsafe { casio_string_free(null_resp) };

        let null_pk = unsafe { casio_press_key(ptr::null_mut(), 0) };
        let null_pk_str = unsafe { CStr::from_ptr(null_pk) }.to_str().unwrap();
        assert!(null_pk_str.contains("Argument ERROR"));
        unsafe { casio_string_free(null_pk) };

        unsafe { casio_reset_all(handle) };
        unsafe { casio_free(handle) };
    }
}
