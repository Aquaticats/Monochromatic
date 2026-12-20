# How Google Cloud's active account and region are resolved (2026-12-20)

State on 2026-12-20:
unapproved and non-final.
One Pi run wrote,
ran and checked this record;
no independent reviewer checked it.
It records what Google's documentation,
the installed Cloud SDK source,
Starship 1.28.0's source and a run show,
and recommends no choice.
It closes the line "How Google Cloud's active account and region are resolved."
in [the async-prompt design][design],
section `Not decided`.
Open:
the owner's choice of which of the differences under `Where Starship and gcloud differ`
the prompt program should follow.
The account and region read on this machine are written `<account>` and `<region>` here.

## Sources read

Google Cloud documentation:

- [Managing gcloud CLI configurations][gcp-configurations] says configurations are stored
  in `~/.config/gcloud` on MacOS and Linux or `%APPDATA%\gcloud` on Windows,
  `CLOUDSDK_CONFIG` changes that directory,
  and `--configuration` or `CLOUDSDK_ACTIVE_CONFIG_NAME` selects the active configuration.
- [Managing gcloud CLI properties][gcp-properties] says flags override properties
  and each property has an environment variable named `CLOUDSDK_SECTION_NAME_PROPERTY_NAME`.
- [gcloud topic configurations][gcp-topic-configurations] says only one configuration is active,
  lists the built-in `NONE` configuration,
  gives the valid name pattern `^[a-z][-a-z0-9]*$`,
  and says configuration data is typically in `~/.config/gcloud`,
  overridden by `CLOUDSDK_CONFIG`.
- [gcloud topic startup][gcp-topic-startup] repeats `CLOUDSDK_ACTIVE_CONFIG_NAME`
  and the `CLOUDSDK_SECTION_PROPERTY` environment variable form.

Installed Cloud SDK source:
Google Cloud SDK 596.0.1 with core component 2026.12.17,
at `/opt/google-cloud-cli`.

Starship source:
tag `v1.28.0`,
commit `ba231256a`,
at `https://github.com/starship/starship`.
`/usr/bin/starship --version` reports `starship 1.28.0`,
tag `v1.28.0`,
commit hash `ba231256a`.

## What decides the active configuration in the Cloud SDK

The configuration directory is resolved in this order:

- `CLOUDSDK_CONFIG` when it is set to a nonempty value.
- `~/.config/gcloud` on a non-Windows system when `CLOUDSDK_CONFIG` is unset or empty.
- `%APPDATA%\gcloud` on Windows when that variable is set,
  otherwise `%SystemDrive%\gcloud`.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/config.py:232-254`.

The active configuration name is resolved in this order:

- The `--configuration` flag on the gcloud invocation.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/calliope/cli.py:607-617`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:75-148`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/__init__.py:52-56`.
- The `CLOUDSDK_ACTIVE_CONFIG_NAME` environment variable.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:494-521`.
- The contents of `active_config` in the configuration directory.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:524-555`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/config.py:417-426`.

When none of those names a configuration,
gcloud creates the `default` configuration,
migrates a legacy `properties` file into it when that file exists,
and writes `active_config`.
Source:
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:465-491`,
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:612-681`.

A configuration's properties file is `configurations/config_<name>` under the configuration directory.
Source:
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:29-37`,
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:558-575`.
The reserved name `NONE` has no properties file.
Source:
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:29-31`,
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:572-575`.

## How the Cloud SDK resolves the account and compute region

Each gcloud property is resolved in this order:

- A per-invocation flag stored in the property invocation stack.
- The property's environment variable.
- The properties file.
- Callbacks,
  then a default when the property defines one.

Sources:
`/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/parsers.py:199-241`,
`/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/parsers.py:167-196`,
`/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/parsers.py:121-164`,
`/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/types.py:431-470`.

The property environment variable name is `CLOUDSDK_<SECTION>_<NAME>` in uppercase.
Source:
`/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/types.py:596-606`.

For `core/account`:

- The flag is the global `--account` flag.
  Source:
  `/opt/google-cloud-cli/lib/surface/__init__.py:58-64`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/calliope/property_actions.py:25-64`.
- The environment variable is `CLOUDSDK_CORE_ACCOUNT`.
- The file value is `[core] account` in the active configuration file.
- The property defines no callback and no default.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/sections/core.py:46-52`.

For `compute/region`:

- Some compute commands map their `--region` flag to this property.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/command_lib/compute/flags.py:188-197`.
  `gcloud config get-value` has no global `--region` flag to set it.
