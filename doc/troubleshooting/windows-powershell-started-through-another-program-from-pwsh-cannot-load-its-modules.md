# Windows PowerShell started through another program from a `pwsh` step cannot load its modules

Written by Claude on 2026-12-24.
Unapproved.

## Symptom

A test that starts `powershell.exe` on a GitHub Windows runner fails,
although the same script works from a terminal:

```text
# job log of run 51689005249, step "Test the selected Windows firewall crates"
PowerShell failed: New-SelfSignedCertificate : Cannot find drive. A drive with the name 'Cert' does not exist.
    + CategoryInfo          : ObjectNotFound: (Cert:String) [New-SelfSignedCertificate], DriveNotFoundException
    + FullyQualifiedErrorId : DriveNotFound,Microsoft.CertificateServices.Commands.NewSelfSignedCertificateCommand
```

The tests were `signature_windows::tests::certificate_without_organization_uses_common_name`
and `signature_windows::tests::signature_check_shares_file_with_writer_and_deleter`
of `package/windows-firewall/windows-access-rust`.
The chain was:
the step's shell `pwsh` (PowerShell 7),
`node`,
`cargo`,
`cargo-nextest`,
the test program,
`powershell.exe` (Windows PowerShell 5.1).

## Root cause

PowerShell 7 puts its own module folders first in the `PSModulePath` of its process.
It takes them out again only for a program it starts itself whose name is `powershell.exe` or `powershell_ise.exe`
([NativeCommandProcessor.cs](https://github.com/PowerShell/PowerShell/blob/d81a58a5e0863fd40f152eb65fad7c8e4a74a8da/src/System.Management.Automation/engine/NativeCommandProcessor.cs#L743-L752)):

```cs
// src/System.Management.Automation/engine/NativeCommandProcessor.cs, lines 743 to 748 of PowerShell v7.6.11
string commandPath = this.Path.ToLowerInvariant();
if (commandPath.EndsWith("powershell.exe") || commandPath.EndsWith("powershell_ise.exe"))
{
    // if starting Windows PowerShell, need to remove PowerShell specific segments of PSModulePath
    string psmodulepath = ModuleIntrinsics.GetWindowsPowerShellModulePath();
    startInfo.Environment["PSModulePath"] = psmodulepath;
```

A program in between,
`node` here,
gets the unchanged variable and hands it to its own children.
Windows PowerShell then finds PowerShell 7's modules first and cannot load them,
so the module that provides the `Cert:` drive is missing.

Microsoft documents this as intended,
with the remedy,
in [about_PSModulePath, "Starting Windows PowerShell from PowerShell 7"](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_psmodulepath#:~:text=This%20modification%20only%20applies%20to%20Windows%20PowerShell%20processes%20that%20PowerShell%207%20starts%20directly):
remove `PSModulePath` from the environment of the program in between,
and Windows PowerShell makes its own value when it starts.

## Verification

- Failing:
  [run 51689005249](https://github.com/Aquaticats/Monochromatic/actions/runs/51689005249),
  runner image `windows-2025-vs2026` 20261213.340.1,
  PowerShell 7.6.11 by that image's list of installed software.
  Both tests failed with the message in "Symptom".
- Passing with the workaround:
  [run 51693217456](https://github.com/Aquaticats/Monochromatic/actions/runs/51693217456) on the same kind of runner,
  where both tests passed.
  The step's shell was still `pwsh`.
- No smaller harness was run:
  this machine has no Windows,
  and a hosted runner costs minutes.

## Workaround

`package/monorepo-task/core-exec/src/ci-push-checks-windows-crate-tests-changed.ts` deletes `PSModulePath`
from its own environment before it starts anything.

The cost:
a Windows PowerShell that this step starts sees only its default module folders,
so a module installed in a folder that only `PSModulePath` names would not be found by name.
No test of the crates uses one.

Remove it when the step no longer runs under `pwsh`,
or when PowerShell stops handing its folders on.

## What does not work

- Relying on PowerShell's own cleanup:
  it covers only a `powershell.exe` that `pwsh` starts itself,
  as the source in "Root cause" shows.

Not tried:
`shell: cmd` or `shell: bash` on the step,
which would keep `pwsh` out of the chain.
A later edit of the step's shell would bring the failure back without a word,
so the program that starts the tests removes the variable itself.

## Upstream filing decision

Nothing to file.
No file under `.out-of-scope/` covers PowerShell.
`gh search issues --repo PowerShell/PowerShell` for "PSModulePath powershell.exe child process",
"Cert drive does not exist PSModulePath" and "PSModulePath Windows PowerShell inherited" returned nothing on 2026-12-24.

- Upstream's fault:
  no. The behavior and its remedy are documented.
- Can upstream fix it:
  not for a program between the two without changing what every child process inherits.
- Is the use supported:
  yes,
  with the documented remedy.
- Would they welcome a report:
  not checked,
  since there is nothing to report.
- Likely to be fixed:
  not checked.
- Prototype:
  none.
