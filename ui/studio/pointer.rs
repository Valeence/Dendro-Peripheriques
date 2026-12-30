use super::components::preset_title;
use super::menus::*;
use super::*;
use crate::peripherals::workshop::sensitivity::STARTERS;

const COLORS: [Ink; 6] = [0xe9eaed, 0xff952d, 0x24d69b, 0xf4dd25, 0xf23ed7, 0x55b9ff];
const TABLE: i32 = 589;
impl Panel {
    pub(super) fn usb_sensor(&mut self, app: &App) {
        let s = &app.studio;
        let Some(r) = &s.mouse else { return };
        let title = s
            .hub
            .starter
            .and_then(|i| STARTERS.get(i))
            .copied()
            .unwrap_or("Paramètres actuels");
        self.title_tools(s, &preset_title(s, 0, title));
        self.side_tools(0);
        let mode = if r.onboard {
            format!("Profil interne {} actif", r.profile)
        } else {
            "Mode logiciel".to_string()
        };
        self.c.rect([LEFT, 148, SIDE_W, 1], 0, EDGE);
        let hot = self.bind([LEFT - 3, 153, SIDE_W + 7, 34], screen(Ui::FoldStarters));
        self.c.text(
            [LEFT, 153, SIDE_W - 14, 34],
            "Préréglages sélectionnés",
            -13,
            if hot { ACCENT } else { WHITE },
        );
        self.c.glyph(
            [LEFT + 170, 153, 22, 34],
            if s.hub.folded { '\u{e70d}' } else { '\u{e70e}' },
            11,
            WHITE,
        );
        if !s.hub.folded {
            for (i, label) in STARTERS.iter().enumerate() {
                self.side_item(
                    188 + i as i32 * 31,
                    label,
                    screen(Ui::Starter(i)),
                    s.hub.starter == Some(i),
                    !s.locked(),
                );
            }
        }
        let (y, n) = if s.hub.folded { (195, 12) } else { (540, 2) };
        self.preset_list(s, 0, y, n);
        self.c.rect([LEFT, 701, SIDE_W, 1], 0, EDGE);
        self.c.text([LEFT, 706, SIDE_W, 26], mode, 13, SUB);
        self.hub_status(s, Device::Mouse, AUX, 544);
        self.dpi_table(app, false);
    }
    pub(super) fn dpi_table(&mut self, app: &App, internal: bool) {
        let s = &app.studio;
        let Some(r) = &s.mouse else { return };
        let bank = s.bank.as_ref().filter(|_| internal);
        let imported = s.imported_dpi.filter(|_| !internal);
        let count = if internal || imported.is_some() { 5 } else { 6 };
        let row = if internal { s.stage } else { s.live_row() }.min(count - 1);
        let sensor = if internal {
            s.current_stage()
        } else {
            Some(s.mt.sensor)
        };
        let knob = |axis| {
            if internal {
                Knob::Stage(axis)
            } else {
                Knob::Dpi(axis)
            }
        };
        let ok = !s.locked();
        let primary = knob(0);
        let label = if internal { "Palier" } else { "Niveau" };
        self.c.text([X + 5, 151, 134, 30], label, 13, SUB);
        self.c.text([X + 417, 151, 91, 30], "DPI", 13, SUB);
        self.c.mid(
            [X + 517, 151, 62, 30],
            if imported.is_some() {
                "Activé"
            } else {
                "Sélection"
            },
            13,
            SUB,
        );
        for (i, &color) in COLORS.iter().enumerate().take(count) {
            let on = row == i;
            let y = 185 + i as i32 * 48;
            let (mut value, action, usable) = if let Some(b) = bank {
                (b.stages[i].map(|v| v.x), U::Stage(i), true)
            } else if let Some(t) = imported {
                let v = t.stage(i);
                (
                    t.entries[i].map(|e| e.x),
                    U::ImportedStage(i),
                    v.is_some_and(|sensor| r.allows(&mouse::Tune { sensor, ..s.mt })),
                )
            } else {
                let dpi = crate::suite::dpi()[i];
                (Some(dpi), U::Dpi(dpi), r.dpi.binary_search(&dpi).is_ok())
            };
            if on {
                value = sensor.map(|v| v.x);
            }
            let b = [
                X - 6,
                y,
                if imported.is_some() {
                    TABLE - 70
                } else {
                    TABLE
                },
                43,
            ];
            let hot = ok && usable && self.bind(b, act(action));
            if on || hot {
                self.c
                    .rect([X - 6, y, TABLE, 43], 5, if on { ACCENT_BG } else { WELL });
            }
            self.c.rect([X + 5, y + 6, 3, 31], 1, color);
            self.c.mid(
                [X + 10, y, 36, 43],
                (i + 1).to_string(),
                -14,
                if usable { WHITE } else { FADE },
            );
            if let Some(b) = bank {
                for (j, (index, text)) in [(b.default, "D"), (b.shift, "S")].into_iter().enumerate()
                {
                    if index as usize == i {
                        self.c
                            .mid([X + 42 + (j as i32) * 14, y, 14, 43], text, -11, color);
                    }
                }
            } else if on {
                self.c.glyph([X + 40, y, 23, 43], '\u{e8b0}', 14, WHITE);
            }
            let input = [X + 402, y + 5, 98, 33];
            if let Some(dpi) = value {
                let track = [X + 84, y + 4, 299, 35];
                if on {
                    self.rail(s, primary, track, true);
                    self.number_field(app, primary, input, dpi);
                } else {
                    self.bar(track, s.dpi_ratio(dpi), hot, usable);
                    self.c.panel(input, 5, 0, EDGE);
                    self.c.mid(
                        input,
                        dpi.to_string(),
                        -14,
                        if usable { SOFT } else { FADE },
                    );
                }
            } else {
                self.c.text(
                    [X + 82, y, 290, 43],
                    if internal {
                        "Palier vide"
                    } else {
                        "Palier inactif"
                    },
                    13,
                    FADE,
                );
            }
            if let Some(t) = imported {
                self.toggle(
                    [X + 516, y, 48, 42],
                    screen(Ui::ToggleLevel(i)),
                    t.enabled[i],
                    s.can_toggle_level(i),
                );
                continue;
            }
            self.c.dot(
                X + 547,
                y + 21,
                8,
                if on {
                    BLUE
                } else if hot {
                    SOFT
                } else {
                    0x525458
                },
            );
            self.c.dot(
                X + 547,
                y + 21,
                if on { 4 } else { 6 },
                if on { WHITE } else { 0x060607 },
            );
        }
        let p = if count == 5 { 436 } else { 484 };
        self.c.rect([X, p, TABLE - 5, 1], 0, EDGE);
        self.c.text(
            [X, p + 7, 213, 34],
            format!("Niveau {}   ·   Axe X", row + 1),
            -14,
            WHITE,
        );
        if let Some(v) = sensor {
            self.steps(
                s,
                primary,
                [X + 178, p + 8, 137, 32],
                format!("{} DPI", v.x),
            );
            self.c
                .right([X + 324, p + 7, 201, 36], "Lier les axes X et Y", 13, SOFT);
            self.toggle([X + 526, p + 7, 51, 36], act(U::Link), s.axes_linked(), ok);
            if !s.axes_linked() {
                self.c.text([X, p + 47, 69, 34], "Axe Y", -14, WHITE);
                self.rail(s, knob(1), [X + 84, p + 47, 299, 34], true);
                self.number_field(app, knob(1), [X + 402, p + 48, 98, 33], v.y);
            }
        }
        if let Some(b) = bank {
            let present = sensor.is_some() && ok;
            let is_default = b.default as usize == row;
            let shift = b.shift as usize == row;
            for (i, (text, a, on, enabled)) in [
                ("Par défaut", U::DefaultStage, is_default, present),
                ("DPI Shift", U::ShiftStage, shift, present),
                ("Capteur + clics", U::Copy, false, ok),
                (
                    "Vider",
                    U::ClearStage,
                    false,
                    present && !is_default && !shift,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                self.chip(
                    cell([X, 538, TABLE - 5, 36], i, 4, 7),
                    text,
                    act(a),
                    on,
                    enabled,
                );
            }
            self.c.text(
                [X, 590, TABLE, 28],
                "D   Par défaut        S   DPI Shift",
                13,
                SUB,
            );
            if s.imported_dpi.is_some() {
                self.button(
                    [X, 625, 236, 36],
                    "Copier la table de sensibilité",
                    act(U::CopyStages),
                    false,
                    ok,
                );
            }
        } else {
            if let Some(t) = imported {
                self.chip(
                    [X, 538, 135, 35],
                    "Par défaut",
                    screen(Ui::DpiRole(false)),
                    row == t.default as usize,
                    ok,
                );
                self.chip(
                    [X + 145, 538, 128, 35],
                    "DPI Shift",
                    screen(Ui::DpiRole(true)),
                    t.shift == Some(row as u8),
                    ok,
                );
                self.button(
                    [X + 332, 538, 246, 35],
                    "Revenir aux valeurs rapides",
                    act(U::ClearStages),
                    false,
                    ok,
                );
            }
            self.c.text(
                [X, 589, TABLE, 25],
                if imported.is_some() {
                    "Le niveau choisi, le niveau par défaut et le DPI Shift restent actifs."
                } else {
                    "Sélectionne un niveau puis ajuste le curseur ou saisis les DPI."
                },
                14,
                SOFT,
            );
            self.hub_link(
                [X, 626, 244, 34],
                "Ouvrir la mémoire intégrée",
                tab(PageUsb::Memory),
            );
        }
        for i in [1, 0] {
            let active = i == usize::from(r.wireless);
            let rate = bank.map_or(s.mt.rate, |b| b.rate)[i];
            let y = rate_top(i);
            let title = if i == 1 {
                "Fréquence sans fil"
            } else {
                "Fréquence filaire"
            };
            self.c.text(
                [AUX, y - 32, AUX_W, 28],
                title,
                -14,
                if active || internal { WHITE } else { SUB },
            );
            if active {
                self.c.dot(END - 10, y - 18, 3, BLUE);
            }
            self.drop_down(
                [AUX, y, AUX_W, 35],
                &if rate == 0 {
                    "Indisponible".to_string()
                } else {
                    format!("{rate} Hz")
                },
                Popup::Rate(i),
                ok && (internal || active) && r.speeds[i] != 0,
            );
        }
        self.c.text(
            [AUX, LOD_Y - 32, AUX_W, 28],
            "Hauteur de décrochage",
            -14,
            WHITE,
        );
        let lod = sensor
            .and_then(|v| LODS.get(v.lod.checked_sub(1)? as usize))
            .copied()
            .unwrap_or("—");
        self.drop_down(
            [AUX, LOD_Y, AUX_W, 35],
            lod,
            Popup::Lod,
            ok && sensor.is_some(),
        );
        if !internal {
            self.c.text(
                [AUX, SURFACE_Y - 32, AUX_W, 28],
                "Surface de jeu",
                -14,
                WHITE,
            );
            self.drop_down(
                [AUX, SURFACE_Y, AUX_W, 35],
                SURFACES.get(s.mt.surface as usize).unwrap_or(&"—"),
                Popup::Surface,
                ok,
            );
        }
    }
}
