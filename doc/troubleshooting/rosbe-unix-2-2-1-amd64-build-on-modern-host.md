# RosBE-Unix 2.2.1 amd64 builder fails on modern hosts at CMake bootstrap, Ninja configure and final lib cleanup

## Status

Unapproved and non-final.
Written by an automated Pi run on 2026-12-19 from the earlier build record and the real invocations listed under "Verification".
Checked by this run:
host `python3`,
`gcc` and `g++` versions;
`python3 -c 'import pipes'`;
the built toolchain's reported versions;
the ReactOS source commit;
the boot CD size and SHA-256;
an `rm -f` directory fixture;
a prototype diff in a disposable clone;
and every external link in `agent-browser`.
The earlier build,
configure,
full `bootcd` build,
incremental rebuild and manual toolchain finish were run by an earlier automated run on 2026-12-19;
this run did not repeat the 241-second build.
Open:
the GCC-built `bootcd.iso` stops after setup's first stage and is undiagnosed;
nothing was posted upstream.

## Symptom

Three failures stood between a fresh CachyOS host and a working RosBE-Unix 2.2.1 amd64 toolchain built from `zefklop/RosBE` `unix_amd64`:

- The CMake 3.17.2 ReactOS fork bootstrap fails at link with GCC 16.
  `cmake.o` references `cmGlobalGhsMultiGenerator::cmGlobalGhsMultiGenerator(cmake*)` and
  `cmGlobalGhsMultiGenerator::GetDocumentation(cmDocumentationEntry&)`,
  whose definitions are not compiled during bootstrap.
- Ninja 1.10.0's `configure.py` fails under the host's Python 3.14.10:

```text
# error with the pre-patch build log path shortened to <work>
Traceback (most recent call last):
  File "<work>/RosBE-git/RosBE-Unix/Base-i386/sources/ninja-build/../ninja/configure.py", line 26, in <module>
    import pipes
ModuleNotFoundError: No module named 'pipes'
```

- The RosBE builder's final cleanup line `rm -f lib/*` meets the directories
  `amd64/lib/bfd-plugins` and `amd64/lib/gcc` under the amd64 install.
  GNU `rm` refuses directories even with `-f`:

```text
# fixture with directories under lib
rm: cannot remove 'lib/gcc': Is a directory
status=1
```

The builder redirects that error to `/dev/null`,
so the failure is silent and leaves the install without its stripped binaries,
copied scripts and `RosBE-Version`.
The earlier run skipped the failing line and finished those final actions manually.

## Root cause

### CMake 3.17.2 bootstrap includes a non-bootstrap generator header

The ReactOS CMake fork used by RosBE is `reactos/CMake` branch `cmake-3.17.2-reactos`
at commit `07c58033d74bad5466775fb2dad7d84494a846bd`.
`Source/cmake.cxx` lines 112 to 114 include the GHS MULTI generator header outside the `CMAKE_BOOTSTRAP` guard
([reactos/CMake `Source/cmake.cxx:112-114`][cmake-fork-cxx]):

```cpp
// Source/cmake.cxx:112-114 at commit 07c58033d74b
#if defined(__linux__) || defined(_WIN32)
#  include "cmGlobalGhsMultiGenerator.h"
#endif
```

The use of the generator in `cmake::AddDefaultGenerators` is guarded at lines 1984 to 1990:

```cpp
// Source/cmake.cxx:1984-1990 at commit 07c58033d74b
#if !defined(CMAKE_BOOTSTRAP)
#  if defined(__linux__) || defined(_WIN32)
  this->Generators.push_back(cmGlobalGhsMultiGenerator::NewFactory());
#  endif
```

The header defines `cmGlobalGhsMultiGenerator::NewFactory()` inline and the class's
virtual overrides have their definitions in `cmGlobalGhsMultiGenerator.cxx`,
which the bootstrap build does not compile.
GCC 16's more aggressive devirtualization emits references to the constructor and
`GetDocumentation` from the included header,
so the bootstrap link fails.
Upstream Kitware fixed this on 2025-09-24,
in commit [`ea04e19daf7010781d0df980b9683a642093e381`][cmake-fix],
"bootstrap:
Fix compilation with gcc 16 devirtualization",
by moving the GHS include inside `#if !defined(CMAKE_BOOTSTRAP)`.
The fix is in CMake v4.1.2 (published 2025-09-30) and later;
v4.1.1 still has the unguarded include.
The host under test reports `gcc (GCC) 16.2.1 20261122`.

### Ninja 1.10.0 imports the removed `pipes` module

