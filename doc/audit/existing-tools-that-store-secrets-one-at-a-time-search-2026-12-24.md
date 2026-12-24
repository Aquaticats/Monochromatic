# Existing tools that store secrets one at a time, search of 2026-12-24

## Who made this page

DeepSeek searched and wrote it on 2026-12-24,
through Pi.
As the owner asked,
its findings were not rechecked.
Claude added only this section.
Shell loading,
rules per folder and rules per program were asked for after the search began,
so no tool here was judged on them.

## What was looked for

Five requirements were tested,
plus open source and no desktop session needed.

- Requirement 1:
  no network by default,
  no update check on `--version` or another command,
  and no telemetry.
  A remote the user configured is allowed.
- Requirement 2:
  a command reads one named secret and prints only that one.
- Requirement 3:
  a command sets or replaces one named secret from a hidden prompt or standard input.
  It shows neither the old value nor any other secret.
- Requirement 4:
  a command removes one named secret without showing any secret.
- Requirement 5:
  reading or changing one secret leaves the other secrets encrypted.
  Decrypting every entry to answer one read fails this.

Every judgement comes from the source and documentation read through a `--depth 1` clone.
No tool was installed or run.
A tool is dropped at the first requirement it fails,
or put in the shortlist when a requirement is not settled.

## Fitting tools

### pass, zx2c4/password-store

- Language:
  Bash.
- License:
  GPL-2.0-or-later (`COPYING`).
- Last commit:
  2026-10-27.
  Last release:
  tag 1.7.4 from 2021-06-11,
  and no GitHub release entry.
- Platforms:
  Linux and other Unix systems with Bash and GNU getopt;
  no Windows path.
- Store and key:
  one file per entry at `~/.password-store/<name>.gpg`;
  keys in the GPG keyring.
- Names readable:
  yes,
  the file names carry them.
- Swapped entry:
  a file swapped with another entry unlocks as the other entry;
  nothing binds name to content.
- Deleted entry:
  a read only reports not found;
  no record detects the deletion.
- Requirement 1:
  `src/password-store.sh:250` `cmd_version` only prints text.
  A search of the script found no `curl`,
  `wget` or HTTP call.
- Requirement 2:
  `src/password-store.sh:377` `cmd_show` runs `$GPG -d` on the one `$passfile`.
- Requirement 3:
  `src/password-store.sh:456` reads the password with hidden `read -s`,
  and `-m` reads stdin at line 449.
- Requirement 4:
  `src/password-store.sh:555` `cmd_delete` removes the one named file.
- Requirement 5:
  one `.gpg` file per entry,
  and `cmd_show` opens only that file (line 377).

### ks, qntx/ks

- Language:
  Rust.
- License:
  MIT OR Apache-2.0 (`LICENSE-MIT`,
  `LICENSE-APACHE`).
- Last commit:
  2026-12-24.
  Last release:
  v0.8.2 from 2026-11-09.
- Platforms:
  release archives for aarch64 macOS,
  Linux gnu and Windows msvc.
- Store and key:
  one age file per entry under the vault (`docs/index.mdx:22`);
  identity in `~/.ks/.identity.age`.
- Names readable:
  yes,
  file paths show them (`docs/security.mdx:22` states names are visible by design).
- Swapped entry:
  refused because the decrypted header must name the path (`crates/ks/src/entry.rs:164`).
- Deleted entry:
  not noticed;
  `docs/security.mdx` lists rollbacks under "not guaranteed".
- Requirement 1:
  no network crate in the workspace manifests;
  the agent uses a local Unix socket.
- Requirement 2:
  `crates/ks-cli/src/commands/show.rs:20` fetches one entry and prints it.
- Requirement 3:
  `crates/ks-cli/src/commands/set.rs:43` asks with a hidden cliclack prompt,
  or reads stdin at line 48 and 31.
- Requirement 4:
  `crates/ks-cli/src/commands/rm.rs:20` removes the one entry.
