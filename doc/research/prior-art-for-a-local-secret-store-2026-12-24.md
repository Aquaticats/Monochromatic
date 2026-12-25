# Prior art for a local secret store that keeps one program apart

DeepSeek researched and wrote this page on 2026-12-24,
through Pi,
from public documentation,
source code and advisories.
It ran none of the systems.
Claude checked the quotes that would change the design against their pages on the same evening,
corrected one claim about Google,
and wrote this introduction.
What follows from it for the design is on
[the planning page](../planning/the-secret-store-without-sops-reads-and-changes-one-secret-at-a-time.md).

The project's limit applies:
the design never defends against programs reading each other's memory or environment variables,
so breaks of that kind are left out.

## Question 1: A key that only one program may read

### Mechanisms found in established systems

- **Extra group or user right.**
  OpenSSH's host-key signer is setuid root
  because the host keys are readable only by root [sshkeysign][].
  Quote:
  "Since they are readable only by root,
  `ssh-keysign` must be
  set-uid root if host-based authentication is used."
- Linux PAM's password helper is a smaller privileged unit [unixchkpwd][].
  Quote:
  "It is typically installed setuid root or setgid shadow."
  `pam_unix` calls it so callers need not be setuid root [pamunix][].
  Quote:
  "A helper binary,
  `unix_chkpwd(8)`,
  is provided to check the
  user's password when it is stored in a read protected database."
  Quote:
  "In this way it is possible for applications like `xlock(1)` to
  work without being setuid-root."
- Two published breaks hit setuid-root helpers that gate privileges.
  Qualys broke polkit's `pkexec` [qualyspwn][].
  Quote:
  "We discovered a Local Privilege Escalation (from any user to
  root) in polkit's pkexec,
  a SUID-root program that is installed by
  default on every major Linux distribution."
  Quote:
  "any unprivileged local user can exploit this vulnerability to
  obtain full root privileges."
  Qualys also broke `sudo` [qualyssudo][].
  Quote:
  "is exploitable by any local user (normal users and system
  users,
  sudoers and non-sudoers),
  without authentication."
- **A separate service instead of a setuid file.**
  systemd's `run0`
  states the move plainly [run0][].
  Quote:
  "No SetUID/SetGID file access bit functionality is used for the
  implementation."
  Quote:
  "No execution or security context credentials are inherited
  from the caller into the invoked commands,
  as they are invoked from a
  fresh,
  isolated service forked off by the service manager."
  Quote:
  "in particular in OS environments where SetUID/SetGID support is
  not available (for example by setting the `NoNewPrivileges=` variable
  in `systemd-system.conf(5)`)."
- **Service-manager-passed credentials.**
  systemd gives each service a
  credential directory and checks access per access [systemdcreds][].
  Quote:
  "Access to credentials is restricted to the service's user."
  Quote:
  "Unlike environment variables the credential data is not
  propagated down the process tree."
  Quote:
  "instead each time a credential is accessed an access check is
  enforced by the kernel."
  The design calls environment variables "problematic" for secrets
  [systemdcreds][].
  Quote:
  "Traditionally,
  data of this nature has often been provided to
  services via environment variables (which is problematic because by
  default they are inherited down the process tree,
  have size limitations,
  and issues with binary data)."
- **Service with a socket.**
  1Password's app integration documents three
  transports,
  each checking a different program property [opsecurity][].
  On Linux,
  the CLI carries the setgid bit [opsecurity][].
  Quote:
  "1Password CLI is owned by the `onepassword-cli` group and has
  the set-gid bit set on Linux."
  Quote:
  "The 1Password app verifies the authenticity of 1Password CLI
  by checking if the GID of the process connecting on the unix socket is
  equal to that of the `onepassword-cli` group."
  The same document admits the socket itself is open to the user's
  processes [opsecurity][].
  Quote:
  "The socket is owned by the current user/group,
  allowing any
  process started by this user to connect to it."
  On macOS it verifies code signatures through XPC [opsecurity][].
  Quote:
  "Authenticity of both is confirmed by verifying the code
  signature."
  On Windows it verifies Authenticode on a named pipe [opsecurity][].
  Quote:
  "The app verifies the authenticity of the process connecting on
  the named pipe by verifying the Authenticode signature of the process's
  executable."
- **Separate system account.**
  polkit runs its authority as a system
  user [polkit8][].
  Quote:
  "polkitd(8),
  which itself has little privilege as it is running
  as the polkitd system user."
  macOS runs a keychain daemon [applekeychain][].
  Quote:
  "There is only one database,
  and the securityd daemon determines
  which keychain items each process or app can access."
- **Kernel keyrings.**
  Linux keyrings use a possession category beyond
  user,
  group and other [keyrings7][].
  Quote:
  "Possession is designed to allow set-user-ID programs run from,
  say,
  a user's shell to access the user's keys."
  A session keyring is inherited and survives setuid exec [sessionkeyring][].
  Quote:
  "A process's session keyring is inherited across clone(2),
  fork(2),
  and vfork(2)."
  Quote:
  "The session keyring is preserved across execve(2),
  even when
  the executable is set-user-ID or set-group-ID or has capabilities."
  A user keyring is shared by every process of that UID [userkeyring][].
  Quote:
  "Each UID the kernel deals with has its own user keyring that is
  shared by all processes with that UID."
- **Security chip.**
  systemd can derive a credential key from TPM2
  [systemdcredsman][].
  Quote:
  "A secret key automatically derived from the system's TPM2
  chip."
  Quote:
  "This encryption key is not stored on the host system and thus
  decryption is only possible with access to the original TPM2 chip."
  macOS keeps its keychain secret key in the Secure Enclave
  [applekeychain][].
  Quote:
  "The secret key always requires a round trip through the Secure
  Enclave."
  Windows offers the Microsoft Platform Crypto Provider,
  which uses the
  TPM [mscng][].
  Quote:
  "The Microsoft Platform Crypto Provider is a key storage provider
  (KSP) that utilizes the Trusted Platform Module (TPM) for enhanced
  security."
  Quote:
  "By leveraging the TPM,
  this provider ensures that private keys
  are securely stored and cannot be extracted,
  even by malicious
  software."
  Windows DPAPI binds data to the user account,
  not to a program
  [dpapi][].
  Quote:
  "By default,
  CryptProtectData encrypts data so that only the
  same user account on the same machine can decrypt it."
- **Same-user stores that do not claim per-program separation.**
  GNOME Keyring calls the claim security theater [gnome][].
  Quote:
  "An example of security theater is giving the illusion that
  somehow one application running in a security context (such as your
  user session) can keep information from another application running in
  the same security context."
  KDE Wallet says an open wallet is readable by any user process
  [kdeintro][].
  Quote:
  "Once the wallet is opened,
  the contents can be read by any
  user process,
  so this may be a security issue."
  It offers an access prompt and a list of applications [kdeaccess][].
  Quote:
  "Prompt when an application accesses a wallet."
  The freedesktop Secret Service specification does not require access
  control [secretspec][].
  Quote:
  "This specification does not mandate any form of access
  control."

### Linux and Alpine

- On Linux,
  the mechanisms named in Question 1 are available:
  setuid or setgid helpers,
  systemd services and credential files,
  keyrings,
  and TPM2 sealing.
  `ssh-keysign`,
  `unix_chkpwd`,
  `run0`,
  and systemd credentials are the
  products cited under `Mechanisms found in established systems`.
- Alpine has no systemd;
  its init system is OpenRC [alpineoverview][].
  Quote:
  "The Openrc init system,
  script driven set-ups and that's it!"
  OpenRC manages services [openrc][].
  Quote:
  "Alpine Linux uses OpenRC for its init system."
  Quote:
  "The init system manages the services,
  including the boot and
  shutdown of your system."
- Alpine packages `doas` with the setuid bit [doasapk][].
  Quote:
  "OpenBSD's temporary privilege escalation tool."
  Quote:
  "options="$options suid""
  Alpine ships no `run0` or `systemctl` from systemd;
  the available
  service route is an OpenRC service.
- 1Password CLI publishes an Alpine x86_64 package [opgetstarted][].
  Quote:
  "To install 1Password CLI on Alpine x86_64 distributions:"
  Its app integration requires the desktop app,
  PolKit,
  and a PolKit
  authentication agent [opgetstarted][].
  Quote:
  "1Password for Linux*"
  Quote:
  "PolKit*"
  Quote:
  "A PolKit authentication agent running*"
  Whether that desktop app runs on Alpine was not documented in what I
  read,
  so the Alpine install alone does not establish the per-program
  gate there.

### macOS

- macOS offers the Keychain through `securityd`,
  with app access through
  entitlements and access groups [applekeychain][].
  Quote:
  "Keychain Access APIs result in calls to the daemon,
  which
  queries the app's Keychain-access-groups,
  application-identifier,
  and
  application-group entitlements."
  Quote:
  "Keychain items can be shared only between apps from the same
  developer."
  Quote:
  "The prefix requirement and application group uniqueness are
  enforced through code signing,
  provisioning profiles,
  and the Apple
  Developer Program."
- Keychain items also have access control lists [appleacl][].
  Quote:
  "The entries in this list in turn each contain an array of
  operations and an array of apps trusted to carry out those operations
  with the item."
- 1Password on macOS uses an XPC server and verifies code signatures
  [opsecurity][].
  Quote:
  "The NSXPCConnection XPC API is used for IPC."
  Quote:
  "Authenticity of both is confirmed by verifying the code
  signature."
- The Secure Enclave holds the keychain secret key [applekeychain][].
  Quote:
  "The secret key always requires a round trip through the Secure
  Enclave."
- Apple's own forum answer describes keychain partitioning by team ID
  and its limits [appledts][].
  Quote:
  "Keychain partitioning,
  introduced in 10.12,
  prevents code from
  team A from accessing items created by team B."
  Quote:
  "One way to bend that last rule is with the `security` tool,
  and
  specifically with its `set-CCC-partition-list` commands."

### Windows

- Microsoft documents DPAPI as user-account bound [dpapi][].
  Quote:
  "By default,
  CryptProtectData encrypts data so that only the
  same user account on the same machine can decrypt it."
- Chrome's App-Bound Encryption added a privileged service as the gate
  [chromeblog][].
  Quote:
  "App-Bound Encryption relies on a privileged service to verify
  the identity of the requesting application."
  Quote:
  "During encryption,
  the App-Bound Encryption service encodes the
  app's identity into the encrypted data,
  and then verifies this is valid
  when decryption is attempted."
