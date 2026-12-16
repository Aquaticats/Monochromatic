/*
 * spin: burns one processor until it is killed. It is the contention this
 * machine's probe arms are run under, and it makes no system call and opens
 * nothing, so it neither execs nor connects.
 *
 * usage: spin
 */
int main(void) {
    volatile unsigned long x = 0;
    for (;;) {
        x += 1;
    }
    return (int)x;
}
