<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_WATCH_BANNER.svg" alt="EH3D-WATCH banner" width="100%">
</p>

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### L'app per orologio dei programmi EH3D: un'app minima che parla con EH3D-SERVER o con il suo simulatore

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-80-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.2-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturità: impalcatura">
</p>

---

**Controllo di onestà - cosa funziona oggi:** una libreria Rust e un programma a riga di comando (`eh3d-watch`) con 80 test che girano su un computer: mostra lo stato delle macchine, può chiedere una sospensione morbida di un lavoro e può chiedere al server di mettere in pausa il lavoro di tutte le macchine («metti tutto in pausa»). Di serie funziona contro un simulatore; può anche parlare con EH3D-SERVER in HTTPS, cosa provata solo contro un server creato dai test. Non è mai stato eseguito su un orologio, contro un EH3D-SERVER reale né su una macchina, e non esiste ancora un'applicazione per orologio.

---

> **Stato di sicurezza:** non è un sistema di sicurezza e non sostituisce l'arresto di emergenza della macchina. Una sospensione inviata da un orologio dipende dalla rete e dal server, può arrivare in ritardo ed è solo una richiesta di mettere in pausa un lavoro: la macchina può continuare a muoversi fino alla fine del foro o del percorso. La sospensione è disattivata di serie e chiede una conferma. «Metti tutto in pausa» sospende solo i lavori: non è un arresto di emergenza e non sostituisce il pulsante di arresto fisico. Una macchina in pausa può avere il mandrino ancora in rotazione o i riscaldatori accesi, alcune macchine non si possono mettere in pausa e l'ordine può fallire o arrivare in ritardo. È disattivato di serie e chiede sempre una conferma.

## 📋 In breve

