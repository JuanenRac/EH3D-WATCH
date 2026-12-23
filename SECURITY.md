# Security policy

EH3D-WATCH is early code: a library and a command line that show the state of the machines and can ask for a soft hold of a job or a pause of every job (both off by default and confirmed; neither is an emergency stop). It has never run on a watch, against a real server or on a machine. It is not a safety system and does not replace the emergency stop of the machine.

With `transport = server` it talks only over HTTPS to a certificate pinned by its fingerprint, as a registered station. It never keeps a password. It keeps the token of the session in one file (owner only on Linux and macOS; on Windows in the folder of the user) and the key of the station in the settings file, which on Linux and macOS is refused when others can read it. A session of a station may, on the server, do more than the watch ever asks: anyone who copies both files can use them. Remove a lost device in the server (delete the station and close the session).

## Reporting a problem

Please report a vulnerability privately to **electrohobby3d@gmail.com**, with the steps that show it. Do not open a public issue for it. You will get an answer as soon as possible; this is a one-person project.

Only the latest version is supported.
