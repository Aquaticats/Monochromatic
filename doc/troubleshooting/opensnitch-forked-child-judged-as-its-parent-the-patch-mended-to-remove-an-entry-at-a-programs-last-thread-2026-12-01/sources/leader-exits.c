/*
 * leader-exits: a process whose leader ends while another thread of it runs on.
 *
 * usage: leader-exits <gate-dir> <port>
 *
 *   gate-dir  the folder this program waits in.  It waits for a file named
 *             go-1, go-2, go-3 and go-4 in that order, so that the program
 *             reading the kernel's table of programs can look at the table at
 *             each step and let the program go on when it has.
 *   port      the port on the loopback address the program connects to
 *
 * The steps, each announced on standard output and each begun only once the
 * file it names is there:
 *
 *   probe pid <n> mode leader-exits   at the start, before go-1
 *   leader exiting                    the leader is about to end, before go-2
 *   second-thread connect-1 <ok|...>  it makes its first connection, before go-3
 *   second-thread connect-2 <ok|...>  it makes its second connection, before go-4
 *   second-thread ending              the last thread of the process ends here
 *
 * The leader ends with pthread_exit, so the process stays alive under a thread
 * that is not its leader.  This is the shape a test for the leader alone gets
 * wrong: the leader's exit is not the program's end.
 *
 * A step that never gets its file gives up after 180 seconds and exits 9, so
 * that a lost step is a failed measurement and not a hung machine.
 */
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <netinet/in.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <time.h>
#include <unistd.h>

static const char *gate_dir;
static int port;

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

/* What: one connection to the loopback address, and its errno if it fails.
 * Why: the errno is what tells a connection the daemon judged apart from one it
 * did not, and a listener that answers apart from a port nothing listens on.
 */
static int connect_once(void) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) {
        return errno;
    }
    struct sockaddr_in sa;
    memset(&sa, 0, sizeof sa);
    sa.sin_family = AF_INET;
    sa.sin_port = htons((unsigned short)port);
    sa.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    int connected = connect(fd, (struct sockaddr *)&sa, sizeof sa);
    int saved = errno;
    close(fd);
    return connected == 0 ? 0 : saved;
}

static void *second_thread(void *unused) {
    (void)unused;
    wait_for_gate("go-2");
    int first = connect_once();
    if (first == 0) {
        printf("second-thread connect-1 ok\n");
    } else {
        printf("second-thread connect-1 failed: errno %d (%s)\n", first, strerror(first));
    }
    fflush(stdout);

    wait_for_gate("go-3");
    int second = connect_once();
    if (second == 0) {
        printf("second-thread connect-2 ok\n");
    } else {
        printf("second-thread connect-2 failed: errno %d (%s)\n", second, strerror(second));
    }
    fflush(stdout);

    wait_for_gate("go-4");
    printf("second-thread ending\n");
    fflush(stdout);
    return NULL;
}

int main(int argc, char **argv) {
    if (argc != 3) {
        fprintf(stderr, "usage: %s <gate-dir> <port>\n", argv[0]);
        return 2;
    }
    gate_dir = argv[1];
    port = atoi(argv[2]);

    printf("probe pid %d mode leader-exits\n", (int)getpid());
    fflush(stdout);

    pthread_t tid;
    if (pthread_create(&tid, NULL, second_thread, NULL) != 0) {
        perror("pthread_create");
        return 2;
    }

    wait_for_gate("go-1");
    printf("leader exiting\n");
    fflush(stdout);
    /* What: the leader ends while the process lives on.
     * Why: the process's entry in the kernel's table must stay until the last
     * thread of the process ends, and this is the exit that must not remove it.
     */
    pthread_exit(NULL);
}
