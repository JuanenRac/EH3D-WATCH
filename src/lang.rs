// =============================================================================
// EH3D-WATCH - src/lang.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every sentence of the screen in the eight languages of the suite: English, Spanish, German, French, Italian, Japanese, Chinese and European Portuguese. A sentence without its
//! eight texts does not compile, and a test checks that none is empty or left in English.

/// The languages, in the order of the texts of each sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// English.
    En,
    /// Spanish.
    Es,
    /// German.
    De,
    /// French.
    Fr,
    /// Italian.
    It,
    /// Japanese.
    Ja,
    /// Chinese.
    Zh,
    /// European Portuguese.
    Pt,
}

impl Lang {
    /// The eight languages.
    pub const ALL: [Lang; 8] = [
        Lang::En,
        Lang::Es,
        Lang::De,
        Lang::Fr,
        Lang::It,
        Lang::Ja,
        Lang::Zh,
        Lang::Pt,
    ];

    /// The code of the language (`en`, `es`, `de`, `fr`, `it`, `ja`, `zh`, `pt`).
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::It => "it",
            Lang::Ja => "ja",
            Lang::Zh => "zh",
            Lang::Pt => "pt",
        }
    }

    /// The language with this code (a region after `-` or `_` is ignored).
    pub fn from_code(code: &str) -> Option<Lang> {
        let base = code
            .split(['-', '_'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| l.code() == base)
    }

    fn index(self) -> usize {
        Lang::ALL.iter().position(|l| *l == self).unwrap_or(0)
    }
}

/// The sentences of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    /// Says the answers are not from a real server.
    Simulator,
    /// No machine in the answer.
    NoMachines,
    /// A machine with nothing running.
    StateIdle,
    /// A machine with a job running.
    StateBusy,
    /// A machine that waits for the operator.
    StateWaiting,
    /// A state this version does not know.
    StateOther,
    /// A job that is held.
    Held,
    /// More machines than the screen shows (a number goes before it).
    More,
    /// The server was asked to hold the job.
    HoldAsked,
    /// There is no job to hold.
    HoldNothing,
    /// The job is held already.
    HoldAlready,
    /// The hold is switched off in the settings.
    HoldDisabled,
    /// The hold needs a confirmation.
    HoldNotConfirmed,
    /// No link to the server.
    ErrorLink,
    /// The server refused the request.
    ErrorRefused,
    /// The answer of the server cannot be read.
    ErrorUnreadable,
    /// The machine is not in the answer.
    ErrorUnknownMachine,
    /// The software stop was asked and the server answered.
    StopSent,
    /// Some machine of a stop is not confirmed.
    StopCheck,
    /// A stop has no report: it may not have arrived.
    StopUnsure,
    /// The software stop is switched off in the settings.
    StopDisabled,
    /// The software stop needs a confirmation.
    StopNotConfirmed,
    /// Outcome of a stop: the machine stands.
    OutStopped,
    /// Outcome of a stop: there was no job.
    OutIdle,
    /// Outcome of a stop: asked and not confirmed.
    OutAsked,
    /// Outcome of a stop: the order did not arrive.
    OutNotReached,
    /// Outcome of a stop: the server cannot stop it.
    OutRefused,
    /// Outcome of a stop: it failed in the server.
    OutFailed,
    /// Outcome of a stop: no answer in time.
    OutNoAnswer,
    /// Outcome of a stop: a word this version does not know.
    OutUnknown,
}

impl Msg {
    /// Every sentence.
    pub const ALL: [Msg; 30] = [
        Msg::Simulator,
        Msg::NoMachines,
        Msg::StateIdle,
        Msg::StateBusy,
        Msg::StateWaiting,
        Msg::StateOther,
        Msg::Held,
        Msg::More,
        Msg::HoldAsked,
        Msg::HoldNothing,
        Msg::HoldAlready,
        Msg::HoldDisabled,
        Msg::HoldNotConfirmed,
        Msg::ErrorLink,
        Msg::ErrorRefused,
        Msg::ErrorUnreadable,
        Msg::ErrorUnknownMachine,
        Msg::StopSent,
        Msg::StopCheck,
        Msg::StopUnsure,
        Msg::StopDisabled,
        Msg::StopNotConfirmed,
        Msg::OutStopped,
        Msg::OutIdle,
        Msg::OutAsked,
        Msg::OutNotReached,
        Msg::OutRefused,
        Msg::OutFailed,
        Msg::OutNoAnswer,
        Msg::OutUnknown,
    ];