- Requirement 5:
  `crates/ks/src/vault.rs:453` decrypts a single entry file;
  a size check and header check run first.

### dotsecenv, dotsecenv/dotsecenv

- Language:
  Go.
- License:
  Apache-2.0 (`LICENSE`).
- Last commit:
  2026-12-23.
  Last release:
  v0.15.1 from 2026-12-22.
- Platforms:
  release assets for Linux and Darwin only;
  no Windows binary among the assets.
- Store and key:
  append-only signed JSON lines at `.dotsecenv/vault` or `~/.local/share/dotsecenv/vault`;
  key in the GPG keyring.
- Names readable:
  yes,
  the JSON records carry the key.
- Swapped entry:
  detected,
  because the hash and signature cover the key and the ciphertext (`pkg/dotsecenv/vault/secret.go:26`).
- Deleted entry:
  a deletion marker is signed;
  removing or rolling back the file is outside its checks.
- Requirement 1:
  a search found no `net/http` outside vendored code;
  no update check was found.
- Requirement 2:
  `internal/cli/secret.go:633` decrypts the one requested value with the GPG agent,
  and line 673 prints only it.
- Requirement 3:
  `internal/cli/secret.go:177` `SecretPut` reads stdin or a hidden terminal prompt (lines 884-896).
- Requirement 4:
  `internal/cli/secret.go:389` `SecretForget` appends a deletion marker for the one key.
- Requirement 5:
  each value has its own GPG ciphertext in the JSON record;
  `SecretGet` decrypts one value (line 633).

### rpass-cli, rxtsel/rpass-cli

- Language:
  Rust.
- License:
  MIT (`LICENSE`).
- Last commit:
  2026-10-28.
  Last release:
  v0.1.19 from 2026-10-29.
- Platforms:
  releases for Linux,
  macOS and Windows.
- Store and key:
  pass-compatible `~/.password-store/<entry>.gpg`;
  key in the GPG keyring.
- Names readable:
  yes,
  the file names carry them.
- Swapped entry:
  a file swapped with another entry decrypts as the other entry;
  no name check.
- Deleted entry:
  a read only reports not found.
- Requirement 1:
  no network crate or HTTP call found in `src`;
  `--version` is clap's version action (`src/cli.rs:37`).
- Requirement 2:
  `src/password_store/show_entry.rs:36` decrypts the one entry file,
  and line 667 prints its content.
- Requirement 3:
  `src/cli.rs:1011` uses `rpassword` hidden prompts twice,
  or stdin at lines 1004,
  1028 and 1068.
- Requirement 4:
  `src/password_store/remove_entry.rs:28` deletes the one entry file after confirmation.
- Requirement 5:
  one GPG file per entry,
  and `ShowEntry` decrypts only that file (line 36).

### prs, timvisee/prs

- Language:
  Rust.
- License:
  GPL-3.0 (`LICENSE`).
- Last commit:
  2026-12-13.
  Last release:
  v0.5.9 from 2026-09-15.
- Platforms:
  releases for Linux,
  and documentation lists macOS and Windows support.
- Store and key:
  one GPG file per secret;
  key in the GPG keyring.
- Names readable:
  yes,
  the entry path is the file path.
- Swapped entry:
  no name binding,
  so a swapped file reads as the other secret.
- Deleted entry:
  not noticed beyond the missing file.
- Requirement 1:
  no HTTP client,
  update check or telemetry call found in the crate.
- Requirement 2:
  `cli/src/action/show.rs:49` decrypts the one `secret.path` and prints it.
- Requirement 3:
  `cli/src/action/add.rs:56` reads the value from stdin with `--stdin`;
  otherwise it opens an editor.
- Requirement 4:
  `cli/src/action/remove.rs:57` deletes the one selected secret.
- Requirement 5:
  GPG encrypts one secret file per entry;
  `show` decrypts one file (line 49).

### sekrt, alberto-rota/sekrt

- Language:
  Python 3.11 or newer.
- License:
  MIT (`pyproject.toml`).
