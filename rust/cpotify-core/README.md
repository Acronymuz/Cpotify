# Cpotify Rust core

`cpotify-core` owns the deterministic parts of Cpotify's ad guard:

- precise ad URL matching;
- Spotify ad-track classification;
- sustained-ad restart debounce and cooldown.

The Android app calls the library through `RustAdGuard.java`. The WebView and
injected JavaScript remain necessary because Spotify's player and Web Playback
SDK are browser-based; Rust does not replace those layers.

## Checks

```powershell
cargo test --manifest-path rust/cpotify-core/Cargo.toml
cargo clippy --manifest-path rust/cpotify-core/Cargo.toml --all-targets --all-features
```

## Android build

The Gradle `buildRustCore` task builds `arm64-v8a` and `x86_64`, then packages
`libcpotify_core.so` into the APK. It requires Rust targets and Android NDK
`28.2.13676358`:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
cd android
./gradlew.bat assembleDebug
```

If the host Rust toolchain needs a specific rustup toolchain, set
`CPOTIFY_RUST_TOOLCHAIN` before Gradle runs. A Windows GNU host without the
MSVC SDK can use Rust's bundled linker:

```powershell
$env:CPOTIFY_RUST_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\rust-lld.exe"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-C linker-flavor=ld.lld -C link-self-contained=yes"
```

With an emulator or device connected, verify that the APK loads the native
library and that JNI calls return the same decisions:

```powershell
cd android
./gradlew.bat connectedDebugAndroidTest
```

## Limit

This proves rule parity and native integration, not that every live Spotify ad
is suppressed. The existing browser-side detector still performs mute, skip,
and reload actions.
