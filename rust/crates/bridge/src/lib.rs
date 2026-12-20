use engine::{Job, Result, fail, response};
use serde_json::Value;
use std::{
    ffi::{CString, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
    sync::atomic::Ordering::Relaxed,
};
#[unsafe(no_mangle)]
pub extern "C" fn cv1_create() -> *mut Job {
    Box::into_raw(Box::default())
}
/// # Safety
/// A null pointer or a live cv1_create result. All other uses must have ended.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cv1_drop(p: *mut Job) {
    if !p.is_null() {
        drop(unsafe { Box::from_raw(p) })
    }
}
/// # Safety
/// A null pointer or live job must be supplied.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cv1_cancel(p: *const Job) {
    if let Some(j) = unsafe { p.as_ref() } {
        j.cancel()
    }
}
/// # Safety
/// Supply a live job or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cv1_bytes(p: *const Job) -> u64 {
    unsafe { p.as_ref() }.map_or(0, |j| j.bytes.load(Relaxed))
}
/// # Safety
/// Supply a live job or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cv1_files(p: *const Job) -> u64 {
    unsafe { p.as_ref() }.map_or(0, |j| j.files.load(Relaxed))
}
fn protect(f: impl FnOnce() -> Result<Value>) -> *mut c_char {
    let value = catch_unwind(AssertUnwindSafe(|| response(f()).to_string())).unwrap_or_else(|_| {
        response(Err(fail("internal", "Engine stopped unexpectedly."))).to_string()
    });
    CString::new(value).unwrap_or_default().into_raw()
}
/// # Safety
/// Supply a live job and a readable slice of len bytes for this call.
/// The caller releases the result once with cv1_free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cv1_request(p: *const Job, bytes: *const u8, len: usize) -> *mut c_char {
    protect(|| {
        if p.is_null() || bytes.is_null() || len > 65536 {
            return Err(fail("request", "Invalid request buffer."));
        }
        let s = unsafe { std::slice::from_raw_parts(bytes, len) };
        engine::dispatch(serde_json::from_slice(s)?, unsafe { &*p })
    })
}
/// # Safety
/// Only the native launcher after consent. Inputs must be live, NUL-terminated UTF-8.
/// Release the result once with cv1_free.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cv1_launch_confirmed(
    p: *const Job,
    app: *const c_char,
    support: *const c_char,
) -> *mut c_char {
    protect(|| {
        if p.is_null() || app.is_null() || support.is_null() {
            return Err(fail("request", "Missing paths."));
        }
        let path = |s| {
            unsafe { std::ffi::CStr::from_ptr(s) }
                .to_str()
                .map(std::path::Path::new)
                .map_err(|_| fail("path", "Invalid UTF-8."))
        };
        engine::native::launch(
            path(app)?,
            path(support)?,
            engine::native::Action::Portable,
            unsafe { &*p },
        )
    })
}
/// # Safety
/// Native launcher only. Supply a live job, two valid UTF-8 C strings and
/// len readable request bytes. Execution actions require prior user consent.
/// Return value must be released once with cv1_free.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cv2_launch_action(
    p: *const Job,
    app: *const c_char,
    support: *const c_char,
    bytes: *const u8,
    len: usize,
) -> *mut c_char {
    protect(|| {
        if p.is_null() || app.is_null() || support.is_null() || bytes.is_null() || len > 65536 {
            return Err(fail("request", "Invalid launch request."));
        }
        let path = |s| {
            unsafe { std::ffi::CStr::from_ptr(s) }
                .to_str()
                .map(std::path::Path::new)
                .map_err(|_| fail("path", "Invalid UTF-8."))
        };
        let action = serde_json::from_slice(unsafe { std::slice::from_raw_parts(bytes, len) })?;
        engine::native::launch(path(app)?, path(support)?, action, unsafe { &*p })
    })
}
/// # Safety
/// Only pass null or a string returned by this ABI, once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cv1_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ownership_and_cancel() {
        let p = cv1_create();
        let b = br#"{"op":"diagnostics"}"#;
        unsafe {
            for ok in [true, false] {
                let s = cv1_request(p, b.as_ptr(), b.len());
                let v: Value =
                    serde_json::from_slice(std::ffi::CStr::from_ptr(s).to_bytes()).unwrap();
                assert_eq!(v["ok"], ok);
                cv1_free(s);
                cv1_cancel(p);
            }
            let s = cv1_request(p, std::ptr::null(), 1);
            assert!(!s.is_null());
            cv1_free(s);
            cv1_drop(p)
        }
    }
}
