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
mkdir -p "$tools"
job=$(mktemp -d "$tools/rebuild.XXXXXXXX")
trap 'rm -rf "$job"' EXIT
previous="$tools"
tr -d '\r' < "$root/compiler/frontend.nx" > "$job/frontend.nx"
tr -d '\r' < "$root/compiler/machine.nx" | awk '
/let config=input\(\);/ { print "    let config=std.text.split(input(),\"\\r\");"; next }
/let ir=get\(config,1\);/ { print "    let ir=std.text.split(get(config,1),\"\\n\");"; next }
{ print }' > "$job/backend.nx"
if [ "$#" -gt 0 ]; then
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
        "$previous/frontend" < "$job/$name.nx" > "$job/program.ir"
        awk -v platform="$target" 'BEGIN {printf "%s\r", platform} NR>1 {printf "\n"} {printf "%s",$0}' "$job/program.ir" > "$job/input"
        "$previous/backend" < "$job/input" > "$current/$name"
        test -s "$current/$name"
        chmod 755 "$current/$name"
        if [ "$target" = macos-arm64 ]; then
            codesign -s - -i org.nexa.core "$current/$name"
        fi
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
