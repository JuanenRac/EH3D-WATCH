<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D 程序的手表应用：只针对模拟器运行的最小应用

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="成熟度：脚手架">
</p>

---

**诚实检查 - 目前实际能运行的内容：** 一个 Rust 库和一个命令行程序（`eh3d-watch`），有 54 个在计算机上运行的测试：它显示机器的状态，并可以请求对任务进行软暂停，但只针对服务器的模拟器。它从未在手表上、真实服务器上或机器上运行过，目前还没有手表应用。

---

> **安全状态：** 它不是安全系统，也不能代替机器的紧急停止。从手表发出的暂停依赖网络和服务器，可能延迟到达，只是请求暂停任务：机器可能继续运动，直到当前孔或路径结束。暂停默认关闭，并且需要确认。

## 📋 概览

| | |
|---|---|
| 版本 | 0.0.1（未发布） |
| 成熟度 | 脚手架 |
| 测试 | 54 |
| 技术栈 | Rust |
| 真实硬件 | 否：仅针对模拟器 |

## 🚦 项目状态

🟢 已完成并验证 · 🟡 可用，但有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或无法使用

| 领域 | 状态 | 在本仓库中的含义 |
|---|---|---|
| 软件 | 🟡 | 针对模拟器的库和命令行；没有手表应用。 |
| 测试 | 🟡 | 54 个测试通过（`cargo test`），针对模拟器，包含损坏的响应和服务器的每种拒绝。 |
| 实际使用 | 🔴 | 从未在手表上、真实服务器上或机器上运行过。 |
| 文档 | 🟡 | 八种语言的 README、范围、需求、状态、安全策略和变更日志。 |

## 🎯 功能

这是一个刻意做得很小的程序。只使用服务器的模拟器：

* 显示车间机器的状态，每台一行简短文字，来自 EH3D-SERVER 的机群报告（`eh3d-watch status`）。
* 请求服务器暂停某台机器的任务（`eh3d-watch hold 机器 --yes`）。默认关闭（设置中 `soft_hold_enabled = 0`），需要确认，并且从不发送停止或紧急停止。

它不连接真实服务器或真实机器。每句话都有八种语言，所有可调的值都在 `watch.default.cfg` 中。

## 🧩 在 EH3D 中的角色

EH3D-WATCH 打算作为 EH3D 车间的腕上屏幕，是手机应用的一个小得多的伙伴，与 EH3D-SERVER 通信。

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

## 🌍 语言

README 提供英语、西班牙语、法语、意大利语、德语、中文、日语和欧洲葡萄牙语版本。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。
