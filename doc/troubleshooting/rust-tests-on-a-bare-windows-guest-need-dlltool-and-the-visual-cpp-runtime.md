# Native cargo nextest on a bare Windows 10.0.26100 guest fails on rustc 1.103.0-nightly windows-gnu with missing dlltool and on cargo-nextest 0.9.154 with STATUS_DLL_NOT_FOUND

Status:
unapproved and non-final.
Written and checked by the executing agent (Pi) on 2026-12-23;
no human has reviewed it.
The guest failures are the coordinating session's real invocations in an mvm libvirt `windows` guest;
this run did not create a guest and did not repeat those commands.
This run traced both causes in pinned upstream source,
loaded every cited link in `agent-browser`,
and inspected the published `cargo-nextest` Windows PE imports with `llvm-objdump`.

## Symptom

The coordinating session ran the `async-prompt` tests natively in an mvm libvirt `windows` guest on 2026-12-23.
The guest was Windows 10.0.26100 with a bare image:
no cargo,
rustup,
git or pwsh.
The session installed:

- rustup with `nightly-2026-12-22-x86_64-pc-windows-gnu`
  (`rustc 1.103.0-nightly bd0fb336e 2026-12-21`) using `--profile minimal`;
- cargo-nextest 0.9.154 from `https://get.nexte.st/latest/windows`
  (host and target `x86_64-pc-windows-msvc`);
- WinLibs `winlibs-x86_64-posix-seh-gcc-16.2.0-mingw-w64ucrt-14.0.0-r3.zip`,
  unpacked to `C:\mingw64`,
  after the first failure;
- Microsoft's `https://aka.ms/vs/17/release/vc_redist.x64.exe`,
  after the second failure.

Two quirks appeared while running `cargo nextest run --locked` from `package/async-prompt/cli`.

### Variant 1: rustc cannot find `dlltool.exe`

With the minimal windows-gnu toolchain and no MinGW `bin` folder on `PATH`,
`cargo nextest run --locked` failed:

```text
# guest output, package/async-prompt/cli
error: error calling dlltool 'dlltool.exe': program not found
```

It then reported compile failures for the crates that triggered the dlltool call:

```text
# guest output, package/async-prompt/cli
error: could not compile `windows-strings` (lib)
```

The same compile failure appeared for `windows-result`.
The build succeeded once `C:\mingw64\bin` from WinLibs was on `PATH`.

### Variant 2: cargo-nextest.exe exits with status 0xC0000135 and an empty log

Before the Visual C++ Redistributable was installed,
the cargo-nextest 0.9.154 `x86_64-pc-windows-msvc` binary exited with status `-1073741515` (`0xC0000135`)
and wrote nothing to its log,
so no test ran.
After `vc_redist.x64.exe` was installed,
it started normally.
After both fixes,
89 of 89 `async-prompt` tests passed.

## Root cause

### Variant 1: raw-dylib import libraries make rustc call binutils dlltool

1. `package/async-prompt/cli/Cargo.toml` uses the `windows` crate on Windows.
   `package/async-prompt/cli/Cargo.lock` resolves `windows` 0.101.0,
   `windows-strings` 0.101.0 and `windows-result` 0.101.0,
   and both `windows-strings` and `windows-result` depend on `windows-link` 0.101.0.

2. `windows-link` 0.101.0 emits raw-dylib links from its `link!` macro.
   The non-x86 Windows branch is at [`crates/libs/link/src/lib.rs:42-64`][windows-link-macro] in windows-rs commit
   `ed9255cdbe37aeacedd9af451dbf93b9fdeb84d7`:

   ```rust
   // windows-rs ed9255cdbe37aeacedd9af451dbf93b9fdeb84d7: crates/libs/link/src/lib.rs:42-47
   #[cfg(all(windows, not(target_arch = "x86")))]
   #[macro_export]
   macro_rules! link {
       ($library:literal $abi:literal ordinal($ordinal:literal) fn $name:ident($($params:tt)*) $(-> $ret:ty)?) => (
           const _: () = assert!($ordinal >= 1 && $ordinal <= 65535, "import ordinal must be between 1 and 65535");
           #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim")]
   ```

   The crate's `Cargo.toml` records version 0.101.0 at [`crates/libs/link/Cargo.toml:2-4`][windows-link-cargo].
   `windows-strings` and `windows-result` bindings call `windows_link::link!`
   for Win32 DLLs such as `kernel32.dll` and `oleaut32.dll`
   ([`crates/libs/strings/src/bindings.rs:1-6`][windows-strings-bindings],
   [`crates/libs/result/src/bindings.rs:1-10`][windows-result-bindings]).
   Result:
   when rustc compiles `windows-strings` and `windows-result` for a windows-gnu target,
   it must build raw-dylib import libraries for those rlibs.

