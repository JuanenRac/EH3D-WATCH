<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### L'app per orologio dei programmi EH3D: un'app minima che funziona solo contro un simulatore

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturità: impalcatura">
</p>

---

**Controllo di onestà - cosa funziona oggi:** una libreria Rust e un programma a riga di comando (`eh3d-watch`) con 54 test che girano su un computer: mostra lo stato delle macchine e può chiedere una sospensione morbida di un lavoro, ma solo contro un simulatore del server. Non è mai stato eseguito su un orologio, contro un server reale né su una macchina, e non esiste ancora un'applicazione per orologio.

---

> **Stato di sicurezza:** non è un sistema di sicurezza e non sostituisce l'arresto di emergenza della macchina. Una sospensione inviata da un orologio dipende dalla rete e dal server, può arrivare in ritardo ed è solo una richiesta di mettere in pausa un lavoro: la macchina può continuare a muoversi fino alla fine del foro o del percorso. La sospensione è disattivata di serie e chiede una conferma.

## 📋 In breve

| | |
|---|---|
| Versione | 0.0.1 (non pubblicata) |
| Maturità | Impalcatura |
| Test | 54 |
| Tecnologie | Rust |
| Su hardware reale | No: solo contro un simulatore |

## 🚦 Stato del progetto

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto in parte o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Software | 🟡 | Libreria e riga di comando contro un simulatore; nessuna applicazione per orologio. |
| Test | 🟡 | 54 test superati (`cargo test`) contro il simulatore, con risposte danneggiate e ogni rifiuto del server. |
| Uso reale | 🔴 | Mai eseguito su un orologio, contro un server reale né su una macchina. |
| Documentazione | 🟡 | README in otto lingue, ambito, requisiti, stato, politica di sicurezza e registro delle modifiche. |

## 🎯 Cosa fa

Un programma volutamente piccolo. Si usa solo il simulatore del server:

* Mostra lo stato delle macchine dell'officina, una breve riga ciascuna, come lo riporta la flotta di EH3D-SERVER (`eh3d-watch status`).
* Chiede al server di sospendere il lavoro di una macchina (`eh3d-watch hold MACCHINA --yes`). È disattivato di serie (`soft_hold_enabled = 0` nelle impostazioni), chiede una conferma e non invia mai un arresto né un arresto di emergenza.

Non si collega né a un server reale né a una macchina reale. Ogni frase è in otto lingue e ogni valore regolabile è in `watch.default.cfg`.

## 🧩 Ruolo in EH3D

EH3D-WATCH vuole essere lo schermo da polso dell'officina EH3D, un compagno molto più piccolo delle app per telefono, che parla con EH3D-SERVER.

## 🔗 Progetti correlati

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): il centro della famiglia EH3D: esegue i lavori sulle macchine
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL): l'app Android
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL): l'app iPhone

## 📚 Documentazione

* [Ambito](docs/SCOPE.md)
* [Requisiti](docs/REQUIREMENTS.md)
* [Stato](docs/STATUS.md)
* [Non ancora](docs/NOT_YET.md)
* [Registro delle modifiche](CHANGELOG.md)
* [Politica di sicurezza](SECURITY.md)

## 🌍 Lingue

Il README esiste in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE).