Ninja v1.10.0's `configure.py` line 26
([ninja/configure.py:26][ninja-110-configure]) imports `pipes`:

```python
# configure.py:26 at v1.10.0 (commit ed7f67040b37)
import pipes
```

Line 267 calls `pipes.quote(configure_env[k])`.
PEP 594 removed `pipes` in Python 3.13.
Its Python 3.13 section says all modules deprecated by that PEP are removed from CPython's main branch,
and are no longer distributed
([PEP 594 section 3.13][pep594]).
The host's `python3` is 3.14.10,
so `import pipes` raises `ModuleNotFoundError`.

Upstream Ninja fixed it on 2023-10-09,
in commit [`9cf13cd1ecb7ae649394f4133d121a01e191560b`][ninja-fix],
"Replace pipes.quote with shlex.quote in configure.py",
merged as [PR #2340][ninja-pr2340] and tracked by [issue #2471][ninja-issue2471].
The commit replaces `import pipes` with `import shlex` and `pipes.quote` with `shlex.quote`,
noting that `shlex.quote` is the same function as `pipes.quote`.
The fix first appears in Ninja v1.12.0;
v1.11.1 still imports `pipes`.

### The RosBE builder assumes `lib/*` are all files

`zefklop/RosBE` branch `unix_amd64` at commit `f94ba214bd0582e7cbd2ef5d0d60cd749a17aa21`,
runs `rm -f lib/* >& /dev/null` in its final action ([`RosBE-Builder.sh:293-310`][rosbe-zefklop-builder]):

```sh
# RosBE-Unix/Base-i386/RosBE-Builder.sh:307-311 at f94ba214bd05
for TARGET_ARCH in ${TARGET_ARCHS[@]}; do
    cd "$installdir/$TARGET_ARCH"
    rm -rf ${rs_targets[$TARGET_ARCH]}/doc ${rs_targets[$TARGET_ARCH]}/share include info man mingw share
    rm -f lib/* >& /dev/null
done
```

`reactos/RosBE` `master` at commit `69311a13a45677b25c0814f573e104aadf6ef51b` still has the same line at line 290
([`RosBE-Builder.sh:274-290`][rosbe-master-builder]).
An amd64 install has directories under `amd64/lib` (`bfd-plugins` with `libdep.so`,
and `gcc/x86_64-w64-mingw32/8.4.0` with the GCC runtime archives),
so GNU `rm -f` prints an error for each directory and returns 1
while still removing top-level files.
The script has no `set -e`,
so this line alone does not stop it;
the earlier run had already stopped at Ninja,
then completed the final steps manually without the failing cleanup:
stripping at lines 319 to 339,
copying scripts at line 343,
writing `RosBE-Version` at line 346,
all in the same file at [`f94ba214bd05:319-346`][rosbe-zefklop-final].

## Verification

### Versions and real invocations

Host checks run by this record on 2026-12-19:

```sh
# host checks
python3 --version
python3 -c 'import pipes'
gcc --version | head -1
g++ --version | head -1
```

```text
# observed output
Python 3.14.10
Traceback (most recent call last):
  File "<string>", line 1, in <module>
    import pipes
ModuleNotFoundError: No module named 'pipes'
status=1
gcc (GCC) 16.2.1 20261122
g++ (GCC) 16.2.1 20261122
```

Checks against the toolchain and tree built by the earlier run:

```sh
# installed toolchain and build products, paths shortened to $ROSBE and $WORK
"$ROSBE/amd64/bin/x86_64-w64-mingw32-gcc" --version | head -1
"$ROSBE/amd64/bin/x86_64-w64-mingw32-ld" --version | head -1
"$ROSBE/bin/cmake" --version | head -1
"$ROSBE/bin/ninja" --version
"$ROSBE/bin/bison" --version | head -1
"$ROSBE/bin/flex" --version | head -1
git -C "$WORK/reactos" rev-parse HEAD
sha256sum "$WORK/build/bootcd.iso"
stat -c '%s' "$WORK/build/bootcd.iso"
```

```text
# observed output
x86_64-w64-mingw32-gcc (RosBE-Unix) 8.4.0
GNU ld (GNU Binutils) 2.36
cmake version 3.17.2-ReactOS-g07c5803
1.10.0
bison (GNU Bison) 3.5.4
flex 2.6.4
a9f9b6b3564265852255ed984eca1db303a785bb
f58afe15a82b0149e0a0ad44c33d41a0298cf9fba07e3ad82f34639585e588bd  $WORK/build/bootcd.iso
836763648
```

ReactOS's `.github/workflows/build.yml` line 27 at that commit takes `zefklop/RosBE`'s `unix_amd64` branch
([`build.yml:27`][reactos-workflow]).
ReactOS `README.md` line 50 advises RosBE
([`README.md:50`][reactos-readme]),
and `configure.sh` lines 3 to 5 reject a missing `ROS_ARCH`
([`configure.sh:3-5`][reactos-configure]).
The configure log records C and C++ compiler `GNU 8.4.0`,
build type `Debug`,
and this warning:
`Disabling precompiled headers on GCC by default CORE-17108.`

### Failing catalog

- Unpatched CMake 3.17.2 bootstrap under GCC 16 fails at link with undefined references
  to `cmGlobalGhsMultiGenerator::cmGlobalGhsMultiGenerator(cmake*)` and
  `cmGlobalGhsMultiGenerator::GetDocumentation()`.
- Unpatched Ninja 1.10.0 `configure.py` under host Python 3.14.10 fails at line 26 with
  `ModuleNotFoundError: No module named 'pipes'`,
  as re-run above.
- `rm -f lib/*` on a fixture holding top-level files plus `lib/bfd-plugins` and
  `lib/gcc` directories prints `rm: cannot remove 'lib/gcc': Is a directory`,
  returns status 1,
  removes the top-level files and leaves the directories.
- The unpatched `pipes` alias test is not a failure after the Ninja edit;
  `python3 -c 'import shlex as pipes; print(pipes.quote("a b"))'` prints `'a b'`.

### Working catalog

- The guarded CMake include lets the bootstrap link and install this version,
  `cmake version 3.17.2-ReactOS-g07c5803`.
- The aliased Ninja import lets `configure.py --bootstrap` build `ninja 1.10.0`.
- `rm -f lib-new/* >& /dev/null || true` on the same fixture returns status 0,
  removes the top-level files and leaves the two directories.
- With the built toolchain activated,
  CMake configure completed,
  the full `bootcd` build completed,
  and the incremental rebuild completed,
  as recorded under "Working recipe".

## Verified workarounds

### CMake 3.17.2 bootstrap guard

Guard the include in the CMake source before packing `cmake.tar.bz2`,
using upstream's shape from commit `ea04e19daf70`:

```python
# edit cmake/Source/cmake.cxx before packing the RosBE source tarball
from pathlib import Path
p = Path("cmake/Source/cmake.cxx")
s = p.read_text()
old = "#if defined(__linux__) || defined(_WIN32)\n#  include \"cmGlobalGhsMultiGenerator.h\"\n#endif"
new = "#if !defined(CMAKE_BOOTSTRAP) && (defined(__linux__) || defined(_WIN32))\n#  include \"cmGlobalGhsMultiGenerator.h\"\n#endif"
assert old in s
p.write_text(s.replace(old, new, 1))
```

Tradeoff:
the recipe carries a locally patched CMake source tree,
not the pristine `reactos/CMake` branch head;
the change only affects bootstrap,
and CMake v4.1.2 and later already contain the upstream fix.

### Ninja 1.10.0 `shlex` alias

Replace the import in the extracted Ninja source:

```sh
# edit sources/ninja/configure.py before running Ninja's bootstrap
sed -i 's/^import pipes$/import shlex as pipes/' \
  "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/ninja/configure.py"
```

Tradeoff:
the alias uses `shlex.quote` through the old module name,
which upstream describes as the same function as `pipes.quote`;
the resulting `ninja.tar.bz2` differs from upstream v1.10.0.
Applying upstream commit `9cf13cd1ecb7` instead is cleaner and matches Ninja v1.12.0.

### RosBE final `lib/*` cleanup

The earlier run skipped the failing line and performed the remaining final actions manually.
A minimal upstream-shaped fix is to make the already-silenced cleanup best-effort:

```diff
# RosBE-Unix/Base-i386/RosBE-Builder.sh
@@ -307,7 +307,7 @@
 for TARGET_ARCH in ${TARGET_ARCHS[@]}; do
     cd "$installdir/$TARGET_ARCH"
     rm -rf ${rs_targets[$TARGET_ARCH]}/doc ${rs_targets[$TARGET_ARCH]}/share include info man mingw share
-    rm -f lib/* >& /dev/null
+    rm -f lib/* >& /dev/null || true
 done
```

Tradeoff:
this preserves the line's existing intent (remove top-level files,
discard diagnostics) and leaves the `bfd-plugins` and `gcc` directories intact;
it also hides any other error from that one best-effort cleanup.
The prototype was made in a disposable clone of `zefklop/RosBE`,
at commit `f94ba214bd0582e7cbd2ef5d0d60cd749a17aa21`;
`bash -n` passed,
and the fixture run showed status 1 to 0 with the same remaining directories.
It was not run through a full RosBE build.

