#define _GNU_SOURCE
#include <pthread.h>
#include <dlfcn.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/prctl.h>
#include <stdarg.h>

static int (*real_setname)(pthread_t, const char *) = NULL;
static int (*real_prctl)(int, ...) = NULL;

static void note(void) {
    const char *f = getenv("READ_COUNT_FILE");
    if (!f) return;
    int fd = open(f, O_WRONLY | O_APPEND | O_CREAT, 0644);
    if (fd >= 0) {
        ssize_t ignored = write(fd, "1\n", 2);
        (void)ignored;
        close(fd);
    }
}

int pthread_setname_np(pthread_t t, const char *name) {
    if (!real_setname) real_setname = dlsym(RTLD_NEXT, "pthread_setname_np");
    if (name && strcmp(name, "bounded-work") == 0) note();
    return real_setname(t, name);
}

int prctl(int option, ...) {
    va_list ap;
    va_start(ap, option);
    unsigned long a2 = va_arg(ap, unsigned long);
    unsigned long a3 = va_arg(ap, unsigned long);
    unsigned long a4 = va_arg(ap, unsigned long);
    unsigned long a5 = va_arg(ap, unsigned long);
    va_end(ap);
    if (!real_prctl) real_prctl = dlsym(RTLD_NEXT, "prctl");
    if (option == PR_SET_NAME && a2) {
        const char *name = (const char *)a2;
        if (strcmp(name, "bounded-work") == 0) note();
    }
    return (int)real_prctl(option, a2, a3, a4, a5);
}
