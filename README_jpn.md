<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_WATCH_BANNER.svg" alt="EH3D-WATCH banner" width="100%">
</p>

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D プログラムの腕時計アプリ：EH3D-SERVER またはそのシミュレーターと通信する最小限のアプリ

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-80-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.2-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="成熟度: 足場段階">
</p>

---

**正直な現状 - 今日実際に動くもの：** Rust ライブラリとコマンドライン プログラム（`eh3d-watch`）で、コンピューター上で実行される 80 件のテストがあります：機械の状態を表示し、ジョブのソフト一時停止や、すべての機械のジョブの一時停止（「すべて一時停止」）をサーバーに依頼できます。初期設定ではシミュレーターに対して動作します。HTTPS で EH3D-SERVER と通信することもできますが、テストが作成したサーバーに対してしか試していません。腕時計、実際の EH3D-SERVER、機械では一度も動かしたことがなく、腕時計用のアプリはまだありません。

---

> **安全に関する状態：** 安全システムではなく、機械の非常停止の代わりにはなりません。腕時計から送る一時停止はネットワークとサーバーに依存し、遅れて届くことがあり、ジョブを一時停止する依頼にすぎません。穴または経路の終わりまで機械は動き続けることがあります。一時停止は初期状態でオフで、確認を求めます。「すべて一時停止」はジョブを一時停止するだけです。非常停止ではなく、機械の停止ボタンの代わりにはなりません。一時停止中の機械は主軸が回転したままやヒーターがオンのままのことがあり、一時停止できない機械もあり、指示は失敗したり遅れて届いたりすることがあります。初期設定では無効で、常に確認を求めます。

## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.0.2` |
| 成熟度 | 足場段階 |
| テスト | 80 |
| 技術構成 | Rust |
| 実機 | いいえ：シミュレーターに対してのみ |