    /// The eight texts, in the order of [`Lang::ALL`].
    fn texts(self) -> [&'static str; 8] {
        match self {
            Msg::Simulator => [
                "SIMULATOR - not a real server",
                "SIMULADOR - no es un servidor real",
                "SIMULATOR - kein echter Server",
                "SIMULATEUR - pas un vrai serveur",
                "SIMULATORE - non un vero server",
                "シミュレーター - 実際のサーバーではありません",
                "模拟器 - 不是真实的服务器",
                "SIMULADOR - não é um servidor real",
            ],
            Msg::NoMachines => [
                "No machines",
                "Sin máquinas",
                "Keine Maschinen",
                "Aucune machine",
                "Nessuna macchina",
                "機械はありません",
                "没有机器",
                "Sem máquinas",
            ],
            Msg::StateIdle => [
                "idle",
                "libre",
                "frei",
                "libre",
                "libera",
                "待機中",
                "空闲",
                "livre",
            ],
            Msg::StateBusy => [
                "busy",
                "trabajando",
                "arbeitet",
                "en cours",
                "al lavoro",
                "稼働中",
                "运行中",
                "a trabalhar",
            ],
            Msg::StateWaiting => [
                "waits for you",
                "te espera",
                "wartet auf Sie",
                "vous attend",
                "ti aspetta",
                "操作待ち",
                "等待操作",
                "espera por si",
            ],
            Msg::StateOther => [
                "unknown state",
                "estado desconocido",
                "unbekannter Zustand",
                "état inconnu",
                "stato sconosciuto",
                "不明な状態",
                "未知状态",
                "estado desconhecido",
            ],
            Msg::Held => [
                "held",
                "en pausa",
                "angehalten",
                "suspendu",
                "sospeso",
                "一時停止",
                "已暂停",
                "em pausa",
            ],
            Msg::More => [
                "more not shown",
                "más sin mostrar",
                "weitere nicht gezeigt",
                "autres non affichées",
                "altre non mostrate",
                "件は非表示",
                "台未显示",
                "outras não mostradas",
            ],
            Msg::HoldAsked => [
                "Hold asked. The machine may keep moving until the end of the hole or path. This is not an emergency stop.",
                "Pausa pedida. La máquina puede seguir moviéndose hasta el final del agujero o del trayecto. No es una parada de emergencia.",
                "Halt angefragt. Die Maschine kann sich bis zum Ende der Bohrung oder des Wegs weiterbewegen. Das ist kein Nothalt.",
                "Suspension demandée. La machine peut continuer à bouger jusqu'à la fin du trou ou du trajet. Ce n'est pas un arrêt d'urgence.",
                "Sospensione richiesta. La macchina può continuare a muoversi fino alla fine del foro o del percorso. Non è un arresto di emergenza.",
                "一時停止を依頼しました。穴または経路の終わりまで機械は動き続けることがあります。非常停止ではありません。",
                "已请求暂停。机器可能会继续运动，直到当前孔或路径结束。这不是紧急停止。",
                "Pausa pedida. A máquina pode continuar a mover-se até ao fim do furo ou do trajeto. Não é uma paragem de emergência.",
            ],
            Msg::HoldNothing => [
                "Nothing to hold on that machine.",
                "No hay nada que pausar en esa máquina.",
                "Auf dieser Maschine gibt es nichts anzuhalten.",
                "Rien à suspendre sur cette machine.",
                "Niente da sospendere su quella macchina.",
                "その機械には一時停止するものがありません。",
                "该机器上没有可暂停的任务。",
                "Nada para pausar nessa máquina.",
            ],
            Msg::HoldAlready => [
                "The job is already held.",
                "El trabajo ya está en pausa.",
                "Der Auftrag ist bereits angehalten.",
                "Le travail est déjà suspendu.",
                "Il lavoro è già sospeso.",
                "ジョブはすでに一時停止中です。",
                "该任务已处于暂停状态。",
                "O trabalho já está em pausa.",
            ],
            Msg::HoldDisabled => [
                "The soft hold is off in the settings.",
                "La pausa suave está desactivada en los ajustes.",
                "Der sanfte Halt ist in den Einstellungen ausgeschaltet.",
                "La suspension douce est désactivée dans les réglages.",
                "La sospensione morbida è disattivata nelle impostazioni.",
                "ソフト一時停止は設定で無効になっています。",
                "设置中已关闭软暂停。",
                "A pausa suave está desativada nas definições.",
            ],
            Msg::HoldNotConfirmed => [
                "Confirm the hold with --yes.",
                "Confirma la pausa con --yes.",
                "Bestätigen Sie den Halt mit --yes.",
                "Confirmez la suspension avec --yes.",
                "Conferma la sospensione con --yes.",
                "--yes で一時停止を確認してください。",
                "请用 --yes 确认暂停。",
                "Confirme a pausa com --yes.",
            ],
            Msg::ErrorLink => [
                "No link to the server.",
                "Sin enlace con el servidor.",
                "Keine Verbindung zum Server.",
                "Pas de liaison avec le serveur.",
                "Nessun collegamento con il server.",
                "サーバーに接続できません。",
                "无法连接到服务器。",
                "Sem ligação ao servidor.",
            ],
            Msg::ErrorRefused => [
                "The server refused it.",
                "El servidor lo rechazó.",
                "Der Server hat es abgelehnt.",
                "Le serveur l'a refusé.",
                "Il server l'ha rifiutato.",
                "サーバーに拒否されました。",
                "服务器拒绝了请求。",
                "O servidor recusou.",
            ],
            Msg::ErrorUnreadable => [
                "The answer of the server cannot be read.",
                "No se puede leer la respuesta del servidor.",
                "Die Antwort des Servers ist nicht lesbar.",
                "La réponse du serveur est illisible.",
                "La risposta del server non è leggibile.",
                "サーバーの応答を読み取れません。",
                "无法读取服务器的响应。",
                "Não é possível ler a resposta do servidor.",
            ],
            Msg::ErrorUnknownMachine => [
                "No such machine.",
                "No existe esa máquina.",
                "Diese Maschine gibt es nicht.",
                "Cette machine n'existe pas.",
                "Questa macchina non esiste.",
                "そのような機械はありません。",
                "没有这台机器。",
                "Essa máquina não existe.",
            ],
            Msg::StopSent => [
                "Stop asked by software. This is not an emergency stop.",
                "Parada pedida por software. No es una parada de emergencia.",
                "Stopp per Software angefragt. Das ist kein Nothalt.",
                "Arrêt demandé par logiciel. Ce n'est pas un arrêt d'urgence.",
                "Arresto richiesto via software. Non è un arresto di emergenza.",
                "ソフトウェアで停止を依頼しました。非常停止ではありません。",
                "已通过软件请求停止。这不是紧急停止。",
                "Paragem pedida por software. Não é uma paragem de emergência.",
            ],
            Msg::StopCheck => [
                "Not every machine is confirmed. Look at them and use their stop buttons.",
                "No todas las máquinas están confirmadas. Míralas y usa sus botones de parada.",
                "Nicht alle Maschinen sind bestätigt. Sehen Sie nach und nutzen Sie ihre Stopptasten.",
                "Toutes les machines ne sont pas confirmées. Allez les voir et utilisez leurs boutons d'arrêt.",
                "Non tutte le macchine sono confermate. Controllale e usa i loro pulsanti di arresto.",
                "停止を確認できない機械があります。現物を確認し、停止ボタンを使ってください。",
                "并非所有机器都已确认停止。请查看机器并使用其停止按钮。",
                "Nem todas as máquinas estão confirmadas. Verifique-as e use os botões de paragem.",
            ],
            Msg::StopUnsure => [
                "The stop may not have arrived. Use the stop button of each machine.",
                "Puede que la parada no haya llegado. Usa el botón de parada de cada máquina.",
                "Der Stopp ist vielleicht nicht angekommen. Nutzen Sie die Stopptaste jeder Maschine.",
                "L'arrêt n'est peut-être pas arrivé. Utilisez le bouton d'arrêt de chaque machine.",
                "L'arresto potrebbe non essere arrivato. Usa il pulsante di arresto di ogni macchina.",
                "停止の指示が届いていない可能性があります。各機械の停止ボタンを使ってください。",
                "停止指令可能未送达。请使用每台机器的停止按钮。",
                "A paragem pode não ter chegado. Use o botão de paragem de cada máquina.",
            ],
            Msg::StopDisabled => [
                "The software stop is off in the settings.",
                "La parada por software está desactivada en los ajustes.",
                "Der Software-Stopp ist in den Einstellungen ausgeschaltet.",
                "L'arrêt logiciel est désactivé dans les réglages.",
                "L'arresto software è disattivato nelle impostazioni.",
                "ソフトウェア停止は設定で無効になっています。",
                "设置中已关闭软件停止。",
                "A paragem por software está desativada nas definições.",
            ],
            Msg::StopNotConfirmed => [
                "Confirm with --yes to stop EVERY machine by software. This is not an emergency stop; a machine may stay locked until an administrator releases it.",
                "Confirma con --yes para parar TODAS las máquinas por software. No es una parada de emergencia; una máquina puede quedar bloqueada hasta que un administrador la libere.",
                "Bestätigen Sie mit --yes, um ALLE Maschinen per Software zu stoppen. Das ist kein Nothalt; eine Maschine kann gesperrt bleiben, bis ein Administrator sie freigibt.",
                "Confirmez avec --yes pour arrêter TOUTES les machines par logiciel. Ce n'est pas un arrêt d'urgence ; une machine peut rester verrouillée jusqu'à ce qu'un administrateur la libère.",
                "Conferma con --yes per fermare TUTTE le macchine via software. Non è un arresto di emergenza; una macchina può restare bloccata finché un amministratore non la sblocca.",
                "すべての機械をソフトウェアで停止するには --yes で確認してください。非常停止ではありません。管理者が解除するまで機械がロックされることがあります。",
                "请用 --yes 确认通过软件停止所有机器。这不是紧急停止；机器可能保持锁定，直到管理员解除。",
                "Confirme com --yes para parar TODAS as máquinas por software. Não é uma paragem de emergência; uma máquina pode ficar bloqueada até um administrador a libertar.",
            ],
            Msg::OutStopped => [
                "stopped",
                "parada",
                "gestoppt",
                "arrêtée",
                "ferma",
                "停止",
                "已停止",
                "parada",
            ],
            Msg::OutIdle => [
                "no job",
                "sin trabajo",
                "kein Auftrag",
                "sans travail",
                "senza lavoro",
                "ジョブなし",
                "无任务",
                "sem trabalho",
            ],
            Msg::OutAsked => [
                "unconfirmed",
                "sin confirmar",
                "unbestätigt",
                "non confirmé",
                "non confermato",
                "未確認",
                "未确认",
                "por confirmar",
            ],
            Msg::OutNotReached => [
                "not reached",
                "no llegó",
                "nicht erreicht",
                "injoignable",
                "non raggiunta",
                "未到達",
                "无法送达",
                "não alcançada",
            ],
            Msg::OutRefused => [
                "cannot stop",
                "no se puede",
                "nicht stoppbar",
                "non arrêtable",
                "non fermabile",
                "停止不可",
                "无法停止",
                "não dá parar",
            ],
            Msg::OutFailed => [
                "failed",
                "falló",
                "Fehler",
                "échec",
                "errore",
                "失敗",
                "失败",
                "falhou",
            ],
            Msg::OutNoAnswer => [
                "no answer",
                "sin respuesta",
                "keine Antwort",
                "sans réponse",
                "nessuna risposta",
                "応答なし",
                "无响应",
                "sem resposta",
            ],
            Msg::OutUnknown => [
                "unknown",
                "desconocido",
                "unbekannt",
                "inconnu",
                "sconosciuto",
                "不明",
                "未知",
                "desconhecido",
            ],
        }
    }

