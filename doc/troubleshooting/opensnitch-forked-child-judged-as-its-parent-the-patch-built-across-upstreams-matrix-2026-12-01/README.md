# The OpenSnitch kernel-program patch, built across upstream's own build matrix

Note 2026-12-19:
the record's patch file is now the mended patch in [the mended folder](../opensnitch-forked-child-judged-as-its-parent-the-patch-mended-to-remove-an-entry-at-a-programs-last-thread-2026-12-01/README.md),
which was built in the same matrix.
The patches this folder built are the earlier two-change patches.

Status:
unapproved and non-final.
One Pi round wrote this on 2026-12-01,
and the owner declares completion.
What is done:
the patched file and the stock file are built,
side by side and with the same command,
in every cell of the matrix upstream's own build workflow and build script name,
on a rented machine whose image is the one this project rents.
What is checked:
each cell's command,
exit status,
warnings and errors are kept in this folder,
and a script re-reads every quotation of upstream's files against the commit it names.
What is open:
the workflow itself was read and not run,
the runner's own clang 14 was not reproduced,
and whether arm,
i386 or aarch64,
and the processor types the Makefile names but the source does not branch on,
build at all on a machine of those types is not settled here (section "What these cells do not settle").

This folder answers one question the [record][record] leaves open,
which is whether the candidate change to OpenSnitch's kernel program builds for every processor type and kernel upstream's own workflow builds.
The record's patch is `doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.patch`,
and the second copy of the same change is `doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction/patches/on-v1.8.0.patch`.

## Symptom

A patch that builds on the machine it was measured on can fail to build elsewhere,
and a project that builds its kernel program for several processor types and several releases will not take a change that stops one of them building.
So "it builds" is a claim about a matrix,
and a matrix is only as good as its cells.

Nothing here is a fault of OpenSnitch.
This is the build half of the record's preparation,
measured rather than read.

## The matrix, quoted from upstream's files

Read on 2026-12-01 at commit `a1353848ba1b660320e90cefea782c3fba272c00`,
which was the head of `evilsocket/opensnitch`'s `master` on 2026-11-30 and on 2026-12-01,
with `gh api "repos/evilsocket/opensnitch/contents/<path>?ref=<commit>"`.

### What the workflow builds

[`build_ebpf_modules.yml`][wf] names one kernel version,
three refs and one runner:

```yaml
# .github/workflows/build_ebpf_modules.yml, lines 28 to 34
  build:  
    strategy:
        matrix:
          kernel: ["6.0"]
          tag: ["v1.7.2", "v1.8.0", "master"]
          
    runs-on: ubuntu-22.04
```

Each run of a job checks out the ref the matrix names (line 41,
`ref: ${{ matrix.tag }}`),
installs packages (line 45),
and runs one script (line 52):

```yaml
# .github/workflows/build_ebpf_modules.yml, lines 46 to 53
        - name: Download kernel sources and compile eBPF modules
          run: |
            kernel_version="${{ matrix.kernel }}"
            if [ ! -d utils/packaging/ ]; then
              mkdir -p utils/packaging/
            fi
            bash utils/packaging/build_modules.sh $kernel_version
            sha1sum ebpf_prog/modules/opensnitch*o > ebpf_prog/modules/checksums.txt
```

There is no processor-type dimension in that matrix,
and no job sets `ARCH`.
So the cells the workflow really builds are three:
kernel 6.0 against `v1.7.2`,
`v1.8.0` and `master`,
each on the runner's own processor type.

### What the script it runs does

[`build_modules.sh`][script] takes the kernel version from its first argument (lines 12 to 15),
downloads and unpacks that kernel's sources (lines 17 to 32),
and prepares them:

```sh
# utils/packaging/build_modules.sh, lines 39 to 46
echo -n "[+] Preparing kernel sources... (1-2 minutes): "
echo -n "."
cd linux-${kernel_version} && yes "" | make oldconfig 1>/dev/null
echo -n "."
make prepare 1>/dev/null
echo -n "."
make headers_install 1>/dev/null
echo " DONE"
```