- 1Password uses a named pipe and Authenticode on Windows [opsecurity][].
  Quote:
  "1Password CLI connects to a named pipe opened by the 1Password
  app."
  Quote:
  "The app verifies the authenticity of the process connecting on
  the named pipe by verifying the Authenticode signature of the process's
  executable."
- Windows Hello or the account password is the user-consent step
  [opsecurity][].
  Quote:
  "On Windows,
  Windows Hello is used to spawn a prompt that
  includes an authentication challenge for the user (commonly
  fingerprint,
  face,
  or the user's OS password)."

## Question 2: Working where extra rights are refused

### Linux and Alpine

- The kernel documents the no-new-privileges flag [nnpr][].
  Quote:
  "With `no_new_privs` set,
  `execve()` promises not to grant the
  privilege to do anything that could not have been done without the
  `execve` call."
  Quote:
  "For example,
  the setuid and setgid bits will no longer change
  the uid or gid;
  file capabilities will not add to the permitted set,
  and LSMs will not relax constraints after `execve`."
- A `nosuid` mount ignores the same bits [mount2][].
  Quote:
  "Do not honor set-user-ID and set-group-ID bits or file
  capabilities when executing programs from this filesystem."
- systemd units can set the same flag [systemdexec][].
  Quote:
  "If true,
  ensures that the service process and all its children
  can never gain new privileges through `execve()` (e.g. via setuid or
  setgid bits,
  or filesystem capabilities)."
- Sandboxes set it too.
  bubblewrap says so directly [bwrap][].
  Quote:
  "In particular,
  bubblewrap uses `PR_SET_NO_NEW_PRIVS` to turn
  off setuid binaries."
- systemd's `run0` exists precisely for environments without setuid
  support [run0][].
  Quote:
  "in particular in OS environments where SetUID/SetGID support is
  not available (for example by setting the `NoNewPrivileges=` variable
  in `systemd-system.conf(5)`)."
- systemd credentials are files handed to a service,
  not a privilege bit
  [systemdcreds][].
  Quote:
  "Service credentials are acquired at the moment of service
  activation,
  and released on service deactivation."
  Quote:
  "Service credentials are accessible to service code as regular
  files,
  the path to access them is derived from the environment variable
  `$CREDENTIALS_DIRECTORY`."
  In a container,
  the default key selection skips TPM2 [systemdcredsman][].
  Quote:
  "If set to "auto" (which is the default) the TPM2 key is used
  if a TPM2 device is found and not running in a container."
- 1Password's Linux check depends on a setgid group [opsecurity][].
  Quote:
  "1Password CLI is owned by the `onepassword-cli` group and has
  the set-gid bit set on Linux."
  Because `no_new_privs` ignores that setgid bit [nnpr][] and a `nosuid`
  mount ignores it [mount2][],
  this check cannot gain the group there.
  That consequence is my reading of the two quoted documents.
- Alpine uses OpenRC,
  not systemd [alpineoverview][].
  Quote:
  "The Openrc init system,
  script driven set-ups and that's it!"
  Its `doas` package carries the setuid bit [doasapk][].
  Quote:
  "options="$options suid""
  Under `no_new_privs` or `nosuid`,
  that setuid bit is ignored [nnpr][]
  [mount2][].
  A root-started OpenRC service with a socket is the remaining local
  pattern,
  but I found no Alpine product that already does per-program
  isolation under these restrictions.
  1Password CLI has an Alpine package [opgetstarted][],
  but its per-program gate requires the desktop app,
  PolKit and a running
  PolKit agent [opgetstarted][].
  Quote:
  "PolKit*"
  Quote:
  "A PolKit authentication agent running*"

### macOS

- macOS provides App Sandbox,
  which limits an app through entitlements
  [appleappsandbox][].
  Quote:
  "App Sandbox provides protection to system resources and user
  data by limiting your app's access to resources requested through
  entitlements."
  Quote:
  "To distribute a macOS app through the Mac App Store,
  you must
  enable the App Sandbox capability."
- macOS does not use the Linux no-new-privileges flag in the documents I
  read;
  its boundary is code signing,
  entitlements and services.
  Apple's Keychain documentation says a daemon checks entitlements
  [applekeychain][].
  Quote:
  "Keychain Access APIs result in calls to the daemon,
  which
  queries the app's Keychain-access-groups,
  application-identifier,
  and
  application-group entitlements."
  Apple's code-signing technote gives the service-side check [tner3127][].
  Quote:
  "If you're building an XPC service,
  you might want to restrict
  it to specific clients."
  Quote:
  "The best way to do this is by setting a code signing
  requirement on the connection with
  `NSXPCConnection.setCodeSigningRequirement(_:)`."
- 1Password's macOS transport uses that XPC and code signature check
  [opsecurity][].
  Quote:
  "The NSXPCConnection XPC API is used for IPC."
  Quote:
  "Authenticity of both is confirmed by verifying the code
  signature."
  Neither relies on a setuid or setgid bit,
  so a sandboxed app using the
  documented entitlements reaches the daemon without one.
  I found no macOS `no_new_privs` equivalent to test here.

### Windows

- Windows has no `no_new_privs` flag;
  it offers AppContainer isolation
  and restricted tokens instead [msappcontainer][] [msrestrictedtoken][].
  Quote:
  "Isolation is the primary goal of an AppContainer execution
  environment."
  Quote:
  "The AppContainer environment creates an identifier that uses
  the combined identities of the user and the application,
  so
  credentials are unique to each user/application pairing and the
  application cannot impersonate the user."
  Quote:
  "The CreateRestrictedToken function creates a new access token
  that is a restricted version of an existing access token."
  Quote:
  "The restricted token can have disabled security identifiers
  (SIDs),
  deleted privileges,
  and a list of restricting SIDs."
- UAC marks integrity levels and prompts for administrator access
  [uac][].
  Quote:
  "With UAC,
  each application that requires the administrator
  access token must prompt the end user for consent."
  Quote:
  "Applications with lower integrity levels can't modify data in
  applications with higher integrity levels."
  A normal user process is therefore not given administrator rights by
  the operating system,
  but a service already running with higher rights
  can still answer it.
- Chrome's privileged service is the example of that split [chromeblog][].
  Quote:
  "App-Bound Encryption relies on a privileged service to verify
  the identity of the requesting application."
- 1Password's named pipe and Authenticode check work from user mode
  [opsecurity][].
  Quote:
  "1Password CLI connects to a named pipe opened by the 1Password
  app."
  Quote:
  "The app verifies the authenticity of the process connecting on
  the named pipe by verifying the Authenticode signature of the process's
  executable."
- Neither document I read gives a per-process restricted-token or
  AppContainer test for these mechanisms,
  so a stricter Windows sandbox
  than UAC remains unsettled.

### What went wrong for the extra-right pattern

- A setuid-root helper is itself attack surface,
  as `pkexec` and `sudo`
  showed [qualyspwn][] [qualyssudo][].
  Qualys recommended removing `pkexec`'s setuid bit as a temporary fix
  [qualyspwn][].
  Quote:
  "you can remove the SUID-bit from pkexec as a temporary
  mitigation."
- OpenSSH's own `ssh-agent` says its socket is only user-separated
  [sshagent][].
  Quote:
  "It is accessible only to the current user,
  but is easily abused
  by root or another instance of the same user."
  Per-key confirmation is opt-in [sshadd][].
  Quote:
  "`-c` Indicates that added identities should be subject to
  confirmation before being used for authentication."
  Keys can also get a lifetime with `-t` [sshadd][].
  Quote:
  "Set a maximum lifetime when adding identities to an agent."
- GNOME Keyring and KDE Wallet both document that the same user's
  processes can read an unlocked store [gnome][] [kdeintro][].
  GNOME's text also names the missing desktop pieces it would need
  [gnome][].
  Quote:
  "Pervasive use of security contexts for different apps (SELinux,
  AppArmor)"
  Quote:
  "Application signing (for ACLs)"

## Question 3: Passwords or tokens for single apps, kept only as hashes

### How they are made, how long and random

- GitHub builds its tokens from a type prefix,
  a random Base62 part,
  and a checksum [githubtokens][].
  Quote:
  "We are including specific 3 letter prefixes to represent each
  token,
  starting with a company signifier,
  gh,
  and the first letter of
  the token type."
  Quote:
  "A 32 bit checksum in the last 6 digits of each token strikes
  the optimal balance between keeping the random token portion at a
  consistent entropy and enough confidence in the checksum."
  Quote:
  "We start the implementation with a CRC32 algorithm,
  a standard
  checksum algorithm."
  For its OAuth access tokens it gives this entropy [githubtokens][].
  Quote:
  "Math.log(((“a”..“f”).to_a + (0..9).to_a).length)/Math.log(2) *
  40 = 160"
  Quote:
  "Math.log(((“a”..“z”).to_a + (“A”..“Z”).to_a +
  (0..9).to_a).length)/Math.log(2) * 30 = 178"
  Quote:
  "without changing the token length."
- GitLab gives each kind of token its own prefix [gitlabauth][].
  Quote:
  "Use token prefixes to identify token types during debugging
  and code review."
  Quote:
  "`glpat-` Personal,
  project,
  or group access token SHA-256
  digest"
  Quote:
  "`gldt-` Deploy token AES-256-GCM encrypted"
  Quote:
  "`gloas-` OAuth application secret SHA-512 digest"
- Google app passwords are shorter [googleapp][].
  Quote:
  "An app password is a 16-digit passcode that gives a less
  secure app or device permission to access your Google Account."
  Corrected by Claude:
  the page says "digit",
  but setup guides show sixteen lowercase letters,
  which carry about 75 bits if each is random.
  That is still under the 112 bits NIST asks for before a plain hash is enough.
- A platform's own random generator is the minimum bar in the OWASP
  secrets guidance [owaspsecrets][].
  Quote:
  "Creation:
  Generate secrets using the operating system or
  runtime platform's cryptographically secure random number generator
  (CSPRNG) or platform API (such as /dev/urandom or getrandom() on Linux,
  crypto.getRandomValues() in Web Crypto,
  or language-standard
  cryptographic libraries)."
- NIST treats look-up secrets separately from user-chosen passwords
  [nist][].
  Quote:
  "CSPs that create look-up secret authenticators SHALL use an
  approved random bit generator,
  as described in Sec.
  3.2.12,
  to
  generate the list of secrets."
  Quote:
  "Look-up secrets SHALL be at least six decimal digits (or
  equivalent) in length."

### Which hash, and which prefixes