| | |
|---|---|
| Versione | `0.0.2` |
| Maturità | Impalcatura |
| Test | 80 |
| Tecnologie | Rust |
| Su hardware reale | No: solo contro un simulatore |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura del repository](#-struttura-del-repository) · [Progetti correlati](#-progetti-correlati)

## 🚦 Stato del progetto

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto in parte o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Software | 🟡 | Libreria e riga di comando con simulatore e collegamento HTTPS al server; nessuna applicazione per orologio. |
| Test | 🟡 | 80 test superati (`cargo test`) contro il simulatore e un server di prova con il proprio certificato, con risposte danneggiate e ogni rifiuto del server. |
| Uso reale | 🔴 | Mai eseguito su un orologio, contro un EH3D-SERVER reale né su una macchina. |
| Documentazione | 🟡 | README in otto lingue, ambito, requisiti, stato, politica di sicurezza e registro delle modifiche. |

## 🎯 Panoramica

Un programma volutamente piccolo. Di serie si usa il simulatore del server:

* Mostra lo stato delle macchine dell'officina, una breve riga ciascuna, come lo riporta la flotta di EH3D-SERVER (`eh3d-watch status`).
* Chiede al server di sospendere il lavoro di una macchina (`eh3d-watch hold MACCHINA --yes`). È disattivato di serie (`soft_hold_enabled = 0` nelle impostazioni), chiede una conferma e non invia mai un arresto né un arresto di emergenza.
* «Metti tutto in pausa»: chiede al server di mettere in pausa il lavoro di tutte le macchine (`eh3d-watch stop-all --yes`). È disattivato di serie (`software_stop_enabled = 0`), chiede sempre `--yes`, non annulla mai un lavoro né chiede un arresto, non invia nulla a una macchina che non si può mettere in pausa e mostra com'è finita ogni macchina, prima quelle non confermate. **Non è un arresto di emergenza e non sostituisce il pulsante di arresto fisico.**

Di serie non si collega a nulla. Con `transport = server` l'orologio parla direttamente con EH3D-SERVER in rete (vedi Avvio rapido). Ogni frase è in otto lingue e ogni valore regolabile è in `watch.default.cfg`.

## 🧩 Ruolo in EH3D

EH3D-WATCH vuole essere lo schermo da polso dell'officina EH3D, un compagno molto più piccolo delle app per telefono, che parla con EH3D-SERVER.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-WATCH: chi lo usa, cosa contiene e da dove arrivano le risposte" width="100%">
</p>

La riga di comando interroga la logica dell'orologio, alla quale risponde il simulatore integrato o, se le impostazioni lo dicono, EH3D-SERVER in HTTPS. L'interfaccia del server è seguita secondo il suo codice e la sua documentazione e non è stata provata contro un EH3D-SERVER in funzione. L'immagine è disegnata da `docs/architecture.json` e verificata sul codice.

## 🚀 Avvio rapido

Servono una toolchain Rust (la versione è in `rust-toolchain.toml`) e Python 3.10 o successivo per i controlli del repository. Tutto funziona contro il simulatore; gli ultimi due comandi vengono rifiutati perché la sospensione e «metti tutto in pausa» sono disattivati di serie.

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

**Con il server.** Un amministratore registra l'orologio come stazione dell'applicazione `watch`. Il file delle impostazioni (leggibile solo da te) contiene l'indirizzo, l'impronta del certificato e la chiave della stazione. `login` legge la password dalla prima riga dell'input standard (si vede mentre la si digita) e conserva solo la sessione, che dura al massimo il tempo consentito dal server. Con `server_mdns = on` un server a cui non ci si può collegare viene cercato nella rete locale e usato solo se mostra il certificato fissato.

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

## 🧪 Test

`cargo test` esegue 80 test su un computer, contro il simulatore e un server di prova. La CI controlla il formato, esegue clippy con gli avvisi come errori e i test su Linux e Windows, oltre ai controlli del repository e delle sue immagini.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Compilazione e rilascio

La versione è in `Cargo.toml` e in `eh3d.project.json`, e ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la libreria e il programma `eh3d-watch` per un computer; non esiste un'applicazione né un pacchetto per orologio.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-WATCH" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-WATCH/
├── src/
│   ├── cli.rs main.rs                           la riga di comando
│   ├── watch.rs fleet.rs stop.rs                schermo, sospensione morbida, pausa di tutto e flotta
│   ├── sim.rs server.rs transport.rs            simulatore, collegamento al server e come viene interrogato
│   ├── config.rs lang.rs error.rs               impostazioni, otto lingue e codici di errore
│   └── lib.rs                                   la radice della libreria
├── docs/                                        ambito, requisiti, stato, idee e dati delle immagini
├── tests/                                       test del registro dei requisiti
├── tools/                                       controllo del repository e strumenti delle immagini
├── images/                                      banner e le due immagini
├── .github/                                     workflow di CI, modelli di issue e pull request
├── watch.default.cfg                            tutti i valori regolabili, sicuri di serie
├── eh3d.project.json                            manifesto: versione, ruolo e maturità
├── Cargo.toml Cargo.lock rust-toolchain.toml    pacchetto Rust e toolchain fissata
├── AGENTS.md CHANGELOG.md                       regole per le modifiche e cosa è cambiato
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* Nessuna applicazione per orologio; il collegamento al server è stato provato solo contro un server di prova, mai contro un EH3D-SERVER reale o una macchina. Il certificato fissato deve restare lo stesso: un proxy che lo rinnova spesso interrompe il collegamento finché non si scrive la nuova impronta.

**Prossimi passi**

* Scegliere la piattaforma dell'orologio e poi provare il collegamento con un server reale (vedi [Non ancora](docs/NOT_YET.md)).

## 🌍 Lingue

Il README esiste in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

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
* [Regole per modificare il repository](AGENTS.md)

## 🤝 Contribuire e comunità

* Prima di una pull request esegui `python -I tools/ci_validate.py` e `cargo test`: entrambi devono riuscire. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Segnala una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE).