It names a processor type only through `ARCH`,
and defaults it to `x86`:

```sh
# utils/packaging/build_modules.sh, lines 34 to 37
if [ "${ARCH}" == "arm" -o "${ARCH}" == "arm64" ]; then
    echo "[+] Patching kernel sources"
    patch linux-${kernel_version}/arch/arm/include/asm/unified.h < ebpf_prog/arm-clang-asm-fix.patch
fi
```

```sh
# utils/packaging/build_modules.sh, lines 49 to 54
if [ -z $ARCH ]; then
    ARCH=x86
fi

echo "[+] Compiling eBPF modules..."
cd ebpf_prog && make KERNEL_DIR=../linux-${kernel_version} KERNEL_HEADERS=../linux-${kernel_version} ARCH=${ARCH} >/dev/null
```

Then it strips the objects and refuses a build whose `opensnitch.o` lacks the `kprobe/tcp_v4_connect` section (lines 60 to 67).

### What the Makefile does with a processor type

[`ebpf_prog/Makefile`][makefile] takes `KERNEL_ARCH` from `uname -m` and `CC` as `clang`:

```make
# ebpf_prog/Makefile, lines 16 to 20
KERNEL_ARCH ?= $(shell uname -m)
KERNEL_6_19_CHECK = $(shell expr "$(KERNEL_VER)" \>= "6.19")
CC = clang
LLC ?= llc
ARCH ?= $(shell uname -m)
```

and maps eight `ARCH` names onto the kernel's own directory names:

```make
# ebpf_prog/Makefile, lines 24 to 40
ifeq ($(ARCH),x86_64)
	ARCH := x86
else ifeq ($(ARCH),i686)
	ARCH := x86
else ifeq ($(ARCH),armv7l)
	ARCH := arm
else ifeq ($(ARCH),armv8l)
	ARCH := arm
else ifeq ($(ARCH),aarch64)
	ARCH := arm64
else ifeq ($(ARCH),loongarch64)
	ARCH := loongarch
else ifeq ($(ARCH),riscv64)
	ARCH := riscv
else ifeq ($(ARCH),s390x)
	ARCH := s390
endif
```

The flags a cell gets depend on `ARCH` and on `KERNEL_ARCH`,
and the last two depend on the version of the kernel the build is handed:

```make
# ebpf_prog/Makefile, lines 43 to 59
EXTRA_FLAGS = -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3

ifeq ($(ARCH),arm)
	# on previous archs, it fails with "SMP not supported on pre-ARMv6"
	EXTRA_FLAGS += -D__LINUX_ARM_ARCH__=7
endif
...
ifeq ($(KERNEL_ARCH),x86_64)
	EXTRA_FLAGS += -fcf-protection=full
endif
ifeq ($(KERNEL_ARCH),aarch64)
	EXTRA_FLAGS += -mbranch-protection=standard
endif
# https://lore.kernel.org/bpf/20251208130748.68371-1-qmo@kernel.org/
ifeq ($(KERNEL_6_19_CHECK),1)
	EXTRA_FLAGS += -Wno-microsoft-anon-tag -fms-extensions
endif
```

The `...` in that block stands for one comment line,
the OpenSSF hardening guide's URL that sits above `-fcf-protection=full` in the file.
Every cell is one `make` in `ebpf_prog`,
which builds all three programs (`SRC := $(wildcard *.c)`,
`all: $(BIN)`,
lines 69 to 70 and 95),
each through a translation unit and `llc` (lines 97 to 101).

### The processor types the source itself branches on

