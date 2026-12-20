# What Starship 1.28.0 prints for each built-in tool version and from what

Status:
unapproved and non-final.
Done and checked by one Pi run on 2026-12-20T16:19:28-05:00;
no independent reviewer checked it.
The owner has not accepted it,
and it cites no owner acceptance.
What is open:
the owner's choice of which built-in tool versions need code beside their entry,
in [the async-prompt design](../async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
section `Not decided`.
This record recommends nothing.

## Scope and sources

The record reports what Starship 1.28.0 source says and what one run showed for `bun`,
`nodejs`,
`rust`,
`python`,
`kotlin`,
`c`,
`java`,
`gradle`,
`deno`,
`terraform`,
`typst` and `package`.
It closes the line "Which built-in tool versions need code beside their entry" in the design's section `Not decided`.
The owner's requirement is quoted in [the planning record](../bash-prompt-to-replace-starship.md),
section `What the owner requires`:
a built-in "ships inside the program as an entry of the declared kind (files,
command,
pattern)",
and "code is written only where one command cannot give what Starship shows".

`starship --version` on this machine printed `starship 1.28.0`,
tag `v1.28.0` and commit hash `ba231256a`.
All Starship source citations are paths in
[starship/starship at v1.28.0](https://github.com/starship/starship/tree/v1.28.0),
commit `ba231256ab937d08262f9081103eae88081d343f`,
cloned with `gh repo clone starship/starship ... -- --depth 1 --branch v1.28.0`.
A citation such as `src/modules/bun.rs:60-69` means that file and those lines at that tag.

The detection lists in each module section are what `starship print-config --default <module>` printed for that module,
and the same defaults are in the config source cited.
The owner's `~/.config/starship.toml` sets no key for these modules,
so the default module configuration applied to the runs.
The `starship module <module>` runs used one binary.
Each run line quotes the visible text after removing ANSI escape sequences
and includes the trailing space that the output ended with.
Each run folder is relative to the repository root,
except the throwaway folder for `typst` under `~`.

The variables `JAVA_HOME`,
`TF_WORKSPACE`,
`TF_DATA_DIR`,
`VIRTUAL_ENV` and `RUSTUP_TOOLCHAIN` were unset in the shell that ran the probes.

## Detection and command behaviour shared by these modules

A detection scan reads only the current directory
(`src/context/mod.rs:314-321`,
`src/context/mod.rs:410-421`,
`src/context/mod.rs:569-683`).
`ScanDir::is_match` requires no negated entry to match and at least one positive file,
extension or folder to match
(`src/context/mod.rs:771-782`).
File names match directly.
Extension matching records both the last component and the whole suffix after the first dot of non-hidden file names
(`src/context/mod.rs:634-652`).
Folder matching tests a direct child folder name.
The default `follow_symlinks` is `true`
(`src/configs/starship_root.rs:163-166`).

Every command lookup goes through `create_command`,
which resolves the program from `PATH`
(`src/utils/mod.rs:217-238`).
`exec_timeout` returns `None` on spawn failure,
non-zero exit,
timeout or non-UTF-8 output
(`src/utils/mod.rs:751-815`).
The default `command_timeout` is 500 ms
(`src/configs/starship_root.rs:163-166`).
`get_command_string_output` chooses stdout when it is non-empty,
otherwise stderr
(`src/utils/mod.rs:205-212`).
Version formatting uses `version_format` and `${raw}`
(`src/formatter/version.rs:24-77`).

## bun

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = []`,
  `detect_files = ["bun.lock", "bun.lockb", "bunfig.toml"]`,
  and `detect_folders = []`
  (`src/configs/bun.rs:21-33`).
  The module runs only `try_begin_scan` with those lists
  (`src/modules/bun.rs:13-22`).
- **Prints by default.**
  The format is `via [$symbol($version )]($style)`,
  `version_format = "v${raw}"`,
  `symbol = "🥟 "`,
  and `style = "bold red"`
  (`src/configs/bun.rs:24-28`;
  format mapping `src/modules/bun.rs:24-47`).
  It runs `bun --version`
  (`src/modules/bun.rs:60-65`),
  reads stdout when non-empty and stderr otherwise
  (`src/utils/mod.rs:205-212`),
  trims trailing whitespace
  (`src/modules/bun.rs:67-69`),
  and formats the raw version with `v${raw}`.
  No file or environment variable is read beyond `PATH`
  (`src/utils/mod.rs:217-238`).
  The version group is optional in the format
  (`src/configs/bun.rs:24`),
  so a missing or failing command leaves the symbol.
- **One command and one regular expression.**
  Yes.
  `bun --version` and a pattern capturing the version give the same text;
  no file,
  environment variable or second command is needed.
- **Run.**
  In the repository root,
  where `bunfig.toml` is present,
  `starship module bun` printed `via 🥟 v1.5.0 `.

## nodejs

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = ["js", "mjs", "cjs", "ts", "mts", "cts"]`,
  `detect_files = ["package.json", ".node-version", ".nvmrc", "!bunfig.toml", "!bun.lock", "!bun.lockb", "!deno.json", "!deno.jsonc", "!deno.lock"]`,
  and `detect_folders = ["node_modules"]`
  (`src/configs/nodejs.rs:22-45`).
  The module also hides itself when a folder named `esy.lock` exists
  (`src/modules/nodejs.rs:24-31`).
- **Prints by default.**
  The format is `via [$symbol($version )]($style)`,
  `version_format = "v${raw}"`,
  `symbol = " "`,
  `style = "bold green"`,
  and `not_capable_style = "bold red"`
  (`src/configs/nodejs.rs:25-30`;
  format mapping `src/modules/nodejs.rs:40-88`).
  It runs `node --version`
  (`src/modules/nodejs.rs:33-37`),
  strips leading `v` and surrounding whitespace
  (`src/modules/nodejs.rs:61-75`),
  and formats the version with `v${raw}`.
  It also reads `package.json` from the current directory for `engines.node`
  (`src/modules/nodejs.rs:38`,
  `src/modules/nodejs.rs:101-107`,
  `read_file_from_pwd` at `src/context/mod.rs:487-496`).
  When both the node version and a parseable `engines.node` range exist and do not match,
  the style becomes `not_capable_style`
  (`src/modules/nodejs.rs:46-60`,
  `src/modules/nodejs.rs:109-131`).
  The default format has no `$engines_version`,
  so that read changes only the style;
  a format with `$engines_version` prints the range on a mismatch
  (`src/modules/nodejs.rs:76-84`).
  No environment variable is read beyond `PATH`.
- **One command and one regular expression.**
  Yes for the text.
  `node --version` and a pattern give the same text;
  the `package.json` `engines.node` read is needed only for the style under the default format.
- **Run.**
  In `package/linter/monochromatic-lint`,
  where `package.json` is present,
  `starship module nodejs` printed `via  v26.15.1 `.

## rust

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = ["rs"]`,
  `detect_files = ["Cargo.toml"]`,
  and `detect_folders = []`
  (`src/configs/rust.rs:21-33`).
  The module runs only `try_begin_scan` with those lists
  (`src/modules/rust.rs:163-172`).
- **Prints by default.**
  The format is `via [$symbol($version )]($style)`,
  `version_format = "v${raw}"`,
  `symbol = "🦀 "`,
  and `style = "bold red"`
  (`src/configs/rust.rs:24-28`;
  format mapping `src/modules/rust.rs:176-193`).
  The default format uses only `$version`;
  `$numver` and `$toolchain` are other variables the module supports
  (`src/modules/rust.rs:186-191`,
  `src/modules/rust.rs:225-243`).
  Version outcomes in `get_module_version` are a standard `rustc --version` string formatted by `format_rustc_version`,
  a verbose compiler release,
  an uninstalled toolchain name printed in place of a version,
  or nothing
  (`src/modules/rust.rs:206-223`,
  `src/modules/rust.rs:668-686`).
  The inputs are tried in this order.
  1. `rustc` is located on `PATH` at the current directory
     (`src/modules/rust.rs:436-442`).
     If missing,
     the version is unavailable
     (`src/modules/rust.rs:437-441`).
  2. `rustup` is looked for beside the resolved `rustc`,
     beside the original `rustc`,
     then on `PATH`
     (`src/modules/rust.rs:481-499`).
     A `rustc` with the same file identity as `rustup`,
     or a multicall proxy with a sibling `cargo` or `rustdoc` of the same identity,
     is a rustup proxy
     (`src/modules/rust.rs:443-451`,
     `src/modules/rust.rs:509-535`).
  3. A `rustc` under `<rustup_home>/toolchains/<name>/bin/rustc` is a toolchain compiler
     (`src/modules/rust.rs:454-476`).
     Other paths are queried directly
     (`src/modules/rust.rs:478`,
     `src/modules/rust.rs:125-129`).
  4. For a toolchain compiler,
     it checks that `bin/rustc` exists,
     then reads `<toolchain_dir>/share/man/man1/rustc.1`
     and the `.TH RUSTC` header for a full `"rustc <version>"` form
     (`src/modules/rust.rs:626-648`,
     `src/modules/rust.rs:658-666`).
     If no usable man page answers,
     it queries the compiler with `rustc -Vv`
     (`src/modules/rust.rs:114-119`,
     `src/modules/rust.rs:348-392`).
     That query sets a random probe `RUSTUP_TOOLCHAIN` and `RUSTUP_AUTO_INSTALL=0`
     in the child so rustup cannot install a toolchain
     (`src/modules/rust.rs:361-366`,
     `src/modules/rust.rs:394-420`).
     It parses `release: ` and `host: ` lines from stdout
     (`src/modules/rust.rs:696-711`),
     and treats a stderr naming the probe toolchain as an uninstalled or invalid toolchain
     as a rustup proxy
     (`src/modules/rust.rs:375-386`).
  5. For a rustup proxy,
     the selected toolchain is chosen in this order:
     `RUSTUP_TOOLCHAIN` from the environment
     (`src/modules/rust.rs:255-259`),
     an override in `<rustup_home>/settings.toml` matching the longest directory prefix of the current directory
     (`src/modules/rust.rs:81-85`,
     `src/modules/rust.rs:780-788`),
     `rust-toolchain` then `rust-toolchain.toml` in the current directory or an ancestor up to the device boundary
     (`src/modules/rust.rs:273-324`,
     `src/modules/rust.rs:785-858`),
     `default_toolchain` from `<rustup_home>/settings.toml`
     (`src/modules/rust.rs:86-90`,
     `src/modules/rust.rs:776-778`),
     then `rustup default` when a rustup path is known
     (`src/modules/rust.rs:91`,
     `src/modules/rust.rs:261-271`).
     The `rust-toolchain` file uses its single non-empty line as the channel,
     or TOML `toolchain.channel` otherwise;
     `rust-toolchain.toml` uses TOML `toolchain.channel`;
     a non-single-component name is rejected
     (`src/modules/rust.rs:291-315`).
     The settings file is read from `<rustup_home>/settings.toml`
     and ignored unless its `version` is `"12"`
     (`src/modules/rust.rs:753-770`).
  6. The rustup home is resolved through `home::rustup_home_with_cwd`,
     which reads `RUSTUP_HOME` and then `HOME`
     (`src/modules/rust.rs:245-253`).
     The host triple is `default_host_triple` from the settings file or `guess_host_triple()`
     (`src/modules/rust.rs:48-53`).
     The toolchain directory is `<rustup_home>/toolchains/<toolchain>`
     or `<rustup_home>/toolchains/<toolchain>-<host triple>`
     (`src/modules/rust.rs:589-619`).
  7. The toolchain version comes from the man page when that directory resolves,
     otherwise from `<toolchain_dir>/bin/rustc --version`
     when a directory resolves,
     or from `rustup run -- <toolchain> rustc --version`
     when no directory resolves
     (`src/modules/rust.rs:133-155`,
     `src/modules/rust.rs:541-566`).
     Both runner forms set `RUSTUP_TOOLCHAIN` to the selected toolchain
     and `RUSTUP_AUTO_INSTALL=0`
     (`src/modules/rust.rs:147-153`,
     `src/modules/rust.rs:394-420`).
     A successful stdout is a standard version;
     a non-zero exit with exact stderr `error: toolchain '<name>' is not installed\n` yields the toolchain name;
     other failures yield nothing
     (`src/modules/rust.rs:326-341`).
  The environment variables read are `PATH`,
  `RUSTUP_TOOLCHAIN`,
  `RUSTUP_HOME` and `HOME`.
- **One command and one regular expression.**
  No.
  A single command misses the toolchain selection from `RUSTUP_TOOLCHAIN`,
  the settings file and the toolchain file,
  the man page read that avoids a subprocess,
  the `rustup default`,
  `rustc -Vv`,
  `rustc --version` and `rustup run` commands,
  and the uninstalled-toolchain stderr case.
- **Run.**
  In `package/before-enter/cli`,
  where `Cargo.toml` is present,
  `starship module rust` printed `via 🦀 v1.103.0-nightly `.

## python

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = ["py", "ipynb"]`,
  `detect_files = ["requirements.txt", ".python-version", "pyproject.toml", "Pipfile", "tox.ini", "setup.py", "__init__.py"]`,
  `detect_folders = []`,
  `detect_env_vars = ["VIRTUAL_ENV"]`,
  and `generic_venv_names = []`
  (`src/configs/python.rs:28-57`).
  The module shows when the file,
  extension or folder scan matches,
  or when `detect_env_vars` matches
  (`src/modules/python.rs:15-27`).
  The environment check accepts `VIRTUAL_ENV` when set,
  unless a negated variable of the same list is set
  (`src/context/mod.rs:262-288`).
- **Prints by default.**
  The format is `via [${symbol}${pyenv_prefix}(${version} )(\\($virtualenv\\) )]($style)`,
  `version_format = "v${raw}"`,
  `symbol = "🐍 "`,
  `style = "yellow bold"`,
  and `pyenv_version_name = false`,
  which makes `pyenv_prefix` empty
  (`src/configs/python.rs:31-42`;
  `src/modules/python.rs:29-33`,
  `src/modules/python.rs:35-66`).
  The version command list is `[["python"], ["python3"], ["python2"]]`
  (`src/configs/python.rs:33-37`).
  It tries each entry in order,
  appending `--version` to any arguments in the entry,
  and stops at the first command that succeeds
  (`src/modules/python.rs:95-114`,
  `src/context/mod.rs:451-484`).
  It takes stdout when non-empty and stderr otherwise
  (`src/utils/mod.rs:205-212`),
  splits whitespace and takes the second word as the version
  (`src/modules/python.rs:116-124`),
  and formats it with `v${raw}`.
  The virtual environment text comes from `VIRTUAL_ENV`:
  when set,
  it reads `$VIRTUAL_ENV/pyvenv.cfg`,
  takes the general section's `prompt` key and trims parentheses,
  or falls back to the folder name of `VIRTUAL_ENV`
  (`src/modules/python.rs:126-153`).
  A name listed in `generic_venv_names` would use the parent folder name,
  but the default list is empty
  (`src/modules/python.rs:131-133`,
  `src/configs/python.rs:55`).
  With `pyenv_version_name = true`,
  which is not the default,
  the version comes from `PYENV_VERSION` or `pyenv version-name`
  (`src/modules/python.rs:79-93`,
  `src/configs/python.rs:31`).
  The version and virtual environment groups are optional in the format
  (`src/configs/python.rs:38`),
  so absent values leave the symbol.
  The environment variables read are `PATH`,
  `VIRTUAL_ENV` and,
  when enabled,
  `PYENV_VERSION`.
- **One command and one regular expression.**
  No.
  It needs the `python --version`,
  `python3 --version`,
  `python2 --version` fallback order,
  the `VIRTUAL_ENV` environment variable for detection and the virtual environment name,
  the `$VIRTUAL_ENV/pyvenv.cfg` file read,
  and,
  only when enabled,
  `PYENV_VERSION` or `pyenv version-name`.
- **Run.**
  In `package/linter/monochromatic-lint/doc/a-semantic-line-break-at-no-boundary-reported-over-the-tree`,
  where `measure.py` is present,
  `starship module python` printed `via 🐍 v3.14.10 `.

## kotlin

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = ["kt", "kts"]`,
  `detect_files = []`,
  and `detect_folders = []`
  (`src/configs/kotlin.rs:22-35`).
  The module runs only `try_begin_scan` with those lists
  (`src/modules/kotlin.rs:16-25`).
- **Prints by default.**
  The format is `via [$symbol($version )]($style)`,
  `version_format = "v${raw}"`,
  `symbol = "🅺 "`,
  `style = "bold blue"`,
  and `kotlin_binary = "kotlin"`
  (`src/configs/kotlin.rs:25-30`;
  format mapping `src/modules/kotlin.rs:27-50`).
  It runs `<kotlin_binary> -version`
  (`src/modules/kotlin.rs:63-68`),
  takes stdout when non-empty and stderr otherwise
  (`src/utils/mod.rs:205-212`),
  and matches the pattern `(?P<version>[\d\.]+[\d\.]+[\d\.]+)` over the whole output
  (`src/modules/kotlin.rs:9`,
  `src/modules/kotlin.rs:70-79`).
  It formats the captured version with `v${raw}`.
  No file or environment variable is read beyond `PATH`.
  The version group is optional,
  so a missing command or non-matching output leaves the symbol
  (`src/configs/kotlin.rs:25`).
- **One command and one regular expression.**
  Yes,
  for the default `kotlin` command or a configured `kotlin_binary`.
  One `-version` command and one pattern give the same version text when it matches;
  a missing or failing command leaves the symbol alone.
- **Run.**
  In `package/linter/kotlin/src/test/kotlin/dev/monochromatic/detekt`,
  where `.kt` files are present,
  `starship module kotlin` printed `via 🅺 `.

## c

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = ["c", "h"]`,
  `detect_files = []`,
  and `detect_folders = []`
  (`src/configs/c.rs:14-36`).
  The module delegates to the C compiler module and checks `disabled` and those scan lists
  (`src/modules/c.rs:4-7`,
  `src/modules/cc.rs:22-31`,
  `src/modules/cc.rs:84-100`).
- **Prints by default.**
  The format is `via [$symbol($version(-$name) )]($style)`,
  `version_format = "v${raw}"`,
  `style = "149 bold"`,
  `symbol = "C "`
  (`src/configs/c.rs:19-23`),
  with commands `cc --version`,
  `gcc --version` and `clang --version` in that order
  (`src/configs/c.rs:27-34`;
  format mapping `src/modules/cc.rs:33-82`).
  It runs the commands with `exec_cmds_return_first`,
  which returns the first successful output
  (`src/modules/cc.rs:40`,
  `src/context/mod.rs:480-484`).
  Failure includes a non-zero exit,
  spawn failure,
  timeout or invalid UTF-8
  (`src/utils/mod.rs:751-815`).
  The version is the first whitespace-separated word that parses as `semver::Version` from stdout
  (`src/modules/cc.rs:65-77`).
  The name is `clang` when stdout contains `clang`,
  otherwise `gcc` when it contains `Free Software Foundation`,
  otherwise absent
  (`src/modules/cc.rs:52-64`,
  `src/modules/cc.rs:116`).
  Version formatting uses `v${raw}`.
  The version and name parts are optional in the format,
  so no successful compiler command leaves the symbol
  (`src/configs/c.rs:19`).
  No file or environment variable is read beyond `PATH`.
- **One command and one regular expression.**
  No.
  It needs the `cc --version` then `gcc --version` then `clang --version` fallback
  when `cc --version` or `gcc --version` fails,
  and the compiler name suffix from the output.
- **Run.**
  In `package/search-shadow/cli/doc/start-names/probes`,
  where `.c` files are present,
  `starship module c` printed `via C v16.2.1-gcc `.

## java

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = ["java", "class", "jar", "gradle", "clj", "cljc"]`,
  `detect_files = ["pom.xml", "build.gradle.kts", "build.sbt", ".java-version", "deps.edn", "project.clj", "build.boot", ".sdkmanrc"]`,
  and `detect_folders = []`
  (`src/configs/java.rs:21-42`).
  The module runs only `try_begin_scan` with those lists
  (`src/modules/java.rs:12-21`).
- **Prints by default.**
  The format is `via [$symbol($version )]($style)`,
  `version_format = "v${raw}"`,
  `style = "red dimmed"`,
  and `symbol = "☕ "`
  (`src/configs/java.rs:24-28`;
  format mapping `src/modules/java.rs:23-46`).
  It reads `JAVA_HOME` from the environment.
  When set,
  it runs `$JAVA_HOME/bin/java -version`;
  otherwise it runs `java -version`
  (`src/modules/java.rs:59-76`).
  It takes stdout when non-empty and stderr otherwise
  (`src/utils/mod.rs:205-212`).
  It finds the first line starting with `java version "` or `openjdk version "`
  and takes the text between the first pair of quotes
  (`src/modules/java.rs:78-91`).
  Version formatting uses `v${raw}`.
  The version group is optional,
  so missing output leaves the symbol
  (`src/configs/java.rs:24`).
  The environment variables read are `JAVA_HOME` and `PATH`.
- **One command and one regular expression.**
  No in general.
  `JAVA_HOME` selects `$JAVA_HOME/bin/java` instead of `java`,
  which can change the text.
  With `JAVA_HOME` unset,
  one `java -version` command and one multiline pattern matching either
  `java version "..."` or `openjdk version "..."` give the same text.
- **Run.**
  In `doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20-evidence/measuring-program/java`,
  where `IcuHarness.java` is present,
  `starship module java` printed `via ☕ v21.0.13.1 `.

## gradle

- **Shows when.**
  Default config has `disabled = false`,
  `recursive = false`,
  `detect_extensions = ["gradle", "gradle.kts"]`,
  `detect_files = []`,
  and `detect_folders = ["gradle"]`
  (`src/configs/gradle.rs:22-35`).
  The module runs only `try_begin_scan` with those lists
  (`src/modules/gradle.rs:15-24`).
- **Prints by default.**
  The format is `via [$symbol($version )]($style)`,
  `version_format = "v${raw}"`,
  `symbol = "🅶 "`,
  and `style = "bold bright-cyan"`
  (`src/configs/gradle.rs:25-28`;
  format mapping `src/modules/gradle.rs:26-52`).
  It runs no command.
  When the current directory has a `gradle` folder,
  it reads `gradle/wrapper/gradle-wrapper.properties`
  (`src/modules/gradle.rs:86-100`).
  When `recursive = true`,
  it also checks the same relative path in each ancestor directory
  (`src/modules/gradle.rs:102-108`).
  It finds the line starting `distributionUrl=`,
  takes the part after the last `/`,
  strips `gradle-`,
  and takes the part before the last `-`
  (`src/modules/gradle.rs:65-83`).
  Version formatting uses `v${raw}`.
  The version group is optional,
  so a missing file or failed parse leaves the symbol
  (`src/configs/gradle.rs:25`).
  No environment variable is read.
- **One command and one regular expression.**
  No.
  It needs a read of `gradle/wrapper/gradle-wrapper.properties`,
  and ancestor reads of that path when `recursive = true`;
  no version command runs.
  A pattern over the `distributionUrl` line gives the version.
- **Run.**
  In `package/linter/kotlin`,
  where a `gradle` folder and `build.gradle.kts` are present,
  `starship module gradle` printed `via 🅶 v9.8.1 `.

## deno

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = []`,
  `detect_files = ["deno.json", "deno.jsonc", "deno.lock", "mod.ts", "deps.ts", "mod.js", "deps.js"]`,
  and `detect_folders = []`
  (`src/configs/deno.rs:21-42`).
  The module runs only `try_begin_scan` with those lists
  (`src/modules/deno.rs:11-20`).
- **Prints by default.**
  The format is `via [$symbol($version )]($style)`,
  `version_format = "v${raw}"`,
  `symbol = "🦕 "`,
  and `style = "green bold"`
  (`src/configs/deno.rs:24-28`;
  format mapping `src/modules/deno.rs:22-46`).
  It runs `deno -V`
  and reads that command's stdout directly
  (`src/modules/deno.rs:33-35`).
  It splits the output on whitespace and takes the second token
  (`src/modules/deno.rs:59-68`),
  then formats it with `v${raw}`.
  No file or environment variable is read beyond `PATH`.
  The version group is optional,
  so missing output leaves the symbol
  (`src/configs/deno.rs:24`).
- **One command and one regular expression.**
  Yes.
  `deno -V` and a pattern capturing the second token give the same version text.
- **Run.**
  In `package-paused/desktop-daemon/editord/src/client/keybinding`,
  where `deps.ts` is present,
  `starship module deno` printed `via 🦕 v2.9.9 `.

## terraform

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = ["tf", "tofu", "tfplan", "tfstate"]`,
  `detect_files = []`,
  and `detect_folders = [".terraform"]`
  (`src/configs/terraform.rs:22-40`).
  The module runs only `try_begin_scan` with those lists
  (`src/modules/terraform.rs:16-25`).
- **Prints by default.**
  The default format is `via [$symbol$workspace]($style) `,
  with `version_format = "v${raw}"`,
  `symbol = "💠 "`,
  `style = "bold 105"`,
  and commands `terraform version` then `tofu version`
  (`src/configs/terraform.rs:25-38`;
  format mapping `src/modules/terraform.rs:27-56`).
  The default format does not contain `$version`,
  so by default neither command runs;
  only `$workspace` is evaluated
  (`src/modules/terraform.rs:52`).
  The workspace is chosen in this order:
  `TF_WORKSPACE` from the environment,
  returned as is
  (`src/modules/terraform.rs:72-75`),
  then a data directory from `TF_DATA_DIR` when set or `<current_dir>/.terraform` otherwise
  (`src/modules/terraform.rs:78-81`),
  then the file `<data_dir>/environment`
  (`src/modules/terraform.rs:82-86`).
  A missing environment file gives `default`;
  a readable file gives its contents verbatim;
  any other read error gives nothing.
  When a format includes `$version`,
  it runs `terraform version`,
  falling back to `tofu version` on failure
  (`src/modules/terraform.rs:38-51`,
  `src/context/mod.rs:480-484`).
  It takes the first line,
  trims a leading `Terraform ` or `OpenTofu ` prefix,
  trims whitespace and strips a leading `v`
  (`src/modules/terraform.rs:89-103`),
  then formats it with `v${raw}`.
  The environment variables read are `TF_WORKSPACE` and `TF_DATA_DIR`;
  `PATH` is used when a command runs for `$version`.
- **One command and one regular expression.**
  No.
  The default text needs `TF_WORKSPACE`,
  `TF_DATA_DIR`,
  the `<data_dir>/environment` file read,
  and the `default` fallback on a missing file;
  no command is involved for the default format.
  A configured version text needs the `terraform` then `tofu` command fallback.
- **Run.**
  In `package/config/tofu`,
  where `hetzner.tf` and a `.terraform` folder are present,
  with no `.terraform/environment` file,
  `starship module terraform` printed `via 💠 default `.

## typst

- **Shows when.**
  Default config has `disabled = false`,
  `detect_extensions = ["typ"]`,
  `detect_files = ["template.typ"]`,
  and `detect_folders = []`
  (`src/configs/typst.rs:21-33`).
  The module runs only `try_begin_scan` with those lists
  (`src/modules/typst.rs:11-20`).
- **Prints by default.**
  The format is `via [$symbol($version )]($style)`,
  `version_format = "v${raw}"`,
  `symbol = "t "`,
  and `style = "bold #0093A7"`
  (`src/configs/typst.rs:24-28`;
  format mapping `src/modules/typst.rs:22-45`).
  It runs `typst --version`,
  reads stdout,
  trims it,
  strips the prefix `typst `,
  and takes the next whitespace-separated token
  (`src/modules/typst.rs:58-65`).
  It formats the result with `v${raw}`.
  No file or environment variable is read beyond `PATH`.
  The version group is optional,
  so missing output leaves the symbol
  (`src/configs/typst.rs:24`).
- **One command and one regular expression.**
  Yes.
  `typst --version` and a pattern capturing the version give the same version text.
- **Run.**
  In a throwaway folder under `~` holding an empty `test.typ`,
  `starship module typst` printed `via t v0.15.1 `.

## package

- **Shows when.**
  `starship print-config --default package` prints no `detect_extensions`,
  `detect_files` or `detect_folders` key
  (`src/configs/package.rs:19-29`).
  The module has no detection scan and calls `get_version` every time
  (`src/modules/package.rs:17-48`).
  It shows only when `get_version` finds a version.
  The default `display_private` is `false`
  and `disabled` is `false`
  (`src/configs/package.rs:25-26`).
- **Prints by default.**
  The format is `is [$symbol$version]($style) `,
  with `symbol = "📦 "`,
  `style = "208 bold"`,
  and `version_format = "v${raw}"`
  (`src/configs/package.rs:22-27`;
  format mapping `src/modules/package.rs:22-37`).
  `get_version` tries these getters in order and takes the first result
  (`src/modules/package.rs:412-439`).
  1. `Cargo.toml`:
     `[package].version`,
     or `[package].version.workspace = true` with `[workspace].package.version`
     from the current file or the first readable ancestor `Cargo.toml`,
     or `[workspace].package.version` from the current file
     (`src/modules/package.rs:299-343`).
  2. Any file with extension `nimble` in the current directory:
     runs `nimble dump --json` and reads JSON `version`
     (`src/modules/package.rs:345-360`).
  3. `package.json`:
     skips a `private: true` file unless `display_private` is true,
     skips version `"null"`,
     reads the version string,
     and turns `v0.0.0-development` or `v0.0.0-semantic...` into `semantic`
     (`src/modules/package.rs:50-72`).
  4. `deno.json`,
     `deno.jsonc`,
     `jsr.json`,
     then `jsr.jsonc`:
     the first readable file's JSON or JSONC `version`
     (`src/modules/package.rs:74-91`).
  5. `pyproject.toml`:
     `[project].version`,
     or a dynamic version from `[tool.hatch.version].path` and that file's `__version__` or `VERSION` assignment,
     or `[tool.poetry].version`
     (`src/modules/package.rs:93-161`,
     `src/modules/package.rs:102-112`).
     The dynamic path read is that file under the current directory;
     the code notes Flit,
     PDM and Setuptools are not handled
     (`src/modules/package.rs:126-130`).
  6. `setup.cfg`:
     `[metadata].version`,
     ignoring `attr:` and `file:` values
     (`src/modules/package.rs:163-173`).
  7. `composer.json`:
     JSON `version`
     (`src/modules/package.rs:193-199`).
  8. `gradle.properties`:
     a `version = ...` line,
     or `build.gradle` then `build.gradle.kts` with a `version` assignment
     (`src/modules/package.rs:175-191`).
  9. `Project.toml`:
     TOML `version`
     (`src/modules/package.rs:201-207`).
  10. `mix.exs`:
      a `version: "..."` pattern
      (`src/modules/package.rs:217-223`).
  11. `Chart.yaml`:
      YAML `version`
      (`src/modules/package.rs:209-215`).
  12. `pom.xml`:
      an XML `<version>` direct child of the root,
      ignored when it starts with `$`
      (`src/modules/package.rs:225-263`).
  13. `meson.build`:
      a `project(... version: '...')` pattern after stripping whitespace
      (`src/modules/package.rs:265-275`).
  14. `shard.yml`:
      YAML `version`
      (`src/modules/package.rs:362-369`).
  15. `v.mod`:
      a single-quoted `version: '...'` pattern
      (`src/modules/package.rs:277-282`).
  16. `vpkg.json`:
      JSON `version`
      (`src/modules/package.rs:284-290`).
  17. `build.sbt`:
      a `version := <digits>` pattern
      (`src/modules/package.rs:292-297`).
  18. `daml.yaml`:
      YAML `version`
      (`src/modules/package.rs:371-378`).
  19. `pubspec.yaml`:
      YAML `version`
      (`src/modules/package.rs:380-387`).
  20. `DESCRIPTION`:
      a `Version:` line
      (`src/modules/package.rs:389-394`).
  21. `galaxy.yml`:
      YAML `version`
      (`src/modules/package.rs:396-402`).
  22. `build.zig.zon`:
      a double-quoted `.version = "..."` pattern
      (`src/modules/package.rs:404-410`).
  Every current-directory file read except the hatchling path goes through `read_file_from_pwd`,
  which first checks the scan for the file name and then reads it
  (`src/context/mod.rs:487-496`).
  The shared formatter at `src/modules/package.rs:441-453` removes double quotes,
  trims whitespace,
  strips a leading `v`,
  and applies `version_format`.
  The only command run is `nimble dump --json` in the nimble getter;
  the only environment variable is `PATH` for that command.
- **One command and one regular expression.**
  No.
  It needs the ordered manifest reads and their parsers,
  the ancestor `Cargo.toml` read,
  the hatchling path file read,
  and the `nimble dump --json` command when a `.nimble` file exists.
- **Run.**
  In `package/config/rolldown`,
  where `package.json` has version `0.0.12` and `private` is false,
  `starship module package` printed `is 📦 v0.0.12 `.

## Modules an entry alone reproduces

- `bun`:
  one `bun --version` command and one pattern give its version text.
- `nodejs`:
  one `node --version` command and one pattern give its text;
  `package.json` `engines.node` only selects the style.
- `kotlin`:
  one `kotlin -version` command and one pattern give its version text when the command prints one.
- `deno`:
  one `deno -V` command and one pattern give its version text.
- `typst`:
  one `typst --version` command and one pattern give its version text.

## Modules that need more

- `rust`:
  reads `RUSTUP_TOOLCHAIN`,
  settings and toolchain files,
  a man page or fallback `rustc` and `rustup` commands.
- `python`:
  tries `python`,
  `python3` and `python2`,
  and adds `VIRTUAL_ENV` and `pyvenv.cfg` text.
- `c`:
  tries `cc`,
  `gcc` and `clang` in order and adds a `-gcc` or `-clang` suffix.
- `java`:
  reads `JAVA_HOME` to choose `$JAVA_HOME/bin/java` instead of `java`.
- `gradle`:
  reads `gradle/wrapper/gradle-wrapper.properties`;
  no version command runs.
- `terraform`:
  reads `TF_WORKSPACE`,
  `TF_DATA_DIR` and `.terraform/environment`;
  version falls back from `terraform` to `tofu`.
- `package`:
  reads manifest files in order,
  runs `nimble dump --json` for `.nimble`,
  and reads hatchling and ancestor files.
