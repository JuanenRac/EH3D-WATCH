<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_WATCH_BANNER.svg" alt="EH3D-WATCH banner" width="100%">
</p>

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### A aplicação de relógio dos programas EH3D: uma aplicação mínima que comunica com o EH3D-SERVER ou com o seu simulador

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-109-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturidade: funcional">
</p>

---

**Verificação honesta - o que funciona hoje de facto:** uma biblioteca Rust, uma linha de comandos (`eh3d-watch`) e uma aplicação para Wear OS que usa a mesma lógica. A lógica em Rust tem 109 testes que correm num computador; a CI compila a aplicação e abre-a num emulador de relógio. Por omissão, a linha de comandos trabalha com um simulador; ambas podem falar com o EH3D-SERVER por HTTPS, o que só foi experimentado com um servidor criado pelos testes. Nada foi experimentado num relógio real, com um EH3D-SERVER real nem numa máquina.

---

> **Estado de segurança:** não é um sistema de segurança e não substitui a paragem de emergência da máquina. Uma pausa enviada de um relógio depende da rede e do servidor, pode chegar tarde e é apenas um pedido para pausar um trabalho: a máquina pode continuar a mover-se até ao fim do furo ou do trajeto. A pausa está desativada de origem e pede confirmação. «Pausar tudo» apenas pausa trabalhos: não é uma paragem de emergência e não substitui o botão de paragem físico. Uma máquina em pausa pode manter o fuso a rodar ou os aquecedores ligados, algumas máquinas não podem ser pausadas e a ordem pode falhar ou chegar tarde. Está desativado de origem e pede sempre confirmação.

## 📋 Num relance

