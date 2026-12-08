#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
OUTPUT_DIR="${1:?Usage: build-appimage.sh <output-directory> <version>}"
APP_VERSION="${2:?Usage: build-appimage.sh <output-directory> <version>}"
SIMPLEGRAPHIC_COMMIT="421d18871cccb2696b5a57e6d72a9fc22fa641ae"
LINUXDEPLOY_URL="https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-x86_64.AppImage"
LINUXDEPLOY_SHA256="c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d"
APPIMAGETOOL_URL="https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage"
APPIMAGETOOL_SHA256="ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"

if [[ ! "$APP_VERSION" =~ ^[A-Za-z0-9._-]+$ ]]; then
	echo "Invalid version string: $APP_VERSION" >&2
	exit 1
fi

mkdir -p "$OUTPUT_DIR"
BUILD_ROOT="${BUILD_ROOT:-${RUNNER_TEMP:-/tmp}/pob-appimage-build}"
BUILD_ROOT="$(mktemp -d "$BUILD_ROOT.XXXXXX")"
SIMPLEGRAPHIC_DIR="$BUILD_ROOT/PathOfBuilding-SimpleGraphic"
APP_DIR="$BUILD_ROOT/PathOfBuilding.AppDir"
TOOLS_DIR="$BUILD_ROOT/tools"
INSTALL_DIR="$BUILD_ROOT/simplegraphic-install"
OUTPUT_FILE="$OUTPUT_DIR/PathOfBuilding-PoE2-$APP_VERSION-x86_64.AppImage"

mkdir -p "$TOOLS_DIR"
git clone --filter=blob:none --no-checkout https://github.com/PathOfBuildingCommunity/PathOfBuilding-SimpleGraphic.git "$SIMPLEGRAPHIC_DIR"
git -C "$SIMPLEGRAPHIC_DIR" fetch --depth 1 origin "$SIMPLEGRAPHIC_COMMIT"
git -C "$SIMPLEGRAPHIC_DIR" checkout --detach "$SIMPLEGRAPHIC_COMMIT"
git -C "$SIMPLEGRAPHIC_DIR" submodule update --init --recursive --depth 1
git -C "$SIMPLEGRAPHIC_DIR" apply "$ROOT_DIR/packaging/appimage/simplegraphic-linux.patch"

(
	cd "$SIMPLEGRAPHIC_DIR"
	./vcpkg/bootstrap-vcpkg.sh -disableMetrics
	cmake -S . -B build -G Ninja \
		-DCMAKE_BUILD_TYPE=Release \
		-DCMAKE_INSTALL_PREFIX="$INSTALL_DIR" \
		-DCMAKE_TOOLCHAIN_FILE="$SIMPLEGRAPHIC_DIR/vcpkg/scripts/buildsystems/vcpkg.cmake" \
		-DVCPKG_TARGET_TRIPLET=x64-linux \
		-DVCPKG_HOST_TRIPLET=x64-linux
	cmake --build build --parallel
	cmake --install build
)

test -f "$INSTALL_DIR/libSimpleGraphic.so"
test -f "$INSTALL_DIR/liblcurl.so"
test -f "$INSTALL_DIR/liblua-utf8.so"
test -f "$INSTALL_DIR/libsocket.so"
test -f "$INSTALL_DIR/liblzip.so"

