# ble.sh evidence as a bash line editor for independent prompt segments (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
and targeted source evidence,
each as evidence records for the choosing-technology skill.
Only the project declares work complete (rule `SGO`).

## What was done, checked and left open

- Done:
  read the governing skill,
  the owner requirement record,
  the prior art record,
  the handover,
  and the owner decision record;
  cloned ble.sh at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`;
  read its build files,
  license,
  workflows,
  prompt,
  key binding,
  terminal,
  idle task and test source;
  read Starship pull request 7708 at its head commit;
  read Starship pull request 7772 at its head commit;
  read OdyTTY v0.17.5 source for terminal query handlers;
  sampled ble.sh issues and pull requests through GitHub's API;
  checked the Flyline-only vet run's notes on ble.sh and its GitHub records against source.
- Checked:
  license texts and headers,
  source counts,
  test and CI configuration,
  release and nightly assets,
  maintenance sample counts,
  and the source paths cited in each evidence record.
  All source checks were read-only.
  No candidate code,
  installer,
  build,
  test,
  binary or script was run.
  No OdyTTY binary was run.
- Left open:
  no execution of the candidate's build or tests;
  the execution manifest is written and not run;
  whether `before-enter` must keep working is an unresolved owner preference;
  OdyTTY 0.17.5 compatibility is supported by terminal source only,
  not by a run;
  the `contrib` submodule was not fetched by the clone command;
  the newest non-prerelease tag is older than the cited commit.
- Who checked:
  this Pi run wrote and checked this file.
  No second reviewer or independent check ran.

## Shared evidence fields

Every evidence record in this file inherits these fields unless it states otherwise.

- Candidate and exact version:
  ble.sh,
  `https://github.com/akinomyoga/ble.sh`,
  cloned default branch `master` at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  committed 2026-10-31T08:18:03Z,
  source tree `be1d5f7f4e8185df88ad4ac442415aedc2c911ae`,
  working version `0.4.0-devel4+1529427` from `GNUmakefile:45` and `ble.pp:105-109`.
- Clone location used for inspection:
  `~/temp/agent/pi-vet-ble-sh-for-independent-prompt-segments-1-scratch/ble-sh`.
  This is a process record of where the read-only inspection ran,
  not a source reference.
  Source references name the upstream repository path and commit.
