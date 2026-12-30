//! Contrôles communs des fiches. Les champs et les glissières utilisent la
//! même plage que les commandes natives, y compris les pas non uniformes.
use super::*;

pub(super) fn preset_title(s: &Studio, group: usize, fallback: &str) -> String {
    s.hub.preset[group]
        .and_then(|i| s.book.presets.get(i))
        .filter(|p| p.group() == group)
        .map_or_else(|| fallback.to_owned(), |p| p.name.clone())
}
impl Panel {
    pub(super) fn stage_title(&mut self, label: &str) {
        self.c.text([X, 67, WIDTH - 215, 37], label, -17, WHITE);
        self.c.rect([X, 141, WIDTH, 1], 0, EDGE);
    }
    pub(super) fn title_tools(&mut self, s: &Studio, label: &str) {
        self.stage_title(label);
        let mut commands = vec![
            (
                '\u{e70f}',
                "Gérer les profils",
                tab(PageUsb::Profiles),
                true,
            ),
            (
                '\u{e777}',
                "Annuler les changements",
                act(U::Reset),
                !s.locked()
                    && if s.view.internal() {
                        s.changed_bank()
                    } else if s.view == PageUsb::Windows {
                        s.changed_windows()
                    } else {
                        s.view.device().is_some_and(|d| s.changed(d))
                    },
            ),
        ];
        if s.view.internal() {
            commands.push((
                '\u{e896}',
                "Charger la sauvegarde du profil",
                act(U::Restore),
                !s.locked() && s.bank.is_some(),
            ));
        } else if s.view != PageUsb::Windows {
            for (ch, text, a, b) in [
                (
                    '\u{e7a7}',
                    "Réglage précédent",
                    U::Previous,
                    s.book.previous,
                ),
                ('\u{e81c}', "Dernier réglage", U::Last, s.book.last),
            ] {
                let ok = if s.view.device() == Some(Device::Mouse) {
                    b.mouse.is_some()
                } else {
                    b.headset.is_some()
                };
                commands.push((ch, text, act(a), ok && !s.locked()));
            }
        }
        commands.push((
            '\u{e8a9}',
            "Bibliothèque de préréglages",
            tab(PageUsb::Presets),
            true,
        ));
        for (i, (ch, text, a, ok)) in commands.into_iter().enumerate() {
            let b = [X - 5 + i as i32 * 39, 104, 33, 30];
            let hot = ok && self.bind(b, a);
            if hot {
                self.c.rect(b, 5, CARD);
            }
            self.c.glyph(
                b,
                ch,
                15,
                if hot {
                    ACCENT
                } else if ok {
                    SOFT
                } else {
                    0x595852
                },
            );
            if hot {
                self.c.text([X + 207, 104, 334, 30], text, 13, SOFT);
            }
        }
    }
    pub(super) fn side_item(&mut self, y: i32, label: &str, a: A, selected: bool, enabled: bool) {
        let area = [LEFT - 4, y, SIDE_W + 8, 31];
        let hot = enabled && self.bind(area, a);
        if hot {
            self.c.rect(area, 5, 0x262624);
        }
        self.c.text(
            [LEFT + 9, y, SIDE_W - 10, 31],
            label,
            -13,
            if !enabled {
                FADE
            } else if selected || hot {
                ACCENT
            } else {
                WHITE
            },
        );
    }
    pub(super) fn side_heading(&mut self, y: i32, label: &str) {
        self.c.rect([LEFT, y, SIDE_W, 1], 0, EDGE);
        self.c.text([LEFT, y + 9, SIDE_W, 26], label, -13, SOFT);
    }
    pub(super) fn side_tabs(&mut self, y: i32, items: &[(&str, A)], selected: usize) {
        for (i, (label, a)) in items.iter().enumerate() {
            let b = cell([LEFT - 1, y, SIDE_W + 2, 29], i, items.len(), 3);
            let hot = self.bind(b, *a);
            self.c.mid(
                b,
                label,
                -11,
                if i == selected {
                    WHITE
                } else if hot {
                    ACCENT
                } else {
                    SUB
                },
            );
            self.c.rect([b[0] + 2, y + 26, b[2] - 4, 1], 0, EDGE);
            if i == selected {
                self.c.rect([b[0] + b[2] / 2 - 3, y + 23, 6, 6], 1, BLUE);
            }
        }
    }
    pub(super) fn preset_list(&mut self, s: &Studio, group: usize, y: i32, limit: usize) {
        self.side_heading(y, "Préréglages personnalisés");
        let presets = s
            .book
            .presets
            .iter()
            .enumerate()
            .filter(|(_, p)| p.group() == group);
        let count = presets.clone().count();
        for (row, (i, p)) in presets.take(limit).enumerate() {
            self.side_item(
                y + 36 + row as i32 * 32,
                &p.name,
                screen(Ui::Library(i)),
                s.hub.preset[group] == Some(i),
                !s.locked(),
            );
        }
        let text = if count == 0 {
            "Importer…".to_string()
        } else {
            format!("Tout afficher ({count})")
        };
        let b = [LEFT, y + 41 + (limit.min(count) as i32) * 32, SIDE_W, 32];
        let hot = self.bind(b, screen(Ui::Presets(group)));
        self.c.glyph(
            [LEFT, b[1], 20, 32],
            '\u{e721}',
            13,
            if hot { WHITE } else { ACCENT },
        );
        self.c.text(
            [LEFT + 25, b[1], 163, 32],
            text,
            -13,
            if hot { WHITE } else { ACCENT },
        );
    }
    pub(super) fn side_tools(&mut self, group: usize) {
        for (i, (ch, action, label)) in [
            (
                '\u{e721}',
                screen(Ui::Presets(group)),
                "Rechercher un préréglage",
            ),
            ('\u{e8a9}', tab(PageUsb::Profiles), "Profils locaux"),
            ('\u{e710}', screen(Ui::Create), "Créer un profil"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = [LEFT - 6 + i as i32 * 35, 105, 31, 30];
            let hot = self.bind(b, action);
            self.c.glyph(b, ch, 14, if hot { ACCENT } else { WHITE });
            if hot {
                self.c
                    .text([405, usb_header_y(), 294, 31], label, 13, ACCENT);
            }
        }
    }
    pub(super) fn drop_down(&mut self, b: Box2, label: &str, menu: Popup, enabled: bool) {
        let hot = enabled && self.bind(b, screen(Ui::Open(menu)));
        let [x, y, w, h] = b;
        self.c.panel(
            b,
            5,
            if hot { CARD } else { BG },
            if hot { BLUE } else { EDGE },
        );
        self.c.text(
            [x + 12, y, w - 40, h],
            label,
            -13,
            if enabled { WHITE } else { FADE },
        );
        self.c.glyph(
            [x + w - 34, y, 30, h],
            '\u{e70d}',
            10,
            if enabled { SOFT } else { FADE },
        );
    }
    pub(super) fn number_field(&mut self, app: &App, k: Knob, b: Box2, text: impl ToString) {
        let field = Field::GearNumber(k);
        let ok = !app.studio.locked() && app.studio.number(k).is_some();
        if ok && app.focus.as_ref().is_some_and(|(f, _)| *f == field) {
            self.field(app, field, b, "Valeur");
        } else {
            let hot = ok && self.bind(b, A::Input(field));
            self.c.panel(b, 5, BG, if hot { BLUE } else { EDGE });
            self.c.mid(b, text, -14, if ok { WHITE } else { FADE });
        }
    }
    pub(super) fn bar(&mut self, [x, y, w, h]: Box2, ratio: f32, hot: bool, available: bool) {
        let pos = (ratio.clamp(0.0, 1.0) * w as f32).round() as i32;
        let mid = y + h / 2;
        self.c
            .rect([x, mid - 1, w, 3], 1, if hot { 0x4a4b4d } else { 0x232321 });
        if pos > 0 {
            self.c.rect(
                [x, mid - 1, pos, 3],
                1,
                if available { BLUE } else { 0x494a4d },
            );
        }
        if hot {
            self.c.dot(x + pos, mid, 9, 0x084b72);
        }
        self.c.dot(
            x + pos,
            mid,
            if hot { 6 } else { 5 },
            if available { WHITE } else { FADE },
        );
    }
    pub(super) fn rail(&mut self, s: &Studio, k: Knob, b: Box2, enabled: bool) {
        let [x, y, w, h] = b;
        let r = s.range(k);
        let (v, min, max) = r.unwrap_or((0, 0, 1));
        let ratio = if matches!(k, Knob::Dpi(_) | Knob::Stage(_)) {
            s.dpi_ratio(s.number(k).unwrap_or_default())
        } else if k == Knob::Hz && r.is_some() {
            (v as f32 / 20.).ln() / 1000f32.ln()
        } else {
            (v - min) as f32 / (max - min).max(1) as f32
        };
        let hot = enabled
            && !s.locked()
            && r.is_some()
            && self.bind([x - 6, y, w + 12, h], act(U::Drag(k, x, w)));
        self.bar(b, ratio, hot, enabled && r.is_some());
    }
    pub(super) fn steps(&mut self, s: &Studio, k: Knob, b: Box2, text: impl ToString) {
        let [x, y, w, h] = b;
        let info = s.range(k);
        self.c.panel(b, 5, BG, EDGE);
        self.c.mid(
            [x + 22, y, w - 44, h],
            text,
            -14,
            if info.is_some() { WHITE } else { FADE },
        );
        for (xx, d, label) in [(x, -1, "−"), (x + w - 24, 1, "+")] {
            let on = !s.locked()
                && info.is_some_and(|(v, min, max)| if d < 0 { v > min } else { v < max });
            let b = [xx, y, 24, h];
            let hot = on && self.bind(b, act(U::Nudge(k, d)));
            self.c.mid(
                b,
                label,
                -16,
                if hot {
                    ACCENT
                } else if on {
                    SOFT
                } else {
                    0x525358
                },
            );
        }
    }
}