## Working recipe from source fetch to built tree

The recipe below is the full sequence that produced the working tree.
It uses `WORK` for the earlier run's work directory,
and `ROSBE` for the installed toolchain;
any private paths work.
The builder was run without `sudo` and restricted to amd64.

### Fetch the exact ReactOS source commit

```sh
# recipe: fetch ReactOS source
SRC="$WORK/reactos"
git -C "$WORK" init reactos
git -C "$SRC" remote add origin https://github.com/reactos/reactos.git
git -C "$SRC" fetch --depth 1 origin a9f9b6b3564265852255ed984eca1db303a785bb
git -C "$SRC" checkout FETCH_HEAD
git -C "$SRC" rev-parse HEAD
# printed a9f9b6b3564265852255ed984eca1db303a785bb
```

### Fetch RosBE amd64 and pack the pinned source tarballs

```sh
# recipe: fetch RosBE unix_amd64 and pack sources
ROSBE_GIT="$WORK/RosBE-git"
STAGE="$WORK/staging"
git clone --depth 1 --branch unix_amd64 https://github.com/zefklop/RosBE.git "$ROSBE_GIT"
cp -R "$ROSBE_GIT/Tools" "$ROSBE_GIT/RosBE-Unix/Base-i386/tools"
sed -i 's/TARGET_ARCHS=("i386" "amd64")/TARGET_ARCHS=("amd64")/' \
  "$ROSBE_GIT/RosBE-Unix/Base-i386/RosBE-Builder.sh"
mkdir -p "$STAGE"
cd "$STAGE"
curl -sSL -o binutils-2.36.tar.xz https://ftpmirror.gnu.org/binutils/binutils-2.36.tar.xz
curl -sSL -o gcc-8.4.0.tar.xz https://ftpmirror.gnu.org/gcc/gcc-8.4.0/gcc-8.4.0.tar.xz
curl -sSL -o bison-3.5.4.tar.xz https://ftp.gnu.org/gnu/bison/bison-3.5.4.tar.xz
curl -sSL -o flex-2.6.4.tar.gz https://github.com/westes/flex/releases/download/v2.6.4/flex-2.6.4.tar.gz
curl -sSL -o gmp-6.2.0.tar.xz https://ftp.gnu.org/gnu/gmp/gmp-6.2.0.tar.xz
curl -sSL -o mpc-1.1.0.tar.gz https://ftp.gnu.org/gnu/mpc/mpc-1.1.0.tar.gz
curl -sSL -o mpfr-4.0.2.tar.xz https://ftp.gnu.org/gnu/mpfr/mpfr-4.0.2.tar.xz
curl -sSL -o ninja-1.10.0.tar.gz https://github.com/ninja-build/ninja/archive/refs/tags/v1.10.0.tar.gz
curl -sSL -o mingw-w64-v6.0.0.tar.gz https://github.com/mingw-w64/mingw-w64/archive/refs/tags/v6.0.0.tar.gz
curl -sSL -o cmake-3.17.2-reactos.tar.gz https://github.com/reactos/CMake/archive/refs/heads/cmake-3.17.2-reactos.tar.gz
mkdir -p work
cd work
tar -xf ../binutils-2.36.tar.xz && mv binutils-2.36 binutils && patch -d ./binutils -p1 < "$ROSBE_GIT/Patches/binutils-seh_pushframe-jgardou.patch"
tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/binutils.tar.bz2" ./binutils && rm -rf "$STAGE/work/binutils"
tar -xf ../gcc-8.4.0.tar.xz && mv gcc-8.4.0 gcc && tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/gcc.tar.bz2" ./gcc && rm -rf "$STAGE/work/gcc"
tar -xf ../bison-3.5.4.tar.xz && mv bison-3.5.4 bison && tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/bison.tar.bz2" ./bison && rm -rf "$STAGE/work/bison"
tar -xf ../cmake-3.17.2-reactos.tar.gz && mv CMake-cmake-3.17.2-reactos cmake
python3 -c 'from pathlib import Path; p=Path("cmake/Source/cmake.cxx"); s=p.read_text(); old="#if defined(__linux__) || defined(_WIN32)\n#  include \"cmGlobalGhsMultiGenerator.h\"\n#endif"; new="#if !defined(CMAKE_BOOTSTRAP) && (defined(__linux__) || defined(_WIN32))\n#  include \"cmGlobalGhsMultiGenerator.h\"\n#endif"; assert old in s; p.write_text(s.replace(old,new,1))'
tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/cmake.tar.bz2" ./cmake && rm -rf "$STAGE/work/cmake"
tar -xf ../flex-2.6.4.tar.gz && mv flex-2.6.4 flex && tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/flex.tar.bz2" ./flex && rm -rf "$STAGE/work/flex"
tar -xf ../gmp-6.2.0.tar.xz && mv gmp-6.2.0 gmp && patch -d ./gmp -p2 < "$ROSBE_GIT/Patches/GMP-6.2.0-C89-fixes.patch"
tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/gmp.tar.bz2" ./gmp && rm -rf "$STAGE/work/gmp"
tar -xf ../mingw-w64-v6.0.0.tar.gz && mv mingw-w64-6.0.0 mingw_w64 && tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/mingw_w64.tar.bz2" ./mingw_w64 && rm -rf "$STAGE/work/mingw_w64"
tar -xf ../mpc-1.1.0.tar.gz && mv mpc-1.1.0 mpc && tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/mpc.tar.bz2" ./mpc && rm -rf "$STAGE/work/mpc"
tar -xf ../mpfr-4.0.2.tar.xz && mv mpfr-4.0.2 mpfr && tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/mpfr.tar.bz2" ./mpfr && rm -rf "$STAGE/work/mpfr"
tar -xf ../ninja-1.10.0.tar.gz && mv ninja-1.10.0 ninja && tar -cjf "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/ninja.tar.bz2" ./ninja && rm -rf "$STAGE/work/ninja"
```

