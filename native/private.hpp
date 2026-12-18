// Declarations missing from the copied C API. Force-include in both C++
// translation units so a changed definition fails during compilation.
#include "capi/libuwebsockets.h"

extern "C" {
void uws_res_close(int, uws_res_t *);
void *uws_rs_v1_loop() noexcept;
void uws_rs_v1_release_loop(void *) noexcept;
bool uws_rs_v1_defer(void *, void *, void (*)(void *), void (*)(void *)) noexcept;
void uws_rs_v1_abort_response(int, void *) noexcept;
bool uws_rs_v1_on_data(int, void *, void (*)(void *, const char *, size_t, bool, void *),
                       void *, void (*)(void *)) noexcept;
}