- Last commit:
  2026-10-08.
  Last release:
  v0.4.0 from 2026-09-23,
  with no release assets listed.
- Platforms:
  Linux and macOS;
  the terminal code uses `termios`,
  `/dev/tty` and `/dev/shm`,
  and no Windows path.
- Store and key:
  one `.skr` file per entry under `~/.local/share/sekrt`;
  key derived from the passphrase,
  with an optional session cache.
- Names readable:
  yes,
  the relative file name is the entry name.
- Swapped entry:
  refused,
  because AES-GCM uses the entry name as additional data (`src/sekrt/vault.py:262,281`).
- Deleted entry:
  not noticed by reads.
- Requirement 1:
  no request,
  telemetry or update call in `add`,
  `get`,
  `rm` or `vault.py`.
  `envtools.py:172-189` probes a remote URL only for `sekrt env push` and `env pull`.
- Requirement 2:
  `src/sekrt/cli.py:760` `get` reads one entry and line 783 prints the value only.
- Requirement 3:
  `src/sekrt/cli.py:732` prompts with `hide_input=True` and confirmation.
  `vault.write` at line 267 rewrites the one file without reading the old value.
- Requirement 4:
  `src/sekrt/cli.py:979` `rm` deletes the one entry file at `vault.py:288`.
- Requirement 5:
  `vault.py:258` reads one `.skr` file and decrypts only it.

### dugout, usemantle/dugout

- Language:
  Rust.
- License:
  MIT OR Apache-2.0 (`LICENSE-MIT`).
- Last commit:
  2026-02-20.
  Last release:
  v0.1.10 from 2026-02-20.
- Platforms:
  releases for Linux,
  macOS and Windows.
- Store and key:
  `.dugout.toml` holds a map of age ciphertexts;
  identity in `~/.dugout/keys` or macOS Keychain.
  Headless use needs `DUGOUT_NO_KEYCHAIN=1` and `DUGOUT_IDENTITY` (`README.md:154-166,270-282`).
- Names readable:
  yes,
  map keys are in clear text.
- Swapped entry:
  not detected;
  age ciphertext carries no name binding.
- Deleted entry:
  not noticed by reads.
- Requirement 1:
  no `reqwest`,
  `ureq` or HTTP client found;
  KMS files run only when KMS is configured.
- Requirement 2:
  `src/core/vault.rs:260` `get` decrypts one map value and `src/cli/secrets/mod.rs:40` prints it plain.
- Requirement 3:
  `src/cli/add.rs:20-30` reads stdin on a pipe or a hidden `dialoguer::Password` prompt.
- Requirement 4:
  `src/cli/secrets/mod.rs:45` and `src/core/vault.rs:281` remove one key.
- Requirement 5:
  `vault.rs:239` encrypts one value,
  and `get` decrypts one value at line 266.

### gman, Dark-Alex-17/gman

- Language:
  Rust.
- License:
  BSD-3-Clause (`LICENSE`).
- Last commit:
  2026-08-15.
  Last release:
  v0.5.0 from 2026-06-02.
- Platforms:
  releases for Linux,
  macOS and Windows.
- Store and key:
  `~/.config/gman/vault.yml` maps names to XChaCha20-Poly1305 envelopes;
  key from a hidden password prompt or `~/.gman_password`.
- Names readable:
  yes,
  `vault.yml` keys are clear.
- Swapped entry:
  not detected;
  the envelope's AAD covers only the header and KDF parameters (`src/providers/local.rs:442-445`).
- Deleted entry:
  not noticed by reads.
- Requirement 1:
  no HTTP client or update call found for the local provider;
  other providers run only when selected.
- Requirement 2:
  `src/bin/gman/main.rs:185` prints the one secret returned by `get_secret`.
- Requirement 3:
  `src/bin/gman/main.rs:159-160` reads the value from stdin;
  `local.rs:117` encrypts one value.
- Requirement 4:
  `src/bin/gman/main.rs:200` deletes one key;
  `local.rs:162-175` rewrites the map without that key.
