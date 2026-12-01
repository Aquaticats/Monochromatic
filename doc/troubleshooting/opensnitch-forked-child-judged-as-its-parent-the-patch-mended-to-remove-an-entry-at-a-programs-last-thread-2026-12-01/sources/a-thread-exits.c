/*
 * a-thread-exits: one process, one connection before and one after a thread
 * that is not its leader has ended, and the process alive throughout.
 *
 * usage: a-thread-exits <gate-dir> <port> <thread|single>
 *
 *   gate-dir  the folder this program waits in.  It waits for a file named
 *             go-1, go-2, go-3 and go-4 in that order, so that the program
 *             reading the kernel's table of programs can look at the table at
 *             each step and let the program go on when it has.
 *   port      the port on the loopback address the program connects to
 *   thread    a second thread is made at the start, and it ends after go-2
 *   single    no second thread is made at all; this is the control, in which
 *             only the leader is left to end
 *
 * The four steps, each announced on standard output and each begun only once
 * the file it names is there:
 *
 *   probe pid <n> mode <mode>   at the start, before go-1
 *   connect-1 ok                after go-1, before go-2
 *   second-thread exited        after go-2, once the second thread has really
 *                               ended (pthread_join returned, so the kernel's
 *                               exit tracepoint has already run for it), or
 *                               `second-thread none` in single mode
 *   connect-2 ok                after go-3, before go-4
 *
 * Then it ends, and ending is what the last step measures.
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

static void print_connect(const char *which, int result) {
    if (result == 0) {
        printf("%s ok\n", which);
    } else {
        printf("%s failed: errno %d (%s)\n", which, result, strerror(result));
    }
    fflush(stdout);
}

static void *second_thread(void *unused) {
    (void)unused;
    /* What: the thread that is not the process's leader ends here.
     * Why: its end is the event this probe exists to measure, and it happens
     * while the leader stays alive.
     */
    wait_for_gate("go-2");
    return NULL;
}

int main(int argc, char **argv) {
    if (argc != 4) {
        fprintf(stderr, "usage: %s <gate-dir> <port> <thread|single>\n", argv[0]);
        return 2;
    }
    gate_dir = argv[1];
    port = atoi(argv[2]);
    int threaded = strcmp(argv[3], "thread") == 0;

    printf("probe pid %d mode %s\n", (int)getpid(), argv[3]);
    fflush(stdout);

    pthread_t tid;
    if (threaded) {
        if (pthread_create(&tid, NULL, second_thread, NULL) != 0) {
            perror("pthread_create");
            return 2;
        }
    }

    wait_for_gate("go-1");
    print_connect("connect-1", connect_once());

    wait_for_gate("go-2");
    if (threaded) {
        pthread_join(tid, NULL);
        printf("second-thread exited\n");
    } else {
        printf("second-thread none\n");
    }
    fflush(stdout);

    wait_for_gate("go-3");
    print_connect("connect-2", connect_once());

    wait_for_gate("go-4");
    return 0;
}