### Run the builder under the agent cgroup, finish Ninja and the final actions

```sh
# recipe: run RosBE builder with cgroup limits
systemd-run --user --scope --slice=agent-work.slice \
  --property=CPUQuota=2800% --property=MemoryMax=12G \
  --property=TasksMax=4096 --property=IOWeight=1 --expand-environment=no -- \
  timeout 7200 bash -c 'echo yes | "$ROSBE_GIT/RosBE-Unix/Base-i386/RosBE-Builder.sh" "$ROSBE" > "$WORK/rosbe-build.log" 2>&1'
```

The builder stops at Ninja with `ModuleNotFoundError: No module named 'pipes'`.
Finish Ninja and the final actions manually:

```sh
# recipe: finish Ninja, stripping, scripts and version
cd "$ROSBE_GIT/RosBE-Unix/Base-i386/sources"
mkdir -p ninja && tar -xjf ninja.tar.bz2 -C ninja --strip-components=1
sed -i 's/^import pipes$/import shlex as pipes/' "$ROSBE_GIT/RosBE-Unix/Base-i386/sources/ninja/configure.py"
mkdir -p ninja-build && cd ninja-build
python3 ../ninja/configure.py --bootstrap
install ninja "$ROSBE/bin/ninja"
cd "$ROSBE"
rm -rf doc man share/info share/man
rm -rf amd64/x86_64-w64-mingw32/doc amd64/x86_64-w64-mingw32/share amd64/include amd64/info amd64/man amd64/mingw amd64/share
for exe in $(find . -executable -type f -print); do objcopy --only-keep-debug "$exe" "$exe.dbg" 2>/dev/null || true; objcopy --strip-debug "$exe" 2>/dev/null || true; objcopy --add-gnu-debuglink="$exe.dbg" "$exe" 2>/dev/null || true; done
cd "$ROSBE/amd64"
for exe in $(find . -name "*.a" -type f -print); do ./bin/x86_64-w64-mingw32-objcopy --only-keep-debug "$exe" "$exe.dbg" 2>/dev/null || true; ./bin/x86_64-w64-mingw32-objcopy --strip-debug "$exe" 2>/dev/null || true; ./bin/x86_64-w64-mingw32-objcopy --add-gnu-debuglink="$exe.dbg" "$exe" 2>/dev/null || true; done
for exe in $(find . -name "*.o" -type f -print); do ./bin/x86_64-w64-mingw32-objcopy --only-keep-debug "$exe" "$exe.dbg" 2>/dev/null || true; ./bin/x86_64-w64-mingw32-objcopy --strip-debug "$exe" 2>/dev/null || true; ./bin/x86_64-w64-mingw32-objcopy --add-gnu-debuglink="$exe.dbg" "$exe" 2>/dev/null || true; done
cp -R "$ROSBE_GIT/RosBE-Unix/Base-i386/scripts/"* "$ROSBE/"
echo "2.2.1" > "$ROSBE/RosBE-Version"
```

