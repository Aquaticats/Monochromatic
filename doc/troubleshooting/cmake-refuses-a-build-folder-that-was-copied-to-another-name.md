# CMake refuses a copied build folder whose CMakeCache.txt names the source folder

When a copied Cargo build directory carries a build script's CMake build tree,
CMake refuses to configure the copy if the build script runs again there,
because `CMakeCache.txt` still names the directory where CMake first made it.
This happens when a new worktree fills its external Cargo build directory from another worktree,
and later a variable or a profile differs enough for Cargo to run the build script again.

## Symptom

The `cmake` crate runs CMake on a configured build tree in the copy,
and CMake exits with:

```text
CMake Error: The current CMakeCache.txt directory /path/to/copy/out/build/CMakeCache.txt is different than the directory /path/to/source/out/build where CMakeCache.txt was created. This may result in binaries being created in the wrong place. If you are not sure, reedit the CMakeCache.txt
-- Configuring incomplete, errors occurred!
```

The build script's command then fails,
for example:

```text
error: failed to run custom build command for `opusic-sys v0.7.9`
```

The same failure appears in a direct `cmake -S <source> -B <copied-build>` after
the build tree was copied with `cp -a` or a CoW copy,
and in a Cargo build script whose `OUT_DIR/build` was copied from another workspace path.

## Root cause

Three documented behaviors combine;
none is a bug in the sense of disagreeing with its own documentation.

### 1. CMake records the build directory in every CMakeCache.txt

CMake writes an internal cache entry `CMAKE_CACHEFILE_DIR` equal to the build directory.
Its documentation says the variable is used internally and has the same value as `CMAKE_BINARY_DIR`:

