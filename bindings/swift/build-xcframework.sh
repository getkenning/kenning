#!/usr/bin/env bash
# Builds KenningEngineFFI.xcframework (iOS, iOS simulator, macOS) from
# kenning-ffi, and the Swift that wraps it, on macOS with Xcode:
#
#   bindings/swift/build-xcframework.sh
#
# Writes, under bindings/swift:
#   build/KenningEngineFFI.xcframework        what Package.swift here uses
#   build/KenningEngineFFI.xcframework.zip    what a release publishes
#   Sources/KenningEngine/KenningEngine.swift the generated API
#   build/corpus.json                         the spec corpus, for the tests
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
build="$here/build"
cd "$root"

ios=aarch64-apple-ios
sim=(aarch64-apple-ios-sim x86_64-apple-ios)
mac=(aarch64-apple-darwin x86_64-apple-darwin)
rustup target add "$ios" "${sim[@]}" "${mac[@]}"

export MACOSX_DEPLOYMENT_TARGET=11.0 IPHONEOS_DEPLOYMENT_TARGET=13.0
for t in "$ios" "${sim[@]}" "${mac[@]}"; do
  cargo build -p kenning-ffi --release --locked --target "$t"
done

rm -rf "$build"
mkdir -p "$build/headers" "$build/ios-simulator" "$build/macos"

# The Swift API and the C header under it. The generated code is the same
# on every platform; take it from the macOS library.
cargo run -q -p uniffi-bindgen --release --locked -- generate \
  "target/aarch64-apple-darwin/release/libkenning_ffi.dylib" \
  --language swift --out-dir "$build/generated"
cp "$build/generated/KenningEngine.swift" "$here/Sources/KenningEngine/"
cp "$build/generated/KenningEngineFFI.h" "$build/headers/"
# An XCFramework's headers need the module map under this name.
cp "$build/generated/KenningEngineFFI.modulemap" "$build/headers/module.modulemap"

lib=libkenning_ffi.a
lipo -create "target/${sim[0]}/release/$lib" "target/${sim[1]}/release/$lib" \
  -output "$build/ios-simulator/$lib"
lipo -create "target/${mac[0]}/release/$lib" "target/${mac[1]}/release/$lib" \
  -output "$build/macos/$lib"

xcodebuild -create-xcframework \
  -library "target/$ios/release/$lib" -headers "$build/headers" \
  -library "$build/ios-simulator/$lib" -headers "$build/headers" \
  -library "$build/macos/$lib" -headers "$build/headers" \
  -output "$build/KenningEngineFFI.xcframework"

(cd "$build" && ditto -c -k --sequesterRsrc --keepParent \
  KenningEngineFFI.xcframework KenningEngineFFI.xcframework.zip)
swift package compute-checksum "$build/KenningEngineFFI.xcframework.zip" \
  | tee "$build/KenningEngineFFI.xcframework.zip.sha256"

# Swift has no TOML parser; the tests read the corpus as JSON.
python3 -c 'import json, sys, tomllib; json.dump(tomllib.load(open(sys.argv[1], "rb")), open(sys.argv[2], "w"))' \
  "$root/spec/corpus/lookalikes.toml" "$build/corpus.json"
