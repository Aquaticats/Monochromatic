/**
 The guest script that puts CachyOS Server Edition onto the second disk of the
 small Ubuntu machine: download the published raw image, check it against the
 release's `SHA256SUMS`, and only then write it onto the disk.

 The check follows `currentCachyosServerImage`
 (`../../published-image-digests.ts`): the list stands beside the image, exactly
 one of its lines names the file, and that line starts with a whole SHA-256.
 The list is signed with CachyOS's release key, which neither check verifies.

 @module
 */

/**
 The script `bash` runs as root, with three arguments: the folder address
 holding the image and `SHA256SUMS`, the `.raw.zst` image's name in that
 folder, and the device the image is written to. They arrive as arguments, so
 nothing is pasted into the script's text.

 @example
 ```ts
 const words = ['bash', '-c', CACHYOS_DISK_WRITE_SCRIPT, 'bash', releaseUrl, fileName, diskPath];
 ```
 */
export const CACHYOS_DISK_WRITE_SCRIPT: string = [
  'set -euo pipefail',
  'release="$1"',
  'file="$2"',
  'disk="$3"',
  'work="$(mktemp --directory "${TMPDIR:-/var/tmp}/mvm-cachyos.XXXXXX")"',
  'trap \'rm --recursive --force -- "$work"\' EXIT',
  'fetch() { curl --fail --location --silent --show-error --retry 3 --proto-redir =https --output "$2" "$1"; }',
  'fetch "$release/SHA256SUMS" "$work/SHA256SUMS"',
  // A SHA-256 is 64 characters, followed by two spaces or a space and an asterisk, then the file name.
  'matches="$(awk -v f="$file" \'substr($0, 65) == "  " f || substr($0, 65) == " *" f { print substr($0, 1, 64) }\' "$work/SHA256SUMS")"',
  'if ! [[ "$matches" =~ ^[0-9a-fA-F]{64}$ ]]; then echo "expected one SHA-256 for $file in $release/SHA256SUMS; nothing was written" >&2; exit 1; fi',
  'fetch "$release/$file" "$work/$file"',
  'if ! printf \'%s  %s\\n\' "${matches,,}" "$work/$file" | sha256sum --check --status; then echo "sha256 digest mismatch for $release/$file; nothing was written" >&2; exit 1; fi',
  'if ! [[ -e "$disk" ]]; then echo "the disk $disk is not there; nothing was written" >&2; exit 1; fi',
  'zstd --decompress --stdout "$work/$file" | dd of="$disk" bs=4M iflag=fullblock conv=sparse,fsync,notrunc status=none',
  'sync',
  '',
].join('\n',);
