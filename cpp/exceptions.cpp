#include <cstdio>
#include <cstdlib>
#include <cxxabi.h>
#include <exception>
#include <typeinfo>

extern "C" int __real___main_void();

namespace {

void nameException() {
    const char* name = abi::__cxa_current_exception_type()->name();
    int status = 0;
    const char* readable = abi::__cxa_demangle(name, nullptr, nullptr, &status);
    std::fprintf(stderr, "terminate called after throwing an instance of '%s'\n", status == 0 ? readable : name);
}

void report() {
    if (std::current_exception()) {
        try {
            throw;
        } catch (const std::exception& e) {
            nameException();
            std::fprintf(stderr, "  what():  %s\n", e.what());
        } catch (...) {
            nameException();
        }
    } else if (std::uncaught_exceptions()) {
        std::fputs("terminate called: an exception tried to leave a noexcept function or a destructor\n", stderr);
    } else {
        std::fputs("terminate called without an active exception\n", stderr);
    }
    std::abort();
}

__attribute__((constructor(101))) void prepare() { std::set_terminate(report); }

}

extern "C" int __wrap___main_void() {
    try {
        return __real___main_void();
    } catch (...) {
        std::terminate();
    }
}
