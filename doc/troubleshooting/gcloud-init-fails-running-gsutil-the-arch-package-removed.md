# google-cloud-cli 596.0.1 from Arch: `gcloud init` runs the `gsutil` the package removed and stops

## Symptom

`gcloud init` asks for the account,
the project,
and the default Compute Engine region and zone,
then stops with:

```text
# terminal output of gcloud init, google-cloud-cli 596.0.1-1.1
ERROR: (gcloud.init) /opt/google-cloud-cli/bin/gsutil: command not found
```

The closing summary of the configuration never prints.
The choices made before the error are already saved:
`gcloud info` lists the account,
the project,
`compute/region` and `compute/zone` as set in the property file.

The run's log under `~/.config/gcloud/logs/` ends with this traceback:

```text
# ~/.config/gcloud/logs/2026.12.19/17.02.31.052040.log (tail)
  File "/opt/google-cloud-cli/lib/surface/init.py", line 192, in _PickProperties
    self._CreateBotoConfig()
  File "/opt/google-cloud-cli/lib/surface/init.py", line 533, in _CreateBotoConfig
    return_code = execution_utils.Exec(gsutil_args, no_exit=True,
                                       out_func=log.file_only_logger.debug,
                                       err_func=log.file_only_logger.debug)
  File "/opt/google-cloud-cli/lib/googlecloudsdk/core/execution_utils.py", line 555, in Exec
    ret_val = _Exec(args, process_holder, env, out_func, err_func, in_str,
                    **extra_popen_kwargs)
  File "/opt/google-cloud-cli/lib/googlecloudsdk/core/execution_utils.py", line 483, in _Exec
    raise InvalidCommandError(args[0])
googlecloudsdk.core.execution_utils.InvalidCommandError: /opt/google-cloud-cli/bin/gsutil: command not found
```

It happens only while `~/.boto` does not exist.

## Root cause

### Step 1: the Arch package deletes `bin/gsutil`

The Arch `extra/google-cloud-cli` PKGBUILD removes gsutil in `prepare()`
([PKGBUILD lines 22 to 25 at packaging commit `fe2aca2`][pkgbuild-gsutil]):

```bash
# PKGBUILD, archlinux/packaging/packages/google-cloud-cli at fe2aca26504ba2c70f77d62f83dba0851395e33a, lines 22 to 25
  # gcloud runs on the system Python, and gsutil only supports a new Python
  # release months after gcloud does
  rm -r platform/{bundledpythonunix,gsutil} bin/gsutil data/cli/gsutil.json \
    .install/{bundled-python3-unix,gsutil}*
```

The package this workstation installed,
`cachyos-extra-znver4/google-cloud-cli 596.0.1-1.1`,
is CachyOS's rebuild of Arch's `extra/google-cloud-cli 596.0.1-1` (`pacman -Ss google-cloud` lists both),
and `pacman -Ql google-cloud-cli` lists no `bin/gsutil`.
The PKGBUILD's `prepare()` edits neither `lib/surface/init.py` nor `execution_utils.py`.

### Step 2: `_FindGsutil` returns the path without checking it

`gcloud init` finds gsutil by joining the SDK's `bin` folder and the file name
(`/opt/google-cloud-cli/lib/surface/init.py:588`):

```python
# /opt/google-cloud-cli/lib/surface/init.py, lines 588 to 602
def _FindGsutil():
  """Finds the bundled gsutil wrapper.

  Returns:
    The path to gsutil.
  """
  sdk_bin_path = config.Paths().sdk_bin_path
  if not sdk_bin_path:
    return

  if platforms.OperatingSystem.Current() == platforms.OperatingSystem.WINDOWS:
    gsutil = 'gsutil.cmd'
  else:
    gsutil = 'gsutil'
  return os.path.join(sdk_bin_path, gsutil)
```

The function never checks that the file exists,
and it never looks on `PATH`.

### Step 3: `_CreateBotoConfig` runs that path unless `~/.boto` exists

`_PickProperties` calls `_CreateBotoConfig` last,
after the account,
the project,
and the region and zone (`/opt/google-cloud-cli/lib/surface/init.py:183` to `:192`).
`_CreateBotoConfig` returns early only when `_FindGsutil` returns nothing or `~/.boto` exists
(`/opt/google-cloud-cli/lib/surface/init.py:510`):