- Requirement 5:
  `local.rs:104-111` loads one envelope and decrypts one value.

### binpass, 71g3pf4c3/binpass

- Language:
  Go.
- License:
  MIT (`LICENSE`).
- Last commit:
  2026-10-04.
  Last release:
  v0.2.0 from 2026-10-04.
- Platforms:
  releases for Linux,
  macOS and Windows.
- Store and key:
  pass-style store with one `.gpg` or `.age` file per entry;
  key in GPG or age identity.
- Names readable:
  yes,
  the store path is the name.
- Swapped entry:
  no name binding in the ciphertext,
  so a swapped same-key file reads as the other entry.
- Deleted entry:
  not noticed by reads.
- Requirement 1:
  no network call on `show`,
  `insert`,
  `rm` or `--version`.
  `audit` calls the HIBP API with a five-character hash prefix unless `--no-hibp` is given (`internal/cli/audit.go:28-41`).
- Requirement 2:
  `internal/cli/show.go:69` fetches one entry;
  lines 94 and 101 print only that entry.
- Requirement 3:
  `internal/cli/insert.go:71` uses hidden `term.ReadPassword`,
  or stdin with `-m`,
  `-e`,
  or a pipe (lines 57-75,
  99-109).
- Requirement 4:
  `internal/cli/manage.go:60` removes one entry through `store.Remove`.
- Requirement 5:
  `pkg/store/store.go:152,180` read and write one backend file per entry;
  `show` decrypts one (show.go:69).

### keeper, agberohq/keeper

- Language:
  Go.
- License:
  MIT (`LICENSE`).
- Last commit:
  2026-04-11.
  Last release:
  v0.0.2 from 2026-04-07.
- Platforms:
  releases for Linux,
  macOS and Windows.
- Store and key:
  a bbolt database,
  default `keeper.db` or `--db` or `KEEPER_DB`;
  master key from Argon2id over the passphrase.
- Names readable:
  bucket keys are the secret names;
  policy bucket names are hashed (`README.md` "Policy bucket keys are hashed").
- Swapped entry:
  not detected;
  the cipher encrypts with nil AAD (`pkg/crypt/chacha.go:76`).
- Deleted entry:
  not noticed by reads.
- Requirement 1:
  the standalone CLI has no update check or HTTP client;
  the HTTP handler package is a separate library.
- Requirement 2:
  `keeper.go:1032` reads one key and decrypts one ciphertext at line 1109.
  `x/keepcmd/commands.go:153` prints the label and value.
- Requirement 3:
  in the REPL,
  `set <key>` without a value reads a hidden prompt (`cmd/keeper/repl.go:157-163`).
  The one-shot `keeper set` takes the value as an argument or from `--file` (commands.go:163-182).
- Requirement 4:
  `keeper.go:1317` removes one key;
  `commands.go:208` prints only a success line.
- Requirement 5:
  `keeper.go:1092-1114` reads and decrypts one record from the database;
  other values stay ciphertext.

### symvault, danieljustus/OpenPass

- Language:
  Rust.
- License:
  Apache-2.0 (`LICENSE`).
- Last commit:
  2026-12-21.
  Last release:
  v0.29.0 from 2026-12-14.
- Platforms:
  Linux CLI and macOS arm64;
  Windows is unsupported (`README.md:58`).
- Store and key:
  one `.age` file per entry under `entries/`;
  `identity.age` is the encrypted identity,
  plus a manifest and `.git`.
- Names readable:
  yes in the plain layout (`entries/github.age`);
  the pseudonymized layout hides names behind the encrypted manifest.
- Swapped entry:
  the encrypted entry carries its path,
  which must match the requested path before return (`crates/symvault-store/src/lib.rs:1758-1762`).
- Deleted entry:
  `verify_manifest` reports missing entries,
  while `get` itself reads the named file only.
- Requirement 1:
  no telemetry;
  update checks run only through the `update` command,
  and the doctor update check is a stub (`doctor_commands.rs:1986`).
