#include <libuwebsockets.h>

_Static_assert(UWS_ABI_REVISION == 2, "wrong UWS_ABI_REVISION");
_Static_assert(USOCKETS_ABI_REVISION == 2, "wrong USOCKETS_ABI_REVISION");
_Static_assert(UWS_ABI_TLS == EXPECTED_TLS, "wrong UWS_ABI_TLS");
_Static_assert(USOCKETS_ABI_TLS == EXPECTED_TLS, "wrong USOCKETS_ABI_TLS");

// These functions are supplied by the Rust adapter, outside the C API header.
extern void EXPECTED_ABI(void);
extern void *uws_rs_v1_loop(void);
extern void uws_rs_v1_release_loop(void *);
extern bool uws_rs_v1_defer(void *, void *, void (*)(void *), void (*)(void *));
extern void uws_rs_v1_abort_response(int, void *);
extern bool uws_rs_v1_on_data(int, void *, void (*)(void *, const char *, size_t, bool, void *),
                              void *, void (*)(void *));

// Only linked. Neither a target runtime nor an emulator is required.
int main(void) {
    EXPECTED_ABI();
    void *loop = uws_rs_v1_loop();
    uws_rs_v1_defer(loop, NULL, NULL, NULL);
    uws_rs_v1_release_loop(loop);
    uws_rs_v1_abort_response(0, NULL);
    uws_rs_v1_on_data(0, NULL, NULL, NULL, NULL);
    return !uws_get_loop();
}
