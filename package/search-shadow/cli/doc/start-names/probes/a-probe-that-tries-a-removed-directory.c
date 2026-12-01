// What: starts the checked program through a symlink inside a directory that
// was removed from the filesystem (kept alive only by an open descriptor), and
// prints what the kernel then shows for the process.
// Why: a link in a directory that has no name cannot be swapped by anyone, and
// nothing is left on disk when it ends; this probe asks whether the kernel lets
// a link be made in such a directory and whether it still names the process
// after the link's name.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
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

int main(int argc, char **argv) {
	if (argc < 4) {
		fprintf(stderr, "usage: zz-anonymous <parent-dir> <target> <link-name>\n");
		return 2;
	}
	const char *parent = argv[1];
	const char *target = argv[2];
	const char *link_name = argv[3];
	char template[4096];
	snprintf(template, sizeof template, "%s/zz-anon-XXXXXX", parent);
	if (mkdtemp(template) == NULL) {
		printf("mkdir in %s: %s\n", parent, strerror(errno));
		return 2;
	}
	int directory = open(template, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
	if (directory < 0) {
		printf("open dir: %s\n", strerror(errno));
		return 2;
	}
	if (rmdir(template) != 0) {
		printf("rmdir: %s\n", strerror(errno));
		return 2;
	}
	printf("directory %s: created, opened as %d, removed from the filesystem\n", template, directory);
	int descriptor = open(target, O_PATH | O_CLOEXEC);
	if (descriptor < 0) {
		printf("open %s: %s\n", target, strerror(errno));
		return 2;
	}
	char link_target[64];
	snprintf(link_target, sizeof link_target, "/proc/self/fd/%d", descriptor);
	char by_descriptor[128];
	snprintf(by_descriptor, sizeof by_descriptor, "/proc/self/fd/%d/%s", directory, link_name);
	if (symlinkat(link_target, directory, link_name) != 0) {
		printf("symlinkat into the removed directory: %s\n", strerror(errno));
		if (symlink(link_target, by_descriptor) != 0) {
			printf("symlink through /proc/self/fd/<dir>/<name>: %s\n", strerror(errno));
			return 2;
		}
		printf("symlink through /proc/self/fd/<dir>/<name>: done\n");
	}
	printf("symlinkat into the removed directory: done, pointing at %s\n", link_target);
	// Is the directory still empty of names on the filesystem?
	char command[8192];
	snprintf(command, sizeof command, "test -e '%s' && echo 'a name is still there' || echo 'no name on the filesystem'", template);
	if (system(command) != 0) {
		printf("(test command failed)\n");
	}
	char exec_path[128];
	snprintf(exec_path, sizeof exec_path, "/proc/self/fd/%d/%s", directory, link_name);
	printf("exec path: %s\n", exec_path);
	int status = 0;
	pid_t child = fork();
	if (child == 0) {
		char *const child_argv[] = { (char *)link_name, NULL };
		char *const child_env[] = { (char *)"PATH=/nonexistent", NULL };
		execve(exec_path, child_argv, child_env);
		printf("exec failed: %s\n", strerror(errno));
		_exit(127);
	}
	char proc_path[64];
	snprintf(proc_path, sizeof proc_path, "/proc/%d/comm", (int)child);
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
		if (strcmp(now, "zz-anonymous") != 0 && now[0] != '\0') {
			break;
		}
		usleep(5000);
	}
	printf("comm: ");
	fflush(stdout);
	char comm_command[128];
	snprintf(comm_command, sizeof comm_command, "cat /proc/%d/comm", (int)child);
	if (system(comm_command) != 0) {
		printf("(comm unreadable)\n");
	}
	char path_exe[64];
	snprintf(path_exe, sizeof path_exe, "/proc/%d/exe", (int)child);
	show_link("exe", path_exe);
	char path_cmdline[64];
	snprintf(path_cmdline, sizeof path_cmdline, "/proc/%d/cmdline", (int)child);
	FILE *cmdline = fopen(path_cmdline, "rb");
	if (cmdline != NULL) {
		char bytes[512];
		size_t got = fread(bytes, 1, sizeof bytes - 1, cmdline);
		fclose(cmdline);
		for (size_t index = 0; index < got; index++) {
			if (bytes[index] == '\0') {
				bytes[index] = ' ';
			}
		}
		bytes[got] = '\0';
		printf("cmdline: [%s]\n", bytes);
	}
	char pgrep_command[128];
	snprintf(pgrep_command, sizeof pgrep_command, "echo -n 'pgrep --exact %s: '; pgrep --exact --count %s", link_name, link_name);
	fflush(stdout);
	if (system(pgrep_command) != 0) {
		printf("(pgrep failed)\n");
	}
	kill(child, 15);
	waitpid(child, &status, 0);
	return 0;
}
