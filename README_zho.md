<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_WATCH_BANNER.svg" alt="EH3D-WATCH banner" width="100%">
</p>

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D 程序的手表应用：与 EH3D-SERVER 或其模拟器通信的最小应用

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-109-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.5-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="成熟度：脚手架">
</p>

---

**如实说明 - 目前实际能运行的内容：** 一个 Rust 库、一个命令行（`eh3d-watch`），以及使用同一套逻辑的 Wear OS 应用。Rust 逻辑有 109 个在电脑上运行的测试；CI 构建应用并在手表模拟器上打开它。命令行默认连接模拟器；两者都可以通过 HTTPS 与 EH3D-SERVER 通信，但只针对测试生成的服务器试过。从未在真实手表、真实 EH3D-SERVER 或机器上试过。

---

> **安全状态：** 它不是安全系统，也不能代替机器的紧急停止。从手表发出的暂停依赖网络和服务器，可能延迟到达，只是请求暂停任务：机器可能继续运动，直到当前孔或路径结束。暂停默认关闭，并且需要确认。“全部暂停”只是暂停任务：它不是紧急停止，也不能代替实体停止按钮。暂停的机器主轴可能仍在转动或加热器仍在加热，有些机器无法暂停，指令也可能失败或延迟到达。默认关闭，并且总是需要确认。

## 📋 速览

