use super::components::preset_title;
use super::menus::*;
use super::*;
impl Panel {
    pub(super) fn usb_clicks(&mut self, app: &App) {
        let s = &app.studio;
        self.title_tools(s, &preset_title(s, 1, "Paramètres actuels"));
        self.hub_link(
            [END - 174, 69, 174, 34],
            "Code et tests HITS",
            screen(Ui::HitTools),
        );
        let current = s.hub.hits;
        for (row, items) in [
            [("ACTIVATION", Hits::Point), ("CLIC RAPIDE", Hits::Rapid)],
            [("HAPTIQUE", Hits::Force), ("PRÉRÉGLAGES", Hits::Presets)],
        ]
        .iter()
        .enumerate()
        {
            let index = items.iter().position(|v| v.1 == current).unwrap_or(2);
            self.side_tabs(
                108 + row as i32 * 29,
                &items.map(|(t, h)| (t, screen(Ui::Clicks(h)))),
                index,
            );
        }
        let ok = !s.locked();
        let side = if s.sync { 2 } else { s.side };
        self.c.text(
            [LEFT, 173, SIDE_W, 21],
            "Sélectionne un clic ou les",
            13,
            SOFT,
        );
        self.c.text(
            [LEFT, 194, SIDE_W, 21],
            "deux pour les régler ensemble.",
            13,
            SOFT,
        );
        self.drop_down([LEFT, PAIR_Y, SIDE_W, 35], SIDES[side], Popup::Side, ok);
        if current == Hits::Presets {
            self.side_heading(281, "Préréglages sélectionnés");
            for (i, name) in ["Réactif", "Équilibré", "Ferme"].into_iter().enumerate() {
                self.side_item(315 + 32 * i as i32, name, act(U::ClickPreset(i)), false, ok);
            }
            self.preset_list(s, 1, 423, 7);
        } else {
            let c = s.mt.clicks[s.side];
            let (k, label, left, right, details) = match current {
                Hits::Point => (
                    Knob::Point,
                    "Point d’activation",
                    "Court",
                    "Long",
                    [
                        "Un niveau bas déclenche le",
                        "clic plus tôt dans la course.",
                    ],
                ),
                Hits::Rapid => (
                    Knob::Rapid,
                    "Clic rapide",
                    "Sensible",
                    "Stable",
                    ["Règle la distance de retour", "avant le clic suivant."],
                ),
                _ => (
                    Knob::Force,
                    "Retour haptique",
                    "Désactivé",
                    "Fort",
                    ["Modifie la vibration produite", "à chaque clic."],
                ),
            };
            let (v, lo, hi) = s.range(k).unwrap_or((0, 0, 1));
            self.c.glyph([LEFT - 3, 275, 25, 33], '\u{e9e9}', 14, WHITE);
            self.c
                .text([LEFT + 26, 275, SIDE_W - 26, 33], label, -14, WHITE);
            if current == Hits::Rapid {
                self.toggle([LEFT + 143, 275, 47, 33], act(U::Rapid), c.enabled, ok);
            }
            let enabled = k != Knob::Rapid || c.enabled;
            if enabled {
                self.steps(s, k, [LEFT, 316, 110, 34], v.to_string());
            } else {
                self.c.text([LEFT, 316, SIDE_W, 34], "Désactivé", 14, FADE);
            }
            let w = SIDE_W - 10;
            self.rail(s, k, [LEFT + 5, 354, w, 32], enabled);
            for j in lo..=hi {
                let x = LEFT + 5 + w * (j - lo) / (hi - lo).max(1);
                self.c.rect(
                    [x, 384, 1, 7],
                    0,
                    if j == v && enabled { ACCENT } else { 0x515256 },
                );
            }
            self.c.text([LEFT, 395, 93, 26], left, 13, SOFT);
            self.c.right([LEFT + 95, 395, 96, 26], right, 13, SOFT);
            for (i, line) in details.iter().enumerate() {
                self.c
                    .text([LEFT, 441 + 22 * i as i32, SIDE_W, 23], line, 13, SUB);
            }
        }
        self.render_product(s, Device::Mouse);
        let home = s.camera() == Camera::home(Device::Mouse);
        for (i, c) in s.mt.clicks.iter().enumerate() {
            let x = if i == 0 { 353 } else { 1017 };
            let ok = ok && self.bind([x, 221, 90, 110], screen(Ui::Pair(i)));
            let active = s.sync || s.side == i || ok;
            let col = if active { ACCENT } else { SOFT };
            self.c
                .panel([x, 221, 90, 110], 6, 0, if ok { ACCENT } else { EDGE });
            self.c.mid(
                [x, 191, 90, 27],
                if i == 0 { "Gauche" } else { "Droit" },
                13,
                SUB,
            );
            for (j, (ch, value)) in [
                ('\u{e9e9}', c.point.to_string()),
                (
                    '\u{e945}',
                    if c.enabled {
                        c.rapid.to_string()
                    } else {
                        "Non".into()
                    },
                ),
                ('\u{e995}', c.force.to_string()),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 228 + 31 * j as i32;
                let ink = if current == [Hits::Point, Hits::Rapid, Hits::Force][j] {
                    col
                } else {
                    SUB
                };
                self.c.glyph([x + 10, y, 33, 30], ch, 15, ink);
                self.c.mid([x + 41, y, 39, 30], value, -14, ink);
            }
            if home {
                let tx = if i == 0 { 675 } else { 777 };
                let start = if i == 0 { x + 90 } else { x };
                self.c.line(&[(start, 276), (tx, 276)], 1.2, 0x55585c);
                self.c.dot(tx, 276, 8, col);
                self.c.dot(tx, 276, 5, WHITE);
                self.c.dot(tx, 276, 3, BLUE);
            }
        }
    }
    pub(super) fn usb_wheel(&mut self, app: &App) {
        let s = &app.studio;
        let Some(b) = &s.bank else { return };
        let on = (10..=100).contains(&b.wheel);
        let editable = !s.locked() && s.range(Knob::Wheel).is_some();
        self.c.text(
            [LEFT, 115, SIDE_W - 42, 30],
            "ACTIVER LE MODE BHOP",
            -11,
            WHITE,
        );
        self.toggle(
            [LEFT + 148, 115, 43, 30],
            act(U::Nudge(Knob::Wheel, if on { -91 } else { 1 })),
            on,
            editable,
        );
        for (i, line) in [
            "Le mode BHOP filtre les petits",
            "mouvements involontaires de",
            "la molette après un défilement.",
            "La durée choisie s’applique au",
            "profil interne sélectionné.",
        ]
        .iter()
        .enumerate()
        {
            self.c
                .text([LEFT, 170 + i as i32 * 22, SIDE_W, 22], line, 13, SOFT);
        }
        self.side_heading(316, &format!("Profil interne {}", b.number));
        self.side_item(354, "Mémoire intégrée", tab(PageUsb::Memory), false, true);
        self.side_item(389, "Autres paramètres", tab(PageUsb::Options), false, true);
        super::super::gear_model::scroll_wheel(&mut self.c);
        self.c.panel([560, 154, 332, 117], 6, PANEL, 0x48494c);
        self.c
            .text([577, 163, 280, 29], "Sensibilité BHOP", -14, WHITE);
        let text = match b.wheel {
            255 => "Défaut".into(),
            0 => "—".into(),
            v => format!("{} ms", u16::from(v) * 10),
        };
        self.rail(s, Knob::Wheel, [582, 197, 173, 32], on && editable);
        if on {
            self.steps(s, Knob::Wheel, [771, 195, 110, 36], text);
        } else {
            self.c.panel([785, 195, 90, 36], 5, PANEL, EDGE);
            self.c.mid([785, 195, 90, 36], text, 13, FADE);
        }
        self.c.text([578, 232, 64, 26], "100 ms", 12, SUB);
        self.c.right([676, 232, 82, 26], "1 000 ms", 12, SUB);
        self.c.line(&[(726, 271), (726, 392)], 1.4, 0x66696b);
        self.c.dot(726, 392, 9, BLUE);
        self.c.dot(726, 392, 6, WHITE);
    }
}
