简体中文 · [English](README.en.md)

# 百度网盘插件（`community.baidupan` · Protocol 2 / ABI 2）

Iris v0.0.43 及之后的版本（包括 v0.0.59）都用本项目 0.0.7 版（API `0.0.3`）。已通过 GitHub 安装的用户可在设置 → 插件中检查更新，原地升级保留已有数据。

面向 [Iris](https://github.com/Alpenl/iris)（v0.0.43 或更新版本，API `0.0.3`）的**独立百度网盘 Wasm 沙箱插件**，完全基于公开的 `iris-plugin-sdk` 构建，零主体代码侵入。

## 核心特性

1. **三通道安全登录（`secrets`）**：
   - 默认用**百度网盘 App 扫码登录**，扫码后自动检测状态，无需手动确认；**Cookie（`BDUSS` / `STOKEN`）**与**开放平台令牌**放在「其他登录方式」。凭据加密保存在系统凭据库（macOS Keychain / Windows 凭据管理器）。
   - 设置面板打开时自动刷新空间用量，显示在账号一行。
2. **全盘目录与四大聚合媒体库（`media_source`）**：
   - 四个来源：`文件`（按文件夹浏览、自然排序与全盘搜索）、`视频`、`照片`、`音频`（跨文件夹聚合）。在侧栏「浏览」页的「位置」里它们合成一项「百度网盘」，进去后是一排标签。
3. **原画直链与云端转码双模播放**：
   - 支持 **PCS Locate v4 / OpenAPI 原画多线路直链**（自动携带合规鉴权头与多 CDN 容灾回退）与**云端转码 HLS**（`1080P` / `720P` / `480P` m3u8 清单清洗重写）。
   - 播放中可用「百度网盘：切换到原画」「百度网盘：切换到转码 1080P」当场换线路，按钮在播放列表页的标题下。设置里的「默认线路」只决定起播时用哪条。
4. **同目录外挂字幕自动挂载（`media_enhance`）**：
   - 起播云盘视频时自动扫描同级目录匹配的 `.srt` / `.ass` / `.ssa` / `.vtt` 外挂字幕文件并挂载至播放器。

## 设置面板

设置只放账号和偏好，按 **账号 / 播放 / 浏览 / 高级** 分组：

- **账号**：用户名、会员与空间用量；切换账号、退出。未登录时显示扫码登录和「其他登录方式」。
- **播放**：默认线路（原画 / 转码 1080P / 720P / 480P）、自动加载同名字幕。
- **浏览**：显示缩略图、默认排序。
- **高级**：直链接口（官方 / 备用），只在使用开放平台令牌登录时生效。

## 安装方式

1. 打开 **Iris → 设置 → 插件 → 发现 → 手动安装 → GitHub 仓库…**，输入 `iris-plugins/iris-plugin-baidupan`（推荐，之后自动更新）。也可以从本仓库 **Releases** 下载 `community.baidupan.irisplugin`（附 `SHA256SUMS`），再用同一处的 **本地安装包…** 选择它。
2. 核对权限后确认安装。

## 本地开发与可重现打包

```bash
# 1. 运行完整离线单元测试
cargo test --locked

# 2. 编译 Wasm 并执行双次可重现校验打包
rustup target add wasm32-unknown-unknown
python3 -B package.py --locked --verify-reproducible --versioned-copy
```

构建产物输出至 `dist/community.baidupan.irisplugin` 与 `dist/SHA256SUMS`。

## 许可证

采用 `MIT OR Apache-2.0` 双重许可发布。