- Requirement 2:
  `symvault get path.field --print` releases one entry through `ReadSession::release` (`store/src/lib.rs:1663`,
  `vault_commands.rs:333`) and prints the value (`main.rs:5118-5125`).
  Without `--print`,
  a TTY copies to the clipboard by default (`help-get.txt:10,30`).
- Requirement 3:
  `set path.field --stdin-value` reads one line from stdin (`main.rs:6676-6688`),
  otherwise a terminal prompt collects the value (`set_input::read_confirmed_field_value`,
  line 6713).
- Requirement 4:
  `delete path --yes` removes one entry through `write_commands::delete` (`main.rs:6743-6810`).
- Requirement 5:
  `read_entry_snapshot` decrypts only the chosen entry (`store/src/lib.rs:1744-1768` and `2103-2118`);
  the manifest decrypts separately.
  A main vault keeps value approval on for `get` (config.rs:420 allows `value_approval: off` only on an agent vault).

### fnox 1.54.0, from the planning page

- Read earlier on 2026-12-24;
  recorded in
  `doc/planning/the-secret-store-without-sops-reads-and-changes-one-secret-at-a-time.md`.
- The planning page records one age-encrypted value per name in `fnox.toml`,
  with readable names.
- Requirement 1:
  `version`,
  `--version`,
  `get`,
  `set`,
  `list` and `remove` made no connection attempt in a networkless box.
- Requirement 2:
  `fnox get NAME` reads the requested value,
  plus any secret that one refers to.
  With another entry damaged,
  it still read the healthy one.
- Requirement 3:
  `fnox set NAME` takes the value from a hidden prompt or stdin.
- Requirement 4:
  `fnox remove NAME` exists.
- Requirement 5:
  values are encrypted separately and only the requested value is decrypted.
- Swapped entry:
  two entries' ciphertext swapped returned the wrong secret with no message.
- Language,
  license,
  last commit and release dates are not recorded on the planning page.

## Shortlist, requirement not settled

### tinyvault, abdul-hamid-achik/tinyvault

`tvault self-update` fetches from GitHub (`cmd/tvault/cmd/selfupdate.go:26,41`).
The README says builds have no auto-update (`README.md:475`),
and no other `net/http` use was checked for every command.
Requirement 1 is therefore not settled.
The rest looked fitting:
bbolt store with one AES-256-GCM value per secret (`internal/vault/secret.go:38`),
`get` prints one value (`cmd/tvault/cmd/get.go:137`),
`set` reads stdin or a prompt (`cmd/tvault/cmd/set.go:97-110`),
and `delete` removes one key (`internal/vault/secret.go:94`).
The terminal prompt for `set` is not hidden (line 104-110);
the stdin path is the acceptable one.

### passage, from the planning page

The planning page records one age file per secret,
`show`,
`insert` and `rm` acting on one secret,
and no network program in its source.
It does not record where `insert` reads the value,
so requirement 3 is not settled.

## Dropped for a failed requirement

- sops:
  fails requirement 5.
  The planning page records that `--extract` failed when another entry was damaged.
- gopass:
  fails requirement 1.
  `gopass version` checks for updates by default (`updater.check`,
  per the planning page).
- dotenvx:
  fails requirement 1.
  It sends anonymous telemetry unless switched off (planning page).
- PassStore,
  ThomasTheCoder198/PassStore:
  fails requirement 1 as read here.
  `cmd/update.go:26,41` fetches releases from `api.github.com`,
  and releases are Windows-only (`README.md` requirement table).
- impass:
  fails requirement 5.
  The man page says "During retrieval of passwords the database is decrypted and read into memory" (`impass.html`).
- murk,
  interrupted-sh/murk:
  fails requirement 5.
  One decrypted vault is loaded whole (`src/load.rs:312` `decrypt_vault`),
  and `src/github.rs:73` fetches keys over HTTPS.
