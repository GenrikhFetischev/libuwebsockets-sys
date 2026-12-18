//! Frozen C signatures. Each assignment checks the bindings generated for this target.
use libuwebsockets_sys::*;
use std::ffi::{c_char, c_int, c_longlong, c_uint, c_ushort, c_void};

const _: uws_websocket_handler = None::<unsafe extern "C" fn(*mut uws_websocket_t, *mut c_void)>;
const _: uws_websocket_message_handler = None::<
    unsafe extern "C" fn(*mut uws_websocket_t, *const c_char, usize, uws_opcode_t, *mut c_void),
>;
const _: uws_websocket_ping_pong_handler =
    None::<unsafe extern "C" fn(*mut uws_websocket_t, *const c_char, usize, *mut c_void)>;
const _: uws_websocket_close_handler =
    None::<unsafe extern "C" fn(*mut uws_websocket_t, c_int, *const c_char, usize, *mut c_void)>;
const _: uws_websocket_upgrade_handler = None::<
    unsafe extern "C" fn(*mut uws_res_t, *mut uws_req_t, *mut uws_socket_context_t, *mut c_void),
>;
const _: uws_websocket_subscription_handler = None::<
    unsafe extern "C" fn(*mut uws_websocket_t, *const c_char, usize, c_int, c_int, *mut c_void),
>;
const _: uws_listen_handler =
    None::<unsafe extern "C" fn(*mut us_listen_socket_t, uws_app_listen_config_t, *mut c_void)>;
const _: uws_listen_domain_handler =
    None::<unsafe extern "C" fn(*mut us_listen_socket_t, *const c_char, usize, c_int, *mut c_void)>;
const _: uws_method_handler =
    None::<unsafe extern "C" fn(*mut uws_res_t, *mut uws_req_t, *mut c_void)>;
const _: uws_filter_handler = None::<unsafe extern "C" fn(*mut uws_res_t, c_int, *mut c_void)>;
const _: uws_missing_server_handler =
    None::<unsafe extern "C" fn(*const c_char, usize, *mut c_void)>;
const _: uws_get_headers_server_handler =
    None::<unsafe extern "C" fn(*const c_char, usize, *const c_char, usize, *mut c_void)>;

// Raw uSockets
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> *mut c_char = us_socket_send_buffer;
const _: unsafe extern "C" fn(*mut us_udp_packet_buffer_t, c_int) -> *mut c_char =
    us_udp_packet_buffer_payload;
const _: unsafe extern "C" fn(*mut us_udp_packet_buffer_t, c_int) -> c_int =
    us_udp_packet_buffer_payload_length;
const _: unsafe extern "C" fn(*mut us_udp_packet_buffer_t, c_int, *mut c_char) -> c_int =
    us_udp_packet_buffer_local_ip;
const _: unsafe extern "C" fn(*mut us_udp_socket_t) -> c_int = us_udp_socket_bound_port;
const _: unsafe extern "C" fn(*mut us_udp_packet_buffer_t, c_int) -> *mut c_char =
    us_udp_packet_buffer_peer;
const _: unsafe extern "C" fn(*mut us_udp_packet_buffer_t, c_int) -> c_int =
    us_udp_packet_buffer_ecn;
const _: unsafe extern "C" fn(*mut us_udp_socket_t, *mut us_udp_packet_buffer_t) -> c_int =
    us_udp_socket_receive;
const _: unsafe extern "C" fn(
    *mut us_udp_packet_buffer_t,
    c_int,
    c_int,
    *mut c_void,
    c_int,
    *mut c_void,
) = us_udp_buffer_set_packet_payload;
const _: unsafe extern "C" fn(*mut us_udp_socket_t, *mut us_udp_packet_buffer_t, c_int) -> c_int =
    us_udp_socket_send;
