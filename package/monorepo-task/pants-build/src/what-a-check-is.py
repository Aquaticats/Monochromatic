"""What a check of a package is, said once for every BUILD file.

Pants runs this file before it reads any BUILD file (`build_file_prelude_globs` in `pants.toml`),
so each function here can be called in all of them.
A BUILD file then says only what is special about its package:

    package_reads(packages=["const/core"], for_own_checks=["test-harness/core"])
    check_types(needs=[":build"])
    check_unit(needs=[":build"])
    check("check.test", "cargo nextest run --locked")

`pants test package/a/b::` runs them.
Pants starts a check again only when the contents of something it reads have changed,
here or on another machine.
Why: doc/decision/pants-decides-which-checks-run-and-remembers-what-passed.md
"""

# What:
#     Names of the environment variables a check may see.
#     Pants hands a command no others.
#     `( … )` with commas is a tuple, a list that cannot be changed; Pants refuses a list here.
# Why:
#     Their values are part of what a result is stored under.
#     A variable that differs between two machines keeps them from sharing results,
#     so one is listed here only when a check cannot run without it.
#
# In TS you'd write (pseudocode):
# ```ts
# const VARIABLES_OF_A_CHECK = ['PATH', 'HOME'] as const;
# ```
VARIABLES_OF_A_CHECK = (
    "CARGO_BUILD_JOBS",
    "CARGO_HOME",
    "CI",
    "CONTAINER_LIMIT_DISK_WEIGHT",
    "HOME",
    "PATH",
    "RUSTUP_HOME",
    "XDG_RUNTIME_DIR",
)

# What:
#     The command that runs every unit test file of the package it is started in.
# Why:
#     More than two hundred packages start the same one.
#
# In TS you'd write (pseudocode):
# ```ts
# const EVERY_UNIT_TEST_FILE = 'node ../../…/root-unit-test-discovery.ts';
# ```
EVERY_UNIT_TEST_FILE = "node ../../monorepo-task/core-exec/src/root-unit-test-discovery.ts"


# What:
#     `def package_reads(packages=(), …)` declares a function whose lists may be left out.
#     `()` is an empty tuple, a list that cannot be changed,
#     because Python keeps one default value for all calls.
#     It makes two targets:
#     `reads`, which is what whoever uses this package reads too,
#     and `own_checks_read`, which only the checks of this package read.
#     `packages` are the packages it is built on,
#     `for_own_checks` those it needs for its builds and tests alone (`devDependencies`),
#     `files_of` packages whose files one of its tests opens,
#     `others` lists of files in the BUILD file of the repository root.
# Why:
#     Pants follows `reads` from package to package,
#     so a package lists only what it uses itself.
#     What only its tests open must not be followed:
#     on the pushes of 2027-01-01 that would have doubled the work of every change.
#
# In TS you'd write (pseudocode):
# ```ts
# function packageReads({ packages = [], forOwnChecks = [], filesOf = [], others = [] } = {}): void {
#   target({ name: 'reads', dependencies: [':sources', ...packages.map(each => `//package/${each}:reads`)] });
#   target({ name: 'own_checks_read', dependencies: [':reads', …] });
# }
# ```
def package_reads(packages=(), for_own_checks=(), files_of=(), others=()):
    target(
        name="reads",
        # What:
        #     `[*a, *b]` puts the items of both lists into a new one,
        #     `f"…{each}…"` is a template string,
        #     and `f"…" for each in packages` makes one of them for every item.
        #
        # In TS you'd write (pseudocode):
        # ```ts
        # [':sources', ...packages.map(each => `//package/${each}:reads`)]
        # ```
        dependencies=[":sources", *[f"//package/{each}:reads" for each in packages]],
    )
    target(
        name="own_checks_read",
        dependencies=[
            ":reads",
            *[f"//package/{each}:reads" for each in for_own_checks],
            *[f"//package/{each}:sources" for each in files_of],
            *others,
        ],
    )


# What:
#     Declares one check: a shell command that is red when it ends with another status than 0.
#     `needs` names builds that have to be there first,
#     `reads` what it alone reads beyond `own_checks_read`,
#     `sees` variables it may see beside the usual ones,
#     `workdir` the folder it starts in.
# Why:
#     `test_shell_command` is the kind of task `pants test` runs.
#     It runs in the checkout (`workspace`), because builds write their `dist` there,
#     and `success` lets Pants keep the result of a green one.
#
# In TS you'd write (pseudocode):
# ```ts
# function check(name: string, command: string, { needs = [], reads = [], sees = [], workdir = '.', timeout = 1200 } = {}): void
# ```
def check(name, command, needs=(), reads=(), sees=(), workdir=".", timeout=1200):
    test_shell_command(
        name=name,
        command=command,
        execution_dependencies=[":own_checks_read", "//:what_every_check_reads", *needs, *reads],
        workdir=workdir,
        environment="workspace",
        cache_scope="success",
        extra_env_vars=[*VARIABLES_OF_A_CHECK, *sees],
        path_env_modify="append",
        timeout=timeout,
    )


# What:
#     A check written in TypeScript in the BUILD file itself.
#     `.replace("'", …)` ends the shell's quote, puts a quoted quote, and opens it again,
#     which is how a single quote gets into single quotes in a shell.
# Why:
#     The command of a check is read by a shell, and a script holds quotes and `$`.
#
# In TS you'd write (pseudocode):
# ```ts
# function checkScript(name: string, script: string, more = {}): void {
#   check(name, `node --input-type=module-typescript -e ${quotedForAShell(script)}`, more);
# }
# ```
def check_script(name, script, **more):
    quoted = script.replace("'", "'\"'\"'")
    check(name, f"node --input-type=module-typescript -e '{quoted}'", **more)


# What:
#     The checks nearly every package has, each a name for one call of `check`.
#     `**more` takes every further named argument as one object and `**more` in a call hands them on.
# Why:
#     Two hundred packages say the same, and a changed flag is then one changed line.
#
# In TS you'd write (pseudocode):
# ```ts
# const checkTypes = (more = {}): void => check('check.types', 'tsrs --build', more);
# ```
def check_types(**more):
    check("check.types", "tsrs --build", **more)


# The lint rules are packages of this repository, so `what_oxlint_reads` names them.
def check_oxlint(**more):
    check("check.oxlint", "oxlint", reads=["//:what_oxlint_reads"], **more)


# Every unit test file of a TypeScript package.
def check_unit(**more):
    check(
        "check.unit",
        EVERY_UNIT_TEST_FILE,
        reads=["//package/monorepo-task/core-exec:unit_test_program"],
        **more,
    )


# Clippy compiles everything it reads, so it is the type check of a Rust package as well.
# `flags` names features.
def check_clippy(flags="", name="check.clippy", **more):
    check(name, f"cargo clippy --locked --all-targets {flags} -- --deny warnings", **more)


def check_rustfmt(**more):
    check("check.rustfmt", "cargo fmt --check", **more)


# The tests of a Rust package.
def check_nextest(flags="", name="check.test", **more):
    check(name, f"cargo nextest run --locked {flags}", **more)
