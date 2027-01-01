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
    /// Says the answers are from a real server.
    RealServer,
    /// There is no session on the server.
    ErrorNoLogin,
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
    /// Pause all was asked and the server answered.
    StopSent,
    /// Some machine of a pause of everything is not confirmed.
    StopCheck,
    /// A pause of everything has no report: it may not have arrived.
    StopUnsure,
    /// Pause all is switched off in the settings.
    StopDisabled,
    /// Pause all needs a confirmation.
    StopNotConfirmed,
    /// Outcome: the job is paused.
    OutPaused,
    /// Outcome: the job was paused already.
    OutAlready,
    /// Outcome: there was no job.
    OutIdle,
    /// Outcome: asked and not confirmed.
    OutAsked,
    /// Outcome: the server has no pause for it.
    OutNoPause,
    /// Outcome: the server refused the pause.
    OutRefused,
    /// Outcome: the order did not arrive.
    OutNotReached,
    /// What a paused machine may still do.
    StopStillOn,
    /// Nothing was sent to the machines with no pause.
    StopNothingSent,
    /// A list of machines could not be read.
    StopUnread,
    /// The operator is asked to change the tool.
    AskTool,
    /// The operator is asked to start the spindle.
    AskSpindle,
    /// The operator is asked to say that the job goes on.
    AskResume,
    /// The operator is asked before the spindle or laser switches on.
    AskSwitchOn,
    /// The operator is asked before the tool goes down.
    AskPlunge,
    /// The operator is asked something this version does not know.
    AskOther,
    /// Nothing is answered from the watch.
    WaitsGoThere,
    /// Pause all asked the pause of a job that waits.
    StopWaits,
    /// The pause of a job that waits for the operator was asked.
    HoldAskedWaiting,
    /// The machine has another job than the one that was seen.
    HoldChanged,
    /// A request that is not understood.
    ErrorRequest,
    /// The command line logged in.
    LoggedIn,
    /// The command line logged out.
    LoggedOut,
    /// The session was dropped and the server was not told.
    LogoutUntold,
}