const _: unsafe extern "C" fn() -> *mut us_udp_packet_buffer_t = us_create_udp_packet_buffer;
const _: unsafe extern "C" fn(
    *mut us_loop_t,
    *mut us_udp_packet_buffer_t,
    Option<unsafe extern "C" fn(*mut us_udp_socket_t, *mut us_udp_packet_buffer_t, c_int)>,
    Option<unsafe extern "C" fn(*mut us_udp_socket_t)>,
    *const c_char,
    c_ushort,
    *mut c_void,
) -> *mut us_udp_socket_t = us_create_udp_socket;
const _: unsafe extern "C" fn(*mut us_udp_socket_t) -> *mut c_void = us_udp_socket_user;
const _: unsafe extern "C" fn(*mut us_udp_socket_t, *const c_char, c_uint) -> c_int =
    us_udp_socket_bind;
const _: unsafe extern "C" fn(*mut us_loop_t, c_int, c_uint) -> *mut us_timer_t = us_create_timer;
const _: unsafe extern "C" fn(*mut us_timer_t) -> *mut c_void = us_timer_ext;
const _: unsafe extern "C" fn(*mut us_timer_t) = us_timer_close;
const _: unsafe extern "C" fn(
    *mut us_timer_t,
    Option<unsafe extern "C" fn(*mut us_timer_t)>,
    c_int,
    c_int,
) = us_timer_set;
const _: unsafe extern "C" fn(*mut us_timer_t) -> *mut us_loop_t = us_timer_loop;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t) -> c_ushort =
    us_socket_context_timestamp;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    *const c_char,
    us_socket_context_options_t,
    *mut c_void,
) = us_socket_context_add_server_name;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t, *const c_char) =
    us_socket_context_remove_server_name;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_context_t, *const c_char)>,
) = us_socket_context_on_server_name;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> *mut c_void =
    us_socket_server_name_userdata;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t, *const c_char) -> *mut c_void =
    us_socket_context_find_server_name_userdata;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t) -> *mut c_void =
    us_socket_context_get_native_handle;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_loop_t,
    c_int,
    us_socket_context_options_t,
) -> *mut us_socket_context_t = us_create_socket_context;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t) = us_socket_context_free;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_context_t, c_int, *mut c_char, c_int) -> c_int>,
) = us_socket_context_on_pre_open;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_t, c_int, *mut c_char, c_int) -> *mut us_socket_t>,
) = us_socket_context_on_open;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_t, c_int, *mut c_void) -> *mut us_socket_t>,
) = us_socket_context_on_close;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_t, *mut c_char, c_int) -> *mut us_socket_t>,
) = us_socket_context_on_data;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_t) -> *mut us_socket_t>,
) = us_socket_context_on_writable;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_t) -> *mut us_socket_t>,
) = us_socket_context_on_timeout;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_t) -> *mut us_socket_t>,
) = us_socket_context_on_long_timeout;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_t, c_int) -> *mut us_socket_t>,
) = us_socket_context_on_connect_error;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    Option<unsafe extern "C" fn(*mut us_socket_t) -> *mut us_socket_t>,
) = us_socket_context_on_end;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t) -> *mut c_void =
    us_socket_context_ext;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t) = us_socket_context_close;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    *const c_char,
    c_int,
    c_int,
    c_int,
) -> *mut us_listen_socket_t = us_socket_context_listen;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    *const c_char,
    c_int,
    c_int,
) -> *mut us_listen_socket_t = us_socket_context_listen_unix;
const _: unsafe extern "C" fn(c_int, *mut us_listen_socket_t) = us_listen_socket_close;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    c_int,
    c_uint,
    *mut c_char,
    c_int,
) -> *mut us_socket_t = us_adopt_accepted_socket;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    *const c_char,
    c_int,
    *const c_char,
    c_int,
    c_int,
) -> *mut us_socket_t = us_socket_context_connect;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    *const c_char,
    c_int,
    c_int,
) -> *mut us_socket_t = us_socket_context_connect_unix;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> c_int = us_socket_is_established;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> *mut us_socket_t =
    us_socket_close_connecting;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t) -> *mut us_loop_t =
    us_socket_context_loop;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_context_t,
    *mut us_socket_t,
    c_int,
) -> *mut us_socket_t = us_socket_context_adopt_socket;
const _: unsafe extern "C" fn(c_int, *mut us_socket_context_t, c_int) -> *mut us_socket_context_t =
    us_create_child_socket_context;
