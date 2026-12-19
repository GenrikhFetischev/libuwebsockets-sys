//! Raw uSockets callers must rebuild and update their pre-open handlers.
//! The callback receives the socket context, descriptor, IP bytes and IP length.
//! The old descriptor-only callback no longer type-checks.
//!
//! ```compile_fail,E0308
//! use libuwebsockets_sys::{us_socket_context_on_pre_open, us_socket_context_t};
//! use std::ffi::c_int;
//!
//! unsafe extern "C" fn old_handler(fd: c_int) -> c_int { fd }
//!
//! unsafe fn register(context: *mut us_socket_context_t) {
//!     unsafe { us_socket_context_on_pre_open(0, context, Some(old_handler)) }
//! }
//! ```

// Retain the native archives linked by the optional sys crates.
#[cfg(feature = "bundled-libuv")]
use libuv_sys2 as _;
#[cfg(feature = "bundled-zlib")]
use libz_sys as _;
#[cfg(feature = "bundled-openssl")]
use openssl_sys as _;

#[allow(warnings)]
#[allow(clippy::all)]
pub mod bindings {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

pub use bindings::*;

extern "C" {
    /// # Safety
    /// Pass a live response on its owning loop with matching SSL mode.
    pub fn uws_rs_v1_abort_response(ssl: std::ffi::c_int, response: *mut uws_res_t);
    /// # Safety
    /// Release the returned handle once after its last use.
    pub fn uws_rs_v1_loop() -> *mut std::ffi::c_void;
    /// # Safety
    /// Only release a live handle from uws_rs_v1_loop.
    pub fn uws_rs_v1_release_loop(handle: *mut std::ffi::c_void);
    /// # Safety
    /// Keep handle alive through this call. Either callback consumes state once.
    pub fn uws_rs_v1_defer(
        handle: *mut std::ffi::c_void,
        state: *mut std::ffi::c_void,
        run: unsafe extern "C" fn(*mut std::ffi::c_void),
        cancel: unsafe extern "C" fn(*mut std::ffi::c_void),
    ) -> bool;
    /// # Safety
    /// Pass a live response with matching SSL mode. The registration consumes one
    /// state reference even on failure. Both callbacks must be unwind-safe.
    pub fn uws_rs_v1_on_data(
        ssl: std::ffi::c_int,
        response: *mut uws_res_t,
        data: unsafe extern "C" fn(
            *mut uws_res_t,
            *const std::ffi::c_char,
            usize,
            bool,
            *mut std::ffi::c_void,
        ),
        state: *mut std::ffi::c_void,
        release: unsafe extern "C" fn(*mut std::ffi::c_void),
    ) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem;

    #[test]
    fn smoke_link_loop_and_non_ssl_app() {
        unsafe {
            let loop_ptr = uws_get_loop();
            assert!(!loop_ptr.is_null(), "uws_get_loop() returned null");

            let options: us_socket_context_options_t = mem::zeroed();
            let app = uws_create_app(0, options);
            assert!(!app.is_null(), "uws_create_app(0, ..) returned null");
            assert!(
                !uws_constructor_failed(0, app),
                "uws_constructor_failed(0, app) reported failure"
            );

            uws_app_close(0, app);
            uws_app_destroy(0, app);
        }
    }
}