impl Msg {
    /// Every sentence.
    pub const ALL: [Msg; 48] = [
        Msg::Simulator,
        Msg::RealServer,
        Msg::ErrorNoLogin,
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
        Msg::OutPaused,
        Msg::OutAlready,
        Msg::OutIdle,
        Msg::OutAsked,
        Msg::OutNoPause,
        Msg::OutRefused,
        Msg::OutNotReached,
        Msg::StopStillOn,
        Msg::StopNothingSent,
        Msg::StopUnread,
        Msg::AskTool,
        Msg::AskSpindle,
        Msg::AskResume,
        Msg::AskSwitchOn,
        Msg::AskPlunge,
        Msg::AskOther,
        Msg::WaitsGoThere,
        Msg::StopWaits,
        Msg::HoldAskedWaiting,
        Msg::HoldChanged,
        Msg::ErrorRequest,
        Msg::LoggedIn,
        Msg::LoggedOut,
        Msg::LogoutUntold,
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
            Msg::RealServer => [
                "REAL SERVER",
                "SERVIDOR REAL",
                "ECHTER SERVER",
                "SERVEUR RÉEL",
                "SERVER REALE",
                "実サーバー",
                "真实服务器",
                "SERVIDOR REAL",
            ],
            Msg::ErrorNoLogin => [
                "Not logged in. Log in first.",
                "Sin sesión. Inicia sesión primero.",
                "Nicht angemeldet. Bitte zuerst anmelden.",
                "Pas de session. Connectez-vous d'abord.",
                "Nessuna sessione. Accedi prima.",
                "ログインしていません。先にログインしてください。",
                "尚未登录。请先登录。",
                "Sem sessão. Inicie sessão primeiro.",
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
                "Pause all asked. This is not an emergency stop and never replaces the stop button.",
                "Pausa de todo pedida. No es una parada de emergencia y no sustituye al pulsador físico.",
                "Alles pausieren angefragt. Das ist kein Nothalt und ersetzt nie die Stopptaste.",
                "Pause générale demandée. Ce n'est pas un arrêt d'urgence et ne remplace jamais le bouton d'arrêt.",
                "Pausa di tutto richiesta. Non è un arresto di emergenza e non sostituisce mai il pulsante di arresto.",
                "すべての一時停止を依頼しました。非常停止ではなく、停止ボタンの代わりにはなりません。",
                "已请求全部暂停。这不是紧急停止，绝不能代替停止按钮。",
                "Pausa geral pedida. Não é uma paragem de emergência e nunca substitui o botão de paragem.",
            ],
            Msg::StopCheck => [
                "Not every machine is confirmed paused. Look at them and use their stop buttons.",
                "No todas las máquinas están confirmadas en pausa. Míralas y usa sus botones de parada.",
                "Nicht alle Maschinen sind bestätigt angehalten. Sehen Sie nach und nutzen Sie ihre Stopptasten.",
                "La pause n'est pas confirmée sur toutes les machines. Allez les voir et utilisez leurs boutons d'arrêt.",
                "Non tutte le macchine sono confermate in pausa. Controllale e usa i loro pulsanti di arresto.",
                "一時停止を確認できない機械があります。現物を確認し、停止ボタンを使ってください。",
                "并非所有机器都已确认暂停。请查看机器并使用其停止按钮。",
                "Nem todas as máquinas estão confirmadas em pausa. Verifique-as e use os botões de paragem.",
            ],
            Msg::StopUnsure => [
                "The pause may not have arrived. Use the stop button of each machine.",
                "Puede que la pausa no haya llegado. Usa el botón de parada de cada máquina.",
                "Die Pause ist vielleicht nicht angekommen. Nutzen Sie die Stopptaste jeder Maschine.",
                "La pause n'est peut-être pas arrivée. Utilisez le bouton d'arrêt de chaque machine.",
                "La pausa potrebbe non essere arrivata. Usa il pulsante di arresto di ogni macchina.",
                "一時停止の指示が届いていない可能性があります。各機械の停止ボタンを使ってください。",
                "暂停指令可能未送达。请使用每台机器的停止按钮。",
                "A pausa pode não ter chegado. Use o botão de paragem de cada máquina.",
            ],
            Msg::StopDisabled => [
                "Pause all is off in the settings.",
                "La pausa de todo está desactivada en los ajustes.",
                "Alles pausieren ist in den Einstellungen ausgeschaltet.",
                "La pause générale est désactivée dans les réglages.",
                "La pausa di tutto è disattivata nelle impostazioni.",
                "すべて一時停止は設定で無効になっています。",
                "设置中已关闭全部暂停。",
                "A pausa geral está desativada nas definições.",
            ],
            Msg::StopNotConfirmed => [
                "Confirm with --yes to pause the jobs of EVERY machine. This is not an emergency stop and never replaces the stop button.",
                "Confirma con --yes para pausar los trabajos de TODAS las máquinas. No es una parada de emergencia y no sustituye al pulsador físico.",
                "Bestätigen Sie mit --yes, um die Aufträge ALLER Maschinen zu pausieren. Das ist kein Nothalt und ersetzt nie die Stopptaste.",
                "Confirmez avec --yes pour mettre en pause les travaux de TOUTES les machines. Ce n'est pas un arrêt d'urgence et ne remplace jamais le bouton d'arrêt.",
                "Conferma con --yes per mettere in pausa i lavori di TUTTE le macchine. Non è un arresto di emergenza e non sostituisce mai il pulsante di arresto.",
                "すべての機械のジョブを一時停止するには --yes で確認してください。非常停止ではなく、停止ボタンの代わりにはなりません。",
                "请用 --yes 确认暂停所有机器的任务。这不是紧急停止，绝不能代替停止按钮。",
                "Confirme com --yes para pausar os trabalhos de TODAS as máquinas. Não é uma paragem de emergência e nunca substitui o botão de paragem.",
            ],
            Msg::OutPaused => [
                "paused",
                "en pausa",
                "pausiert",
                "en pause",
                "in pausa",
                "一時停止中",
                "已暂停",
                "em pausa",
            ],
            Msg::OutAlready => [
                "already paused",
                "ya en pausa",
                "schon pausiert",
                "déjà en pause",
                "già in pausa",
                "停止済み",
                "早已暂停",
                "já em pausa",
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
                "pause asked",
                "pausa pedida",
                "Pause angefragt",
                "pause demandée",
                "pausa richiesta",
                "依頼済み",
                "已请求暂停",
                "pausa pedida",
            ],
            Msg::OutNoPause => [
                "cannot pause",
                "sin pausa",
                "nicht pausierbar",
                "pas de pause",
                "senza pausa",
                "一時停止不可",
                "无法暂停",
                "não dá pausar",
            ],
            Msg::OutRefused => [
                "refused",
                "rechazada",
                "abgelehnt",
                "refusé",
                "rifiutata",
                "拒否",
                "被拒绝",
                "recusada",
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
            Msg::StopStillOn => [
                "A paused machine may move on to the end of a hole or path, with its spindle turning or heaters on.",
                "Una máquina en pausa puede seguir hasta el final de un agujero o trayecto, con el husillo girando o los calentadores encendidos.",
                "Eine pausierte Maschine kann bis zum Ende einer Bohrung oder eines Wegs weiterfahren, mit laufender Spindel oder heißen Heizern.",
                "Une machine en pause peut continuer jusqu'à la fin d'un trou ou d'un trajet, broche en rotation ou chauffes actives.",
                "Una macchina in pausa può proseguire fino alla fine di un foro o percorso, con il mandrino in rotazione o i riscaldatori accesi.",
                "一時停止中の機械は、穴や経路の終わりまで動くことがあり、主軸が回転したままやヒーターがオンのままのことがあります。",
                "暂停的机器可能会继续运动到当前孔或路径结束，主轴仍在转动或加热器仍在加热。",
                "Uma máquina em pausa pode avançar até ao fim de um furo ou trajeto, com o fuso a rodar ou os aquecedores ligados.",
            ],
            Msg::StopNothingSent => [
                "Machines that cannot be paused were sent nothing.",
                "A las máquinas sin pausa no se les ha enviado nada.",
                "An nicht pausierbare Maschinen wurde nichts gesendet.",
                "Rien n'a été envoyé aux machines sans pause.",
                "Alle macchine senza pausa non è stato inviato nulla.",
                "一時停止できない機械には何も送信していません。",
                "未向无法暂停的机器发送任何指令。",
                "Nada foi enviado às máquinas sem pausa.",
            ],
            Msg::StopUnread => [
                "A list of machines could not be read. Look at all of them.",
                "No se pudo leer una lista de máquinas. Míralas todas.",
                "Eine Maschinenliste war nicht lesbar. Sehen Sie bei allen nach.",
                "Une liste de machines n'a pas pu être lue. Vérifiez-les toutes.",
                "Non è stato possibile leggere un elenco di macchine. Controllale tutte.",
                "機械の一覧を読み取れませんでした。すべての機械を確認してください。",
                "无法读取某个机器列表。请检查所有机器。",
                "Não foi possível ler uma lista de máquinas. Verifique-as todas.",
            ],
            Msg::AskTool => [
                "change the tool",
                "cambiar la herramienta",
                "Werkzeug wechseln",
                "changer l'outil",
                "cambia l'utensile",
                "工具を交換",
                "更换刀具",
                "mudar a ferramenta",
            ],
            Msg::AskSpindle => [
                "start the spindle",
                "arrancar el husillo",
                "Spindel starten",
                "démarrer la broche",
                "avvia il mandrino",
                "主軸を起動",
                "启动主轴",
                "ligar o fuso",
            ],
            Msg::AskResume => [
                "confirm to go on",
                "confirmar para seguir",
                "Fortsetzen bestätigen",
                "confirmer la reprise",
                "conferma per continuare",
                "再開を確認",
                "确认继续",
                "confirmar para continuar",
            ],
            Msg::AskSwitchOn => [
                "confirm power on",
                "confirmar encendido",
                "Einschalten bestätigen",
                "confirmer la mise en route",
                "conferma l'accensione",
                "起動を確認",
                "确认开启",
                "confirmar a ligação",
            ],
            Msg::AskPlunge => [
                "confirm tool down",
                "confirmar bajada",
                "Absenken bestätigen",
                "confirmer la descente",
                "conferma la discesa",
                "下降を確認",
                "确认下刀",
                "confirmar a descida",
            ],
            Msg::AskOther => [
                "needs an answer",
                "pide una respuesta",
                "Antwort nötig",
                "réponse attendue",
                "serve una risposta",
                "応答が必要",
                "需要应答",
                "pede uma resposta",
            ],
            Msg::WaitsGoThere => [
                "The job waits for the operator. Nothing is answered from the watch: go to the machine.",
                "El trabajo espera al operario. Desde el reloj no se responde nada: ve a la máquina.",
                "Der Auftrag wartet auf den Bediener. Von der Uhr aus wird nichts beantwortet: Gehen Sie zur Maschine.",
                "Le travail attend l'opérateur. Rien ne se répond depuis la montre : allez à la machine.",
                "Il lavoro attende l'operatore. Dall'orologio non si risponde nulla: vai alla macchina.",
                "ジョブは作業者を待っています。時計からは応答できません。機械のところへ行ってください。",
                "任务正在等待操作员。无法在手表上应答：请到机器旁操作。",
                "O trabalho espera pelo operador. Nada se responde no relógio: vá até à máquina.",
            ],
            Msg::StopWaits => [
                "A job waits for the operator: its pause was asked. It still needs an answer there, so go to the machine.",
                "Un trabajo espera al operario: se ha pedido su pausa y allí sigue pendiente una respuesta. Ve a la máquina.",
                "Ein Auftrag wartet auf den Bediener: Seine Pause ist angefragt, dort fehlt noch eine Antwort. Gehen Sie zur Maschine.",
                "Un travail attend l'opérateur : sa pause est demandée et une réponse manque encore là-bas. Allez à la machine.",
                "Un lavoro attende l'operatore: la pausa è richiesta e lì serve ancora una risposta. Vai alla macchina.",
                "作業者を待っているジョブがあります。一時停止は依頼しましたが、応答はまだ必要です。機械のところへ行ってください。",
                "有任务正在等待操作员：已请求暂停，但仍需在机器上应答。请到机器旁。",
                "Um trabalho espera pelo operador: a pausa foi pedida e falta ainda uma resposta lá. Vá até à máquina.",
            ],
            Msg::HoldAskedWaiting => [
                "Pause asked. The job waits for the operator: go to the machine. This is not an emergency stop.",
                "Pausa pedida. El trabajo espera al operario: ve a la máquina. No es una parada de emergencia.",
                "Pause angefragt. Der Auftrag wartet auf den Bediener: Gehen Sie zur Maschine. Das ist kein Nothalt.",
                "Pause demandée. Le travail attend l'opérateur : allez à la machine. Ce n'est pas un arrêt d'urgence.",
                "Pausa richiesta. Il lavoro attende l'operatore: vai alla macchina. Non è un arresto di emergenza.",
                "一時停止を依頼しました。ジョブは作業者を待っています。機械のところへ行ってください。非常停止ではありません。",
                "已请求暂停。任务正在等待操作员：请到机器旁。这不是紧急停止。",
                "Pausa pedida. O trabalho espera pelo operador: vá até à máquina. Não é uma paragem de emergência.",
            ],
            Msg::HoldChanged => [
                "The machine has another job now. Nothing was paused: look again.",
                "La máquina tiene ahora otro trabajo. No se ha pausado nada: vuelve a mirar.",
                "Die Maschine hat jetzt einen anderen Auftrag. Nichts wurde angehalten: Sehen Sie erneut nach.",
                "La machine a maintenant un autre travail. Rien n'a été suspendu : regardez à nouveau.",
                "La macchina ha ora un altro lavoro. Nulla è stato sospeso: guarda di nuovo.",
                "機械のジョブが別のものに変わりました。何も一時停止していません。もう一度確認してください。",
                "该机器现在是另一个任务。未暂停任何任务：请重新查看。",
                "A máquina tem agora outro trabalho. Nada foi pausado: veja novamente.",
            ],
            Msg::ErrorRequest => [
                "The request was not understood.",
                "No se entiende la petición.",
                "Die Anfrage wurde nicht verstanden.",
                "La demande n'a pas été comprise.",
                "La richiesta non è stata compresa.",
                "リクエストを理解できませんでした。",
                "无法理解该请求。",
                "O pedido não foi compreendido.",
            ],
            Msg::LoggedIn => [
                "logged in",
                "sesión iniciada",
                "angemeldet",
                "connecté",
                "accesso eseguito",
                "ログインしました",
                "已登录",
                "sessão iniciada",
            ],
            Msg::LoggedOut => [
                "logged out",
                "sesión cerrada",
                "abgemeldet",
                "déconnecté",
                "uscita eseguita",
                "ログアウトしました",
                "已退出登录",
                "sessão terminada",
            ],
            Msg::LogoutUntold => [
                "the watch forgot the session; the server could not be told",
                "el reloj ha olvidado la sesión; no se ha podido avisar al servidor",
                "die Uhr hat die Sitzung vergessen; der Server konnte nicht benachrichtigt werden",
                "la montre a oublié la session ; le serveur n'a pas pu être prévenu",
                "l'orologio ha dimenticato la sessione; non è stato possibile avvisare il server",
                "時計はセッションを破棄しました。サーバーには通知できませんでした",
                "手表已清除会话；无法通知服务器",
                "o relógio esqueceu a sessão; não foi possível avisar o servidor",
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
            for msg in [
                Msg::HoldAsked,
                Msg::HoldAskedWaiting,
                Msg::StopSent,
                Msg::StopNotConfirmed,
            ] {
                assert!(msg.text(lang).contains(mark), "{msg:?} {lang:?}");
            }
        }
    }
}
