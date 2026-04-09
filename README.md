# 🌊 asset-vibe

A highly optimized, developer-friendly Rust CLI tool for mobile asset generation. `asset-vibe` watches your directory for high-res images and automatically generates scaled assets for iOS and Android, alongside strongly-typed configuration files.

## ✨ Features

- **Blazing Fast:** Powered by `rayon` for parallel processing and `image` (Lanczos3 resampling) for high-quality downscaling.
- **Dual Mode:** 
  - `build`: One-time batch process for all assets in a directory.
  - `watch`: Real-time monitoring that processes new or modified files instantly.
- **Multi-Platform Support:** 
  - **iOS:** Generates `1x`, `@2x`, and `@3x` assets.
  - **Android:** Generates `mdpi`, `hdpi`, `xhdpi`, `xxhdpi`, and `xxxhdpi` drawables.
- **Typed CodeGen:** Automatically generates `config.json`, `Assets.swift`, and `assets.dart` to eliminate magic strings in your frontend codebase.
- **Premium UX:** Beautiful terminal interface with progress bars and spinners.

## 🚀 Getting Started

### Prerequisites

You'll need [Rust](https://www.rust-lang.org/tools/install) installed on your system.

### Installation

Clone the repository and build the project:

```bash
cd asset-vibe
cargo build --release
```

The binary will be located at `./target/release/asset-vibe`.

## 🛠 Usage

### 1. Batch Build
Run a one-time process on all images in an input directory:

```bash
cargo run -- build --input assets/raw --output assets/scaled --base-scale 3.0
```

- `--input` (or `-i`): Directory containing high-res PNG/JPG files.
- `--output` (or `-o`): Target directory for scaled assets and config files.
- `--base-scale` (or `-b`): The scale factor of your input images (e.g., `3.0` if input is @3x).

### 2. Live Watcher
Start a persistent watcher that vibes with your workflow:

```bash
cargo run -- watch --input assets/raw --output assets/scaled
```

Whenever you save a new image to `assets/raw`, `asset-vibe` will instantly generate the scaled versions and update your Swift/Dart constants.

## 📦 Generated Output

After processing, your output directory will look like this:

```text
assets/scaled/
├── ios/
│   ├── icon.png
│   ├── icon@2x.png
│   └── icon@3x.png
├── android/
│   ├── drawable-mdpi/icon.png
│   ├── drawable-hdpi/icon.png
│   └── ...
├── config.json    # Full mapping of assets
├── Assets.swift   # Swift constants for iOS
└── assets.dart    # Dart constants for Flutter
```

## 📜 License

MIT
