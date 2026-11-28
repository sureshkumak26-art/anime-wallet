# Contributing to Anime Wallet

Thank you for helping improve Anime Wallet.

## Bug reports and feature requests

Open an issue in this repository. Include:
- What you were trying to do
- The steps to reproduce the issue
- What you expected to happen
- What actually happened
- Relevant device, Android/iOS, and app version details

Do not post recovery phrases, private keys, passwords, or other secrets in an issue.

## Security reports

If you discover a vulnerability that could put users or funds at risk, follow [SECURITY.md](SECURITY.md) and report it privately rather than publishing exploit details.

## Pull requests

1. Discuss large changes in an issue before starting work.
2. Keep changes focused and include tests where practical.
3. Preserve non-custodial security and existing wallet functionality.
4. Do not remove GPL-3.0 license notices or required upstream attribution.
5. Describe the change and any verification performed in the pull request.

## Repository layout

- `android/` — Android application
- `ios/` — iOS application
- `core/` — shared Rust wallet functionality

The project is a derivative of the upstream Gem Wallet codebase. See the README and LICENSE for attribution and licensing details.
