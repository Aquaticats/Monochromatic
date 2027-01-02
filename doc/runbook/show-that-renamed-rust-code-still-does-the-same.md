# Show that renamed Rust code still does the same

Use this after a change that is meant to touch only names,
such as giving a hidden name a name of its own for Clippy's `shadow_reuse`.

## Why the tests are not enough

When an inner `aim` becomes `looking` and one use of it is missed,
the missed `aim` means the outer value.
It has the same type,
so the code compiles.
In `package/game/gold-inside-out` two such uses passed every test on 2027-01-02,
and five of six whole games came out differently.

## Compare what the compiler makes of both versions

The compiler's intermediate code (MIR) holds names only in its `debug` lines.
A function in which only names changed is the same in both versions once those lines are gone.

1.  Put the version before the change into a folder of its own:
    `git archive <commit> <package> | tar --extract --directory <folder>`.
    Copy generated files the build needs beside it.
2.  Write the intermediate code of both,
    each from the folder of its crate:

    ```sh
    # writes a few hundred megabytes for a program with a large library below it
    cargo rustc --lib --locked --profile=check -- -Zunpretty=mir > <file>
    ```

3.  Compare function by function.
    Leave out the `debug` lines and comments,
    and replace what differs for other reasons:
    source places (`src/….rs:1:2: 3:4`),
    the numbers of constants (`alloc123`),
    the field names of closures (`name: copy _1`) and the text after `unwrap` or `expect`.

    ```py
    # compare.py <before> <after>: names each function that is more than renamed
    import collections, re, sys
    def functions(path):
        found, name = collections.defaultdict(list), None
        for line in open(path):
            if re.match(r'(fn|const|static) ', line): name = soft(line)
            if name and not re.match(r'\s*(debug |//|$|[0-9a-fx]+ │|alloc)', line): found[name].append(soft(line))
        return found
    def soft(line):
        line = re.sub(r'src/[\w/]+\.rs:\d+:\d+: \d+:\d+', 'PLACE', line.split(' // ')[0].rstrip())
        line = re.sub(r'::(unwrap|expect)\(((?:move|copy) _\d+).*?\) ->', r'::GET(\2) ->', re.sub(r'alloc\d+', 'ALLOC', line))
        return re.sub(r'\b\w+: (copy|move)', r'N: \1', line)
    before, after = functions(sys.argv[1]), functions(sys.argv[2])
    for name in before:
        if name in after and sorted(before[name]) != sorted(after[name]): print(name[:150])
    ```

4.  Read each function it names.
    A changed loop,
    a moved type or a dropped `let x = x;` is meant to be there;
    a new access to an outer value is the mistake.

## Play the same run before and after

A program that gives the same result each time shows what reading misses.
For the game,
`cargo run --locked --bin autoplay -- quiet 400 see=<file>` writes down where everything stood,
and `cmp` compares the files.
Play several kinds of games,
because the missed name mattered only where the computer dodges.

Run one version twice first:
when those two differ,
the comparison says nothing.
