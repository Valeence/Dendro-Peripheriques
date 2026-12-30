use super::*;
use x::keys::{key_label, Repeat};
impl Panel {
    pub(super) fn x3_macros(&mut self, app: &App) {
        let w = &app.studio.workshop;
        let rec = w.recording.active;
        let can = !rec && !w.armed;
        let seq = &w.seq;
        let count = seq.steps.len();
        self.x3_card([128, 182, 285, 456], "Mes macros");
        self.button([309, 195, 86, 34], "+ Créer", go(W::NewMacro), false, can);
        for (i, m) in w.config.macros.iter().enumerate().skip(w.first).take(7) {
            let y = 245 + (i - w.first) as i32 * 46;
            let rect = [144, y, 252, 40];
            let on = w.seq_index == Some(i);
            let hot = !rec && self.bind(rect, go(W::SelectMacro(i)));
            self.c.rect(
                rect,
                8,
                if on {
                    ACCENT_BG
                } else if hot {
                    EDGE
                } else {
                    CARD
                },
            );
            self.c.text(
                [156, y, 178, 40],
                &m.name,
                -14,
                if on { ACCENT } else { WHITE },
            );
            self.c.right([337, y, 46, 40], m.steps.len(), 14, SUB);
        }
        if w.config.macros.is_empty() {
            self.c.glyph([204, 300, 134, 59], '\u{e765}', 34, MUTE);
            self.c
                .mid([138, 375, 265, 30], "Enregistre tes touches", -16, SOFT);
            self.c
                .mid([138, 408, 265, 26], "puis choisis un bouton", 14, SUB);
            self.c
                .mid([138, 433, 265, 26], "ou un secteur du menu.", 14, SUB);
        }
        self.x3_pager([187, 581], w.first, w.config.macros.len(), 7);
        self.x3_field(app, F::MacroName, [435, 186, 294, 43], "Nom de la macro");
        self.button(
            [739, 186, 168, 43],
            if rec {
                "Arrêter · Échap"
            } else {
                "Enregistrer les touches"
            },
            go(W::Record),
            !rec,
            rec || !w.armed,
        );
        self.button(
            [917, 186, 112, 43],
            if w.audition.is_some() {
                "Stop"
            } else {
                "Simuler"
            },
            go(W::MacroTest),
            false,
            !rec && count > 0,
        );
        self.button(
            [1039, 186, 116, 43],
            "Effacer",
            go(W::Reset),
            false,
            can && count > 0,
        );
        for (i, mode) in [Repeat::Once, Repeat::Held, Repeat::Toggle]
            .into_iter()
            .enumerate()
        {
            self.chip(
                [436 + i as i32 * 140, 242, 132, 35],
                mode.label(),
                go(W::Repeat(mode)),
                seq.repeat == mode,
                can,
            );
        }
        self.c.right(
            [880, 241, 269, 35],
            format!(
                "{} étapes   ·   {:.2} s",
                count,
                seq.steps.iter().map(|s| s.wait as u32).sum::<u32>() as f32 / 1000.
            ),
            14,
            if rec { ACCENT } else { SUB },
        );
        self.c.panel([436, 292, 716, 211], 12, WELL, EDGE);
        if count == 0 {
            self.c.mid(
                [455, 327, 680, 38],
                if rec {
                    "Enregistrement en cours"
                } else {
                    "Aucune étape"
                },
                -19,
                if rec { ACCENT } else { SOFT },
            );
            self.c.mid(
                [455, 373, 680, 31],
                "Seules les touches reçues par Dendro App sont enregistrées.",
                15,
                SUB,
            );
            self.c.mid(
                [455, 403, 680, 31],
                "Échap ou un changement de fenêtre arrête l’enregistrement.",
                15,
                SUB,
            );
        }
        let first = (w.line / 5) * 5;
        for (n, step) in seq.steps.iter().enumerate().skip(first).take(5) {
            let y = 300 + (n - first) as i32 * 39;
            let b = [448, y, 692, 36];
            let hot = !rec && self.bind(b, go(W::MacroStep(n)));
            let active = w.line == n;
            if active || hot {
                self.c.rect(b, 7, if active { ACCENT_BG } else { TILE });
            }
            self.c
                .text([465, y, 51, 36], format!("{:02}", n + 1), 14, SUB);
            self.c.text(
                [527, y, 166, 36],
                key_label(step.key),
                -15,
                if active { ACCENT } else { WHITE },
            );
            self.c.text(
                [718, y, 151, 36],
                if step.down {
                    "↓  Appui"
                } else {
                    "↑  Relâchement"
                },
                14,
                if step.down { GREEN } else { SUB },
            );
            self.c
                .right([937, y, 184, 36], format!("+ {} ms", step.wait), 14, SOFT);
        }
        self.chip(
            [436, 515, 44, 36],
            "‹",
            go(W::MoveStep(-5)),
            false,
            first > 0 && !rec,
        );
        self.chip(
            [486, 515, 44, 36],
            "›",
            go(W::MoveStep(5)),
            false,
            first + 5 < count && !rec,
        );
        self.c.text([548, 515, 63, 36], "Délai", 14, SUB);
        if count > 0 && can {
            self.x3_field(app, F::Wait, [606, 515, 83, 36], "0");
        }
        self.c.text([698, 515, 38, 36], "ms", 14, SUB);
        self.button(
            [748, 515, 180, 36],
            "Tout à 50 ms",
            go(W::Standard),
            false,
            can && count > 0,
        );
        self.button(
            [937, 515, 215, 36],
            "Supprimer l’appui",
            go(W::RemoveStep),
            false,
            can && count > 0,
        );
        self.button(
            [436, 590, 179, 43],
            "Supprimer la macro",
            go(W::Ask(Ask::DeleteMacro)),
            false,
            can && w.seq_index.is_some(),
        );
        self.c.mid(
            [623, 591, 307, 42],
            if rec {
                "Capture dans cette fenêtre"
            } else {
                "Relis la séquence avant utilisation"
            },
            13,
            SUB,
        );
        self.button(
            [935, 590, 217, 43],
            "Sauvegarder",
            go(W::SaveMacro),
            true,
            can && count > 0,
        );
    }
}
