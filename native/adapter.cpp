#include "App.h"
#include <memory>
#include <mutex>

// Initialize after Loop::get, so this thread-local owner closes admission
// before the upstream LoopCleaner starts freeing the loop and its queues.
namespace {
struct Gate {
    std::mutex mutex;
    uWS::Loop *loop;
    explicit Gate(uWS::Loop *value) : loop(value) {}
};
using Handle = std::shared_ptr<Gate>;
struct Owner {
    Handle gate;
    ~Owner() {
        std::lock_guard<std::mutex> lock(gate->mutex);
        gate->loop = nullptr;
    }
};
}
extern "C" void *uws_rs_v1_loop() noexcept {
    try {
        auto *loop = uWS::Loop::get();
        thread_local Owner owner{std::make_shared<Gate>(loop)};
        return new Handle(owner.gate);
    } catch (...) { return nullptr; }
}
extern "C" void uws_rs_v1_release_loop(void *handle) noexcept {
    delete static_cast<Handle *>(handle);
}
extern "C" bool uws_rs_v1_defer(void *handle, void *state, void (*run)(void *),
                                 void (*cancel)(void *)) noexcept {
    auto owner = std::unique_ptr<void, decltype(cancel)>(state, cancel);
    if (!handle) return false;
    try {
        auto &gate = **static_cast<Handle *>(handle);
        std::lock_guard<std::mutex> lock(gate.mutex);
        if (!gate.loop) return false;
        gate.loop->defer([run, work = std::move(owner)]() mutable {
            if (work) run(work.release());
        });
        return true;
    } catch (...) { return false; }
}

// A failed stream cannot safely emit another status or a successful trailer.
extern "C" void uws_rs_v1_abort_response(int ssl, void *response) noexcept {
    try {
        if (ssl) static_cast<uWS::HttpResponse<true> *>(response)->close();
        else static_cast<uWS::HttpResponse<false> *>(response)->close();
    } catch (...) {
        // Never unwind into Rust.
    }
}

// This registration outlives response completion if the request body is unfinished.
// The versioned symbol also makes incompatible external libraries fail at link time.
extern "C" bool uws_rs_v1_on_data(int ssl, void *response,
    void (*data)(void *, const char *, size_t, bool, void *),
    void *state, void (*release)(void *)) noexcept {
    try {
        auto callback = [response, data, owner = std::unique_ptr<void, decltype(release)>(state, release)]
                        (std::string_view chunk, bool last) {
            data(response, chunk.data(), chunk.size(), last, owner.get());
        };
        if (ssl) {
            static_cast<uWS::HttpResponse<true> *>(response)->onData(std::move(callback));
        } else {
            static_cast<uWS::HttpResponse<false> *>(response)->onData(std::move(callback));
        }
        return true;
    } catch (...) {
        return false;
    }
}

// Link-time identity for the four-argument uSockets pre-open callback.
#ifdef LIBUS_USE_OPENSSL
extern "C" void uws_rs_abi_2_tls() noexcept {}
#else
extern "C" void uws_rs_abi_2_plain() noexcept {}
#endif
