# Node.js 26.15.0 with `NODE_OPTIONS=--permission-audit` drops CommonJS self-references

Written 2026-12-15T23:14:34-05:00 by a Pi writer run for issue 6990,
from the installed Node and its source at tag `v26.15.0`
(`d818f1a89471e73fe9d139b743784b7a9d24224c`).
This record is unapproved and non-final.
Checked:
the `TraverseParent` permission branch in `src/node_modules.cc`,
the permission-model entry points in `src/env.cc` and `src/permission/`,
the ESM self-reference path,
and probes on Node.js 26.13.1,
26.14.0 and 26.15.0.
Open:
no upstream filing,
and no repository code or test pins `TraverseParent` directly in this package's suite.

## Symptom

On this machine,
whose sessions carry `NODE_OPTIONS=--permission-audit`,
a CommonJS loader created inside a package cannot resolve that package by its own name.
With `createRequire(import.meta.url)` from `package/pnpm-override/shim-readable-stream`,
`require.resolve` answers `MODULE_NOT_FOUND` for all three requests:

```text
@monochromatic-dev/pnpm-override-shim-readable-stream
@monochromatic-dev/pnpm-override-shim-readable-stream/lib/_stream_writable.js
@monochromatic-dev/pnpm-override-shim-readable-stream/package.json
```

The failure verbatim for the deep path is:

```text
Error: Cannot find module '@monochromatic-dev/pnpm-override-shim-readable-stream/lib/_stream_writable.js'
Require stack:
- /…/package/pnpm-override/shim-readable-stream/index.unit.test.ts
```

The same loader answers all three under `env -u NODE_OPTIONS`,
and `import.meta.resolve` finds all three while the audit flag is inherited.
The repository cases that failed on `main` under the inherited flag were:

- `deep imports` in `package/pnpm-override/shim-readable-stream/index.unit.test.ts`;
- the by-name case in `package/pnpm-override/stub-throwing/index.unit.test.ts`.

Both tests anchored `createRequire` inside the package and then required the package's own manifest name.

## Root cause

The issue's reading that Node.js 26.15.0 cannot require itself by name is not general.
The same binary with `NODE_OPTIONS` unset resolves all three requests.
The trigger is audit mode in the permission model,
and the deciding code is in the C++ package-config lookup that the CommonJS self-reference uses.

### CommonJS self-reference asks for the nearest package config

`Module._resolveFilename` tries self-resolution before walking `node_modules`,
and `trySelf` calls `packageJsonReader.getNearestParentPackageJSON(parentPath)`.
A missing package config makes `trySelf` return `false`,
so resolution falls through to a `node_modules` lookup that cannot find the package itself.

```js
// lib/internal/modules/cjs/loader.js:1586-1593 (v26.15.0)
  // Try module self resolution first
  const selfResolved = trySelf(parentPath, request, conditions);
  if (selfResolved) {
    const cacheKey = request + '\x00' +
         (paths.length === 1 ? paths[0] : ArrayPrototypeJoin(paths, '\x00'));
    Module._pathCache[cacheKey] = selfResolved;
    return selfResolved;
  }
```

```js
// lib/internal/modules/cjs/loader.js:670-688 (v26.15.0)
function trySelf(parentPath, request, conditions) {
  if (!parentPath) { return false; }

  const pkg = packageJsonReader.getNearestParentPackageJSON(parentPath);
  if (pkg?.data.exports === undefined || pkg.data.name === undefined) {
    return false;
  }

  let expansion;
  if (request === pkg.data.name) {
    expansion = '.';
  } else if (StringPrototypeStartsWith(request, `${pkg.data.name}/`)) {
    expansion = '.' + StringPrototypeSlice(request, pkg.data.name.length);
  } else {
    return false;
  }

  return resolveExpansion(expansion, pkg.path, pkg.data, parentPath, conditions);
}
```

Source:
[`lib/internal/modules/cjs/loader.js:1586-1593`][loader-self-call]
and [`lib/internal/modules/cjs/loader.js:670-688`][loader-try-self].
Both links were opened in `agent-browser` and showed the quoted lines.

`getNearestParentPackageJSON` receives an undefined native result as "no `package.json` above this path":