**移動：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [リポジトリの構成](#-リポジトリの構成) · [関連プロジェクト](#-関連プロジェクト)

## 🚦 プロジェクトの状況

🟢 完了し確認済み · 🟡 動作するが既知の制限あり · 🟠 一部のみ、または未確認 · 🔴 未実装、または動作しない

| 分野 | 状態 | ここでの意味 |
|---|---|---|
| ソフトウェア | 🟡 | シミュレーターと、サーバーへの HTTPS 接続を持つライブラリとコマンドライン。腕時計用のアプリはありません。 |
| テスト | 🟡 | シミュレーターと独自の証明書を持つテストサーバーに対して 80 件のテストが通ります（`cargo test`）。壊れた応答やサーバーのあらゆる拒否を含みます。 |
| 実際の利用 | 🔴 | 腕時計、実際の EH3D-SERVER、機械では一度も実行したことがありません。 |
| ドキュメント | 🟡 | 8 言語の README、適用範囲、要件、状態、セキュリティポリシー、変更履歴。 |

## 🎯 概要

意図的に小さく作ったプログラムです。初期設定ではサーバーのシミュレーターを使います。

* EH3D-SERVER の機械一覧が報告する、作業場の機械の状態を 1 台 1 行で表示する（`eh3d-watch status`）。
* サーバーに機械のジョブの一時停止を依頼する（`eh3d-watch hold 機械 --yes`）。初期状態ではオフ（設定の `soft_hold_enabled = 0`）で、確認を求め、停止や非常停止は決して送りません。
* 「すべて一時停止」：すべての機械のジョブの一時停止をサーバーに依頼します（`eh3d-watch stop-all --yes`）。初期設定では無効（`software_stop_enabled = 0`）で、常に `--yes` が必要です。ジョブの取り消しや停止は一切依頼せず、一時停止できない機械には何も送らず、各機械の結果を未確認のものから順に表示します。**非常停止ではなく、停止ボタンの代わりにはなりません。**

初期設定ではどこにも接続しません。`transport = server` にすると、腕時計はネットワーク経由で EH3D-SERVER と直接通信します（クイックスタートを参照）。すべての文は 8 言語で用意され、調整できる値はすべて `watch.default.cfg` にあります。

## 🧩 EH3D での役割

EH3D-WATCH は、EH3D の作業場の手首の画面となる予定です。スマートフォンアプリよりずっと小さな相棒で、EH3D-SERVER と通信します。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-WATCH のアーキテクチャ：利用者、構成要素、応答の出どころ" width="100%">
</p>

コマンドラインは腕時計のロジックに問い合わせます。応答するのは内蔵シミュレーター、または設定で指定した場合は HTTPS 経由の EH3D-SERVER です。サーバーのインターフェースはそのコードとドキュメントに基づいて追従しており、稼働中の EH3D-SERVER では試していません。図は `docs/architecture.json` から描き、コードと照合しています。

## 🚀 クイックスタート

Rust ツールチェーン（バージョンは `rust-toolchain.toml`）と、リポジトリのチェック用に Python 3.10 以降が必要です。すべてシミュレーターに対して動作します。最後の二つのコマンドは、一時停止と「すべて一時停止」が初期状態でオフのため拒否されます。

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

**サーバーを使う場合。** 管理者が腕時計をアプリケーション `watch` のステーションとして登録します。設定ファイル（本人だけが読めるようにします）には、アドレス、証明書のフィンガープリント、ステーションのキーを書きます。`login` は標準入力の最初の行からパスワードを読み（入力中は画面に表示されます）、セッションだけを保存します。セッションの有効期間はサーバーが許す時間までです。`server_mdns = on` の場合、接続できないサーバーをローカルネットワークで探し、固定した証明書を示すときだけ使います。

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

## 🧪 テスト

`cargo test` はコンピューター上でシミュレーターとテストサーバーに対して 80 件のテストを実行します。CI は書式チェック、警告をエラーとする clippy、Linux と Windows でのテスト、そしてリポジトリと図のチェックを実行します。

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ ビルドとリリース

バージョンは `Cargo.toml` と `eh3d.project.json` にあり、各バージョンの項目が [CHANGELOG.md](CHANGELOG.md) にあります。`cargo build --release` はコンピューター用のライブラリと `eh3d-watch` プログラムをビルドします。腕時計用のアプリやパッケージはありません。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-WATCH のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-WATCH/
├── src/
│   ├── cli.rs main.rs                           コマンドライン
│   ├── watch.rs fleet.rs stop.rs                画面、ソフト一時停止、すべて一時停止、機械一覧の読み取り
│   ├── sim.rs server.rs transport.rs            シミュレーター、サーバーへの接続、問い合わせ方法
│   ├── config.rs lang.rs error.rs               設定、8 言語、エラーコード
│   └── lib.rs                                   ライブラリのルート
├── docs/                                        適用範囲、要件、状態、アイデア、図のデータ
├── tests/                                       要件一覧のテスト
├── tools/                                       リポジトリのチェックと図のツール
├── images/                                      バナーと 2 つの図
├── .github/                                     CI ワークフロー、Issue と PR のテンプレート
├── watch.default.cfg                            調整できる全ての値（安全な初期値）
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度
├── Cargo.toml Cargo.lock rust-toolchain.toml    Rust パッケージと固定ツールチェーン
├── AGENTS.md CHANGELOG.md                       変更の規則と変更履歴
├── SECURITY.md SUPPORT.md                       脆弱性の報告と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

</details>

## 🗺️ ロードマップと既知の制限

**現在の既知の制限**

* 腕時計アプリはありません。サーバーへの接続はテストサーバーに対してしか試しておらず、実際の EH3D-SERVER や機械では試していません。固定した証明書は変わらないことが必要です。頻繁に更新するプロキシでは、新しいフィンガープリントを書くまで接続できません。

**次の予定**

* 腕時計のプラットフォームを選び、実際のサーバーで接続を試します（[未実装](docs/NOT_YET.md) を参照）。

## 🌍 言語

README は英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で用意されています。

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
* [リポジトリ変更の規則](AGENTS.md)

## 🤝 コントリビュートとコミュニティ

* プルリクエストの前に `python -I tools/ci_validate.py` と `cargo test` を実行してください。両方が成功する必要があります。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照してください。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問、アイデア、報告は electrohobby3d@gmail.com へ（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照してください。