- For low-entropy,
  user-chosen passwords,
  NIST requires salted hashing
  with a cost factor [nist][].
  Quote:
  "Passwords SHALL be salted and hashed using a suitable password
  hashing scheme."
  Quote:
  "The salt SHALL be at least 32 bits in length and chosen to
  minimize salt value collisions among stored hashes."
  Quote:
  "A reference to the password hashing scheme used,
  including the
  cost factor,
  SHOULD be stored for each password to allow migration to
  new algorithms and work factors."
  Quote:
  "the salt value and the resulting hash SHALL be stored for each
  subscriber using a memorized secret authenticator."
  NIST adds an optional secret salt kept separately [nist][].
  Quote:
  "The secret key value SHALL be stored separately from the
  hashed passwords."
- OWASP's Password Storage guidance gives concrete work factors
  [owasppw][].
  Quote:
  "Use Argon2id with a minimum configuration of 19 MiB of memory,
  an iteration count of 2,
  and 1 degree of parallelism."
  Quote:
  "If Argon2id is not available,
  use scrypt with a minimum
  CPU/memory cost parameter of (2^17),
  a minimum block size of 8 (1024
  bytes),
  and a parallelization parameter of 1."
  Quote:
  "For legacy systems using bcrypt,
  use a work factor of 10 or
  more and with a password limit of 72 bytes."
  Quote:
  "If FIPS-140 compliance is required,
  use PBKDF2 with a work
  factor of 600,000 or more and set with an internal hash function of
  HMAC-SHA-256."
  Quote:
  "Peppering is a class of strategies that can be used in addition
  to salting to provide an additional layer of protection."
- For a long random look-up secret,
  NIST accepts an approved one-way
  hash [nist][].
  Quote:
  "All look-up secrets SHALL be stored in a hashed form using an
  approved hashing function."
  The salted slow-hash rule applies only under the minimum strength
  [nist][].
  Quote:
  "Look-up secrets that are shorter than the minimum security
  strength specified in the latest revision of [SP800-131A] (i.e.,
  112
  bits as of the date of this publication) SHALL be stored in a salted
  and hashed form using a suitable password hashing scheme."
  Quote:
  "The salt value SHALL be at least 32 bits in length and
  arbitrarily chosen to minimize salt value collisions among stored
  hashes."
- OWASP states the same split for random API keys [owaspmulti][].
  Quote:
  "Generate tenant API credentials with a cryptographically secure
  random generator and at least 128 bits of entropy."
  Quote:
  "An approved hash function such as SHA-256 is enough for a
  high-entropy random key,
  as NIST SP 800-63B allows for look-up
  secrets."
  Quote:
  "It does not protect low-entropy or user-chosen secrets."
- GitLab documents SHA-256 digest storage for personal access tokens
  [gitlabauth][].
  Quote:
  "Use `digest: true` for SHA-256 digest storage or
  `encrypted: :required` for AES-256-GCM encryption at rest."
- GitHub documents a SHA-256 hash of the token in its audit log
  [githubaudit][].
  Quote:
  "`hashed_token` SHA-256 hash of the token used for
  authentication."
  Its documentation I read does not state which hash it keeps at rest.
- PHC string format is the common serialization for a salted password
  hash [phc][].
  Quote:
  "PHC Strings look like traditional `crypt(3)` password strings
  (a.k.a. "Modular Crypt Format" or MCF) and begin with `$<id>$...`."
  Quote:
  "`$argon2id$v=19$m=65536,t=2,p=1$gZiV/M1gPc22ElAH/Jh1Hw$CWOrkoo7oJBQ/iyh7uJ0LO2aLEfrHwTWllSAxT0zRno`"
- CWE records a password-hash fault with too little work [cwe916][]
  and one with no salt [cwe759][].
  Quote:
  "The product generates a hash for a password,
  but it uses a
  scheme that does not provide a sufficient level of computational
  effort."
  Quote:
  "The product uses a one-way cryptographic hash against an input
  that should not be reversible,
  such as a password,
  but the product
  does not also use a salt as part of the input."

### Expiry, replacing one, and ending one

- GitHub automatically removes unused personal access tokens after a
  year and recommends an expiration [githubpat][].
  Quote:
  "As a security precaution,
  GitHub automatically removes
  personal access tokens that haven't been used in a year."
  Quote:
  "To provide additional security,
  we highly recommend adding an
  expiration to your personal access tokens."
  Fine-grained tokens allow an infinite lifetime unless a policy blocks
  it [githubpat][].
  Quote:
  "Infinite lifetimes are allowed but may be blocked by a maximum
  lifetime policy set by your organization or enterprise owner."
  Its API defaults `expires_in` to 30 days [githubpat][].
  Quote:
  "Days until expiration or none for non-expiring.
  If not
  provided,
  the default is 30 days,
  or less if the target has a token
  lifetime policy set."
- GitLab defaults new personal access tokens to an expiry [gitlabpat][].
  Quote:
  "If you do not enter a date,
  the expiry date is set to 365 days
  from today."
  Quote:
  "Expired tokens can no longer be used to authenticate requests
  and cannot be reactivated."
  GitLab sends expiry notice emails [gitlabpat][].
  Quote:
  "Users are notified by email seven days before a token expires."
  Quote:
  "notifications are also sent 30 and 60 days before a token
  expires."
- GitLab rotation replaces the live token while keeping both for audit
  [gitlabpat][].
  Quote:
  "Rotate a token to create a new token with the same permissions
  and scope as the original."
  Quote:
  "The original token becomes inactive immediately,
  and GitLab
  retains both versions for audit purposes."
  Quote:
  "Revoke a token to immediately invalidate it and prevent further
  use."
- Google revokes app passwords when the account password changes
  [googleapp][].
  Quote:
  "To help protect your account,
  we revoke your app passwords when
  you change your Google Account password."
  Google says each can be checked once and can be replaced [googleapp][].
  Quote:
  "Every app password can only be checked once."
  Quote:
  "You can generate a new app password anytime."
  Removal ends one [googleapp][].
  Quote:
  "Once you revoke the App Password,
  the app can't access your
  Google Account again."
- Vault's AppRole issues a SecretID as a separate credential [vaultapprole][].
  Quote:
  "SecretID is a credential that is required by default for any login
  (via secret_id) and is intended to always be secret."
  Quote:
  "SecretIDs can be created against an AppRole either via generation
  of a 128-bit purely random UUID by the role itself (Pull mode) or via
  specific,
  custom values (Push mode)."
  Quote:
  "Similarly to tokens,
  SecretIDs have properties like usage-limit,
  TTLs and expirations."
  Vault lists the constraints that limit its use [vaultapprole][].
  Quote:
  "requiring a SecretID can be disabled via an AppRole's
  bind_secret_id parameter,
  allowing machines with only knowledge of the
  RoleID,
  or matching other set constraints,
  to fetch a token"
  Quote:
  "For example,
  secret_id_bound_cidrs will only allow logins coming
  from IP addresses belonging to configured CIDR blocks on the AppRole."
  Quote:
  "SecretID can be kept confidential from all parties except for the
  final authenticating client by using Response Wrapping."
- OWASP's secrets lifecycle asks for rotation,
  revocation,
  and explicit
  validity bounds [owaspsecrets][].
  Quote:
  "Regularly rotate machine credentials and API keys through
  automated workflows to limit the validity window of compromised
  secrets."
  Quote:
  "Explicitly and immediately revoke secrets when they are no
  longer required,
  when associated workloads are decommissioned,
  or upon
  any suspicion of compromise."
  Quote:
  "Enforce explicit validity bounds and time-to-live (TTL) leases
  where supported."

### Noticing a leaked one

- GitHub secret scanning detects leaked credentials and raises alerts
  [githubscan][].
  Quote:
  "Secret scanning automatically detects credential leaks so you
  can secure them before they're exploited."
  Quote:
  "When secret scanning detects a credential leak,
  GitHub
  generates an alert on your repository's Security and quality tab with
  details about the exposed credential."
  Quote:
  "When you receive an alert,
  rotate the affected credential
  immediately to prevent unauthorized access."
  Partners can validate detected secrets [githubscan][].
  Quote:
  "When a partner secret is detected,
  we notify the provider so
  they can take action,
  such as revoking the credential."
- Identifiable prefixes and checksums make offline detection possible
  [githubtokens][].
  Quote:
  "A checksum virtually eliminates false positives for secret
  scanning offline."
  Quote:
  "With this prefix alone,
  we anticipate the false positive rate
  for secret scanning will be down to 0.5%."
- GitHub's token format change names its reason [githubtokens][].
  Quote:
  "Many of our old authentication token formats are hex-encoded
  40 character strings that are indistinguishable from other encoded
  data like SHA hashes."
  Quote:
  "These have several limitations,
  such as inefficient or even
  inaccurate detection of compromised tokens for our secret scanning
  feature."

### What the sources imply for short and long app passwords

- A generated 16-digit decimal app password is under NIST's 112-bit
  threshold,
  so NIST's rule for that case asks for a salted slow hash
  [nist][] [googleapp][].
- A generated app password of at least 112 random bits may use an
  approved one-way hash such as SHA-256 [nist][] [owaspmulti][].
- That matches the planning page's split between generated secrets and
  person-chosen passwords:
  only the person-chosen one needs a slow hash.
- Prefix and checksum help a leak scanner and a human recognise the
  value,
  as GitHub's format does [githubtokens][].

## Question 4: Finding out which program is asking

### Linux and Alpine

- **By file path.**
  Linux exposes the executed file at `/proc/pid/exe`
  [procexe][].
  Quote:
  "this file is a symbolic link containing the actual pathname of
  the executed command."
  Reading it is subject to a ptrace access check [procexe][].
  Quote:
  "Permission to dereference or read (`readlink(2)`) this symbolic
  link is governed by a ptrace access mode
  `PTRACE_MODE_READ_FSCREDS` check."
  AppArmor's policy language is path based [apparmor][].
  Quote:
  "All resources and programs need a full path."
- **By file hash or path through a service.**
  SPIRE's Unix workload
  attestor offers both selectors [spireunix][].
  Quote:
  "`unix:path` The path to the workload binary (e.g.
  `unix:path:/usr/bin/nginx`)."
  Quote:
  "`unix:sha256` The SHA256 digest of the workload binary."
  Its agent needs permission to read the process's file [spireunix][].
  Quote:
  "For example,
  on Linux,
  the agent would need to be able to read
  `/proc/<WORKLOAD PID>/exe`,
  likely requiring the agent to either run
  as root or the same user as the workload."
  It limits hashing cost against a denial of service [spireunix][].
  Quote:
  "Malicious workloads could cause the SPIRE agent to do expensive
  work calculating a sha256 for large workload binaries,
  causing a denial
  of service."
