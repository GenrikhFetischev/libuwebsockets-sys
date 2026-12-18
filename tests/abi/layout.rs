//! LP64 layout shared by the Linux and macOS matrix. Bindgen's own layout
//! tests independently compare generated Rust types to the current C headers.
use libuwebsockets_sys::*;
use std::ffi::{c_char, c_int, c_uint, c_ushort};
use std::mem::{align_of, offset_of, size_of};

macro_rules! layout {
    ($record:ty, $size:literal, $align:literal, { $($field:ident: $ty:ty = $offset:literal),+ $(,)? }) => {
        assert_eq!(size_of::<$record>(), $size, stringify!($record));
        assert_eq!(align_of::<$record>(), $align, stringify!($record));
        $(
            let _: fn($record) -> $ty = |record| record.$field;
            assert_eq!(offset_of!($record, $field), $offset, stringify!($record.$field));
        )+
    };
}

#[test]
fn public_records() {
    layout!(us_socket_context_options_t, 56, 8, {
        key_file_name: *const c_char = 0,
        cert_file_name: *const c_char = 8,
        passphrase: *const c_char = 16,
        dh_params_file_name: *const c_char = 24,
        ca_file_name: *const c_char = 32,
        ssl_ciphers: *const c_char = 40,
        ssl_prefer_low_memory_usage: c_int = 48,
    });
    layout!(uws_app_listen_config_t, 24, 8, {
        port: c_int = 0,
        host: *const c_char = 8,
        options: c_int = 16,
    });
    layout!(uws_try_end_result_t, 2, 1, {
        ok: bool = 0,
        has_responded: bool = 1,
    });
    layout!(uws_socket_behavior_t, 88, 8, {
        compression: uws_compress_options_t = 0,
        maxPayloadLength: c_uint = 4,
        idleTimeout: c_ushort = 8,
        maxBackpressure: c_uint = 12,
        closeOnBackpressureLimit: bool = 16,
        resetIdleTimeoutOnSend: bool = 17,
        sendPingsAutomatically: bool = 18,
        maxLifetime: c_ushort = 20,
        upgrade: uws_websocket_upgrade_handler = 24,
        open: uws_websocket_handler = 32,
        message: uws_websocket_message_handler = 40,
        drain: uws_websocket_handler = 48,
        ping: uws_websocket_ping_pong_handler = 56,
        pong: uws_websocket_ping_pong_handler = 64,
        close: uws_websocket_close_handler = 72,
        subscription: uws_websocket_subscription_handler = 80,
    });
}

#[test]
fn enum_values() {
    let _: c_uint = 0 as uws_opcode_t;
    let _: c_uint = 0 as uws_compress_options_t;
    let _: c_uint = 0 as uws_sendstatus_t;
    assert_eq!(LIBUS_LISTEN_DEFAULT, 0);
    assert_eq!(LIBUS_LISTEN_EXCLUSIVE_PORT, 1);
    assert_eq!(uws_compress_options_t__COMPRESSOR_MASK, 255);
    assert_eq!(uws_compress_options_t__DECOMPRESSOR_MASK, 3840);
    assert_eq!(uws_compress_options_t_DISABLED, 0);
    assert_eq!(uws_compress_options_t_SHARED_COMPRESSOR, 1);
    assert_eq!(uws_compress_options_t_SHARED_DECOMPRESSOR, 256);
    assert_eq!(uws_compress_options_t_DEDICATED_DECOMPRESSOR_32KB, 3840);
    assert_eq!(uws_compress_options_t_DEDICATED_DECOMPRESSOR_16KB, 3584);
    assert_eq!(uws_compress_options_t_DEDICATED_DECOMPRESSOR_8KB, 3328);
    assert_eq!(uws_compress_options_t_DEDICATED_DECOMPRESSOR_4KB, 3072);
    assert_eq!(uws_compress_options_t_DEDICATED_DECOMPRESSOR_2KB, 2816);
    assert_eq!(uws_compress_options_t_DEDICATED_DECOMPRESSOR_1KB, 2560);
    assert_eq!(uws_compress_options_t_DEDICATED_DECOMPRESSOR_512B, 2304);
    assert_eq!(uws_compress_options_t_DEDICATED_DECOMPRESSOR, 3840);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR_3KB, 145);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR_4KB, 146);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR_8KB, 163);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR_16KB, 180);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR_32KB, 197);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR_64KB, 214);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR_128KB, 231);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR_256KB, 248);
    assert_eq!(uws_compress_options_t_DEDICATED_COMPRESSOR, 248);
    assert_eq!(uws_opcode_t_CONTINUATION, 0);
    assert_eq!(uws_opcode_t_TEXT, 1);
    assert_eq!(uws_opcode_t_BINARY, 2);
    assert_eq!(uws_opcode_t_CLOSE, 8);
    assert_eq!(uws_opcode_t_PING, 9);
    assert_eq!(uws_opcode_t_PONG, 10);
    assert_eq!(uws_sendstatus_t_BACKPRESSURE, 0);
    assert_eq!(uws_sendstatus_t_SUCCESS, 1);
    assert_eq!(uws_sendstatus_t_DROPPED, 2);
}
