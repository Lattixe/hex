//! Labs › Hands-free's strings, kept beside the main tables so those stay
//! under the source cap. Not yet reviewed by native speakers, like their
//! neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish,
/// Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Hands-free", ["Bez użycia rąk", "免提", "ハンズフリー", "Freisprechen", "Manos libres", "Без рук"]),
    (
        "Leave the microphone open. After the wake word, Hex pastes the phrase and can press Enter.",
        [
            "Zostaw mikrofon włączony. Po słowie wybudzenia Hex wkleja frazę i może nacisnąć Enter.",
            "让麦克风保持打开。说出唤醒词后，Hex 会粘贴这句话，并可以按下 Enter。",
            "マイクを開いたままにします。ウェイクワードのあと、Hex はそのフレーズを貼り付け、Enter を押せます。",
            "Lass das Mikrofon offen. Nach dem Weckwort fügt Hex den Satz ein und kann die Eingabetaste drücken.",
            "Deja el micrófono abierto. Tras la palabra de activación, Hex pega la frase y puede pulsar Intro.",
            "Залиште мікрофон увімкненим. Після слова пробудження Hex вставляє фразу і може натиснути Enter.",
        ],
    ),
    ("Wake word", ["Słowo wybudzenia", "唤醒词", "ウェイクワード", "Weckwort", "Palabra de activación", "Слово пробудження"]),
    ("Press Enter", ["Naciśnij Enter", "按下 Enter", "Enter を押す", "Eingabetaste drücken", "Pulsar Intro", "Натиснути Enter"]),
    (
        "Empty hears every phrase",
        [
            "Puste słyszy każdą frazę",
            "留空则听取每一句",
            "空欄ですべてのフレーズを聞きます",
            "Leer hört jeden Satz",
            "Vacío oye cada frase",
            "Порожнє чує кожну фразу",
        ],
    ),
    (
        "Ctrl+Shift+H turns hands-free on and off. Esc turns it off.",
        [
            "Ctrl+Shift+H włącza i wyłącza tryb bez użycia rąk. Esc wyłącza go.",
            "Ctrl+Shift+H 开关免提。Esc 关闭免提。",
            "Ctrl+Shift+H でハンズフリーの開始と停止。Esc で停止。",
            "Ctrl+Shift+H schaltet Freisprechen ein und aus. Esc schaltet es aus.",
            "Ctrl+Shift+H activa y desactiva manos libres. Esc lo desactiva.",
            "Ctrl+Shift+H вмикає і вимикає режим без рук. Esc вимикає його.",
        ],
    ),
    (
        "Silence of {} ms ends the phrase.",
        [
            "Cisza {} ms kończy frazę.",
            "{} 毫秒的静音结束这句话。",
            "{} ms の無音でフレーズが終わります。",
            "{} ms Stille beendet den Satz.",
            "{} ms de silencio terminan la frase.",
            "Тиша {} мс завершує фразу.",
        ],
    ),
    (
        "Hex Dictation: hands-free armed",
        [
            "Dyktowanie Hex: bez użycia rąk włączone",
            "Hex 听写：免提已开启",
            "Hex 音声入力: ハンズフリー待機",
            "Hex-Diktat: Freisprechen bereit",
            "Dictado de Hex: manos libres activo",
            "Диктування Hex: без рук увімкнено",
        ],
    ),
    (
        "Hex Dictation: hands-free listening",
        [
            "Dyktowanie Hex: bez użycia rąk, słuchanie",
            "Hex 听写：免提聆听中",
            "Hex 音声入力: ハンズフリーで聴取中",
            "Hex-Diktat: Freisprechen hört zu",
            "Dictado de Hex: manos libres escuchando",
            "Диктування Hex: без рук, слухає",
        ],
    ),
    (
        "Hands-free armed",
        [
            "Bez użycia rąk włączone",
            "免提已开启",
            "ハンズフリー待機",
            "Freisprechen bereit",
            "Manos libres activo",
            "Без рук увімкнено",
        ],
    ),
    (
        "Hands-free listening",
        [
            "Bez użycia rąk, słuchanie",
            "免提聆听中",
            "ハンズフリーで聴取中",
            "Freisprechen hört zu",
            "Manos libres escuchando",
            "Без рук, слухає",
        ],
    ),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Hands-free", "Mains libres"),
    ("Leave the microphone open. After the wake word, Hex pastes the phrase and can press Enter.", "Laissez le micro ouvert. Après le mot d’éveil, Hex colle la phrase et peut appuyer sur Entrée."),
    ("Wake word", "Mot d’éveil"),
    ("Press Enter", "Appuyer sur Entrée"),
    ("Empty hears every phrase", "Vide entend chaque phrase"),
    ("Ctrl+Shift+H turns hands-free on and off. Esc turns it off.", "Ctrl+Shift+H active et désactive le mode mains libres. Esc le désactive."),
    ("Silence of {} ms ends the phrase.", "{} ms de silence terminent la phrase."),
    ("Hex Dictation: hands-free armed", "Dictée Hex : mains libres actif"),
    ("Hex Dictation: hands-free listening", "Dictée Hex : mains libres à l’écoute"),
    ("Hands-free armed", "Mains libres actif"),
    ("Hands-free listening", "Mains libres à l’écoute"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Hands-free", "Mãos livres"),
    ("Leave the microphone open. After the wake word, Hex pastes the phrase and can press Enter.", "Deixe o microfone aberto. Depois da palavra de ativação, o Hex cola a frase e pode pressionar Enter."),
    ("Wake word", "Palavra de ativação"),
    ("Press Enter", "Pressionar Enter"),
    ("Empty hears every phrase", "Vazio ouve cada frase"),
    ("Ctrl+Shift+H turns hands-free on and off. Esc turns it off.", "Ctrl+Shift+H liga e desliga o modo mãos livres. Esc desliga."),
    ("Silence of {} ms ends the phrase.", "{} ms de silêncio encerram a frase."),
    ("Hex Dictation: hands-free armed", "Ditado do Hex: mãos livres ativo"),
    ("Hex Dictation: hands-free listening", "Ditado do Hex: mãos livres ouvindo"),
    ("Hands-free armed", "Mãos livres ativo"),
    ("Hands-free listening", "Mãos livres ouvindo"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Hands-free", "Без рук"),
    ("Leave the microphone open. After the wake word, Hex pastes the phrase and can press Enter.", "Оставьте микрофон включённым. После слова пробуждения Hex вставляет фразу и может нажать Enter."),
    ("Wake word", "Слово пробуждения"),
    ("Press Enter", "Нажать Enter"),
    ("Empty hears every phrase", "Пустое слышит каждую фразу"),
    ("Ctrl+Shift+H turns hands-free on and off. Esc turns it off.", "Ctrl+Shift+H включает и выключает режим без рук. Esc выключает его."),
    ("Silence of {} ms ends the phrase.", "Тишина {} мс заканчивает фразу."),
    ("Hex Dictation: hands-free armed", "Диктовка Hex: без рук включено"),
    ("Hex Dictation: hands-free listening", "Диктовка Hex: без рук слушает"),
    ("Hands-free armed", "Без рук включено"),
    ("Hands-free listening", "Без рук слушает"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Hands-free", "Kihangosító"),
    ("Leave the microphone open. After the wake word, Hex pastes the phrase and can press Enter.", "Hagyja nyitva a mikrofont. Az ébresztőszó után a Hex beilleszti a mondatot, és lenyomhatja az Entert."),
    ("Wake word", "Ébresztőszó"),
    ("Press Enter", "Enter lenyomása"),
    ("Empty hears every phrase", "Üresen minden mondatot hall"),
    ("Ctrl+Shift+H turns hands-free on and off. Esc turns it off.", "A Ctrl+Shift+H be- és kikapcsolja a kihangosítót. Az Esc kikapcsolja."),
    ("Silence of {} ms ends the phrase.", "{} ms csend zárja a mondatot."),
    ("Hex Dictation: hands-free armed", "Hex diktálás: kihangosító készen"),
    ("Hex Dictation: hands-free listening", "Hex diktálás: kihangosító figyel"),
    ("Hands-free armed", "Kihangosító készen"),
    ("Hands-free listening", "Kihangosító figyel"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Hands-free", "Eller serbest"),
    ("Leave the microphone open. After the wake word, Hex pastes the phrase and can press Enter.", "Mikrofonu açık bırakın. Uyandırma sözcüğünden sonra Hex ifadeyi yapıştırır ve Enter’a basabilir."),
    ("Wake word", "Uyandırma sözcüğü"),
    ("Press Enter", "Enter’a bas"),
    ("Empty hears every phrase", "Boş her ifadeyi duyar"),
    ("Ctrl+Shift+H turns hands-free on and off. Esc turns it off.", "Ctrl+Shift+H eller serbest modunu açar ve kapatır. Esc kapatır."),
    ("Silence of {} ms ends the phrase.", "{} ms sessizlik ifadeyi bitirir."),
    ("Hex Dictation: hands-free armed", "Hex Dikte: eller serbest açık"),
    ("Hex Dictation: hands-free listening", "Hex Dikte: eller serbest dinliyor"),
    ("Hands-free armed", "Eller serbest açık"),
    ("Hands-free listening", "Eller serbest dinliyor"),
];