```js
// lib/internal/modules/package_json_reader.js:196-220 (v26.15.0)
function getNearestParentPackageJSON(checkPath) {
  const permissionEnabled = permission.isEnabled();
  const cache = permissionEnabled ? moduleToParentPackageJSONCache : directoryToParentPackageJSONPathCache;
  const key = permissionEnabled ? checkPath : getTraversalStartDirectory(checkPath);
  let parentPackageJSONPath = cache.get(key);
  if (parentPackageJSONPath === undefined) {
    const result = loaderMethods.getNearestParentPackageJSON(checkPath);
    if (result === undefined) {
      parentPackageJSONPath = null;
    } else {
      const packageConfig = deserializePackageJSON(checkPath, result);
      parentPackageJSONPath = packageConfig.path;
      if (!deserializedPackageJSONCache.has(parentPackageJSONPath)) {
        deserializedPackageJSONCache.set(parentPackageJSONPath, packageConfig);
      }
    }
    cache.set(key, parentPackageJSONPath);
  }

  if (parentPackageJSONPath === null) {
    // No package.json above this path: same shape as before, carrying the queried path.
    return deserializePackageJSON(checkPath, undefined);
  }
  return deserializedPackageJSONCache.get(parentPackageJSONPath);
}
```

Source:
[`lib/internal/modules/package_json_reader.js:196-220`][package-reader-nearest].
The link was opened in `agent-browser` and showed `getNearestParentPackageJSON`.

### The native walk reads the permission check as an absent package

The native method behind that call is `BindingData::GetNearestParentPackageJSON`,
which delegates to `TraverseParent`.
`TraverseParent` enables a permission check whenever the model is enabled,
and returns `nullptr` on a denied check instead of reporting the permission result.

```cpp
// src/node_modules.cc:375-415 (v26.15.0)
const BindingData::PackageConfig* BindingData::TraverseParent(
    Realm* realm, const std::filesystem::path& check_path) {
  std::filesystem::path current_path = check_path;
  auto env = realm->env();
  const bool is_permissions_enabled = env->permission()->enabled();

  do {
    current_path = current_path.parent_path();

    // We don't need to try "/"
    if (current_path.parent_path() == current_path) {
      break;
    }

    // Stop the search when the process doesn't have permissions
    // to walk upwards
    if (is_permissions_enabled) {
      if (!env->permission()->is_granted(
              env,
              permission::PermissionScope::kFileSystemRead,
              ConvertGenericPathToUTF8(current_path))) [[unlikely]] {
        return nullptr;
      }
    }

    // Check if the path ends with `/node_modules`
    if (current_path.filename() == "node_modules") {
      return nullptr;
    }

    auto package_json_path = current_path / "package.json";

    auto package_json =
        GetPackageJSON(realm, ConvertPathToUTF8(package_json_path), nullptr);
    if (package_json != nullptr) {
      return package_json;
    }
  } while (true);

  return nullptr;
}
```

Source:
[`src/node_modules.cc:375-415`][node-modules-traverse-parent].
The link was opened in `agent-browser` and showed the permission branch.

### Audit mode enables the check and denies nothing

`--permission-audit` calls `EnablePermissions()` and then `EnableWarningOnly()`:

```cpp
// src/env.cc:1110-1115 (v26.15.0)
  if (options_->permission || options_->permission_audit) {
    permission()->EnablePermissions();
    static const std::array args = {std::string("*")};
    if (options_->permission_audit) {
      permission()->EnableWarningOnly();
    }
```

Source:
[`src/env.cc:1110-1115`][env-audit-enables].
The link was opened in `agent-browser` and showed `EnableWarningOnly()`.

With the model enabled and no `--allow-fs-read` grants,
`Permission::is_granted` calls `is_scope_granted`,
which publishes the denial and still returns the false grant result.
`FSPermission::is_granted` returns false for a read path because no read is allowed.

```cpp
// src/permission/permission.h:91-98 (v26.15.0)
  FORCE_INLINE bool is_granted(Environment* env,
                               PermissionScope permission,
                               std::string_view res = "") const {
    if (!enabled_) [[likely]] {
      return true;
    }
    return is_scope_granted(env, permission, res);
  }
```

```cpp
// src/permission/permission.cc:314-332 (v26.15.0)
bool Permission::is_granted_quiet(Environment* env,
                                  PermissionScope permission,
                                  std::string_view res) const {
  if (!enabled_) [[likely]] {
    return true;
  }
  CHECK(permission != PermissionScope::kPermissionsRoot &&
        permission != PermissionScope::kPermissionsCount);
  auto& perm_node = nodes_[static_cast<size_t>(permission)];
  return perm_node && perm_node->is_granted(env, permission, res);
}

bool Permission::is_scope_granted(Environment* env,
                                  PermissionScope permission,
                                  std::string_view res) const {
  const bool result = is_granted_quiet(env, permission, res);
  if (!result) Publish(env, permission, res, /*dropped=*/false);
  return result;
}
```