    /// The text of the sentence in a language.
    pub fn text(self, lang: Lang) -> &'static str {
        self.texts()[lang.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sentence_has_a_text_in_each_of_the_eight_languages() {
        for msg in Msg::ALL {
            let english = msg.text(Lang::En);
            assert!(!english.is_empty(), "{msg:?}");
            for lang in Lang::ALL {
                let text = msg.text(lang);
                assert!(!text.trim().is_empty(), "{msg:?} in {lang:?}");
                if lang != Lang::En {
                    assert_ne!(text, english, "{msg:?} is left in English in {lang:?}");
                }
            }
        }
    }

    #[test]
    fn the_sentences_of_the_list_are_all_different() {
        for (i, a) in Msg::ALL.iter().enumerate() {
            for b in &Msg::ALL[i + 1..] {
                assert_ne!(a, b);
                assert_ne!(a.text(Lang::En), b.text(Lang::En));
            }
        }
    }

    #[test]
    fn the_codes_find_their_language_and_a_region_is_ignored() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_code("PT-pt"), Some(Lang::Pt));
        assert_eq!(Lang::from_code("zh_CN"), Some(Lang::Zh));
        assert_eq!(Lang::from_code("xx"), None);
        assert_eq!(Lang::from_code(""), None);
    }

    #[test]
    fn the_hold_sentence_always_says_it_is_not_an_emergency_stop() {
        let marks = [
            "emergency",
            "emergencia",
            "Nothalt",
            "d'urgence",
            "emergenza",
            "非常停止",
            "紧急停止",
            "emergência",
        ];
        for (lang, mark) in Lang::ALL.into_iter().zip(marks) {
            for msg in [Msg::HoldAsked, Msg::StopSent, Msg::StopNotConfirmed] {
                assert!(msg.text(lang).contains(mark), "{msg:?} {lang:?}");
            }
        }
    }
}
