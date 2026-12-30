use super::menus::SELECT_Y;
use super::*;
impl Panel {
    pub(super) fn usb_memory(&mut self, app: &App) {
        let s = &app.studio;
        let Some(b) = &s.bank else { return };
        let current = s
            .mouse
            .as_ref()
            .map_or(0, |r| if r.onboard { r.profile } else { 0 });
        let free = !s.blocked() && !s.changed_bank();
        self.c
            .text([LEFT, 114, SIDE_W, 31], "Profil en mémoire", -14, WHITE);
        let label = if current == b.number {
            format!("Profil {}   ·   Actif", b.number)
        } else {
            format!("Profil {}", b.number)
        };
        self.drop_down(
            [LEFT, SELECT_Y, SIDE_W, 35],
            &label,
            Popup::Slot,
            !s.locked() && !s.changed_bank(),
        );
        self.side_heading(204, "Mode intégré");
        self.side_item(
            239,
            if current == b.number {
                "Réactiver le profil"
            } else {
                "Activer le profil"
            },
            act(U::Activate),
            false,
            free && b.enabled,
        );
        let other = s.image.as_ref().is_some_and(|image| {
            (0..5).any(|i| i != s.slot && image.bank(i).is_some_and(|v| v.enabled))
        });
        self.side_item(
            274,
            if b.enabled {
                "Retirer du cycle"
            } else {
                "Inclure au cycle"
            },
            act(U::Enable),
            false,
            free && current != b.number && (!b.enabled || other),
        );
        self.side_item(
            309,
            "Charger la sauvegarde",
            act(U::Restore),
            false,
            !s.locked(),
        );
        self.side_heading(360, "Réglages du profil");
        for (i, (name, view)) in [
            ("Paliers de DPI", PageUsb::Memory),
            ("Affectations", PageUsb::Buttons),
            ("Énergie et clics", PageUsb::Options),
        ]
        .into_iter()
        .enumerate()
        {
            self.side_item(400 + i as i32 * 34, name, tab(view), s.view == view, true);
        }
        self.side_item(
            502,
            "Molette",
            screen(Ui::Show(Display::Wheel)),
            false,
            true,
        );
        self.side_heading(560, "Réglages logiciels");
        self.side_item(598, "Sensibilité", tab(PageUsb::Sensor), false, true);
        self.side_item(632, "Configuration HITS", tab(PageUsb::Clicks), false, true);
        self.side_item(666, "Atelier X3", tab(PageUsb::Workshop), false, true);
        self.title_tools(s, &format!("Profil interne {}", b.number));
        if let Some(key) = s.mapping {
            self.c
                .text([X, 168, 392, 40], memory::KEYS[key], -17, WHITE);
            self.button(
                [END - 102, 169, 102, 37],
                "Retour",
                act(U::CloseMap),
                false,
                true,
            );
            if let Some(mods) = s.keyboard {
                for (i, (name, bit)) in memory::keyboard::MODS.iter().enumerate() {
                    self.chip(
                        cell([X, 221, WIDTH, 38], i, 4, 6),
                        name,
                        act(U::ModKey(*bit)),
                        mods & bit != 0,
                        true,
                    );
                }
                for (i, (label, code)) in memory::keyboard::options().iter().enumerate() {
                    let y = 271 + (i / 8) as i32 * 43;
                    self.chip(
                        cell([X, y, WIDTH, 37], i % 8, 8, 5),
                        label,
                        act(U::Key(*code)),
                        b.keys[s.layer][key] == [128, 2, mods, *code],
                        !s.locked(),
                    );
                }
                return;
            }
            self.button(
                [END - 307, 169, 196, 37],
                "Touche ou raccourci…",
                act(U::Keyboard),
                false,
                !s.locked(),
            );
            for (i, (name, _)) in memory::BINDINGS.iter().enumerate() {
                let y = 224 + (i / 4) as i32 * 44;
                self.chip(
                    cell([X, y, WIDTH, 38], i % 4, 4, 6),
                    name,
                    act(U::Binding(i)),
                    Some(b.keys[s.layer][key]) == memory::keyboard::shortcut(i),
                    !s.locked(),
                );
            }
            return;
        }

        if s.view == PageUsb::Options {
            self.c.text([X, 165, 345, 35], "Clics HITS", -17, WHITE);
            self.button(
                [END - 203, 165, 203, 35],
                "Copier mes clics HITS",
                act(U::CopyClicks),
                false,
                !s.locked() && b.clicks != s.mt.clicks,
            );
            for (i, c) in b.clicks.iter().enumerate() {
                let name = if i == 0 { "Gauche" } else { "Droit" };
                let y = 218 + 42 * i as i32;
                self.c.text([X, y, 132, 34], name, -14, SOFT);
                self.c.text(
                    [X + 180, y, 178, 34],
                    format!("Activation    {}", c.point),
                    14,
                    WHITE,
                );
                self.c.text(
                    [X + 390, y, 218, 34],
                    format!("Retour haptique    {}", c.force),
                    14,
                    WHITE,
                );
                self.c.text(
                    [X + 645, y, 220, 34],
                    format!(
                        "Clic rapide    {}",
                        if c.enabled {
                            format!("niveau {}", c.rapid)
                        } else {
                            "désactivé".into()
                        }
                    ),
                    14,
                    WHITE,
                );
            }
            self.c.rect([X, 316, WIDTH, 1], 0, EDGE);
            self.c
                .text([X, 335, 338, 34], "Correction de trajectoire", -15, WHITE);
            self.toggle(
                [END - 56, 335, 56, 34],
                act(U::Snap),
                b.snap == 1,
                b.snap <= 1 && !s.locked(),
            );
            self.c
                .text([X, 383, 300, 34], "Molette   ·   Mode BHOP", -15, WHITE);
            self.hub_link(
                [END - 153, 383, 153, 34],
                "Régler la molette",
                screen(Ui::Show(Display::Wheel)),
            );
            self.c.rect([X, 445, WIDTH, 1], 0, EDGE);
            let sleep_known = b.standby != u16::MAX && b.sleep != u16::MAX;
            for (i, (label, times, selected)) in [
                ("Économie d’énergie", [30, 60, 120, 300], b.standby),
                ("Veille prolongée", [120, 300, 600, 1800], b.sleep),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 481 + i as i32 * 55;
                self.c.text([X, y, 243, 37], label, -15, SOFT);
                for (j, secs) in times.into_iter().enumerate() {
                    let control = if i == 0 {
                        U::Standby(secs)
                    } else {
                        U::Sleep(secs)
                    };
                    let valid = if i == 0 {
                        secs < b.sleep
                    } else {
                        secs > b.standby
                    };
                    self.chip(
                        cell([X + 175, y, WIDTH - 175, 37], j, 4, 5),
                        if secs < 60 {
                            format!("{secs} s")
                        } else {
                            format!("{} min", secs / 60)
                        },
                        act(control),
                        selected == secs,
                        valid && sleep_known && !s.locked(),
                    );
                }
            }
            return;
        }

        if s.view == PageUsb::Buttons {
            for (i, text) in ["Normal", "G-Shift"].into_iter().enumerate() {
                self.chip(
                    [END - 230 + 118 * i as i32, 71, 112, 35],
                    text,
                    act(U::Layer(i)),
                    s.layer == i,
                    !s.locked(),
                );
            }
            self.render_product(s, Device::Mouse);
            let home = s.camera() == Camera::home(Device::Mouse);
            for (i, (x, y, px, py)) in [
                (307, 188, 675, 258),
                (986, 188, 777, 258),
                (986, 313, 726, 263),
                (307, 474, 624, 376),
                (307, 341, 624, 333),
            ]
            .into_iter()
            .enumerate()
            {
                let enabled = (s.layer != 0 || i != 0) && !s.locked();
                let area = [x, y, 186, 69];
                let hot = enabled && self.bind(area, act(U::Map(i)));
                if home {
                    let start = if x < 500 { x + 186 } else { x };
                    let bend = if x < 500 { start + 57 } else { start - 57 };
                    self.c.line(
                        &[(start, y + 34), (bend, y + 34), (px, py)],
                        1.2,
                        if hot { ACCENT } else { 0x4b4c50 },
                    );
                    self.c.dot(px, py, 6, if enabled { BLUE } else { FADE });
                    self.c.dot(px, py, 3, WHITE);
                }
                self.c.panel(
                    area,
                    6,
                    if hot { ACCENT_BG } else { 0 },
                    if hot { BLUE } else { EDGE },
                );
                self.c
                    .text([x + 11, y + 6, 163, 25], memory::KEYS[i], 13, SUB);
                self.c.text(
                    [x + 11, y + 29, 163, 33],
                    b.label(s.layer, i),
                    -14,
                    if enabled { WHITE } else { SUB },
                );
            }
            self.c.mid(
                [X, 648, WIDTH, 23],
                if s.layer == 0 {
                    "Le clic gauche principal reste protégé."
                } else {
                    "Associe G-Shift à un bouton normal pour activer cette couche."
                },
                13,
                SUB,
            );
            return;
        }
        self.dpi_table(app, true);
    }
}
