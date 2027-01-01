// What: starts one small program by each route the kernel offers, and prints
// what /proc/<pid>/comm, /proc/<pid>/cmdline and /proc/<pid>/exe hold for it.
// Why: the routes are exactly the ones a shadow could use to start the program
// it checked: a path under /proc/self/fd, execveat on the open descriptor with
// an empty path, the program's own path, and a symlink of our own whose last
// segment carries the tool's name.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static void show_link(const char *what, const char *path) {
	char buffer[4096];
	ssize_t got = readlink(path, buffer, sizeof buffer - 1);
	if (got < 0) {
		printf("%s: <unreadable: %s>\n", what, strerror(errno));
		return;
	}
	buffer[got] = '\0';
	printf("%s: [%s]\n", what, buffer);
}

static void show(const char *what, const char *path) {
	int fd = open(path, O_RDONLY);
	char buffer[4096];
	ssize_t got;
	if (fd < 0) {
		printf("%s: <unreadable: %s>\n", what, strerror(errno));
		return;
	}
	got = read(fd, buffer, sizeof buffer);
	close(fd);
	if (got < 0) {
		printf("%s: <unreadable: %s>\n", what, strerror(errno));
		return;
	}
	if (strcmp(what, "cmdline") == 0) {
		for (ssize_t index = 0; index < got; index++) {
			buffer[index] = buffer[index] == '\0' ? ' ' : buffer[index];
		}
		while (got > 0 && buffer[got - 1] == ' ') {
			got--;
		}
		buffer[got] = '\0';
		printf("cmdline: [%s]\n", buffer);
		return;
	}
	while (got > 0 && (buffer[got - 1] == '\n' || buffer[got - 1] == '\0')) {
		got--;
	}
	buffer[got] = '\0';
	printf("%s: [%s]\n", what, buffer);
}

int main(int argc, char **argv) {
	if (argc < 5) {
		fprintf(stderr, "usage: zz-probe <route> <target> <argv0> <link-path>\n");
		return 2;
	}
	const char *route = argv[1];
	const char *target = argv[2];
	const char *arg0 = argv[3];
	const char *link_path = argv[4];
	char descriptor_path[64];
	int descriptor = open(target, O_PATH | O_CLOEXEC);
	if (descriptor < 0) {
		printf("open %s: %s\n", target, strerror(errno));
		return 2;
	}
	snprintf(descriptor_path, sizeof descriptor_path, "/proc/self/fd/%d", descriptor);
	int status = 0;
	pid_t child = fork();
	if (child == 0) {
		char *const child_argv[] = { (char *)arg0, NULL };
		char *const child_env[] = { (char *)"PATH=/nonexistent", NULL };
		if (strcmp(route, "fd-path") == 0) {
			int plain = fcntl(descriptor, F_DUPFD, 3);
			char plain_path[64];
			snprintf(plain_path, sizeof plain_path, "/proc/self/fd/%d", plain);
			execve(plain_path, child_argv, child_env);
		} else if (strcmp(route, "execveat-empty") == 0) {
			syscall(SYS_execveat, descriptor, "", child_argv, child_env, AT_EMPTY_PATH);
		} else if (strcmp(route, "symlink-to-fd") == 0) {
			execve(link_path, child_argv, child_env);
		} else if (strcmp(route, "own-path") == 0) {
			execve(target, child_argv, child_env);
		} else if (strcmp(route, "symlink-named") == 0) {
			execve(link_path, child_argv, child_env);
		} else {
			fprintf(stderr, "unknown route %s\n", route);
			_exit(3);
		}
		fprintf(stderr, "exec failed: %s\n", strerror(errno));
		_exit(127);
	}
	char proc_path[64];
	snprintf(proc_path, sizeof proc_path, "/proc/%d/comm", (int)child);
	// What: wait until the child's comm stops being this probe's own name (that is,
	// until the exec happened), or the child is gone.
	char before[64] = "";
	int waited = 0;
	for (int tries = 0; tries < 400; tries++) {
		FILE *comm = fopen(proc_path, "r");
		if (comm == NULL) {
			break;
		}
		char now[64] = "";
		if (fgets(now, sizeof now, comm) != NULL) {
			now[strcspn(now, "\n")] = '\0';
		}
		fclose(comm);
		if (strcmp(now, "zz-probe") != 0 && now[0] != '\0') {
			break;
		}
		if (strcmp(before, now) != 0) {
			strcpy(before, now);
		}
		usleep(5000);
		waited++;
	}
	char path_comm[64], path_cmdline[64], path_exe[64], path_stat[64];
	snprintf(path_comm, sizeof path_comm, "/proc/%d/comm", (int)child);
	snprintf(path_cmdline, sizeof path_cmdline, "/proc/%d/cmdline", (int)child);
	snprintf(path_exe, sizeof path_exe, "/proc/%d/exe", (int)child);
	snprintf(path_stat, sizeof path_stat, "/proc/%d/stat", (int)child);
	printf("route: %s\n", route);
	show("comm", path_comm);
	show("cmdline", path_cmdline);
	show_link("exe", path_exe);
	// How many processes `pgrep --exact <arg0>` finds while this one runs.
	char command[256];
	snprintf(command, sizeof command, "echo -n 'pgrep --exact %s: '; pgrep --exact --count %s; echo -n 'pgrep --full --exact: '; pgrep --full --exact --count '%s '", arg0, arg0, arg0);
	fflush(stdout);
	system(command);
	pid_t reaped = waitpid(child, &status, WNOHANG);
	if (reaped == 0) {
		kill(child, 15);
		waitpid(child, &status, 0);
		printf("state: still running when read (waited %d polls)\n", waited);
	} else {
		printf("state: child had already exited (status %d)\n", status);
	}
	close(descriptor);
	return 0;
}
