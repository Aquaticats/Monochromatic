/*
 * execs-from-a-thread: a process whose second thread calls execve.
 *
 * usage: execs-from-a-thread <gate-dir> <target> <port>
 *
 *   gate-dir  the folder both programs wait in, for the file named go-1
 *   target    the program the second thread becomes, built from
 *             connects-once.c, which waits for go-2, connects once, and waits
 *             for go-3 before it ends
 *   port      the port the target connects to
 *
 * The steps, each announced on standard output and each begun only once the
 * file it names is there:
 *
 *   probe pid <n> mode exec-from-a-thread   at the start, before go-1
 *   thread execs <target>                   the second thread calls execve
 *   target pid <n> ...                      the target's own first line, so the
 *                                           kernel has replaced the image
 *   connect-1 ok|failed: errno <n>          the target's connection
 *   target ending                           the process's one thread ends here
 *
 * The thread that calls execve is not the process's leader, and the kernel
 * makes it the leader with the group's id while the exec goes through.  This is
 * the shape the record says leaves an entry behind under the stock kernel
 * program.  The leader never returns: it is ended by the exec itself.
 *
 * A step that never gets its file gives up after 180 seconds and exits 9, so
 * that a lost step is a failed measurement and not a hung machine.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

static const char *gate_dir;
static const char *target;
static const char *port;

static void wait_for_gate(const char *name) {
    char path[512];
    if (snprintf(path, sizeof(path), "%s/%s", gate_dir, name) >= (int)sizeof(path)) {
        fprintf(stderr, "probe: the gate path is too long\n");
        _exit(9);
    }
    for (int tries = 0; tries < 9000; tries++) {
        if (access(path, F_OK) == 0) {
            return;
        }
        struct timespec pause = {0, 20 * 1000 * 1000};
        nanosleep(&pause, NULL);
    }
    fprintf(stderr, "probe: waited 180 seconds for %s\n", path);
    _exit(9);
}

static void *executing_thread(void *unused) {
    (void)unused;
    wait_for_gate("go-1");
    printf("thread execs %s\n", target);
    fflush(stdout);
    /* What: the execve the record's fault is about.
     * Why: this thread is not the process's leader, so the kernel stores the
     * event of this call under (group, this thread's id) and then makes this
     * thread the leader, under the group's id.
     */
    char *const target_argv[] = {
        (char *)target,
        (char *)gate_dir,
        (char *)port,
        (char *)"go-2",
        (char *)"go-3",
        NULL,
    };
    execv(target, target_argv);
    printf("thread exec failed: errno %d (%s)\n", errno, strerror(errno));
    fflush(stdout);
    _exit(9);
}

int main(int argc, char **argv) {
    if (argc != 4) {
        fprintf(stderr, "usage: %s <gate-dir> <target> <port>\n", argv[0]);
        return 2;
    }
    gate_dir = argv[1];
    target = argv[2];
    port = argv[3];

    printf("probe pid %d mode exec-from-a-thread\n", (int)getpid());
    fflush(stdout);

    pthread_t tid;
    if (pthread_create(&tid, NULL, executing_thread, NULL) != 0) {
        perror("pthread_create");
        return 2;
    }

    /* What: the leader does nothing after its thread calls execve.
     * Why: the exec ends this thread, so a leader that waited here would be
     * waiting on an event the exec itself causes.
     */
    for (;;) {
        pause();
    }
}
