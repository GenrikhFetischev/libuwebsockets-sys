#[allow(warnings)]
#[allow(clippy::all)]
pub mod bindings {
  include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

pub use bindings::*;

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