| | |
|---|---|
| Versão | `0.0.7` |
| Maturidade | Andaime |
| Testes | 109 |
| Tecnologias | Rust, Kotlin (aplicação Wear OS) |
| Em hardware real | Não: só contra um simulador |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura do repositório](#-estrutura-do-repositório) · [Projetos relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito em parte ou por verificar · 🔴 Por fazer ou sem funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Software | 🟡 | Biblioteca, linha de comandos e aplicação Wear OS, com simulador e ligação HTTPS ao servidor. |
| Testes | 🟡 | Passam 109 testes Rust (`cargo test`) com o simulador e um servidor de teste com certificado próprio; a aplicação tem os seus testes e a CI abre-a num emulador. |
| Utilização real | 🔴 | Nunca correu num relógio real, com um EH3D-SERVER real nem numa máquina. |
| Documentação | 🟡 | README em oito idiomas, âmbito, requisitos, estado, política de segurança e registo de alterações. |

## 🎯 Visão geral

Um programa propositadamente pequeno. De origem usa-se o simulador do servidor:

* Mostra o estado das máquinas da oficina, uma linha curta cada, como a frota do EH3D-SERVER o comunica (`eh3d-watch status`).
* Pede ao servidor que pause o trabalho de uma máquina (`eh3d-watch hold MÁQUINA --yes`). Está desativado de origem (`soft_hold_enabled = 0` nas definições), pede confirmação e nunca envia uma paragem nem uma paragem de emergência.
* «Pausar tudo»: pede ao servidor que pause o trabalho de todas as máquinas (`eh3d-watch stop-all --yes`). Está desativado de origem (`software_stop_enabled = 0`), pede sempre `--yes`, nunca cancela um trabalho nem pede uma paragem, não envia nada a uma máquina que não pode ser pausada e mostra como ficou cada máquina, primeiro as não confirmadas. **Não é uma paragem de emergência e não substitui o botão de paragem físico.**

De origem não se liga a nada. Com `transport = server` o relógio comunica diretamente com o EH3D-SERVER pela rede (ver Início rápido). Cada frase está em oito idiomas e cada valor ajustável está em `watch.default.cfg`. A aplicação Wear OS fala sempre com um servidor.

## 🧩 Papel no EH3D

O EH3D-WATCH é o ecrã de pulso da oficina EH3D, um companheiro muito mais pequeno das aplicações de telemóvel que fala com o EH3D-SERVER.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura do EH3D-WATCH: quem o usa, o que contém e de onde vêm as respostas" width="100%">
</p>

A linha de comandos consulta a lógica do relógio, à qual responde o simulador incorporado ou, se as definições o disserem, o EH3D-SERVER por HTTPS. A interface do servidor é seguida a partir do seu código e documentação e não foi experimentada contra um EH3D-SERVER em funcionamento. A imagem é desenhada a partir de `docs/architecture.json` e verificada contra o código. A aplicação Wear OS consulta a mesma lógica.

## 🚀 Início rápido

É preciso uma toolchain de Rust (a versão está em `rust-toolchain.toml`) e Python 3.10 ou posterior para as verificações do repositório. Tudo funciona contra o simulador; os dois últimos comandos são recusados porque a pausa e «pausar tudo» estão desativadas de origem.

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

**Com o servidor.** Um administrador regista o relógio como estação da aplicação `watch`. O ficheiro de definições (que só o utilizador deve poder ler) contém o endereço, a impressão digital do certificado e a chave da estação. `login` lê a palavra-passe da primeira linha da entrada padrão (fica visível ao escrever) e guarda apenas a sessão, que dura no máximo o tempo que o servidor permite. Com `server_mdns = on`, um servidor a que não é possível ligar é procurado na rede local e só é usado se apresentar o certificado fixado.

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

**Num relógio (Wear OS 3 ou posterior).** O fluxo de CI `EH3D Wear OS` deixa dois ficheiros: um APK de depuração, que se pode instalar para experimentar (`adb install EH3D-WATCH-wear-debug.apk`), e um APK de release sem assinatura, que é assinado antes de ser publicado. No relógio, escreva o endereço `https://` do servidor, a impressão digital do certificado (64 algarismos hexadecimais, ou o texto `eh3d-pin:`) e a chave de uma estação da aplicação `watch`; depois inicie sessão. Pausar um trabalho e «pausar tudo» estão desligados até os ativar em Opções, e cada ordem pede confirmação no ecrã. A configuração e a sessão são seladas com o armazém de chaves do relógio e a palavra-passe não é guardada.

Um trabalho que espera pelo operador é mostrado com aquilo que espera. A pergunta só se responde na máquina; a pausa desse trabalho pode ser pedida (se a pausa estiver ativada), e a pausa geral também a pede. A lista mostra ainda as máquinas da fila de trabalhos, as impressoras e os nós, avisa quando uma dessas listas não pôde ser lida e diz há quanto tempo foi lida. «Procurar o servidor» oferece apenas os endereços da rede local que comprovam a impressão digital ou o texto `eh3d-pin:` já escrito. Em Opções as máquinas podem ser relidas a cada 15, 30 ou 60 segundos enquanto a aplicação está à frente (desligado de início), e pode pedir-se ao relógio que use o seu próprio Wi-Fi (desligado de início). A partir do Android 17 a aplicação pede a autorização da rede local. Uma ordem cuja resposta não foi vista é assinalada no arranque seguinte. Nada disto foi experimentado num relógio real.

## 🧪 Testes

`cargo test --workspace` corre 109 testes num computador, com o simulador e um servidor de teste. A CI verifica o formato, o clippy com avisos como erros e os testes em Linux e Windows, os testes e o lint da aplicação Wear OS, um arranque da aplicação num emulador de relógio e as verificações do repositório e das imagens.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`, e cada versão tem a sua entrada no [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila a biblioteca e o programa `eh3d-watch` para um computador; a aplicação Wear OS (pasta `wear/`) usa a mesma versão e é compilada pela CI, que não tem nenhuma chave de assinatura.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-WATCH" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-WATCH/
├── src/
│   ├── cli.rs main.rs                           a linha de comandos
│   ├── watch.rs fleet.rs stop.rs                ecrã, pausa suave, pausar tudo e leitura da frota
│   ├── sim.rs server.rs transport.rs            simulador, ligação ao servidor e como é consultado
│   ├── config.rs lang.rs error.rs               definições, oito idiomas e códigos de erro
│   ├── app.rs pin.rs                            pedidos da aplicação do relógio e pin de emparelhamento
│   └── lib.rs                                   a raiz da biblioteca
├── docs/                                        âmbito, requisitos, estado, ideias e dados das imagens
├── wear/                                        a aplicação Wear OS e a sua porta para a lógica
├── tests/                                       testes da ligação e requisitos
├── tools/                                       verificação do repositório e ferramentas das imagens
├── images/                                      banner e as duas imagens
├── .github/                                     fluxos de CI, modelos de issues e pull requests
├── watch.default.cfg                            todos os valores ajustáveis, seguros de origem
├── eh3d.project.json                            manifesto: versão, papel e maturidade
├── Cargo.toml Cargo.lock rust-toolchain.toml    pacote Rust e toolchain fixada
├── AGENTS.md CHANGELOG.md                       regras para alterar e o que mudou
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, código de conduta e licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* A aplicação Wear OS nunca foi usada num relógio real: não estão verificados a escrita, a rede através do telemóvel ou do Wi-Fi do relógio nem os nomes terminados em `.local`. A ligação ao servidor só foi experimentada com um servidor de teste, nunca com um EH3D-SERVER real nem uma máquina. Um certificado fixado tem de se manter igual: um proxy que o renova com frequência corta a ligação, a menos que na aplicação se fixe a chave pública ou a autoridade com `eh3d-pin:`.

**A seguir**

* Experimentar a aplicação num relógio real com um servidor real (ver [Not yet](docs/NOT_YET.md)).

## 🌍 Idiomas

O README existe em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): o centro da família EH3D: executa os trabalhos nas máquinas
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL): a aplicação Android
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL): a aplicação para iPhone

## 📚 Documentação

* [Âmbito](docs/SCOPE.md)
* [Requisitos](docs/REQUIREMENTS.md)
* [Estado](docs/STATUS.md)
* [Ainda não](docs/NOT_YET.md)
* [Registo de alterações](CHANGELOG.md)
* [Política de segurança](SECURITY.md)
* [Regras para alterar o repositório](AGENTS.md)

## 🤝 Contribuir e comunidade

* Antes de um pull request execute `python -I tools/ci_validate.py` e `cargo test`: ambos têm de passar. Ver [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatos: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE).