[`opensnitch-procs.c`][procs] decides what the table does by three preprocessor macros,
so those three,
with the default,
are the processor types this file has branches for.
At `master` the guarded block is the same in both `execve` handlers (lines 117 to 120 and 182 to 185):
the event is sent and the function returns,
so the table insert is compiled in every cell but runs in none of the three.
At `v1.8.0` and `v1.7.2` the guard covers only `__aarch64__` and wraps the insert itself (lines 136 to 164 and 203 to 211 of the release's file),
so there the insert is not compiled at all on aarch64 and is compiled on arm and i386.
The record's section "The release `v1.8.0`,
and how its kernel program differs from the commit's" states the same reading,
in its own words,
of which processor type inserts at which ref.
This folder reports what the files hold and changes nothing of the record.

The matrix this folder measures is therefore

- the three refs the workflow names,
  at the kernel version it names,
  on its own processor type;
- and,
  added to that and named as an addition,
  the processor types the Makefile maps and the source branches on:
  x86 (x86_64 and i686),
  arm,
  arm64 (aarch64),
  loongarch,
  riscv and s390.

The additions are not upstream's workflow.
They are the answer to "every processor type keeps building",
which the workflow cannot give,
because the workflow builds one.

## The machine, and the three steps the workflow does not take

One OVHcloud machine of the size `b3-8-flex`,
2 virtual CPUs,
7746 MiB of memory,
50 GB of disk,
made and destroyed by this round through `mise exec -- mvm --backend ovh`.
Its image is Ubuntu 26.04 (the provider's own image for that size) and its kernel `7.0.0-28-generic`.
No address and no label of it is written in this folder.

Its toolchain,
from `the-guest-before-the-build/toolchain.txt`:
clang 21.1.8 (Ubuntu 6ubuntu1,
an optimized build),
llc 21.1.8,
gcc 15.2.0,
GNU Make 4.4.1,
flex 2.6.4,
bison 3.8.2,
git 2.53.0,
wget 1.25.0.
The kernel sources are `v6.0` from `https://github.com/torvalds/linux/archive/v6.0.tar.gz`,
SHA-256 `f63602d33f9b98ab8abd1f668fe1debbb1eea28984e7218a0e051ac1d25aac37` (`the-guest-before-the-build/kernel-tarball-sha256.txt`),
which is what `build_modules.sh` downloads for the workflow's `kernel: ["6.0"]`.

Three steps differ from the workflow's,
and each is recorded rather than hidden.

1.  `make prepare` stops on this image.
    The workflow's runner builds kernel 6.0's own `tools/bpf/resolve_btfids` with apt's gcc,
    and this image's gcc is 15.2.0,
    whose `-Werror=discarded-qualifiers` rejects the bundled libbpf:
    `libbpf.c:10687:35: error: assignment discards 'const' qualifier from pointer target type` (`the-guest-before-the-build/kernel-prepare.txt`).
    `WERROR=0` does not reach that sub-make and `HOSTCC=gcc-14` fails the same way (two logs beside it).
    The tree is therefore configured with `CONFIG_DEBUG_INFO_BTF` off,
    which is the one option that builds `resolve_btfids`,
    and `make prepare` then answers 0.
    No eBPF program needs that host tool,
    and every object below was built against the headers of a prepared kernel 6.0 tree either way.
2.  The Makefile adds the two kernel-6.19 flags on this image,
    because it takes `KERNEL_VER` from `/lib/modules` and the running kernel is 7.0.0-28.
    The workflow's runner runs a kernel below 6.19,
    so its build does not add them.
    Every tag is therefore built twice at x86_64:
    once as this image's `make` would run it,
    and once with `KERNEL_ARCH=x86_64` and `KERNEL_VER` pinned to 6.0,
    which is the runner's case.
    The two arms produce objects of the same size and the same SHA-256 in every tag,
    so the flags changed nothing here.
3.  The processor types that are not the machine's own are built by naming a target triple and the target's own `KERNEL_ARCH`,
    in a kernel 6.0 tree configured and prepared for that type with the distribution's cross compiler.
    On a machine of that type,
    `KERNEL_ARCH` is that type's `uname -m` and the Makefile adds what it adds there;
    that is what these cells pass by hand.
    Upstream's own script never does this:
    it runs `clang` with no target triple,
    so the target macros are never defined and the guarded branches are never taken (the second arm of section "The arms that are not cells" measures that).

One thing this round did not test is the record's finding that the release's own Makefile stops on a 7.0 kernel over `struct ns_common`,
in its section "The release's kernel programs do not build on a 7.0 kernel".
That build is the release's Makefile against the running kernel's headers and `opensnitch-dns.c`,
while every cell here uses the commit's Makefile against a prepared kernel 6.0 tree,
so nothing in this folder bears on it either way.

## The result, cell by cell

The command shown for a cell is the `make` line it ran;
`KERNEL_DIR` and `KERNEL_HEADERS` are the prepared kernel 6.0 tree for its processor type.
The stock and the patched file ran the same command in copies of the same tree,
and each cell's full log is `one-log-per-build-cell/cell-<tag>-<variant>-<cell>.txt`.
The two warnings every building cell reports are the same two,
from `include/net/ip6_fib.h:269` and `include/net/ip.h:453` of that cell's kernel tree,
produced while compiling `opensnitch.c`.
The six loongarch64 cells carry 49 warnings each,
all `-Warray-bounds` from that tree's `include/linux/signal.h`.
No warning and no error names `opensnitch-procs.c` in any cell,
which `check-the-quotations.py` re-reads from every file in `one-log-per-build-cell/`.

### The cells the workflow itself builds

- `master`,
  stock:
  `make KERNEL_DIR=<tree> KERNEL_HEADERS=<same> ARCH=x86`;
  exit 0,
  2 warnings,
  0 errors.
- `master`,
  patched:
  the same command;
  exit 0,
  2 warnings,
  0 errors.
- `v1.8.0`,
  stock and patched:
  the same command;
  exit 0,
  2 warnings,
  0 errors,
  both.
- `v1.7.2`,
  stock and patched:
  the same command;
  exit 0,
  2 warnings,
  0 errors,
  both.
- Each of the six again with `KERNEL_ARCH=x86_64` and `KERNEL_VER=6.0`:
  exit 0,
  2 warnings,
  0 errors,
  both files,
  and objects of the same size and SHA-256 as their arm above.

So on the processor type the workflow builds,
the patched file builds as the stock file does,
at every ref the workflow names.

### The processor types the Makefile maps

For each tag,
the stock and the patched file with the same command.

#### `v1.7.2`

- i386:
  `make KERNEL_DIR=<i386 tree> KERNEL_HEADERS=<same> ARCH=x86 KERNEL_ARCH=i686 CC="clang --target=i686-linux-gnu"`;
  exit 0,
  2 warnings,
  0 errors,
  both files.
- armv7l:
  the same with `ARCH=arm KERNEL_ARCH=armv7l CC="clang --target=arm-linux-gnueabihf"`;
  exit 0,
  2 warnings,
  0 errors,
  both.
- aarch64:
  the same with `ARCH=arm64 KERNEL_ARCH=aarch64 CC="clang --target=aarch64-linux-gnu"`;
  exit 0,
  2 warnings,
  0 errors,
  both.
- riscv64:
  the same with `ARCH=riscv KERNEL_ARCH=riscv64 CC="clang --target=riscv64-linux-gnu"`;
  exit 0,
  2 warnings,
  0 errors,
  both.
- s390x:
  the same with `ARCH=s390 KERNEL_ARCH=s390x CC="clang --target=s390x-linux-gnu"`;
  exit 0,
  2 warnings,
  0 errors,
  both.
- loongarch64:
  the same with `ARCH=loongarch KERNEL_ARCH=loongarch64 CC="clang --target=loongarch64-linux-gnu"`;
  exit 2,
  49 warnings,
  6 errors,
  **both** files.

#### `v1.8.0`

The same seven commands as `v1.7.2`,
and for each cell the same answer,
stock and patched alike:

- i386:
  exit 0,
  2 warnings,
  0 errors.
- armv7l:
  exit 0,
  2 warnings,
  0 errors.
- aarch64:
  exit 0,
  2 warnings,
  0 errors.
- riscv64:
  exit 0,
  2 warnings,
  0 errors.
- s390x:
  exit 0,
  2 warnings,
  0 errors.
- loongarch64:
  exit 2,
  49 warnings,
  6 errors.

#### `master`

The same seven commands again,
and one difference in the warnings of aarch64:

- i386:
  exit 0,
  2 warnings,
  0 errors.
- armv7l:
  exit 0,
  2 warnings,
  0 errors.
- aarch64:
  exit 0,
  2 warnings,
  0 errors.
- riscv64:
  exit 0,
  2 warnings,
  0 errors.
- s390x:
  exit 0,
  2 warnings,
  0 errors.
- loongarch64:
  exit 2,
  49 warnings,
  6 errors.

No cell fails for the patched file and not for the stock file,
and no cell builds for the patched file and not for the stock file.

### What the one failing processor type fails on

All six of its errors are kernel headers,
not either version of the program:

```text
# one-log-per-build-cell/cell-master-stock-loongarch64.txt, the first of that cell's six errors
/home/ubuntu/xp/kern/a-loongarch64/linux-6.0/arch/loongarch/include/asm/loongarch.h:232:9: error: argument to '__builtin_loongarch_csrrd_w' must be a constant integer
```

and the six error lines are identical between the stock and the patched cell at every tag (`diff` of the two logs' error lines,
no output).
On loongarch the file is not built at all,
by either version,
which is what a person building there with this clang would meet.
Whether a newer clang builds it is not measured here.

## Which cells compiled the patch's own change

`which-branches-each-cell-compiled.tsv` counts,
in the translation unit the cell's own `make` produced,
the table inserts and the uses of the key helper the patch adds.
The reading was taken through `make` with the cell's own flags (`scripts-run-on-the-rented-machine/guest-pp2.sh`),
so the flags are the build's,
not a copy.

- `v1.7.2` and `v1.8.0`,
  aarch64:
  0 inserts in both the stock and the patched cell,
  and 2 uses of the key helper with the patch.
  The insert is compiled out there,
  so the patch's insert half does not reach the object.
- `v1.7.2` and `v1.8.0`,
  every other processor type:
  2 inserts,
  and 4 uses of the key helper with the patch.
- `master`,
  every processor type:
  2 inserts in both cells,
  and 4 uses of the key helper with the patch,
  because the release's guard was changed to wrap the arguments and return early instead of wrapping the insert.

So the patch's help is compiled wherever the stock file's insert is compiled,
and on aarch64 of the two releases the patched object holds the table-type and exit-handler halves only.

## What these cells do not settle

- Whether upstream's own workflow,
  run on its own runner,
  produces these objects.
  The workflow was read,
  not run,
  and its runner's clang 14 was not reproduced.
  This round used clang 21.1.8,
  the image's.
- Whether arm,
  i386,
  aarch64,
  loongarch,
  riscv or s390 build on a machine of that type.
  The kernel 6.0 tree was prepared for each type with a cross compiler,
  and the program was compiled with the type's target triple on an x86_64 machine.
  A real machine of that type supplies its own headers and its own `KERNEL_VER`,
  and its own `clang` may be a different version.
- The arms that name a processor type without a target triple,
  and the arms that name it with a macro,
  are measurements of the build machine,
  not of a machine of that type;
  section "The arms that are not cells" says what each answered.
- The objects were not loaded into a kernel and not run.
  This folder is about building.
- Whether the patch changes behaviour on any processor type:
  the record measures behaviour on x86_64 only,
  and this folder does not add to that.

## The arms that are not cells

Three sets of builds were made besides the matrix.
Each is kept whole in `the-arms-that-are-not-cells/`,
with one log per build in `one-log-per-arm/`.

### The processor type named by `ARCH` alone, as upstream's script does it

`make KERNEL_VER=6.0 KERNEL_DIR=<tree> KERNEL_HEADERS=<same> ARCH=arm` (and `arm64`,
`x86`),
with the host's own `clang` and no target triple.
All 18 builds (3 processor types,
3 tags,
2 files) answer exit 2,
and each fails inside the kernel's own headers for that type,
because those headers are written for the type's own compiler:

```text
# one-log-per-arm/cell-master-stock-archonly-arm64.txt, the first of that arm's 19 errors
/home/ubuntu/xp/kern/a-aarch64/linux-6.0/arch/arm64/include/asm/atomic_lse.h:260:1: error: unknown register name 'x0' in asm
```

The stock and the patched file fail with the same counts at every tag (`the-arms-that-are-not-cells/cells-archonly.tsv`):
arm 19 errors,
arm64 19,
x86 4.
The reading taken from those cells' translation units shows why the guards never fire there:
`ARCH` only changes include paths and adds `-D__TARGET_ARCH_<arch>`,
so `__arm__`,
`__i386__` and `__aarch64__` stay undefined and the guarded branches are not compiled.

### The processor type named by its macro

The same three processor types with the host's `clang` and the macro that switches the branch on for each (`CC="clang -D__arm__"`,
`-D__i386__`,
`-D__aarch64__`),
`KERNEL_VER=6.0`,
and each type's own `KERNEL_ARCH`:
this is the only way on an x86_64 machine to compile the branch a machine of that type compiles.
All 18 builds answer exit 2 as well,
and again both files answer alike (`the-arms-that-are-not-cells/cells-macro.tsv`):
arm 19 errors at every tag,
i386 2 errors at every tag,
and aarch64 19 errors at `v1.7.2` and `v1.8.0` but one at `master`.

```text
# one-log-per-arm/cell-master-patched-macro-aarch64.txt, that cell's one error
clang: error: unsupported option '-mbranch-protection=' for target 'x86_64-pc-linux-gnu'
```

The 19 and the 2 are the kernel's headers for that processor type being compiled by a compiler that targets the x86_64 machine,
not by anything in the program.
The one error at `master` is a different one,
an option the compiler was handed with an empty value,
and this round did not run down why the same command produced it there and not at the two tags:
the machine was destroyed before that was asked.

### The program alone with the release's flags minus the two kernel-6.19 flags

`the-arms-that-are-not-cells/cells-flags-only.tsv` holds the six results.

`opensnitch-procs.c` compiled by hand,
with the Makefile's flags as they would be with a `KERNEL_VER` below 6.19 (so neither `-Wno-microsoft-anon-tag` nor `-fms-extensions` is added) and with `KERNEL_ARCH=x86_64` (so `-fcf-protection=full` is):
exit 0,
no warning and no error,
for both files at all three tags (`the-arms-that-are-not-cells/cells-flags-only.tsv`).
This is one program at x86_64 and it does not stand for the release's own build,
which uses a different Makefile and the running kernel's headers.

The flags tried one at a time on an ARM-target command line answer:
`-fcf-protection=full` exit 1 with `error: option 'cf-protection=return' cannot be specified on this target`,
and `-Wno-microsoft-anon-tag`,
`-fms-extensions` and `-mbranch-protection=standard` exit 0 each (`one-log-per-build-cell/flag-compile-*.txt`).
That is why the cells for a processor type other than x86 pass each type's own `KERNEL_ARCH`:
the Makefile's `-fcf-protection=full` is for `KERNEL_ARCH` x86_64,
and a compiler that targets another type refuses it.

## What the patch would have to change

Nothing was found that the patch must change for a cell to build.
In every cell where the stock file builds,
the patched file builds with the same exit status,
the same two kernel-header warnings and no error of its own.

One thing a reader should know about the two copies of the change,
which is about applying it,
not about building it:

- the record's patch applies to `master`'s file only.
  `git apply --check` answers 0 against `a1353848`'s file and 1 against the file of `v1.8.0` and of `v1.7.2`,
  whose insert sits inside an `#if defined(__aarch64__)` the patch does not expect (`what-the-patch-did-to-each-source/applycheck-*.txt`).
- the reproduction folder's `on-v1.8.0.patch` applies to `v1.8.0`'s file and to `v1.7.2`'s,
  which are byte-identical,
  and not to `master`'s.

So the workflow's three refs are covered by the two copies together and by neither alone,
and the smallest change that would let one file build all three is the context of each file,
which the second copy already carries.

## Verification

Every claim in section `Verification` rests on a run whose log is in this folder:

- the matrix,
  on `one-line-per-cell.tsv` (48 cells) and `one-log-per-build-cell/cell-*.txt` (one per cell);
- the arms,
  on `the-arms-that-are-not-cells/cells-archonly.tsv` (18),
  `cells-macro.tsv` (18) and `cells-flags-only.tsv` (6);
- the compile reading,
  on `which-branches-each-cell-compiled.tsv` (36 readings,
  the run's own printed table,
  kept from the machine before it was destroyed);
- the patch's own diffs,
  on `what-the-patch-did-to-each-source/diffstat-*.diff`,
  which hold the same 20 added and 5 removed lines in each of the three sources.

Object sizes and hashes are in `one-line-per-cell.tsv` and in `what-the-patch-did-to-each-source/object-sizes-and-sha256.txt`,
and they are not used here as a measure of the patch's code:
an object carries the name of the directory it was built in,
so two builds of the same source in directories of different name length differ in size.
The control for that is the same source built twice,
once out of tree and once in a tree of its own,
which differ by 7680 bytes for a 22-character difference in the kernel tree's path (`the-guest-before-the-build/intree-master-stock.txt` beside the `x86_64` cell's log).
What they are used for is a comparison of two builds made in directories of the same name length:
the kernel-6.19 arm against the plain arm gives the same size and the same SHA-256 in all six pairs,
so those two flags changed no byte of the object.

