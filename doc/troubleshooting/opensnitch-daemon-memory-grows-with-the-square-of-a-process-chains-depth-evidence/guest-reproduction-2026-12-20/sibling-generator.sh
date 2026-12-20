#!/bin/sh
# What:     The shebang line tells the kernel to run this file with /bin/sh.
# Why:      The experiment needs a POSIX shell interpreter that exists in the guest.
#
# In TS you'd write (pseudocode):
# ```ts
# // No equivalent: the runtime is selected by the operating system when a process starts.
# ```

# What:     `count=$1` assigns the first positional parameter, read by the shell as `$1`,
#           to a shell variable named count.
# Why:      The script must know how many sibling child processes to start.
# Gotcha:   Shell variables hold text, not numbers; the later `[ ]` compares it as an integer.
#
# In TS you'd write (pseudocode):
# ```ts
# const countText: string | undefined = process.argv[2];
# ```
count=$1

# What:     `index=0` assigns the text zero to the variable index, the loop counter.
# Why:      The loop needs a starting value to compare with count.
# Gotcha:   Arithmetic later happens inside `$(( ))`; index itself remains text.
#
# In TS you'd write (pseudocode):
# ```ts
# let index = 0;
# ```
index=0

# What:     `while ...; do ... done` repeats its body as long as the test command
#           `[ "$index" -lt "$count" ]` exits zero; `-lt` means integer less than.
# Why:      Starting exactly the requested number of sibling processes needs a counted loop.
# Gotcha:   If count is not a whole number the test fails on its first run and no child starts.
#
# In TS you'd write (pseudocode):
# ```ts
# while (index < Number(countText)) {
# ```
while [ "$index" -lt "$count" ]; do
    # What:     `sleep 100000 &` runs sleep in the background. The trailing `&` tells the
    #           shell not to wait for that child, so each iteration leaves one live sleep
    #           process whose parent is this shell (depth one).
    # Why:      This produces many live processes all at the same shallow depth, the control
    #           for comparing memory against the deep chain.
    # Gotcha:   Background children inherit standard output, but this script writes nothing.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # spawn('sleep', ['100000'], { detached: false });
    # ```
    sleep 100000 &

    # What:     `index=$((index + 1))` evaluates arithmetic expansion `$(( ))` and assigns
    #           the resulting decimal text back to index.
    # Why:      Each iteration must move the counter forward or the loop never ends.
    # Gotcha:   There are no spaces allowed around the equals sign in a shell assignment.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # index += 1;
    # ```
    index=$((index + 1))
done

# What:     `wait` with no arguments makes the shell wait for all of its background
#           children to finish before the shell itself exits.
# Why:      The parent shell must stay alive while the siblings are measured as children
#           of one parent.
# Gotcha:   The children sleep for 100000 seconds, so this wait ends only when the test
#           unit is killed.
#
# In TS you'd write (pseudocode):
# ```ts
# await Promise.all(children.map((child) => new Promise((resolve) => child.on('exit', () => resolve()))));
# ```
wait
