#include "bmtl/syscall.h"

extern int main(void);

void _start(void) {
    sys_exit(main());
}