mkdir -p "$APP_DIR/usr/bin/SimpleGraphic" "$APP_DIR/usr/lib" "$APP_DIR/usr/share/pathofbuilding"
cp -a "$INSTALL_DIR/." "$APP_DIR/usr/lib/"
mkdir -p "$APP_DIR/usr/lib/lcurl" "$APP_DIR/usr/lib/socket"
ln -s ../liblcurl.so "$APP_DIR/usr/lib/lcurl/safe.so"
ln -s ../libsocket.so "$APP_DIR/usr/lib/socket/core.so"
test -L "$APP_DIR/usr/lib/lcurl/safe.so"
test -L "$APP_DIR/usr/lib/socket/core.so"
rsync -a --exclude='Export/' "$ROOT_DIR/src/" "$APP_DIR/usr/share/pathofbuilding/src/"
mkdir -p "$APP_DIR/usr/share/pathofbuilding/runtime/lua"
rsync -a "$ROOT_DIR/runtime/lua/" "$APP_DIR/usr/share/pathofbuilding/runtime/lua/"
rsync -a "$ROOT_DIR/runtime/SimpleGraphic/" "$APP_DIR/usr/bin/SimpleGraphic/"
cp "$ROOT_DIR/LICENSE.md" "$ROOT_DIR/changelog.txt" "$ROOT_DIR/help.txt" "$ROOT_DIR/manifest.xml" "$APP_DIR/usr/share/pathofbuilding/"
LICENSE_DIR="$APP_DIR/usr/share/pathofbuilding/third-party-licenses"
mkdir -p "$LICENSE_DIR"
cp "$SIMPLEGRAPHIC_DIR/LICENSE" "$LICENSE_DIR/SimpleGraphic.txt"
for license in "$SIMPLEGRAPHIC_DIR"/build/vcpkg_installed/x64-linux/share/*/copyright; do
	if [ -f "$license" ]; then
		cp "$license" "$LICENSE_DIR/$(basename "$(dirname "$license")").txt"
	fi
done
g++ -std=c++17 -O2 "$ROOT_DIR/packaging/appimage/linux-entry.cpp" \
	-L"$APP_DIR/usr/lib" -Wl,-rpath,'$ORIGIN/../lib' -lSimpleGraphic \
	-o "$APP_DIR/usr/bin/pathofbuilding"
cp "$ROOT_DIR/packaging/appimage/pathofbuilding.desktop" "$APP_DIR/pathofbuilding.desktop"
cp "$ROOT_DIR/packaging/appimage/pathofbuilding.svg" "$APP_DIR/pathofbuilding.svg"
cp "$ROOT_DIR/packaging/appimage/AppRun" "$APP_DIR/AppRun"
chmod +x "$APP_DIR/AppRun"

if find "$APP_DIR" -type f \( -iname '*.exe' -o -iname '*.dll' \) -print -quit | grep -q .; then
	echo "Windows binaries must not be included in the Linux AppImage." >&2
	exit 1
fi

curl --fail --location --silent --show-error "$LINUXDEPLOY_URL" -o "$TOOLS_DIR/linuxdeploy"
echo "$LINUXDEPLOY_SHA256  $TOOLS_DIR/linuxdeploy" | sha256sum --check --status
chmod +x "$TOOLS_DIR/linuxdeploy"
curl --fail --location --silent --show-error "$APPIMAGETOOL_URL" -o "$TOOLS_DIR/appimagetool"
echo "$APPIMAGETOOL_SHA256  $TOOLS_DIR/appimagetool" | sha256sum --check --status
chmod +x "$TOOLS_DIR/appimagetool"

LIBRARY_ARGS=()
while IFS= read -r -d '' library; do
	LIBRARY_ARGS+=(--library "$library")
done < <(find "$APP_DIR/usr/lib" -maxdepth 1 -type f -name '*.so*' -print0)

export LD_LIBRARY_PATH="$INSTALL_DIR:$SIMPLEGRAPHIC_DIR/build/vcpkg_installed/x64-linux/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
APPIMAGE_EXTRACT_AND_RUN=1 "$TOOLS_DIR/linuxdeploy" --appdir "$APP_DIR" \
	--executable "$APP_DIR/usr/bin/pathofbuilding" \
	--desktop-file "$APP_DIR/pathofbuilding.desktop" \
	--icon-file "$APP_DIR/pathofbuilding.svg" \
	"${LIBRARY_ARGS[@]}"

ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$TOOLS_DIR/appimagetool" "$APP_DIR" "$OUTPUT_FILE"
test -s "$OUTPUT_FILE"
file "$OUTPUT_FILE" | grep -q 'ELF 64-bit'

echo "Built $OUTPUT_FILE"