```cpp
// src/permission/fs_permission.cc:244-266 (v26.15.0)
bool FSPermission::is_granted(Environment* env,
                              PermissionScope perm,
                              std::string_view param = "") const {
  RwLock::ScopedReadLock lock(lock_);
  switch (perm) {
    case PermissionScope::kFileSystem:
      return allow_all_in_ && allow_all_out_;
    case PermissionScope::kFileSystemRead:
      if (param.empty()) {
        return allow_all_in_;
      }
      return !deny_all_in_ &&
             (allow_all_in_ || is_tree_granted(env, &granted_in_fs_, param));
    case PermissionScope::kFileSystemWrite:
      if (param.empty()) {
        return allow_all_out_;
      }
      return !deny_all_out_ &&
             (allow_all_out_ || is_tree_granted(env, &granted_out_fs_, param));
    default:
      return false;
  }
}
```

Sources:
[`src/permission/permission.h:91-98`][permission-is-granted],
[`src/permission/permission.cc:314-332`][permission-is-scope-granted],
and [`src/permission/fs_permission.cc:244-266`][fs-permission-is-granted].
Each link was opened in `agent-browser` and showed the quoted function.

Other permission checks guard their refusal with `warning_only()`,
so audit mode continues instead of denying access:

```cpp
// src/permission/permission.h:23-36 (v26.15.0)
#define THROW_IF_INSUFFICIENT_PERMISSIONS(env, perm, resource, ...)            \
  do {                                                                         \
    node::Environment* env__ = (env);                                          \
    const node::permission::PermissionScope perm__ = (perm);                   \
    const auto resource__ = (resource);                                        \
    if (!env__->permission()->is_granted(env__, perm__, resource__))           \
        [[unlikely]] {                                                         \
      if (!env__->permission()->warning_only()) {                              \
        node::permission::Permission::ThrowAccessDenied(                       \
            env__, perm__, resource__);                                        \
        return __VA_ARGS__;                                                    \
      }                                                                        \
    }                                                                          \
  } while (0)
```

Source:
[`src/permission/permission.h:23-36`][permission-throw-macro].
The link was opened in `agent-browser` and showed the `warning_only()` guard.

`TraverseParent` has no such guard:
a false `is_granted` becomes `nullptr`,
so audit mode changes package resolution while denying no access.
The Node documentation says audit mode throws no `ERR_ACCESS_DENIED` and execution continues normally:

- [`doc/api/permissions.md:153-160`][permissions-audit-doc] says access is not denied and no
  `ERR_ACCESS_DENIED` error is thrown.
- [`doc/api/cli.md:2570-2583`][cli-audit-doc] says the flag was added in v25.8.0 and that
  `--allow-*` flags are not needed in audit mode because no access is denied.

Both documentation links were opened in `agent-browser` and showed the quoted text.

### ESM self-reference uses a different lookup

`import.meta.resolve` goes through `getPackageJSONURL`,
which calls `getPackageScopeConfig(base)` rather than `getNearestParentPackageJSON`:

```js
// lib/internal/modules/package_json_reader.js:335-345 (v26.15.0)
function getPackageJSONURL(specifier, base) {
  const { packageName, packageSubpath, isScoped } = parsePackageName(specifier, base);

  // ResolveSelf
  const packageConfig = getPackageScopeConfig(base);
  if (packageConfig.exists) {
    if (packageConfig.exports != null && packageConfig.name === packageName) {
      const packageJSONPath = packageConfig.pjsonPath;
      return { packageJSONUrl: pathToFileURL(packageJSONPath), packageJSONPath, packageSubpath };
    }
  }
```

Source:
[`lib/internal/modules/package_json_reader.js:335-345`][package-reader-esm-self].
The link was opened in `agent-browser` and showed the `ResolveSelf` branch.

In v26.15.0 the native `GetPackageScopeConfig` has no permission check before `GetPackageJSON`:

```cpp
// src/node_modules.cc:588-610 (v26.15.0)
    auto file_url = url::FileURLToPath(realm->env(), *package_json_url);
    if (!file_url) {
      url::ThrowInvalidURL(realm->env(), resolved.ToStringView(), std::nullopt);
      return;
    }
    BufferValue file_path_buf(realm->isolate(),
                              String::NewFromUtf8(realm->isolate(),
                                                  file_url->c_str(),
                                                  NewStringType::kInternalized,
                                                  file_url->size())
                                  .ToLocalChecked());
    ToNamespacedPath(realm->env(), &file_path_buf);
    error_context.specifier = resolved.ToString();
    auto package_json =
        GetPackageJSON(realm, file_path_buf.ToStringView(), &error_context);
    if (package_json != nullptr) {
```

