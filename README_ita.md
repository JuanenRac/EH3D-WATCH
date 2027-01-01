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
  <img src="https://img.shields.io/badge/Tests-103-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.5-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturità: impalcatura">
</p>

---

**Verifica onesta - cosa funziona davvero oggi:** una libreria Rust, una riga di comando (`eh3d-watch`) e un'applicazione per Wear OS che usa la stessa logica. La logica in Rust ha 103 test eseguiti su un computer; la CI compila l'applicazione e la apre su un emulatore di orologio. Di serie la riga di comando lavora con un simulatore; entrambe possono parlare con EH3D-SERVER in HTTPS, provato solo con un server creato dai test. Nulla è stato provato su un orologio reale, con un EH3D-SERVER reale o su una macchina.

---

> **Stato di sicurezza:** non è un sistema di sicurezza e non sostituisce l'arresto di emergenza della macchina. Una sospensione inviata da un orologio dipende dalla rete e dal server, può arrivare in ritardo ed è solo una richiesta di mettere in pausa un lavoro: la macchina può continuare a muoversi fino alla fine del foro o del percorso. La sospensione è disattivata di serie e chiede una conferma. «Metti tutto in pausa» sospende solo i lavori: non è un arresto di emergenza e non sostituisce il pulsante di arresto fisico. Una macchina in pausa può avere il mandrino ancora in rotazione o i riscaldatori accesi, alcune macchine non si possono mettere in pausa e l'ordine può fallire o arrivare in ritardo. È disattivato di serie e chiede sempre una conferma.

## 📋 In breve