- passgo,
  FormlessEvoker/passgo:
  fails requirement 5.
  `internal/store/store.go:80-94` decrypts and parses the whole single file on open.
- keyrex,
  spinualexandru/keyrex:
  fails requirement 5.
  `src/vault.rs:561-562` decrypts and parses `vault.dat` whole.
- passli,
  JGoundry/passli:
  fails requirement 5.
  `src/VaultManager.cpp:8-11` decrypts the whole vault in the constructor.
- cubby,
  perlyer/cubby:
  fails requirement 5.
  Each namespace is one age file holding all its secrets (`SECURITY.md:14`,
  `cubby_tool/backend.py:14`).
- gage,
  distillerylabs/gage-rs:
  fails requirement 5.
  Building the name index calls `vault.decrypt_all(identity)` (`crates/gage/src/session.rs:825`).
- passbox,
  gabrielkoerich/passbox:
  fails requirement 5.
  `find` decrypts every file to match a name (`src/store.rs:1126-1135`),
  and `docs/content/design.md:27` says listing names decrypts every file.
- secretant,
  ThinkersJournal/secretant:
  fails requirement 5.
  `FileStore::open_with` unseals the entire payload on open (`src/store.rs:590-617`).
- himitsu,
  darkmatter/himitsu:
  fails requirement 4.
  The CLI command enum has no secret delete (`rust/src/cli/mod.rs:429-535`);
  delete runs only from the TUI (`rust/src/tui/views/secret_viewer.rs:359-367`).
- carved4/go-secrets:
  fails requirement 1.
  Audit logging calls `api.ipify.org`,
  `ifconfig.me` and `icanhazip.com` (`internal/audit/audit.go:175-185`),
  from every `LogEventForVault` (line 45).
- envsec,
  davidnussio/envsec:
  fails the headless requirement.
  Values live in the OS credential store,
  Linux needs an active D-Bus session and keyring daemon (`README.md:70-85`).
- pvs,
  bww/pvs:
  fails the headless requirement.
  The key is held in the OS keyring (`src/main.rs:106`;
  `README.md:18-20` expects Keychain,
  KDE Wallet or GNOME Keyring).
- rune,
  sawsent/rune:
  fails the headless requirement.
  `get` requires a field choice prompt and always copies to the clipboard (`commands/getcmd.py:29-34`),
  and the session daemon listens on localhost TCP (`session/daemon/process.py:113-116`).
- sinduk,
  imShakil/sinduk:
  fails requirement 5.
  Opening a v2 vault materializes a SQLite view by decrypting every record (`sinduk/vault.py:317-337`,
  `sinduk/v2_vault.py:348-369`).
- kpot,
  Shin-R2un/kpot:
  fails requirement 5.
  `cmd/kpot/main.go:811-831` calls `vault.Open` and decodes the whole JSON vault.
- pass.sh,
  nishcola/pass.sh:
  fails requirement 5.
  `src/passsh/storage.py:104-148` decrypts the one ciphertext holding all entries.
- Daisentaur/password-manager:
  fails requirement 5.
  `pw_manager/vault.py:33-36` decrypts the whole vault into the entry map.
- cryptenv,
  itsarraj/cryptenv:
  fails requirement 5.
  The unit is a whole `.env` file encrypted as one age file (`src/main.rs:184-216`).
- josh-stephens/secrets-management:
  fails requirement 5.
  Its script decrypts the whole `credentials.env.age` file (`reference.md:32-33`).
- kiln,
  Thunderbottom/kiln:
  fails requirement 5.
  `SetEnvironmentVar` re-encrypts the entire environment file (`pkg/kiln/kiln.go:113-114`),
  and reads decrypt the whole file (`kiln.go:61-70`).
- mrs,
  andornaut/mrs:
  fails requirement 5.
  The whole vault is decrypted on open (`internal/vault/types.go:100-148`) and edited as one file.
- boxcar,
  sanjaynagpal/boxcar:
  fails requirement 3.
  `inject` takes the value from source files,
  not a hidden prompt or stdin,
  and `extract` writes a file (`internal/cli/cli.go:363-393`).