3. On Windows,
   rustc adds raw-dylib import libraries to the rlibs while the rlib is built.
   [`compiler/rustc_codegen_ssa/src/back/link.rs:680-696`][rustc-add-raw] in rust-lang/rust commit
   `bd0fb336e8ff18611c2743d68fd5ae792664e3d8` says so and calls the import-library builder:

   ```rust
   // rust-lang/rust bd0fb336e8ff18611c2743d68fd5ae792664e3d8:
   // compiler/rustc_codegen_ssa/src/back/link.rs:680-690
   // On Windows, we add the raw-dylib import libraries to the rlibs already.
   // But on ELF, this is not possible, as a shared object cannot be a member of a static library.
   // Instead, we add all raw-dylibs to the final link on ELF.
   if sess.target.is_like_windows {
       for output_path in raw_dylib::create_raw_dylib_dll_import_libs(
           sess,
           archive_builder_builder,
           crate_info.used_libraries.iter(),
           tmpdir.as_ref(),
           true,
       ) {
   ```

   That function calls `archive_builder_builder.create_dll_import_lib(...)`
   ([`compiler/rustc_codegen_ssa/src/back/link/raw_dylib.rs:63-110`][rustc-raw-dylib-fn]).

4. `create_dll_import_lib` selects binutils dlltool for windows-gnu targets.
   [`compiler/rustc_codegen_ssa/src/back/archive.rs:90-96`][rustc-archive-branch] explains why:

   ```rust
   // rust-lang/rust bd0fb336e8ff18611c2743d68fd5ae792664e3d8:
   // compiler/rustc_codegen_ssa/src/back/archive.rs:90-96
   if common::is_using_dlltool(&sess.target) {
       // The binutils linker used on -windows-gnu targets cannot read the import
       // libraries generated by LLVM: in our attempts, the linker produced an .EXE
       // that loaded but crashed with an AV upon calling one of the imported
       // functions. Therefore, use binutils to create the import library instead,
       // by writing a .DEF file to the temp dir and calling binutils's dlltool.
       create_mingw_dll_import_lib(sess, lib_name, items, output_path);
   ```

   The predicate is `target.os == Os::Windows && target.env == Env::Gnu && target.cfg_abi == CfgAbi::Unspecified`
   ([`compiler/rustc_codegen_ssa/src/common.rs:168-170`][rustc-common-dlltool]).
   The target spec for `x86_64-pc-windows-gnu` names `x86_64-w64-mingw32-gcc` as its linker
   ([`compiler/rustc_target/src/spec/targets/x86_64_pc_windows_gnu.rs:5-17`][rustc-target-gnu]).

5. `create_mingw_dll_import_lib` looks for and runs dlltool
   ([`compiler/rustc_codegen_ssa/src/back/archive.rs:222-258`][rustc-archive-call]):

   ```rust
   // rust-lang/rust bd0fb336e8ff18611c2743d68fd5ae792664e3d8:
   // compiler/rustc_codegen_ssa/src/back/archive.rs:236-258
   let mut dlltool_cmd = std::process::Command::new(&dlltool);
   // ...
   match dlltool_cmd.output() {
       Err(e) => {
           sess.dcx().emit_fatal(ErrorCallingDllTool {
               dlltool_path: dlltool.to_string_lossy(),
               error: e,
           });
       }
   ```

   On a Windows host,
   `find_binutils_dlltool` always chooses `dlltool.exe`
   ([`compiler/rustc_codegen_ssa/src/back/archive.rs:277-310`][rustc-find-dlltool]):

   ```rust
   // rust-lang/rust bd0fb336e8ff18611c2743d68fd5ae792664e3d8:
   // compiler/rustc_codegen_ssa/src/back/archive.rs:283-310
   let tool_name: OsString = if sess.host.options.is_like_windows {
       // If we're compiling on Windows, always use "dlltool.exe".
       "dlltool.exe"
   } else {
   // ...
   for dir in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
       let full_path = dir.join(&tool_name);
       if full_path.is_file() {
           return full_path.into_os_string();
       }
   }
   // ...
   tool_name
   ```

   It has a `-C dlltool` override,
   then searches every `PATH` folder for `dlltool.exe`,
   and if none exists returns the bare name `dlltool.exe`
   "and let the invocation fail with a hopefully useful error message".
   `Command::new("dlltool.exe").output()` then fails with the operating system's program-not-found error.

