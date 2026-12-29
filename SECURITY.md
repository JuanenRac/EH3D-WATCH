# Security policy

EH3D-WATCH is early code: a library and a command line that show the state of the machines and can ask for a soft hold of a job or a pause of every job (both off by default and confirmed; neither is an emergency stop). It has never run on a real watch, against a real server or on a machine. It is not a safety system and does not replace the emergency stop of the machine.

The search of the set-up of the Wear OS application sends a multicast question on the local network and makes TLS handshakes with the answers; it offers only the addresses that prove the pin written and sends nothing else to them.

With `transport = server` it talks only over HTTPS to a certificate pinned by its fingerprint, as a registered station. It never keeps a password. It keeps the token of the session in one file (owner only on Linux and macOS; on Windows in the folder of the user) and the key of the station in the settings file, which on Linux and macOS is refused when others can read it. A session of a station may, on the server, do more than the watch ever asks: anyone who copies both files can use them. Remove a lost device in the server (delete the station and close the session).

The Wear OS application seals the address, the fingerprint, the key of the station and the session with a key of the keystore of the watch, does not keep the password, has the backups of the system off and covers no button with another app's window. Its release APK is built without a signature and is signed by the maintainer.

## Reporting a problem

Please report a vulnerability privately to **electrohobby3d@gmail.com**, with the steps that show it. Do not open a public issue for it. You will get an answer as soon as possible; this is a one-person project.

Only the latest version is supported.