- The environment variable is `CLOUDSDK_COMPUTE_REGION`.
- The file value is `[compute] region` in the active configuration file.
- The property defines no callback and no default.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/sections/compute.py:44-53`.

The properties file set is loaded as the installation-wide `properties` file from the SDK root first,
then the active configuration's file.
A later file overwrites a value from an earlier file in the same section and key.
Source:
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:432-449`,
`/opt/google-cloud-cli/lib/googlecloudsdk/core/config.py:396-405`,
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/properties_file.py:41-68`.
The installation-wide file on this machine is `/opt/google-cloud-cli/properties`,
which sets only `[core] disable_usage_reporting`.

Properties files are parsed with Python's `configparser.ConfigParser`.
Source:
`/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/properties_file.py:91-107`.

`gcloud config get-value` is an alias for `gcloud config get`.
Source:
`/opt/google-cloud-cli/lib/surface/config/get_value.py:22-24`.
It chooses the active configuration with `ConfigurationStore.ActiveConfig()`,
which asks to create the default when none exists,
then reads one property with validation.
Source:
`/opt/google-cloud-cli/lib/surface/config/get.py:61-91`.
When the value is empty,
it writes `(unset)` to standard error and leaves the returned value empty.
Source:
`/opt/google-cloud-cli/lib/surface/config/get.py:75-85`.

## What Starship 1.28.0's gcloud module reads and when it shows

Starship takes the configuration directory from `CLOUDSDK_CONFIG` when the variable is present,
otherwise `~/.config/gcloud` from the home directory.
On every platform it builds the same `home/.config/gcloud` path.
Source:
`src/modules/gcloud.rs:63-71`,
`src/context/mod.rs:528-535`,
`src/utils/mod.rs:887-889`.

Starship resolves the active configuration name in this order:

- `CLOUDSDK_ACTIVE_CONFIG_NAME` when the variable is present,
  including an empty value.
- The first line of `active_config` in the configuration directory.

Source:
`src/modules/gcloud.rs:73-82`,
`src/utils/env.rs:29-31`.
It then uses `configurations/config_<name>`.
Source:
`src/modules/gcloud.rs:54-61`.
It reads that file with the `rust-ini` crate,
`Ini::load_from_file`.
Source:
`src/modules/gcloud.rs:30-34`,
`Cargo.toml:76`.

Starship's variables come from:

- `[core] account` in the active configuration file,
  split at the first `@` into the `$account` local part and `$domain` remainder.
  Source:
  `src/modules/gcloud.rs:36-41`,
  `src/modules/gcloud.rs:110-118`.
- `[compute] region` from `CLOUDSDK_COMPUTE_REGION` when present,
  otherwise `[compute] region` in the active configuration file,
  then mapped through configured `region_aliases`.
  Source:
  `src/modules/gcloud.rs:48-51`,
  `src/modules/gcloud.rs:119-130`.
- `[core] project` from `CLOUDSDK_CORE_PROJECT` when present,
  otherwise `[core] project` in the active configuration file,
  then mapped through configured `project_aliases`.
  Source:
  `src/modules/gcloud.rs:43-46`,
  `src/modules/gcloud.rs:131-142`.
- The active configuration name itself as `$active`.
  Source:
  `src/modules/gcloud.rs:143`.

It reads no other file,
does not read the installation-wide `properties` file,
and reads no environment variable for the account.

The module shows when all of these hold:

- The module is not disabled in the Starship configuration.
  Source:
  `src/configs/gcloud.rs:21-32`.
- `detect_env_vars` passes.
  The default list is empty,
  which passes,
  and a configured list requires at least one listed variable to be present
  and no negated one to be present.
  Source:
  `src/modules/gcloud.rs:88-90`,
  `src/context/mod.rs:262-288`,
  `src/configs/gcloud.rs:21-32`.
- The active configuration name is resolved.
  An absent `CLOUDSDK_ACTIVE_CONFIG_NAME` and an absent or empty `active_config` gives no name,
  so the module returns nothing.
  Source:
  `src/modules/gcloud.rs:54-61`,
  `src/modules/gcloud.rs:73-82`,
  `src/modules/gcloud.rs:92`.
- The resolved name is not `NONE`.
  Source:
  `src/modules/gcloud.rs:94-96`.

If the name is resolved and is not `NONE` but its configuration file is missing or has no account or region,
the module is still returned and rendered with whatever its format has,
which under the default format is the constant symbol text.
Source:
`src/modules/gcloud.rs:84-157`,
`src/configs/gcloud.rs:24`.

## Where Starship and gcloud differ

Each case here comes from the source lines cited;
the fixture run in section `What the run showed` exercised the cases marked `run`.

- **The account environment variable.**
  gcloud checks `CLOUDSDK_CORE_ACCOUNT` before the configuration file.
  Starship ignores that variable and reads only `[core] account` from the file.
  With `CLOUDSDK_CORE_ACCOUNT=env@example.com` and file account `file@example.com`,
  gcloud reports `env@example.com` while Starship shows `file@example.com` (run).
  With `CLOUDSDK_CORE_ACCOUNT=` set empty,
  gcloud reports `(unset)` while Starship shows the file account (run).
  With no file account,
  gcloud reports the environment account and Starship has none.
- **Per-invocation flags.**
  `gcloud --account=flag@example.com config get-value account` reports `flag@example.com`,
  while Starship reads the file account (run).
  `--configuration` also selects another configuration for one gcloud invocation only,
  which Starship cannot see because it has no command line.
  Source for the flag stack:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/parsers.py:214-225`,
  `/opt/google-cloud-cli/lib/surface/__init__.py:58-64`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:75-148`.
- **The installation-wide properties file.**
  gcloud loads `$SDK_ROOT/properties` before the active configuration file.
  Starship reads only the active configuration file.
  If the installation file sets `core/account` or `compute/region` and the active
  configuration file does not override it,
  gcloud reports the installation value while Starship shows none or its own file value.
  On this machine that installation file sets neither.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:432-449`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/config.py:396-405`,
  `src/modules/gcloud.rs:30-34`.
- **Empty `CLOUDSDK_ACTIVE_CONFIG_NAME`.**
  gcloud treats an empty value as absent and falls back to `active_config`.
  Starship treats the variable as present with an empty value,
  looks for `configurations/config_`,
  and shows no account or region.
  In the fixture run gcloud reported the file account while Starship showed only its symbol.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:506-521`,
  `src/modules/gcloud.rs:73-82`,
  `src/utils/env.rs:29-31`.