| | |
|---|---|
| Versione | `0.0.5` |
| Maturità | Impalcatura |
| Test | 103 |
| Tecnologie | Rust, Kotlin (applicazione Wear OS) |
| Su hardware reale | No: solo contro un simulatore |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura del repository](#-struttura-del-repository) · [Progetti correlati](#-progetti-correlati)

## 🚦 Stato del progetto

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto in parte o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Software | 🟡 | Libreria, riga di comando e applicazione Wear OS, con simulatore e collegamento HTTPS al server. |
| Test | 🟡 | 103 test Rust superati (`cargo test`) con il simulatore e un server di prova con un proprio certificato; l'applicazione ha i suoi test e la CI la apre su un emulatore. |
| Uso reale | 🔴 | Mai eseguito su un orologio reale, con un EH3D-SERVER reale o su una macchina. |
| Documentazione | 🟡 | README in otto lingue, ambito, requisiti, stato, politica di sicurezza e registro delle modifiche. |

## 🎯 Panoramica

Un programma volutamente piccolo. Di serie si usa il simulatore del server:

* Mostra lo stato delle macchine dell'officina, una breve riga ciascuna, come lo riporta la flotta di EH3D-SERVER (`eh3d-watch status`).
* Chiede al server di sospendere il lavoro di una macchina (`eh3d-watch hold MACCHINA --yes`). È disattivato di serie (`soft_hold_enabled = 0` nelle impostazioni), chiede una conferma e non invia mai un arresto né un arresto di emergenza.
* «Metti tutto in pausa»: chiede al server di mettere in pausa il lavoro di tutte le macchine (`eh3d-watch stop-all --yes`). È disattivato di serie (`software_stop_enabled = 0`), chiede sempre `--yes`, non annulla mai un lavoro né chiede un arresto, non invia nulla a una macchina che non si può mettere in pausa e mostra com'è finita ogni macchina, prima quelle non confermate. **Non è un arresto di emergenza e non sostituisce il pulsante di arresto fisico.**

Di serie non si collega a nulla. Con `transport = server` l'orologio parla direttamente con EH3D-SERVER in rete (vedi Avvio rapido). Ogni frase è in otto lingue e ogni valore regolabile è in `watch.default.cfg`. L'applicazione Wear OS parla sempre con un server.

## 🧩 Ruolo in EH3D

EH3D-WATCH è lo schermo da polso dell'officina EH3D, un compagno molto più piccolo delle app per telefono che parla con EH3D-SERVER.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-WATCH: chi lo usa, cosa contiene e da dove arrivano le risposte" width="100%">
</p>

La riga di comando interroga la logica dell'orologio, alla quale risponde il simulatore integrato o, se le impostazioni lo dicono, EH3D-SERVER in HTTPS. L'interfaccia del server è seguita secondo il suo codice e la sua documentazione e non è stata provata contro un EH3D-SERVER in funzione. L'immagine è disegnata da `docs/architecture.json` e verificata sul codice. L'applicazione Wear OS interroga la stessa logica.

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

**Su un orologio (Wear OS 3 o successivo).** Il flusso di CI `EH3D Wear OS` lascia due file: un APK di debug, installabile per una prova (`adb install EH3D-WATCH-wear-debug.apk`), e un APK di release senza firma, che viene firmato prima della pubblicazione. Sull'orologio scrivi l'indirizzo `https://` del server, l'impronta del suo certificato (64 cifre esadecimali o il testo `eh3d-pin:`) e la chiave di una stazione dell'applicazione `watch`; poi accedi. La pausa di un lavoro e la «pausa di tutto» restano disattivate finché non le attivi in Opzioni, e ogni ordine chiede conferma sullo schermo. La configurazione e la sessione sono sigillate con l'archivio chiavi dell'orologio e la password non viene conservata.

Un lavoro che attende l'operatore è mostrato con ciò che attende. Alla domanda si risponde solo alla macchina; la pausa di quel lavoro si può chiedere (se la sospensione è attiva), e anche «pausa di tutto» la chiede. L'elenco mostra anche le macchine della coda dei lavori, le stampanti e i nodi, avvisa quando uno di questi elenchi non si è potuto leggere e dice da quanto è stato letto. «Cerca il server» propone solo gli indirizzi della rete locale che dimostrano l'impronta o il testo `eh3d-pin:` già scritto. In Opzioni le macchine si possono rileggere ogni 15, 30 o 60 secondi mentre l'applicazione è in primo piano (all'inizio disattivato), e si può chiedere all'orologio di usare il proprio Wi-Fi (all'inizio disattivato). Da Android 17 l'applicazione chiede il permesso per la rete locale. Un comando di cui non si è vista la risposta viene segnalato all'avvio successivo. Nulla di questo è stato provato su un orologio reale.

## 🧪 Test

`cargo test --workspace` esegue 103 test su un computer, con il simulatore e un server di prova. La CI controlla il formato, clippy con gli avvisi come errori e i test su Linux e Windows, i test e il lint dell'applicazione Wear OS, un avvio dell'applicazione su un emulatore di orologio e i controlli del repository e delle sue immagini.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Compilazione e rilascio

La versione è in `Cargo.toml` e in `eh3d.project.json`, e ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la libreria e il programma `eh3d-watch` per un computer; l'applicazione Wear OS (cartella `wear/`) prende la stessa versione ed è compilata dalla CI, che non ha alcuna chiave di firma.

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
│   ├── app.rs pin.rs                            richieste dell'app dell'orologio e pin di abbinamento
│   └── lib.rs                                   la radice della libreria
├── docs/                                        ambito, requisiti, stato, idee e dati delle immagini
├── wear/                                        l'applicazione Wear OS e il suo accesso alla logica
├── tests/                                       test di collegamento e requisiti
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

* L'applicazione Wear OS non è mai stata usata su un orologio reale: non sono verificati la scrittura, la rete tramite il telefono o il Wi-Fi dell'orologio e i nomi in `.local`. Il collegamento al server è stato provato solo con un server di prova, mai con un EH3D-SERVER reale o una macchina. Un certificato fissato deve restare lo stesso: un proxy che lo rinnova spesso interrompe il collegamento, a meno che nell'applicazione si fissi la chiave pubblica o l'autorità con `eh3d-pin:`.

**Prossimi passi**

* Provare l'applicazione su un orologio reale con un server reale (vedi [Not yet](docs/NOT_YET.md)).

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
