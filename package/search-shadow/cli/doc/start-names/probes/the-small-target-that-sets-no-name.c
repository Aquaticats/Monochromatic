// What: a target program that does nothing but stay alive for a moment,
// so a parent can read /proc/<pid>/{comm,cmdline,exe} after the exec.
// Why: it sets no name of its own (no prctl), so `comm` is exactly what the
// kernel derived from the exec call.
#include <unistd.h>

int main(void) {
	sleep(3);
	return 0;
}