- **Empty `CLOUDSDK_CONFIG`.**
  gcloud treats an empty value as absent and uses `~/.config/gcloud`.
  Starship converts the present empty value to an empty path,
  so it looks under the current working directory.
  In the fixture run gcloud read the home configuration while Starship showed
  nothing because no matching relative path existed.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/config.py:242-254`,
  `src/modules/gcloud.rs:63-71`.
- **An `active_config` file ending with a newline.**
  gcloud reads the whole file content as the name,
  so the name includes the newline,
  and its configuration file path becomes `config_<name>` with that newline.
  Python's `$` accepts the trailing newline in the name check,
  so gcloud keeps the name and reports no properties from the missing file.
  Starship reads the first line with `.lines().next()`,
  drops the newline,
  and reads the configuration named on that line.
  In the fixture run,
  with `active_config` holding `other` and a newline,
  Starship showed the `other` configuration's account
  while gcloud reported `(unset)`.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:524-555`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:558-575`,
  `src/modules/gcloud.rs:75-80`.
- **An invalid `active_config` name.**
  gcloud validates the whole file against its name rule,
  removes an invalid `active_config` file,
  and falls back to creating the default configuration.
  Starship does not validate the name and uses the first line verbatim.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:524-555`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:612-646`,
  `src/modules/gcloud.rs:73-82`.
- **A legacy `~/.config/gcloud/properties` file with no named configuration.**
  gcloud creates the default configuration by migrating that file when no configurations exist,
  and `gcloud config get-value` forces that creation.
  Starship requires `active_config` to be present and never reads the legacy file,
  so before gcloud runs Starship shows nothing while gcloud reports the migrated values.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:465-491`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:612-681`,
  `/opt/google-cloud-cli/lib/surface/config/get.py:61-62`,
  `src/modules/gcloud.rs:54-61`,
  `src/modules/gcloud.rs:73-82`.
- **Region aliases in Starship configuration.**
  Starship maps the resolved region through `region_aliases` before showing it.
  gcloud reports the configuration or environment value unchanged.
  In the fixture run,
  with an alias for the file region,
  Starship showed `alias-region` while gcloud reported `file-region`.
  Source:
  `src/modules/gcloud.rs:119-130`.
- **Starship splits the account at the first `@`.**
  `$account` is the local part and `$domain` is the remainder.
  The default format joins them as `$account(@$domain)`,
  which reconstructs the address when an `@` is present,
  but a custom format that uses only `$account` shows a different string from the value gcloud reports.
  An account without `@` becomes the whole `$account` and has no `$domain`.
  Source:
  `src/modules/gcloud.rs:36-41`,
  `src/modules/gcloud.rs:110-118`,
  `src/configs/gcloud.rs:24`.
- **Windows configuration directory.**
  Without `CLOUDSDK_CONFIG`,
  gcloud uses `%APPDATA%\gcloud` on Windows,
  while Starship uses `~/.config/gcloud` on every platform.
  Starship can therefore show none or another account and region on Windows.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/config.py:245-254`,
  `src/modules/gcloud.rs:63-71`.