- **By process number.**
  Polkit stores both PID and process start time
  [polkitprocess][].
  Quote:
  "To uniquely identify processes,
  both the process id and the
  start time of the process (a monotonic increasing value representing
  the time since the kernel was started) is used."
  It calls the PID-only fallback broken [polkitprocess][].
  Quote:
  "NOTE:
  If PID FDs are not available,
  this object will fall back
  to using PIDs,
  and this designed is now known broken;
  a mechanism to
  exploit a delay in start time in the Linux kernel was identified."
  Quote:
  "Avoid calling `polkit_subject_equal()` to compare two
  processes."
  Linux's `pidfd_open` avoids recycling during a tracked lifetime
  [pidfd][].
  Quote:
  "Even if the child has already terminated by the time of the
  `pidfd_open()` call,
  its PID will not have been recycled and the
  returned file descriptor will refer to the resulting zombie process."
- **A process-service peer tracker.**
  SPIRE's peer tracker tells a
  consumer when to recheck [spirepeertracker][].
  Quote:
  "Consumers that wish to use the included PID information for
  additional process interrogation should call `IsAlive()` following its
  use to ensure that the original caller is still alive and that the PID
  has not been reused."
- **What went wrong with path-derived names.**
  SPIRE's maintainers
  explain why they do not trust a process-reported name [spireissue][].
  Quote:
  "There's `/proc/<pid>/cmdline` which has the the command line
  used to start the process,
  but that's modifyable by the running
  process."
  Quote:
  "This means we can't really expose it since it offers no
  guarantee to the user."
  One suggestion,
  an executable file name selector,
  drew this reply
  [spireissue][].
  Quote:
  "Anyone could create an executable with that name or they can
  be changed at runtime by any workload (e.g. by modifying
  `/proc/<pid>/cmdline` or `/proc/<pid>/comm`)."
  Quote:
  "If we add it to the set of selectors the attestor produces,
  it
  might be used with a false sense of security."
  A SPIRE user also noted that `/proc/<pid>/exe` resolves symlinks to
  the real path [spireissue][].
  Quote:
  "As you said `/prod/<pid>/exe` links to the real path so it's
  not exactly what you want."
  Another commenter asked how a symlink path could be trusted at all
  [spireissue][].
  Quote:
  "multiple symlinks can point at the same binary."
  Quote:
  "Also,
  symlinks can come and go over time,
  so someone could
  play games if they can edit that symlink to point to a different
  binary."
- **Scripts and interpreters.**
  On Linux the kernel executes the
  interpreter named on a `#!` line [execve][].
  Quote:
  "An interpreter script is a text file that has execute
  permission enabled and whose first line is of the form:
  `#!interpreter [optional-arg]`"
  Quote:
  "interpreter will be invoked with the following arguments:
  `interpreter [optional-arg] path arg...`"
  The kernel can even run a script as an interpreter,
  nested up to four
  times [execve][].
  Quote:
  "Since Linux 2.6.28,
  the kernel permits the interpreter of a
  script to itself be a script."
  The combination means `/proc/pid/exe` names the interpreter,
  while
  the script path is only an argument;
  this is my reading of the two
  quoted documents.
- **Alpine specifics.**
  `/proc/pid/exe` is the Linux kernel interface
  named in this section,
  and Alpine uses the same Linux kernel.
  Its `doas` matches a command path [doasconf][].
  Quote:
  "Be advised that it is best to specify absolute paths."
  Quote:
  "If a relative path is specified,
  only a restricted `PATH`
  will be searched."
  I found no SPIRE-specific Alpine restriction beyond its Unix platform
  support [spireunix][].

### macOS

- **By signature.**
  Apple defines a code identity from a code signing
  requirement [tner3127][].
  Quote:
  "Most code has a designated requirement (DR) which is how the
  code identifies itself:
  It's the code's way of saying "If you see me
  again,
  here's how you tell it's really me.""
  Quote:
  "The DR is critical on macOS,
  an open platform where code
  impersonation is a cause for concern."
  The requirement can name a signer,
  an identifier,
  or one exact hash
  [tner3127][].
  Quote:
  "Most of the DR checks who signed the code."
  Quote:
  "The requirement
  `cdhash H"ff19a91b272a49d1a0f16ee54c672da60f0e116f"` is satisfied
  only by code with a specific cdhash value."
  Quote:
  "On the other hand,
  the requirement `anchor apple generic` is
  satisfied by any code signed with any code signing identity issued by
  Apple."
- **What went wrong with unsigned or ad hoc code.**
  Apple's own technote
  says macOS cannot track it reliably [tner3127][].
  Quote:
  "Unsigned code has no DR."
  Quote:
  "Ad hoc signed code,
  called Sign to Run Locally by Xcode,
  has a
  DR but it's tied to that specific version of the code."
  Quote:
  "Without a DR,
  macOS can't track this authorization across
  versions of your app."
  Apple warns the requirement language is flexible [tner3127][].
  Quote:
  "When you craft a custom requirement,
  think carefully about how
  specific you want it to be."
- **By Keychain ACL and partition list.**
  Apple's ACL documentation
  checks trusted apps for each operation [appleacl][].
  Quote:
  "the system checks whether the calling app is among the entry's
  trusted apps."
  Quote:
  "If so,
  the system grants access."
  Quote:
  "Otherwise,
  the system prompts the user for confirmation."
  Apple's `security` tool says what the partition list adds
  [security1][].
  Quote:
  "The "partition list" is an extra parameter in the ACL which
  limits access to the item based on an application's code signature."
  Quote:
  "You must present the keychain's password to change a partition
  list."
  Quote:
  "If you'd like to run `/usr/bin/codesign` with the key,
  "apple:"
  must be an element of the partition list."
- **By process number.**
  macOS's XNU kernel records a process version
  beside the PID in its audit token [xnukernprot][].
  Quote:
  "audit_token->val[5] = proc_getpid(p);"
  Quote:
  "audit_token->val[7] = proc_pidversion(p);"
  XNU increments that version when it creates a process [xnufork][].
  Quote:
  "proc_ro_data.p_idversion = OSIncrementAtomic(&nextpidversion);"
  Its `proc_info_extended_id` call rejects a stale version
  [xnuprocinfo][].
  Quote:
  "if ((flags & PIF_COMPARE_IDVERSION) && (ext_id !=
  proc_pidversion(p))) { error = ESRCH;
  goto out; }"
  This is the same purpose as 1Password's start time [opsecurity][].
  Quote:
  "The session credential for Windows is an ID that's based on the
  PID of the process that invokes 1Password CLI,
  plus the start time."
  Quote:
  "This way every session credential is unique,
  even after an ID
  gets reused."
  Quote:
  "The session credential for macOS is an ID that's based on the
  current tty,
  plus the start time."
- **What went wrong in Keychain.**
  The 2015 cross-app study found
  predictable attributes and deletion could hijack an item [xara][].
  Quote:
  "we found that the attributes of any keychain item are actually
  public,
  though their content (credential) is protected."
  Quote:
  "we found a second flaw in keychain that an existing keychain
  item can be deleted by an unauthorized sandboxed app."
  Quote:
  "all the attacker needs to do is just identifying an existing
  item,
  removing it from the keychain and creating a new one of its own
  with the same attributes to wait for the target app to put its secret
  there."
  Quote:
  "Fundamentally,
  the problem comes from the challenge for an app
  to authenticate the owner of an existing keychain item."
  Apple's forum answer also names the partition-list escape
  [appledts][].
  Quote:
  "One way to bend that last rule is with the `security` tool,
  and
  specifically with its `set-CCC-partition-list` commands."
- **Existing products.**
  Apple's Keychain service and `securityd` do the
  asking [applekeychain][];
  1Password on macOS checks code signatures
  through XPC [opsecurity][].
  Quote:
  "Authenticity of both is confirmed by verifying the code
  signature."

### Windows

- **By signature.**
  Microsoft Authenticode signs binary files
  [authenticode][].
  Quote:
  "Microsoft Authenticode signatures provide authorship and
  integrity guarantees for binary data."
  Quote:
  "Authenticode signatures can be used with many software formats,
  including .cab, .exe, .ocx,
  and .dll."
  1Password verifies that signature on the process behind a named pipe
  [opsecurity][].
  Quote:
  "The app verifies the authenticity of the process connecting on
  the named pipe by verifying the Authenticode signature of the process's
  executable."
- **By file path,
  signature or hash as policy.**
  AppLocker has three
  app conditions [applocker][].
  Quote:
  "The three primary rule conditions are publisher,
  path,
  and file
  hash."
  Quote:
  "Publisher:
  Identifies an app based on its digital signature"
  Quote:
  "Path:
  Identifies an app by its location in the file system of
  the computer or on the network"
  Quote:
  "File hash:
  Represents the system computed cryptographic
  Authenticode hash of the identified file"
  AppLocker warns that a writable path defeats a path rule [applocker][].
  Quote:
  "if a path rule includes a folder location that lets
  non-administrators write data,
  a user (or malware running as a
  standard user) can copy unapproved files into that location and run the
  files."
  Quote:
  "For this reason,
  you should avoid creating path conditions for
  standard user writable locations,
  such as a user profile."
  AppLocker also warns that a hash rule lasts only one version
  [applocker][].
  Quote:
  "If you need to allow multiple versions of the file,
  you need
  individual file hash conditions for each version of the file."
- **Chrome's path check and its published break.**
  Chrome's research
  notes describe the first ABE identity check as path validation
  [xaitax][].
  Quote:
  "The first iteration relies on path validation of the calling
  executable."
  Quote:
  "While digital signature validation was considered,
  path
  validation was chosen for the initial rollout to "descope the
  complexity" (as noted in a 2024 update to Google's design document)."
  A 2025 advisory describes a COM registration hijack that makes Chrome
  fall back to legacy DPAPI [cve34090][].
  Quote:
  "A local low-privileged attacker can hijack the COM class
  identifier (CLSID) registration used by Chrome's elevation service and
  point it to a non-existent or malicious binary."
  Quote:
  "When this hijack occurs,
  Chrome silently falls back to the
  legacy cookie encryption mechanism (protected only by user-DPAPI)."
  The injector technique in the same research runs code inside Chrome
  [xaitax][].
  Quote:
  "An attacker could inject code into Chrome browser and call the
  IPC interface."
  Quote:
  "This project implements such a technique."
  That technique injects into another process,
  so under the owner's
  memory-and-injection limit I do not treat it as design evidence.
