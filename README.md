# Cpotify

A native Android Spotify client built with Capacitor, Vue 3, and Spotify Web Playback SDK. Features native playback, background audio, ad skip, and media session integration.

## Features

- **Native WebView** - Full Spotify Web Player experience
- **Spotify Web Playback SDK** - Direct audio streaming
- **Ad Skip** - Automatically detects and skips ads (Premium-like experience)
- **Background Playback** - Foreground service with notification controls
- **Media Session** - Lock screen, notification shade, Bluetooth/headset controls
- **Offline-first** - Caches artwork and metadata
- **Modern UI** - Spotify-like dark theme with Vue 3

## Download APK

[Download Cpotify Debug APK](https://github.com/Acronymuz/Cpotify/releases/download/v0.1.0-debug/Cpotify-debug.apk)

The debug APK is signed and installable on Android devices with `arm64-v8a`
or `x86_64` support. SHA-256:
`39089129882178D4A7803BE2EDC761AB8475339295D998FCE1E2E52ED10ED6AE`.

## Prerequisites

- Node.js 18+
- Android Studio with Android NDK `28.2.13676358`
- Rust stable with `aarch64-linux-android` and `x86_64-linux-android` targets
- Spotify Developer Account

## Setup

### 1. Clone and Install

```bash
cd Cpotify
npm install
```

### 2. Configure Spotify API

1. Go to [Spotify Developer Dashboard](https://developer.spotify.com/dashboard)
2. Create a new app
3. Copy the **Client ID**
4. Add Redirect URIs:
   - `http://localhost:5173/callback` (for web development)
   - `com.cpotify.app://callback` (for Android)
5. Copy `.env.example` to `.env` and fill in your credentials:

```bash
cp .env.example .env
# Edit .env with your Client ID
```

### 3. Web Development

```bash
npm run dev
# Opens at http://localhost:5173
```

### 4. Android Build

```bash
# Install Rust Android targets once
rustup target add aarch64-linux-android x86_64-linux-android

# Sync Capacitor
npm run sync

# Open in Android Studio
npm run android

# Or build APK
cd android
./gradlew assembleDebug
```

The Gradle build compiles `rust/cpotify-core` for `arm64-v8a` and `x86_64`,
then packages `libcpotify_core.so` into the APK. If Cargo needs a specific
host toolchain, set `CPOTIFY_RUST_TOOLCHAIN` before running Gradle.

## Project Structure

```
spotify-mobile/
├── src/
│   ├── components/       # Vue components (Header, Sidebar, PlayerBar)
│   ├── views/           # Page views (Home, Search, Library, etc.)
│   ├── stores/          # Pinia stores (auth, player)
│   ├── services/        # Spotify API service
│   ├── composables/     # Vue composables (playback SDK, native controls)
│   ├── types/           # TypeScript types
│   └── utils/           # Helper functions
├── android/             # Android native project
│   └── app/
│       └── src/main/java/com/cpotify/app/
│           ├── MainActivity.java        # WebView + MediaSession
│           └── MediaPlaybackService.java # Background playback service
└── capacitor.config.json
```

## Key Components

### Web Playback SDK Integration (`usePlaybackSDK.ts`)
- Loads Spotify Web Playback SDK
- Handles device registration and token management
- Real-time state synchronization
- **Ad detection and auto-skip** for free tier users

### Native Media Session (`MediaPlaybackService.java`)
- Android Foreground Service for background audio
- MediaSessionCompat for lock screen/notification controls
- Bluetooth/headset media button support
- Artwork download and caching

### Capacitor Plugins
- `@capacitor/app` - App lifecycle
- `@capacitor/haptics` - Tactile feedback
- `@capacitor/network` - Connectivity monitoring
- `@capacitor/preferences` - Secure token storage
- `@capacitor/splash-screen` - Native splash
- `@capacitor/status-bar` - Themed status bar

## Ad Skip Implementation

The ad guard is split by responsibility:

1. Rust blocks known ad hosts and ad-serving URL paths.
2. Rust classifies Spotify player items as ads from their type, URI, provider,
   or advertiser field.
3. The injected JavaScript still detects visible ad UI and performs mute,
   close, skip, and reload actions inside Spotify's WebView.
4. Java provides the same blocking rules when the native library cannot load.

Rust improves deterministic rule handling, but it cannot guarantee that every
live audio ad is suppressed. A real suppression test requires a free-tier
Spotify session and an Android device; Premium accounts do not receive ads.

## Building for Production

### Android

```bash
# Generate signed APK/AAB
cd android
./gradlew bundleRelease

# Or APK
./gradlew assembleRelease
```

### Web (PWA)

```bash
npm run build
# Output in www/ directory
```

## Troubleshooting

### Web Playback SDK not loading
- Ensure you're on HTTPS (required for SDK)
- Check CSP headers allow `sdk.scdn.co`
- Verify Client ID is correct

### Audio not playing on Android
- Enable `android:usesCleartextTraffic="true"` in Manifest
- Check WebView settings allow autoplay
- Verify MediaPlaybackService is running

### OAuth redirect not working
- Ensure redirect URI matches exactly in Spotify Dashboard
- For Android: `com.cpotify.app://callback`
- Check intent filters in AndroidManifest.xml

## License

Apache 2.0 - See LICENSE for details.

## Disclaimer

This is an unofficial Spotify client. Not affiliated with Spotify AB. Use at your own risk. Spotify Premium recommended for best experience.