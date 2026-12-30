use super::*;
use x::labs::Phase as Stage;
impl Panel {
    pub(super) fn x3_preset_head(&mut self, w: &Workshop, title: &str) {
        self.c.text([133, 182, 302, 40], title, -20, WHITE);
        if let Some(name) = w.preset.and_then(|i| w.names().get(i).cloned()) {
            self.c.right([434, 183, 236, 38], name, 14, ACCENT);
        }
        let custom = w.preset.is_some_and(|j| j >= w.stock());
        self.button(
            [695, 184, 147, 37],
            "Bibliothèque",
            go(W::Presets),
            false,
            !w.armed,
        );
        self.button(
            [850, 184, 157, 37],
            "Enregistrer sous",
            go(W::Named),
            false,
            !w.armed,
        );
        self.button(
            [1015, 184, 136, 37],
            "Supprimer",
            go(W::Ask(Ask::DeletePreset)),
            false,
            custom && !w.armed,
        );
    }
    pub(super) fn x3_dpi(&mut self, app: &App) {
        let s = &app.studio;
        let w = &s.workshop;
        self.x3_preset_head(w, "Sensibilité · 5 paliers");
        let t = w.dpi();
        for i in 0..5 {
            let x = 132 + 206 * i as i32;
            let bounds = [x, 240, 195, 102];
            let hot = self.bind(bounds, go(W::Slot(i)));
            let active = w.slot == i;
            self.c.panel(
                bounds,
                13,
                if active {
                    ACCENT_BG
                } else if hot {
                    EDGE
                } else {
                    WELL
                },
                if active { ACCENT } else { EDGE },
            );
            self.c.dot(
                x + 21,
                261,
                5,
                if t.enabled[i] {
                    [0xd7d8df, 0xffac5b, GREEN, 0xf2d97b, 0xcd8cca][i]
                } else {
                    EDGE
                },
            );
            self.c.text(
                [x + 34, 248, 112, 26],
                format!("PALIER {}", i + 1),
                -12,
                if active { ACCENT } else { SUB },
            );
            if let Some(d) = t.entries[i] {
                self.c.text(
                    [x + 15, 274, 170, 34],
                    if d.x == d.y {
                        format!("{} DPI", d.x)
                    } else {
                        format!("{} × {}", d.x, d.y)
                    },
                    -19,
                    if t.enabled[i] { WHITE } else { MUTE },
                );
            }
            let role = match (
                t.default as usize == i,
                t.shift == Some(i as u8),
                t.enabled[i],
            ) {
                (_, _, false) => "Désactivé",
                (true, true, _) => "Initial et Shift",
                (true, _, _) => "Initial",
                (_, true, _) => "DPI Shift",
                _ => "Actif",
            };
            self.c.text(
                [x + 15, 308, 165, 25],
                role,
                13,
                if t.enabled[i] { SOFT } else { FADE },
            );
        }
        let d = w.active_slot().unwrap_or(mouse::Sensor::linked(800));
        self.x3_card([131, 357, 641, 278], "Réglages du palier");
        let can = !w.armed;
        let enabled = t.enabled[w.slot];
        self.chip(
            [468, 372, 136, 32],
            if w.linked {
                "Axes liés"
            } else {
                "Axes séparés"
            },
            go(W::LinkXY),
            w.linked,
            can,
        );
        self.chip(
            [612, 372, 140, 32],
            if enabled { "Actif" } else { "Inactif" },
            go(W::Enable),
            enabled,
            can,
        );
        for (i, (f, title)) in [(F::DpiX, "X"), (F::DpiY, "Y")].into_iter().enumerate() {
            let x = 154 + i as i32 * 168;
            self.c.text([x, 422, 24, 40], title, -16, SOFT);
            self.x3_field(app, f, [x + 24, 422, 119, 40], "DPI");
        }
        for (i, text) in ["Bas", "Moyen", "Haut"].into_iter().enumerate() {
            self.chip(
                [495 + i as i32 * 87, 422, 81, 40],
                text,
                go(W::Lod(i as u8 + 1)),
                d.lod == i as u8 + 1,
                can,
            );
        }
        self.c.text(
            [154, 466, 312, 29],
            "Sensibilité horizontale et verticale",
            13,
            SUB,
        );
        self.c
            .text([498, 466, 247, 29], "Hauteur de décrochage", 13, SUB);
        self.chip(
            [151, 512, 191, 38],
            "Palier initial",
            go(W::MarkDefault),
            w.slot == t.default as usize,
            enabled && can,
        );
        self.chip(
            [350, 512, 182, 38],
            "DPI Shift",
            go(W::MarkShift),
            Some(w.slot as u8) == t.shift,
            enabled && can,
        );
        self.chip(
            [540, 512, 212, 38],
            "Depuis le capteur",
            go(W::FromSensor),
            false,
            s.mouse.is_some() && can,
        );
        let corrected = w.corrected(d);
        self.c.text(
            [154, 574, 377, 35],
            format!(
                "HERO ×{:.4}   ·   {} × {} DPI",
                w.layout().correction as f64 / 10000.,
                corrected.x,
                corrected.y
            ),
            15,
            SUB,
        );
        self.chip(
            [540, 574, 212, 35],
            "Réinitialiser le palier",
            go(W::ResetSlot),
            false,
            can,
        );
        self.x3_card([789, 357, 362, 278], "Utiliser ces paliers");
        self.c.text(
            [808, 400, 251, 26],
            "DPI initial au changement de profil",
            14,
            SOFT,
        );
        self.toggle(
            [1076, 400, 51, 26],
            go(W::AutoDpi),
            w.layout().start_dpi,
            !w.armed,
        );
        self.button(
            [808, 444, 324, 42],
            "Garder dans ce profil",
            go(W::Apply),
            true,
            can,
        );
        self.button(
            [808, 495, 324, 42],
            "Charger la table G HUB",
            go(W::FromImported),
            false,
            s.imported_dpi.is_some() && can,
        );
        self.button(
            [808, 546, 324, 42],
            if w.armed {
                "Activer ce palier"
            } else {
                "Aperçu sur PRO X3"
            },
            go(if w.armed {
                W::ActiveDpi
            } else {
                W::GoSlot(w.slot)
            }),
            false,
            enabled && (w.armed && w.connected || !s.busy() && s.mouse.is_some()),
        );
        self.chip(
            [808, 595, 324, 31],
            "Paramètres souris Windows",
            go(W::MouseSettings),
            false,
            true,
        );
    }
    pub(super) fn x3_hits(&mut self, app: &App) {
        let s = &app.studio;
        let w = &s.workshop;
        self.x3_preset_head(w, "Clics inductifs · HITS");
        self.x3_card([131, 240, 489, 395], "Partager les deux boutons");
        self.x3_field(
            app,
            F::Code,
            [151, 293, 449, 42],
            "Code HITS ou 16 chiffres",
        );
        let clicks = w.clicks();
        for (i, (a, name)) in [
            (W::Copy, "Copier"),
            (W::Paste, "Coller"),
            (W::Decode, "Décoder"),
        ]
        .into_iter()
        .enumerate()
        {
            self.chip(
                [151 + i as i32 * 152, 347, 145, 36],
                name,
                go(a),
                false,
                i != 0 || clicks.is_some(),
            );
        }
        for i in 0..2 {
            let x = 151 + i as i32 * 229;
            self.c.rect([x, 401, 220, 123], 10, TILE);
            self.c.text(
                [x + 14, 409, 192, 27],
                ["Clic gauche", "Clic droit"][i],
                -15,
                WHITE,
            );
            if let Some(c) = w.hits[i] {
                self.c.text(
                    [x + 14, 437, 189, 25],
                    format!("Activation     {} / 10", c.point),
                    14,
                    SOFT,
                );
                self.c.text(
                    [x + 14, 462, 189, 25],
                    if c.enabled {
                        format!("Rapide          {} / 5", c.rapid)
                    } else {
                        "Rapide          Inactif".into()
                    },
                    14,
                    SOFT,
                );
                self.c.text(
                    [x + 14, 487, 189, 25],
                    format!("Haptique       {} / 5", c.force),
                    14,
                    SOFT,
                );
            } else {
                self.c.text([x + 14, 449, 192, 23], "À décoder", 14, MUTE);
            }
        }
        self.button(
            [151, 543, 206, 40],
            "Depuis PRO X3",
            go(W::FromClicks),
            false,
            s.mouse.is_some(),
        );
        self.button(
            [367, 543, 233, 40],
            "Ouvrir dans Clics HITS",
            go(W::Apply),
            true,
            !s.busy() && s.mouse.is_some() && clicks.is_some(),
        );
        self.c.text(
            [151, 591, 449, 26],
            "Le code partagé ne modifie aucun bouton à lui seul.",
            13,
            SUB,
        );
        self.x3_card([635, 240, 516, 395], "Course et réaction");
        for (i, t) in ["Gauche", "Droit"].into_iter().enumerate() {
            self.chip(
                [908 + i as i32 * 113, 254, 108, 33],
                t,
                go(W::Side(i)),
                w.side == i,
                true,
            );
        }
        let r = w.reaction.as_ref();
        let phase = r.map(|v| v.phase);
        let (bg, msg) = match phase {
            Some(Stage::Waiting) => (0x483027, "Attends le bleu".into()),
            Some(Stage::Blue | Stage::Running) => (0x245fc4, "Appuie maintenant".into()),
            Some(Stage::Early) => (0x572a31, "Trop tôt · réessaie".into()),
            Some(Stage::Timeout) => (TILE, "Temps écoulé".into()),
            Some(Stage::Finished) => (
                0x223a34,
                r.and_then(|v| v.reaction()).map_or_else(
                    || "Seuil non atteint".to_string(),
                    |ms| format!("Réaction · {ms:.1} ms"),
                ),
            ),
            None => (
                TILE,
                if w.travel_active() {
                    "Appuie pour visualiser la course"
                } else {
                    "Lecture inactive"
                }
                .into(),
            ),
        };
        self.c.rect([656, 305, 474, 86], 11, bg);
        self.c.mid([672, 317, 442, 61], msg, -20, WHITE);
        for i in 0..2 {
            let y = 413 + i as i32 * 34;
            self.c.text([658, y, 33, 23], ["G", "D"][i], -14, SUB);
            for j in 0..10 {
                let color = if j < w.travel[i] { ACCENT } else { EDGE };
                let x = 690 + j as i32 * 39;
                self.c.rect([x, y + 3, 35, 17], 4, color);
                if w.seen
                    .as_ref()
                    .is_some_and(|r| r.tune.clicks[i].point == j + 1)
                {
                    self.c.rect([x, y + 22, 35, 2], 1, GREEN);
                }
            }
            self.c
                .right([1083, y, 44, 24], format!("{}/10", w.travel[i]), 14, SOFT);
        }
        let details = if let Some(r) = r.filter(|r| r.phase == Stage::Finished) {
            match r.delta() {
                None => format!("Course maximale {} / 10 · comparaison impossible", r.peak),
                Some(v) if v.abs() < 0.01 => "Seuils atteints dans le même rapport USB".into(),
                Some(v) if v < 0. => format!("Seuil {} · {:.2} ms après le seuil 5", r.point, -v),
                Some(v) => format!("Seuil {} · {:.2} ms avant le seuil 5", r.point, v),
            }
        } else {
            "Trait vert · seuil actif sur la souris".into()
        };
        self.c.text([657, 479, 475, 29], details, 14, GREEN);
        self.c.text(
            [657, 512, 475, 27],
            "Comparaison au seuil 5, horodatée à la réception USB.",
            13,
            SUB,
        );
        self.c.text(
            [657, 535, 475, 24],
            "Le taux de rapport reste celui de ta souris.",
            13,
            SUB,
        );
        self.button(
            [656, 574, 220, 40],
            if w.travel_active() {
                "Arrêter la lecture"
            } else {
                "Lire la course"
            },
            go(W::Monitor),
            false,
            !s.busy() || w.travel_active(),
        );
        self.button(
            [886, 574, 244, 40],
            "Tester la réaction",
            go(W::Test),
            true,
            w.travel_active() && w.connected && r.is_none_or(|t| !t.active()),
        );
    }
}
