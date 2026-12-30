//! Galerie plein écran dans l'onglet Périphériques. Tout le rendu est local.
use super::studio::{screen, BLUE};
use super::*;
use crate::peripherals::{
    studio::{Action as U, Device, Popup, Studio, Ui, View as V},
    Action as G, State, Vendor,
};
mod keyboard;
pub(super) const STAGE: Ink = PC_BG;
const OUTLINE: Ink = 0x393834;
const CYAN: Ink = 0x9cc4ff;
const RULE: Ink = 0x262624;
fn tab(v: V) -> A {
    A::Studio(U::Tab(v))
}

impl Panel {
    pub(super) fn hub_titlebar(&mut self, app: &App) {
        self.c.rect([0, 0, W, H], 0, BG);
        let bar = if crate::suite::hosted() { 45 } else { 60 };
        self.c.rect([0, 0, W, bar], 0, PC_PANEL);
        self.c.rect([0, bar, W, 1], 0, RULE);
        if crate::suite::hosted() {
            return;
        }
        let [left, top, _, height] = DEVICE_CAPTION_BUTTONS;
        self.bind([0, 0, left, 62], A::Drag);
        for (i, (ch, a)) in [
            ('\u{e896}', A::Hide),
            ('\u{e921}', A::Minimize),
            (
                if app.maximized {
                    '\u{e923}'
                } else {
                    '\u{e922}'
                },
                A::Maximize,
            ),
            ('\u{e8bb}', A::Exit),
        ]
        .into_iter()
        .enumerate()
        {
            self.icon(
                [left + 2 + 31 * i as i32, top + 1, 30, height - 2],
                ch,
                10,
                a,
            );
        }
    }
    pub(super) fn peripherals(&mut self, app: &App) {
        let s = &app.studio;
        if s.visible && !matches!(app.gear.state, State::Failed(_)) {
            self.usb_studio(app);
        } else if let Some(v) = app.gear.current {
            self.gear_toolbar(app, v);
            return;
        } else {
            self.gallery(app);
        }
        self.hub_popup(app);
    }
    pub(super) fn hub_header(&mut self, s: &Studio, title: &str) {
        let y = super::studio::usb_header_y();
        self.bar.columns = [if s.visible { 208 } else { 181 }, 394];
        if !s.visible {
            self.c
                .text([22, y, 154, 31], "DENDRO PÉRIPHÉRIQUES", 211, SUB);
            self.c.mid([181, y, 86, 31], "Appareils", -14, WHITE);
            self.mark(221, y + 34);
            let b = [272, y, 65, 31];
            let hot = self.bind(b, tab(V::Profiles));
            if hot {
                self.c.rect(b, 6, CARD);
            }
            self.c.mid(b, "Profils", 14, if hot { WHITE } else { SUB });
        } else {
            self.icon([9, y, 40, 32], '\u{e72b}', 15, A::Studio(U::Back));
            self.c
                .text([53, y, 143, 31], "DENDRO PÉRIPHÉRIQUES", 211, SUB);
            let menu = screen(Ui::Open(Popup::Device));
            let b = [208, y, 187, 32];
            if self.bind(b, menu) {
                self.c.rect(b, 6, CARD);
            }
            self.c.mid([208, y, 153, 31], title, -14, WHITE);
            self.mark(281, y + 34);
            self.c.glyph([361, y, 32, 31], '\u{e70d}', 12, SUB);
        }
        let profile = [884, y + 1, 239, 29];
        let hot = self.bind(profile, screen(Ui::Open(Popup::Profiles)));
        self.c
            .panel(profile, 6, 0x10100e, if hot { SUB } else { OUTLINE });
        self.c.glyph([887, y + 1, 34, 29], '\u{e7f4}', 13, CYAN);
        let text = s
            .hub
            .profile
            .and_then(|i| s.book.profiles.get(i))
            .map(|p| format!("Aperçu  ·  {}", p.name))
            .or_else(|| {
                s.active
                    .and_then(|i| s.book.profiles.get(i))
                    .map(|p| p.name.clone())
            })
            .unwrap_or_else(|| "Bureau  ·  Par défaut".into());
        self.c.text([923, y + 1, 169, 29], text, 13, SOFT);
        self.c.glyph([1091, y + 1, 30, 29], '\u{e70d}', 11, SUB);
        self.icon([1146, y, 37, 32], '\u{e77b}', 16, tab(V::Profiles));
        if !s.busy() {
            let tip = match self.hover {
                Some(A::Studio(U::Refresh)) => Some("Actualiser"),
                Some(A::Studio(U::Tab(V::Profiles))) => Some("Mes profils"),
                Some(A::Studio(U::Screen(Ui::Open(Popup::Device)))) => Some("Changer d’appareil"),
                Some(A::Studio(U::Screen(Ui::List(true)))) => Some("Vue en liste"),
                Some(A::Studio(U::Screen(Ui::List(false)))) => Some("Vue en grille"),
                _ => None,
            };
            if let Some(tip) = tip {
                self.c.right([645, y, 176, 32], tip, 13, SUB);
            }
        }
        if s.workshop.occupied() {
            self.button(
                [749, y, 120, 32],
                "Arrêter",
                A::Studio(U::Workshop(crate::peripherals::workshop::Action::Stop)),
                true,
                true,
            );
        } else if s.busy() {
            self.c.right([730, y, 138, 32], "Lecture USB…", 13, SUB);
        } else {
            self.icon([837, y - 2, 36, 36], '\u{e72c}', 15, A::Studio(U::Refresh));
        }
    }
    fn gallery(&mut self, app: &App) {
        let s = &app.studio;
        self.hub_header(s, "");
        self.c.text([43, 75, 90, 32], "Appareils", 211, FADE);
        self.c
            .text([125, 75, 228, 32], "Souris, clavier et casque", -15, WHITE);
        self.c.right([924, 75, 150, 32], "Affichage", 211, FADE);
        for (i, list) in [true, false].into_iter().enumerate() {
            let area = [1086 + i as i32 * 37, 76, 34, 33];
            let hot = self.bind(area, screen(Ui::List(list)));
            if s.hub.list == list || hot {
                self.c.rect(area, 6, CARD);
            }
            let color = if s.hub.list == list || hot {
                CYAN
            } else {
                FADE
            };
            if list {
                for j in 0..2 {
                    self.c.panel(
                        [area[0] + 8, 84 + 10 * j, 18, 7],
                        2,
                        if s.hub.list == list || hot { CARD } else { BG },
                        color,
                    );
                }
            } else {
                for j in 0..4 {
                    self.c.panel(
                        [area[0] + 8 + (j % 2) * 10, 84 + (j / 2) * 10, 7, 7],
                        3,
                        if s.hub.list == list || hot { CARD } else { BG },
                        color,
                    );
                }
            }
        }
        for (i, (x, w, d, label, dest)) in [
            (
                43,
                270,
                Some(Device::Mouse),
                "PRO X3 SUPERSTRIKE",
                tab(V::Sensor),
            ),
            (329, 542, None, "DARK MOUNT", A::Gear(G::Embed(Vendor::Io))),
            (887, 270, Some(Device::Headset), "A50 X", tab(V::Equalizer)),
        ]
        .into_iter()
        .enumerate()
        {
            let list = s.hub.list;
            let area = if list {
                [43, 123 + 178 * i as i32, 1114, 161]
            } else {
                [x, 122, w, 372]
            };
            let [x, y, w, h] = area;
            let hot = self.bind(area, dest);
            self.c.panel(area, 10, STAGE, if hot { BLUE } else { EDGE });
            let (left, top) = if list {
                (x + 232, y + 46)
            } else {
                (x + 19, y + 15)
            };
            self.c.text(
                [left, top, 24, 33],
                format!("{:02}", i + 1),
                211,
                if hot { CYAN } else { FADE },
            );
            self.c.text([left + 30, top, w - 66, 33], label, -15, WHITE);
            let quick = if list { y + 61 } else { y + h - 53 };
            let right = x + w - 54;
            if !list {
                self.c.rect([x + 17, quick - 6, w - 34, 1], 0, RULE);
                self.c.text(
                    [x + 18, quick, w - 130, 38],
                    ["Sensibilité", "Ouvrir dans Dendro", "Égaliseur"][i],
                    -14,
                    if hot { CYAN } else { SOFT },
                );
                self.c.glyph(
                    [right - if d.is_none() { 81 } else { 34 }, quick, 26, 38],
                    '\u{e76c}',
                    11,
                    if hot { CYAN } else { FADE },
                );
                self.gear_shortcuts(app, x, w, i);
            }
            if let Some(device) = d {
                self.hub_status(s, device, left, top + 36);
                let frame = if list {
                    [x + 38, y + 9, 145, 143]
                } else {
                    [x + 15, y + 78, 240, 236]
                };
                super::gear_model::showcase(&mut self.c, device, frame);
                let mouse = device == Device::Mouse;
                let link = if mouse { V::Memory } else { V::Sound };
                self.hub_square(
                    [right, quick, 38, 38],
                    if mouse { '\u{e950}' } else { '\u{e70f}' },
                    tab(link),
                    mouse && s.mouse.as_ref().is_some_and(|m| m.onboard),
                );
                if list {
                    self.button(
                        [x + w - 262, quick, 186, 38],
                        if mouse { "Sensibilité" } else { "Égaliseur" },
                        dest,
                        false,
                        true,
                    );
                }
            } else {
                let installed = app.gear.installed[Vendor::Io.index()];
                self.c
                    .glyph([left - 4, top + 36, 23, 22], '\u{e88e}', 14, SUB);
                self.c.text(
                    [left + 25, top + 36, 355, 22],
                    if installed {
                        "be quiet! IO Center"
                    } else {
                        "IO Center introuvable"
                    },
                    13,
                    SUB,
                );
                keyboard::draw(
                    &mut self.c,
                    if list {
                        [x + 14, y + 43, 195, 76]
                    } else {
                        [x + 16, y + 93, 510, 205]
                    },
                );
                self.hub_square([right - 47, quick, 38, 38], '\u{e765}', dest, false);
                if installed {
                    self.hub_square(
                        [right, quick, 38, 38],
                        '\u{e8a7}',
                        A::Gear(G::External(Vendor::Io)),
                        false,
                    );
                }
                if list {
                    self.button(
                        [x + w - 313, quick, 190, 38],
                        "Ouvrir dans Dendro App",
                        dest,
                        false,
                        true,
                    );
                }
            }
        }
        self.c.rect([43, 678, 1114, 1], 0, RULE);
        let (msg, bad) = s.status();
        if bad || s.dirty() || (!s.busy() && s.mouse.is_none() && s.headset.is_none()) {
            self.c.text(
                [47, 694, 802, 38],
                if bad {
                    msg
                } else if s.dirty() {
                    "Aperçu en cours. Ouvre l’appareil pour confirmer les changements."
                } else {
                    "Aucun appareil Logitech détecté. Vérifie la connexion USB puis actualise."
                },
                14,
                if bad { RED } else { SUB },
            );
        } else {
            self.c.text([43, 695, 130, 38], "Profil actif", 211, FADE);
            let current = s
                .active
                .and_then(|i| s.book.profiles.get(i))
                .map(|p| p.name.as_str())
                .unwrap_or("Bureau");
            self.c.text([143, 695, 665, 38], current, -14, WHITE);
        }
        self.hub_link([875, 696, 126, 37], "Préréglages", tab(V::Presets));
        self.hub_link([1012, 696, 144, 37], "Atelier X3", tab(V::Workshop));
    }
    fn gear_shortcuts(&mut self, app: &App, x: i32, w: i32, column: usize) {
        let io = Vendor::Io;
        let entries = match column {
            0 => vec![
                ("Affectations", tab(V::Buttons)),
                ("Clics HITS", tab(V::Clicks)),
                ("Mémoire intégrée", tab(V::Memory)),
            ],
            1 => {
                let mut entries = vec![("Éclairage et touches", A::Gear(G::Embed(io)))];
                if app.gear.installed[io.index()] {
                    entries.push(("Ouvrir IO Center séparément", A::Gear(G::External(io))));
                }
                entries
            }
            _ => vec![
                ("Microphone", tab(V::Microphone)),
                ("Routage", tab(V::Mixer)),
                ("Canaux Windows", tab(V::Windows)),
            ],
        };
        for (i, (name, action)) in entries.into_iter().enumerate() {
            let y = 514 + 48 * i as i32;
            let hot = self.bind([x, y, w, 48], action);
            if hot {
                self.c.rect([x, y, w, 48], 5, PC_PANEL);
            }
            self.c.rect([x, y, w, 1], 0, RULE);
            self.c.text(
                [x + 8, y, 27, 48],
                format!("{:02}", i + 1),
                211,
                if hot { CYAN } else { FADE },
            );
            self.c.text(
                [x + 40, y, w - 76, 48],
                name,
                -14,
                if hot { CYAN } else { WHITE },
            );
            self.c.glyph(
                [x + w - 30, y, 24, 48],
                '\u{e72a}',
                13,
                if hot { CYAN } else { FADE },
            );
        }
    }
    pub(super) fn hub_link(&mut self, b: Box2, label: &str, action: A) {
        let hot = self.bind(b, action);
        self.c.mid(b, label, -14, if hot { CYAN } else { SOFT });
    }
    pub(super) fn hub_square(&mut self, b: Box2, ch: char, action: A, active: bool) {
        let hot = self.bind(b, action);
        self.c.panel(
            b,
            6,
            if active || hot { BLUE } else { STAGE },
            if active || hot { BLUE } else { OUTLINE },
        );
        self.c.glyph(b, ch, 16, WHITE);
    }
    pub(super) fn hub_status(&mut self, s: &Studio, d: Device, x: i32, y: i32) {
        let reading = match d {
            Device::Mouse => s.mouse.as_ref().map(|m| {
                (
                    m.wireless,
                    m.battery,
                    if m.wireless { "LIGHTSPEED" } else { "USB" },
                )
            }),
            Device::Headset => s.headset.as_ref().map(|h| {
                (
                    !h.docked,
                    h.battery,
                    if h.docked { "Sur la base" } else { "Base USB" },
                )
            }),
        };
        let Some((wireless, battery, mode)) = reading else {
            self.c.text(
                [x, y, 180, 22],
                if s.busy() { "Lecture…" } else { "Hors ligne" },
                14,
                SUB,
            );
            return;
        };
        let mut start = x;
        if let Some(p) = battery {
            let ink = if p <= 20 { RED } else { SOFT };
            self.c.text([start, y, 46, 22], format!("{p} %"), 13, ink);
            self.c.panel([start + 47, y + 5, 9, 13], 2, STAGE, ink);
            self.c.rect([start + 50, y + 3, 3, 2], 0, ink);
            let level = (i32::from(p.min(100)) * 9 / 100).max(1);
            self.c.rect([start + 49, y + 16 - level, 5, level], 0, ink);
            start += 66;
        }
        self.c.glyph(
            [start, y, 16, 22],
            if wireless { '\u{e701}' } else { '\u{e88e}' },
            13,
            SUB,
        );
        self.c.text([start + 24, y, 139, 22], mode, 12, SUB);
    }
    fn gear_toolbar(&mut self, app: &App, v: Vendor) {
        let gear = &app.gear;
        self.c
            .text([22, 6, 195, 32], "DENDRO PÉRIPHÉRIQUES", 211, SUB);
        self.icon([19, 49, 47, 37], '\u{e72b}', 19, A::Gear(G::Detach));
        for tab in Vendor::ALL {
            self.chip(
                [109 + tab.index() as i32 * 180, 51, 172, 36],
                tab.tab(),
                A::Gear(G::Embed(tab)),
                tab == v,
                true,
            );
        }
        if v == Vendor::Io {
            self.c
                .text([492, 52, 280, 34], "be quiet! IO Center", -15, SOFT);
        }
        let inside = gear.state == State::Inside;
        if inside && gear.overflow.iter().any(|b| *b) {
            for (i, (dx, dy, ch)) in [
                (-1, 0, '\u{e76b}'),
                (1, 0, '\u{e76c}'),
                (0, -1, '\u{e70e}'),
                (0, 1, '\u{e70d}'),
            ]
            .into_iter()
            .enumerate()
            {
                if gear.overflow[usize::from(dy != 0)] {
                    self.icon(
                        [814 + i as i32 * 41, 50, 37, 38],
                        ch,
                        15,
                        A::Gear(G::Pan(dx, dy)),
                    );
                }
            }
        }
        self.button(
            [1000, 50, 174, 38],
            if inside { "Détacher" } else { "Retour" },
            A::Gear(G::Detach),
            false,
            true,
        );
        self.c.panel([98, 99, 1090, 650], 10, 0x121315, EDGE);
        if inside {
            return;
        }
        super::gear_art::artwork(&mut self.c, v, 643, 246);
        if let State::Failed(reason) = &gear.state {
            self.c.mid(
                [126, 360, 1034, 44],
                format!("Impossible d’intégrer {}", v.label()),
                -25,
                WHITE,
            );
            self.c.mid([126, 414, 1034, 34], reason, 15, SOFT);
            self.button(
                [425, 483, 206, 45],
                "Réessayer",
                A::Gear(G::Embed(v)),
                true,
                true,
            );
            self.button(
                [646, 483, 215, 45],
                "Ouvrir séparément",
                A::Gear(G::External(v)),
                false,
                gear.installed[v.index()],
            );
        } else {
            self.c.mid(
                [126, 360, 1034, 44],
                format!("Ouverture de {}…", v.label()),
                -25,
                WHITE,
            );
            self.c.mid(
                [126, 414, 1034, 34],
                "La fenêtre du constructeur s’affichera ici.",
                15,
                SUB,
            );
        }
    }
}
