#!/bin/bash
set -euxo pipefail
export DEBIAN_FRONTEND=noninteractive
ROOT=/root/round3
rm -rf -- /root/round3
mkdir -p "$ROOT/pub-gnupg" "$ROOT/wrong-gnupg"
chmod 700 "$ROOT/pub-gnupg" "$ROOT/wrong-gnupg"
if ! command -v flatpak >/dev/null || ! command -v ostree >/dev/null || ! command -v gpg >/dev/null || ! command -v sudo >/dev/null; then
  apt-get update -qq
  apt-get install -y -qq --no-install-recommends flatpak ostree gnupg curl sudo >/dev/null
fi
TRIAL_START=$(date +%s)
printf 'STEP trial-start %s\n' "$TRIAL_START"
export GNUPGHOME="$ROOT/pub-gnupg"
gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Trial Flatpak A <a@example.invalid>' rsa2048 sign never
FPR=$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/{print $10; exit}')
gpg --batch --armor --export-secret-keys "$FPR" > "$ROOT/key-a.asc"
gpg --batch --export "$FPR" > "$ROOT/pubkey-a.gpg"
GNUPGHOME="$ROOT/wrong-gnupg" gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Trial Flatpak B <b@example.invalid>' rsa2048 sign never
FPR_B=$(GNUPGHOME="$ROOT/wrong-gnupg" gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/{print $10; exit}')
GNUPGHOME="$ROOT/wrong-gnupg" gpg --batch --export "$FPR_B" > "$ROOT/pubkey-b.gpg"
unset GNUPGHOME

make_bundle() {
  version="$1"
  dir="$ROOT/source-$version"
  repo="$ROOT/app-$version"
  bundle="$ROOT/v$version.flatpak"
  mkdir -p "$dir/files/bin" "$dir/files/share/doc"
  printf '%s\n' "$version" > "$dir/files/bin/marker"
  chmod 755 "$dir/files/bin/marker"
  printf 'version %s\n' "$version" > "$dir/files/share/doc/version.txt"
  printf '[Application]\nname=dev.monochromatic.musicplayer\n' > "$dir/metadata"
  flatpak build-finish --command=marker --runtime=org.freedesktop.Platform/x86_64/26.08 --sdk=org.freedesktop.Sdk/x86_64/26.08 "$dir"
  ostree --repo="$repo" init --mode=archive
  GNUPGHOME="$ROOT/pub-gnupg" flatpak build-export --arch=x86_64 --subject="Trial version $version" --gpg-sign="$FPR" --gpg-homedir="$ROOT/pub-gnupg" "$repo" "$dir" stable
  GNUPGHOME="$ROOT/pub-gnupg" flatpak build-bundle "$repo" "$bundle" dev.monochromatic.musicplayer stable
}
make_bundle 1
make_bundle 2
make_bundle 3
make_bundle 4

if [ ! -f package/config/flatpak-r2-worker/dist/final/neutral/worker.mjs ]; then
  pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:build
fi
TOKEN=trial-write-token
printf 'FLATPAK_WRITE_TOKEN=%s\n' "$TOKEN" > package/config/flatpak-r2-worker/.dev.vars
chmod 600 package/config/flatpak-r2-worker/.dev.vars
rm -rf -- package/config/flatpak-r2-worker/.wrangler
if ./node_modules/.bin/launcher exec -- wrangler --version >/dev/null 2>&1; then
  WRANGLER=(./node_modules/.bin/launcher exec -- wrangler)
else
  mkdir -p "$ROOT/wrangler-tool"
  (cd "$ROOT/wrangler-tool" && printf '{"name":"trial-wrangler","private":true}\n' > package.json && pnpm add wrangler@4.177.0 --ignore-scripts)
  WRANGLER=("$ROOT/wrangler-tool/node_modules/.bin/wrangler")
fi
"${WRANGLER[@]}" dev --cwd package/config/flatpak-r2-worker --local --port 8787 --ip 127.0.0.1 --persist-to "$ROOT/wrangler-state" --var "FLATPAK_WRITE_TOKEN:$TOKEN" > "$ROOT/wrangler.log" 2>&1 &
WRANGLER_PID=$!
PROXY_PID=
cleanup() {
  status=$?
  if [ "$status" -ne 0 ]; then
    echo "TRIAL-ERROR status=$status"
    for out in "$ROOT"/*.out; do
      echo "===== $out"
      tail -80 "$out" 2>/dev/null || true
    done
    tail -80 "$ROOT/wrangler.log" 2>/dev/null || true
    tail -80 "$ROOT/proxy.log" 2>/dev/null || true
    tail -120 "$ROOT/http.log" 2>/dev/null || true
  fi
  if [ -n "$PROXY_PID" ]; then kill "$PROXY_PID" 2>/dev/null || true; fi
  kill "$WRANGLER_PID" 2>/dev/null || true
  rm --force -- package/config/flatpak-r2-worker/.dev.vars
  exit "$status"
}
trap cleanup EXIT
WORKER_READY=0
for _ in $(seq 1 90); do
  if curl --silent --output /dev/null http://127.0.0.1:8787/music-player.flatpakrepo; then WORKER_READY=1; break; fi
  sleep 1
done
if [ "$WORKER_READY" -ne 1 ]; then cat "$ROOT/wrangler.log"; exit 1; fi
echo "STEP worker-ready"
cat "$ROOT/wrangler.log" | tail -20
printf '%s\n' '-1' > "$ROOT/cut-after"
: > "$ROOT/http.log"
node --input-type=module -e '
import { createServer } from "node:http";
import { appendFileSync, readFileSync } from "node:fs";
const logFile = "/root/round3/http.log";
process.on("uncaughtException", (error) => {
  appendFileSync("/root/round3/proxy.log", `UNCAUGHT ${String(error)}\n${error.stack}\n`);
  process.exit(1);
});
let puts = 0;
createServer((request, response) => {
  const chunks = [];
  request.on("data", (chunk) => chunks.push(chunk));
  request.on("end", () => {
    const body = Buffer.concat(chunks);
    let cut = -1;
    try { cut = Number(readFileSync("/root/round3/cut-after", "utf8").trim()); } catch {}
    if (request.method === "PUT") {
      puts += 1;
      if (cut >= 0 && puts > cut) {
        appendFileSync(logFile, `${Date.now()} PUT ${request.url} 503 ${body.length} 0\n`);
        response.writeHead(503, { "Content-Type": "text/plain" });
        response.end("cut");
        return;
      }
    }
    const headers = {};
    if (request.headers.authorization) headers.authorization = request.headers.authorization;
    if (request.headers["content-type"]) headers["content-type"] = request.headers["content-type"];
    if (request.headers.accept) headers.accept = request.headers.accept;
    fetch("http://127.0.0.1:8787" + request.url, {
      method: request.method,
      headers,
      body: request.method === "PUT" ? body : undefined,
    }).then(async (answer) => {
      const bytes = Buffer.from(await answer.arrayBuffer());
      appendFileSync(logFile, `${Date.now()} ${request.method} ${request.url} ${answer.status} ${body.length} ${bytes.length}\n`);
      const out = {};
      for (const name of ["content-type", "content-length", "cache-control", "etag", "last-modified"]) {
        const value = answer.headers.get(name);
        if (value !== null) out[name] = value;
      }
      response.writeHead(answer.status, out);
      response.end(bytes);
    }).catch((error) => {
      appendFileSync(logFile, `${Date.now()} ${request.method} ${request.url} 502 ${body.length} 0\n`);
      response.writeHead(502);
      response.end(String(error));
    });
  });
}).listen(8788, "127.0.0.1");
' > "$ROOT/proxy.log" 2>&1 &
PROXY_PID=$!
PROXY_READY=0
for _ in $(seq 1 30); do
  if curl --silent --output /dev/null http://127.0.0.1:8788/music-player.flatpakrepo; then PROXY_READY=1; break; fi
  sleep 1
done
if [ "$PROXY_READY" -ne 1 ]; then cat "$ROOT/proxy.log"; cat "$ROOT/http.log"; exit 1; fi
echo "STEP proxy-ready"

line_count() { if [ -f "$ROOT/http.log" ]; then wc -l < "$ROOT/http.log"; else echo 0; fi; }
figure() {
  name="$1"; start_line="$2"; start_seconds="$3"
  awk -v name="$name" -v s="$start_line" -v secs="$(( $(date +%s) - start_seconds ))" 'NR > s { if ($2 == "PUT") { p += 1; pb += $5; if ($4 != 200) pf += 1 } else { g += 1; gb += $6 } } END { printf "FIGURE %s seconds=%d puts=%d put_bytes=%d put_failed=%d gets=%d get_bytes=%d\n", name, secs, p, pb, pf, g, gb }' "$ROOT/http.log" | tee -a "$ROOT/figures.txt"
}
summary_moment() {
  name="$1"; start_line="$2"
  awk -v name="$name" -v s="$start_line" 'NR > s && $2 == "PUT" && $3 == "/repo/summary.idx.sig" { sig = $1 } NR > s && $2 == "PUT" && $3 == "/repo/summary.idx" { idx = $1 } END { if (sig > 0 && idx >= sig) printf "SUMMARY-MOMENT %s ms=%d\n", name, idx - sig }' "$ROOT/http.log" | tee -a "$ROOT/figures.txt"
}
publish() {
  version="$1"
  url="$2"
  token="$3"
  FLATPAK_BUNDLE="$ROOT/v$version.flatpak" \
  VERSION="$version" \
  FLATPAK_REPOSITORY_URL="$url" \
  FLATPAK_WRITE_TOKEN="$token" \
  FLATPAK_GPG_PRIVATE_KEY="$(cat "$ROOT/key-a.asc")" \
  node package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts
}

for u in consumer oldclient wrongclient cutclient; do
  id "$u" 2>/dev/null || useradd --create-home --shell /bin/bash "$u"
  rm --recursive --force /home/consumer/.local/share/flatpak /home/oldclient/.local/share/flatpak /home/wrongclient/.local/share/flatpak /home/cutclient/.local/share/flatpak /home/consumer/.cache/flatpak /home/oldclient/.cache/flatpak /home/wrongclient/.cache/flatpak /home/cutclient/.cache/flatpak
  mkdir -p "/home/$u/runtime" "/home/$u/.local/share" "/home/$u/.cache" "/home/$u/.config"
  chmod 700 "/home/$u/runtime"
  chown -R "$u:$u" "/home/$u"
done
run_as() {
  user="$1"; shift
  sudo --non-interactive --user="$user" --set-home -- env HOME="/home/$user" XDG_RUNTIME_DIR="/home/$user/runtime" XDG_DATA_HOME="/home/$user/.local/share" XDG_CACHE_HOME="/home/$user/.cache" XDG_CONFIG_HOME="/home/$user/.config" "$@"
}
marker_of() {
  user="$1"
  run_as "$user" cat "/home/$user/.local/share/flatpak/app/dev.monochromatic.musicplayer/current/active/files/bin/marker"
}
commit_of() {
  user="$1"
  run_as "$user" flatpak info --user --show-commit dev.monochromatic.musicplayer
}
BASE_URL=http://127.0.0.1:8788

# First publication into an empty bucket.
start_line=$(line_count); start_time=$(date +%s)
publish 1 "$BASE_URL" "$TOKEN" | tee "$ROOT/publish-v1.out"
figure publish-v1 "$start_line" "$start_time"
grep -q 'already holds' "$ROOT/publish-v1.out" && { echo "unexpected already holds"; exit 1; }
curl --silent --show-error "$BASE_URL/music-player.flatpakrepo" > "$ROOT/served-v1.flatpakrepo"
grep -q 'GPGKey=' "$ROOT/served-v1.flatpakrepo"

# Install from .flatpakref, signature checked by Flatpak.
start_line=$(line_count); start_time=$(date +%s)
run_as consumer flatpak install --user --noninteractive --no-deps --from "$BASE_URL/music-player.flatpakref" > "$ROOT/consumer-install-v1.out" 2>&1
figure consumer-install-v1 "$start_line" "$start_time"
marker_of consumer | tee "$ROOT/consumer-v1.marker"
test "$(marker_of consumer)" = 1
start_line=$(line_count); start_time=$(date +%s)
run_as oldclient flatpak install --user --noninteractive --no-deps --from "$BASE_URL/music-player.flatpakref" > "$ROOT/oldclient-install-v1.out" 2>&1
figure oldclient-install-v1 "$start_line" "$start_time"
test "$(marker_of oldclient)" = 1

# Second version: only new files uploaded; client update.
start_line=$(line_count); start_time=$(date +%s)
publish 2 "$BASE_URL" "$TOKEN" | tee "$ROOT/publish-v2.out"
figure publish-v2 "$start_line" "$start_time"
summary_moment publish-v2 "$start_line"
grep -q 'already holds' "$ROOT/publish-v2.out" && { echo "unexpected already holds"; exit 1; }
ostree --repo="$ROOT/pull-test" init --mode=archive
ostree --repo="$ROOT/pull-test" remote add --no-gpg-verify trial "$BASE_URL/repo"
ostree --repo="$ROOT/pull-test" pull --mirror --depth=-1 trial app/dev.monochromatic.musicplayer/x86_64/stable
ostree --repo="$ROOT/pull-test" rev-parse app/dev.monochromatic.musicplayer/x86_64/stable | tee "$ROOT/pull-test-v2.commit"
start_line=$(line_count); start_time=$(date +%s)
run_as consumer flatpak update --user --noninteractive --no-deps --verbose > "$ROOT/consumer-update-v2.out" 2>&1
figure consumer-update-v2 "$start_line" "$start_time"
test "$(marker_of consumer)" = 2

# Cut publication of version 3 after two PUTs.
put_so_far=$(awk '$2 == "PUT" { n += 1 } END { print n + 0 }' "$ROOT/http.log")
printf '%s\n' "$((put_so_far + 5))" > "$ROOT/cut-after"
start_line=$(line_count); start_time=$(date +%s)
set +e
publish 3 "$BASE_URL" "$TOKEN" > "$ROOT/publish-v3-cut.out" 2>&1
CUT_STATUS=$?
set -e
figure publish-v3-cut "$start_line" "$start_time"
echo "STEP cut-status=$CUT_STATUS"
test "$CUT_STATUS" -ne 0
printf '%s\n' '-1' > "$ROOT/cut-after"
# Old clients stay on version 2, and a fresh client can still install version 2.
start_line=$(line_count); start_time=$(date +%s)
run_as consumer flatpak update --user --noninteractive --no-deps --verbose > "$ROOT/consumer-update-after-cut.out" 2>&1
figure consumer-update-after-cut "$start_line" "$start_time"
test "$(marker_of consumer)" = 2
start_line=$(line_count); start_time=$(date +%s)
run_as cutclient flatpak install --user --noninteractive --no-deps --from "$BASE_URL/music-player.flatpakref" > "$ROOT/cutclient-install.out" 2>&1
figure cutclient-install-during-cut "$start_line" "$start_time"
test "$(marker_of cutclient)" = 2
# The next run repairs the partial upload.
start_line=$(line_count); start_time=$(date +%s)
publish 3 "$BASE_URL" "$TOKEN" | tee "$ROOT/publish-v3-rerun.out"
figure publish-v3-repair "$start_line" "$start_time"
summary_moment publish-v3-repair "$start_line"
start_line=$(line_count); start_time=$(date +%s)
run_as consumer flatpak update --user --noninteractive --no-deps --verbose > "$ROOT/consumer-update-v3.out" 2>&1
figure consumer-update-v3 "$start_line" "$start_time"
test "$(marker_of consumer)" = 3
start_line=$(line_count); start_time=$(date +%s)
run_as oldclient flatpak update --user --noninteractive --no-deps --verbose > "$ROOT/oldclient-update-v3.out" 2>&1
figure oldclient-update-v3 "$start_line" "$start_time"
test "$(marker_of oldclient)" = 3
ostree --repo="$ROOT/pull-test" pull --mirror --depth=-1 trial app/dev.monochromatic.musicplayer/x86_64/stable
ostree --repo="$ROOT/pull-test" rev-parse app/dev.monochromatic.musicplayer/x86_64/stable | tee "$ROOT/pull-test-v3.commit"

# Same version again uploads nothing.
start_line=$(line_count); start_time=$(date +%s)
publish 3 "$BASE_URL" "$TOKEN" | tee "$ROOT/publish-v3-again.out"
figure publish-v3-again "$start_line" "$start_time"
grep -q 'already holds' "$ROOT/publish-v3-again.out"

# Wrong key refused by the client.
BASE64_B=$(base64 --wrap=0 "$ROOT/pubkey-b.gpg")
printf '%s\n' '[Flatpak Repo]' 'Title=Wrong key trial' "Url=$BASE_URL/repo/" 'DefaultBranch=stable' "GPGKey=$BASE64_B" > "/home/wrongclient/wrongkey.flatpakrepo"
chown wrongclient:wrongclient /home/wrongclient/wrongkey.flatpakrepo
start_line=$(line_count); start_time=$(date +%s)
set +e
run_as wrongclient flatpak remote-add --user --if-not-exists wrongrepo "/home/wrongclient/wrongkey.flatpakrepo" > "$ROOT/wrongkey-remote-add.out" 2>&1
WRONG_STATUS=$?
if [ "$WRONG_STATUS" -eq 0 ]; then
  run_as wrongclient flatpak install --user --noninteractive --no-deps wrongrepo dev.monochromatic.musicplayer > "$ROOT/wrongkey-install.out" 2>&1
  WRONG_STATUS=$?
fi
set -e
figure wrongkey-install "$start_line" "$start_time"
echo "STEP wrongkey-status=$WRONG_STATUS"
test "$WRONG_STATUS" -ne 0

# Wrong write token publishes nothing and leaves version 3 served.
start_line=$(line_count); start_time=$(date +%s)
set +e
FLATPAK_BUNDLE="$ROOT/v4.flatpak" VERSION=4 FLATPAK_REPOSITORY_URL="$BASE_URL" FLATPAK_WRITE_TOKEN=wrong FLATPAK_GPG_PRIVATE_KEY="$(cat "$ROOT/key-a.asc")" node package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts > "$ROOT/wrong-token.out" 2>&1
WRONG_TOKEN_STATUS=$?
set -e
figure wrong-token-publish "$start_line" "$start_time"
echo "STEP wrong-token-status=$WRONG_TOKEN_STATUS"
test "$WRONG_TOKEN_STATUS" -ne 0

TRIAL_SECONDS=$(( $(date +%s) - TRIAL_START ))
echo "TRIAL_SECONDS=$TRIAL_SECONDS" | tee -a "$ROOT/figures.txt"
rm --force -- package/config/flatpak-r2-worker/.dev.vars
echo "TRIAL-DONE status=0"
