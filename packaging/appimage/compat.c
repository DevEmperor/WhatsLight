// What the libraries expect of a C library that is newer than the 2.28 the AppImage is built for
#define _GNU_SOURCE
#include <sys/syscall.h>
#include <sys/types.h>
#include <unistd.h>

// In glibc since 2.30
__attribute__((visibility("hidden"))) pid_t gettid(void)
{
    return (pid_t)syscall(SYS_gettid);
}
