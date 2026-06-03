#include "bmtl/string.h"

usize strlen(const char *s) {
    usize n = 0;

    while (s[n])
        n++;

    return n;
}
