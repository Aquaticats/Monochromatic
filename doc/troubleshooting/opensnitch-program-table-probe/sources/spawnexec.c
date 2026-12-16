/*
 * spawnexec: starts one program through posix_spawn, which the C library builds
 * on clone(CLONE_VM | CLONE_VFORK), and waits for it.
 *
 * usage: spawnexec <program>
 */
#define _GNU_SOURCE
#include <errno.h>
#include <spawn.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

extern char **environ;

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "usage: %s <program>\n", argv[0]);
        return 2;
    }
    posix_spawn_file_actions_t actions;
    posix_spawn_file_actions_init(&actions);
    pid_t pid = 0;
    char *args[2] = {argv[1], NULL};
    int rc = posix_spawn(&pid, argv[1], &actions, NULL, args, environ);
    if (rc != 0) {
        fprintf(stderr, "spawnexec: posix_spawn(%s) failed: %s\n", argv[1], strerror(rc));
        return 2;
    }
    int status = 0;
    waitpid(pid, &status, 0);
    posix_spawn_file_actions_destroy(&actions);
    return WIFEXITED(status) ? WEXITSTATUS(status) : 1;
}
