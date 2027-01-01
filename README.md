# Mutant Fishtank

A free-for-all battle in a fishtank, for phones. The plan is in `openspec/changes/first-round-prototype/`. To continue the work, start with "Resume here" at the end of its `tasks.md`.

- `rules/`: game rules, bots, and what each creature knows. No engine.
- `client/`: the phone app. `client/android/` is the Android project.
- `tests/`: one file per spec. Every test names its scenario.

## Set up

For Ubuntu, including WSL. Nothing here needs admin rights, but you need `curl`, `unzip`, a C compiler, `pkg-config` and Java 21 already installed.

1. Install Rust and the phone target:

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y -t aarch64-linux-android
   source env.sh
   cargo install cargo-ndk --version 4.1.2 --locked
   ```

2. Read the [Android SDK terms](https://developer.android.com/studio/terms). If you accept them, install the Android tools. `--no-metrics` turns off usage reports to Google.

   ```sh
   mkdir -p "$ANDROID_SDK_ROOT/cmdline-tools"
   curl -Lo /tmp/tools.zip https://dl.google.com/android/repository/commandlinetools-linux-17093898_latest.zip
   echo "004febf4fc1c08a429c3a8bb9811ce5b48c69652  /tmp/tools.zip" | sha1sum -c
   unzip -q /tmp/tools.zip -d "$ANDROID_SDK_ROOT/cmdline-tools"
   mv "$ANDROID_SDK_ROOT/cmdline-tools/cmdline-tools" "$ANDROID_SDK_ROOT/cmdline-tools/latest"
   for package in platform-tools platforms/android-34 build-tools/34.0.0 ndk/29.0.14206865; do
     "$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/android" --no-metrics --sdk="$ANDROID_SDK_ROOT" sdk install "$package"
   done
   ```

3. Check that it worked:

   ```sh
   rustc --version && cargo --version && adb version
   ```

Run `source env.sh` in every new terminal.

## Check and run

- `./check.sh` runs every check. The first run compiles Bevy, which takes several minutes.
- `cargo run -p client` opens the game on this computer. The screens work with a mouse, but swimming and biting need a touch screen. To watch bots play a round, use `FISHTANK_MODE=alone cargo run -p client`. On Ubuntu this needs `sudo apt install libxkbcommon-x11-0 libvulkan1 mesa-vulkan-drivers`.

## Put it on a phone

1. On the phone, open **Settings > About phone > Software information** and tap **Build number** seven times.
2. In **Settings > Developer options**, turn on **Wireless debugging**. The phone and computer must be on the same Wi-Fi network.
3. Tap **Wireless debugging > Pair device with pairing code**. Use the address and code it shows:

   ```sh
   adb pair <address:port>
   ```

4. Connect with the other address, shown on the main Wireless debugging screen:

   ```sh
   adb connect <address:port>
   ```

5. Build, install and start:

   ```sh
   client/android/phone-test.sh install
   client/android/phone-test.sh start
   ```

Run `client/android/phone-test.sh` without a command to see the other tests.
