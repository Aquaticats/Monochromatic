#!/bin/bash
set -euxo pipefail
export DEBIAN_FRONTEND=noninteractive
if ! command -v flatpak >/dev/null || ! command -v ostree >/dev/null || ! command -v gpg >/dev/null; then
  apt-get update -qq
  apt-get install -y -qq --no-install-recommends flatpak ostree gnupg curl >/dev/null
fi
ROOT=/root/round2
rm -rf -- /root/round2
mkdir -p "$ROOT/pub-gnupg" "$ROOT/wrong-gnupg"
chmod 700 "$ROOT/pub-gnupg" "$ROOT/wrong-gnupg"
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
  printf '#!/bin/sh\necho %s\n' "$version" > "$dir/files/bin/marker"
  chmod 755 "$dir/files/bin/marker"
  printf 'version %s\n' "$version" > "$dir/files/share/doc/version.txt"
  printf '[Application]\nname=dev.monochromatic.musicplayer\nruntime=org.freedesktop.Platform/x86_64/26.08\nsdk=org.freedesktop.Sdk/x86_64/26.08\n' > "$dir/metadata"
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
./node_modules/.bin/launcher exec -- wrangler dev --cwd package/config/flatpak-r2-worker --port 8787 --ip 127.0.0.1 > "$ROOT/wrangler.log" 2>&1 &
WRANGLER_PID=$!
PROXY_PID=
cleanup() {
  if [ -n "$PROXY_PID" ]; then kill "$PROXY_PID" 2>/dev/null || true; fi
  kill "$WRANGLER_PID" 2>/dev/null || true
  rm --force -- package/config/flatpak-r2-worker/.dev.vars
}
trap cleanup EXIT
for _ in $(seq 1 90); do
  if curl --silent --output /dev/null http://127.0.0.1:8787/music-player.flatpakrepo; then break; fi
  sleep 1
done
curl --silent --show-error --head http://127.0.0.1:8787/music-player.flatpakrepo | head -3 || true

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

for u in consumer oldclient wrongclient; do
  id "$u" 2>/dev/null || useradd --create-home --shell /bin/bash "$u"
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

publish 1 http://127.0.0.1:8787 "$TOKEN" | tee "$ROOT/publish-v1.out"
curl --silent --show-error http://127.0.0.1:8787/music-player.flatpakrepo > "$ROOT/served-v1.flatpakrepo"
grep -q "GPGKey=" "$ROOT/served-v1.flatpakrepo"
for u in consumer oldclient; do
  run_as "$u" flatpak remote-add --user --if-not-exists music-player http://127.0.0.1:8787/music-player.flatpakrepo
  run_as "$u" flatpak install --user --noninteractive --no-deps music-player dev.monochromatic.musicplayer
done
commit_of consumer | tee "$ROOT/consumer-v1.commit"
marker_of consumer | tee "$ROOT/consumer-v1.marker"
commit_of oldclient > "$ROOT/oldclient-v1.commit"

publish 2 http://127.0.0.1:8787 "$TOKEN" | tee "$ROOT/publish-v2.out"
ostree --repo="$ROOT/pull-test" init --mode=archive
ostree --repo="$ROOT/pull-test" remote add --no-gpg-verify trial http://127.0.0.1:8787/repo
ostree --repo="$ROOT/pull-test" pull --mirror --depth=-1 trial app/dev.monochromatic.musicplayer/x86_64/stable
ostree --repo="$ROOT/pull-test" rev-parse app/dev.monochromatic.musicplayer/x86_64/stable | tee "$ROOT/pull-test-v2.commit"
run_as consumer flatpak update --user --noninteractive --no-deps --verbose > "$ROOT/consumer-update-v2.out" 2>&1
marker_of consumer | tee "$ROOT/consumer-v2.marker"