- **By process number.**
  1Password's Windows session credential uses PID
  plus start time [opsecurity][].
  Quote:
  "The session credential for Windows is an ID that's based on the
  PID of the process that invokes 1Password CLI,
  plus the start time."
  Quote:
  "This way every session credential is unique,
  even after an ID
  gets reused."
  Windows UAC also marks process integrity [uac][].
  Quote:
  "Windows protects processes by marking their integrity levels."
  Quote:
  "Applications with lower integrity levels can't modify data in
  applications with higher integrity levels."
- **Existing products.**
  1Password uses a named pipe with Authenticode
  [opsecurity][];
  Chrome uses its privileged App-Bound service
  [chromeblog][];
  Windows' own AppLocker uses publisher,
  path and hash
  [applocker][].
  Quote:
  "App-Bound Encryption relies on a privileged service to verify
  the identity of the requesting application."

### Scripts and interpreters across the three systems

- On Linux,
  a `#!` script makes the interpreter the executed program
  [execve][];
  `/proc/pid/exe` then names the interpreter [procexe][].
- On macOS,
  Apple's code identity is a property of signed code
  [tner3127][].
  Quote:
  "macOS uses code signing requirements to establish code
  identity."
- On Windows,
  Authenticode covers binary formats `.cab`,
  `.exe`,
  `.ocx`
  and `.dll` [authenticode][],
  so a script is again run by an interpreter
  and the interpreter is what the process signature names.
- The planning page records the same interpreter obstacle for a script
  that `secret` starts;
  the cited kernel and code-signing sources explain
  why.

### What each mechanism loses

- A path selector follows the real path,
  so symlinks and file replacement
  matter [spireissue][].
  Quote:
  "As you said `/prod/<pid>/exe` links to the real path."
- A hash selector is expensive and can deny service if unbounded
  [spireunix][].
  Quote:
  "Malicious workloads could cause the SPIRE agent to do expensive
  work calculating a sha256 for large workload binaries,
  causing a denial
  of service."
- A PID alone is weak;
  polkit's own documentation calls the PID-only
  fallback broken [polkitprocess][].
  Quote:
  "If PID FDs are not available,
  this object will fall back to
  using PIDs,
  and this designed is now known broken."
- A signature requirement can be too broad,
  as an
  `anchor apple generic` term admits more than one signer [tner3127][].
  Quote:
  "On the other hand,
  the requirement `anchor apple generic` is
  satisfied by any code signed with any code signing identity issued by
  Apple."
- A path rule over a user-writable folder lets a user replace the file
  [applocker][].
  Quote:
  "a user (or malware running as a standard user) can copy
  unapproved files into that location and run the files."

## Question 5: Rules files made of patterns

### Systems that use regular expressions or globs

- **sudoers** uses shell-style wildcards and POSIX ERE,
  with regex
  explicitly delimited by `^` and `$` [sudoers][].
  Quote:
  "sudo allows shell-style wildcards (aka meta or glob characters)
  to be used in host names,
  path names,
  and command line arguments in the
  sudoers file."
  Quote:
  "In sudoers,
  regular expressions must start with a `^` character
  and end with a `$`."
  Quote:
  "This makes it explicit what is,
  or is not,
  a regular
  expression."
  A path wildcard does not cross `/` while an argument wildcard does
  [sudoers][].
  Quote:
  "A forward slash (`/`) will not be matched by wildcards used in
  the file name portion of the command."
  Quote:
  "When matching the command line arguments,
  however,
  a slash does
  get matched by wildcards since command line arguments may contain
  arbitrary strings and not just path names."
- **nginx** location matching mixes prefixes and regular expressions
  [nginxloc][].
  Quote:
  "To find location matching a given request,
  nginx first checks
  locations defined using the prefix strings (prefix locations)."
  Quote:
  "Among them,
  the location with the longest matching prefix is
  selected and remembered."
  Quote:
  "Then regular expressions are checked,
  in the order of their
  appearance in the configuration file."
  Quote:
  "The search of regular expressions terminates on the first
  match,
  and the corresponding configuration is used."
  Quote:
  "If the longest matching prefix location has the `^~`
  modifier,
  then regular expressions and predicate locations are not
  checked."
  Quote:
  "using the `=` modifier it is possible to define an exact match
  of URI and location."
- **Apache HTTP Server** maps URLs to files through `Alias` directives
  and path normalization;
  its security page records traversal there
  [apache][].
  Quote:
  "An attacker could use a path traversal attack to map URLs to
  files outside the directories configured by Alias-like directives."
  Quote:
  "It was found that the fix for CVE-2021-41773 in Apache HTTP
  Server 2.4.50 was insufficient."
- **AppArmor** uses AARE globs for file rules [apparmor][].
  Quote:
  "File resources and other parameters accepting an AARE may be
  specified with a globbing syntax similar to that used by popular
  shells."
  Quote:
  "`*` can substitute for any number of characters,
  excepting
  `/`"
  Quote:
  "`**` can substitute for any number of characters,
  including
  `/`"
  Quote:
  "When AppArmor looks up a directory the pathname being looked up
  will end with a slash (e.g.,
  `/var/tmp/`);
  otherwise it will not end
  with a slash."
  Quote:
  "Only rules that match a trailing slash will match
  directories."
  Quote:
  "`[^a-c]` will substitute for any single character not matching
  a,
  b or c"
  Quote:
  "`?` can substitute for any single character excepting `/`"
- **Kubernetes RBAC** uses `*` wildcards and a suffix glob for non-resource
  URLs [k8srbac][].
  Quote:
  "Rather than referring to individual resources,
  apiGroups,
  and
  verbs,
  you can use the wildcard * symbol to refer to all such objects."
  Quote:
  "For nonResourceURLs,
  you can use the wildcard * as a suffix glob
  match."
  Quote:
  "For resourceNames,
  an empty set means that everything is
  allowed."
  Kubernetes warns about the result [k8srbac][].
  Quote:
  "Using wildcards in resource and verb entries could result in
  overly permissive access being granted to sensitive resources."
  Quote:
  "The principle of least privilege should be employed,
  using
  specific resources and verbs."
- **Vault policies** use path-based matching with `*` and `+` [vault][].
  Quote:
  "Policies use path-based matching to test the set of
  capabilities against a request."
  Quote:
  "A policy path may specify an exact path to match,
  or it could
  specify a glob pattern which instructs Vault to use a prefix match."
  Quote:
  "In addition,
  a + can be used to denote any number of characters
  bounded within a single path segment (this appeared in Vault 1.1)."
  Quote:
  "Informational:
  The glob character referred to in this
  documentation is the asterisk (*).
  It is not a regular expression and
  is only supported as the last character of the path!"
  Vault's priority rules use longest-prefix matching [vault][].
  Quote:
  "The policy rules that Vault applies are determined by the
  most-specific match available"
  Quote:
  "If the same pattern appears in multiple policies,
  we take the
  union of the capabilities."
- **Varnish VCL** uses PCRE regular expressions with `~` [varnish][]
  [pcre2][].
  Quote:
  "Varnish uses Perl-compatible regular expressions (PCRE)."
  Quote:
  "`~, !~` Match / non-match.
  Can either be used with regular
  expressions or ACLs."
  Quote:
  "Outside a character class,
  a dot in the pattern matches any one
  character in the subject string except (by default) a character that
  signifies the end of a line."
  PCRE2 calls a pattern anchored only when it must match at the start
  [pcre2][].
  Quote:
  "If all possible alternatives start with a circumflex,
  that is,
  if the pattern is constrained to match only at the start of the
  subject,
  it is said to be an "anchored" pattern."
  Varnish's own example anchors with `$`,
  so a rule that omits anchors
  is a likely over-grant;
  that is my reading of the quoted example
  [varnish][].
- **doas** matches identities and commands rather than regexes
  [doasconf][].
  Quote:
  "The last matching rule determines the action taken."
  Quote:
  "If no rule matches,
  the action is denied."
  Quote:
  "The command the user is allowed or denied to run."
  Quote:
  "Arguments to command.
  The command arguments provided by the
  user need to match those specified."

### Recorded mistakes that granted too much

- **sudoers:
  a wildcard in arguments.**
  The manual warns directly
  [sudoers][].
  Quote:
  "Wildcards in command line arguments should be used with care."
  Quote:
  "Wildcards can match any character,
  including white space."
  Quote:
  "In most cases,
  it is safer to use a regular expression to match
  command line arguments."
- **sudoers:
  negation plus relative paths.**
  The manual records a bypass
  [sudoers][].
  Quote:
  "One disadvantage of using a regular expression to match the
  command name is that it is not possible to match relative paths such
  as `./useradd` or `../sbin/useradd`."
  Quote:
  "This has security implications when a regular expression is
  used for the command name in conjunction with the negation operator,
  `!`,
  as such rules can be trivially bypassed."
  Quote:
  "Because of this,
  using a negated regular expression for the
  command name is strongly discouraged."
  The same warning is repeated for `fast_glob` [sudoers][].
  Quote:
  "The disadvantage of `fast_glob` is that it is unable to match
  relative paths such as `./ls` or `../bin/ls`."
  Quote:
  "As such,
  this flag should not be used when the sudoers file
  contains rules that contain negated path names which include globbing
  characters."
- **sudoers:
  a directory entry is broad.**
  The manual states the scope
  [sudoers][].
  Quote:
  "When you specify a directory in a Cmnd_List,
  the user will be
  able to run any file within that directory (but not in any
  sub-directories therein)."
- **Apache:
  `..` escaped an Alias.**
  Apache records CVE-2021-41773 and
  the incomplete fix CVE-2021-42013 [apache][].
  Quote:
  "A flaw was found in a change made to path normalization in
  Apache HTTP Server 2.4.49."
  Quote:
  "An attacker could use a path traversal attack to map URLs to
  files outside the directories configured by Alias-like directives."
  Quote:
  "This issue is known to be exploited in the wild."
- **Vault:
  a prefix glob without the slash.**
  Vault gives the example
  [vault][].
  Quote:
  "This means if you define a policy for "secret/foo*",
  the
  policy would also match "secret/foobar"."
  Vault also warns about slashes in templated paths [vault][].
  Quote:
  "The `deny_slash_in_templated_paths` configuration option
  controls whether using slashes (/) in the rendered output of identity
  templates generates a "permission denied" response."
- **Kubernetes:
  wildcard permissions grow with new kinds.**
  Its RBAC good
  practices warn [k8sgood][].
  Quote:
  "Avoid providing wildcard permissions when possible,
  especially
  to all resources."
  Quote:
  "As Kubernetes is an extensible system,
  providing wildcard
  access gives rights not just to all object types that currently exist
  in the cluster,
  but also to all object types which are created in the
  future."
