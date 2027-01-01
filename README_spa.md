<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_WATCH_BANNER.svg" alt="EH3D-WATCH banner" width="100%">
</p>

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### La app de reloj de los programas EH3D: una app mínima que habla con EH3D-SERVER o con su simulador

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-105-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.6-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Madurez: andamiaje">
</p>

---

**Comprobación honesta - lo que funciona hoy de verdad:** una biblioteca Rust, una línea de órdenes (`eh3d-watch`) y una aplicación para Wear OS que usa la misma lógica. La lógica en Rust tiene 105 pruebas que se ejecutan en un ordenador; la CI compila la aplicación y la abre en un emulador de reloj. De serie, la línea de órdenes trabaja contra un simulador; ambas pueden hablar con EH3D-SERVER por HTTPS, algo probado solo contra un servidor creado por las pruebas. No se ha probado nada en un reloj real, contra un EH3D-SERVER real ni en una máquina.

---

> **Estado de seguridad:** no es un sistema de seguridad y no sustituye a la parada de emergencia de la máquina. Una pausa enviada desde un reloj depende de la red y del servidor, puede llegar tarde y es solo una petición de pausar un trabajo: la máquina puede seguir moviéndose hasta el final del agujero o del trayecto. La pausa está desactivada de serie y pide confirmación. «Pausar todo» solo pausa trabajos: no es una parada de emergencia y no sustituye al pulsador físico. Una máquina en pausa puede seguir con el husillo girando o los calentadores encendidos, algunas máquinas no se pueden pausar y la orden puede fallar o llegar tarde. Está desactivado de serie y siempre pide confirmación.

## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.0.6` |
| Madurez | Andamiaje |
| Pruebas | 105 |
| Pila tecnológica | Rust, Kotlin (aplicación Wear OS) |
| En hardware real | No: solo contra un simulador |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura del repositorio](#-estructura-del-repositorio) · [Proyectos relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Software | 🟡 | Biblioteca, línea de órdenes y aplicación Wear OS, con simulador y enlace HTTPS con el servidor. |
| Pruebas | 🟡 | Pasan 105 pruebas de Rust (`cargo test`) contra el simulador y un servidor de prueba con su propio certificado; la aplicación tiene sus pruebas y la CI la abre en un emulador. |
| Uso real | 🔴 | Nunca se ha usado en un reloj real, contra un EH3D-SERVER real ni en una máquina. |
| Documentación | 🟡 | README en ocho idiomas, alcance, requisitos, estado, política de seguridad y registro de cambios. |

## 🎯 Resumen

Un programa deliberadamente pequeño. El simulador del servidor es lo que viene de serie:

* Muestra el estado de las máquinas del taller, una línea corta cada una, tal como lo informa la flota de EH3D-SERVER (`eh3d-watch status`).
* Pide al servidor que pause el trabajo de una máquina (`eh3d-watch hold MÁQUINA --yes`). Está desactivado de serie (`soft_hold_enabled = 0` en los ajustes), pide confirmación y nunca envía una parada ni una parada de emergencia.
* «Pausar todo»: pide al servidor que pause el trabajo de todas las máquinas (`eh3d-watch stop-all --yes`). Está desactivado de serie (`software_stop_enabled = 0`), siempre pide `--yes`, nunca cancela un trabajo ni pide una parada, no envía nada a una máquina que no se puede pausar y muestra cómo ha quedado cada máquina, primero las que no están confirmadas. **No es una parada de emergencia y no sustituye al pulsador físico.**

De serie no se conecta a nada. Con `transport = server` el reloj habla directamente con EH3D-SERVER por la red (ver Inicio rápido). Cada frase está en ocho idiomas y cada valor ajustable está en `watch.default.cfg`. La aplicación Wear OS habla siempre con un servidor.

## 🧩 Papel en EH3D

EH3D-WATCH es la pantalla de muñeca del taller EH3D, un compañero mucho más pequeño de las apps del móvil que habla con EH3D-SERVER.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-WATCH: quién lo usa, qué contiene y de dónde vienen las respuestas" width="100%">
</p>

La línea de órdenes pregunta a la lógica del reloj, a la que responde el simulador incorporado o, si los ajustes lo dicen, EH3D-SERVER por HTTPS. La interfaz del servidor se sigue a partir de su código y documentación y no se ha probado contra un EH3D-SERVER en marcha. La imagen se dibuja a partir de `docs/architecture.json` y se comprueba contra el código. La aplicación Wear OS pregunta a la misma lógica.

## 🚀 Inicio rápido

Hace falta una toolchain de Rust (la versión está en `rust-toolchain.toml`) y Python 3.10 o posterior para las comprobaciones del repositorio. Todo funciona contra el simulador; las dos últimas órdenes se rechazan porque la pausa y «pausar todo» están desactivadas de serie.

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

**Con el servidor.** Un administrador registra el reloj como una estación de la aplicación `watch`. El fichero de ajustes (que solo tú puedas leer) contiene la dirección, la huella del certificado y la clave de la estación. `login` lee la contraseña de la primera línea de la entrada estándar (se ve al teclearla) y solo guarda la sesión, que termina como mucho en el tiempo que permite el servidor. Con `server_mdns = on`, un servidor al que no se puede conectar se busca en la red local y solo se usa si muestra el certificado fijado.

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

**En un reloj (Wear OS 3 o posterior).** El flujo de CI `EH3D Wear OS` deja dos archivos: un APK de depuración, que se puede instalar para probar (`adb install EH3D-WATCH-wear-debug.apk`), y un APK de release sin firmar, que se firma antes de publicarlo. En el reloj, escribe la dirección `https://` del servidor, la huella de su certificado (64 dígitos hexadecimales, o el texto `eh3d-pin:`) y la clave de una estación de la aplicación `watch`; después inicia sesión. Pausar un trabajo y «pausar todo» están desactivados hasta que los actives en Opciones, y cada orden pide confirmación en la pantalla. La configuración y la sesión se sellan con el almacén de claves del reloj y la contraseña no se guarda.

Un trabajo que espera al operario se muestra con lo que espera. La pregunta solo se responde en la máquina; la pausa de ese trabajo sí se puede pedir (si la pausa está activada), y «pausar todo» también la pide. La lista muestra además las máquinas de la cola de trabajos, las impresoras y los nodos, avisa si una de esas listas no se pudo leer y dice hace cuánto se leyó. «Buscar el servidor» ofrece solo las direcciones de la red local que demuestran la huella o el texto `eh3d-pin:` ya escrito. En Opciones se puede volver a mirar las máquinas cada 15, 30 o 60 segundos mientras la aplicación está delante (desactivado de serie) y se puede pedir que el reloj use su propio Wi-Fi (desactivado de serie). Desde Android 17 la aplicación pide el permiso de red local. Una orden cuya respuesta no se vio se avisa al volver a abrir. Nada de esto se ha probado en un reloj real.

## 🧪 Pruebas

`cargo test --workspace` ejecuta 105 pruebas en un ordenador, contra el simulador y un servidor de prueba. La CI ejecuta la comprobación de formato, clippy con los avisos como errores y las pruebas en Linux y Windows, las pruebas y el lint de la aplicación Wear OS, un arranque de la aplicación en un emulador de reloj y las comprobaciones del repositorio y de sus imágenes.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Compilación y publicación

La versión está en `Cargo.toml` y en `eh3d.project.json`, y cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la biblioteca y el programa `eh3d-watch` para un ordenador; la aplicación Wear OS (carpeta `wear/`) toma la misma versión y la compila la CI, que no tiene ninguna clave de firma.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-WATCH" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-WATCH/
├── src/
│   ├── cli.rs main.rs                           la línea de órdenes
│   ├── watch.rs fleet.rs stop.rs                pantalla, pausa suave, pausar todo y lectura de la flota
│   ├── sim.rs server.rs transport.rs            simulador, enlace con el servidor y cómo se le pregunta
│   ├── config.rs lang.rs error.rs               ajustes, ocho idiomas y códigos de error
│   ├── app.rs pin.rs                            peticiones de la aplicación del reloj y la huella de emparejamiento
│   └── lib.rs                                   la raíz de la biblioteca
├── docs/                                        alcance, requisitos, estado, ideas y datos de las imágenes
├── wear/                                        la aplicación Wear OS y su puerta a la lógica
├── tests/                                       pruebas del enlace y los requisitos
├── tools/                                       comprobación del repositorio y herramientas de imágenes
├── images/                                      banner y las dos imágenes
├── .github/                                     flujos de CI y plantillas de issues y pull requests
├── watch.default.cfg                            todos los valores ajustables, seguros de serie
├── eh3d.project.json                            manifiesto: versión, rol y madurez
├── Cargo.toml Cargo.lock rust-toolchain.toml    paquete de Rust y toolchain fijada
├── AGENTS.md CHANGELOG.md                       reglas para cambiar y qué ha cambiado
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, código de conducta y licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* La aplicación Wear OS nunca se ha usado en un reloj real: no se ha comprobado cómo se escribe en él, la red a través del móvil o del Wi-Fi del reloj ni los nombres terminados en `.local`. El enlace con el servidor se probó solo contra un servidor de prueba, nunca contra un EH3D-SERVER real ni una máquina. Un certificado fijado tiene que seguir siendo el mismo: un proxy que lo renueva a menudo rompe el enlace, salvo que en la aplicación se fije la clave pública o la autoridad con `eh3d-pin:`.

**Siguiente**

* Probar la aplicación en un reloj real contra un servidor real (ver [Not yet](docs/NOT_YET.md)).

## 🌍 Idiomas

El README existe en inglés, español, francés, italiano, alemán, chino, japonés y portugués europeo.

## 🔗 Proyectos relacionados

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): el centro de la familia EH3D: ejecuta los trabajos en las máquinas
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL): la app Android
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL): la app de iPhone

## 📚 Documentación

* [Alcance](docs/SCOPE.md)
* [Requisitos](docs/REQUIREMENTS.md)
* [Estado](docs/STATUS.md)
* [Pendiente](docs/NOT_YET.md)
* [Registro de cambios](CHANGELOG.md)
* [Política de seguridad](SECURITY.md)
* [Reglas para cambiar el repositorio](AGENTS.md)

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecuta `python -I tools/ci_validate.py` y `cargo test`: ambos deben pasar. Ver [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* Informa de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE).