```python
# /opt/google-cloud-cli/lib/surface/init.py, lines 510 to 535
  def _CreateBotoConfig(self):
    gsutil_path = _FindGsutil()
    if not gsutil_path:
      log.debug('Unable to find [gsutil]. Not configuring default .boto '
                'file')
      return

    boto_path = files.ExpandHomeDir(os.path.join('~', '.boto'))
    if os.path.exists(boto_path):
      log.debug('Not configuring default .boto file. File already '
                'exists at [{boto_path}].'.format(boto_path=boto_path))
      return

    # 'gsutil config -n' creates a default .boto file that the user can read and
    # modify.
    command_args = ['config', '-n', '-o', boto_path]
    if platforms.OperatingSystem.Current() == platforms.OperatingSystem.WINDOWS:
      gsutil_args = execution_utils.ArgsForCMDTool(gsutil_path,
                                                   *command_args)
    else:
      gsutil_args = execution_utils.ArgsForExecutableTool(gsutil_path,
                                                          *command_args)

    return_code = execution_utils.Exec(gsutil_args, no_exit=True,
                                       out_func=log.file_only_logger.debug,
                                       err_func=log.file_only_logger.debug)
```

`no_exit=True` and the branch that prints "Error creating a default .boto configuration file"
cover gsutil running and failing,
not gsutil being absent.

### Step 4: `_Exec` turns the missing file into `InvalidCommandError`

`subprocess.Popen` fails with `ENOENT`,
and `_Exec` converts it
(`/opt/google-cloud-cli/lib/googlecloudsdk/core/execution_utils.py:479`):

```python
# /opt/google-cloud-cli/lib/googlecloudsdk/core/execution_utils.py, lines 479 to 483
  except OSError as err:
    if err.errno == errno.EACCES:
      raise PermissionError(err.strerror)
    elif err.errno == errno.ENOENT:
      raise InvalidCommandError(args[0])
```

`InvalidCommandError` builds the message the terminal shows
(`/opt/google-cloud-cli/lib/googlecloudsdk/core/execution_utils.py:58`):

```python
# /opt/google-cloud-cli/lib/googlecloudsdk/core/execution_utils.py, lines 58 to 63
class InvalidCommandError(exceptions.Error):
  """Command entered cannot be found."""

  def __init__(self, cmd):
    super(InvalidCommandError, self).__init__(
        '{cmd}: command not found'.format(cmd=cmd))
```

Nothing in `init.py` catches it,
so `Run` never reaches `self._Summarize(configuration_name)`.

The PKGBUILD's `source` line downloads the SDK as Google's packager tarball
([`google-cloud-cli_596.0.1.orig_amd64.tar.gz`][sdk-tarball]).
No hosted repository of the SDK source was searched for,
so the `init.py` and `execution_utils.py` excerpts cite the installed files instead of a selection link.

## Verification

Version under test:

- `google-cloud-cli 596.0.1-1.1` from `cachyos-extra-znver4`,
  built 2026-12-18,
  a rebuild of Arch `extra/google-cloud-cli 596.0.1-1`
  (packaging commit `fe2aca26504ba2c70f77d62f83dba0851395e33a`).
- The system Python the package runs on,
  3.14.10.

The harness loads an `init.py` (the installed one or a patched copy) and calls `_CreateBotoConfig` once:

```python
# ~/temp/agent/gcloud-init-missing-gsutil-boto-workaround-2026-12-19/call_create_boto_config_once.py
import os, sys
sys.path[0:0] = ['/opt/google-cloud-cli/lib/third_party', '/opt/google-cloud-cli/lib']
import importlib.util
from googlecloudsdk.core.execution_utils import InvalidCommandError
init_source = sys.argv[1]
spec = importlib.util.spec_from_file_location('gcloud_init_surface', init_source)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
boto_path = os.path.join(os.environ['HOME'], '.boto')
print('init source', init_source, '| boto exists before:', os.path.exists(boto_path))
try:
    mod.Init.__new__(mod.Init)._CreateBotoConfig()
    print('RESULT returned cleanly | boto exists after:', os.path.exists(boto_path))
except InvalidCommandError as error:
    print('RESULT raised InvalidCommandError:', error)
```

Run it with a throwaway `HOME` and gcloud configuration folder,
so the failing step runs without touching the real ones:

```bash
# shell, in the folder that holds call_create_boto_config_once.py
mkdir --parents home config
HOME="${PWD}/home" CLOUDSDK_CONFIG="${PWD}/config" \
  python3 -I call_create_boto_config_once.py /opt/google-cloud-cli/lib/surface/init.py
```

### Cases that fail with `InvalidCommandError`

- Installed `init.py`,
  `HOME` without `.boto`,
  run 2026-12-19:
  `RESULT raised InvalidCommandError: /opt/google-cloud-cli/bin/gsutil: command not found`,
  the message `gcloud init` printed.

### Cases that run cleanly

- Installed `init.py`,
  `HOME` holding a comment-only `.boto`:
  `RESULT returned cleanly`.
- Installed `init.py`,
  this workstation's real `HOME` after the workaround in "Create a comment-only `~/.boto`":
  `RESULT returned cleanly | boto exists after: True`.
- The patched `init.py` from "Upstream filing decision",
  `HOME` without `.boto`:
  `RESULT returned cleanly | boto exists after: False`.
- `gcloud storage hash` on a file under a throwaway `HOME` that holds a comment-only `.boto`:
  printed the CRC32C and MD5 hashes and exited 0.

### Not run

- A full interactive `gcloud init` after the workaround:
  it prompts and rewrites the active configuration,
  so the harness ran only the failing step.
  Running `gcloud init` once confirms the whole command.

## Verified workarounds

### Create a comment-only `~/.boto`

Applied on this workstation 2026-12-19.

```bash
# shell; writes the file only when none exists
test -e ~/.boto || printf '%s\n' \
  '# Comment-only on purpose: gcloud init skips running gsutil when this file exists,' \
  '# and the Arch google-cloud-cli package ships no gsutil.' > ~/.boto
```

Tradeoffs:

- `gcloud init` no longer writes a default `.boto`.
  Without gsutil nothing on this workstation needs one:
  `rg 'boto' /opt/google-cloud-cli/lib/googlecloudsdk/command_lib/storage` finds only comments,
  and `gcloud storage hash` ran with the file in place.
- Other readers of `~/.boto` (a standalone gsutil,
  the Python `boto` library) parse it as INI;
  a file of comments sets no option,
  so they keep their defaults.
- A later `gsutil config` that targets `~/.boto` finds the file already there:
  delete the comment-only file first.
- Delete `~/.boto` once `/opt/google-cloud-cli/bin/gsutil` exists again
  or `_FindGsutil` in `/opt/google-cloud-cli/lib/surface/init.py` checks that the file exists.

## What does not work

- Installing gsutil elsewhere on `PATH` (from PyPI,
  say):
  `_FindGsutil` only joins the SDK's `bin` folder (`/opt/google-cloud-cli/lib/surface/init.py:594` to `:602`),
  so `gcloud init` still runs the missing file.
  Read from the source,
  not run.
- `gcloud components install gsutil`:
  the package maps the component to unavailable
  (PKGBUILD line 31,
  `-e 's/^gsutil: .*/gsutil: unavailable/'`),
  and Arch packaging issue 1 shows the same refusal for another component.
  Not run.
- Editing `/opt/google-cloud-cli/lib/surface/init.py` in place:
  pacman owns the file and replaces it on every upgrade,
  and the packaging log shows an upgrade for each upstream release
  (594.0.0 on 2026-11-22 through 596.0.1 on 2026-12-19).
- `gcloud init --skip-diagnostics` or `--console-only`:
  they change the network check and the login (`/opt/google-cloud-cli/lib/surface/init.py:155` to `:168` and `:183`),
  not `_CreateBotoConfig`.

## Upstream filing decision

Decided 2026-12-19:
do not file,
because constraint 4 fails.

- `.out-of-scope/`,
  read 2026-12-19:
  no entry for gcloud,
  the Google Cloud SDK,
  or Arch packaging.
- Duplicate search,
  2026-12-19:
  every issue of `archlinux/packaging/packages/google-cloud-cli` in every state,
  through `https://gitlab.archlinux.org/api/v4/projects/103742/issues?state=all`.
  None is about gsutil or `gcloud init`;
  the only non-release issue,
  "Workflow to install components?",
  asks about `gcloud components`.
  Its comments were not read:
  the notes API answered `401 Unauthorized` without a login,
  and the issue page returned Anubis's access-denied page to both `agent-browser` and the search-fetch tool.
