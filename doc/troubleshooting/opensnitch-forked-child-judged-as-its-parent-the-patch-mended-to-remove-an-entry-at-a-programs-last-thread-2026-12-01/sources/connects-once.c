/*
 * connects-once: the program a thread of execs-from-a-thread becomes.
 *
 * usage: connects-once <gate-dir> <port> <gate-before-connect> <gate-before-end>
 *
 *   gate-dir               the folder this program waits in
 *   port                   the port on the loopback address it connects to
 *   gate-before-connect    the file it waits for before it connects
 *   gate-before-end        the file it waits for before it ends
 *
 * Its own words:
 *
 *   target pid <n> argv0 <path>   at its start, before the first gate
 *   connect-1 ok|failed: errno <n>
 *   target ending
 *
 * The two gates let the program reading the kernel's table of programs look at
 * the table after the exec and while this program is alive.
 *
 * A step that never gets its file gives up after 180 seconds and exits 9.
 */
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <netinet/in.h>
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
        fprintf(stderr, "connects-once: the gate path is too long\n");
        _exit(9);
    }
    for (int tries = 0; tries < 9000; tries++) {
        if (access(path, F_OK) == 0) {
            return;
        }
        struct timespec pause = {0, 20 * 1000 * 1000};
        nanosleep(&pause, NULL);
    }
    fprintf(stderr, "connects-once: waited 180 seconds for %s\n", path);
    _exit(9);
}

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

int main(int argc, char **argv) {
    if (argc != 5) {
        fprintf(stderr, "usage: %s <gate-dir> <port> <gate-before-connect> <gate-before-end>\n", argv[0]);
        return 2;
    }
    gate_dir = argv[1];
    port = atoi(argv[2]);

    printf("target pid %d argv0 %s\n", (int)getpid(), argv[0]);
    fflush(stdout);

    wait_for_gate(argv[3]);
    int result = connect_once();
    if (result == 0) {
        printf("connect-1 ok\n");
    } else {
        printf("connect-1 failed: errno %d (%s)\n", result, strerror(result));
    }
    fflush(stdout);

    wait_for_gate(argv[4]);
    printf("target ending\n");
    fflush(stdout);
    return 0;
}
