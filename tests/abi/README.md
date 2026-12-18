# Reviewing the native ABI

The baseline comes from uWebSockets v20.58.0 (fc2b7be) and uSockets
2c1c6b5 with UWS_WITH_PROXY. Run both commands from the sys checkout
on each supported Linux and macOS LP64 target before accepting a pin.

```sh
cargo test
cargo test --no-default-features --features vendored
```

* `tests/abi.rs` holds the independent export inventory. The consumer
  takes the addresses of 85 C functions, five v1 adapter functions and
  the historical undeclared export. Raw uSockets declarations can include
  optional backends, so they receive type checks only.
* `signatures.rs` checks the target's bindgen output from the selected C
  headers, including callback typedefs, plus the handwritten Rust adapter
  declarations. Linking by name alone cannot authenticate a prebuilt
  library's implementation signatures.
* `layout.rs` freezes field types, offsets, sizes, alignments and enum
  values. Bindgen's unit tests also compare Rust layouts with the current
  C headers. C integer and character types follow the target toolchain.

In a disposable checkout, hide a declaration from bindgen to check for
a missing Rust item. Rename the definition of `uws_res_close` in the
bridge to check for an undefined symbol at link time. To check for
same-name callback drift at the original pin, change the expected
pre-open callback from `fn(c_int) -> c_int` to
`fn(*mut us_socket_context_t, c_int, *mut c_char, c_int) -> c_int`.
The assignment to `us_socket_context_on_pre_open` must fail to compile.

Require review of every baseline change. Include the old and new pins,
target, declaration or layout diff and downstream migration in the review.
Keep original exports in the inventory. Never regenerate expectations as
part of a build.