- **AppArmor:
  directory matching needs a trailing slash.**
  The man page
  records this [apparmor][].
  Quote:
  "Only rules that match a trailing slash will match
  directories."
  Quote:
  "`/tmp/**` Files and directories anywhere underneath `/tmp`."
  Quote:
  "`/tmp/*` Files directly in `/tmp`."
- **CWE names the pattern faults.**
  CWE-625 names the missing beginning
  and end [cwe625][].
  Quote:
  "The product uses a regular expression that does not
  sufficiently restrict the set of allowed values."
  Quote:
  "Common errors include:
  not identifying the beginning and end of
  the target string;
  using wildcards instead of acceptable character
  ranges."
  CWE-180 names checking before canonicalization [cwe180][].
  Quote:
  "The product validates input before it is canonicalized."
  CWE-22 names `..` escaping a parent directory [cwe22][].
  Quote:
  "the product does not properly neutralize special elements
  within the pathname that can cause the pathname to resolve to a
  location that is outside of the restricted directory."
  CWE-41 names alternate spellings of one path [cwe41][].
  Quote:
  "Path equivalence involves the use of special characters in file
  and directory names."
  CWE-1333 names exponential regex cost [cwe1333][].
  Quote:
  "The product uses a regular expression with a worst-case
  computational complexity that is inefficient and possibly
  exponential."
- **The planning page's dot check has a primary basis.**
  PCRE2 says a
  dot matches any character except a line end [pcre2][].
  Quote:
  "Outside a character class,
  a dot in the pattern matches any one
  character in the subject string except (by default) a character that
  signifies the end of a line."
  CWE-625 lists wildcards and missing anchors together [cwe625][].
  Quote:
  "Common errors include:
  not identifying the beginning and end of
  the target string;
  using wildcards instead of acceptable character
  ranges."
- **Anchoring and slashes are the two recurring traps.**
  nginx's prefix
  rule is a plain string prefix,
  not a path-segment check [nginxloc][].
  Quote:
  "Among them,
  the location with the longest matching prefix is
  selected and remembered."
  sudoers explicitly prevents `/` from matching in a path wildcard,
  but
  not in an argument wildcard [sudoers][].
  Quote:
  "A forward slash (`/`) will not be matched by wildcards used in
  the file name portion of the command."
  AppArmor makes the same slash distinction with `*` and `**`
  [apparmor][].
  Quote:
  "`*` can substitute for any number of characters,
  excepting
  `/`"
  Quote:
  "`**` can substitute for any number of characters,
  including
  `/`"

## Question 6: Changing the rules, approving, and seeing a difference

### Checks such as `visudo`

- **`visudo`** locks the file,
  checks syntax,
  and refuses to save a bad
  edit [visudo][].
  Quote:
  "`visudo` edits the sudoers file in a safe fashion,
  analogous to
  `vipw(8)`."
  Quote:
  "`visudo` locks the sudoers file against multiple simultaneous
  edits,
  performs basic validity checks,
  and checks for syntax errors
  before installing the edited file."
  Quote:
  "`visudo` parses the sudoers file after editing and will not save
  the changes if there is a syntax error."
  Quote:
  "Upon finding an error,
  `visudo` will print a message stating the
  line number(s) where the error occurred and the user will receive the
  `What now?` prompt."
  Its check-only mode exits nonzero on error [visudo][].
  Quote:
  "If the check completes successfully,
  `visudo` will exit with a
  value of 0.
  If an error is encountered,
  `visudo` will exit with a value
  of 1."
  Quote:
  "The existing sudoers file (and any other files it includes)
  will be checked for syntax errors."
  `visudo` does not compare old and new files;
  it edits and checks one
  resulting file.
  That absence is my reading of the quoted manual.
  Quote:
  "Because the policy is evaluated in its entirety,
  it is not
  sufficient to check an individual sudoers include file for syntax
  errors."
- **`sudo -l`** shows the resulting privileges before a command runs
  [sudo][].
  Quote:
  "If no command is specified,
  list the privileges for the invoking
  user (or the user specified by the `-U` option) on the current host."
  Quote:
  "If a command is specified and is permitted by the security
  policy for the invoking user"
  Quote:
  "the fully-qualified path to the command is displayed along with
  any args."
- **`doas -C`** checks its config and,
  given a command,
  prints the
  matching decision without running anything [doas1][].
  Quote:
  "Parse and check the configuration file config,
  then exit."
  Quote:
  "If command is supplied,
  doas will also perform command
  matching."
  Quote:
  "In the latter case either `permit`,
  `permit nopass` or `deny`
  will be printed on standard output,
  depending on command matching
  results."
  Quote:
  "No command is executed."
  OpenDoas carries the same option [opendoas][].
  Quote:
  "Parse and check the configuration file"
  Quote:
  "No command is executed."
- **AppArmor's parser** can compile without loading into the kernel
  [apparmorparser][].
  Quote:
  "`-Q`,
  `--skip-kernel-load` Perform all actions except the
  actual loading of a profile into the kernel."
  Quote:
  "This is useful for testing profile generation,
  caching,
  etc,
  without making changes to the running kernel profiles."
  Quote:
  "`-d`,
  `--debug` Given once,
  only checks the profiles to ensure
  syntactic correctness."
- **`sshd -t` and `-T`** check config and optionally print the effective
  result [sshd8][].
  Quote:
  "`-t` Test mode.
  Only check the validity of the configuration
  file and sanity of the keys."
  Quote:
  "`-T` Extended test mode.
  Check the validity of the configuration
  file,
  output the effective configuration to stdout and then exit."
  Quote:
  "Specify the connection parameters to use for the `-T` extended
  test mode."
- **macOS** ships the same `sudo` and `visudo` code:
  Apple publishes a
  `sudo` repository whose `visudo` manual has the same safety text
  [apple sudo][].
  Quote:
  "`visudo` locks the sudoers file against multiple simultaneous
  edits,
  performs basic validity checks,
  and checks for syntax errors
  before installing the edited file."
  Quote:
  "`visudo` parses the sudoers file after editing and will not
  save the changes if there is a syntax error."
  Apple's support guide explains the user-facing `sudo` command
  [applesudo][].
  Quote:
  "To run commands with superuser privileges,
  use the sudo
  command.
  sudo stands for superuser do."
  Quote:
  "Only administrator users can use sudo."
- **Windows AppLocker** tests a policy without blocking apps [applocker][]
  [applockertest][].
  Quote:
  "Audit only Rules are audited but not enforced."
  Quote:
  "When a user runs an app affected by an AppLocker rule,
  the app
  binary is allowed to run."
  Quote:
  "However,
  the info about the binary is added to the AppLocker
  event log."
  Quote:
  "The Audit-only enforcement mode helps you identify the apps
  affected by the policy before the policy is enforced."
  Quote:
  "The `Test-AppLockerPolicy` Windows PowerShell cmdlet can be used
  to determine whether any of the code run on your reference PCs is
  blocked by the rules in your rule collection."
  Microsoft requires the Application Identity service for AppLocker to
  apply [applockertest][].
  Quote:
  "Because AppLocker uses the Application Identity service to
  verify the attributes of a file,
  you must configure it to start
  automatically in any one GPO that applies AppLocker rules."

### Showing a difference before it counts

- **Kubernetes `kubectl diff`** prints the would-be change and applies
  nothing [kubectldiff][].
  Quote:
  "Diff configurations specified by file name or stdin between the
  current online configuration,
  and the configuration as it would be if
  applied."
  Quote:
  "Exit status:
  0 No differences were found.
  1 Differences were
  found. >1 Kubectl or diff failed with an error."
- **Terraform plan** previews changes and makes apply ask for approval
  [terraform][].
  Quote:
  "The terraform plan command creates an execution plan,
  which lets
  you preview the changes that Terraform plans to make to your
  infrastructure."
  Quote:
  "The plan command alone does not actually carry out the proposed
  changes."
  Quote:
  "By default,
  the "apply" command automatically generates a new
  plan and prompts for you to approve it."
  Terraform also warns a saved plan can drift before apply [terraform][].
  Quote:
  "you should always re-check the final non-speculative plan before
  applying to make sure that it still matches your intent."
- **CloudFormation change sets** preview a stack change and apply only
  when executed [cfn][].
  Quote:
  "Change sets allow you to preview how proposed changes to a stack
  might impact your running resources,
  including the impact on resource
  properties and attributes."
  Quote:
  "CloudFormation makes the changes to your stack only when you
  decide to execute the change set."
  Quote:
  "After you execute a change,
  CloudFormation removes all change
  sets that are associated with the stack because they aren't applicable
  to the updated stack."
- **macOS launchd** has a property-list service definition and a
  `MachServices` registration key [launchdplist][].
  Quote:
  "property list files are expected to have their name end in
  `.plist`."
  Quote:
  "`MachServices <dictionary of booleans or a dictionary of dictionaries>`"
  Quote:
  "This optional key is used to specify Mach services to be
  registered with the Mach bootstrap sub-system."
  Apple's `launchctl` manual documents load and unload,
  and I found no
  syntax-check or diff option in it [launchctl][].
  Quote:
  "Load the specified configuration files or directories of
  configuration files."
  Quote:
  "Unload the specified configuration files or directories of
  configuration files."
- **macOS code signing** verifies a requirement with `codesign` before a
  build or rule is trusted [tner3127][].
  Quote:
  "`codesign --verify -v -R '=anchor apple and identifier = "com.apple.TextEdit"'`"
  Quote:
  "So TextEdit satisfies this requirement but Calculator does not."
- **Alpine** uses `doas -C` and OpenRC service management,
  with no
  systemd unit verifier [doas1][] [alpineoverview][].
  Quote:
  "The Openrc init system,
  script driven set-ups and that's it!"
- **Windows UAC** prompts a user before an elevated action,
  not before a
  rules-file edit [uac][].
  Quote:
  "With UAC,
  each application that requires the administrator
  access token must prompt the end user for consent."
