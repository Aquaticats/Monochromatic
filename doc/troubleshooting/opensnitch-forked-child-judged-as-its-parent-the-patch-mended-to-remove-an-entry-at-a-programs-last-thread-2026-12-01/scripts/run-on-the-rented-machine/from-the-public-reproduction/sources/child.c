/*
 * child: connects once to a listening port on the loopback address and prints
 * what happened. Exit status 0 means the connection was made, 1 that it was
 * not, 3 that no socket could be made.
 *
 * usage: child <port>
 */
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <netinet/in.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

int main(int argc, char **argv) {
    int port = argc > 1 ? atoi(argv[1]) : 18080;
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) {
        perror("socket");
        return 3;
    }
    struct sockaddr_in sa;
    memset(&sa, 0, sizeof(sa));
    sa.sin_family = AF_INET;
    sa.sin_port = htons((unsigned short)port);
    sa.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (connect(fd, (struct sockaddr *)&sa, sizeof(sa)) == 0) {
        printf("connect ok\n");
        close(fd);
        return 0;
    }
    int saved = errno;
    printf("connect failed: errno %d (%s)\n", saved, strerror(saved));
    return 1;
}