### Activate the toolchain

```sh
# recipe: toolchain environment replacing the interactive RosBE.sh
export PATH="$ROSBE/bin:$ROSBE/amd64/bin:$PATH"
export ROS_ARCH=amd64
export BISON_PKGDATADIR="$ROSBE/share/bison"
export HOST= CFLAGS= CXXFLAGS= LDFLAGS=
x86_64-w64-mingw32-gcc --version | head -1
cmake --version | head -1
ninja --version
```

### Configure, full build, incremental rebuild and verify

Run these inside the same `systemd-run --user --scope --slice=agent-work.slice` limits.

```sh
# recipe: configure, build bootcd, and prove incremental rebuild
BUILD="$WORK/build"
cmake -S "$WORK/reactos" -B "$BUILD" \
  -G Ninja \
  -DCMAKE_TOOLCHAIN_FILE:FILEPATH=toolchain-gcc.cmake \
  -DARCH:STRING=amd64 \
  -DCMAKE_BUILD_TYPE=Debug \
  -DENABLE_CCACHE=0
# full boot CD build: 241 seconds measured
cmake --build "$BUILD" --target bootcd -- -j 28
# incremental rebuild proof after touching one source file
touch "$WORK/reactos/dll/win32/setupapi/install.c"
cmake --build "$BUILD" -- -j 28
cmake --build "$BUILD" --target bootcd -- -j 28
sha256sum "$BUILD/bootcd.iso"
stat -c '%s' "$BUILD/bootcd.iso"
```

