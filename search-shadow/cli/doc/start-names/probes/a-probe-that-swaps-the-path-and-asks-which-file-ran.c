// What: does the route run the file that was opened, or whatever the name
// points at by the time of the exec?
// Why: a shadow checks a file, then starts it; if a route re-resolves a name,
// the checked file can be swapped between the two steps.
// This probe opens a program, unlinks its name, puts a *different* program at
// that name, and then asks each route which program runs.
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

int main(int argc, char **argv) {
	if (argc < 4) {
		fprintf(stderr, "usage: zz-swap <route> <checked-file> <symlink-path>\n");
		return 2;
	}
	const char *route = argv[1];
	const char *checked = argv[2];
	const char *link_path = argv[3];
	// A copy of the checked program under a name we can swap, plus the impostor.
	char directory[4096];
	snprintf(directory, sizeof directory, "%s.d", checked);
	mkdir(directory, 0700);
	char swap_path[4096];
	snprintf(swap_path, sizeof swap_path, "%s/prog", directory);
	char impostor_path[4096];
	snprintf(impostor_path, sizeof impostor_path, "%s/impostor", directory);
	// The checked file is a copy of zz-target named prog.
	char copy_command[8192];
	snprintf(copy_command, sizeof copy_command, "cp -- %s %s", checked, swap_path);
	if (system(copy_command) != 0) {
		fprintf(stderr, "copy failed\n");
		return 2;
	}
	int descriptor = open(swap_path, O_PATH | O_CLOEXEC);
	if (descriptor < 0) {
		printf("open %s: %s\n", swap_path, strerror(errno));
		return 2;
	}
	// The impostor prints a line of its own, so the reader can tell which ran.
	FILE *script = fopen(impostor_path, "w");
	fprintf(script, "#!/bin/sh\necho IMPOSTOR RAN\nsleep 1\n");
	fclose(script);
	chmod(impostor_path, 0700);
	// The swap: the checked name now leads to the impostor, and prog is a copy of it.
	unlink(swap_path);
	char swap_command[8192];
	snprintf(swap_command, sizeof swap_command, "cp -- %s %s", impostor_path, swap_path);
	if (system(swap_command) != 0) {
		fprintf(stderr, "swap failed\n");
		return 2;
	}
	// The link the symlink route execs.
	unlink(link_path);
	char link_target[64];
	snprintf(link_target, sizeof link_target, "/proc/self/fd/%d", descriptor);
	if (symlink(link_target, link_path) != 0) {
		fprintf(stderr, "symlink failed: %s\n", strerror(errno));
		return 2;
	}
	int status = 0;
	int output_pipe[2];
	if (pipe(output_pipe) != 0) {
		return 2;
	}
	pid_t child = fork();
	if (child == 0) {
		close(output_pipe[0]);
		dup2(output_pipe[1], 1);
		dup2(output_pipe[1], 2);
		close(output_pipe[1]);
		char *const child_argv[] = { (char *)"rg", NULL };
		char *const child_env[] = { (char *)"PATH=/usr/bin:/bin", NULL };
		if (strcmp(route, "fd-path") == 0) {
			char path[64];
			snprintf(path, sizeof path, "/proc/self/fd/%d", descriptor);
			execve(path, child_argv, child_env);
		} else if (strcmp(route, "execveat-empty") == 0) {
			syscall(SYS_execveat, descriptor, "", child_argv, child_env, AT_EMPTY_PATH);
		} else if (strcmp(route, "own-path") == 0) {
			execve(swap_path, child_argv, child_env);
		} else if (strcmp(route, "symlink-to-fd") == 0) {
			execve(link_path, child_argv, child_env);
		} else {
			_exit(3);
		}
		printf("exec failed: %s\n", strerror(errno));
		_exit(127);
	}
	close(output_pipe[1]);
	char seen[512];
	ssize_t got = read(output_pipe[0], seen, sizeof seen - 1);
	close(output_pipe[0]);
	if (got < 0) {
		got = 0;
	}
	seen[got] = '\0';
	// zz-target prints nothing and sleeps; the impostor prints IMPOSTOR RAN.
	printf("route: %s -> %s\n", route,
	       strstr(seen, "IMPOSTOR") != NULL ? "IMPOSTOR (a swap reached the start)"
					        : (strstr(seen, "exec failed") != NULL ? seen : "the checked file"));
	char comm_path[64];
	snprintf(comm_path, sizeof comm_path, "/proc/%d/comm", (int)child);
	FILE *comm = fopen(comm_path, "r");
	if (comm != NULL) {
		char name[64] = "";
		if (fgets(name, sizeof name, comm) != NULL) {
			name[strcspn(name, "\n")] = '\0';
		}
		fclose(comm);
		printf("comm: [%s]\n", name);
	}
	kill(child, 15);
	waitpid(child, &status, 0);
	return 0;
}
