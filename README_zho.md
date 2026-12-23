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
  <img src="https://img.shields.io/badge/Tests-80-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.2-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="成熟度：脚手架">
</p>

---

**诚实检查 - 目前实际能运行的内容：** 一个 Rust 库和一个命令行程序（`eh3d-watch`），有 80 个在计算机上运行的测试：它显示机器的状态，可以请求对任务进行软暂停，也可以请求服务器暂停所有机器的任务（“全部暂停”）。默认针对模拟器运行；它也可以通过 HTTPS 与 EH3D-SERVER 通信，但只针对测试创建的服务器试过。它从未在手表上、真实的 EH3D-SERVER 上或机器上运行过，目前还没有手表应用。

---

> **安全状态：** 它不是安全系统，也不能代替机器的紧急停止。从手表发出的暂停依赖网络和服务器，可能延迟到达，只是请求暂停任务：机器可能继续运动，直到当前孔或路径结束。暂停默认关闭，并且需要确认。“全部暂停”只是暂停任务：它不是紧急停止，也不能代替实体停止按钮。暂停的机器主轴可能仍在转动或加热器仍在加热，有些机器无法暂停，指令也可能失败或延迟到达。默认关闭，并且总是需要确认。

## 📋 速览

| | |
|---|---|
| 版本 | `0.0.2` |
| 成熟度 | 脚手架 |
| 测试 | 80 |
| 技术栈 | Rust |
| 真实硬件 | 否：仅针对模拟器 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [仓库结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

🟢 已完成并验证 · 🟡 可用，但有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或无法使用

| 领域 | 状态 | 在本仓库中的含义 |
|---|---|---|
| 软件 | 🟡 | 带模拟器和到服务器的 HTTPS 连接的库与命令行；没有手表应用。 |
| 测试 | 🟡 | 80 个测试通过（`cargo test`），针对模拟器和使用自有证书的测试服务器，包含损坏的响应和服务器的每种拒绝。 |
| 实际使用 | 🔴 | 从未在手表上、真实的 EH3D-SERVER 上或机器上运行过。 |
| 文档 | 🟡 | 八种语言的 README、范围、需求、状态、安全策略和变更日志。 |

## 🎯 概述

这是一个刻意做得很小的程序。默认使用服务器的模拟器：

* 显示车间机器的状态，每台一行简短文字，来自 EH3D-SERVER 的机群报告（`eh3d-watch status`）。
* 请求服务器暂停某台机器的任务（`eh3d-watch hold 机器 --yes`）。默认关闭（设置中 `soft_hold_enabled = 0`），需要确认，并且从不发送停止或紧急停止。
* “全部暂停”：请求服务器暂停所有机器的任务（`eh3d-watch stop-all --yes`）。默认关闭（`software_stop_enabled = 0`），总是要求 `--yes`，从不取消任务或请求停止，对无法暂停的机器不发送任何指令，并显示每台机器的结果，未确认的排在最前。**这不是紧急停止，也不能代替实体停止按钮。**

默认不连接任何东西。设置 `transport = server` 后，手表通过网络直接与 EH3D-SERVER 通信（见快速开始）。每句话都有八种语言，所有可调的值都在 `watch.default.cfg` 中。

## 🧩 在 EH3D 中的角色

EH3D-WATCH 打算作为 EH3D 车间的腕上屏幕，是手机应用的一个小得多的伙伴，与 EH3D-SERVER 通信。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-WATCH 架构：谁使用它、它包含什么以及响应从哪里来" width="100%">
</p>

命令行向手表逻辑发出请求，由内置模拟器作出响应；若设置要求，则由 EH3D-SERVER 通过 HTTPS 响应。服务器接口依据其代码和文档实现，尚未与运行中的 EH3D-SERVER 试过。图片由 `docs/architecture.json` 绘制，并与代码核对。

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

## 🧪 测试

`cargo test` 在计算机上针对模拟器和测试服务器运行 80 个测试。CI 会检查格式、以警告即错误运行 clippy、在 Linux 和 Windows 上运行测试，并检查仓库及其图片。

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ 构建与发布

版本号位于 `Cargo.toml` 和 `eh3d.project.json`，每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。`cargo build --release` 构建在计算机上运行的库和 `eh3d-watch` 程序；没有手表应用或安装包。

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
│   └── lib.rs                                   库的根模块
├── docs/                                        范围、需求、状态、想法和图片数据
├── tests/                                       需求登记表测试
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

* 没有手表应用；到服务器的连接只针对测试服务器试过，从未针对真实的 EH3D-SERVER 或机器。固定的证书必须保持不变：经常更换证书的代理会使连接中断，直到写入新指纹。

**下一步**

* 选定手表平台，然后针对真实服务器试用连接（见[尚未实现](docs/NOT_YET.md)）。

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