- **The `NONE` configuration agrees on absence.**
  Starship hides the module for `NONE`.
  gcloud has no properties file for `NONE` and reports no account or region,
  with `(unset)` on standard error.
  Source:
  `src/modules/gcloud.rs:94-96`,
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/named_configs.py:572-575`,
  `/opt/google-cloud-cli/lib/surface/config/get.py:75-85`.

## What the run showed

The check on this machine ran on 2026-12-20 with installed Google Cloud SDK 596.0.1 and `/usr/bin/starship` 1.28.0.
The variables `CLOUDSDK_CONFIG`,
`CLOUDSDK_ACTIVE_CONFIG_NAME`,
`CLOUDSDK_CORE_ACCOUNT` and `CLOUDSDK_COMPUTE_REGION` were unset in the shell that ran the check.

One command read the files alone:
the installation file `/opt/google-cloud-cli/properties`
followed by the active configuration file under `~/.config/gcloud`,
using the active configuration file read from `active_config`.
The same command ran `gcloud config get-value account` and `gcloud config get-value compute/region`,
captured their output,
and printed only whether the file reading equaled each command's output.
Its complete output was:

```text
# check output; values from the owner's configuration were not printed
account_equal=True
region_equal=True
```

The account and region on this machine are `<account>` and `<region>`.
The check printed neither value.

The fixture run used disposable configuration directories with made-up values,
files and environment variables,
and no owner configuration.
It showed these outcomes:

- Active configuration file with account `file@example.com` and region `file-region`:
  gcloud reported `file@example.com` and `file-region`;
  Starship showed `file@example.com(file-region)`.
- `CLOUDSDK_CORE_ACCOUNT=env@example.com` with the same file:
  gcloud reported `env@example.com`;
  Starship showed the file account.
- `CLOUDSDK_CORE_ACCOUNT=` set empty with the same file:
  gcloud printed no value and `(unset)` on standard error;
  Starship showed the file account.
- `CLOUDSDK_COMPUTE_REGION=env-region` with the same file:
  both reported `env-region`.
- `--account=flag@example.com`:
  gcloud reported `flag@example.com`;
  Starship showed the file account.
- `region_aliases` mapping `file-region` to `alias-region`:
  Starship showed `alias-region`;
  gcloud reported `file-region`.
- `CLOUDSDK_ACTIVE_CONFIG_NAME=other` with a second configuration holding `other@example.com` and `other-region`:
  both reported the second configuration's account and region.
- `CLOUDSDK_ACTIVE_CONFIG_NAME=` set empty:
  gcloud reported the file account;
  Starship showed only its symbol and no account or region.
- `CLOUDSDK_CONFIG=` set empty in a directory with no relative configuration:
  gcloud reported the account from the home configuration;
  Starship produced no module output.
- `active_config` holding `other` followed by a newline:
  Starship showed `newline@example.com` from `config_other`;
  gcloud printed an active configuration name containing a newline and reported no value.
- `active_config` holding `NONE`:
  Starship produced no module output;
  gcloud printed no value.
- `active_config` naming `default` with no `config_default` file:
  Starship rendered the constant symbol text with no account or region;
  gcloud reported no value.
- `[gcloud] detect_env_vars = ["SOME_TEST_VAR"]` with the variable unset:
  Starship produced no module output;
  with the variable set,
  Starship rendered the module.

## Limits

- The check on this machine compared equality only,
  because the account is the owner's email address.
  It did not expose either value.
  Mismatch behavior was shown only with disposable fixtures and made-up values.
- The fixtures were run once each.
  No timing measurement was made.
- No Windows or macOS check ran.
  The Windows directory statement rests on the source lines cited.
- Only Google Cloud SDK 596.0.1 on this machine and Starship 1.28.0 were read
  and run.
  Other SDK releases and Starship releases were not checked.
- No fixture tested an installation-wide `properties` file that sets `core/account` or `compute/region`,
  because that file lives in the SDK root outside the fixture.
  That difference rests on the source lines cited.
- No fixture tested malformed properties files or values containing `%`.
  gcloud parses properties files with Python `configparser`,
  while Starship uses `rust-ini`.
  Source:
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/configurations/properties_file.py:91-107`,
  `src/modules/gcloud.rs:30-34`.
- Automatically switching the active configuration with a tool such as `direnv` was not run.
  A tool that sets `CLOUDSDK_ACTIVE_CONFIG_NAME` follows the environment behavior cited.

[design]: ../async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[gcp-configurations]: https://docs.cloud.google.com/sdk/docs/configurations
[gcp-properties]: https://docs.cloud.google.com/sdk/docs/properties
[gcp-topic-configurations]: https://docs.cloud.google.com/sdk/gcloud/reference/topic/configurations
[gcp-topic-startup]: https://docs.cloud.google.com/sdk/gcloud/reference/topic/startup
