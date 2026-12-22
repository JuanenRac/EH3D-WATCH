<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### La app de reloj de los programas EH3D: una app mínima que funciona solo contra un simulador

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Madurez: andamiaje">
</p>

---

**Comprobación de honestidad - lo que funciona hoy:** una biblioteca Rust y un programa de línea de órdenes (`eh3d-watch`) con 54 pruebas que se ejecutan en un ordenador: muestra el estado de las máquinas y puede pedir una pausa suave de un trabajo, pero solo contra un simulador del servidor. Nunca se ha ejecutado en un reloj, contra un servidor real ni en una máquina, y todavía no hay ninguna aplicación para reloj.

---

> **Estado de seguridad:** no es un sistema de seguridad y no sustituye a la parada de emergencia de la máquina. Una pausa enviada desde un reloj depende de la red y del servidor, puede llegar tarde y es solo una petición de pausar un trabajo: la máquina puede seguir moviéndose hasta el final del agujero o del trayecto. La pausa está desactivada de serie y pide confirmación.

## 📋 De un vistazo

| | |
|---|---|
| Versión | 0.0.1 (sin publicar) |
| Madurez | Andamiaje |
| Pruebas | 54 |
| Pila tecnológica | Rust |
| En hardware real | No: solo contra un simulador |

## 🚦 Estado del proyecto

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Software | 🟡 | Biblioteca y línea de órdenes contra un simulador; no hay aplicación para reloj. |
| Pruebas | 🟡 | Pasan 54 pruebas (`cargo test`) contra el simulador, con respuestas dañadas y cada rechazo del servidor. |
| Uso real | 🔴 | Nunca se ha ejecutado en un reloj, contra un servidor real ni en una máquina. |
| Documentación | 🟡 | README en ocho idiomas, alcance, requisitos, estado, política de seguridad y registro de cambios. |

## 🎯 Qué hace

Un programa deliberadamente pequeño. Solo se usa el simulador del servidor:

* Muestra el estado de las máquinas del taller, una línea corta cada una, tal como lo informa la flota de EH3D-SERVER (`eh3d-watch status`).
* Pide al servidor que pause el trabajo de una máquina (`eh3d-watch hold MÁQUINA --yes`). Está desactivado de serie (`soft_hold_enabled = 0` en los ajustes), pide confirmación y nunca envía una parada ni una parada de emergencia.

No se conecta a un servidor real ni a una máquina real. Cada frase está en ocho idiomas y cada valor ajustable está en `watch.default.cfg`.

## 🧩 Papel en EH3D

EH3D-WATCH quiere ser la pantalla de muñeca del taller EH3D, un acompañante mucho más pequeño de las apps de móvil que habla con EH3D-SERVER.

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

## 🌍 Idiomas

El README existe en inglés, español, francés, italiano, alemán, chino, japonés y portugués europeo.

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE).
