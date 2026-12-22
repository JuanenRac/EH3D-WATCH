<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D プログラムの腕時計アプリ：シミュレーターに対してのみ動作する最小限のアプリ

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="成熟度: 足場段階">
</p>

---

**正直な現状 - 今日実際に動くもの：** Rust ライブラリとコマンドライン プログラム（`eh3d-watch`）で、コンピューター上で実行される 54 件のテストがあります：機械の状態を表示し、ジョブのソフト一時停止を依頼できますが、サーバーのシミュレーターに対してのみです。腕時計、実際のサーバー、機械では一度も動かしたことがなく、腕時計用のアプリはまだありません。

---

> **安全に関する状態：** 安全システムではなく、機械の非常停止の代わりにはなりません。腕時計から送る一時停止はネットワークとサーバーに依存し、遅れて届くことがあり、ジョブを一時停止する依頼にすぎません。穴または経路の終わりまで機械は動き続けることがあります。一時停止は初期状態でオフで、確認を求めます。

## 📋 概要

| | |
|---|---|
| バージョン | 0.0.1（未公開） |
| 成熟度 | 足場段階 |
| テスト | 54 |
| 技術構成 | Rust |
| 実機 | いいえ：シミュレーターに対してのみ |

## 🚦 プロジェクトの状況

🟢 完了し確認済み · 🟡 動作するが既知の制限あり · 🟠 一部のみ、または未確認 · 🔴 未実装、または動作しない

| 分野 | 状態 | ここでの意味 |
|---|---|---|
| ソフトウェア | 🟡 | シミュレーターに対するライブラリとコマンドライン。腕時計用のアプリはありません。 |
| テスト | 🟡 | シミュレーターに対して 54 件のテストが通ります（`cargo test`）。壊れた応答やサーバーのあらゆる拒否を含みます。 |
| 実際の利用 | 🔴 | 腕時計、実際のサーバー、機械では一度も実行したことがありません。 |
| ドキュメント | 🟡 | 8 言語の README、適用範囲、要件、状態、セキュリティポリシー、変更履歴。 |

## 🎯 できること

意図的に小さく作ったプログラムです。使うのはサーバーのシミュレーターだけです。

* EH3D-SERVER の機械一覧が報告する、作業場の機械の状態を 1 台 1 行で表示する（`eh3d-watch status`）。
* サーバーに機械のジョブの一時停止を依頼する（`eh3d-watch hold 機械 --yes`）。初期状態ではオフ（設定の `soft_hold_enabled = 0`）で、確認を求め、停止や非常停止は決して送りません。

実際のサーバーや実際の機械には接続しません。すべての文は 8 言語で用意され、調整できる値はすべて `watch.default.cfg` にあります。

## 🧩 EH3D での役割

EH3D-WATCH は、EH3D の作業場の手首の画面となる予定です。スマートフォンアプリよりずっと小さな相棒で、EH3D-SERVER と通信します。

## 🔗 関連プロジェクト

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER)：EH3D ファミリーの中心。機械でジョブを実行します
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL)：Android アプリ
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL)：iPhone アプリ

## 📚 ドキュメント

* [適用範囲](docs/SCOPE.md)
* [要件](docs/REQUIREMENTS.md)
* [状態](docs/STATUS.md)
* [未実装](docs/NOT_YET.md)
* [変更履歴](CHANGELOG.md)
* [セキュリティポリシー](SECURITY.md)

## 🌍 言語

README は英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で用意されています。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照してください。