- **1Password** asks the user for each new terminal session and shows the
  process being authorized [opsecurity][].
  Quote:
  "The user is shown a prompt containing the 1Password account
  display name (for example,
  AgileBits or Wendy Appleseed's Family) and
  the process being authorized (for example,
  iTerm2 or Terminal)."
  Quote:
  "The user must confirm the prompt for 1Password CLI to be
  granted access to the requested account details."
- **macOS privacy prompts** are approved on first use and keyed to a
  designated requirement [tner3127][].
  Quote:
  "macOS solves this problem by recording your app's DR in its
  database of apps authorized to access the microphone."
  Quote:
  "Each time your app tries to access the microphone,
  macOS checks
  that this version of the app satisfies the original DR."

### What went wrong with rules edits

- `visudo` checks syntax,
  not whether the policy grants too much;
  sudoers
  has broad constructs that only the author can judge [sudoers][].
  Quote:
  "If no command line arguments are specified,
  the user may run
  the command with any arguments they choose."
  Quote:
  "A directory is a fully qualified path name ending in a `/`."
  Quote:
  "When you specify a directory in a Cmnd_List,
  the user will be
  able to run any file within that directory."
- AppLocker's audit mode records what would happen,
  but still requires a
  separate enforcement step [applocker][].
  Quote:
  "Audit only Rules are audited but not enforced."
  Quote:
  "Enforce rules Rules are enforced."
- A saved plan can become stale before it is applied [terraform][].
  Quote:
  "other changes made to the target system in the meantime might
  cause the final effect of a configuration change to be different"
  Quote:
  "so you should always re-check the final non-speculative plan
  before applying to make sure that it still matches your intent."
- A change to a managed rules file can have no checker for its meaning,
  only for its syntax;
  `visudo` itself states what it checks [visudo][].
  Quote:
  "`visudo` parses the sudoers file after editing and will not
  save the changes if there is a syntax error."

## Question 7: Published breaks of stores that promised separation

- **Chrome App-Bound Encryption on Windows (2025).**
  The design put a
  privileged service between a same-user program and Chrome's key
  [chromeblog][].
  Quote:
  "Rather than allowing any app running as the logged in user to
  access this data,
  Chrome can now encrypt data tied to app identity,
  similar to how the Keychain operates on macOS."
  The published CVE found a COM registration hijack that made Chrome
  fall back to DPAPI [cve34090][].
  Quote:
  "A local low-privileged attacker can hijack the COM class
  identifier (CLSID) registration used by Chrome's elevation service and
  point it to a non-existent or malicious binary."
  Quote:
  "When this hijack occurs,
  Chrome silently falls back to the
  legacy cookie encryption mechanism (protected only by user-DPAPI)."
  Quote:
  "This flaw bypasses the protections intended by the AppBound
  encryption design and allows cookie theft from Chromium-based
  browsers."
  The documented break requires no memory read;
  it abuses service
  configuration and the service's fallback.
- **Chrome's own statement about the prior store.**
  Google says DPAPI did
  not keep one program of a person apart from another [chromeblog][].
  Quote:
  "However,
  the DPAPI does not protect against malicious
  applications able to execute code as the logged in user"
  Quote:
  "Because the App-Bound service is running with system
  privileges,
  attackers need to do more than just coax a user into
  running a malicious app."
- **macOS Keychain (2015).**
  A peer-reviewed-style study of Apple storage
  reported cross-app credential theft,
  including from App Store apps
  [xara][].
  Quote:
  "we found that the inter-app interaction services,
  including the
  keychain,
  WebSocket and NSConnection on OS X and URL Scheme on OS X and
  iOS,
  can all be exploited by the malware to steal such confidential
  information as the passwords for iCloud,
  email and bank,
  and the secret
  token of Evernote."
  Quote:
  "Even when it is unlocked,
  each app cannot touch another's
  keychain item unless this is permitted by the item's creator,
  as
  specified by its ACL."
  Quote:
  "However,
  we show how a subtle design weakness enables the
  malicious code to bypass the isolation and steal user credentials from
  other apps."
  Quote:
  "all the attacker needs to do is just identifying an existing
  item,
  removing it from the keychain and creating a new one of its own
  with the same attributes to wait for the target app to put its secret
  there."
  Quote:
  "Our app successfully hijacked the keychain item and obtained
  the user's Facebook password."
  Quote:
  "It further got through the MAC App Store's security checks."
  The app created an item whose ACL trusted the victim;
  the victim then
  wrote into the attacker-owned item.
  That is not a memory read;
  it is
  an item-ownership mistake.
- **Apple's Keychain partition list can be edited by the keychain password holder.**
  Apple's developer support answer says the `security` tool can bend the
  cross-team rule [appledts][].
  Quote:
  "Keychain partitioning,
  introduced in 10.12,
  prevents code from
  team A from accessing items created by team B."
  Quote:
  "One way to bend that last rule is with the `security` tool,
  and
  specifically with its `set-CCC-partition-list` commands."
  The manual requires the keychain password for that change [security1][].
  Quote:
  "You must present the keychain's password to change a partition
  list."
- **SPIRE workload identity (2026).**
  SPIRE's isolation depends on the
  node's process metadata [unit42][].
  Quote:
  "However,
  these guarantees rely on a core assumption shared by
  all identity systems that the underlying node is trusted."
  Quote:
  "Our research shows how an attacker with root can spoof the Linux
  control group (cgroup) information the SPIRE agent uses during workload
  attestation."
  Quote:
  "This tricks the agent into issuing a co-located workload's SVID
  to an attacker-controlled process."
  Quote:
  "Unit 42 has not observed this technique exploited in the wild."
  This break needs root on the node,
  so it does not apply to an
  unprivileged same-user program,
  but it shows the selector source can be
  changed by a more privileged actor.
- **Kubernetes Secrets.**
  Kubernetes documents that its Secret object does
  not isolate workloads by itself [k8ssecrets][].
  Quote:
  "Kubernetes Secrets are,
  by default,
  stored unencrypted in the
  API server's underlying data store (etcd)."
  Quote:
  "Anyone with API access can retrieve or modify a Secret,
  and so
  can anyone with access to etcd."
  Quote:
  "Additionally,
  anyone who is authorized to create a Pod in a
  namespace can use that access to read any Secret in that namespace;
  this includes indirect access such as the ability to create a
  Deployment."
  Quote:
  "The auth value there is base64 encoded;
  it is obscured but not
  secret."
  RBAC adds further escalation paths [k8sgood][].
  Quote:
  "Within Kubernetes RBAC there are a number of privileges which,
  if granted,
  can allow a user or a service account to escalate their
  privileges in the cluster or affect systems outside the cluster."
  Quote:
  "The exception to this is the escalate verb."
  Quote:
  "As noted in the RBAC documentation,
  users with this right can
  effectively escalate their privileges."
- **Polkit and sudo as setuid-root gates.**
  These are not secret stores,
  but they are the general pattern of one program reading a protected file
  on behalf of a person [qualyspwn][] [qualyssudo][].
  Quote:
  "any unprivileged local user can exploit this vulnerability to
  obtain full root privileges."
  Quote:
  "is exploitable by any local user (normal users and system users,
  sudoers and non-sudoers),
  without authentication."
  The same advisory notes `pkexec` is installed by default on major
  distributions [qualyspwn][].
  Quote:
  "pkexec is installed by default on all major Linux distributions."