const _: unsafe extern "C" fn(
    *mut c_void,
    Option<unsafe extern "C" fn(*mut us_loop_t)>,
    Option<unsafe extern "C" fn(*mut us_loop_t)>,
    Option<unsafe extern "C" fn(*mut us_loop_t)>,
    c_uint,
) -> *mut us_loop_t = us_create_loop;
const _: unsafe extern "C" fn(*mut us_loop_t) = us_loop_free;
const _: unsafe extern "C" fn(*mut us_loop_t) -> *mut c_void = us_loop_ext;
const _: unsafe extern "C" fn(*mut us_loop_t) = us_loop_run;
const _: unsafe extern "C" fn(*mut us_loop_t) = us_wakeup_loop;
const _: unsafe extern "C" fn(*mut us_loop_t) = us_loop_integrate;
const _: unsafe extern "C" fn(*mut us_loop_t) -> c_longlong = us_loop_iteration_number;
const _: unsafe extern "C" fn(*mut us_loop_t, c_int, c_uint) -> *mut us_poll_t = us_create_poll;
const _: unsafe extern "C" fn(*mut us_poll_t, *mut us_loop_t) = us_poll_free;
const _: unsafe extern "C" fn(*mut us_poll_t, c_int, c_int) = us_poll_init;
const _: unsafe extern "C" fn(*mut us_poll_t, *mut us_loop_t, c_int) = us_poll_start;
const _: unsafe extern "C" fn(*mut us_poll_t, *mut us_loop_t, c_int) = us_poll_change;
const _: unsafe extern "C" fn(*mut us_poll_t, *mut us_loop_t) = us_poll_stop;
const _: unsafe extern "C" fn(*mut us_poll_t) -> c_int = us_poll_events;
const _: unsafe extern "C" fn(*mut us_poll_t) -> *mut c_void = us_poll_ext;
const _: unsafe extern "C" fn(*mut us_poll_t) -> c_int = us_poll_fd;
const _: unsafe extern "C" fn(*mut us_poll_t, *mut us_loop_t, c_uint) -> *mut us_poll_t =
    us_poll_resize;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> *mut c_void = us_socket_get_native_handle;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t, *const c_char, c_int, c_int) -> c_int =
    us_socket_write;
const _: unsafe extern "C" fn(
    c_int,
    *mut us_socket_t,
    *const c_char,
    c_int,
    *const c_char,
    c_int,
) -> c_int = us_socket_write2;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t, c_uint) = us_socket_timeout;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t, c_uint) = us_socket_long_timeout;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> *mut c_void = us_socket_ext;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> *mut us_socket_context_t =
    us_socket_context;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) = us_socket_flush;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) = us_socket_shutdown;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) = us_socket_shutdown_read;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> c_int = us_socket_is_shut_down;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> c_int = us_socket_is_closed;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t, c_int, *mut c_void) -> *mut us_socket_t =
    us_socket_close;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> c_int = us_socket_local_port;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t) -> c_int = us_socket_remote_port;
const _: unsafe extern "C" fn(c_int, *mut us_socket_t, *mut c_char, *mut c_int) =
    us_socket_remote_address;