- This decision covers the Arch package;
  "Google's tracker" covers Google's side.
- Work in progress,
  2026-12-19:
  the project has no merge requests (`/api/v4/projects/103742/merge_requests?state=all` returned none),
  and no packaging commit through `fe2aca2` ("upgpkg:
  596.0.1-1:
  upstream release") touches the gsutil removal.

### The six constraints

1.  **Is it really upstream's fault?**
    Yes for the Arch package:
    its `prepare()` deletes `bin/gsutil` and leaves the caller in `gcloud init` that runs it.
    Google's `_FindGsutil` also returns a path without checking it;
    whether Google's own installs reach that state (after `gcloud components remove gsutil`) was not tested.
2.  **Can upstream fix it?**
    Yes:
    the prototype in "Prototype fix" is a change to one function.
3.  **Are they supporting this use case?**
    Yes:
    the package ships `gcloud init` unchanged,
    and neither its description nor its component mapping marks it unsupported.
4.  **Would the repo welcome our contribution?**
    No.
    The [Arch bug reporting guidelines][arch-bug-guidelines] say "Only human-written reports are accepted.
    Do not create reports using large language models (LLMs)."
    This record and its draft are agent-written.
5.  **Will they likely fix it?**
    Plausibly:
    the maintainer already patches the component mapping for this package,
    in three package releases on its first day in the repository (594.0.0-2 to 594.0.0-4).
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    Yes,
    in "Prototype fix".

### Prototype fix

The smallest change makes `_FindGsutil` report a missing file the way it reports a missing `bin` folder,
so `_CreateBotoConfig` takes its existing "Unable to find [gsutil]" return.
The Arch package would carry it as a patch applied in `prepare()`,
beside the `rm` it guards;
that PKGBUILD wiring was not built.

```diff
# lib/surface/init.py, google-cloud-cli 596.0.1, copied from /opt/google-cloud-cli/lib/surface/init.py
--- original/init.py
+++ patched/init.py
@@ -599,4 +599,7 @@
     gsutil = 'gsutil.cmd'
   else:
     gsutil = 'gsutil'
-  return os.path.join(sdk_bin_path, gsutil)
+  gsutil_path = os.path.join(sdk_bin_path, gsutil)
+  if not os.path.isfile(gsutil_path):
+    return None
+  return gsutil_path
```

Verification,
2026-12-19,
with the harness from "Verification" and a throwaway `HOME` without `.boto`:

```text
# call_create_boto_config_once.py against the original and the patched copy
init source .../prototype/original/init.py | boto exists before: False
RESULT raised InvalidCommandError: /opt/google-cloud-cli/bin/gsutil: command not found
init source .../prototype/patched/init.py | boto exists before: False
RESULT returned cleanly | boto exists after: False
```

### Google's tracker

Duplicate search,
2026-12-19,
through the search-fetch tool's web search,
with the queries `"gcloud init" "gsutil: command not found"`,
`gcloud init _CreateBotoConfig gsutil missing InvalidCommandError` (limited to `issuetracker.google.com`)
and `gcloud init fails gsutil component removed "command not found" boto`:
no report of `gcloud init` failing on a missing gsutil came back.

Google's release notes for 596.0.0 (2026-12-15) announce that gsutil leaves the default installation
(`/opt/google-cloud-cli/RELEASE_NOTES:359` to `:364`):

```text
# /opt/google-cloud-cli/RELEASE_NOTES, lines 359 to 364
* Added an unbundling warning for the `gsutil` component in Google Cloud CLI.
  After March 2027, `gsutil` will no longer be included in the default Google
  Cloud CLI installation package. Migrate your workloads to `gcloud storage`
  (<https://docs.cloud.google.com/storage/docs/gsutil-transition-to-gcloud>) or
  install `gsutil` separately via PyPI
  (<https://docs.cloud.google.com/storage/docs/gsutil_install>).
```

`_FindGsutil` is Google's code,
so once that happens Google's own `gcloud init` should reach the same error on any home without `~/.boto`.
That is read from the source;
no Google-built install without gsutil was run.

The six constraints for Google:

1.  **Is it really upstream's fault?**
    Yes:
    `_FindGsutil` returns a path it never checked,
    and Google's own plan makes a missing gsutil the default.
2.  **Can upstream fix it?**
    Yes:
    the prototype in "Prototype fix" patches Google's file.
3.  **Are they supporting this use case?**
    Yes:
    `gcloud init` is part of every install,
    and the release note tells users to install gsutil separately,
    where `_FindGsutil` cannot see it.
4.  **Would the repo welcome our contribution?**
    Not settled.
    A web search for a Google Issue Tracker rule on AI-written reports found none;
    news reports say Google stopped taking reports in its open-source vulnerability reward program
    because of AI-generated submissions,
    which is a different program.
    Google's intake page for the Cloud SDK component was not read.
5.  **Will they likely fix it?**
    Plausibly:
    the unbundling is Google's own change,
    and `gcloud init` breaking for every new install would follow from it.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    Yes,
    in "Prototype fix".

Decided 2026-12-19:
no filing and no Google draft.
This was a deliberate stop,
not an oversight:
constraint 4 is unsettled,
filing would go out under the owner's account,
and the workstation is already fixed by "Create a comment-only `~/.boto`".
If the owner wants a Google report,
the next step is reading the Issue Tracker intake for the Cloud SDK component,
then writing the draft and running the readiness check.

### Risk to the poster

Filing is the poster's decision,
and this record recommends against filing this draft:
Arch's guidelines refuse LLM-written reports,
so posting it under a real account risks the report being closed and the account being seen as posting LLM output.
An owner who wants Arch to fix this would write their own report from what they saw.
The readiness check was not run,
because the tracker's rule already rules out filing this draft.

### Link checks

- `agent-browser` reached an Anubis "Access Denied" page ("Oh noes!",
  Anubis v1.29.0) on 2026-12-19
  for both [`pkgbuild-gsutil`][pkgbuild-gsutil] and [`arch-bug-guidelines`][arch-bug-guidelines],
  so neither landing was confirmed in a browser.
- `curl` of `/-/raw/fe2aca26504ba2c70f77d62f83dba0851395e33a/PKGBUILD` printed the quoted text at lines 22 to 25.
- `curl` of `/title/Bug_reporting_guidelines?action=raw` printed the quoted sentence at line 23 of the page source.

### Draft (do not file as-is)

~~~markdown
# gcloud init fails at the end: runs bin/gsutil, which prepare() removes

## Description:

On google-cloud-cli 596.0.1-1, `gcloud init` saves the account, project, region and zone,
then stops with `ERROR: (gcloud.init) /opt/google-cloud-cli/bin/gsutil: command not found`
whenever `~/.boto` does not exist.

`prepare()` removes `bin/gsutil`.
`gcloud init` then calls `_CreateBotoConfig` (lib/surface/init.py:510),
which asks `_FindGsutil` (lib/surface/init.py:588) for the gsutil path.
`_FindGsutil` returns `os.path.join(sdk_bin_path, 'gsutil')` without checking that the file exists,
so `execution_utils._Exec` gets ENOENT from Popen and raises `InvalidCommandError`
(lib/googlecloudsdk/core/execution_utils.py:483).

## Additional info:

- package version(s): google-cloud-cli 596.0.1-1
- workaround: create `~/.boto` (any content); `_CreateBotoConfig` returns early when it exists.

## Steps to reproduce:

1.  `pacman -S google-cloud-cli`
2.  Make sure `~/.boto` does not exist.
3.  `gcloud init` and answer the prompts.

## Suggested fix:

Patch `_FindGsutil` in `prepare()` so a missing file is reported like a missing bin folder:

```diff
-  return os.path.join(sdk_bin_path, gsutil)
+  gsutil_path = os.path.join(sdk_bin_path, gsutil)
+  if not os.path.isfile(gsutil_path):
+    return None
+  return gsutil_path
```
~~~

[pkgbuild-gsutil]: https://gitlab.archlinux.org/archlinux/packaging/packages/google-cloud-cli/-/blob/fe2aca26504ba2c70f77d62f83dba0851395e33a/PKGBUILD#L22-25
[arch-bug-guidelines]: https://wiki.archlinux.org/title/Bug_reporting_guidelines#:~:text=Only%20human-written%20reports%20are%20accepted
[sdk-tarball]: https://dl.google.com/dl/cloudsdk/release/downloads/for_packagers/linux/google-cloud-cli_596.0.1.orig_amd64.tar.gz