Source:
[`src/node_modules.cc:588-610`][node-modules-scope-config].
The link was opened in `agent-browser` and showed the `GetPackageJSON` call.
That difference is why `import.meta.resolve` found the paths while `require.resolve` did not.

Node main after the v26.15.0 tag added a permission check in `GetPackageScopeConfig` as well,
in [nodejs/node PR 68076](https://github.com/nodejs/node/pull/68076)
(commit `1beb398481a6ce4f0faa5bda1682cc23e1194d06`).
That change did not alter `TraverseParent`;
it was read from the merged commit on 2026-12-16 and not built or run here.

## Verification

Version under test:
Node.js `v26.15.0`,
the version in this repository's `chromapm.lock.json`,
installed at `~/.local/share/monochromatic-dev/toolchain/node/26.15.0/node-v26.15.0-linux-x64/bin/node`
(`node --version` printed `v26.15.0`).
The source quoted here is tag `v26.15.0`,
which peels to commit `d818f1a89471e73fe9d139b743784b7a9d24224c`
(`gh api repos/nodejs/node/git/refs/tags/v26.15.0`).
Node.js `v26.13.1` and `v26.14.0` are also installed on this machine
and were probed separately.

Harness,
run from `package/pnpm-override/shim-readable-stream` with `node` as the installed v26.15.0:

```sh
# Fails: the inherited audit flag makes all three require.resolve calls throw MODULE_NOT_FOUND.
NODE_OPTIONS=--permission-audit node --input-type=module -e '
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
for (const specifier of [
  "@monochromatic-dev/pnpm-override-shim-readable-stream",
  "@monochromatic-dev/pnpm-override-shim-readable-stream/lib/_stream_writable.js",
  "@monochromatic-dev/pnpm-override-shim-readable-stream/package.json",
])
  console.log(specifier, require.resolve(specifier));
'

# Works: the same binary without NODE_OPTIONS resolves all three.
env -u NODE_OPTIONS node --input-type=module -e '
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
for (const specifier of [
  "@monochromatic-dev/pnpm-override-shim-readable-stream",
  "@monochromatic-dev/pnpm-override-shim-readable-stream/lib/_stream_writable.js",
  "@monochromatic-dev/pnpm-override-shim-readable-stream/package.json",
])
  console.log(specifier, require.resolve(specifier));
'
```

A minimal disposable package with only `name`,
`type: "module"` and an `exports` map in its manifest reproduced the same failure for its own name,
root entry and deep path.

### Patterns that work cleanly

- `env -u NODE_OPTIONS node --input-type=module -e …` resolves the package name,
  the deep path and `package.json` through `require.resolve` on 26.13.1,
  26.14.0 and 26.15.0.
- `NODE_OPTIONS='--permission-audit --allow-fs-read=*' node --input-type=module -e …`
  resolves all three requests through `require.resolve` and `import.meta.resolve`.
- `NODE_OPTIONS='--permission --allow-fs-read=*' node --input-type=module -e …`
  resolves all three requests through both resolvers.
- Requiring the package by name from a disposable consumer whose `node_modules` links it
  succeeds under the inherited `--permission-audit` flag in this repository's tests.

### Patterns that fail

- Inherited `NODE_OPTIONS=--permission-audit`,
  with no `--allow-fs-read` grant:
  `require.resolve` throws `MODULE_NOT_FOUND` for the own name,
  the own deep path and the own `package.json`.
- The same failure appears on Node.js 26.13.1,
  26.14.0 and 26.15.0 under `NODE_OPTIONS=--permission-audit`.
- `import.meta.resolve` still succeeds for all three paths on 26.15.0,
  so it cannot be used as a probe for the CommonJS resolver.

## Second symptom: an ESM file in a `"type": "commonjs"` package exits 0 and runs nothing

Added 2026-12-24T18:03:30-05:00 by a Claude writer agent,
from the installed Node.js `v26.15.1`.
This section is unapproved and non-final.

A `.ts` or `.js` file that uses ESM syntax (`import` or top-level `await`),
in a package whose manifest says `"type": "commonjs"`,
prints nothing and exits 0 under `--permission-audit`.
Without the flag it warns,
throws `SyntaxError` and exits 1.
A test file in that shape passes on this machine without running one case.
`package/pnpm-override/shim-ungap-structured-clone` was such a package when it got its first test.

### Reproduction

```sh
# run in an empty scratch folder
printf '{"type":"commonjs"}\n' > package.json
printf "console.log('before');\nawait 1;\n" > case.ts
# prints only the status line: status 0
env -u NODE_OPTIONS node --permission-audit case.ts; echo "status $?"
# prints the warning and "SyntaxError: await is only valid in async functions ...", then status 1
env -u NODE_OPTIONS node case.ts; echo "status $?"
```

Also observed with the same result under the flag:
`case.js` with the same two lines,
and a `.ts` or `.js` file holding a static `import`.
Not affected (status 1 with and without the flag):
a `.cts` file with top-level `await`,
a `.cjs` file with a syntax error or a `throw`,
and a `.mjs` file with a syntax error.
A package with no `type` field ran the file the same way with and without the flag.

### Cause, as far as it was read

The loader trace (`NODE_DEBUG=module,esm`) under the flag shows the CommonJS loader load the file,
then the ESM loader translate the same file as `commonjs-typescript`,
wrap the module the CommonJS loader already marks as loaded,
with empty `exports`,
and finish.

The reading that joins this to the `Root cause` section of this record is an inference,
not traced in the source:
the CommonJS loader's package lookup misses the `"type": "commonjs"` field under the flag,
so it treats the file as of unknown format and hands it to the ESM loader,
whose own lookup does find the field.
No source of `v26.15.1` was read for this section.

### Workarounds

- Give the package `"type": "module"`,
  which files named `.cjs` and `.d.cts` ignore.
  Tradeoff:
  a `.js` file of that package would change format;
  the shim package has none.
- Run the file with `env -u NODE_OPTIONS`.
  Tradeoff:
  it drops every flag the session put there.
  The Pants test tasks pass only the variables in their `extra_env_vars`,
  which does not list `NODE_OPTIONS`,
  so the flag does not reach them.

Nothing was filed or posted for this symptom either.

## Verified workarounds

### Unset `NODE_OPTIONS` for the command

```sh
env -u NODE_OPTIONS mise run //package/pnpm-override/shim-readable-stream:test:unit
```

Tradeoff:
it drops every flag the session put in `NODE_OPTIONS`,
not only `--permission-audit`,
and it removes the audit for this command's process tree.
The deep-import test passed this way on `main`,
and the probe resolved all three requests.
It changes nothing outside the command's own processes.

### Keep audit and grant file-system read

```sh
NODE_OPTIONS='--permission-audit --allow-fs-read=*' node --input-type=module -e …
```

Tradeoff:
it grants read access to every path for every Node process in the command's process tree,
so the audit no longer reports file-system read denials at all.
The probe resolved all three requests and `import.meta.resolve` still succeeded.
A narrower grant was not measured here.

### Load through a consumer instead of a self-reference

A package's own test can put the package in a disposable consumer's `node_modules`
and anchor `createRequire` at the consumer,
which is how a real consumer reaches the package.
The deep-import case of `shim-readable-stream` and the by-name case of `stub-throwing` were changed this way,
and both package suites passed under the inherited audit flag.

Tradeoff:
the test needs a disposable fixture directory and a symlink into its `node_modules`;
applications that call `require` by their own package name from inside their own folder
still fail under the audit flag until the Node-side check is changed.

## What does not work

- Treating the failure as a property of Node.js 26.15.0 alone:
  `env -u NODE_OPTIONS` with the same binary resolves all three requests.
- Treating `import.meta.resolve` success as proof that `require` works:
  the ESM path calls `getPackageScopeConfig`,
  which has no permission check in v26.15.0,
  while the CommonJS path calls `TraverseParent` and gets `nullptr`.
- Expecting a permission error such as `ERR_ACCESS_DENIED`:
  `TraverseParent` turns the denied check into `nullptr`,
  and `MODULE_NOT_FOUND` is the only error the caller sees.
- Reading `process.permission.has('fs.read', path)` as evidence that a read was refused:
  under `--permission-audit` it returns `false` while reads continue;
  the sibling record [the inspector coverage record][sibling-inspector-record] records that trap.
- Relying on self-reference for a package in this repository on this machine:
  the package must be reached through a consumer's `node_modules` link under the inherited audit flag.

## Upstream filing decision

Nothing was filed or posted.
The task forbade upstream filing,
and the six-constraint check also stops at constraint 4 for an agent-written filing.

1. Is it upstream's fault?
   Yes:
   the documentation says audit mode performs permission checks without denying access,
   while `TraverseParent`'s check returns `nullptr` and changes resolution.
   The false result is not guarded by `warning_only()` the way throwing call sites are.
2. Can upstream fix it?
   Yes:
   the `TraverseParent` permission branch could honor `warning_only()` or skip the denial in audit mode,
   like the macro call sites do.
   The fix was not prototyped here because constraint 4 fails and the task forbade filing.
3. Are they supporting this use case?
   The documentation describes audit mode as observing would-be denials without denying access,
   and Node ships self-reference tests for preload and REPL use.
   The case exercised here is an ordinary package folder with an `exports` map.
4. Would the repo welcome our contribution?
   No from this run:
   Node's `CONTRIBUTING.md` requires contributors to understand and verify every change,
   and `doc/contributing/ai-guidelines.md` says "Pull requests must not be opened by automated tooling,
   unless specifically approved in advance by the project."
   It also says AI-assisted communication must not be pasted messages generated entirely by AI.
   The AI policy link was opened in `agent-browser` and showed that sentence.
   This run is automated and was told to post nothing on GitHub.
5. Will they likely fix it?
   No duplicate issue was found in searches for `getNearestParentPackageJSON permission`,
   `TraverseParent permission`,
   `permission-audit createRequire`,
   and `permission-audit package.json` across open and closed Node issues,
   and no matching PR was found.
   Recent work in the same file merged PR 68076 adding a read check to `GetPackageScopeConfig`,
   so maintainers are active in this area,
   but no signal says they would reject a fix to `TraverseParent`.
6. Have we prototyped a minimal fix?
   No.
   A candidate direction is recorded in constraint 2,
   but no patch was written or run.

### Draft kept for audit only (do not file as-is)

~~~md
# --permission-audit makes CommonJS self-reference miss the package.json

Node.js 26.15.0,
with `NODE_OPTIONS=--permission-audit` on 26.13.1, 26.14.0 and 26.15.0,
a `createRequire` anchored in a package fails to resolve that package's own name,
an exported deep path and its `package.json` with `MODULE_NOT_FOUND`,
while the same binary with `NODE_OPTIONS` unset resolves all three
and `import.meta.resolve` keeps finding them.

`Module._resolveFilename` calls `trySelf`,
which calls `getNearestParentPackageJSON` and then `BindingData::TraverseParent`.
`TraverseParent` returns `nullptr` when `is_granted(..., kFileSystemRead, ...)` is false.
Under `--permission-audit`, `src/env.cc` enables the permission model and `warning_only`,
but `TraverseParent` never checks `warning_only`;
the denial becomes an absent `package.json` and self-reference falls through to `node_modules`.
The audit documentation says audit mode denies nothing.

Reproduction:
in a package directory whose `package.json` has `"name": "example-pkg"` and an `exports` map,
run `NODE_OPTIONS=--permission-audit node --input-type=module -e`
with `createRequire(import.meta.url).resolve("example-pkg")`.
The same call succeeds with `env -u NODE_OPTIONS`.

Suggested fix:
honor `warning_only()` in the `TraverseParent` permission branch,
or skip the permission-denying `return nullptr` in audit mode.
~~~

[loader-self-call]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/lib/internal/modules/cjs/loader.js#L1586-L1593
[loader-try-self]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/lib/internal/modules/cjs/loader.js#L670-L688
[package-reader-nearest]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/lib/internal/modules/package_json_reader.js#L196-L220
[node-modules-traverse-parent]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/node_modules.cc#L375-L415
[env-audit-enables]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/env.cc#L1110-L1115
[permission-is-granted]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/permission/permission.h#L91-L98
[permission-is-scope-granted]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/permission/permission.cc#L314-L332
[fs-permission-is-granted]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/permission/fs_permission.cc#L244-L266
[permission-throw-macro]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/permission/permission.h#L23-L36
[permissions-audit-doc]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/doc/api/permissions.md#L153-L160
[cli-audit-doc]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/doc/api/cli.md#L2570-L2583
[package-reader-esm-self]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/lib/internal/modules/package_json_reader.js#L335-L345
[node-modules-scope-config]: https://github.com/nodejs/node/blob/d818f1a89471e73fe9d139b743784b7a9d24224c/src/node_modules.cc#L588-L610

[sibling-inspector-record]: ./node-permission-audit-leaves-node-without-an-inspector-so-v8-coverage-writes-nothing.md