// uWebSockets
const _: unsafe extern "C" fn(c_int, us_socket_context_options_t) -> *mut uws_app_t =
    uws_create_app;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t) = uws_app_destroy;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_get;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_post;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_options;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_delete;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_patch;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_put;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_head;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_connect;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_trace;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_method_handler,
    *mut c_void,
) = uws_app_any;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t) = uws_app_run;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t, c_int, uws_listen_handler, *mut c_void) =
    uws_app_listen;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    uws_app_listen_config_t,
    uws_listen_handler,
    *mut c_void,
) = uws_app_listen_with_config;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    usize,
    uws_listen_domain_handler,
    *mut c_void,
) = uws_app_listen_domain;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    usize,
    c_int,
    uws_listen_domain_handler,
    *mut c_void,
) = uws_app_listen_domain_with_options;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t, *const c_char, usize) = uws_app_domain;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t) = uws_app_close;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t) -> bool = uws_constructor_failed;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t, *const c_char, usize) -> c_uint =
    uws_num_subscribers;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    usize,
    *const c_char,
    usize,
    uws_opcode_t,
    bool,
) -> bool = uws_publish;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t) -> *mut c_void = uws_get_native_handle;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t, *const c_char, usize) = uws_remove_server_name;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t, *const c_char, usize) = uws_add_server_name;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    usize,
    us_socket_context_options_t,
) = uws_add_server_name_with_options;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t, uws_missing_server_handler, *mut c_void) =
    uws_missing_server_name;
const _: unsafe extern "C" fn(c_int, *mut uws_app_t, uws_filter_handler, *mut c_void) = uws_filter;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_app_t,
    *const c_char,
    uws_socket_behavior_t,
    *mut c_void,
) = uws_ws;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t) -> *mut c_void = uws_ws_get_user_data;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t) = uws_ws_close;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    *const c_char,
    usize,
    uws_opcode_t,
) -> uws_sendstatus_t = uws_ws_send;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    *const c_char,
    usize,
    uws_opcode_t,
    bool,
    bool,
) -> uws_sendstatus_t = uws_ws_send_with_options;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    *const c_char,
    usize,
    bool,
) -> uws_sendstatus_t = uws_ws_send_fragment;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    *const c_char,
    usize,
    bool,
) -> uws_sendstatus_t = uws_ws_send_first_fragment;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    *const c_char,
    usize,
    uws_opcode_t,
    bool,
) -> uws_sendstatus_t = uws_ws_send_first_fragment_with_opcode;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    *const c_char,
    usize,
    bool,
) -> uws_sendstatus_t = uws_ws_send_last_fragment;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t, c_int, *const c_char, usize) =
    uws_ws_end;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    Option<unsafe extern "C" fn(*mut c_void)>,
    *mut c_void,
) = uws_ws_cork;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t, *const c_char, usize) -> bool =
    uws_ws_subscribe;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t, *const c_char, usize) -> bool =
    uws_ws_unsubscribe;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t, *const c_char, usize) -> bool =
    uws_ws_is_subscribed;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    Option<unsafe extern "C" fn(*const c_char, usize, *mut c_void)>,
    *mut c_void,
) = uws_ws_iterate_topics;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    *const c_char,
    usize,
    *const c_char,
    usize,
) -> bool = uws_ws_publish;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_websocket_t,
    *const c_char,
    usize,
    *const c_char,
    usize,
    uws_opcode_t,
    bool,
) -> bool = uws_ws_publish_with_options;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t) -> c_uint = uws_ws_get_buffered_amount;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t, *mut *const c_char) -> usize =
    uws_ws_get_remote_address;
