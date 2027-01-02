#!/bin/sh
# Rebuild from the native stage pair. Use --seed FILE for an empty checkout.
set -eu
export LC_ALL=C
root=$(CDPATH= cd "$(dirname "$0")/.." && pwd)
tools="$root/target/selfhost"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) target=linux-x64 ;;
  Linux-aarch64) target=linux-arm64 ;;
  Darwin-arm64) target=macos-arm64 ;;
  *) echo "Unsupported host" >&2; exit 1 ;;
esac
host="$target"
if [ "${1-}" = --target ]; then
    case "$2" in windows-x64|linux-x64|linux-arm64|macos-arm64) target=$2 ;; *) exit 2 ;; esac
    shift 2
    [ "${1-}" = --compile ] || exit 2
fi
mkdir -p "$tools"
job=$(mktemp -d "$tools/rebuild.XXXXXXXX")
trap 'rm -rf "$job"' EXIT
previous="$tools"
compile_core() {
    "$previous/frontend" < "$1" > "$job/program.ir"
    awk -v platform="$target" 'BEGIN {printf "%s\r", platform} NR>1 {printf "\n"} {printf "%s",$0}' "$job/program.ir" > "$job/input"
    "$previous/backend" < "$job/input" > "$2"
    test -s "$2"
    chmod 755 "$2"
    if [ "$target" = macos-arm64 ] && [ "$host" = macos-arm64 ]; then
        codesign -s - -i org.nexa.core "$2"
    fi
}
# Compile with the installed Nexa stages, without the C11 seed.
if [ "${1-}" = --compile ]; then
    [ "$#" = 3 ] || exit 2
    case "$3" in /*) dest=$3 ;; *) dest="$PWD/$3" ;; esac
    if [ -e "$dest" ] || [ -L "$dest" ]; then echo "Output exists" >&2; exit 1; fi
    tr -d '\r' < "$2" > "$job/source.nx"
    [ "$(wc -c < "$job/source.nx")" -le 65536 ] || exit 1
    compile_core "$job/source.nx" "$job/image"
    (set -C; cat "$job/image" > "$dest")
    chmod 755 "$dest"
    exit
fi
tr -d '\r' < "$root/compiler/frontend.nx" > "$job/frontend.nx"
tr -d '\r' < "$root/compiler/machine.nx" > "$job/backend.nx"
if [ "$#" = 2 ] && [ "$1" = --from-pair ]; then
    previous=$(CDPATH= cd "$2" && pwd)
elif [ "$#" -gt 0 ]; then
    [ "$#" = 2 ] && [ "$1" = --seed ] || exit 2
    previous="$job"
    for name in frontend backend; do
        "$2" "$job/$name.nx" -o "$previous/$name"
    done
fi
for stage in 1 2 3; do
    current="$job/$stage"
    mkdir "$current"
    for name in frontend backend; do
        compile_core "$job/$name.nx" "$current/$name"
        if [ "$stage" = 3 ]; then
            cmp "$previous/$name" "$current/$name"
        fi
    done
    previous="$current"
done
for name in frontend backend; do
    mv "$previous/$name" "$tools/$name"
done
echo "Native bootstrap verified $target"