- privage,
  revelaction/privage:
  fails requirement 3.
  `add credential` generates a random password;
  a chosen value needs `decrypt`,
  an editor,
  then `reencrypt` (`README.md` "Create a credentials file",
  `cmd/privage/add.go:46-88`).
- passlane,
  Northern-Peaks-Development/passlane:
  fails requirement 5.
  `Database::parse` opens and decrypts the whole KDBX vault (`crates/passlane-core/src/vault/keepass_vault.rs:983`).
- keepassc,
  raymontag/keepassc:
  fails requirement 5.
  `self.db.load()` loads the whole KDB database (`keepassc/control.py:1098`).
- pwsafe,
  nsd20463/pwsafe:
  fails requirement 5.
  The database is one Counterpane file with whole-file Blowfish decryption (`pwsafe.cpp:2931,2963`).
- git-secret,
  sobolevn/git-secret:
  fails requirement 5.
  It encrypts whole files with GPG and `reveal` decrypts every hidden file (`src/commands/git_secret_reveal.sh:34-75`).
- blackbox,
  StackExchange/blackbox:
  fails requirement 5.
  It encrypts whole files,
  and its README states the project is abandoned.
- gokey,
  cloudflare/gokey:
  fails requirement 3 and 4.
  It derives passwords on the fly with no stored entries to set or remove (`gokey.1.md:21-24`).
- stash,
  umputun/stash:
  fails requirement 2.
  It is an HTTP key-value server with a web UI;
  its command line only starts or restores the server (`app/main.go:80-84`).
- trousseau,
  oleiade/trousseau:
  fails requirement 5.
  One encrypted JSON `SecretStore` holds a `Data map[string]string` and is decrypted whole (`internal/trousseau/secret_store.go:13-16,51-92`).
- rops,
  gibbz00/rops:
  fails requirement 5.
  It decrypts a whole file map;
  partial retrieval is explicitly rejected (`book/goals.md:40`).
- agebox,
  slok/agebox:
  not read in source;
  search summaries describe whole-file age encryption,
  so it was not carried forward.

## Not judged

Only names,
search snippets or registry rows were seen for these;
no source or documentation was read.
- PyPI names:
  envseal,
  concealer,
  credstore,
  hushvault-cli,
  navig-vault,
  places-env,
  dotenvage,
  emergenv,
  agesecrets,
  cubby-secrets,
  samuel-devvault,
  credbox,
  keyveil,
  basic-password-manager.
- npm names:
  age-encryption,
  encrypted-dotenv,
  dotenv-expand,
  pass-web,
  guld-pass,
  haslo,
  pkout, @rytass/secret,
  secrets-cli,
  vault-cli.
- crates.io names:
  crypta,
  dotlock-bin,
  enprot,
  gate,
  jig-vault,
  monosecret,
  nitor-vault,
  open-envault,
  secretenv,
  secretspec,
  sops-mini,
  sops-mini-cli,
  sourceorrery-cli,
  zeph-vault,
  zerf.
- Repositories or packages named in searches but not cloned or read:
  envx,
  envchain-sops,
  age-operator,
  agesecrets,
  dotenv-encrypt,
  sigil,
  tene,
  places-env,
  nvolt,
  secret-sauce,
  docker-age,
  age-plugin-batchpass,
  ksops.

## Searches run

Each line gives the words,
where they were sent,
and the number of result entries read.

### Web search

- secrets manager command line open source;
  web search (DeepSeek via Pi);
  6 results read.
- age encrypted environment variables;
  web search (DeepSeek via Pi);
  7 results read.
- encrypted dotenv cli;
  web search (DeepSeek via Pi);
  6 results read.
- sops alternative open source;
  web search (DeepSeek via Pi);
  7 results read.
- per-secret encryption command line;
  web search (DeepSeek via Pi);
  9 results read.
- local password store command line;
  web search (DeepSeek via Pi);
  6 results read.
