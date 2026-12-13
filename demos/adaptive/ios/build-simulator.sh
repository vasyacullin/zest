#!/usr/bin/env bash
# Build and ad-hoc sign the journal for an iOS simulator. No app is installed.
set -euo pipefail
cd "$(dirname "$0")/../../.."
if [[ $(uname -s) != Darwin ]]; then
    echo "This build requires macOS and the Xcode simulator SDK." >&2
    exit 1
fi
xcrun --sdk iphonesimulator --show-sdk-path >/dev/null
case "$(uname -m)" in
    arm64) target=aarch64-apple-ios-sim ;;
    x86_64) target=x86_64-apple-ios ;;
    *) echo "Unsupported simulator architecture" >&2; exit 1 ;;
esac
export IPHONEOS_DEPLOYMENT_TARGET=15.0
out=${CARGO_TARGET_DIR:-target}
cargo build --locked -p zest-adaptive --bin zest-adaptive --target "$target" --target-dir "$out"
app="$out/$target/debug/ZestJournal.app"
mkdir -p "$app"
cp demos/adaptive/ios/Info.plist "$app/"
cp LICENSE assets/fonts/licenses/*.OFL.txt "$app/"
cp "$out/$target/debug/zest-adaptive" "$app/"
plutil -lint "$app/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify "$app"
printf 'Built %s\n' "$app"