const _: unsafe extern "C" fn(c_int, *mut uws_websocket_t, *mut *const c_char) -> usize =
    uws_ws_get_remote_address_as_text;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *const c_char, usize, bool) = uws_res_end;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_res_t,
    *const c_char,
    usize,
    u64,
    bool,
) -> uws_try_end_result_t = uws_res_try_end;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_res_t,
    Option<unsafe extern "C" fn(*mut uws_res_t, *mut c_void)>,
    *mut c_void,
) = uws_res_cork;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t) = uws_res_pause;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t) = uws_res_resume;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t) = uws_res_write_continue;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *const c_char, usize) = uws_res_write_status;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *const c_char, usize, *const c_char, usize) =
    uws_res_write_header;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *const c_char, usize, u64) =
    uws_res_write_header_int;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, bool) = uws_res_end_without_body;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *const c_char, usize) -> bool = uws_res_write;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t) -> u64 = uws_res_get_write_offset;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, u64) = uws_res_override_write_offset;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t) -> bool = uws_res_has_responded;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_res_t,
    Option<unsafe extern "C" fn(*mut uws_res_t, u64, *mut c_void) -> bool>,
    *mut c_void,
) = uws_res_on_writable;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_res_t,
    Option<unsafe extern "C" fn(*mut uws_res_t, *mut c_void)>,
    *mut c_void,
) = uws_res_on_aborted;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_res_t,
    Option<unsafe extern "C" fn(*mut uws_res_t, *const c_char, usize, bool, *mut c_void)>,
    *mut c_void,
) = uws_res_on_data;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_res_t,
    *mut c_void,
    *const c_char,
    usize,
    *const c_char,
    usize,
    *const c_char,
    usize,
    *mut uws_socket_context_t,
) = uws_res_upgrade;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *mut *const c_char) -> usize =
    uws_res_get_remote_address;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *mut *const c_char) -> usize =
    uws_res_get_remote_address_as_text;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *mut *const c_char) -> usize =
    uws_res_get_proxied_remote_address;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t, *mut *const c_char) -> usize =
    uws_res_get_proxied_remote_address_as_text;
const _: unsafe extern "C" fn(c_int, *mut uws_res_t) -> *mut c_void = uws_res_get_native_handle;
const _: unsafe extern "C" fn(*mut uws_req_t) -> bool = uws_req_is_ancient;
const _: unsafe extern "C" fn(*mut uws_req_t) -> bool = uws_req_get_yield;
const _: unsafe extern "C" fn(*mut uws_req_t, bool) = uws_req_set_yield;
const _: unsafe extern "C" fn(*mut uws_req_t, *mut *const c_char) -> usize = uws_req_get_url;
const _: unsafe extern "C" fn(*mut uws_req_t, *mut *const c_char) -> usize = uws_req_get_full_url;
const _: unsafe extern "C" fn(*mut uws_req_t, *mut *const c_char) -> usize = uws_req_get_method;
const _: unsafe extern "C" fn(*mut uws_req_t, *mut *const c_char) -> usize =
    uws_req_get_case_sensitive_method;
const _: unsafe extern "C" fn(*mut uws_req_t, *const c_char, usize, *mut *const c_char) -> usize =
    uws_req_get_header;
const _: unsafe extern "C" fn(*mut uws_req_t, uws_get_headers_server_handler, *mut c_void) =
    uws_req_for_each_header;
const _: unsafe extern "C" fn(*mut uws_req_t, *const c_char, usize, *mut *const c_char) -> usize =
    uws_req_get_query;
const _: unsafe extern "C" fn(*mut uws_req_t, c_ushort, *mut *const c_char) -> usize =
    uws_req_get_parameter;
const _: unsafe extern "C" fn() -> *mut us_loop_t = uws_get_loop;
const _: unsafe extern "C" fn(*mut c_void) -> *mut us_loop_t = uws_get_loop_with_native;
const _: unsafe extern "C" fn(
    *mut us_loop_t,
    Option<unsafe extern "C" fn(*mut c_void)>,
    *mut c_void,
) = uws_loop_defer;

// v1 adapter
const _: unsafe extern "C" fn(c_int, *mut uws_res_t) = uws_rs_v1_abort_response;
const _: unsafe extern "C" fn() -> *mut c_void = uws_rs_v1_loop;
const _: unsafe extern "C" fn(*mut c_void) = uws_rs_v1_release_loop;
const _: unsafe extern "C" fn(
    *mut c_void,
    *mut c_void,
    unsafe extern "C" fn(*mut c_void),
    unsafe extern "C" fn(*mut c_void),
) -> bool = uws_rs_v1_defer;
const _: unsafe extern "C" fn(
    c_int,
    *mut uws_res_t,
    unsafe extern "C" fn(*mut uws_res_t, *const c_char, usize, bool, *mut c_void),
    *mut c_void,
    unsafe extern "C" fn(*mut c_void),
) -> bool = uws_rs_v1_on_data;