- encrypted key value store command line;
  web search (DeepSeek via Pi);
  7 results read.
- secret store for developers offline;
  web search (DeepSeek via Pi);
  6 results read.
- pass compatible password manager age gpg;
  web search (DeepSeek via Pi);
  6 results read.
- age secret manager command line;
  web search (DeepSeek via Pi);
  8 results read.
- encrypted key value store cli secrets;
  web search (DeepSeek via Pi);
  5 results read.
- sops alternative age secrets;
  web search (DeepSeek via Pi);
  11 results read.
- local password manager terminal offline;
  web search (DeepSeek via Pi);
  7 results read.
- encrypted dotenv secrets cli;
  web search (DeepSeek via Pi);
  7 results read.
- per secret encryption password store;
  web search (DeepSeek via Pi);
  9 results read.
- secret manager for developers offline cli;
  web search (DeepSeek via Pi);
  7 results read.
- All web search titles deduplicated;
  418 title-and-URL lines kept in the scratch list.

### GitHub repository search

- secrets manager cli age encryption;
  `gh search repos`;
  0 results.
- encrypted dotenv;
  `gh search repos`;
  8 results read.
- sops alternative;
  `gh search repos`;
  2 results read.
- per-secret encryption key-value store;
  `gh search repos`;
  0 results.
- local password store cli offline;
  `gh search repos`;
  0 results.
- Exact-name queries for mrs,
  tinyvault,
  keeper,
  pvs,
  sigil,
  sinduk,
  boxcar,
  locket-cli,
  murk-cli,
  gage-cli,
  passbox,
  secretant,
  passlane and rpass-cli;
  `gh search repos`;
  1 to 4 results each.

### crates.io

- age_secret;
  crates.io API search;
  30 results read.
- encrypted_env;
  crates.io API search;
  30 results read.
- password_store;
  crates.io API search;
  30 results read.
- secret-manager;
  crates.io API search;
  50 results read.
- secret_manager;
  crates.io API search;
  30 results read.
- secrets_cli;
  crates.io API search;
  30 results read.
- sops;
  crates.io API search;
  30 results read.
- vault_cli;
  crates.io API search;
  30 results read.
- Exact crate lookups for crypta,
  dotlock-bin,
  dugout,
  enprot,
  gage-cli,
  gate,
  gman,
  jig-vault,
  keyrex,
  ks,
  monosecret,
  murk-cli,
  nitor-vault,
  open-envault,
  passbox,
  secretant,
  secretenv,
  secretspec,
  sops-mini,
  sops-mini-cli,
  sourceorrery-cli,
  zeph-vault,
  zerf;
  crates.io API;
  4 to 315 rows each.

### npm

- age_encryption;
  npm registry search;
  31 results read.
- encrypted-dotenv;
  npm registry search;
  62 results read.
- password_store;
  npm registry search;
  34 results read.
- secret_manager;
  npm registry search;
  38 results read.
- secrets_cli;
  npm registry search;
  34 results read.
- vault_cli;
  npm registry search;
  31 results read.

### PyPI

- exact JSON lookups for basic-password-manager,
  concealer,
  credstore,
  dotenv-encrypt,
  dotenvage,
  emergenv,
  envseal,
  hushvault-cli,
  keyveil,
  navig-vault,
  passsh,
  password-cli,
  places-env,
  sekrt,
  agesecrets,
  credbox,
  cubby-secrets,
  nyxora,
  rune,
  samuel-devvault;
  PyPI JSON API;
  1 record each.

### Arch Linux

- age;
  Arch package search;
  250 results read.
- encrypt;
  Arch package search;
  52 results read.
- keyring;
  Arch package search;
  14 results read.
- pass;
  Arch package search;
  111 results read.
- password;
  Arch package search;
  59 results read.
- secret;
  Arch package search;
  24 results read.
- sops;
  Arch package search;
  1 result read.

### Homebrew

- All formula entries;
  Homebrew formula JSON list;
  9457 entries scanned for matching names and descriptions.