Measured build times:

- Full `bootcd` build:
  `cmake --build "$BUILD" --target bootcd -- -j 28` took 241 seconds.
- First incremental run after touching `dll/win32/setupapi/install.c`:
  76 default-target modules built that a `bootcd`-only full build does not build.
- Second clean incremental run:
  5 seconds for the component rebuild (`install.c` object and `setupapi.dll`)
  plus 44 seconds for the boot CD target (cab and ISO regeneration),
  49 seconds total.
- The resulting `bootcd.iso` is `836763648` bytes with SHA-256
  `f58afe15a82b0149e0a0ad44c33d41a0298cf9fba07e3ad82f34639585e588bd`
  for the second clean incremental run.
- The build was GCC Debug;
  the nightly tested in `mvm` is MSVC Debug.

## What does not work

- The SourceForge `RosBE-Unix-2.2.1.tar.bz2` builder targets i386 only;
  the amd64 setup requires the `zefklop/RosBE` `unix_amd64` branch,
  with `TARGET_ARCHS` restricted to `amd64`.
- Unpatched CMake 3.17.2 bootstrap on GCC 16 fails at link;
  unpatched Ninja 1.10.0 `configure.py` on Python 3.13 or later fails on `import pipes`;
  unpatched `rm -f lib/*` returns status 1 on the amd64 `lib/` directories.
- This record does not use a GitHub Workflow or release for the toolchain change;
  nothing was posted upstream.

### The GCC-built boot CD stops at `SESSION5_INITIALIZATION_FAILED`

The GCC amd64 `bootcd.iso` was baked through `mvm`'s own ReactOS bake,
`bake-a-reactos-iso-for-a-test.ts`.
That script packs the ISO into an archive,
`reactos-bootcd-0.4.17-dev-1443-ga9f9b6b-x64-msvc-win-dbg.7z`,
serves it on a loopback HTTP server and calls `mvm.bakeReactosTemplate` with
`mvm.REACTOS_IMAGE` and build ID `0.4.17-dev-1443-ga9f9b6b`,
using a throwaway `HOME` and `XDG_CACHE_HOME`;
it copies `virtio-win.iso` and `qemu-ga-x64-7.6.2.msi` from `~/.cache/mvm/images`.

Setup's first stage ran,
but the installed system stopped at `SESSION5_INITIALIZATION_FAILED` (`0x00000071`)
after setup's first stage and never shut itself down.
The cause is undiagnosed.
The nightly `mvm` tested is an MSVC build,
so the tree is useful for building single user-mode binaries (`cmd.exe`,
`setupapi.dll`) and testing them inside an `mvm` guest of the MSVC nightly,
not as a bootable base for testing a whole system.

## Upstream filing decision

No upstream issue,
comment or pull request was posted.
`.out-of-scope/` was checked for exemptions covering RosBE,
Ninja or CMake;
none matched.

### Duplicate and in-progress search

Searches run on 2026-12-19:

