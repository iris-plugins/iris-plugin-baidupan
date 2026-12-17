[简体中文](README.md) · English

# Baidu Netdisk Plugin (`community.baidupan` · Protocol 2 / ABI 2)

For Iris v0.0.43, use release 0.0.7 (API `0.0.3`). If already installed from GitHub, check for updates in Settings → Plugins to keep your existing data.

A standalone **Baidu Netdisk Wasm sandbox plugin** for [Iris](https://github.com/Alpenl/iris) (`v0.0.43`, Plugin API `0.0.3`), built solely on the public `iris-plugin-sdk` with zero changes to Iris core.

## Features

1. **Three-Channel Sign-In & OS Credential Vault (`secrets`)**:
   - Uses **Baidu Netdisk App QR code sign-in** by default with automatic scan status polling; **Cookie (`BDUSS` / `STOKEN`)** and **Open Platform Token** are available under **Other Sign-In Methods**. Credentials are stored encrypted in macOS Keychain / Windows Credential Manager.
   - Storage quota refreshes automatically when opening the Settings panel and displays inline with the account row.
2. **Full Drive Directory & Four Aggregated Media Views (`media_source`)**:
   - Four sources: `Files` (folder tree, natural sorting, full-drive search), `Videos`, `Photos`, and `Audio` (cross-folder views). In Iris's two-page sidebar they fold under a single **百度网盘** entry with top tabs; older Iris versions list all four sources individually.
3. **Direct Original-Quality & Cloud-Transcoded HLS Playback**:
   - Supports **PCS Locate v4 / OpenAPI multi-route direct playback** (with compliant headers and multi-CDN fallback) as well as **cloud-transcoded HLS** (`1080P` / `720P` / `480P` cleaned m3u8 playlists).
   - Switch streams mid-playback using **百度网盘：切换到原画** (`Original`) and **百度网盘：切换到转码 1080P** (`Transcoded 1080P`) under the Playlist title (two-page sidebar) or video context menu (older Iris). The default route setting applies on initial playback.
4. **Automatic Same-Folder External Subtitles (`media_enhance`)**:
   - Automatically discovers and attaches matching `.srt` / `.ass` / `.ssa` / `.vtt` subtitle files in the same cloud folder when starting a video.

## Settings Panel

The sidebar panel is focused on account and preferences across four groups (**Account / Playback / Browse / Advanced**):

- **Account**: username, VIP/quota status, switch account, sign out (or QR sign-in + Other Sign-In Methods when signed out).
- **Playback**: default stream route (`Original / 1080P / 720P / 480P`), auto-load matching subtitles.
- **Browse**: show thumbnails, default sort order.
- **Advanced**: direct-link endpoint (`Official / Fallback`, applies only to Open Platform Token sign-in).

## Permissions

| Permission | Purpose |
| --- | --- |
| `read_state` | Inspect active playback state so route-switching commands only target Baidu Netdisk videos. |
| `media_source` | Provide Files / Videos / Photos / Audio browsing, search, and stream resolution. |
| `media_enhance` | Auto-mount matching `.srt`/`.ass`/`.ssa`/`.vtt` subtitles from the same folder. |
| `secrets` | Store QR session cookies (`BDUSS`/`STOKEN`) or Open Platform tokens in the OS vault. |
| `notifications` | Display sign-in, quota, and stream-switching status notifications. |
| `ui_sidebar` | Render the Account / Playback / Browse / Advanced settings panel. |
| `ui_status` | Show active account/stream status badges. |
| `ui_modal` | Show QR sign-in and Cookie / Open Platform token dialogs. |
| `net_http` | Communicate with Baidu Netdisk API and CDN hosts declared in `plugin.json`. |

## Installation

1. Open **Iris → Settings → Plugins → Discover → Manual Install → GitHub Repo…** and enter `iris-plugins/iris-plugin-baidupan`, **or** download the latest `community.baidupan.irisplugin` (with `SHA256SUMS`) from **Releases** and install via **Install Plugin Package**.
2. Review and confirm the requested permissions.

## Compatibility & Verified Platforms

- **Iris v0.0.43** · Protocol 2 / ABI 2 · API `0.0.3`.
- **Verified platforms**: Offline unit tests (`cargo test --locked`), Clippy (native + `wasm32-unknown-unknown`), and reproducible Wasm packaging verified on macOS, Windows, and Linux CI (`ubuntu-24.04`).

## Local Development & Reproducible Packaging

```bash
# 1. Run offline unit tests and manifest validation
python3 -B package.py --manifest-only-check
cargo test --locked

# 2. Build Wasm and verify reproducible double-build packaging
rustup target add wasm32-unknown-unknown
python3 -B package.py --locked --verify-reproducible --versioned-copy
```

Build outputs are written to `dist/community.baidupan.irisplugin` and `dist/SHA256SUMS`.

## License

Dual-licensed under `MIT OR Apache-2.0`.
