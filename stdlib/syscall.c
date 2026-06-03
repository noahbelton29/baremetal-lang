#include "bmtl/syscall.h"

isize sys_write(int fd, const char *buf, usize len) {
#if defined(__x86_64__)

    isize ret;

    __asm__ volatile (
        "syscall"
        : "=a"(ret)
        : "0"(1), "D"((long)fd), "S"(buf), "d"(len)
        : "rcx", "r11", "memory"
    );

    return ret;

#elif defined(__aarch64__)

    register long x0 __asm__("x0") = fd;
    register const char *x1 __asm__("x1") = buf;
    register usize x2 __asm__("x2") = len;
    register long x8 __asm__("x8") = 64;
    register long ret __asm__("x0");

    __asm__ volatile(
        "svc #0"
        : "=r"(ret)
        : "r"(x0), "r"(x1), "r"(x2), "r"(x8)
        : "memory"
    );

    return ret;

#else
#error "unsupported architecture"
#endif
}

void sys_exit(int code) {
#if defined(__x86_64__)

    __asm__ volatile(
        "syscall"
        :
        : "a"(60), "D"((long)code)
        : "memory"
    );

#elif defined(__aarch64__)

    register long x0 __asm__("x0") = code;
    register long x8 __asm__("x8") = 93;

    __asm__ volatile(
        "svc #0"
        :
        : "r"(x0), "r"(x8)
        : "memory"
    );

#endif

    __builtin_unreachable();
}
