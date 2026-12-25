<div align="center">

<img src="packaging/assets/org.qingmail.QingMail.svg" width="80" alt="QingMail logo" />

# QingMail

**基于 Rust + GPUI 的 Linux 原生 Material 3 Expressive 邮箱客户端**

[![Rust](https://img.shields.io/badge/Rust-1.98%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%2F%20Wayland-blue?logo=linux)](https://wayland.freedesktop.org/)
[![Version](https://img.shields.io/badge/Version-1.0.2-purple)](docs/发行说明.md)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-green.svg)](LICENSE)

无 Electron · 无 WebView · 通用 IMAP / SMTP · 离线优先 · 多账号统一收件箱

</div>

---

## 简介

QingMail 是一款面向 Linux 桌面（优先适配 Arch Linux / Hyprland / Wayland）的原生邮件客户端，使用 **Rust**、**GPUI Kit** 和 **gpui-kit-material**（Material 3 Expressive）构建，采用前后台分离架构（`mail-ui` + `mail-daemon`），专注于简洁阅读、安全收发与流畅的原生桌面体验。

## 核心特性

- **多账号与统一收件箱** — 支持添加多个通用 IMAP/SMTP 账号以及 Outlook / Hotmail / Microsoft 365（浏览器 OAuth 登录，见 [Outlook 邮箱接入](docs/Outlook邮箱接入.md)），支持按账号目录浏览或统一收件箱聚合视图。
- **Material 3 Expressive 原生界面** — 全窗口整合写信、草稿、账号与设置界面，使用原生 M3E 组件（Extended FAB、Segmented/Tabs、FilterChip、Switch、Checkbox、LinearProgress、Tooltip、LoadingIndicator）及浅色/深色主题与减少动态选项。
- **安全与离线优先** — 本地 SQLite 缓存、离线操作队列、按需加载邮件正文与附件；凭据统一交由系统 Secret Service（如 `gnome-keyring`）保管，绝不以明文落盘。
- **防误发状态机** — 显式确认后才提交发送，禁止自动重发，严格区分成功、失败与不确定状态。
- **后台常驻与桌面集成** — 支持关闭前台窗口后后台继续同步、桌面新邮件通知（支持隐私分级）以及可选的登录后自启动。

## 架构概览

```text
crates/
├── mail-core        核心域模型、类型与发送状态机
├── mail-protocol    前后台 IPC v4 协议定义与传输
├── mail-content     邮件/HTML/CSS 安全解析与简化阅读树
├── mail-storage     SQLite 离线存储、索引、搜索与操作队列
├── mail-service     IMAP/SMTP 协议同步、账号检查与系统密钥库
├── mail-daemon      后台守护进程（同步调度、发送、通知、自启动）
└── mail-ui          GPUI + gpui-kit-material 原生桌面前端
```

## 运行环境要求

- **操作系统**：Linux（优先支持 Arch Linux）
- **显示协议**：Wayland + 匹配 GPU 的 Vulkan 驱动
- **系统服务**：会话 D-Bus、可解锁的 Secret Service（`org.freedesktop.secrets`）
- **字体建议**：`noto-fonts`、`noto-fonts-cjk`

## 快速开始

### 从源码构建与运行

依赖由 `Cargo.lock` 精确锁定，确保 `mail-ui` 与 `mail-daemon` 处于同一目录：

```sh
git clone https://github.com/qingchenling/QingMail.git
cd QingMail

cargo build --release --locked -p mail-ui -p mail-daemon
./target/release/mail-ui
```

### 构建 Arch Linux 安装包

```sh
python3 tools/build_arch_package.py --output dist/arch-1.0.2
```

输出目录必须不存在。该工具仅生成安装包与校验文件，不会自动安装或修改系统状态。升级前请先在 QingMail 中选择 **“保存并退出”** 以确保前后台进程完全退出，再自行执行：

```sh
sudo pacman -U /绝对路径/qingmail-1.0.2-1-x86_64.pkg.tar.zst
```

卸载会保留用户数据（`$XDG_DATA_HOME/qingmail`、`$XDG_CONFIG_HOME/qingmail`、`$XDG_CACHE_HOME/qingmail`）及系统密钥库凭据。完整说明见 [Arch 安装包文档](packaging/arch/README.md)。

## 测试与验证

```sh
cargo test -p mail-ui
cargo check --workspace --all-targets
```

隔离测试环境与探针用法详见 [开发与验证](docs/开发与验证.md)，切勿将正式 XDG 数据目录用作测试夹具。

## 文档

| 文档 | 说明 |
| --- | --- |
| [项目状态](docs/项目状态.md) | 当前交付状态、待验收项与后续规划 |
| [发行说明](docs/发行说明.md) | 版本变更、升级方式与交付范围 |
| [模块复用说明](docs/项目全貌与模块复用说明.md) | 代码结构、模块职责与扩展指南 |
| [Outlook 邮箱接入](docs/Outlook邮箱接入.md) | 微软 OAuth 登录与配置说明 |
| [开发与验证](docs/开发与验证.md) | 隔离验证方式、测试工具与 GPUI 约束 |
| [验证记录与已知限制](docs/验证记录与已知限制.md) | 实测范围与已知限制 |
| [架构决策记录 (ADR)](docs/adr/) | 长期有效的关键技术决策 |
| [设计规格](docs/design/) | 多账号离线 IPC 与桌面集成设计 |

## 许可证

本项目基于 **GNU General Public License v3.0 only (`GPL-3.0-only`)** 开源，完整条款见 [LICENSE](LICENSE)。
