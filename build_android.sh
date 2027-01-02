#!/usr/bin/env bash
# Android package: build/android/ocean-engine-android.apk, for 64-bit ARM phones (Android 10 or newer).
# ABIS="arm64 x86_64" adds the emulator. Needs in tools/celular: ndk/android-ndk-r28c and the Godot 4.8
# templates; besides them the Android SDK, a JDK 17+ and the Rust targets *-linux-android.
set -euo pipefail
cd "$(dirname "$0")"
root="$PWD"
T="$(readlink -f tools)"
NDK="$T/celular/ndk/android-ndk-r28c"
BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
SDK="${ANDROID_HOME:-$HOME/Android/Sdk}"
ABIS="${ABIS:-arm64}"
mkdir -p game/bin/android/{arm64,x86_64} build/android

# PACK=1 only packs again what is already compiled, ONLY=engine only compiles
[ -n "${PACK:-}" ] || for abi in $ABIS; do
	case $abi in arm64) t=aarch64-linux-android ;; x86_64) t=x86_64-linux-android ;; esac
	u="$(echo $t | tr a-z- A-Z_)"
	# 16 KB pages: newer phones refuse libraries laid out for 4 KB
	env "CARGO_TARGET_${u}_LINKER=$BIN/${t}29-clang" "CARGO_TARGET_${u}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384" \
		"CC_${t//-/_}=$BIN/${t}29-clang" "AR_${t//-/_}=$BIN/llvm-ar" ANDROID_NDK_HOME="$NDK" \
		cargo build --release --lib --manifest-path rust/Cargo.toml --target $t
	"$BIN/llvm-strip" --strip-unneeded -o "game/bin/android/$abi/libocean_engine.so" "rust/target/$t/release/libocean_engine.so"
done

[ "${ONLY:-}" != engine ] || exit 0

# the Godot template for Gradle, with our Java class and what it needs from the manifest
B=game/android/build
rm -rf game/android && mkdir -p $B
unzip -q "$T/celular/templates/android_source.zip" -d $B && chmod +x $B/gradlew && touch $B/.gdignore
V="$(cat "$T/celular/templates/version.txt")"
echo -n "$V" > game/android/.build_version
mkdir -p $B/src/main/java/io/github/j4marcos/oceanengine
cp celular/android/Celular.java $B/src/main/java/io/github/j4marcos/oceanengine/
python3 - $B/src/main/AndroidManifest.xml <<'P'
import os, re, sys
f = sys.argv[1]; s = open(f).read()
uses = "".join(f'    <uses-permission android:name="android.permission.{p}" />\n' for p in
	["INTERNET", "ACCESS_NETWORK_STATE", "FOREGROUND_SERVICE", "FOREGROUND_SERVICE_SPECIAL_USE", "POST_NOTIFICATIONS"])
ours = '''
        <!-- invitation links; the page of the invitation turns https into this -->
        <activity-alias
            android:name="io.github.j4marcos.oceanengine.Convite"
            android:exported="true"
            android:targetActivity="com.godot.game.GodotApp">
            <intent-filter>
                <action android:name="android.intent.action.VIEW" />
                <category android:name="android.intent.category.DEFAULT" />
                <category android:name="android.intent.category.BROWSABLE" />
                <data android:scheme="ocean-engine" />
            </intent-filter>
        </activity-alias>
        <service
            android:name="io.github.j4marcos.oceanengine.Celular"
            android:exported="false"
            android:foregroundServiceType="specialUse">
            <property
                android:name="android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE"
                android:value="Keeps the multiplayer world of the host reachable while the invitation is being sent" />
        </service>
'''
if os.environ.get("MEDIDOR"):  # invitations belong to the game
	ours = re.sub(r"\s*<!--.*?</activity-alias>", "", ours, flags=re.S)
assert s.count("    <application\n") == 1 and s.count("    </application>") == 1
s = s.replace("    <application\n", uses + "\n    <application\n").replace("    </application>", ours + "\n    </application>")
open(f, "w").write(s)
P

# editor settings of its own, so nothing of the user's is touched
export XDG_DATA_HOME="$T/xdg-celular/data" XDG_CONFIG_HOME="$T/xdg-celular/config"
mkdir -p "$XDG_DATA_HOME/godot/export_templates" "$XDG_CONFIG_HOME/godot"
ln -sfn "$T/celular/templates" "$XDG_DATA_HOME/godot/export_templates/$V"
JAVA="${JAVA_HOME:-$(dirname "$(dirname "$(readlink -f "$(command -v javac)")")")}"
cat > "$XDG_CONFIG_HOME/godot/editor_settings-4.8.tres" <<S
[gd_resource type="EditorSettings" format=3]

[resource]
export/android/android_sdk_path = "$SDK"
export/android/java_sdk_path = "$JAVA"
S
# Android only updates an app signed with the same key. Without one of ours, the test key of this computer.
export GODOT_ANDROID_KEYSTORE_RELEASE_PATH="${OCEAN_KEYSTORE:-$HOME/.android/debug.keystore}"
export GODOT_ANDROID_KEYSTORE_RELEASE_USER="${OCEAN_KEY_USER:-androiddebugkey}"
export GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD="${OCEAN_KEY_PASSWORD:-android}"
G="$T/godot/godot"
case " $ABIS " in *" x86_64 "*) P="Android emulador"; OUT=ocean-engine-android-emulador.apk ;; *) P=Android; OUT=ocean-engine-android.apk ;; esac
# MEDIDOR=1: the app that measures what each part of the picture costs (medidor.gd), installed beside the game
[ -z "${MEDIDOR:-}" ] || { P="Android medidor"; OUT=ocean-medidor.apk; }
"$G" --headless --path game --import > build/android/import.log 2>&1 || "$G" --headless --path game --import > build/android/import.log 2>&1
"$G" --headless --path game --export-release "$P" "$root/build/android/$OUT" > build/android/export.log 2>&1 || { tail -60 build/android/export.log; exit 1; }
ls -la "build/android/$OUT"