6. The fatal diagnostic is exactly the observed message
   ([`compiler/rustc_codegen_ssa/src/diagnostics.rs:1133-1138`][rustc-diag]):

   ```rust
   // rust-lang/rust bd0fb336e8ff18611c2743d68fd5ae792664e3d8:
   // compiler/rustc_codegen_ssa/src/diagnostics.rs:1133-1138
   #[derive(Diagnostic)]
   #[diag("error calling dlltool '{$dlltool_path}': {$error}")]
   pub(crate) struct ErrorCallingDllTool<'a> {
       pub dlltool_path: Cow<'a, str>,
       pub error: std::io::Error,
   }
   ```

   With no `dlltool.exe` on `PATH`,
   rustc emits this fatal error while compiling the rlib that first needs a raw-dylib import library,
   which was `windows-strings`,
   and then stops `windows-result` the same way.

7. This is the documented prerequisite of the target,
   not an undocumented rustc quirk.
   rustc's platform support page lists the C toolchain that windows-gnu requires:
   GNU Binutils 2.44,
   GCC 14.2 and mingw-w64 12.0.0
   ([`src/doc/rustc/src/platform-support/windows-gnu.md:33-41`][rustc-windows-gnu-doc]).
   The minimal rustup profile installed no MinGW tools,
   so nothing provided `dlltool.exe` until WinLibs `C:\mingw64\bin` entered `PATH`.
   Upstream has open pull requests to remove the dlltool step
   ([rust-lang/rust#157712][rust-pr-157712] and [rust-lang/rust#147274][rust-pr-147274]),
   but the current nightly still takes this path.

### Variant 2: the cargo-nextest MSVC build links the dynamic Visual C++ runtime

1. Nextest publishes its Windows archive for `x86_64-pc-windows-msvc`,
   built natively on `windows-latest` with the stable Rust toolchain and cargo
   ([`.github/workflows/release.yml:227-234`][nextest-release-target] and
   [`.github/workflows/release.yml:278-301`][nextest-release-build]):

   ```yaml
   # nextest-rs/nextest 9849ad24192005e6bea8180681ceb80686fcd5ee:
   # .github/workflows/release.yml:227-234
             # Windows and macOS: built natively with cargo.
             - target: x86_64-pc-windows-msvc
               os: windows-latest
               build-target: x86_64-pc-windows-msvc
               build-tool: cargo
   ```

   The build does not set `+crt-static` for Windows.
   The repository's Cargo config sets `+crt-static` only for `target_env = "musl"`
   ([`.cargo/config.toml:5-12`][nextest-cargo-config]):

   ```toml
   # nextest-rs/nextest 9849ad24192005e6bea8180681ceb80686fcd5ee: .cargo/config.toml:5-12
   [build]
   # Required for tokio_console support
   rustflags = ["--cfg", "tokio_unstable"]

   [target.'cfg(target_env = "musl")']
   # See https://github.com/rust-lang/compiler-team/issues/422 for why we're specifying +crt-static. We
   # always want musl builds to be static.
   rustflags = ["-C", "target-feature=+crt-static", "--cfg", "tokio_unstable"]
   ```

2. Rust's `x86_64-pc-windows-msvc` target starts from `base::windows_msvc::opts()`
   ([`compiler/rustc_target/src/spec/targets/x86_64_pc_windows_msvc.rs:3-24`][rustc-target-msvc]).
   That base opts into `crt-static` control but leaves the default CRT static setting off:
   `crt_static_respected: true` and the inherited `crt_static_default: bool = false`
   ([`compiler/rustc_target/src/spec/base/windows_msvc.rs:17-18`][rustc-msvc-base],
   [`compiler/rustc_target/src/spec/mod.rs:2512-2517`][rustc-crt-default]).
   `Session::crt_static` returns `crt_static_default` when no `+crt-static` or `-crt-static` is passed
   ([`compiler/rustc_session/src/session.rs:782-806`][rustc-session-crt]).
   So the nextest Windows binary uses the dynamic CRT by default.

3. The MSVC target spec records what that dynamic CRT links:
   `msvcrt.lib` embeds `/DEFAULTLIB:vcruntime.lib /DEFAULTLIB:ucrt.lib`
   ([`compiler/rustc_target/src/spec/base/windows_msvc.rs:20-33`][rustc-msvc-base]):

   ```rust
   // rust-lang/rust bd0fb336e8ff18611c2743d68fd5ae792664e3d8:
   // compiler/rustc_target/src/spec/base/windows_msvc.rs:24-26
   // For example, msvcrt.lib embeds a linker directive like:
   //    /DEFAULTLIB:vcruntime.lib /DEFAULTLIB:ucrt.lib
   // So that vcruntime.lib and ucrt.lib are included when the entry point
   ```

   The published `cargo-nextest-0.9.154-x86_64-pc-windows-msvc.zip` imports the runtime DLL.
   `llvm-objdump -p` on its `cargo-nextest.exe`,
   whose archive SHA-256 matched the release's published `.sha256`,
   lists `VCRUNTIME140.dll` among its DLL imports:

   ```text
   # llvm-objdump -p on cargo-nextest.exe from the 0.9.154 x86_64-pc-windows-msvc zip
       DLL Name: VCRUNTIME140.dll
   ```

   The file also imports the UCRT API-set DLLs (`api-ms-win-crt-*.dll`).
   On the day of the guest run,
   `https://get.nexte.st/latest/windows` redirected to that 0.9.154 zip.

4. Windows reports a missing import DLL as exit status `-1073741515`,
   which is `0xC0000135`,
   `STATUS_DLL_NOT_FOUND` ([Microsoft's status table][ms-0xc0000135]):
   the loader fails before the program runs,
   which is why the log was empty.
   Microsoft documents that a Visual C++ Redistributable installs the Microsoft C and C++
   runtime libraries that MSVC-built applications require
   ([Visual C++ Redistributable downloads][ms-vcredist]).
   The bare guest lacked that runtime;
   installing `vc_redist.x64.exe` supplied it,
   and `cargo-nextest.exe` then started.
   A loader trace naming the exact missing DLL was not captured on the guest;
   the missing-import status,
   the PE import table and the successful install identify the runtime as the cause.

## Verification

### Versions under test

- Guest:
  mvm libvirt `windows`,
  Windows 10.0.26100,
  bare image with no cargo,
  rustup,
  git or pwsh.
  Observed by the coordinating session's real invocations on 2026-12-23.
  This run did not create a guest or re-run those commands.
- rustc:
  rustup toolchain `nightly-2026-12-22-x86_64-pc-windows-gnu`,
  `rustc 1.103.0-nightly bd0fb336e 2026-12-21`,
  rust-lang/rust commit `bd0fb336e8ff18611c2743d68fd5ae792664e3d8`,
  installed with `--profile minimal`.
- `windows-link` 0.101.0 and its consumers `windows-strings` 0.101.0 and `windows-result` 0.101.0,
  resolved in `package/async-prompt/cli/Cargo.lock`;
  source pinned at microsoft/windows-rs commit `ed9255cdbe37aeacedd9af451dbf93b9fdeb84d7`.
- cargo-nextest 0.9.154:
  release tag [`cargo-nextest-0.9.154`][nextest-release],
  commit `9849ad24192005e6bea8180681ceb80686fcd5ee`,
  archive `cargo-nextest-0.9.154-x86_64-pc-windows-msvc.zip`.
  `https://get.nexte.st/latest/windows` redirected to that archive on 2026-12-23;
  this run downloaded the archive,
  matched its SHA-256 against the release's `.sha256`,
  and ran `llvm-objdump -p` on the contained `cargo-nextest.exe`.
- MinGW toolchain:
  WinLibs `winlibs-x86_64-posix-seh-gcc-16.2.0-mingw-w64ucrt-14.0.0-r3.zip`
  from [`brechtsanders/winlibs_mingw`][winlibs].
- Runtime installer:
  `https://aka.ms/vs/17/release/vc_redist.x64.exe`.

### Harness

The coordinating session's guest commands and observed results:

```bat
rem package\async-prompt\cli on the guest
rem Variant 1: rustup minimal windows-gnu, no C:\mingw64\bin on PATH
cargo nextest run --locked
rem failed: error calling dlltool 'dlltool.exe': program not found
rem failed to compile windows-strings and windows-result

rem Then add WinLibs bin to PATH
set PATH=C:\mingw64\bin;%PATH%
cargo nextest run --locked
rem variant 1 fixed: the build proceeded

rem Variant 2: before vc_redist.x64.exe was installed
rem cargo-nextest.exe exited with status -1073741515 (0xC0000135) and an empty log

rem After installing https://aka.ms/vs/17/release/vc_redist.x64.exe
cargo nextest run --locked
rem 89 passed, 0 failed
```

### Catalog: patterns that fail

- Variant 1:
  minimal rustup `nightly-2026-12-22-x86_64-pc-windows-gnu`
  with no `dlltool.exe` on `PATH`
  fails compiling `windows-strings` with
  `error: error calling dlltool 'dlltool.exe': program not found`,
  and repeats for `windows-result`.
- Variant 2:
  `cargo-nextest.exe` 0.9.154 on the bare guest before `vc_redist.x64.exe`
  exits with `-1073741515` (`0xC0000135`) and prints nothing.

### Catalog: patterns that work cleanly

- Variant 1:
  the same rustc toolchain with WinLibs `C:\mingw64\bin` on `PATH`
  provides `dlltool.exe` and the MinGW gcc linker,
  and the build proceeds.
- Variant 2:
  the same `cargo-nextest.exe` after installing `vc_redist.x64.exe`
  starts normally.
- Both together:
  `cargo nextest run --locked` from `package/async-prompt/cli`
  passed 89 of 89 tests.

### Source link check

On 2026-12-23 this run loaded every external link in this page in `agent-browser`.
For GitHub commit links,
the page's file content textarea contained every quoted line and the URL line fragment matched the cited range.
For the Microsoft documentation pages,
the quoted text was present and the text fragment scrolled the page to it.
All 29 links passed on the third run after two corrections
(a script parsing bug,
then three wrong expected strings).

## Verified workarounds

### Put WinLibs MinGW `bin` on `PATH` for the windows-gnu build

Unpack `winlibs-x86_64-posix-seh-gcc-16.2.0-mingw-w64ucrt-14.0.0-r3.zip` from
[`brechtsanders/winlibs_mingw`][winlibs] to `C:\mingw64` and prepend `C:\mingw64\bin` to `PATH`:

```bat
rem package\async-prompt\cli on the guest
set PATH=C:\mingw64\bin;%PATH%
cargo nextest run --locked
```

Tradeoffs:
the full GCC and MinGW-w64 toolchain sits on `PATH`,
so it could shadow another compiler or linker for other builds;
put it on `PATH` for the build that needs it,
or in the guest image's environment.
The versions must meet rustc's documented minimums
(GNU Binutils 2.44,
GCC 14.2,
mingw-w64 12.0.0);
an older dlltool or linker can fail or produce bad import libraries.
`rustc` also accepts `-C dlltool=<path>`,
but that was not tested here and would not remove the need for the gcc linker.

### Install the Microsoft Visual C++ Redistributable (x64) for cargo-nextest.exe

Run `vc_redist.x64.exe` from `https://aka.ms/vs/17/release/vc_redist.x64.exe` in the guest.
Tradeoffs:
this changes the whole machine by installing a system-wide runtime and needs administrator rights;
the package architecture must match the x64 binary,
and Microsoft requires the redistributable be at least as recent as the MSVC build tools used to build the app.
It adds no compiler or linker and does not help the windows-gnu build.

## What does not work

- Installing only rustup's minimal `windows-gnu` toolchain and running cargo nextest:
  no `dlltool.exe` exists on `PATH`,
  so rustc fails with `error calling dlltool 'dlltool.exe': program not found`
  (observed by the coordinating session).
- Running cargo-nextest 0.9.154 before installing the Visual C++ runtime:
  the process exits with `-1073741515` (`0xC0000135`) and an empty log
  (observed by the coordinating session).
- Not tested in this investigation:
  `-C dlltool=<path>` without the rest of the MinGW toolchain,
  and rebuilding cargo-nextest from source with `+crt-static`.

## Upstream filing decision

Decision:
nothing to file and nothing to add to an existing thread.
No draft issue or comment is proposed,
so nothing is marked fileable.

### `.out-of-scope/` check

This run searched `.out-of-scope/` for
`dlltool|windows|msvc|nextest|vc_redist|rustup|mingw`
and found no matching exemption.

### Duplicate and work-in-progress searches

Searches run on 2026-12-23:

- `gh search issues --repo rust-lang/rust "dlltool.exe program not found" --limit 10`
  returned
  [#128944](https://github.com/rust-lang/rust/issues/128944) (open,
  procedural-macro unit tests),
  [#147229](https://github.com/rust-lang/rust/issues/147229) (open,
  bootstrap with custom dlltool)
  and [#140704](https://github.com/rust-lang/rust/issues/140704) (closed).
- [#140704][rust-issue-140704] is the exact native windows-gnu symptom:
  its body quotes `error calling dlltool 'dlltool.exe': program not found`
  and calls it the same bug as [#103939][rust-issue-103939].
  It was closed as a duplicate;
  the maintainer comment says "Sorry,
  closing as duplicate."
  [#103939][rust-issue-103939] remains open for `raw-dylib` on Windows.
- `gh search prs --repo rust-lang/rust "dlltool" --limit 20`
  returned open pull requests
  [#157712][rust-pr-157712] ("Stop using dlltool for generating import libraries on MinGW")
  and [#147274][rust-pr-147274] ("Do not use dlltool to create DLL Import Libraries for Windows"),
  plus closed pull request #161050
  ("Only use dlltool.exe on MinGW if -Cdlltool is passed",
  closed unmerged on 2026-10-02).
  The fix direction is already active upstream.
- `gh search issues --repo nextest-rs/nextest "0xC0000135" --limit 10`
  returned only closed issues [#1493][nextest-issue-1493] and #362,
  both about test binaries failing to find a Rust standard-library DLL,
  not about `cargo-nextest.exe` itself failing to load its runtime.
- `gh search issues --repo nextest-rs/nextest "VCRUNTIME140" --limit 20`
  and `gh search issues --repo nextest-rs/nextest "Visual C++ redistributable" --limit 20`
  returned no issues.
- `gh search issues --repo nextest-rs/nextest "DLL not found windows" --limit 20`
  returned unrelated issues;
  `gh search prs --repo nextest-rs/nextest "windows dll" --limit 10` returned none.

### The 6-constraint check

1. Is it really upstream's fault?
   No.
   For rustc,
   the windows-gnu target documents its C toolchain requirement,
   and `archive.rs` deliberately calls binutils dlltool because the binutils linker
   cannot read LLVM-generated import libraries.
   For cargo-nextest,
   its Windows binary is built with Rust's default dynamic MSVC CRT;
   requiring the Visual C++ runtime is the normal consequence,
   not a code defect in nextest.
   Its installation page does not mention that prerequisite,
   which is at most a documentation wording gap,
   not the startup behavior.
2. Can upstream fix it?
   There is nothing to fix for this behavior;
   current rustc has open work to remove dlltool dependence,
   and rebuilding nextest with a static CRT would be a build choice,
   not a bug fix.
3. Are they supporting this use case?
   rustc documents windows-gnu host tools only with a C toolchain installed;
   a bare guest without MinGW is outside that prerequisite.
   nextest targets Windows MSVC binaries,
   and Microsoft documents the redistributable as required for MSVC-built apps;
   nextest makes no promise that a bare Windows image without that runtime can start the binary.
4. Would the repo welcome our contribution?
   Not assessed in depth because no filing is proposed;
   the open dlltool pull requests show active work in the rustc path.
5. Will they likely fix it?
   No rustc fix is needed for the documented prerequisite,
   and dlltool removal already has open pull requests.
   No nextest maintainer signal was found for the runtime prerequisite.
6. Have we prototyped a minimal fix compatible with their architecture?
   No prototype was made:
   constraints 1 and 3 fail,
   so the auto-prototype trigger does not apply.

No readiness check or trust-system search was run because no filing artifact is proposed.
Any future filing is the poster's decision and carries the usual risk to the poster.

[rustc-add-raw]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_codegen_ssa/src/back/link.rs#L680-L696
[rustc-raw-dylib-fn]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_codegen_ssa/src/back/link/raw_dylib.rs#L63-L110
[rustc-archive-branch]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_codegen_ssa/src/back/archive.rs#L90-L96
[rustc-common-dlltool]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_codegen_ssa/src/common.rs#L168-L170
[rustc-archive-call]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_codegen_ssa/src/back/archive.rs#L222-L258
[rustc-find-dlltool]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_codegen_ssa/src/back/archive.rs#L277-L310
[rustc-diag]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_codegen_ssa/src/diagnostics.rs#L1133-L1138
[rustc-target-gnu]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_target/src/spec/targets/x86_64_pc_windows_gnu.rs#L5-L17
[rustc-target-msvc]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_target/src/spec/targets/x86_64_pc_windows_msvc.rs#L3-L24
[rustc-msvc-base]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_target/src/spec/base/windows_msvc.rs#L17-L33
[rustc-crt-default]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_target/src/spec/mod.rs#L2512-L2517
[rustc-session-crt]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/compiler/rustc_session/src/session.rs#L782-L806
[rustc-windows-gnu-doc]: https://github.com/rust-lang/rust/blob/bd0fb336e8ff18611c2743d68fd5ae792664e3d8/src/doc/rustc/src/platform-support/windows-gnu.md#L33-L41
[windows-link-macro]: https://github.com/microsoft/windows-rs/blob/ed9255cdbe37aeacedd9af451dbf93b9fdeb84d7/crates/libs/link/src/lib.rs#L42-L64
[windows-link-cargo]: https://github.com/microsoft/windows-rs/blob/ed9255cdbe37aeacedd9af451dbf93b9fdeb84d7/crates/libs/link/Cargo.toml#L2-L4
[windows-strings-bindings]: https://github.com/microsoft/windows-rs/blob/ed9255cdbe37aeacedd9af451dbf93b9fdeb84d7/crates/libs/strings/src/bindings.rs#L1-L6
[windows-result-bindings]: https://github.com/microsoft/windows-rs/blob/ed9255cdbe37aeacedd9af451dbf93b9fdeb84d7/crates/libs/result/src/bindings.rs#L1-L10
[nextest-release-target]: https://github.com/nextest-rs/nextest/blob/9849ad24192005e6bea8180681ceb80686fcd5ee/.github/workflows/release.yml#L227-L234
[nextest-release-build]: https://github.com/nextest-rs/nextest/blob/9849ad24192005e6bea8180681ceb80686fcd5ee/.github/workflows/release.yml#L278-L301
[nextest-cargo-config]: https://github.com/nextest-rs/nextest/blob/9849ad24192005e6bea8180681ceb80686fcd5ee/.cargo/config.toml#L5-L12
[ms-vcredist]: https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170#:~:text=A%20Visual%20C%2B%2B%20Redistributable%20installs%20Microsoft%20C%20and%20C%2B%2B%20Runtime%20libraries.
[ms-0xc0000135]: https://learn.microsoft.com/en-us/troubleshoot/windows-server/setup-upgrade-and-drivers/in-place-upgrade-hangs-black-screen#:~:text=0xc0000135
[nextest-release]: https://github.com/nextest-rs/nextest/releases/tag/cargo-nextest-0.9.154
[winlibs]: https://github.com/brechtsanders/winlibs_mingw
[rust-issue-140704]: https://github.com/rust-lang/rust/issues/140704
[rust-issue-103939]: https://github.com/rust-lang/rust/issues/103939
[rust-pr-157712]: https://github.com/rust-lang/rust/pull/157712
[rust-pr-147274]: https://github.com/rust-lang/rust/pull/147274
[nextest-issue-1493]: https://github.com/nextest-rs/nextest/issues/1493