- [CMake 4.5.2 `CMAKE_CACHEFILE_DIR`](https://cmake.org/cmake/help/v4.5/variable/CMAKE_CACHEFILE_DIR.html)

The write is in `cmCacheManager::SaveCache` (`Source/cmCacheManager.cxx`,
CMake v4.5.2):

```cpp
// Source/cmCacheManager.cxx:256-259 at v4.5.2
this->AddCacheEntry("CMAKE_CACHEFILE_DIR", currentcwd,
                    "This is the directory where this CMakeCache.txt"
                    " was created",
                    cmStateEnums::INTERNAL);
```

Link:
[Source/cmCacheManager.cxx:256-259](https://github.com/Kitware/CMake/blob/0bca5ed0ddac81c0201c8ff9979e495cf16c7ca0/Source/cmCacheManager.cxx#L256-L259)

### 2. CMake refuses a cache whose recorded directory is another file

On loading an internal cache,
CMake compares `CMAKE_CACHEFILE_DIR/CMakeCache.txt` with the current cache file by `SameFile`
and prints the error quoted under "Symptom" when they differ (`Source/cmCacheManager.cxx:144-160`):

```cpp
// Source/cmCacheManager.cxx:144-160 at v4.5.2
cmValue oldDir = this->GetInitializedCacheValue("CMAKE_CACHEFILE_DIR");
if (internal && oldDir) {
  std::string currentcwd = path;
  std::string oldcwd = *oldDir;
  cmSystemTools::ConvertToUnixSlashes(currentcwd);
  currentcwd = cmStrCat(std::move(currentcwd), "/CMakeCache.txt");
  oldcwd = cmStrCat(std::move(oldcwd), "/CMakeCache.txt");
  if (!cmSystemTools::SameFile(oldcwd, currentcwd)) {
    cmValue dir = this->GetInitializedCacheValue("CMAKE_CACHEFILE_DIR");
    std::string message =
      cmStrCat("The current CMakeCache.txt directory ", currentcwd,
               " is different than the directory ", (dir ? *dir : ""),
               " where CMakeCache.txt was created. ...");
    cmSystemTools::Error(message);
  }
}
```

Link:
[Source/cmCacheManager.cxx:144-160](https://github.com/Kitware/CMake/blob/0bca5ed0ddac81c0201c8ff9979e495cf16c7ca0/Source/cmCacheManager.cxx#L144-L160)

"Copying a build tree is not supported" is documented by the variable itself:
`CMAKE_CACHEFILE_DIR` exists so that copies are noticed.

### 3. The cmake crate only clears a tree when the source directory changes

The `cmake` crate 0.1.58 (`63190697197b34e5e5cd3cabf17da4fcab348bef`)
defaults to configuring on every build script run:

```rust
// cmake-0.1.58/src/lib.rs:198-205
always_configure: true,
```

Link:
[src/lib.rs:198-205](https://github.com/rust-lang/cmake-rs/blob/63190697197b34e5e5cd3cabf17da4fcab348bef/src/lib.rs#L198-L205)

Its `maybe_clear` reads only `CMAKE_HOME_DIRECTORY` (the source directory),
not `CMAKE_CACHEFILE_DIR` (the build directory),
and clears the whole build directory only when the source path changed:

```rust
// cmake-0.1.58/src/lib.rs:995-1032
fn maybe_clear(&self, dir: &Path) {
    ...
    for line in contents.lines() {
        if line.starts_with("CMAKE_HOME_DIRECTORY") {
            ...
            if needs_cleanup {
                println!("detected home dir change, cleaning out entire build directory");
                fs::remove_dir_all(dir).unwrap();
            }
            break;
        }
    }
}
```

Link:
[src/lib.rs:995-1032](https://github.com/rust-lang/cmake-rs/blob/63190697197b34e5e5cd3cabf17da4fcab348bef/src/lib.rs#L995-L1032)

The crate's configure call is skipped only when `CMakeCache.txt` is absent and
`always_configure` is off (`src/lib.rs:826`),
so with the default `true` the cache is passed to CMake on every build script run.
Link:
[src/lib.rs:826-832](https://github.com/rust-lang/cmake-rs/blob/63190697197b34e5e5cd3cabf17da4fcab348bef/src/lib.rs#L826-L832)

Thus the copy reaches CMake with a cache from the source path,
and CMake follows its documented refusal.

## Verification

Versions under test:

- CMake 4.5.2 (`/usr/bin/cmake`),
  CMake v4.5.2 source commit
  `0bca5ed0ddac81c0201c8ff9979e495cf16c7ca0`.
- `cmake` crate 0.1.58,
  crates.io source commit
  `63190697197b34e5e5cd3cabf17da4fcab348bef`.
- `opusic-sys` 0.7.9 (the dependency of `package/music-player/desktop-app`)
  built with real CMake in a scratch Cargo build directory.
- The repository's filling test
  `the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job::tests::a_copied_cmake_cache_naming_another_folder_is_removed_and_the_copy_builds_again`.

### A minimal CMake copy that fails and then works

A minimal C project (`CMakeLists.txt` with `project(p C)` and `add_library(p STATIC p.c)`):

```sh
# configure in a, copy the tree to b, then configure b
cmake -S src -B a
cp -a a b
cmake -S src -B b
# fails with "The current CMakeCache.txt directory .../b/CMakeCache.txt is different..."
```

Fails:

- keeping `b/CMakeCache.txt` and running `cmake -S src -B b` after `cp -a a b`;
- removing `b/CMakeFiles` while keeping `b/CMakeCache.txt`;
- a Cargo build script whose `OUT_DIR/build` was copied from another workspace path and whose
  environment variable changed,
  as the repository's failing filling control reproduced with
  `opusic-sys`-style CMake invocation.

Works:

- removing only `b/CMakeCache.txt`,
  then `cmake -S src -B b` and `cmake --build b` succeeds;
  `CMakeFiles` and existing built artifacts stay and the library is still there;
- the repository's filling control builds the fixture's dependency with real CMake in the source
  build directory,
  fills the copy,
  checks Cargo reports `Fresh cmake-dependency` with the copy's
  build directory,
  then changes `TEST_CMAKE_FLAG` and builds again;
  before the fix it failed with
  the exact CMake error in `Symptom` and after the fix it passes;
- a CMake cache at the same path that names its own folder stays,
  a file named `CMakeCache.txt` with no `CMAKE_CACHEFILE_DIR` entry stays,
  and an unreadable or unremovable cache stays with one warning line in the job's log.

The failing run is `keep/first-failing-test-cmake.log` and the passing run is
`keep/integration-test-after-fix.log` in the run's scratch folder.

## Verified workarounds

At the boundary of a copied Cargo build directory:

- Remove `CMakeCache.txt` from the copy before CMake runs there,
  leaving `CMakeFiles` and built
  artifacts in place.
  This is what the repository's tree clone now does for every `CMakeCache.txt` it places whose
  recorded directory is not the folder holding it in the copy.
  Tradeoff:
  the next configure starts from CMake's defaults and recomputes cached settings;
  the build script will run configure again anyway when it reruns,
  and `CMakeFiles` and the
  linker's library remain so Cargo can still call the package fresh when its variables did not change.
- A manual copy can run `rm <copy>/out/build/CMakeCache.txt` before the next build.
  Tradeoff:
  any manually edited cache settings are lost,
  and a fresh package is configured once more.

## What does not work

- Removing `CMakeFiles` alone while keeping `CMakeCache.txt` still prints the same error.
- Keeping `CMakeCache.txt` and editing only `CMAKE_HOME_DIRECTORY` still leaves
  `CMAKE_CACHEFILE_DIR` naming the source path and CMake still refuses.
- Copying a CMake build tree with `cp -a`,
  a CoW clone,
  or a filesystem snapshot does not rewrite
  the recorded path;
  CMake rejects it on the next configure.
- A build directory already inside `target/`,
  carried by a worktree copy,
  a Btrfs or ZFS snapshot,
  or staged by the add,
  is not walked by the clone's file pass,
  so this check does not mend that
  route.
- Other build tools leave path-bearing state too (for example autotools `config.status` and
  `Makefile`,
  Meson's `meson-private` files);
  this place can only remove the CMake cache it can
  identify by its own content during the clone and does not walk or rewrite them.

## Upstream filing decision

Nothing is filed upstream:
both CMake and the `cmake` crate do as documented.
CMake documents `CMAKE_CACHEFILE_DIR` as internal and deliberately refuses a cache whose recorded
directory differs;
the `cmake` crate documents that `always_configure` defaults to true and its
`maybe_clear` only handles a changed source directory,
not a copied output directory.
The remedy belongs at the copying boundary,
where this repository removes the stale cache from
the copy.

The six-constraint check for an upstream report:

1. Is it really upstream's fault?
   No. CMake's refusal is its documented copy check,
   and the
   `cmake` crate's clearing rule is source-directory-only by its own code and comments.
2. Can upstream fix it?
   They could add a build-directory cache check,
   but the documented behavior
   is intentional and our consumer-side copy knows the old path.
3. Are they supporting this use case?
   CMake explicitly does not support moving a cache;
   the
   `cmake` crate's comment names source changes only.
4. Would they welcome a contribution?
   No filing is made;
   no policy search needed for an
   intentional boundary.
5. Will they fix it?
   Both implementations match their documentation;
   no behavior defect to report.
6. Prototype:
   the fix is in this repository's clone boundary,
   not an upstream patch.

Checked `.out-of-scope/`:
no matching exemption was needed;
the decision is to file nothing.
