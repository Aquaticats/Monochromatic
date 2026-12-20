#!/bin/sh
# What:     The shebang line tells the kernel to run this file with /bin/sh.
# Why:      The experiment needs a POSIX shell interpreter that exists in the guest.
#
# In TS you'd write (pseudocode):
# ```ts
# // No equivalent: the runtime is selected by the operating system when a process starts.
# ```

# What:     This comment marks the start of the depth argument read from the first
#           positional parameter. `$1` is the first word the caller passed to the script.
#           `depth=` assigns that word to a shell variable named depth.
# Why:      The script must know how many more levels of itself to start through
#           command substitution.
# Gotcha:   Shell variables hold text, not numbers; later `[ ]` compares that text as an integer.
#
# In TS you'd write (pseudocode):
# ```ts
# const depthText: string | undefined = process.argv[2];
# ```
depth=$1

# What:     `if ...; then ... fi` runs the commands between then and fi only when the
#           test command `[ "$depth" -gt 0 ]` exits with status zero. `[` is a separate
#           program; `-gt` compares two integers and `"$depth"` expands depth with no
#           word splitting.
# Why:      Every level except the last must start a child level; the last level must
#           not, so the recursion stops at depth zero.
# Gotcha:   A missing or non-numeric `$depth` makes the test print an error and take the
#           false branch, leaving the caller with a sleeping shell instead of a chain.
#
# In TS you'd write (pseudocode):
# ```ts
# const depth = Number(depthText);
# if (depth > 0) {
# ```
if [ "$depth" -gt 0 ]; then
    # What:     `result=$(...)` is command substitution: the shell creates a pipe and a
    #           subshell, captures everything the subshell writes to standard output, and
    #           waits until the pipe closes. `exec /bin/sh "$0" "$((depth - 1))"` replaces
    #           the subshell with a fresh /bin/sh process running this same script file
    #           (`$0`) with the integer expression `$((depth - 1))` as its first argument.
    # Why:      Command substitution makes this shell wait for the next level, and `exec`
    #           makes that level one extra exec event of /bin/sh with parent PID equal to
    #           this shell, which is exactly the parent-to-child chain under test.
    # Gotcha:   The child never writes to the pipe and never exits while it sleeps, so this
    #           assignment never completes; the parent shell stays blocked in command
    #           substitution with its child alive.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const result: string = await execAndCaptureStdout('/bin/sh', [process.argv[1], String(depth - 1)]);
    # ```
    result=$(exec /bin/sh "$0" "$((depth - 1))")
fi

# What:     `sleep 100000` starts the standard sleep program for 100000 seconds and
#           waits for it to finish. The shell forks a child process for sleep unless this
#           were an exec; here sleep is a separate child that stays alive.
# Why:      Keeping every process alive lets the daemon's process cache stand at full
#           chain depth while memory is measured.
# Gotcha:   This line is reached only by the depth-zero shell because all outer shells are
#           blocked inside command substitution; the depth-zero shell waits on sleep.
#
# In TS you'd write (pseudocode):
# ```ts
# // Start a long-lived child process and wait for it.
# const child = spawn('sleep', ['100000']);
# await new Promise<void>((resolve) => child.on('exit', () => resolve()));
# ```
sleep 100000
