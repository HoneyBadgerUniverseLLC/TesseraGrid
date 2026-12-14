# TesseraGrid for iOS

Native SwiftUI interface using the shared Rust Conway engine. Developed by James Temple. MIT licensed; copyright remains with Honey Badger Universe LLC.

Alpha 0.1.1: iPhone installation and initial simulation verified on an iPhone 17 Pro. Default glider, touch editing, run/pause, step, clear, random seed, speed control, app icon and James Temple attribution. Other models are not yet implemented in this alpha.

## Build on Apple Silicon

Install Xcode and Rust, then from this directory:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
(cd engine && cargo build --locked --release --target aarch64-apple-ios)
(cd engine && cargo build --locked --release --target aarch64-apple-ios-sim)
open TesseraGrid.xcodeproj
```

For a physical device select your own development team in Signing & Capabilities, enable automatic signing, select your connected iPhone and run. Developer Mode may be required. The simulator requires no device provisioning. No signing keys or profiles are included.

The iOS bridge imports the upstream engine modules directly; keep this directory inside the repository.
