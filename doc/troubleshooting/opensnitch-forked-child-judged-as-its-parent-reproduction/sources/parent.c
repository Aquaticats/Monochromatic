/*
 * parent: forks one child and has that child exec a named program.
 *
 * usage: parent <child-path> <env-bytes> <failed-tries> <port>
 *
 *   child-path    the program the forked child execs
 *   env-bytes     total size of the environment the child's execve is given,
 *                 spread over strings of about 120000 bytes (the kernel's
 *                 MAX_ARG_STRLEN is 131072, and a single string over it is
 *                 refused); 0 gives a nearly empty environment
 *   failed-tries  how many execve calls of a path that does not exist are made
 *                 before the real one, which makes the kernel program emit one
 *                 exec event for each failed try
 *   port          passed to the child as its own argument
 *
 * The child's outcome is the parent's outcome: 0 when the child's connect
 * succeeded, 1 when it failed.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

static char **build_env(long env_bytes) {
    if (env_bytes <= 0) {
        char **envp = calloc(2, sizeof(char *));
        envp[0] = strdup("PAD=0");
        envp[1] = NULL;
        return envp;
    }
    const long chunk = 120000;
    long strings = (env_bytes + chunk - 1) / chunk;
    char **envp = calloc((size_t)strings + 2, sizeof(char *));
    for (long i = 0; i < strings; i++) {
        size_t len = (size_t)chunk;
        char *s = malloc(len + 32);
        int off = snprintf(s, 32, "PAD%ld=", i);
        memset(s + off, 'x', len);
        s[off + len] = '\0';
        envp[i] = s;
    }
    envp[strings] = NULL;
    return envp;
}

int main(int argc, char **argv) {
    if (argc < 5) {
        fprintf(stderr, "usage: %s <child-path> <env-bytes> <failed-tries> <port>\n", argv[0]);
        return 2;
    }
    const char *child = argv[1];
    long env_bytes = atol(argv[2]);
    long failed_tries = atol(argv[3]);
    const char *port = argv[4];

    /*
     * The kernel refuses an argument-plus-environment space larger than a
     * quarter of RLIMIT_STACK (and 6 MiB at most).  An unlimited stack is what
     * lets the environment below be as large as 5.8 MB, which is what widens
     * the execve this probe is looking at.
     */
    struct rlimit stack_limit;
    if (getrlimit(RLIMIT_STACK, &stack_limit) == 0) {
        stack_limit.rlim_cur = RLIM_INFINITY;
        setrlimit(RLIMIT_STACK, &stack_limit);
    }

    /*
     * Drop the child's own file from the page cache, so that the kernel's read
     * of its header comes from the disk inside the execve.
     */
    int child_fd = open(child, O_RDONLY);
    if (child_fd >= 0) {
        posix_fadvise(child_fd, 0, 0, POSIX_FADV_DONTNEED);
        close(child_fd);
    }

    char **envp = build_env(env_bytes);
    char *child_argv[3] = {(char *)child, (char *)port, NULL};

    pid_t pid = fork();
    if (pid < 0) {
        perror("fork");
        return 2;
    }
    if (pid == 0) {
        for (long i = 0; i < failed_tries; i++) {
            char missing[256];
            snprintf(missing, sizeof(missing), "/nonexistent-%ld/child", i);
            execve(missing, child_argv, envp);
        }
        execve(child, child_argv, envp);
        fprintf(stderr, "parent: execve(%s) failed: %s\n", child, strerror(errno));
        _exit(127);
    }

    fprintf(stderr, "parent: forked child pid %d\n", (int)pid);
    int status = 0;
    if (waitpid(pid, &status, 0) < 0) {
        perror("waitpid");
        return 2;
    }
    if (WIFEXITED(status)) {
        fprintf(stderr, "parent: child exited %d\n", WEXITSTATUS(status));
        return WEXITSTATUS(status);
    }
    fprintf(stderr, "parent: child ended by signal %d\n", WTERMSIG(status));
    return 1;
}