- Discovery source:
  the owner requirement record
  [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md),
  section "Candidates against the requirements" (Starship's streaming entry),
  section "Next step",
  and the owner's answer in
  [`doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md`](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section "Which requirement gives way".
  The prior art record
  [`doc/research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md`](../research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md),
  section "Others",
  also names it.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement;
  high-trust execution inside the owner's interactive bash process;
  generated-code and optional native boundary.
- Environment:
  Linux x86-64,
  CachyOS host,
  GNU bash;
  source reads ran directly on the host without a container or VM;
  GitHub reads ran from `~/Monochromatic` with `gh`;
  access date 2026-12-20.
- Container or VM image and digest for source checks:
  not applicable;
  no container or VM was started.
  The planned image for execution in a future run is in section "Execution manifest (not run)".
- Environment boundaries for source checks:
  read-only file reads and GitHub GET requests only;
  no candidate code was sourced or executed;
  no writes went to GitHub or any other service;
  no credentials were read or printed.
- Exit status and elapsed time:
  source inspection commands exited 0;
  the line-count command reported 28 ms;
  other read-only command elapsed times were not timed and are not used as measurements.
- Score fields:
  not applicable.
  This file scores nothing:
  no criterion,
  weight,
  rating,
  confidence,
  score effect or sensitivity range applies.

## Candidate ledger row

### ble.sh

- Candidate:
  ble.sh,
  `https://github.com/akinomyoga/ble.sh`,
  default branch `master` at `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  working version `0.4.0-devel4+1529427`.
  The newest non-prerelease release is tag `v0.4.0-devel3` at `1a5c451c8baa71439a6be4ea0f92750de35a7620`,
  published 2023-04-03T14:21:06Z.
  The rolling prerelease tag `nightly` carries the asset `ble-nightly-20261031+1529427.tar.xz`,
  published into that prerelease on 2026-10-31T08:32:10Z.
- Discovery source:
  the owner requirement record's Starship entry
  (`doc/planning/bash-prompt-to-replace-starship.md:115-122`),
  its "Next step" section,
  the owner answer quoted in
  `doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md:22-25`,
  the prior art record's "Others" list,
  and Starship pull request 7708.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement;
  high-trust execution inside the interactive shell;
  generated-code and optional native boundary
  (committed Unicode width tables and optional bash loadable builtins).
- Screening result:
  **fails the hard-constraint gate** at screening.
  The owner's independence requirement (H2) and whole-segment fit requirement (H3) are not met by ble.sh's source:
  prompt regions are whole strings,
  redraws are whole-region,
  and the right prompt is hidden when it does not fit.
  Bash stays (H1),
  inspectability and license (H4),
  and platform/terminal fit (H5) pass with the limits recorded per gate.
  No finalist validation is reached.
  No score is assigned and no recommendation is made.

## Screening hard-gate outcomes

Each item is a screening hard gate from the skill.
The evidence record named in each item carries the source citations.

- Category mismatch:
  **pass**.
  ble.sh is a bash line editor that replaces GNU readline
  and exposes prompt,
  redraw,
  hook and idle task interfaces.
  Evidence record E-01 and E-05.
- Hard-constraint failure:
  **fail**.
  H1 bash stays:
  pass (E-01,
  E-06).
  H2 independent asynchronous segment computation and display:
  fail (E-01,
  E-02,
  E-05).
  H3 whole-segment fit:
  fail (E-03).
  H4 inspectability,
  license and provenance:
  pass with noted limits (E-08,
  E-09,
  E-10).
  H5 Linux x86-64,
  Bash 5.3.20 and OdyTTY 0.17.5:
  pass by source,
  unverified by run (E-06).
- Incompatible license or terms:
  **pass** with mixed-license notes.
  Runtime source is BSD-3-Clause (`LICENSE.md:1-13`).
  Development-only generators include MIT and GPL-2.0-or-later files,
  and two C helpers have no license header.
  Evidence record E-08.
- Required source unavailable:
  **pass**.
  The main source is available at the cited commit.
  The build includes one file from the `contrib` submodule at pinned commit `d2109203480a7dfe1dead5f5f8f9f15a9146c90d`,
  which the non-recursive clone did not fetch.
  Its file and BSD-3-Clause license were read through the GitHub API at that commit.
  Evidence records E-09 and E-10.
- High-trust code proprietary or uninspectable:
  **pass**.
  All ble.sh runtime source is shell source in the repository and inspectable.
  Optional bash loadable builtins belong to bash,
  not ble.sh.
  Evidence records E-08,
  E-09 and E-14.
- Native,
  Wasm or prebuilt provenance cannot be mapped to source:
  **pass** with one limit.
  Runtime source is shell scripts;
  committed Unicode tables have generator sources in `make/`;
  the nightly asset for the cited commit has a GitHub-reported SHA-256 digest.
  Optional bash loadable builtins are outside ble.sh's build.
  The older stable release assets have no digest.
  Evidence records E-09 and E-10.
- Build provenance is unknown:
  **pass**.
  `GNUmakefile`,
  `make/mwg_pp.awk`,
  `ble.pp` and workflow files build the script from the checked-out source with `git`,
  GNU make and gawk.
  Evidence record E-10.
- Security boundary required by use cannot be established:
  **pass** with limits.
  The default prompt path reads shell state and local configuration,
  runs configured shell hooks and commands,
  writes cache,
  runtime and state directories,
  and sends terminal control queries;
  it does not require network or credentials.
  It installs shell functions that override several bash builtins and evaluates
  prompt strings with bash expansion rules.
  Evidence records E-04,
  E-06 and E-14.
- Reproducible validation has no inspectable path:
  **pass** without a run.
  `make`,
  `make check` and `make check-all` are inspectable,
  and a disposable-home pty validation plan is written in the execution manifest.
  No candidate build or test was executed.
  Evidence record E-11 and section "Execution manifest (not run)".
- Required platform or browser unsupported:
  **pass** by source,
  unverified by run.
  ble.sh supports Bash 3.0 and newer and requires an interactive TTY with emacs or vi editing;
  Linux x86-64 and Bash 5.3.20 fit.
  OdyTTY 0.17.5 source at tag `v0.17.5` implements the DA2,
  CPR,
  DECSTBM,
  bracketed paste,
  modifyOtherKeys,
  Kitty keyboard and synchronized output features ble.sh uses or optionally probes.
  No terminal run was performed.
  Evidence record E-06.

## Targeted source evidence

### E-01 Prompt computation start and result reaching the screen

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  working version `0.4.0-devel4+1529427`.
- Claim and decision relevance:
  a prompt segment is computed only by expanding the prompt strings in `ble/prompt/update`,
  which is called from the textarea render path and from the panel render hook.
  An external program can insert a stored string through a custom
  `ble/prompt/backslash:NAME` function or by changing `bleopt prompt_rps1`.
  A redraw call reaches the terminal only when the drawing buffer is flushed,
  and idle-task redraws are run by `ble/application/render` after the task returns.
  This decides how any independent segment design could start work and paint.
- Gate and status:
  targeted source evidence for H2,
  human-auditability and integration fit.
  Outcome:
  limitation proven;
  H2 fails because prompt units and redraws are whole-region.
- Primary URL,
  document section and access date:
  `https://github.com/akinomyoga/ble.sh`,
  source at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  files `src/edit.sh`,
  `src/util.sh`,
  `src/decode.sh`,
  `ble.pp`,
  accessed 2026-12-20.
- Independent corroboration:
  Starship pull request 7708 at head `5f17843607664ed5c393a3caecc419cdfe003b92`
  inserts a stored prompt through a custom backslash function,
  polls a background stream from an idle task with `read -t 0`,
  and calls `ble/textarea#redraw` (E-07).
- Counterevidence:
  the idle task interface and `ble/textarea#redraw` do let another program
  refresh the displayed prompt asynchronously at whole-region granularity.
  A slow segment must be computed outside the shell and polled nonblockingly;
  ble.sh provides no per-segment compute or repaint primitive.
- Clone path,
  revision,
  source range and adjacent excerpts:
  clone path in section "Shared evidence fields".
  - `src/edit.sh:2090-2133`:
    `ble/prompt/update` evaluates `internal_PRECMD`,
    `PRECMD` and `PROMPT_COMMAND` when the prompt version changes.
  - `src/edit.sh:2167-2212`:
    the update enumerates fixed prompt units only:
    `_ble_prompt_ps1`,
    `_ble_prompt_rps1`,
    `_ble_prompt_xterm_title`,
    `_ble_prompt_screen_title`,
    `_ble_prompt_term_status` and `_ble_prompt_status`.
  - `src/edit.sh:1726-1746`:
    `ble/prompt/.instantiate` expands the prompt string with
    `${ps@P}` or `process-prompt-string` and `eval expanded="$escaped"`.
  - `src/edit.sh:3719-3737`:
    `ble/textarea#render` calls `ble/prompt/update "check-dirty:$opts"`.
  - `src/edit.sh:3956-3959`:
    `ble/textarea#redraw` calls `ble/textarea#invalidate` and `ble/textarea#render`.
  - `src/edit.sh:3437-3444`:
    `ble/textarea#invalidate` sets `_ble_textarea_invalidated=1`,
    selecting the full-panel clear and redraw branch at `src/edit.sh:3864-3876`.
  - `src/edit.sh:11975-11986`:
    `ble-edit/bind/.tail` runs `ble/application/render`,
    then `ble/util/idle.do`,
    then `ble/textarea#adjust-for-bash-bind`.
  - `src/edit.sh:501-528`:
    `ble/application/render` runs `ble/prompt/update`,
    `ble/canvas/panel/render` and `ble/util/buffer.flush`
    when render mode is `panel`;
    `src/edit.sh:474` sets that mode.
  - `src/edit.sh:535`:
    `blehook idle_after_task!=ble/application/render`.
  - `src/util.sh:5366-5399`:
    drawing appends text to `_ble_util_buffer`;
    `ble/util/buffer.flush` writes the accumulated text to the TUI stderr fd.
  - `src/decode.sh:2523-2525`:
    `ble/util/idle/IS_IDLE` is defined as `! ble/decode/has-input`.
  - `src/edit.sh:12005-12027`:
    `ble-decode/EPILOGUE` skips drawing and idle work when input is already queued and no command is pending;
    otherwise it runs the tail path.
  Excerpts:
```text
# ble.sh src/edit.sh:3725-3737
  if ble/prompt/update "check-dirty:$opts"; then
    dirty=1
  elif ((_ble_edit_dirty_draw_beg>=0)); then
    dirty=1
  elif [[ $_ble_textarea_invalidated ]]; then
    dirty=1
  elif [[ $_ble_textarea_caret_state != "$caret_state" ]]; then
    dirty=1
  elif [[ $_ble_textarea_scroll != "$_ble_textarea_scroll_new" ]]; then
    dirty=1
  elif [[ :$opts: == *:leave:* || :$opts: == *:update:* ]]; then
    dirty=1
  fi
```
```text
# ble.sh src/edit.sh:3956-3959
function ble/textarea#redraw {
  ble/textarea#invalidate
  ble/textarea#render
}
```
```text
# ble.sh src/edit.sh:11975-11986
  function ble-edit/bind/.tail {
    ble/application/render
    ble/util/idle.do
    ble/textarea#adjust-for-bash-bind
    ble-edit/bind/stdout.off
  }
```
```text
# ble.sh src/util.sh:5378-5399
function ble/util/buffer.flush {
  IFS= builtin eval 'local text="${_ble_util_buffer[*]-}"'
  _ble_util_buffer=()
  [[ $text ]] || return 0
  ...
  ble/util/put "$text" >&"$_ble_util_fd_tui_stderr"
}
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed for source reads;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **limitation and H2 fail**.
  ble.sh computes prompt strings in fixed prompt regions,
  and its redraw path clears and repaints whole textarea panels or whole prompt units rather than independent segments.
  The result reaches the screen when `ble/util/buffer.flush` writes the buffer,
  normally after an idle-task hook calls `ble/application/render`.
  While the user types,
  idle tasks run after key processing only when no input
  is already queued (`ble-decode/EPILOGUE` and `ble/util/idle/IS_IDLE`).

### E-02 Independence of two prompt segments and one slow segment

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  two prompt segments inside one PS1 string are not independent in computation
  or display.
  A change to one value marks the whole prompt unit dirty,
  re-traces the whole prompt string and redraws the whole prompt escape string.
  Separate idle tasks exist,
  but the scheduler is one cooperative shell loop;
  a task that runs slow shell code blocks input and all other tasks.
  This directly decides owner requirement H2.
- Gate and status:
  hard-constraint evidence;
  outcome **fail** for H2.
- Primary URL,
  document section and access date:
  ble.sh source at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  `src/util.sh`,
  `src/edit.sh`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  Starship pull request 7708 runs left and right prompt streams as two
  idle tasks with separate processes and separate descriptors,
  stops each independently,
  and calls `ble/textarea#redraw` from each
  (E-07).
  That demonstrates two whole prompt regions (left and right) can be driven asynchronously by a cooperating program.
  It does not make two segments inside the left prompt independent,
  and every redraw call invalidates the entire textarea.
  `ble/prompt/unit:_ble_prompt_rps1/update` also adds
  `$_ble_prompt_ps1_data` as a dependency (`src/edit.sh:1901-1904`),
  so a left prompt change can recompute the right prompt.
- Source ranges and adjacent excerpts:
  - `src/util.sh:6617-6677`:
    `ble/util/idle.do` loops over `_ble_util_idle_task` and calls each due task with `ble/util/idle.do/.call-task`.
  - `src/util.sh:6693-6724`:
    `.call-task` runs the task with `builtin eval -- "$_ble_local_command"`
    and stores its resumed status;
    there is no preemption.
  - `src/util.sh:6805-6837`:
    `ble/util/idle.push` appends a task;
    `push-background` pushes at `-n 10000`.
  - `src/util.sh:6839-6846`:
    `ble/util/idle.cancel` removes tasks by exact command text.
  - `src/util.sh:6860-6864`:
    `ble/util/idle.sleep` suspends a task until a clock value.
  - `src/decode.sh:2479-2492` and `src/decode.sh:2523-2525`:
    idle means no unread input is pending.
  - `src/edit.sh:3820-3880`:
    partial rendering redraws prompt units whose dirty flag is set;
    the invalidated branch clears the whole panel and redraws right prompt,
    left prompt and control strings.
  - `src/edit.sh:3751-3758`:
    right prompt width is subtracted from the textarea columns when enabled.
  - `ble.pp:2853-2867`:
    attach initializes terminal,
    attaches,
    and renders the first prompt panel.
  Excerpts:
```text
# ble.sh src/util.sh:6693-6705
  function ble/util/idle.do/.call-task {
    local _ble_local_command=$1
    ...
    builtin eval -- "$_ble_local_command"; local ext=$?
    if ((ext==148)); then
      _ble_util_idle_task[_ble_idle_key]=R$_ble_util_idle_SEP$_ble_local_command
    elif [[ $ble_util_idle_status ]]; then
      _ble_util_idle_task[_ble_idle_key]=$ble_util_idle_status$_ble_util_idle_SEP$_ble_local_command
```
```text
# ble.sh src/edit.sh:1901-1904
function ble/prompt/unit:_ble_prompt_rps1/update {
  ble/prompt/unit/add-hash '$prompt_rps1'
  ble/prompt/unit/add-hash '$_ble_prompt_ps1_data'
```
```text
# ble.sh src/edit.sh:3820-3834
  # 2 表示内容
  local ret esc_line= esc_line_set=
  if [[ ! $_ble_textarea_invalidated ]]; then
    # 部分更新の場合
    ...
    # プロンプトに更新があれば表示
    [[ $rps1_enabled ]] && ble/textarea#render/.show-rprompt
    ble/textarea#render/.show-prompt
```
```text
# ble.sh src/edit.sh:3864-3871
  else
    # 全体更新
    ble/canvas/panel#clear.draw "$_ble_textarea_panel"
    _ble_prompt_rps1_shown=

    # プロンプト描画
    [[ $rps1_enabled ]] && ble/textarea#render/.show-rprompt force
    ble/textarea#render/.show-prompt force
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed for source reads;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **fail for H2**.
  Two segments inside PS1 share one prompt unit and one whole-string redraw.
  Idle tasks can run separate background computations cooperatively,
  but the shell task loop is sequential and can block;
  ble.sh does not prevent one segment's redraw from repainting another.

### E-03 Right prompt fit and whole-segment wrapping

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  asked what happens when the right-aligned part of a prompt line does not fit.
  `ble/prompt/unit:_ble_prompt_rps1/update` computes the right prompt width
  and sets the displayed escape and width to empty unless width is nonzero,
  `20+width < cols`,
  and the left prompt end plus ten columns plus width fits.
  If any condition fails,
  the entire right prompt is hidden,
  not wrapped or moved.
  Left prompt text is wrapped by `ble/canvas/trace` and `ble/textmap#update` at display columns,
  not at segment boundaries.
  This directly decides owner requirement H3.
- Gate and status:
  hard-constraint evidence;
  outcome **fail** for H3.
- Primary URL,
  document section and access date:
  ble.sh source at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  `src/edit.sh`,
  `src/canvas.sh`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  `ble/canvas/trace` supports `confine`,
  `truncate`,
  `ellipsis`,
  `relative`,
  `right`,
  `justify` and measure options,
  and the test suite covers right alignment,
  justify,
  clipping and `confine`
  (`lib/test-canvas.sh:337-410`,
  `lib/test-canvas.sh:473-604`).
  That is a general canvas alignment and clipping mechanism,
  not a prompt segment wrapper;
  no test mentions `prompt_rps1`,
  and the hide rule at `src/edit.sh:1910-1916` has no test.
- Source ranges and adjacent excerpts:
  - `src/edit.sh:1901-1917`:
    right prompt unit,
    trace options and fit test.
  - `src/edit.sh:3613-3627`:
    shown right prompt is erased by column erase across its recorded height.
  - `src/edit.sh:3751-3758`:
    right prompt width reduces textarea columns.
  - `src/canvas.sh:1345-1378`:
    `confine` and `truncate` stop output at `LINES` and `COLUMNS`;
    `right` and `justify` align fields within `cols`.
  - `ble/textmap#update` call at `src/edit.sh:3785-3790` uses `relative` when the right prompt is enabled.
  Excerpt:
```text
# ble.sh src/edit.sh:1901-1917
function ble/prompt/unit:_ble_prompt_rps1/update {
  ble/prompt/unit/add-hash '$prompt_rps1'
  ble/prompt/unit/add-hash '$_ble_prompt_ps1_data'
  local cols=${COLUMNS-80}
  local ps1x=${_ble_prompt_ps1_data[3]}
  local ps1y=${_ble_prompt_ps1_data[4]}
  local prompt_rows=$((ps1y+1)) prompt_cols=$cols
  ble/prompt/unit:{section}/update _ble_prompt_rps1 "$prompt_rps1" confine:relative:right:measure-gbox || return 1

  local esc=${_ble_prompt_rps1_data[8]} width=
  if [[ $esc ]]; then
    ((width=_ble_prompt_rps1_gbox[2]-_ble_prompt_rps1_gbox[0]))
    ((width&&20+width<cols&&ps1x+10+width<cols)) || esc= width=
  fi
  _ble_prompt_rps1_data[10]=$esc
  _ble_prompt_rps1_data[11]=$width
  return 0
}
```
- Command and environment:
  `rg -n` and `nl -ba` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **fail for H3**.
  A right prompt that does not fit disappears whole;
  ble.sh has no prompt segment object to wrap or move as a unit,
  and its prompt string rendering wraps at columns.

### E-04 Running a shell function before a typed line is accepted

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  the repository's `before-enter` runs a shell function through readline `bind -x` before a typed line is accepted,
  warns or rewrites the line,
  and can refuse to run it.
  This asks what ble.sh offers for the same point,
  and whether the function can replace or refuse the line.
  Whether `before-enter` must keep working is an owner preference,
  not a constraint;
  it has not been asked
  (`doc/handover/bash-prompt-to-replace-starship.md:32`,
  `doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md`,
  sections "The hooks" and "Other ways to submit a line").
- Gate and status:
  targeted source evidence for integration fit;
  the preference is unresolved and is not a constraint or gate failure.
- Primary URL,
  document section and access date:
  ble.sh source at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  `src/edit.sh`,
  `lib/keymap.emacs.sh`,
  `lib/keymap.vi.sh`,
  `README.md`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  `ble-bind -f` can bind a user-defined `ble/widget/NAME` shell function
  (`README.md:795-808`);
  `ble-bind -x` runs a function written for bash `bind -x` and passes `READLINE_LINE`,
  `READLINE_POINT`,
  `READLINE_MARK` and `READLINE_ARGUMENT`
  (`src/edit.sh:12095-12125`).
  A custom widget can inspect `_ble_edit_str`,
  call `ble-edit/content/reset-and-check-dirty` to replace the line,
  then call `ble/widget/accept-line`;
  returning without accepting keeps the line;
  `ble/widget/discard-line` clears it without execution.
  There is no shipped before-accept rewrite or refuse hook.
  `blehook exec_register` runs after the line is registered for execution,
  `PREEXEC` runs in the execution prologue,
  and neither is documented as a veto point.
  Accept keys differ by keymap:
  emacs and vi insert bind `C-j`,
  `C-RET`,
  `C-m`,
  `RET`;
  vi normal mode binds `C-j` and `C-RET` to `accept-line` and
  `C-m`/`RET` to `accept-single-line-or vi-command/forward-first-non-space`.
  `edit-and-execute-command` registers the edited command directly.
- Source ranges and adjacent excerpts:
  - `src/edit.sh:12095-12125`:
    `ble/widget/.EDIT_COMMAND` exports `READLINE_LINE`,
    runs the command under command layout,
    and applies a changed `READLINE_LINE` back to the edit string.
  - `src/edit.sh:8134-8258`:
    default accept-line expands history and abbreviations,
    calls `ble-edit/exec/register "$command"`,
    then `ble/history/add`.
  - `src/edit.sh:8032-8039`:
    `ble/widget/discard-line` renders leave,
    starts a new line and reverts edits.
  - `src/edit.sh:6693-6704`:
    `ble-edit/exec/register` pushes the command line and invokes `blehook exec_register`;
    the hook return value is not checked.
  - `src/edit.sh:7674-7677`:
    `PREEXEC` hook is invoked in the execution prologue.
  - `lib/keymap.emacs.sh:225-230` and `lib/keymap.vi.sh:6404-6409`,
    `lib/keymap.vi.sh:8373-8376`:
    accept-line key bindings by keymap.
  - `src/edit.sh:8387-8391`:
    `edit-and-execute-command.impl` calls `ble-edit/exec/register` directly.
  Excerpt:
```text
# ble.sh src/edit.sh:12095-12125
function ble/widget/.EDIT_COMMAND {
  local command=$1
  local -x READLINE_LINE=$_ble_edit_str
  local -x READLINE_POINT=$_ble_edit_ind
  local -x READLINE_MARK=$_ble_edit_mark
  [[ $_ble_edit_arg ]] &&
    local -x READLINE_ARGUMENT=$_ble_edit_arg
  ...
  builtin eval -- "$command"; local ext=$?
  ...
  [[ $READLINE_LINE != "$_ble_edit_str" ]] &&
    ble-edit/content/reset-and-check-dirty "$READLINE_LINE"
  ((_ble_edit_ind=READLINE_POINT))
  ((_ble_edit_mark=READLINE_MARK))
```
```text
# ble.sh src/edit.sh:8243-8253
  ble/textarea#render leave

  # 実行を登録
  ble-edit/exec/register "$command"

  # 編集文字列を履歴に追加
  ble/history/add "$command"

  local show_expanded
  [[ $command != "$_ble_edit_str" ]] && show_expanded=1
  ble/widget/.newline # #D1800 register
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  ble.sh provides shell-function binding points before acceptance:
  a custom `ble/widget/NAME` function bound with `ble-bind -f`,
  and a `bind -x`-style edit function bound with `ble-bind -x`.
  A custom widget can replace the edit string and choose whether to accept or keep the line;
  there is no built-in rewrite/refuse hook,
  and all accept entry points and keymaps must be covered.
  The `before-enter` preference remains unresolved.

### E-05 Prompt segments versus prompt regions and means

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  whether ble.sh knows prompt segments or only offers means for another program to repaint parts of a prompt.
  It knows fixed prompt regions:
  left prompt `PS1`,
  right prompt `prompt_rps1`,
  xterm title,
  screen title,
  terminal status and status line.
  It has no array or registry of prompt segments inside a line.
  Its bundle demonstrates composing status-line sections with internal prompt units in `lib/vim-airline.sh`,
  but that interface is not documented in `README.md` or `blerc.template`.
  What it offers is prompt hooks,
  custom backslash expansions,
  idle tasks,
  `ble/textarea#redraw`,
  and a hash-based unit cache for the fixed prompt regions.
- Gate and status:
  targeted source evidence for category fit and H2.
- Primary URL,
  document section and access date:
  ble.sh source at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  `README.md`,
  `blerc.template`,
  `src/edit.sh`,
  `src/def.sh`,
  `lib/vim-airline.sh`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  `README.md:180-182` states that ble.sh provides a fundamental infra- structure,
  not specific prompt settings.
  `blerc.template:191-199` documents `prompt_rps1` and its transient options.
  No `README.md` or `blerc.template` hit names `ble/prompt/unit`.
  `/` `ble/prompt/backslash:*` is used by bundled vim-airline for mode and git
  status tokens (`lib/vim-airline.sh:284-305`).
  Starship pull request 7708 defines `ble/prompt/backslash:starship`,
  adds the hash of `$STARSHIP_PROMPT`,
  and calls `ble/prompt/process-prompt-string` (E-07).
- Source ranges and adjacent excerpts:
  - `src/def.sh:59-71`:
    hook names include `PRECMD`,
    `PREEXEC`,
    `POSTEXEC`,
    `ADDHISTORY`,
    `exec_register`,
    `exec_end` and `textarea_render_defer`.
  - `src/edit.sh:1265-1268`:
    prompt processing calls `ble/prompt/backslash:"$c"` when defined.
  - `src/edit.sh:2167-2212`:
    fixed prompt units updated by `ble/prompt/update`.
  - `src/edit.sh:1076-1112`:
    unit update checks stored hash refs and calls the unit's update function only when its dependencies changed.
  - `lib/vim-airline.sh:299-316`:
    section units are defined as `ble/prompt/unit:{vim-airline-section}/update`
    and instantiated by bundled vim-airline code.
  - `README.md:795-808`:
    user-defined widgets and `ble-bind -f`.
  Excerpt:
```text
# ble.sh src/edit.sh:2167-2212
  ble/prompt/unit#update _ble_prompt_ps1 && dirty=1
  ...
    [[ $prompt_rps1 || ${_ble_prompt_rps1_data[10]} ]] &&
      ble/prompt/unit#update _ble_prompt_rps1 && dirty=1
  ...
  [[ $bleopt_prompt_status_line || ${_ble_prompt_status_data[10]} ]] &&
    ble/prompt/unit#update _ble_prompt_status && dirty=1
```
```text
# ble.sh README.md:180-182
Note: ble.sh does not provide specific settings of the prompt, aliases, functions, etc.
ble.sh provides a more fundamental infrastructure so that users can set up their own prompt, aliases, functions, etc.
Of course ble.sh can be used in combination with other Bash configurations such as [`bash-it`]...
```
- Command and environment:
  `rg -n` source searches in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  ble.sh knows whole prompt regions,
  not prompt segments.
  Other programs can supply segment text through PS1 tokens or variables and can ask ble.sh to repaint whole regions;
  segment decomposition,
  scheduling,
  layout and whole-segment wrapping remain outside ble.sh.

### E-06 Terminal features needed and OdyTTY source check

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  what terminal features ble.sh needs on Linux x86-64,
  Bash 5.3.20 and OdyTTY 0.17.5.
- Gate and status:
  targeted source evidence for H5 and platform/terminal screening gate.
  Outcome:
  pass by source;
  unverified by run.
- Primary URL,
  document section and access date:
  ble.sh source at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  `README.md`,
  `ble.pp`,
  `src/util.sh`,
  `src/decode.sh`,
  `lib/init-term.sh`,
  `blerc.template`;
  OdyTTY clone at tag `v0.17.5`,
  commit `a12b66dfdc97e2789677c973ce19e1289af6c696`;
  accessed 2026-12-20.
- Required features found in ble.sh source:
  GNU bash 3.0 or newer (4.0 or newer recommended),
  an interactive shell with emacs or vi editing mode,
  a TTY,
  UTF-8 for non-ASCII,
  and POSIX utilities including `stty` and a terminfo `tput`.
  The line editor uses raw-ish tty settings (`stty -ixon -echo -nl -icrnl -icanon`),
  cursor movement and erase capabilities,
  SGR colors and attributes,
  scrolled panels and insert/delete line,
  cursor show/hide,
  and optional alternate screen terms from terminfo.
  It sends a DA2 request `ESC [ > c` at attach,
  runs a DECSTBM test with CPR requests `ESC [ 6 n`,
  enables bracketed paste mode 2004 by default,
  negotiates modifyOtherKeys or the Kitty keyboard protocol for modified keys,
  and optionally uses synchronized output mode 2026 when the detected terminal type is in its known list.
  Palette support is terminfo-based;
  256-color and truecolor are configurable.
- Corroboration from OdyTTY v0.17.5 source:
  `docs/install.md:1186-1192` says OdyTTY runs child shells with `TERM=xterm-256color` and `COLORTERM=truecolor`.
  `src/core/screen/ops.rs:1169-1189` answers DA1 with `ESC [ ? 62;4;6;22;28 c` and DA2 with `ESC [ > 65 ; 1 ; 0 c`.
  `src/core/screen/ops.rs:1196-1224` answers DSR `5n` and `6n` with `ESC [ 0 n` and `ESC [ row ; col R`.
  `src/core/screen/ops.rs:1402-1422` implements DECSTBM with an invalid-region no-op.
  `docs/features.md:173-181` lists scroll regions,
  bracketed paste,
  alternate screen,
  synchronized output 2026,
  and keyboard protocols;
  `docs/features.md:215-220` documents modifyOtherKeys and Kitty keyboard.
- Counterevidence and limits:
  no OdyTTY run was made;
  ble.sh's DA2 parser does not recognize OdyTTY's `65;1;0` reply and stores `unknown:-` (`src/util.sh:7738-7875`),
  so terminal-specific options such as synchronized output remain off;
  ble.sh's fallback still uses terminfo and ANSI defaults.
  OdyTTY is GPL-3.0-only,
  unrelated to candidate license.
- Source ranges and adjacent excerpts:
  - `README.md:11-17`:
    pure bash line editor replacing GNU readline;
    Bash 3.0+,
    UTF-8 for non-ASCII,
    BSD license.
  - `README.md:210-240`:
    limitations,
    prompt hook layout assumption,
    overridden builtins,
    shell and terminal setting split.
  - `ble.pp:226-230`:
    rejects Bash older than 3.0.
  - `ble.pp:830-848`:
    rejects `--noediting` and restricted shells.
  - `ble.pp:1285-1308`:
    required POSIX command list.
  - `lib/init-term.sh:9-35` and `lib/init-term.sh:60-190`:
    `tput` capability queries and ANSI fallbacks.
  - `src/util.sh:7404-7433`:
    `stty` enter and leave modes.
  - `src/util.sh:7717-7734`:
    DA2 request.
  - `src/util.sh:7994-8021`:
    DECSTBM probe with CPR hooks.
  - `src/util.sh:8024-8050`:
    CPR request and notify.
  - `src/util.sh:7654-7693`:
    bracketed paste enter and leave.
  - `src/util.sh:7700-7712`:
    synchronized update auto resolution.
  - `src/util.sh:8061-8170`:
    modifyOtherKeys and Kitty keyboard selection.
  - `blerc.template:469-513`:
    Unicode width and emoji options.
  Excerpt:
```text
# ble.sh src/util.sh:7717-7734
function ble/term/DA2/request {
  case $TERM in
  (linux)
    _ble_term_TERM=linux:- ;;
  (st|st-*)
    _ble_term_TERM=st:- ;;
  (*)
    ble/util/buffer $'\e[>c' # DA2 要求 (ble/decode/csi/.decode で受信)
  esac
}
```
```text
# ble.sh src/util.sh:7404-7411
function ble/term/stty/initialize {
  if [[ $bleopt_term_stty_restore ]]; then
    [[ $_ble_term_stty_save ]] ||
      ble/util/assign _ble_term_stty_save 'ble/bin/stty -g'
  fi
  ble/bin/stty -ixon -echo -nl -icrnl -icanon \
               "${_ble_term_stty_flags_enter[@]}"
  _ble_term_stty_state=1
}
```
```text
# OdyTTY v0.17.5 src/core/screen/ops.rs:1169-1189
    /// DA1 (`CSI c`) and DA2 (`CSI > c`). ...
    pub(super) fn device_attributes(&mut self, params: &Params, intermediates: &[u8]) {
        if intermediates.is_empty() && param_or(params, 0, 0) == 0 {
            self.host_output.extend_from_slice(ODYTTY_DA1_REPLY);
        } else if intermediates == b">" && param_or(params, 0, 0) == 0 {
            self.host_output.extend_from_slice(
                format!(
                    "\x1b[>{};{};{}c",
                    ODYTTY_DA2_TERMINAL_TYPE, ODYTTY_DA2_VERSION, ODYTTY_DA2_ROM
                )
                .as_bytes(),
            );
        }
    }
```
- Command and environment:
  `rg -n`,
  `nl -ba`,
  `sed` in the two clones,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate or OdyTTY code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  terminal features are identifiable from source and OdyTTY v0.17.5 answers the required queries in its source,
  but no runtime compatibility check ran;
  ble.sh sees OdyTTY as an unknown terminal type because of its DA2 reply,
  while continuing with generic terminfo behavior.

### E-07 Starship pull request 7708 and brief readings checked

- Candidate and exact version:
  Starship pull request 7708 (closed,
  unmerged),
  head commit `5f17843607664ed5c393a3caecc419cdfe003b92`,
  file `src/init/starship.bash`.
- Claim and decision relevance:
  the brief's reading quotes the pull request and lists ble.sh calls.
  This corroborates one external integration's use of ble.sh's idle tasks,
  custom backslash function,
  right prompt option and redraw call.
- Gate and status:
  independent corroboration and counterevidence for E-01,
  E-02 and E-05;
  not a candidate gate.
- Primary URL,
  document section and access date:
  `https://github.com/starship/starship/pull/7708`,
  pull request body and files,
  head file
  `https://github.com/starship/starship/blob/5f17843607664ed5c393a3caecc419cdfe003b92/src/init/starship.bash`,
  accessed 2026-12-20.
- Verified claims from the brief:
  - The pull request body says:
    "Bash streaming requires ble.sh 4.0 or later.
    Without ble.sh,
    Starship renders the completed prompt synchronously."
  - The file defines `ble/prompt/backslash:starship` at lines 34 to 36,
    calling `ble/prompt/unit/add-hash '$STARSHIP_PROMPT'` and `ble/prompt/process-prompt-string "$STARSHIP_PROMPT"`.
  - It sets `bleopt prompt_rps1=` at line 60.
  - It calls `ble/util/idle.cancel` at lines 74 and 89,
    `ble/util/idle.sleep 51` at lines 141 and 166,
    `ble/util/idle.push` at lines 186 and 206,
    and `ble/textarea#redraw` at lines 106,
    115,
    128 and 153.
  - It gates the integration on `[[ ${BLE_VERSION-} && _ble_version -ge 400 ]]` at lines 288 to 292,
    hooks `PREEXEC` and `PRECMD`,
    and reads two separate descriptor streams with nonblocking `read -t 0` at lines 120 and 145.
  - The brief's statement that `ble/util/idle.push` is defined at
    `src/util.sh` near line 6805 in commit `1529427` is correct:
    the function starts at `src/util.sh:6805`.
- Counterevidence and limit:
  `_ble_version` encodes major,
  minor and patch as `major*10000+minor*100+patch` (`ble.pp:1178`),
  so `_ble_version -ge 400` accepts 0.4.0 and newer,
  not 4.0.0 and newer as the body's "4.0" wording could suggest.
  The pull request is closed and unmerged;
  it is integration precedent,
  not a ble.sh feature.
  The integration uses two whole regions (left prompt and right prompt),
  not independent prompt segments inside one prompt line.
- Excerpts:
```text
# Starship PR 7708 src/init/starship.bash:34-36
function ble/prompt/backslash:starship {
    ble/prompt/unit/add-hash '$STARSHIP_PROMPT'
    ble/prompt/process-prompt-string "$STARSHIP_PROMPT"
}
```
```text
# Starship PR 7708 src/init/starship.bash:120-142
    if read -t 0 -u "$STARSHIP_STREAM_DESCRIPTOR"; then
        if ! starship_ble_read_frame "$STARSHIP_STREAM_DESCRIPTOR"; then
            starship_ble_stream_end
            return
        else
            case ${STARSHIP_FRAME[0]} in
                PATCH)
                    starship_ble_set_prompt "${STARSHIP_FRAME[1]}"
                    ble/textarea#redraw
                    ;;
                COMPLETE)
                    STARSHIP_TIMINGS=${STARSHIP_FRAME[1]}
                    STARSHIP_STREAM_COMPLETE=1
                    ;;
            esac
        fi
    elif ! kill -0 "$STARSHIP_STREAM_PROCESS" 2>/dev/null; then
        starship_ble_stream_end
        return
    fi

    ble/util/idle.sleep 51
}
```
```text
# Starship PR 7708 src/init/starship.bash:288-292
if [[ ${BLE_VERSION-} && _ble_version -ge 400 ]]; then
    STARSHIP_BLE_ENABLED=1
    blehook PREEXEC!='starship_preexec "$_"'
    blehook PRECMD!='starship_precmd'
```
- Command and environment:
  `gh api repos/starship/starship/pulls/7708 ...`,
  `gh api repos/starship/starship/contents/src/init/starship.bash?ref=...`,
  and `rg -n` on the fetched file,
  from `~/Monochromatic` and the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  the brief's reading checks out.
  The integration confirms the availability of idle tasks,
  custom prompt backslash functions,
  `prompt_rps1`,
  and whole textarea redraw;
  it also shows an external program must own streaming,
  process polling,
  segment formatting and full redraws.

## Readings from the Flyline-only vet run checked

The Flyline-only vet run left notes on ble.sh and GitHub JSON records.
They were checked against the ble.sh source,
Starship source and GitHub API.
This section records what was accepted and what was rejected or corrected.

- Accepted from the notes:
  - clone commit,
    default branch,
    working version,
    releases and repository metadata;
  - the prompt expansion path,
    synchronous prompt units,
    absence of a per-segment async prompt API,
    right prompt hide rule,
    `ble-bind` widget and edit-function interfaces,
    and terminal feature list;
  - search totals 87 issues and 13 pull requests in the stated window;
  - the ten issue and ten pull request numbers and their metadata;
  - 51 maintainer commits of 56 in the last 12 months;
  - no fuzzing or mutation harness and no CI coverage configuration.
- Verified Starship pull request 7772 claims:
  - head commit `15c10e1c912ec8755e7618d3ff45eb7d9fc4049e` is correct;
  - `src/init/starship.bash:111-114` has the `_ble_version -ge 400` check,
    `PREEXEC` and `PRECMD` hooks,
    and the Bash 4.2 check;
  - lines 168 to 227 define `ble/prompt/backslash:starship`,
    `bleopt prompt_rps1`,
    `ble/util/idle.cancel`,
    `ble/util/idle.wait-condition`,
    `ble/application/render`,
    and `ble/util/idle.push -C`;
  - this is pull request 7772,
    not pull request 7708;
    both integrate with ble.sh,
    but they use different redraw and idle calls.
- Rejected:
  issue 748 has 3 maintainer comments,
  not 5.
  The saved comments record 7 comments total:
  `akinomyoga` 3,
  `Dominiquini` 1,
  `ArthurAsenheimer` 1,
  `gabbsmo` 1 and `programmersd21` 1.
  Command:
  `gh api repos/akinomyoga/ble.sh/issues/748/comments?per_page=100`,
  exit 0.
- Rejected:
  in the top-10 issue sample,
  the maintainer's manual actions are one label on 358,
  one label and one unlabel on 736,
  and one close on 747.
  The mention and subscription events on 740 are automatic timeline events,
  not manual actions;
  issues 749 and 739 were closed by their reporters.
- Rejected:
  in the top-10 pull request sample,
  6 of 10 were merged or closed by the maintainer,
  not 5.
  Merged by the maintainer:
  699,
  722,
  725 and 727.
  Closed unmerged by the maintainer:
  712 and 742.
  Pull request 723 was closed by author `dfherr` to combine with 721;
  pull requests 737,
  721 and 724 remain open.
- Rejected as an absolute claim:
  no release checksum exists.
  The rolling `nightly` release has GitHub API asset digests,
  including `sha256:d80197ac0733872d1795134df8cd252d07f49813996312da0e40827e9abc451c`
  for `ble-nightly-20261031+1529427.tar.xz`.
  The stable `v0.4.0-devel3` assets have null digest values,
  and neither release body nor workflow publishes a checksum asset.
- Rejected:
  the `contrib` submodule is optional for the build.
  `GNUmakefile:224-228` includes `contrib/contrib.mk` and runs
  `git submodule update --init --recursive` when it is absent;
  `ble.pp:2601` includes `contrib/integration/bash-preexec-def`.
  It is optional only as user-loaded integrations after the core is built.
- Rejected as an absolute claim:
  C/C++ compilation happens only when updating Unicode tables by hand.
  The normal path needs no C/C++ compiler when checked-in tables are current,
  but `GNUmakefile:83-90` defines make rules that can run
  `make -C make canvas.c2w.wcwidth.exe` and `make/canvas.c2w.generate-table.sh`
  if a table prerequisite appears newer.
- Rejected:
  the other run's source line counts.
  Measured in the clone:
  72,235 lines in 30 files for `ble.pp`,
  9 hand-written `src/*.sh` files
  and 20 non-test `lib/*.sh` files,
  excluding 4 generated tables;
  73,015 lines in 34 files including the 4 generated tables;
  68,666 lines in 29 files when all `src/canvas*.sh` files are excluded.
  The other notes' 72,584 lines in 33 files and 68,235 lines in 28 files do not match any of those measured sets,
  and the two saved measurement notes disagree with each other.
- Rejected:
  the other run's test count omits `lib/core-test.sh` from its line
  and file total while naming the file.
  `lib/core-test.sh` plus the 10 `lib/test-*.sh` files total 11 files and 5,362 lines;
  the 10 `lib/test-*.sh` files alone total 5,120 lines.
- Corrected:
  README lines 15 to 16 state the POSIX utility and UTF-8 requirements,
  not the Bash version;
  the Bash 3.0 and 4.0 text is at `README.md:13-14`.
- Qualified:
  mouse decoding exists at `src/decode.sh:942-985` and mouse keycodes at `lib/init-cmap.sh:187-190`,
  and mouse moves are processed only when a widget is registered (`src/decode.sh:2105-2112`);
  no default mouse widget or mouse mode enable was found.
- Source citations for the rejections:
  `ble.pp:2601`,
  `GNUmakefile:83-90`,
  `GNUmakefile:224-228`,
  `README.md:13-16`,
  `src/decode.sh:942-985`,
  `src/decode.sh:2105-2112`,
  `lib/init-cmap.sh:187-190`,
  and GitHub API issue and pull request records.
  Command context is the shared evidence fields plus the GitHub commands named in E-10,
  E-12 and E-07.
- No score is assigned to these checks;
  they are evidence corrections only.

### E-08 License and terms

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  whether the candidate license and terms fit the owner's use and H4.
- Gate and status:
  open-source gate,
  license and terms;
  outcome **pass** with mixed-license and missing-header notes.
- Primary URL,
  document section and access date:
  ble.sh repository `LICENSE.md`,
  `GNUmakefile`,
  `make/`,
  `lib/init-msleep.c`,
  `lib/init-msys1-helper.c`,
  `make/mwg_pp.awk`,
  accessed 2026-12-20.
- Source findings:
  - `LICENSE.md:1-13` is the BSD 3-clause license with copyright 2013,
    2015-2023 K.
    Murase.
  - `README.md:17` states the 3-clause BSD license.
  - Runtime shell source carries no per-file license headers;
    the repository-level license is BSD-3-Clause.
  - `make/canvas.c2w.wcwidth-musl.cpp:7-31` includes the MIT license text
    for musl-derived code.
  - `make/canvas.c2w.wcwidth-konsole-u15.cpp:1-7` is `SPDX-License-Identifier: GPL-2.0-or-later`,
    copied from KDE Konsole.
  - `make/mwg_pp.awk` has no license header;
    `make/README.md:6-7` says its source repository is `https://github.com/akinomyoga/mwg_pp`.
  - `lib/init-msleep.c` and `lib/init-msys1-helper.c` have no license header.
  - `src/util.sh:5006-5012` says the compiled sleep builtin path cannot be enabled because of a license problem.
  - `GNUmakefile:163-165` comments out `lib/init-msleep.sh` from `outfiles`.
  - `make/GNUmakefile:6-8` builds a C++ table generator from the three width sources when `make -C make` is invoked.
  - The `contrib` submodule is pinned at `d2109203480a7dfe1dead5f5f8f9f15a9146c90d`;
    its `LICENSE` at that commit is BSD-3-Clause.
- Corroboration and counterevidence:
  repository metadata returns `BSD-3-Clause`.
  The GPL-2.0-or-later and MIT files are table-generation inputs,
  not linked into `out/ble.sh`;
  the C helpers are for Cygwin/MSYS paths and the msleep builtin is disabled in the build file.
  The repository is not a single-license aggregate if these files are redistributed,
  and the two C files lack any stated license.
- Excerpt:
```text
# ble.sh LICENSE.md:1-4
Copyright (c) 2013, 2015-2023, K. Murase @akinomyoga <myoga.murase@gmail.com>,
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:
```
- Command and environment:
  `nl -ba`,
  `sed`,
  `rg -n` source reads in the clone,
  and `gh api repos/akinomyoga/blesh-contrib/contents/LICENSE?ref=d2109203...`,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  runtime source is BSD-3-Clause and compatible for local use.
  Development-only generator files have MIT and GPL-2.0-or-later terms,
  and two C helper files lack a license header.
  No license block prevents use;
  redistribution needs review of those files and the `contrib` submodule.

### E-09 Dependency surface and same-author components

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  dependency surface,
  transitive dependencies,
  same-author packages,
  generated files and downloaded or native artifacts.
- Gate and status:
  open-source dependency-surface gate;
  outcome **pass** with recorded optional components and one un-cloned submodule.
- Primary URL,
  document section and access date:
  ble.sh `bled.pp` required command list,
  `README.md`,
  `.gitmodules`,
  `make/README.md`,
  `GNUmakefile`,
  `src/util.sh`,
  accessed 2026-12-20.
- Source findings:
  - Runtime requires Bash 3.0 or newer (4.0 or newer recommended),
    UTF-8 for non-ASCII,
    and POSIX utilities.
    `ble.pp:1285` lists:
    `sed date rm mkdir mkfifo sleep stty tty sort awk chmod grep cat wc mv sh od cp ps`.
  - `lib/init-term.sh:9-35` calls `tput` and falls back to ANSI sequences.
  - Optional bash loadable builtins:
    `src/util.sh:3361-3388` searches `BASH_LOADABLES_PATH`,
    bash lib directories
    and `/usr/lib{,64}/bash` for `enable -f`;
    `fdflags` is probed at `src/util.sh:3799`;
    `sleep` is probed at `src/util.sh:4877`.
    These binaries come from bash,
    not from ble.sh.
  - Build requires `git`,
    GNU make and gawk (`README.md:31-48`,
    `GNUmakefile:7-33`).
    `GNUmakefile:50-51` reads commit id and branch with `git`.
    The preprocessor is `make/mwg_pp.awk` (`GNUmakefile:33`).
  - `GNUmakefile:224-228` includes `contrib/contrib.mk` and has a rule that
    runs `git submodule update --init --recursive`.
    `.gitmodules` names `contrib` at `../blesh-contrib`.
    The pinned gitlink is `d2109203480a7dfe1dead5f5f8f9f15a9146c90d`.
    `ble.pp:2601` includes `contrib/integration/bash-preexec-def`,
    expanded with `.sh` by the include template at `ble.pp:55-80`.
    At the pinned commit that file is 713 bytes and exists under `integration/bash-preexec-def.sh`.
  - Same-author components:
    `make/mwg_pp.awk` from `akinomyoga/mwg_pp` (`make/README.md:6-7`);
    the `contrib` submodule `akinomyoga/blesh-contrib`,
    also BSD-3-Clause at repository metadata.
  - Generated files:
    `src/canvas.c2w.sh`,
    `src/canvas.emoji.sh`,
    `src/canvas.GraphemeClusterBreak.sh` and `src/canvas.c2w.musl.sh`
    are committed shell data tables generated by `make/canvas.c2w.generate-table.sh`
    (`GNUmakefile:81-90`,
    `make/README.md:39-61`).
  - Downloaded artifacts:
    the normal source path needs no download beyond cloning the repository and submodule.
    `ble-update` can download the nightly tarball with `wget` or `curl`
    (`ble.pp:2282-2365`) or run `git pull` and `make` (`ble.pp:2447-2454`);
    update runs only when the user or a user script invokes it.
  - Network in runtime:
    no network call appears in the prompt or line editing path;
    `git clone`,
    `git pull`,
    `curl`,
    `wget` appear in update code.
- Corroboration and counterevidence:
  `contrib` was not fetched by the non-recursive clone,
  so its full source surface was not inspected;
  its license,
  pinned commit,
  build include and one file were read via GitHub.
  The `make` target on an unprepared clone would run `git submodule update --init --recursive`,
  a network subprocess.
  `make` also may rebuild a generated table through a C++ compiler if the
  checked-in table's timestamp is older than its `make/*.cpp` prerequisites
  (`GNUmakefile:85-89`).
- Excerpt:
```text
# ble.sh ble.pp:1285
_ble_init_posix_command_list=(sed date rm mkdir mkfifo sleep stty tty sort awk chmod grep cat wc mv sh od cp ps)
```
```text
# ble.sh .gitmodules
[submodule "contrib"]
	path = contrib
	url = ../blesh-contrib
```
```text
# ble.sh GNUmakefile:224-228
.PHONY: update-contrib
update-contrib contrib/contrib.mk:
	git submodule update --init --recursive

include contrib/contrib.mk
```
- Command and environment:
  `rg -n`,
  `nl -ba`,
  `sed`,
  `git ls-tree HEAD contrib`,
  and `gh api repos/akinomyoga/blesh-contrib/...`,
  from `~/Monochromatic` and the clones,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  dependency surface is small in languages and large in shell integration:
  bash,
  POSIX utilities,
  tput,
  optional bash loadable builtins,
  gawk,
  GNU make and git for build,
  and a pinned same-author submodule.
  No package manager manifest or npm transitive tree exists.
  The `contrib` submodule and optional C compiler path are the audit limits.

### E-10 Build provenance and prebuilt artifacts

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  tree `be1d5f7f4e8185df88ad4ac442415aedc2c911ae`.
- Claim and decision relevance:
  whether build provenance is known and whether prebuilt artifacts map to source with checksum and release workflow.
- Gate and status:
  open-source provenance and native/prebuilt gates;
  outcome **pass** with the old stable asset digest limit.
- Primary URL,
  document section and access date:
  `https://github.com/akinomyoga/ble.sh`,
  releases and workflows,
  accessed 2026-12-20.
- Findings:
  - Clone origin:
    `gh repo clone akinomyoga/ble.sh <folder> -- --depth 1`.
  - `GNUmakefile:45` sets `FULLVER := 0.4.0-devel4`;
    `ble.pp:105-109` builds the version from `FULLVER` and the git commit id.
    `GNUmakefile:48-58` requires a `.git` directory for the commit id.
  - `make` runs the gawk preprocessor `make/mwg_pp.awk` on `ble.pp`
    and copies or preprocesses source files into `out/`
    (`GNUmakefile:62-165`).
  - The preprocessor executes `#%$` commands through its AWK pipe:
    `bash ./make_command.sh hash lib/init-cmap.sh`,
    `bash ./make_command.sh hash lib/init-bind.sh`,
    `sed ... | awk ...` (`src/decode.sh:2848`,
    `src/decode.sh:3109`,
    `lib/init-cmap.sh:504`,
    `lib/init-bind.sh:207`,
    `lib/core-syntax.sh:891-895`).
    `make_command.sh hash` tries `git hash-object`,
    `openssl`,
    `sha1sum`,
    `sha1` and `cksum` (`make_command.sh:34-94`).
  - Workflow `.github/workflows/test.yml` runs on pull requests:
    matrix `ubuntu-latest`,
    `macos-latest`,
    `windows-latest`,
    checkout action v6 with recursive submodules,
    `make`,
    then `make check`.
    Its macOS gawk install step tests `runner.os == 'macOs'`,
    which does not match GitHub's `macOS` runner name;
    whether gawk is preinstalled on that runner was not measured.
  - Workflow `.github/workflows/build.yml` runs on pushes to `master`:
    builds with `FULLVER=0.4.0-nightly`,
    names the package `nightly-<date>+<short commit>`,
    runs `make check`,
    packages `.tar.xz`,
    and publishes it to the prerelease tag `nightly` with `softprops/action-gh-release@v2`.
  - Release listing:
    newest non-prerelease `v0.4.0-devel3` was published 2023-04-03T14:21:06Z;
    its two assets have no digest in GitHub's API.
    The rolling `nightly` prerelease was updated 2026-10-31T08:32:10Z and has `ble-nightly-20261031+1529427.tar.xz`,
    size 584372 bytes,
    digest `sha256:d80197ac0733872d1795134df8cd252d07f49813996312da0e40827e9abc451c`,
    and `ble-nightly.tar.xz`,
    size 584388 bytes,
    digest `sha256:2462ad9fa4efdbf25cc96a6fb0ce5a91eb30baf69e3e8d09399f2bb6e68ea8c5`.
  - Source tree contains no compiled binary;
    C++ width generators are under `make/`,
    and C helpers compile only on Cygwin/MSYS1 paths or the disabled msleep path.
  - `ble.pp:2282-2365` and `ble.pp:2447-2454` show update-time download and git paths,
    not build-time network dependencies for a prepared clone.
- Counterevidence:
  the clone command given in the task is not recursive,
  so `contrib` is empty in the clone and a bare `make` would hit the submodule rule and network;
  the stable release is old and lacks asset digests;
  the nightly tag's assets are replaced over time,
  though the dated filename pins a commit.
- Excerpt:
```text
# ble.sh .github/workflows/test.yml:8-25
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
      fail-fast: false
    runs-on: ${{ matrix.os }}
    steps:
      - name: Check out
        uses: actions/checkout@v6
        with:
          submodules: recursive
      - name: Install dependencies
        if: runner.os == 'macOs'
        run: brew install gawk
      - name: Build
        run: make
      - name: Test
        run: make check
```
- Command and environment:
  `gh release list`,
  `gh api repos/akinomyoga/ble.sh/releases`,
  `gh api repos/akinomyoga/ble.sh/releases/tags/nightly`,
  `gh api .../releases/tags/v0.4.0-devel3`,
  `gh api repos/akinomyoga/ble.sh/commits/master`,
  `sed`,
  `rg -n`,
  `nl -ba`,
  `wc -l`,
  from `~/Monochromatic` and the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no build or release artifact was downloaded or executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  source-to-build mapping is inspectable for the selected commit;
  the exact nightly asset has a GitHub-reported SHA-256 digest;
  the stable tag is old and its assets have no digest.
  A prepared recursive clone or a pre-fetched submodule is required before a network-disabled build.

### E-11 Tests and CI

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  upstream unit,
  integration,
  end-to-end,
  property,
  fuzz and mutation evidence,
  fixtures,
  platform matrix and CI coverage.
- Gate and status:
  open-source tests and CI gate;
  outcome **inspected,
  not run**.
- Primary URL,
  document section and access date:
  ble.sh `GNUmakefile`,
  `make_command.sh`,
  `ble.pp`,
  `lib/core-test.sh`,
  `lib/test-*.sh`,
  `.github/workflows/test.yml`,
  `docs/CONTRIBUTING.md`,
  accessed 2026-12-20.
- Findings:
  - `make check` calls `bash out/ble.sh --test`
    (`make_command.sh:232-234`).
  - `ble/base/sub:test` defaults to sections `bash main util canvas decode edit syntax complete keymap.vi`
    (`ble.pp:3204-3205`) and runs `lib/test-<section>.sh`.
  - Test helper `lib/core-test.sh` records expected stdout,
    stderr,
    exit and return values in a log under the cache directory
    (`ble.pp:3206-3210`,
    `lib/core-test.sh:1-241`).
  - Test source files are 11 files with 5,362 lines:
    `lib/core-test.sh` and `lib/test-bash.sh`,
    `test-main.sh`,
    `test-util.sh`,
    `test-canvas.sh`,
    `test-decode.sh`,
    `test-edit.sh`,
    `test-syntax.sh`,
    `test-complete.sh`,
    `test-keymap.vi.sh`,
    `test-canvas.GraphemeClusterTest.sh`.
  - Declared section sizes include 5,783 GraphemeBreak test cases
    (`lib/test-canvas.sh:795`) and 1,331 util tests (`lib/test-util.sh:5`).
  - Tests live in one shell process with no pseudo-terminal harness;
    `rg -n -i` for `pty`,
    `pseudo-terminal`,
    `expect`,
    `socat` and `script -q` found no test harness hits.
  - Canvas tests cover `ble/canvas/trace` clipping,
    justify,
    right alignment and `measure-bbox`/`measure-gbox` (`lib/test-canvas.sh:337-410`,
    `lib/test-canvas.sh:473-604`).
  - No test file mentions `prompt_rps1` or `ble/prompt/unit`.
  - Idle task tests cover delayed `ble-import` under `ble/util/idle.do`
    (`lib/test-util.sh:1991-2035`).
    The comment-only list at `lib/test-util.sh:2046-2061` names idle functions
    but has no executable test.
  - No fuzzing or mutation harness appears in source searches.
  - `docs/CONTRIBUTING.md:117` says "Currently,
    test coverage is very small".
  - `make check-all` loops over locally installed `bash-<major>.<minor>` binaries (`make_command.sh:236-243`);
    CI does not run it.
  - CI test workflow runs `make` and `make check` on Ubuntu,
    macOS and Windows
    (`test.yml:10-25`);
    the macOS gawk guard spelling is recorded in E-10.
  - Nightly build workflow runs `make check` and publishes a prerelease
    (`build.yml:15-39`).
- Counterevidence:
  the test helper and CI run real bash code,
  but an interactive display,
  key input or terminal response is not exercised by the committed tests;
  no run was made here.
- Excerpt:
```text
# ble.sh make_command.sh:232-234
function sub:check {
  local bash=${1-bash}
  "$bash" out/ble.sh --test
}
```
```text
# ble.sh ble.pp:3202-3210
  ble-import lib/core-test

  if (($#==0)); then
    set -- bash main util canvas decode edit syntax complete keymap.vi
    local timestamp
    ble/util/strftime -v timestamp '%Y%m%d.%H%M%S'
    logfile=$_ble_base_cache/test.$timestamp.log
    >| "$logfile"
    ble/test/log#open "$logfile"
```
- Command and environment:
  `rg -n`,
  `nl -ba`,
  `wc -l`,
  `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate test was run.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  upstream has a substantial unit test set and CI across three OSes,
  with no pty interaction tests,
  no fuzz or mutation harness,
  and no dedicated tests for prompt right-prompt fit or prompt unit caching.
  The validation path exists but remains unexecuted.

### E-12 Maintenance audit

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  maintenance activity,
  responsiveness,
  release cadence,
  review and merge behavior,
  stale issues and maintainer concentration.
- Gate and status:
  maintenance audit;
  outcome **active source work with responsive triage,
  stale stable release and single-maintainer concentration**.
- Primary URL,
  document section and access date:
  GitHub issues,
  pull requests,
  commits,
  releases and security advisories for `akinomyoga/ble.sh`,
  queried 2026-12-20.
- Sample method and counts:
  - Issue search:
    `repo:akinomyoga/ble.sh is:issue updated:2025-12-20..2026-12-20` returned 87;
    `created:2025-12-20..2026-12-20` returned 71.
    Because more than 20 existed,
    the 10 most recently updated were inspected.
  - Pull request search:
    `is:pr updated:2025-12-20..2026-12-20` returned 13;
    `created:2025-12-20..2026-12-20` returned 13.
    The 10 most recently updated were inspected.
  - Latest 12-month commit authors:
    56 commits total;
    51 by `akinomyoga`;
    external commits by `vnz`,
    `dlyongemallo`,
    `dfherr`,
    `Dennis-Florian Herr` and `dajiaohuang` one each.
  - Open counts on the repository API:
    95 open issues and pull requests combined;
    issue search at access time showed 91 open issues and 4 open PRs.
- Inspected issues,
  all 10 most recently updated:
  - 752,
    open,
    created 2026-12-18,
    0 comments,
    0 maintainer comments,
    title "Keybind to undo Ctrl-ArrowRight autocomplete".
  - 751,
    open,
    created 2026-12-14,
    1 comment,
    maintainer replied once,
    title "Optional Rust acceleration for ble.sh and interactive performance benchmarks".
  - 750,
    open,
    created 2026-12-09,
    3 comments,
    2 maintainer comments,
    title "`set -u` in .bashrc causes unbound variable error on start and exit".
  - 358,
    open,
    created 2023-09-01,
    3 comments,
    2 maintainer comments,
    maintainer applied label `NYI/NewFeat`,
    title "AI (GPT/Copilot) integration".
  - 748,
    open,
    created 2026-11-15,
    7 comments,
    3 maintainer comments,
    title "`Ctrl-C` (`SIGINT`) does not terminate foreground commands".
  - 749,
    closed,
    created 2026-11-23,
    2 comments,
    1 maintainer comment,
    closed by author the same day,
    title "Garbage shown at launch BASH".
  - 736,
    open,
    created 2026-10-21,
    6 comments,
    3 maintainer comments,
    maintainer labeled and unlabeled `Information Needed`,
    title "Tilde (~) expansion shows \"garbage\" and hangs".
  - 739,
    closed,
    created 2026-10-27,
    5 comments,
    2 maintainer comments,
    closed by author after follow-up,
    title "Interactive bash hangs at startup
    (100% CPU) in kitty 0.49.2".
  - 740,
    open,
    created 2026-10-29,
    13 comments,
    6 maintainer comments,
    maintainer added `bleopt slow_path` in commit 15294275,
    title "perf(syntax):
    bracketed-paste w/ bleopt highlight syntax is slow".
  - 747,
    closed,
    created 2026-11-11,
    0 comments,
    maintainer closed it,
    title "fzf-menu:
    the command line is not redrawn before fzf takes over the terminal".
  Issue totals in the sample:
  40 comments,
    20 by the maintainer;
  maintainer manual actions were one label,
    one unlabel and one close;
  authors closed two issues;
  three issues were closed and seven open.
- Inspected pull requests,
  all 10 most recently updated:
  - 742,
    closed unmerged,
    author `kkrrz`,
    comments 2 both maintainer,
    maintainer closed it in about 70 minutes because the contribution referenced GPL code;
    title "prompt:
    insert the mode string at the beginning of the last line of multiline PS1".
  - 737,
    open,
    author `digitalguy99`,
    54 additions,
    2 deletions,
    3 comments all maintainer;
    maintainer pushed fixes to master for two parts
    and discussed the third;
    title "Bash < 4 on macOS:
    msleep and history fixes,
    and optional autosuggestions support".
  - 721,
    open,
    author `dfherr`,
    442 additions,
    18 deletions,
    12 comments with 4 maintainer comments;
    maintainer asked for correctness changes and explained limited time on 2026-10-28;
    title "history:
    fix duplicate entries after \"history -n\" with HISTTIMEFORMAT".
  - 727,
    merged by maintainer,
    author `vnz`,
    111 additions,
    28 deletions,
    3 comments with 2 maintainer comments;
    maintainer adjusted and force-pushed,
    author tested,
    merged next day;
    title "global:
    write cache files atomically to avoid races between concurrent shells (#109)".
  - 724,
    open,
    author `dfherr`,
    11 additions,
    0 deletions,
    2 comments with 1 maintainer comment;
    title "history:
    keep the HISTFILE write position across multiline resolution".
  - 725,
    merged by maintainer,
    author `dfherr`,
    1 addition,
    1 deletion,
    1 maintainer comment,
    merged in about 15 hours;
    title "history:
    fix history-search forward off by one when used at end of history".
  - 722,
    merged by maintainer,
    author `dfherr`,
    20 additions,
    10 deletions,
    1 maintainer comment,
    5 maintainer reviews and 5 inline comments;
    merged in about 14 hours;
    title "history:
    avoid slow \"builtin history\" dumps in forked processes on macOS".
  - 723,
    closed unmerged,
    author `dfherr`,
    11 additions,
    4 deletions,
    1 author comment,
    1 maintainer review and 1 inline comment;
    author closed it to combine with 721;
    title "history:
    advance rskip by written lines,
    not entries".
  - 712,
    closed unmerged,
    author `KaKi87`,
    1 addition,
    1 deletion,
    1 maintainer comment,
    closed same day with submodule policy explanation;
    title "complete:
    fix apt policy auto-complete spurious stderr (fixes #545)".
  - 699,
    merged by maintainer,
    author `dlyongemallo`,
    35 additions,
    4 deletions,
    3 comments with 2 maintainer comments,
    1 automated Copilot review;
    merged in about 11 days after CI issue diagnosis;
    title "syntax (completion-context):
    fix an infinite loop with three or more nested brace contexts".
  PR totals in the sample:
  29 issue comments,
    17 by the maintainer;
  6 maintainer reviews and 6 maintainer inline comments;
  1 automated review and 1 automated inline comment;
  4 merged (all external authors),
    3 closed unmerged,
    3 open;
  merge latency for merged ones ranged from about 14 hours to about 11 days;
  two merged PRs (725 and 727) had no formal review,
    only maintainer comments
  and maintainer adjustments.
- Releases and changelog:
  Stable releases stopped at `v0.4.0-devel3` published 2023-04-03;
  the `nightly` prerelease updated 2026-10-31 from commit 1529427.
  `docs/ChangeLog.md` begins with the heading `# ble-0.4.0-devel4` and lists features added after the 2023 release,
  including Bash 5.3 and 5.4 support;
  `docs/Release.md` begins with the heading `# ble-0.4.0-devel3`.
  Issue 705 (closed 2026-06-19) says ble.sh is not frequently updated and that
  its maintainer considers the feature set stable;
  issue 566 (open since 2025-03-29) requests a new release.
- Counterevidence and limits:
  the repository has no formal security advisories at access time
  (`gh api repos/akinomyoga/ble.sh/security-advisories` returned `[]`);
  sampled issues include open compatibility and performance reports.
  The sample is limited to the most recently updated ten of each tracker class.
- Command and environment:
  `gh api -X GET search/issues ...`,
  `gh api repos/akinomyoga/ble.sh/issues/<n>/comments`,
  `gh api repos/akinomyoga/ble.sh/issues/<n>/timeline`,
  `gh api repos/akinomyoga/ble.sh/pulls/<n>`,
  `gh api repos/akinomyoga/ble.sh/pulls/<n>/reviews`,
  `gh api repos/akinomyoga/ble.sh/commits?since=2025-12-20...`,
  from `~/Monochromatic`,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  source work and triage are active and responsive;
  stable releases lag by years while the nightly prerelease is current;
  work is concentrated in one maintainer;
  merged external fixes are often adjusted by the maintainer and sometimes merge without formal review.

### E-13 Human-auditability measurements and source quality

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  human-auditability overlay and source quality:
  non-test source lines and file count,
  runtime dependencies,
  control-flow shape,
  event and plugin boundaries,
  generated-code boundaries,
  error handling and syntax boundaries.
- Gate and status:
  human-auditability overlay and source-quality gate;
  outcome **pass for inspectability with large single-concern shell files**.
- Primary URL,
  document section and access date:
  ble.sh source at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  accessed 2026-12-20.
- Measurements:
  - Repository tracked files: 270.
  - Non-test shell source in the repository,
    excluding the 4 generated table files:
    3,337 lines in `ble.pp`;
    36,128 lines in 9 hand-written `src/*.sh` files;
    32,770 lines in 20 non-test `lib/*.sh` files;
    total 72,235 lines in 30 files.
  - Largest files:
    `src/edit.sh` 12,230 lines;
    `lib/core-complete.sh` 11,011 lines;
    `src/util.sh` 9,253 lines;
    `lib/keymap.vi.sh` 8,674 lines;
    `lib/core-syntax.sh` 8,163 lines;
    `src/decode.sh` 4,719 lines;
    `src/canvas.sh` 3,569 lines.
  - Generated Unicode table shell files:
    780 lines in 4 files
    (`src/canvas.c2w.sh`,
    `src/canvas.emoji.sh`,
    `src/canvas.GraphemeClusterBreak.sh`,
    `src/canvas.c2w.musl.sh`).
  - Test library:
    5,362 lines in 11 files.
  - C helper files:
    `lib/init-msleep.c` 32 lines,
    `lib/init-msys1-helper.c` 75 lines.
  - Runtime dependency count is not a package count;
    required POSIX commands are 19 names listed in E-09,
    plus `tput` and optional bash loadable builtins `fdflags` and `sleep`.
  - Same-author components:
    `make/mwg_pp.awk` and `contrib` submodule
    (E-09).
- Source-quality findings:
  - Language is Bash throughout;
    there is no type checker or package compilation for runtime source.
  - `docs/CONTRIBUTING.md:130-134` says coding styles are not required and will be applied by maintainers;
    no shellcheck or shfmt configuration appears in the repository or CI.
  - `make scan` tasks in `make_command.sh` encode checks for bash-version compatibility quirks,
    but `make` and CI do not run them by default.
  - Shell files are organized by editor concern (`decode`,
    `canvas`,
    `edit`,
    `history`,
    `color`,
    `util`,
    `core-syntax`,
    `core-complete`),
    with Japanese comments and internal design note references.
  - Generated Unicode tables are separated into four `src/canvas.*.sh` files.
  - The code overrides bash builtins `trap`,
    `readonly`,
    `bind`,
    `history`,
    `read`,
    and `exit` with shell functions (`README.md:233-234`).
  - It also overrides `sleep` with a shell function when bash loadable builtins
    exist (`src/util.sh:4877-5001`) and wraps `read` and others.
  - Error propagation and terminal state restoration are handled through
    explicit save/restore functions and `ble/term/stty` hooks;
    a known limitation says some terminal settings cannot be restored
    (`README.md:235-240`).
  - Syntax and prompt boundaries are parsed by substantial bash syntax and canvas code;
    prompt strings are evaluated with bash prompt expansion rules
    or escaped `eval` (`src/edit.sh:1726-1746`).
  - Test coverage of prompt/segment rendering is thin (E-11).
- Corroboration and counterevidence:
  the exact line counts come from one measured command:
  `wc -l` over the named file lists plus `git ls-files | wc -l`,
  run in the clone with `date +%s%N`,
  elapsed 28 ms,
  exit status 0.
  The counts measure source size only,
  not behavior or quality.
  The large line count and wide feature set create a feature-breadth versus verifiability tradeoff:
  line editing,
  completion,
  syntax highlighting,
  vim mode,
  history and prompt rendering all reside in the shell process.
- Excerpt of measured command output:
```text
# measured 2026-12-20 in ble-sh clone
ble.pp 3337
src_handwritten_lines 36128
src_handwritten_files 9
generated_table_lines 780
generated_table_files 4
lib_nontest_sh_lines 32770
lib_nontest_sh_files 20
test_lib_lines 5362
test_lib_files 12
tracked_files 270
elapsed_ms=28
```
The `test_lib_files 12` line includes the `wc` total row;
the file list itself has 11 files and 5,362 lines.
- Command and environment:
  `wc -l`,
  `ls`,
  `git ls-files | wc -l`,
  `date +%s%N`,
  in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed 28 ms;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  source is fully inspectable but large and shell-typed;
  no type checker,
  lint configuration or fuzz harness exists;
  human audit requires reading tens of thousands of shell lines and bash compatibility workarounds.

### E-14 Security boundary, filesystem and process surface

- Candidate and exact version:
  ble.sh at `152942758f567e51fd17bdc7b3783d27b3c476aa`.
- Claim and decision relevance:
  credentials,
  network,
  filesystem,
  process execution and trust boundary of code loaded into the owner's interactive shell.
- Gate and status:
  security boundary and high-trust overlay;
  outcome **pass with the limits of an unsandboxed shell extension**.
- Primary URL,
  document section and access date:
  ble.sh source at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  `ble.pp`,
  `src/util.sh`,
  `src/edit.sh`,
  `src/decode.sh`,
  `lib/init-term.sh`,
  accessed 2026-12-20.
- Source findings:
  - Credential handling:
    no credential store,
    authentication,
    key,
    token or password handling was found in runtime source;
    prompt calculation reads shell variables,
    environment and local files.
  - Network:
    runtime source has `curl`,
    `wget`,
    `git clone`,
    `git pull` only in update functions (`ble.pp:2282-2365`,
    `ble.pp:2447-2454`).
    A search for URLs and network tools found only update code and comments.
  - Filesystem:
    runtime directories resolve to `XDG_RUNTIME_DIR/blesh` or `/tmp/blesh/$UID` or base fallback
    (`ble.pp:1857-1963`),
    cache to `XDG_CACHE_HOME/blesh/<major>.<minor>` or base cache
    (`ble.pp:2040-2126`),
    state to `XDG_STATE_HOME/blesh` or base state
    (`ble.pp:2128-2180`).
    Configuration is read from `~/.blerc`,
    `XDG_CONFIG_HOME/blesh/init.sh` (`ble.pp:2723-2725`) unless `--norc`.
    Terminal query responses are read from stdin;
    `tput` and terminfo cache writes occur at load.
  - Process execution:
    load and term initialization can run `stty`,
    `tput`,
    `mkdir`,
    `chmod`,
    `mv`,
    `cp`,
    `grep`,
    `sed`,
    `awk`,
    `od`,
    `ps`,
    `tty`,
    `sort`,
    `date`,
    `wc`,
    `cat`,
    `rm`,
    `sh` (`ble.pp:1285`,
    `src/util.sh`,
    `lib/init-term.sh`).
    The bind settings reader can launch `$BASH --noprofile --norc -i -c "builtin bind -m ..."` to collect keymaps
    (`src/decode.sh:4235-4258`).
    The ignoreeof reader creates a FIFO and a background loop on demand
    (`src/edit.sh:11780-11848`).
    `ble-update` can run `git` or download tools,
    only on explicit update.
  - Terminal writes:
    escape sequences are written to TUI stderr after buffer flush
    (`src/util.sh:5399`);
    attach sends DA2 and DECSTBM/CPR probes
    (`src/util.sh:7721-7733`,
    `src/util.sh:7994-8021`).
  - Shell evaluation:
    prompt text is expanded by `${ps@P}` or escaped `eval`
    (`src/edit.sh:1726-1746`);
    `PROMPT_COMMAND` and `PRECMD` hooks run on prompt version change
    (`src/edit.sh:2107-2132`);
    configuration and hooks are shell code from the user's environment.
  - Builtin overrides:
    `trap`,
    `readonly`,
    `bind`,
    `history`,
    `read`,
    `exit` (`README.md:233-234`).
- Counterevidence and limits:
  the code runs with the user's full shell privileges and has no sandbox;
  hooks and prompt strings can execute arbitrary shell code by design;
  `ble-update` reaches the network when explicitly run;
  `docs/CONTRIBUTING.md` and code include external documentation references.
  No runtime credential access or network call in the prompt path was found in source.
- Excerpt:
```text
# ble.sh ble.pp:1285
_ble_init_posix_command_list=(sed date rm mkdir mkfifo sleep stty tty sort awk chmod grep cat wc mv sh od cp ps)
```
```text
# ble.sh src/edit.sh:2107-2126
  # Update PS1 in PROMPT_COMMAND / PRECMD
  if ((_ble_textarea_panel==0)); then
    if [[ ${_ble_prompt_hash%:*} != "${version%:*}" && $opts != *:leave:* ]]; then
      ble-edit/exec:gexec/invoke-hook-with-setexit internal_PRECMD
      if ble/prompt/update/.has-prompt_command || blehook/has-hook PRECMD; then
        ...
        ((_ble_edit_attached)) && ble-edit/restore-PS1
        ble-edit/exec:gexec/invoke-hook-with-setexit PRECMD
        ble/prompt/update/.eval-prompt_command
```
- Command and environment:
  `rg -n`,
  `nl -ba`,
  `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  trust boundary is the interactive shell itself;
  source inspection finds no credential or network access in the prompt path,
  but any configured prompt,
  hook or update action can run shell code and files
  and terminal state are modified by design.
  That is sufficient to establish the boundary for source review,
  with unsandboxed shell execution as the limit.

## Execution manifest (not run)

No command in this manifest was run.
This is the external execution gate manifest for the next step;
execution stops here.

### Candidate, revision and artifacts

- Candidate:
  ble.sh,
  `https://github.com/akinomyoga/ble.sh`.
- Pinned revision:
  `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  tree `be1d5f7f4e8185df88ad4ac442415aedc2c911ae`.
- Clone origin:
  `gh repo clone akinomyoga/ble.sh <scratch>/ble-sh -- --depth 1`;
  the clone lacks `contrib`,
  so an execution snapshot must either use `--recursive --shallow-submodules` or check out the pinned submodule commit
  `d2109203480a7dfe1dead5f5f8f9f15a9146c90d`.
- Prebuilt artifact checksum:
  the nightly asset for this exact commit is `ble-nightly-20261031+1529427.tar.xz`,
  SHA-256 `d80197ac0733872d1795134df8cd252d07f49813996312da0e40827e9abc451c`,
  from the GitHub release API on 2026-12-20.
  A planned run would build from source,
  not use the prebuilt artifact.
- Source archive:
  the planned snapshot is the git checkout at the pinned revision plus the pinned submodule commit.

### Top-level commands planned

- Build in a disposable copy of the snapshot:
  `make`.
  Expected outputs:
  `out/ble.sh`,
  `out/lib/*`,
  `out/doc/*`,
  `out/licenses/*`.
- Upstream test suite:
  `make check`.
  Equivalent command:
  `bash out/ble.sh --test`.
  Optional non-default check only if an execution task asks for it:
  `make check-all`.
- Interactive terminal validation:
  launch interactive bash in a pseudo-terminal with a disposable HOME,
  source `out/ble.sh` and drive a prompt with a scripted terminal responder or a nested headless terminal session;
  record screen output,
  key input,
  idle updates and right-prompt fit.
  No command or harness is written or run in this task.

### Statically discovered commands and reachable paths

- Build:
  - `git --version`,
    `git show -s --format=%h`,
    `git rev-parse --abbrev-ref HEAD` (`GNUmakefile:7-58`).
  - `which gawk`,
    `type -P gawk`,
    `gawk --version`,
    `awk --version`,
    `sed` (`GNUmakefile:15-33`).
  - `gawk -f make/mwg_pp.awk ble.pp` with `#%$` pipe commands:
    `bash ./make_command.sh hash lib/init-cmap.sh`,
    `bash ./make_command.sh hash lib/init-bind.sh`,
    `sed ... lib/core-syntax-ctx.def | awk ...`.
  - `make_command.sh hash` probes `git hash-object`,
    `openssl sha1`,
    `sha1sum`,
    `sha1` and `cksum` (`make_command.sh:34-94`).
  - `cp`,
    `mkdir`,
    `chmod`,
    and `bash make_command.sh` for install or dist recipes if requested.
  - `contrib/contrib.mk` is included;
    if absent,
    `git submodule update --init --recursive` runs and reaches
    `https://github.com/akinomyoga/blesh-contrib` through the relative submodule URL.
  - If `src/canvas.c2w.musl.sh` is older than its `make/*.cpp` prerequisites,
    `make -C make canvas.c2w.wcwidth.exe` invokes the C++ compiler from `make/GNUmakefile:7-8` and then
    `bash make/canvas.c2w.generate-table.sh convert-custom-c2w`.
  - The `make` command has no lifecycle install scripts beyond these build recipes.
- Test run:
  - `bash out/ble.sh --test` loads the script,
    initializes term cache and test helper,
    then sources the default test sections.
  - Test source spawns subshells and uses `mkdir`,
    `rm`,
    `cp`,
    `ln`,
    `touch`,
    `readlink`,
    `sed`,
    `awk`,
    `od`,
    `wc`,
    `date`,
    `grep`,
    `tput`,
    `stty`,
    `tty`,
    `sh` and bash builtins.
  - Test helper writes under the cache directory selected by
    `XDG_CACHE_HOME` or clone-local `cache.d` (`ble.pp:2040-2126`).
  - `ble/util/conditional-sync` tests spawn bounded background processes
    (`lib/test-util.sh:1823-1829`).
- Interactive attach path:
  - startup reads `/etc/os-release` or checks environment,
    `/proc/$$/exe`,
    `/proc/version` (WSL check),
    `~/.blerc` or `$XDG_CONFIG_HOME/blesh/init.sh`,
    `/etc/inputrc` and `~/.inputrc` or `$INPUTRC` depending on `--inputrc`.
  - startup runs `stty`,
    `tput`,
    terminfo reads,
    `bind` probing with a child interactive bash (`src/decode.sh:4235-4258`),
    and writes cache and runtime files under the disposable HOME and XDG directories.
  - startup sends DA2 and DECSTBM/CPR terminal queries and expects responses;
    a pty harness must answer them or the run must observe the timeout behavior.
  - attach overrides `trap`,
    `readonly`,
    `bind`,
    `history`,
    `read`,
    `exit` shell builtins and installs hooks.
  - default prompt path runs no network command;
    configured prompt hooks or `ble-update` would,
    and are excluded from the planned test configuration.

### Isolation, ceilings and policy

- Planned container base:
  `docker.io/cachyos/cachyos-v4:latest`,
  else `docker.io/cachyos/cachyos-v3:latest`,
  else `docker.io/cachyos/cachyos:latest`,
  per [`doc/decision/container-base-distro.md`](../decision/container-base-distro.md).
  The repository decision keeps `latest` with no digest;
  no image was pulled and no digest is known for this manifest.
- Planned resource ceilings:
  2 GiB memory,
  2 CPUs,
  process limit 512,
  private scratch volume sized for source,
  build outputs,
  HOME and logs
  (at least 2 GiB),
  and bounded wall-clock ceilings enforced by the supervising process or container boundary:
  300 seconds for build,
  600 seconds for `make check`,
  600 seconds for interactive terminal validation.
  These values are planned manifest limits only;
  no workload was measured here.
- Credential and environment policy:
  no ambient credentials;
  only named environment variables for HOME,
  XDG directories,
  TERM and LANG;
  no real home directory mount;
  disposable HOME under the private volume;
  repository source copy read-write inside the private volume,
  original clone mounted read-only;
  no host session bus;
  `DBUS_SESSION_BUS_ADDRESS` unset.
- Network policy:
  prepare the snapshot and submodule in a dependency-fetch phase before the run;
  build and tests run with network disabled.
  Planned endpoints during preparation only:
  `https://github.com/akinomyoga/ble.sh` and `https://github.com/akinomyoga/blesh-contrib`.
- Files inspected to establish this manifest:
  `GNUmakefile`,
  `make_command.sh`,
  `make/mwg_pp.awk`,
  `make/GNUmakefile`,
  `ble.pp`,
  `src/util.sh`,
  `src/decode.sh`,
  `src/edit.sh`,
  `src/canvas.sh`,
  `src/canvas.c2w.musl.sh` rule,
  `lib/init-term.sh`,
  `lib/core-test.sh`,
  `lib/test-*.sh`,
  `.github/workflows/test.yml`,
  `.github/workflows/build.yml`,
  `.gitmodules`,
  `docs/CONTRIBUTING.md`,
  `README.md`,
  `LICENSE.md`.
  The `contrib` submodule files were only read through GitHub at the pinned commit;
  `contrib/contrib.mk` was not read.
- Success condition:
  build exits 0 and creates `out/ble.sh`;
  `make check` exits 0 with all expected section names;
  interactive validation observes the agreed prompt and no undeclared command,
  path or network use.
- Failure and stop condition:
  any nonzero exit,
  missing expected output,
  undeclared command,
  network endpoint,
  write outside the private volume,
  or missing terminal response is a failure.
  On an undeclared command or path,
  stop,
  update this manifest,
  inspect it,
  and continue only after review.
- Cleanup:
  stop only the container and processes started for this manifest;
  remove the private scratch volume after logs are copied to the run's `keep/` location;
  no cleanup of any other process or repository file.

## Unresolved preference and limits

- Whether `before-enter` must keep working under ble.sh is an owner preference,
  not a constraint,
  and has not been asked:
  [`doc/handover/bash-prompt-to-replace-starship.md`](../handover/bash-prompt-to-replace-starship.md),
  line 32.
  E-04 records what ble.sh offers without treating it as a gate.
- No candidate or terminal code was run,
  so every behavioral statement here is a source-reading claim,
  except the counted metadata and file measurements.
- The newest non-prerelease tag is `v0.4.0-devel3` from 2023;
  the cited commit is the current default branch and matches the newest dated nightly asset.
- The `contrib` submodule was not cloned by the given non-recursive clone command;
  one included build file and license were read through GitHub.
- OdyTTY 0.17.5 compatibility is based on its source at tag `v0.17.5`;
  no OdyTTY binary or pty interaction was run.
- This file is unapproved and non-final.
  What was checked and what is open appear in sections "What was done,
  checked and left open" and "Execution manifest (not run)".
