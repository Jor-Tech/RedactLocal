// One offline llama.cpp context per scan. Use the same non-streaming handler
// as llama-server, without starting an HTTP listener or storing page images.
#include "arg.h"
#include "server-context.h"
#include <iostream>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif

int main(int argc, char **argv) {
#ifdef _WIN32
    // Exchange UTF-8 bytes over the pipes, without CRT text translation.
    _setmode(_fileno(stdin), _O_BINARY);
    _setmode(_fileno(stdout), _O_BINARY);
#endif
    common_init();
    common_params params;
    if (!common_params_parse(argc, argv, params, LLAMA_EXAMPLE_SERVER)) return 1;
    llama_backend_init();
    server_context ctx;
    server_routes routes(params, ctx);
    if (!ctx.load_model(params)) return 1;
    routes.update_meta(ctx);
    std::thread worker([&] { ctx.start_loop(); });
    const std::function<bool()> stop = [] { return false; };
    server_http_req request{{}, {}, "/v1/chat/completions", {}, {}, {}, stop};
    std::cout << "ready" << std::endl;
    while (std::getline(std::cin, request.body)) {
        try {
            auto result = routes.post_chat_completions(request);
            std::cout << (result->status == 200 ? result->data : "{}") << std::endl;
        } catch (...) {
            std::cout << "{}" << std::endl;
        }
    }
    ctx.terminate();
    worker.join();
}