node --input-type=module -e '
import { createServer } from "node:http";
const allowed = 2;
let puts = 0;
createServer((request, response) => {
  if (request.method === "PUT") {
    puts += 1;
    if (puts > allowed) {
      request.resume();
      response.writeHead(503, { "Content-Type": "text/plain" });
      response.end("cut after " + allowed + " PUTs");
      return;
    }
  }
  fetch("http://127.0.0.1:8787" + request.url, {
    method: request.method,
    headers: request.headers,
    body: request.method === "PUT" ? request : undefined,
    duplex: "half",
  }).then(async (answer) => {
    response.writeHead(answer.status, Object.fromEntries(answer.headers));
    response.end(Buffer.from(await answer.arrayBuffer()));
  }).catch((error) => {
    response.writeHead(502);
    response.end(String(error));
  });
}).listen(8788, "127.0.0.1");
' > "$ROOT/proxy.log" 2>&1 &
PROXY_PID=$!
for _ in $(seq 1 30); do
  if curl --silent --output /dev/null http://127.0.0.1:8788/repo/summary.idx; then break; fi
  sleep 1
done
set +e
publish 3 http://127.0.0.1:8788 "$TOKEN" > "$ROOT/publish-v3-cut.out" 2>&1
CUT_STATUS=$?
set -e
echo "cut_status=$CUT_STATUS" | tee "$ROOT/publish-v3-cut.status"
if [ "$CUT_STATUS" -eq 0 ]; then echo "expected the cut publish to fail"; exit 1; fi
kill "$PROXY_PID" 2>/dev/null || true
PROXY_PID=
run_as consumer flatpak update --user --noninteractive --no-deps --verbose > "$ROOT/consumer-update-v2-after-cut.out" 2>&1
marker_of consumer | tee "$ROOT/consumer-v2-after-cut.marker"
publish 3 http://127.0.0.1:8787 "$TOKEN" | tee "$ROOT/publish-v3-rerun.out"
run_as consumer flatpak update --user --noninteractive --no-deps --verbose > "$ROOT/consumer-update-v3.out" 2>&1
marker_of consumer | tee "$ROOT/consumer-v3.marker"
run_as oldclient flatpak update --user --noninteractive --no-deps --verbose > "$ROOT/oldclient-update-v3.out" 2>&1
marker_of oldclient | tee "$ROOT/oldclient-v3.marker"
ostree --repo="$ROOT/pull-test" pull --mirror --depth=-1 trial app/dev.monochromatic.musicplayer/x86_64/stable
ostree --repo="$ROOT/pull-test" rev-parse app/dev.monochromatic.musicplayer/x86_64/stable | tee "$ROOT/pull-test-v3.commit"

publish 3 http://127.0.0.1:8787 "$TOKEN" | tee "$ROOT/publish-v3-again.out"
grep -q "already holds" "$ROOT/publish-v3-again.out"

BASE64_B=$(base64 --wrap=0 "$ROOT/pubkey-b.gpg")
printf '%s\n' '[Flatpak Repo]' 'Title=Wrong key trial' 'Url=http://127.0.0.1:8787/repo/' 'DefaultBranch=stable' "GPGKey=$BASE64_B" > "$ROOT/wrongkey.flatpakrepo"
run_as wrongclient flatpak remote-add --user --if-not-exists wrongrepo "$ROOT/wrongkey.flatpakrepo"
set +e
run_as wrongclient flatpak install --user --noninteractive --no-deps wrongrepo dev.monochromatic.musicplayer > "$ROOT/wrongkey-install.out" 2>&1
WRONG_STATUS=$?
set -e
echo "wrongkey_status=$WRONG_STATUS" | tee "$ROOT/wrongkey.status"
if [ "$WRONG_STATUS" -eq 0 ]; then echo "expected the wrong-key install to fail"; exit 1; fi

set +e
FLATPAK_BUNDLE="$ROOT/v4.flatpak" VERSION=4 FLATPAK_REPOSITORY_URL=http://127.0.0.1:8787 FLATPAK_WRITE_TOKEN=wrong FLATPAK_GPG_PRIVATE_KEY="$(cat "$ROOT/key-a.asc")" node package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts > "$ROOT/wrong-token.out" 2>&1
WRONG_TOKEN_STATUS=$?
set -e
echo "wrong_token_status=$WRONG_TOKEN_STATUS" | tee "$ROOT/wrong-token.status"
if [ "$WRONG_TOKEN_STATUS" -eq 0 ]; then echo "expected the wrong-token publish to fail"; exit 1; fi

rm --force -- package/config/flatpak-r2-worker/.dev.vars
echo "round2-trial-done"
