#!/bin/sh
# Packs the quantika and quantika-cli in the folder $1 into the AppImage $2.
set -eu
here=$(dirname "$(readlink -f "$0")")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Downloads $1 to $2, if its SHA-256 is $3.
get() {
	curl -fsSL --retry 5 --retry-all-errors --proto =https -o "$2" "$1"
	echo "$3  $2" | sha256sum --check --quiet
}
get https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
	"$work/appimagetool" ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
get https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
	"$work/runtime" 2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
chmod +x "$work/appimagetool"

app=$work/Quantika.AppDir
install -D -t "$app/usr/bin" "$1/quantika" "$1/quantika-cli"
install "$here/AppRun" "$app/AppRun"
install -m 644 "$here/../../assets/brand/icon.png" "$app/quantika.png"
ln -s quantika.png "$app/.DirIcon"
sed 's|@BIN@/||' "$here/../quantika.desktop" >"$app/quantika.desktop"

ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$work/appimagetool" --no-appstream \
	--runtime-file "$work/runtime" "$app" "$2"
