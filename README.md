# Anime Wallet

Anime Wallet is a non-custodial cryptocurrency wallet project for Android and iOS, built from an open-source wallet codebase with a shared Rust core.

> **Upstream attribution:** This project is derived from [Gem Wallet](https://github.com/gemwalletcom/wallet) and remains subject to the original GPL-3.0 license. Original copyright notices and license terms are preserved. Anime Wallet is an independent community project and is not affiliated with the upstream project.

## Project structure

- `android/` — Kotlin and Jetpack Compose Android application
- `ios/` — SwiftUI application and iOS packages
- `core/` — shared Rust wallet and blockchain functionality

## Android build

The Android project uses Gradle, Kotlin, Rust, and the Android SDK/NDK.

```bash
cd android
just install
just build-test
```

For the full monorepo setup, see the project justfiles and the platform-specific documentation.

## iOS build

iOS builds require macOS and Xcode.

```bash
cd ios
just install
just spm-resolve
just build-for-testing
```

## Security

Anime Wallet is intended to remain non-custodial. Never share your recovery phrase or private keys. Review transaction details and network fees before signing. Report security issues privately using the contact process in [SECURITY.md]; do not publish exploitable details in public issues.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for project contribution guidance. Issues and code changes should be submitted to this repository.

## License and attribution

This derivative work is distributed under **GNU General Public License v3.0**. See [LICENSE](LICENSE) and preserve applicable upstream copyright and attribution notices when redistributing modified versions.