- **SSH agent.**
  OpenSSH itself says the agent socket is user-separated
  and can be used by another instance of the same user [sshagent][].
  Quote:
  "It is accessible only to the current user,
  but is easily abused
  by root or another instance of the same user."
  Forwarding widens the exposure [sshconfig][].
  Quote:
  "Agent forwarding should be enabled with caution."
  Quote:
  "Users with the ability to bypass file permissions on the remote
  host (for the agent's Unix-domain socket) can access the local agent
  through the forwarded connection."
- **1Password's own accepted risks.**
  1Password documents limits of its
  per-terminal approval [opsecurity][].
  Quote:
  "A user or application with root/administrator level privileges
  on the same system may be able to circumvent one or more security
  measures and could obtain access to 1Password accounts through 1Password
  CLI without authorization if (and only if) the 1Password app is
  unlocked."
  Quote:
  "Applications that are granted accessibility permissions on
  macOS may be able to circumvent the authorization prompt."
  Quote:
  "The socket is owned by the current user/group,
  allowing any
  process started by this user to connect to it."
  Quote:
  "If the GID doesn't match,
  the connection is reset before any
  messages are accepted."
- **GNOME Keyring and KDE Wallet do not claim the break is a break.**
  Their documentation states the same-user exposure as a design choice
  [gnome][] [kdeintro][].
  Quote:
  "An example of security theater is giving the illusion that
  somehow one application running in a security context (such as your
  user session) can keep information from another application running in
  the same security context."
  Quote:
  "Once the wallet is opened,
  the contents can be read by any user
  process,
  so this may be a security issue."

## What this changes for the planning page

The following are readings of these sources,
not owner decisions.

- The foundation's extra-group key guard has a working precedent in
  1Password's GID check on Unix sockets [opsecurity][].
  It also inherits the setuid/setgid refusal documented by Linux and
  systemd [nnpr][] [mount2][] [run0][],
  and the fact that a same-user process
  can open the socket [opsecurity][].
- A service with a socket is the cross-platform pattern with a shipped
  product on each system:
  1Password on macOS,
  Linux and Windows
  [opsecurity][];
  Chrome on Windows [chromeblog][];
  Keychain on macOS
  [applekeychain][];
  systemd credentials and `run0` on systemd Linux
  [systemdcreds][] [run0][].
  It is not available on Alpine as a systemd feature,
  because Alpine uses
  OpenRC [alpineoverview][].
- App passwords kept only as hashes must be long random values if the hash
  is fast [nist][] [owaspmulti][];
  a short 16-digit value would need a salted
  slow hash under NIST's rule [nist][].
  Prefixes and a checksum are a separate,
  proven leak-detection aid
  [githubtokens][].
- Program identity by path,
  hash,
  signature or process number has a known
  primary-source failure mode on each platform:
  SPIRE's `cmdline` and symlink limits [spireissue][],
  polkit's PID fallback
  [polkitprocess][],
  Apple's DR limits [tner3127][],
  Keychain ACL hijack
  [xara][],
  AppLocker's writable-path warning [applocker][],
  and Chrome's
  path-only service check [xaitax][] [cve34090][].
- Pattern rules in sudoers,
  nginx,
  AppArmor,
  Kubernetes and Vault share
  the traps CWE-625,
  CWE-180,
  CWE-22 and CWE-41 name:
  anchor the whole
  text,
  decide what `/` matches,
  canonicalize before checking,
  and keep
  the glob from crossing a segment [sudoers][] [apparmor][] [k8srbac][] [vault][]
  [cwe625][] [cwe180][] [cwe22][] [cwe41][].
- The change workflows I found split into syntax checks (`visudo`,
  `doas -C`,
  `apparmor_parser -Q`,
  `sshd -t`,
  AppLocker audit) and
  diff-before-apply tools (`kubectl diff`,
  Terraform plan,
  CloudFormation
  change sets);
  the local OS rule files have the first and not the second
  [visudo][] [doas1][] [apparmorparser][] [sshd8][] [applocker][] [kubectldiff][]
  [terraform][] [cfn][].

## What could not be settled

- I did not run any of these systems or products;
  all findings come from
  their documentation and source on 2026-12-24.
- The 1Password Linux desktop app's support on Alpine was not stated in
  the installer page;
  only the CLI package is documented there
  [opgetstarted][].
- I found no Apple document giving a `no_new_privs` equivalent or a
  per-process sandbox test for 1Password's or Chrome's service on macOS.
- I found no primary Apple manual page for `plutil`;
  the `plutil` syntax
  check is therefore not quoted here.
- I did not read the original CyberArk C4 research page through the
  fetch tool;
  its URL returned a marketing page and no article text.
  The CVE advisory text is used instead [cve34090][].
- The Chrome injection bypass is excluded by the owner's memory limit;
  only the COM hijack and fallback are recorded here [cve34090][].
  Quote:
  "An attacker could inject code into Chrome browser and call the
  IPC interface."
- Whether Windows AppContainer or a restricted token blocks 1Password's
  named-pipe check was not stated in the vendor document.
- Alpine's `doas` package is setuid root;
  I did not verify whether its
  `no_new_privs` refusal has a workaround in Alpine's own docs.
- The planning page records a trial where `secret` refuses a dot not
  written `[.]`;
  I found CWE-625 and PCRE2 support the concern,
  but I
  found no existing product that enforces exactly that rule.
- No source I read gives a current macOS partition-list bypass beyond
  the Apple developer support answer and the 2015 Keychain item study
  [appledts][] [xara][].

## Sources

[sshkeysign]: https://man.openbsd.org/ssh-keysign.8
[unixchkpwd]: https://man7.org/linux/man-pages/man8/unix_chkpwd.8.html
[pamunix]: https://man7.org/linux/man-pages/man8/pam_unix.8.html
[qualyspwn]: https://www.qualys.com/2022/01/25/cve-2021-4034/pwnkit.txt
[qualyssudo]: https://www.qualys.com/2021/01/26/cve-2021-3156/baron-samedit-heap-based-overflow-sudo.txt
[run0]: https://www.freedesktop.org/software/systemd/man/latest/run0.html
[systemdcreds]: https://systemd.io/CREDENTIALS/
[systemdcredsman]: https://www.freedesktop.org/software/systemd/man/latest/systemd-creds.html
[opsecurity]: https://developer.1password.com/docs/cli/app-integration-security/
[polkit8]: https://www.freedesktop.org/software/polkit/docs/latest/polkit.8.html
[applekeychain]: https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web
[keyrings7]: https://man7.org/linux/man-pages/man7/keyrings.7.html
[sessionkeyring]: https://man7.org/linux/man-pages/man7/session-keyring.7.html
[userkeyring]: https://man7.org/linux/man-pages/man7/user-keyring.7.html
[dpapi]: https://learn.microsoft.com/en-us/windows/win32/seccrypto/example-c-program-using-cryptprotectdata
[mscng]: https://learn.microsoft.com/en-us/windows/win32/seccertenroll/cng-key-storage-providers
[appleappsandbox]: https://developer.apple.com/documentation/security/app-sandbox
[msappcontainer]: https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation
[msrestrictedtoken]: https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-createrestrictedtoken
[gnome]: https://wiki.gnome.org/Projects/GnomeKeyring/SecurityPhilosophy
[kdeintro]: https://docs.kde.org/stable_kf6/en/kwalletmanager/kwalletmanager/introduction.html
[kdeaccess]: https://docs.kde.org/stable_kf6/en/kwalletmanager/kwalletmanager/wallet-access-control.html
[secretspec]: https://specifications.freedesktop.org/secret-service/latest/ch10.html
[alpineoverview]: https://wiki.alpinelinux.org/wiki/Alpine_Linux:Overview
[openrc]: https://wiki.alpinelinux.org/wiki/OpenRC
[doasapk]: https://raw.githubusercontent.com/alpinelinux/aports/master/main/doas/APKBUILD
[opgetstarted]: https://developer.1password.com/docs/cli/get-started/
[appleacl]: https://developer.apple.com/documentation/security/access-control-lists
[appledts]: https://developer.apple.com/forums/thread/746931
[chromeblog]: https://security.googleblog.com/2024/07/improving-security-of-chrome-cookies-on.html
[nnpr]: https://docs.kernel.org/userspace-api/no_new_privs.html
[mount2]: https://man7.org/linux/man-pages/man2/mount.2.html
[systemdexec]: https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html
[bwrap]: https://github.com/containers/bubblewrap/blob/main/README.md
[tner3127]: https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements
[uac]: https://learn.microsoft.com/en-us/windows/security/identity-protection/user-account-control/how-user-account-control-works
[sshagent]: https://man.openbsd.org/ssh-agent.1
[sshadd]: https://man.openbsd.org/ssh-add.1
[githubtokens]: https://github.blog/engineering/platform-security/behind-githubs-new-authentication-token-formats/
[gitlabauth]: https://docs.gitlab.com/development/authentication/
[googleapp]: https://support.google.com/accounts/answer/185833
[owaspsecrets]: https://cheatsheetseries.owasp.org/cheatsheets/Secrets_Management_Cheat_Sheet.html
[nist]: https://pages.nist.gov/800-63-4/sp800-63b.html
[owasppw]: https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html
[owaspmulti]: https://cheatsheetseries.owasp.org/cheatsheets/Multi_Tenant_Security_Cheat_Sheet.html
[githubaudit]: https://docs.github.com/en/enterprise-cloud@latest/organizations/keeping-your-organization-secure/managing-security-settings-for-your-organization/identifying-audit-log-events-performed-by-an-access-token
[phc]: https://github.com/C2SP/C2SP/blob/main/phc-strings.md
[cwe916]: https://cwe.mitre.org/data/definitions/916.html
[cwe759]: https://cwe.mitre.org/data/definitions/759.html
[githubpat]: https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens
[gitlabpat]: https://docs.gitlab.com/user/profile/personal_access_tokens/
[githubscan]: https://docs.github.com/en/code-security/secret-scanning/introduction/about-secret-scanning
[procexe]: https://man7.org/linux/man-pages/man5/proc_pid_exe.5.html
[apparmor]: https://manpages.ubuntu.com/manpages/noble/man5/apparmor.d.5.html
[spireunix]: https://github.com/spiffe/spire/blob/main/doc/plugin_agent_workloadattestor_unix.md
[polkitprocess]: https://polkit.pages.freedesktop.org/polkit/PolkitUnixProcess.html
[pidfd]: https://man7.org/linux/man-pages/man2/pidfd_open.2.html
[spirepeertracker]: https://github.com/spiffe/spire/blob/main/pkg/common/peertracker/peertracker.go
[spireissue]: https://github.com/spiffe/spire/issues/5860
[execve]: https://man7.org/linux/man-pages/man2/execve.2.html
[doasconf]: https://man.openbsd.org/doas.conf.5
[security1]: https://github.com/apple-oss-distributions/Security/blob/main/SecurityTool/macOS/security.1
[xnukernprot]: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/kern_prot.c
[xnufork]: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/kern_fork.c
[xnuprocinfo]: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/proc_info.c
[xara]: https://ar5iv.labs.arxiv.org/html/1505.06836
[authenticode]: https://learn.microsoft.com/en-us/windows/win32/seccrypto/time-stamping-authenticode-signatures
[applocker]: https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/working-with-applocker-rules
[xaitax]: https://github.com/xaitax/Chrome-App-Bound-Encryption-Decryption/blob/main/docs/RESEARCH.md
[cve34090]: https://github.com/advisories/GHSA-763x-q553-5w8v
[sudoers]: https://www.sudo.ws/docs/man/sudoers.man/
[nginxloc]: https://nginx.org/en/docs/http/ngx_http_core_module.html#location
[apache]: https://httpd.apache.org/security/vulnerabilities_24.html
[k8srbac]: https://kubernetes.io/docs/reference/access-authn-authz/rbac/
[vault]: https://developer.hashicorp.com/vault/docs/concepts/policies
[vaultapprole]: https://developer.hashicorp.com/vault/docs/auth/approle
[varnish]: https://manpages.debian.org/bookworm/varnish/vcl.7.en.html
[pcre2]: https://man7.org/linux/man-pages/man3/pcre2pattern.3.html
[k8sgood]: https://kubernetes.io/docs/concepts/security/rbac-good-practices/
[cwe625]: https://cwe.mitre.org/data/definitions/625.html
[cwe180]: https://cwe.mitre.org/data/definitions/180.html
[cwe22]: https://cwe.mitre.org/data/definitions/22.html
[cwe41]: https://cwe.mitre.org/data/definitions/41.html
[cwe1333]: https://cwe.mitre.org/data/definitions/1333.html
[visudo]: https://www.sudo.ws/docs/man/visudo.man/
[apple sudo]: https://github.com/apple-oss-distributions/sudo/blob/main/sudo/docs/visudo.man.in
[applesudo]: https://support.apple.com/guide/terminal/apd5b0b6259-a7d4-4435-947d-0dff528912ba/mac
[sudo]: https://www.sudo.ws/docs/man/sudo.man/
[doas1]: https://man.openbsd.org/doas.1
[opendoas]: https://github.com/Duncaen/OpenDoas/blob/master/doas.1
[apparmorparser]: https://manpages.ubuntu.com/manpages/noble/man8/apparmor_parser.8.html
[sshd8]: https://man.openbsd.org/sshd.8
[applockertest]: https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/test-and-update-an-applocker-policy
[kubectldiff]: https://kubernetes.io/docs/reference/kubectl/generated/kubectl_diff/
[terraform]: https://developer.hashicorp.com/terraform/cli/commands/plan
[cfn]: https://docs.aws.amazon.com/AWSCloudFormation/latest/UserGuide/using-cfn-updating-stacks-changesets.html
[launchdplist]: https://github.com/apple-oss-distributions/launchd/blob/main/man/launchd.plist.5
[launchctl]: https://github.com/apple-oss-distributions/launchd/blob/main/man/launchctl.1
[k8ssecrets]: https://kubernetes.io/docs/concepts/configuration/secret/
[unit42]: https://unit42.paloaltonetworks.com/spiffe-spire-identity-misuse/
[sshconfig]: https://man.openbsd.org/ssh_config.5
