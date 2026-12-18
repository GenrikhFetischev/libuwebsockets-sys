//! Consumer of the v20.58.0 C API and the v1 adapter.
#![cfg(all(unix, target_pointer_width = "64"))]
use libuwebsockets_sys::*;
use std::ffi::c_int;
use std::hint::black_box;

// Historically exported without a declaration. Keep it private to the consumer.
extern "C" {
    fn uws_res_close(ssl: c_int, response: *mut uws_res_t);
}

#[test]
fn legacy_export_links() {
    black_box(uws_res_close as *const ());
}

#[test]
fn c_api_links() {
    // Keep relocations live even under optimization. Never call with dummy inputs.
    let exports: [*const (); 85] = [
        uws_create_app as *const (),
        uws_app_destroy as *const (),
        uws_app_get as *const (),
        uws_app_post as *const (),
        uws_app_options as *const (),
        uws_app_delete as *const (),
        uws_app_patch as *const (),
        uws_app_put as *const (),
        uws_app_head as *const (),
        uws_app_connect as *const (),
        uws_app_trace as *const (),
        uws_app_any as *const (),
        uws_app_run as *const (),
        uws_app_listen as *const (),
        uws_app_listen_with_config as *const (),
        uws_app_listen_domain as *const (),
        uws_app_listen_domain_with_options as *const (),
        uws_app_domain as *const (),
        uws_app_close as *const (),
        uws_constructor_failed as *const (),
        uws_num_subscribers as *const (),
        uws_publish as *const (),
        uws_get_native_handle as *const (),
        uws_remove_server_name as *const (),
        uws_add_server_name as *const (),
        uws_add_server_name_with_options as *const (),
        uws_missing_server_name as *const (),
        uws_filter as *const (),
        uws_ws as *const (),
        uws_ws_get_user_data as *const (),
        uws_ws_close as *const (),
        uws_ws_send as *const (),
        uws_ws_send_with_options as *const (),
        uws_ws_send_fragment as *const (),
        uws_ws_send_first_fragment as *const (),
        uws_ws_send_first_fragment_with_opcode as *const (),
        uws_ws_send_last_fragment as *const (),
        uws_ws_end as *const (),
        uws_ws_cork as *const (),
        uws_ws_subscribe as *const (),
        uws_ws_unsubscribe as *const (),
        uws_ws_is_subscribed as *const (),
        uws_ws_iterate_topics as *const (),
        uws_ws_publish as *const (),
        uws_ws_publish_with_options as *const (),
        uws_ws_get_buffered_amount as *const (),
        uws_ws_get_remote_address as *const (),
        uws_ws_get_remote_address_as_text as *const (),
        uws_res_end as *const (),
        uws_res_try_end as *const (),
        uws_res_cork as *const (),
        uws_res_pause as *const (),
        uws_res_resume as *const (),
        uws_res_write_continue as *const (),
        uws_res_write_status as *const (),
        uws_res_write_header as *const (),
        uws_res_write_header_int as *const (),
        uws_res_end_without_body as *const (),
        uws_res_write as *const (),
        uws_res_get_write_offset as *const (),
        uws_res_override_write_offset as *const (),
        uws_res_has_responded as *const (),
        uws_res_on_writable as *const (),
        uws_res_on_aborted as *const (),
        uws_res_on_data as *const (),
        uws_res_upgrade as *const (),
        uws_res_get_remote_address as *const (),
        uws_res_get_remote_address_as_text as *const (),
        uws_res_get_proxied_remote_address as *const (),
        uws_res_get_proxied_remote_address_as_text as *const (),
        uws_res_get_native_handle as *const (),
        uws_req_is_ancient as *const (),
        uws_req_get_yield as *const (),
        uws_req_set_yield as *const (),
        uws_req_get_url as *const (),
        uws_req_get_full_url as *const (),
        uws_req_get_method as *const (),
        uws_req_get_case_sensitive_method as *const (),
        uws_req_get_header as *const (),
        uws_req_for_each_header as *const (),
        uws_req_get_query as *const (),
        uws_req_get_parameter as *const (),
        uws_get_loop as *const (),
        uws_get_loop_with_native as *const (),
        uws_loop_defer as *const (),
    ];
    black_box(exports);
}

#[test]
fn adapter_v1_links() {
    // Keep relocations live even under optimization. Never call with dummy inputs.
    let exports: [*const (); 5] = [
        uws_rs_v1_abort_response as *const (),
        uws_rs_v1_loop as *const (),
        uws_rs_v1_release_loop as *const (),
        uws_rs_v1_defer as *const (),
        uws_rs_v1_on_data as *const (),
    ];
    black_box(exports);
}

#[path = "abi/signatures.rs"]
mod signatures;

#[path = "abi/layout.rs"]
mod layout;
