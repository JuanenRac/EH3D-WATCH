// =============================================================================
// EH3D-WATCH - wear/bridge/src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one function the Wear OS application calls (`Bridge.call`): it gives the text of a request to `eh3d_watch::app::handle` and returns its answer. Everything that decides
//! anything is there, where it is tested on a computer.

use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;

/// The answer when the request cannot even be read or the logic failed in a way nobody foresaw: the session is left as it is.
/// It has no sentence: the application says it in the language of the watch.
const BROKEN: &str =
    r#"{"ok":false,"error":{"kind":"other","code":"EH3D-WATCH-020","message":""}}"#;

/// `es.electrohobby3d.eh3d.watch.Bridge.call(String): String`. A null is returned only when the machine of Java cannot make a string.
// the name the Java side looks for has to be kept as it is, which the compiler counts as unsafe code
#[allow(unsafe_code)]
#[no_mangle]
pub extern "system" fn Java_es_electrohobby3d_eh3d_watch_Bridge_call(
    mut env: JNIEnv,
    _class: JClass,
    request: JString,
) -> jstring {
    let answer = match env.get_string(&request) {
        Ok(text) => {
            let text: String = text.into();
            // a panic must not cross into Java
            std::panic::catch_unwind(|| eh3d_watch::app::handle(&text))
                .unwrap_or_else(|_| BROKEN.to_string())
        }
        Err(_) => BROKEN.to_string(),
    };
    env.new_string(answer)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
