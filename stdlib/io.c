#include "bmtl/io.h"
#include "bmtl/syscall.h"
#include "bmtl/string.h"

static void write_int(int fd, long long n) {
    char buf[21];
    int i = 20;

    buf[i] = '\0';

    int neg = n < 0;
    unsigned long long u =
        neg ? -(unsigned long long)n : (unsigned long long)n;

    if (u == 0)
        buf[--i] = '0';

    while (u > 0) {
        buf[--i] = '0' + (u % 10);
        u /= 10;
    }

    if (neg)
        buf[--i] = '-';

    sys_write(fd, buf + i, 20 - i);
}

void btml_print(const char *s) {
    sys_write(1, s, strlen(s));
}

void btml_println(const char *s) {
    sys_write(1, s, strlen(s));
    sys_write(1, "\n", 1);
}

void btml_print_int(long long n) {
    write_int(1, n);
}

void btml_println_int(long long n) {
    write_int(1, n);
    sys_write(1, "\n", 1);
}
