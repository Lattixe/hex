//! Labs › Hands-free's card while the lab is on: the wake word, whether
//! Enter follows the paste, and the chord that arms the microphone.

use rune::{El, TextEdit, col, row, text};
use rune_kit::{ControlSize, Switch, TextInput};

use super::super::Ui;
use super::super::controls::{DESCRIPTION, Paint};
use crate::desktop::i18n::{tr, tr_fill};

use super::Store;

const WAKE_WIDTH: f32 = 150.0;

pub(super) fn sync_field(ui: &mut super::super::Ui) {
    sync(&mut ui.lab_store, &ui.settings.labs.hands_free_wake_word);
}

/// Windows is the only listener, so other desktops do not show the card.
pub(super) fn push_card(
    rows: &mut Vec<super::Row>,
    os: super::super::platform::Os,
    row: super::Row,
) {
    if os == super::super::platform::Os::Windows {
        rows.push(row);
    }
}

pub(super) fn sync(store: &mut Store, saved: &str) {
    store.hands_free_wake = TextEdit::new(saved.to_owned());
    store.hands_free_wake_synced = true;
}

pub(super) fn project(store: &Store, settings: &mut crate::app_settings::AppSettings) {
    if !store.hands_free_wake_synced {
        return;
    }
    settings.labs.hands_free_wake_word =
        store.hands_free_wake.text.trim().chars().take(40).collect();
}

pub(super) fn dirty(store: &Store, settings: &crate::app_settings::AppSettings) -> bool {
    if !settings.labs.hands_free || !store.hands_free_wake_synced {
        return false;
    }
    store.hands_free_wake.text.trim() != settings.labs.hands_free_wake_word
}

pub(super) fn follow(
    store: &mut Store,
    before: &crate::app_settings::LabsSettings,
    after: &crate::app_settings::LabsSettings,
    dirty: bool,
) {
    if after.hands_free != before.hands_free {
        sync(store, &after.hands_free_wake_word);
    } else if !dirty && after.hands_free_wake_word != before.hands_free_wake_word {
        rebase(
            store,
            &before.hands_free_wake_word,
            &after.hands_free_wake_word,
        );
    }
}

pub(super) fn rebase(store: &mut Store, before: &str, after: &str) {
    if !store.hands_free_wake_synced || store.hands_free_wake.text.trim() == before {
        sync(store, after);
    }
}

pub(super) fn body(ui: &Ui, p: Paint) -> El {
    let field = TextInput::new(&ui.lab_store.hands_free_wake)
        .placeholder(crate::dictation::hands_free::DEFAULT_WAKE_WORD)
        .width(Some(WAKE_WIDTH))
        .on_edit(|ui: &mut Ui| &mut ui.lab_store.hands_free_wake)
        .build(p.k)
        .key("hands-free-wake");
    let enter = Switch::new(ui.settings.labs.hands_free_press_enter)
        .control_size(ControlSize::Mini)
        .label(tr("Press Enter"))
        .on_toggle(|ui: &mut Ui| {
            ui.update(|settings| {
                settings.labs.hands_free_press_enter = !settings.labs.hands_free_press_enter;
            });
        })
        .build(p.k)
        .key("hands-free-enter");
    let silence = ui
        .settings
        .labs
        .hands_free_silence_ms
        .clamp(
            crate::dictation::hands_free::MIN_SILENCE_MS,
            crate::dictation::hands_free::MAX_SILENCE_MS,
        )
        .to_string();
    col()
        .key("hands-free")
        .gap(4.0)
        .child(
            row()
                .key("hands-free-wake-row")
                .gap(8.0)
                .center_y()
                .child(
                    text(tr("Wake word"))
                        .key("label")
                        .font(DESCRIPTION)
                        .color(p.muted()),
                )
                .child(field),
        )
        .child(note(p, "hands-free-empty", tr("Empty hears every phrase")))
        .child(enter)
        .child(note(
            p,
            "hands-free-chord",
            tr("Ctrl+Shift+H turns hands-free on and off. Esc turns it off."),
        ))
        .child(note(
            p,
            "hands-free-silence",
            tr_fill("Silence of {} ms ends the phrase.", &silence),
        ))
}

fn note(p: Paint, key: &str, label: impl Into<String>) -> El {
    text(label)
        .key(key)
        .font(DESCRIPTION)
        .color(p.muted())
        .wrap()
}
