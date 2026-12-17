# TwintailLauncher

<!-- TOC -->

- [TwintailLauncher](#twintaillauncher)
  - [About](#about)
    - [Supported games](#supported-games)
    - [Screenshots](#screenshots)
  - [Installation](#installation)
  - [Developers & Compiling](#developers--compiling)
    - [Prerequisites](#prerequisites)
    - [Building](#building)
  - [Sponsors](#sponsors)
  - [Thanks to our contributors](#thanks-to-our-contributors)
  - [Issues and contributions](#issues-and-contributions)
  - [Fork 与参考来源](#fork-与参考来源)
  - [开源协议](#开源协议)
  - [免责声明](#免责声明)

<!-- TOC -->

## About

Twintaillauncher is a multi-platform launcher that brings mod support, quality-of-life improvements, and advanced features to a variety of anime-styled games.<br>
TTL is an all-in-one tool for downloading, managing, and launching your favorite anime games. It’s designed with flexibility, ease of use, and customization in mind.

### Supported games

- Genshin Impact
- Honkai: StarRail
- HonkaiImpact 3rd
- ZenlessZoneZero
- Wuthering Waves
- Punishing Gray Raven
- Aether Gazer
- Arknights Endfield
- The Seven Deadly Sins: Grand Cross

### Screenshots

<details>
<summary>Windows</summary>

![Pic1](screenshots/windows/pic01.png)
![Pic2](screenshots/windows/pic02.png)
![Pic3](screenshots/windows/pic03.png)
![Pic4](screenshots/windows/pic04.png)
![Pic5](screenshots/windows/pic05.png)
![Pic6](screenshots/windows/pic06.png)
![Pic7](screenshots/windows/pic07.png)
![Pic8](screenshots/windows/pic08.png)
![Pic9](screenshots/windows/pic09.png)

</details>

<details>
<summary>Linux</summary>

![Pic1](screenshots/linux/pic01.png)
![Pic2](screenshots/linux/pic02.png)
![Pic3](screenshots/linux/pic03.png)
![Pic4](screenshots/linux/pic04.png)
![Pic5](screenshots/linux/pic05.png)
![Pic6](screenshots/linux/pic06.png)
![Pic7](screenshots/linux/pic07.png)
![Pic8](screenshots/linux/pic08.png)
![Pic9](screenshots/linux/pic09.png)
![Pic10](screenshots/linux/pic010.png)

</details>

## Installation

本 fork 的 Linux 分发形式（**不提供 Flatpak 仓库**，Flatpak 仅提供可本地安装的单文件分发包）：

| Package        | Supported distributions              | How to install                                                                                                                  |
| -------------- | ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| DEB            | Debian / Ubuntu                      | `sudo apt install ./twintaillauncher_<version>_amd64.deb`                                                                       |
| RPM            | Fedora / Red Hat / RHEL              | `sudo dnf install ./twintaillauncher-<version>-1.x86_64.rpm`                                                                    |
| Flatpak bundle | All Linux distributions with Flatpak | `flatpak install --user ./twintaillauncher_<version>_x86_64.flatpak`（仅使用本地 bundle，不维护 Flatpak 仓库）                  |
| AUR / PKGBUILD | Arch Linux                           | 运行 `bash scripts/generate_linux_pkgs.sh` 生成 `ttl-bin/`、`ttl-stable-src/`、`ttl-git/` 下的 `PKGBUILD`，再使用 `makepkg -si` |

> 本 fork 不提供 AppImage（跨发行版兼容性请使用 Flatpak bundle）；不发布 Flatpak 仓库（包括不提交 Flathub），也不使用应用内自动更新。

## Developers & Compiling

### Prerequisites

- Rust (Install from [rustup](https://rustup.rs))
- Node.js (Install from [official website](https://nodejs.org/en/download))
- pnpm (Install from [official website](https://pnpm.io/installation))
- Protobuf (Install from [official website](https://protobuf.dev/installation/))
- Tauri (Follow [Tauri docs](https://tauri.app/start/prerequisites/))
- Cargo-xwin (Follow [Tauri docs](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos))

### Building

Install Node.js dependencies

```shell
pnpm install
```

Run for debugging

```shell
pnpm dev:tauri
```

Build for production (Current OS)

```shell
pnpm build:native
```

Build for production (Cross compile for Linux)

```shell
pnpm build:linux
```

> Linux 打包目标为 `deb`、`rpm`（不再提供 AppImage；需要通用分发包时请使用 Flatpak bundle）。
>
> Flatpak 单文件分发包：先运行 `pnpm build:flatpak`（需要本机已有 `flatpak` 与 `org.gnome.Platform//50` 运行时），产物位于 `dist-packages/twintaillauncher_<version>_x86_64.flatpak`；不会创建或发布 Flatpak 仓库。Arch 系 PKGBUILD 可通过 `pnpm generate:aur`（或 `bash scripts/generate_linux_pkgs.sh [版本] [aur]`）生成。
> Build for production (Cross compile for Windows)

```shell
pnpm build:windows
```

You can find built binaries in `target/release` for current os, `target/x86_64-unknown-linux-gnu` for linux cross compile and `target/x86_64-pc-windows-msvc` for windows cross compile.

## Sponsors

| Link                                              | Description          |
| ------------------------------------------------- | -------------------- |
| [SignPath Foundation](https://signpath.org/about) | Windows code signing |

## Thanks to our contributors

<a href="https://github.com/twintailteam/twintaillauncher/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=twintailteam/twintaillauncher"  alt="contributors image"/>
</a>

## Issues and contributions

Feel free to open issues and PRs usually we try to get to everyone as fast as possible.<br>
Avoid opening multiple issues and please respect everyone's time we are all doing the work for free after all we are not required to answer and fix issues at all.

Please open pull requests against `master` branch!

## Fork 与参考来源

本仓库为 fork。来源与参考项目均以「用户/仓库」形式列出（不含任何域名前缀）：

| 角色                 | 用户/仓库                            |
| -------------------- | ------------------------------------ |
| 上游（fork 来源）    | `TwintailTeam/TwintailLauncher`      |
| 游戏清单             | `TwintailTeam/game-manifests`        |
| 运行器清单           | `TwintailTeam/runner-manifests`      |
| 下载库               | `TwintailTeam/fischl-rs`             |
| 参考实现（启动器）   | `an-anime-team/anime-games-launcher` |
| 参考实现（游戏集成） | `an-anime-team/game-integrations`    |

> 分支说明：`stable` 跟随上游发布，供普通用户使用；`cn-linglongl` 为实验分支，当前稳定性不足，暂不推荐普通用户使用。

### 数据目录覆盖

默认数据目录与上游相同（Linux：`~/.local/share/twintaillauncher`）。如需与上游版本或其他副本隔离，可通过以下任一方式指定独立目录（命令行优先于环境变量，支持 `~`）：

```shell
twintaillauncher --data-dir ~/.local/share/twintaillauncher-cn
# 或
TWINTAIL_DATA_DIR=~/.local/share/twintaillauncher-cn twintaillauncher
```

指定后数据库、清单、extras 与日志都会写入该目录。Linux 下单实例 D-Bus 名称会按数据目录生成，因此不同数据目录的实例可以并存；Windows 单实例仍按应用 identifier 判断。Flatpak 分发包使用 `io.github.linglong_l.TwintailLauncherCn`，与上游 `app.twintaillauncher.ttl` 相互隔离。

> 已有数据不会自动迁移；需要时请手动复制旧目录内容。

## 开源协议

- 本 fork 遵循上游仓库的原始开源协议：GNU General Public License v3.0（GPL-3.0）。
- 仓库根目录的 `LICENSE` 为原始协议全文，未做任何修改，并随分发一并携带。
- 本 fork 的全部修改同样以 GPL-3.0 协议分发；参考项目 `an-anime-team/anime-games-launcher`、`an-anime-team/game-integrations` 同为 GPL-3.0。

## 免责声明

- 本项目仅仅是为中国大陆 HoYo 启动。
- 本项目仅为学习项目。
- 本项目不接受任何费用。
- 如若侵权，联系删除。