`check-the-quotations.py` re-reads every quotation of upstream's four files in this README against commit `a1353848ba1b660320e90cefea782c3fba272c00`,
fetching each file with `gh api` and comparing the quoted lines at the numbers this README states.

## What is kept here

- `one-line-per-cell.tsv`:
  one row per cell,
  with the tag,
  the file,
  the processor type,
  `ARCH`,
  `KERNEL_ARCH`,
  `CC`,
  the command,
  the exit status,
  the warnings and the errors,
  and the objects' sizes and SHA-256 values.
- `which-branches-each-cell-compiled.tsv`:
  the translation unit's insert and helper counts.
- `one-log-per-build-cell/`:
  one log per build,
  trimmed to the command it ran,
  every warning and error line,
  and the last lines the build printed.
- `the-arms-that-are-not-cells/`:
  the three sets of builds that are not matrix cells.
- `the-guest-before-the-build/`:
  the toolchain,
  the kernel tarball's SHA-256,
  the prepare steps' logs including the two failures,
  and each processor type's `defconfig` and `prepare` log.
- `what-the-patch-did-to-each-source/`:
  the two patches' `git apply --check` against each tag,
  the applied diff for each tag,
  the source files' SHA-256 values,
  and `object-sizes-and-sha256.txt`,
  the sizes and hashes of every object the run kept.
- `one-log-per-arm/`:
  one log per arm of the three sets that are not cells.
- `scripts-run-on-the-rented-machine/`:
  the scripts that made all of it,
  so a reader can repeat the matrix on a machine of their own.

Every file here was masked before it was committed:
the machine's label is `<machine label>` and every dotted address is `<address>`.
The logs held no address at all,
and only the `uname -a` line in `toolchain.txt` held the label.

## Upstream filing

Nothing was filed,
commented,
opened or reacted to anywhere by this round,
in OpenSnitch or in the reproduction repository.
No recommendation to file is made here.
The record's own filing decision stands where it is,
and filing is the owner's decision.

[record]: opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md
[wf]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/.github/workflows/build_ebpf_modules.yml
[script]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/utils/packaging/build_modules.sh
[makefile]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/Makefile
[procs]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c
