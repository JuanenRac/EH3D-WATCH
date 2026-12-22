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
}

impl Msg {
    /// Every sentence.
    pub const ALL: [Msg; 17] = [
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
            assert!(Msg::HoldAsked.text(lang).contains(mark), "{lang:?}");
        }
    }
}
