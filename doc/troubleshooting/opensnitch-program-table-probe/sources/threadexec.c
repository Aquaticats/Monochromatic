/*
 * threadexec: calls execve from a thread that is not the process's leader, and
 * reports the program it becomes.
 *
 * usage: threadexec <program>
 *
 * The thread is created with pthread_create, so the running thread's process id
 * differs from the process's thread-group id at the moment the kernel's
 * sys_enter_execve tracepoint runs.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static const char *program;

static void *run(void *unused) {
    (void)unused;
    char *args[2] = {(char *)program, NULL};
    char *envp[1] = {NULL};
    execve(program, args, envp);
    fprintf(stderr, "threadexec: execve(%s) failed: %s\n", program, strerror(errno));
    return NULL;
}

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "usage: %s <program>\n", argv[0]);
        return 2;
    }
    program = argv[1];
    pthread_t t;
    if (pthread_create(&t, NULL, run, NULL) != 0) {
        perror("pthread_create");
        return 2;
    }
    pthread_join(t, NULL);
    return 0;
}