| | |
|---|---|
| 版本 | `0.0.5` |
| 成熟度 | 脚手架 |
| 测试 | 109 |
| 技术栈 | Rust、Kotlin（Wear OS 应用） |
| 真实硬件 | 否：仅针对模拟器 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [仓库结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

🟢 已完成并验证 · 🟡 可用，但有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或无法使用

| 领域 | 状态 | 在本仓库中的含义 |
|---|---|---|
| 软件 | 🟡 | 库、命令行和 Wear OS 应用，带模拟器和到服务器的 HTTPS 连接。 |
| 测试 | 🟡 | 109 个 Rust 测试通过（`cargo test`），针对模拟器和带自签证书的测试服务器；应用有自己的测试，并由 CI 在模拟器上打开。 |
| 实际使用 | 🔴 | 从未在真实手表、真实 EH3D-SERVER 或机器上运行过。 |
| 文档 | 🟡 | 八种语言的 README、范围、需求、状态、安全策略和变更日志。 |

## 🎯 概述

这是一个刻意做得很小的程序。默认使用服务器的模拟器：

* 显示车间机器的状态，每台一行简短文字，来自 EH3D-SERVER 的机群报告（`eh3d-watch status`）。
* 请求服务器暂停某台机器的任务（`eh3d-watch hold 机器 --yes`）。默认关闭（设置中 `soft_hold_enabled = 0`），需要确认，并且从不发送停止或紧急停止。
* “全部暂停”：请求服务器暂停所有机器的任务（`eh3d-watch stop-all --yes`）。默认关闭（`software_stop_enabled = 0`），总是要求 `--yes`，从不取消任务或请求停止，对无法暂停的机器不发送任何指令，并显示每台机器的结果，未确认的排在最前。**这不是紧急停止，也不能代替实体停止按钮。**

默认不连接任何东西。设置 `transport = server` 后，手表通过网络直接与 EH3D-SERVER 通信（见快速开始）。每句话都有八种语言，所有可调的值都在 `watch.default.cfg` 中。Wear OS 应用始终与服务器通信。

## 🧩 在 EH3D 中的角色

EH3D-WATCH 是 EH3D 车间的腕上屏幕，是手机应用的一个小得多的伙伴，与 EH3D-SERVER 通信。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-WATCH 架构：谁使用它、它包含什么以及响应从哪里来" width="100%">
</p>

命令行向手表逻辑发出请求，由内置模拟器作出响应；若设置要求，则由 EH3D-SERVER 通过 HTTPS 响应。服务器接口依据其代码和文档实现，尚未与运行中的 EH3D-SERVER 试过。图片由 `docs/architecture.json` 绘制，并与代码核对。Wear OS 应用询问同一套逻辑。

## 🚀 快速开始

需要 Rust 工具链（版本见 `rust-toolchain.toml`），仓库检查需要 Python 3.10 或更高版本。所有操作都针对模拟器；最后两条命令会被拒绝，因为暂停和“全部暂停”默认关闭。

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

**使用服务器。** 管理员把手表注册为应用 `watch` 的一个工位。设置文件（应只有你能读取）包含地址、证书指纹和工位密钥。`login` 从标准输入的第一行读取密码（输入时可见），只保存会话；会话最长有效期由服务器决定。设置 `server_mdns = on` 后，无法连接的服务器会在本地网络中查找，只有出示固定证书时才使用。

```ini
[server]
transport = server
server_address = https://cm5.local
server_tls_pin = <SHA-256>
server_station_key = <eh3dst_...>
```

```bash
cargo run -- login NAME --config watch.cfg
cargo run -- status --config watch.cfg
cargo run -- logout --config watch.cfg
```

**在手表上使用（Wear OS 3 及以上）。** CI 工作流 `EH3D Wear OS` 产出两个文件：可安装试用的调试版 APK（`adb install EH3D-WATCH-wear-debug.apk`），以及发布前才签名的未签名正式版 APK。在手表上输入服务器的 `https://` 地址、证书指纹（64 位十六进制，或 `eh3d-pin:` 文本）和应用 `watch` 的工作站密钥，然后登录。暂停任务和“全部暂停”默认关闭，需在“选项”中开启，每条指令都要在屏幕上确认。设置和会话用手表的密钥库加密保存，密码不保存。

等待操作员的任务会显示其等待的内容。问题只能在机器旁应答；可以请求暂停该任务（需开启暂停），“全部暂停”也会请求暂停它。列表还显示作业队列中的机器、打印机和节点，某个列表读取失败时会提示，并显示距读取已过多久。“查找服务器”只列出本地网络中能证明已输入的指纹或 `eh3d-pin:` 文本的地址。在“选项”中可设置应用处于前台时每 15、30 或 60 秒重新读取机器状态（默认关闭），也可让手表使用自身的 Wi-Fi（默认关闭）。从 Android 17 起，应用会请求本地网络权限。未看到回复的指令会在下次启动时提示。以上均未在真实手表上试过。

## 🧪 测试

`cargo test --workspace` 在电脑上针对模拟器和测试服务器运行 109 个测试。CI 在 Linux 和 Windows 上检查格式、将警告视为错误的 clippy 和测试，还运行 Wear OS 应用的测试与 lint、在手表模拟器上启动应用，以及仓库和图片检查。

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ 构建与发布

版本号在 `Cargo.toml` 和 `eh3d.project.json` 中，每个版本在 [CHANGELOG.md](CHANGELOG.md) 中有记录。`cargo build --release` 为电脑构建库和 `eh3d-watch` 程序；Wear OS 应用（`wear/` 目录）使用同一版本号，由不持有任何签名密钥的 CI 构建。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-WATCH 仓库结构" width="100%">
</p>

<details>
<summary>文本版目录树</summary>

```text
EH3D-WATCH/
├── src/
│   ├── cli.rs main.rs                           命令行
│   ├── watch.rs fleet.rs stop.rs                屏幕、软暂停、全部暂停和机群读取
│   ├── sim.rs server.rs transport.rs            模拟器、到服务器的连接及其查询方式
│   ├── config.rs lang.rs error.rs               设置、八种语言和错误代码
│   ├── app.rs pin.rs                            手表应用的请求与配对指纹
│   └── lib.rs                                   库的根模块
├── docs/                                        范围、需求、状态、想法和图片数据
├── wear/                                        Wear OS 应用及其访问逻辑的入口
├── tests/                                       连接与需求测试
├── tools/                                       仓库检查与图片工具
├── images/                                      横幅图和两张图
├── .github/                                     CI 工作流、Issue 和 PR 模板
├── watch.default.cfg                            所有可调的值，默认安全
├── eh3d.project.json                            清单：版本、角色和成熟度
├── Cargo.toml Cargo.lock rust-toolchain.toml    Rust 包与固定工具链
├── AGENTS.md CHANGELOG.md                       修改规则和变更内容
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

</details>

## 🗺️ 路线图与已知限制

**当前已知限制**

* Wear OS 应用从未在真实手表上使用过：手表上的输入、经手机或手表 Wi-Fi 的网络、以 `.local` 结尾的名称均未验证。到服务器的连接只针对测试服务器试过，从未针对真实 EH3D-SERVER 或机器。固定的证书必须保持不变：经常续签证书的代理会使连接中断，除非在应用中用 `eh3d-pin:` 固定公钥或证书颁发机构。

**下一步**

* 在真实手表上连接真实服务器试用应用（见 [Not yet](docs/NOT_YET.md)）。

## 🌍 语言

README 提供英语、西班牙语、法语、意大利语、德语、中文、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER)：EH3D 系列的中心：在机器上执行作业
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL)：Android 应用
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL)：iPhone 应用

## 📚 文档

* [范围](docs/SCOPE.md)
* [需求](docs/REQUIREMENTS.md)
* [状态](docs/STATUS.md)
* [尚未实现](docs/NOT_YET.md)
* [更新日志](CHANGELOG.md)
* [安全政策](SECURITY.md)
* [修改仓库的规则](AGENTS.md)

## 🤝 参与贡献与社区

* 提交拉取请求前请运行 `python -I tools/ci_validate.py` 和 `cargo test`：两者都必须通过。参见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告请发送至 electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。
