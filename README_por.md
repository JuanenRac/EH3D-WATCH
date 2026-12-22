<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### A aplicação de relógio dos programas EH3D: uma aplicação mínima que só funciona contra um simulador

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturidade: andaime">
</p>

---

**Verificação de honestidade - o que funciona hoje:** uma biblioteca Rust e um programa de linha de comandos (`eh3d-watch`) com 54 testes que correm num computador: mostra o estado das máquinas e pode pedir uma pausa suave de um trabalho, mas só contra um simulador do servidor. Nunca correu num relógio, contra um servidor real nem numa máquina, e ainda não existe aplicação para relógio.

---

> **Estado de segurança:** não é um sistema de segurança e não substitui a paragem de emergência da máquina. Uma pausa enviada de um relógio depende da rede e do servidor, pode chegar tarde e é apenas um pedido para pausar um trabalho: a máquina pode continuar a mover-se até ao fim do furo ou do trajeto. A pausa está desativada de origem e pede confirmação.

## 📋 Resumo rápido

| | |
|---|---|
| Versão | 0.0.1 (não publicada) |
| Maturidade | Andaime |
| Testes | 54 |
| Tecnologias | Rust |
| Em hardware real | Não: só contra um simulador |

## 🚦 Estado do projeto

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito em parte ou por verificar · 🔴 Por fazer ou sem funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Software | 🟡 | Biblioteca e linha de comandos contra um simulador; não há aplicação para relógio. |
| Testes | 🟡 | Passam 54 testes (`cargo test`) contra o simulador, com respostas danificadas e cada recusa do servidor. |
| Utilização real | 🔴 | Nunca correu num relógio, contra um servidor real nem numa máquina. |
| Documentação | 🟡 | README em oito idiomas, âmbito, requisitos, estado, política de segurança e registo de alterações. |

## 🎯 O que faz

Um programa propositadamente pequeno. Só se usa o simulador do servidor:

* Mostra o estado das máquinas da oficina, uma linha curta cada, como a frota do EH3D-SERVER o comunica (`eh3d-watch status`).
* Pede ao servidor que pause o trabalho de uma máquina (`eh3d-watch hold MÁQUINA --yes`). Está desativado de origem (`soft_hold_enabled = 0` nas definições), pede confirmação e nunca envia uma paragem nem uma paragem de emergência.

Não se liga a um servidor real nem a uma máquina real. Cada frase está em oito idiomas e cada valor ajustável está em `watch.default.cfg`.

## 🧩 Papel no EH3D

O EH3D-WATCH pretende ser o ecrã de pulso da oficina EH3D, um companheiro muito mais pequeno das aplicações de telemóvel, que comunica com o EH3D-SERVER.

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

## 🌍 Línguas

O README existe em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE).