- Ninja upstream:
  `gh issue list --repo ninja-build/ninja --state all --search "pipes"` found
  [issue #2471][ninja-issue2471] (closed 2024-07-18),
  and `gh pr list --repo ninja-build/ninja --state all --search "pipes"` found
  [PR #2340][ninja-pr2340] (merged 2023-10-14).
  The fix is in v1.12.0;
  nothing is open upstream for this change.
- `reactos/RosBE`:
  issues are disabled.
  [PR #28][rosbe-pr28] is open and adds the Python 3.13 `pipes` patch;
  [PR #27][rosbe-pr27] is closed as a monkey-patch alternative;
  [PR #15][rosbe-pr15] is open for RosBE-Unix 2.3;
  [PR #12][rosbe-pr12] is closed after its amd64 work moved into PR #15;
  maintainer ThFabba's comment on PR #28 recommends applying upstream Ninja commit `9cf13cd1ecb7`
  ([comment][rosbe-pr28-comment]).
  Jira [ROSBE-197][jira-rosbe-197] is open for Python 3.13 removing `pipes`.
  No `zefklop/RosBE` pull requests exist,
  and its `unix_amd64` head is still `f94ba214bd05` from 2021-04-27.
- `reactos/RosBE` and `zefklop/RosBE` do not carry fixes:
  `master` still has `rm -f lib/*` at line 290,
  its Git-Readme points Ninja to `reactos/ninja` branch `ninja-1.10.2-reactos`
  ([Git-Readme:40-42][rosbe-master-git-readme]) whose `configure.py` line 26
  still imports `pipes` ([reactos-ninja configure.py:26][reactos-ninja-configure]),
  and its CMake source is still the unguarded `cmake-3.17.2-reactos` branch.
- Kitware CMake:
  GitLab issue #27256 was closed on 2025-09-25,
  by commit `ea04e19daf70` ([commit][cmake-fix]),
  first released in v4.1.2.
- Jira RosBE search for amd64 or `lib/*` cleanup found no matching issue;
  [ROSBE-195][jira-rosbe-195] is about building ReactOS with a local GCC 14,
  not RosBE's own bootstrap.
- At `reactos/RosBE` commit `69311a13a456`,
  a trust-system and policy search found no `VOUCHED` or other trust list,
  no `CONTRIBUTING.md`,
  no `.github` directory and no AI-filing restriction;
  check the live repository again if anyone posts.

### Six-constraint check

1. Is it upstream's fault?
   Yes for all three:
   the unguarded CMake include is in `reactos/CMake`,
   the `pipes` import is in Ninja 1.10.0,
   and the `lib/*` assumption is in `reactos/RosBE`'s builder.
   Kitware and Ninja have already fixed their sides upstream.
2. Can upstream fix it?
   Yes.
   CMake fixed the include in one commit,
   Ninja replaced `pipes.quote` with `shlex.quote`,
   and a one-line change makes the RosBE cleanup tolerate directories.
3. Are they supporting this use case?
   Yes:
   ReactOS CI builds with `zefklop/RosBE` `unix_amd64`,
   CMake supports Linux bootstrap and current GCC,
   and Ninja supports `configure.py` on current Python.
4. Would the repo welcome our contribution?
   Kitware and Ninja already merged the fixes.
   For `reactos/RosBE`,
   outside pull requests are open and merged (including PR #28 and PR #15),
   issues are disabled and no CONTRIBUTING or AI ban was found;
   absence of a policy is not a fail.
5. Will they likely fix it?
   Ninja and CMake already did.
   For `reactos/RosBE`,
   maintainer comments on PR #28 show attention to the `pipes` fix,
   and no maintainer statement declines the `rm -f lib/*` fix;
   silence is not a fail.
6. Have we prototyped a minimal fix?
   Yes.
   The CMake guard is upstream commit `ea04e19daf70`,
   and the earlier run's bootstrap verified it.
   The Ninja alias was verified by the earlier run's built `ninja 1.10.0`;
   PR #28 already carries a patch.
   The RosBE cleanup `|| true` diff is in "Verified workarounds",
   passed `bash -n` and changed the fixture result from status 1 to status 0.

### Draft for the RosBE cleanup, not posted

No existing issue or pull request covers the `rm -f lib/*` failure.
This PR body is kept as a draft only;
it was not posted,
and posting is the poster's decision.

~~~md
# RosBE-Unix: tolerate directories in the final lib cleanup

`RosBE-Unix/Base-i386/RosBE-Builder.sh` line 310 runs
`rm -f lib/* >& /dev/null`.
An amd64 install has `lib/bfd-plugins` and `lib/gcc` directories,
so GNU `rm -f` reports `Is a directory` and returns status 1.

Make the cleanup best-effort:
`rm -f lib/* >& /dev/null || true`.

Verified on `f94ba214bd0582e7cbd2ef5d0d60cd749a17aa21`:
`bash -n` passes;
on a fixture with top-level files and `lib/bfd-plugins` and `lib/gcc` directories,
the old line returns status 1 and the new line returns status 0 while leaving the same directories.
The full RosBE build was not rerun with the patch.
~~~

### Nothing to add for Ninja and CMake

- Ninja:
  [issue #2471][ninja-issue2471] is closed by [PR #2340][ninja-pr2340] and commit `9cf13cd1ecb7`;
  the fix is in v1.12.0.
  There is nothing new to add to the upstream tracker.
- CMake:
  GitLab issue #27256 was closed by commit `ea04e19daf70`,
  first released in v4.1.2;
  `reactos/CMake` has issues disabled and no open pull requests.
  There is nothing new to add there either.
- RosBE Ninja:
  [PR #28][rosbe-pr28] is open and already carries the patch;
  [ROSBE-197][jira-rosbe-197] tracks the symptom.
  The only extra fact here is the first fixed Ninja release v1.12.0,
  which does not justify a new comment;
  nothing to add.

### Risk to the poster

A filing puts the poster's GitHub account in front of strangers.
Some repositories run trust or blocklist systems;
they can close or lock issues and pull requests from unvouched users,
and can carry a denouncement to other projects;
an agent-written report judged low-effort carries more risk.
A reproduction,
source trace and verified prototype lower that risk but do not remove it.
No `reactos/RosBE` trust or blocklist file was found on 2026-12-19,
at commit `69311a13a456`;
recheck the live repository before posting.
Nothing was filed here;
any decision to post is the poster's.

[cmake-fork-cxx]: https://github.com/reactos/CMake/blob/07c58033d74bad5466775fb2dad7d84494a846bd/Source/cmake.cxx#L112-L114
[cmake-fix]: https://github.com/Kitware/CMake/commit/ea04e19daf7010781d0df980b9683a642093e381
[ninja-110-configure]: https://github.com/ninja-build/ninja/blob/ed7f67040b370189d989adbd60ff8ea29957231f/configure.py#L26
[ninja-fix]: https://github.com/ninja-build/ninja/commit/9cf13cd1ecb7ae649394f4133d121a01e191560b
[ninja-pr2340]: https://github.com/ninja-build/ninja/pull/2340
[ninja-issue2471]: https://github.com/ninja-build/ninja/issues/2471
[pep594]: https://peps.python.org/pep-0594/#id4
[rosbe-zefklop-builder]: https://github.com/zefklop/RosBE/blob/f94ba214bd0582e7cbd2ef5d0d60cd749a17aa21/RosBE-Unix/Base-i386/RosBE-Builder.sh#L293-L310
[rosbe-zefklop-final]: https://github.com/zefklop/RosBE/blob/f94ba214bd0582e7cbd2ef5d0d60cd749a17aa21/RosBE-Unix/Base-i386/RosBE-Builder.sh#L319-L346
[rosbe-master-builder]: https://github.com/reactos/RosBE/blob/69311a13a45677b25c0814f573e104aadf6ef51b/RosBE-Unix/Base-i386/RosBE-Builder.sh#L274-L290
[rosbe-master-git-readme]: https://github.com/reactos/RosBE/blob/69311a13a45677b25c0814f573e104aadf6ef51b/RosBE-Unix/Base-i386/sources/Git-Readme.txt#L40-L42
[reactos-ninja-configure]: https://github.com/reactos/ninja/blob/b661be7af3f98bd9a29caa7b35702bd5248f8ed8/configure.py#L26
[reactos-workflow]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/.github/workflows/build.yml#L27
[reactos-readme]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/README.md#L50
[reactos-configure]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/configure.sh#L3-L5
[rosbe-pr28]: https://github.com/reactos/RosBE/pull/28
[rosbe-pr28-comment]: https://github.com/reactos/RosBE/pull/28#issuecomment-5047897386
[rosbe-pr27]: https://github.com/reactos/RosBE/pull/27
[rosbe-pr15]: https://github.com/reactos/RosBE/pull/15
[rosbe-pr12]: https://github.com/reactos/RosBE/pull/12
[jira-rosbe-197]: https://jira.reactos.org/browse/ROSBE-197
[jira-rosbe-195]: https://jira.reactos.org/browse/ROSBE-195
