// =============================================================================
// EH3D-WATCH - Bridge.kt
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
package es.electrohobby3d.eh3d.watch

/**
 * The logic of EH3D-WATCH (the Rust library), as one function: a request in JSON, an answer in JSON. It decides everything that matters (what is sent to the server, the
 * pin of the certificate, how a machine ended); this application only shows it. It waits for the network, so it is never called from the thread of the screen.
 */
object Bridge {
    init { System.loadLibrary("eh3d_watch_wear") }

    external fun call(request: String): String
}
