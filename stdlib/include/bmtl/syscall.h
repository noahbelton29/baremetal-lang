#ifndef BMTL_SYSCALL_H
#define BMTL_SYSCALL_H

#include "types.h"

isize sys_write(int fd, const char *buf, usize len);
void sys_exit(int code);

#endif
