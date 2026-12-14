# Qingjian for iOS (community port)

[![iOS build](https://github.com/jiajia2222/Qingjian-iOS/actions/workflows/build-ios.yml/badge.svg)](https://github.com/jiajia2222/Qingjian-iOS/actions/workflows/build-ios.yml) · [Unsigned IPA releases](https://github.com/jiajia2222/Qingjian-iOS/releases/latest) · [中文说明](README.md)

**This is an unofficial community port. It is not produced, reviewed, or endorsed by the Qingjian team.** The source is based on the official Rust engine and preserves the upstream GPL-3.0-or-later license and contributor history.

## Requirements

- iOS 26 or iPadOS 26 or later; no older-system compatibility code is included.
- iPhone and iPad. The keyboard extension requires **Allow Full Access** for its App Group dictionary and shared learning data.
- An unsigned IPA must be signed with your own Apple team before installation.

## Current state

The repository contains a SwiftUI host app, a UIKit system keyboard extension, a C ABI adapter for the upstream Rust engine, verified upstream dictionaries, OpenAI-compatible settings, and foreground-only clipboard sync controls. Some port-specific work is still incomplete. In particular, there has been no real-device test, no successful GitHub Actions run, and no release yet. See the [port status and compatibility matrix](docs/ios/README.md) for verified and pending work.

The upstream stable release checked during this work is [v0.4.1](https://github.com/qingjian-team/qingjian/releases/tag/v0.4.1). The working source snapshot is upstream `main` at [`0599cd3`](https://github.com/qingjian-team/qingjian/commit/0599cd3b3a6470d7f9c5bfe5108bf0a80a148803), which is ahead of that stable tag and already identifies itself as 0.4.2-dev. That distinction is intentional and documented; it must not be presented as a stable upstream release.

## Build and install

- [Local Xcode and Rust build](docs/ios/build.md)
- [GitHub Actions build and releases](docs/ios/github-actions.md)
- [Install and self-sign the IPA](docs/ios/installation.md)
- [AI configuration](docs/ios/ai.md)
- [Clipboard sync and relay](docs/ios/clipboard-sync.md)
- [Architecture](docs/ios/architecture.md)
- [Upstream sync process](docs/ios/upstream.md)
- [iOS port changelog](apps/ios/CHANGELOG.md)

The project does not include mock screenshots. Real simulator or device screenshots will be added only after they can be captured from a successful run.

## License

The upstream code license remains [GPL-3.0-or-later](LICENSE). Dictionary, model, Emoji, and other data retain their own sources and notices; see [upstream data provenance](docs/design/landscape.md) and the bundled Unicode notice. The project name and icon are not granted by the source-code license.
