//! Studio USB. La grille, les menus et le rail partagent la même vue
//! logique que les curseurs. Aucun rendu n'accède aux périphériques.
use super::*;
use crate::peripherals::{
    headset,
    mouse::{self, memory},
    studio::{
        Action as U, Camera, Confirm, Device, Display, Hits, Knob, Popup, Studio, Ui,
        View as PageUsb, APPS, HERO, ROWS,
    },
    Action as Gear, Vendor,
};
mod audio;
mod components;
mod hits;
mod internal;
mod menus;
mod pointer;
mod profiles;
mod workshop;
fn act(a: U) -> A {
    A::Studio(a)
}
pub(super) fn screen(u: Ui) -> A {
    act(U::Screen(u))
}
fn tab(v: PageUsb) -> A {
    act(U::Tab(v))
}
pub(super) const PANEL: Ink = PC_BG;
pub(super) const BLUE: Ink = 0x3d8bff;
const ACCENT: Ink = 0x9cc4ff;
const ACCENT_BG: Ink = 0x11243d;
const WELL: Ink = SIDE;
const GREEN: Ink = 0x8dd3b2;
const X: i32 = 307;
const WIDTH: i32 = 865;
const END: i32 = X + WIDTH;
const LEFT: i32 = 65;
const SIDE_W: i32 = 191;
pub(super) fn usb_header_y() -> i32 {
    if crate::suite::hosted() {
        7
    } else {
        22
    }
}
fn cell([x, y, w, h]: Box2, i: usize, count: usize, gap: i32) -> Box2 {
    let edge = |n: usize| x + (w + gap) * n as i32 / count as i32;
    [edge(i), y, edge(i + 1) - edge(i) - gap, h]
}
impl Panel {
    pub(super) fn usb_studio(&mut self, app: &App) {
        let s = &app.studio;
        let title = match s.view {
            PageUsb::Profiles => "Profils",
            PageUsb::Presets => "Préréglages",
            PageUsb::Workshop => "Atelier PRO X3",
            v if v.device() == Some(Device::Mouse) => "PRO X3 SUPERSTRIKE",
            _ => "A50 X",
        };
        self.hub_header(s, title);
        let Some(d) = s.view.device() else {
            if s.view == PageUsb::Workshop {
                self.x3(app);
                return;
            }
            if s.view == PageUsb::Profiles {
                self.usb_profiles(app);
            } else {
                self.usb_presets(app);
            }
            self.usb_footer(s, None);
            return;
        };
        let mouse = d == Device::Mouse;
        let inspect = s.hub.display == Display::Inspect;
        let wheel = s.hub.display == Display::Wheel;
        let label = if inspect {
            "Vue 3D"
        } else if wheel {
            "Molette"
        } else {
            match s.view {
                PageUsb::Sensor => "Sensibilité",
                PageUsb::Memory => "Mémoire intégrée",
                PageUsb::Clicks => "Configuration HITS",
                PageUsb::Buttons => "Affectations",
                PageUsb::Options => "Paramètres",
                PageUsb::Equalizer => "Casque",
                PageUsb::Microphone => "Microphone",
                PageUsb::Mixer => "Routage",
                PageUsb::Windows => "Canaux Windows",
                _ => "Paramètres",
            }
        };
        self.c.panel([49, 64, 223, 683], 10, PANEL, EDGE);
        self.c.text([LEFT, 71, SIDE_W, 35], label, -16, WHITE);
        self.device_rail(s, mouse);
        let connected = if mouse {
            s.mouse.is_some()
        } else {
            s.headset.is_some()
        };
        if inspect || !connected {
            self.inspect_usb(s, d, connected);
        } else if s.view.internal() && s.bank.is_none() {
            self.device_actions(s, d);
            self.c
                .mid([X, 303, WIDTH, 49], "Mémoire indisponible", -24, WHITE);
            self.c.mid(
                [X, 353, WIDTH, 30],
                "Lecture incomplète. Aucune écriture n’est autorisée.",
                15,
                SUB,
            );
            self.button(
                [X + (WIDTH - 166) / 2, 410, 166, 43],
                "Réessayer",
                act(U::Refresh),
                true,
                !s.busy(),
            );
        } else {
            match s.view {
                PageUsb::Sensor => self.usb_sensor(app),
                PageUsb::Clicks => self.usb_clicks(app),
                PageUsb::Options if wheel => self.usb_wheel(app),
                PageUsb::Memory | PageUsb::Buttons | PageUsb::Options => self.usb_memory(app),
                PageUsb::Equalizer | PageUsb::Microphone => self.usb_eq(app),
                PageUsb::Sound => self.usb_sound(app),
                PageUsb::Mixer => self.usb_stream(s),
                PageUsb::Windows => self.usb_windows(s),
                _ => {}
            }
        }
        self.usb_footer(s, Some(d));
    }
    fn device_rail(&mut self, s: &Studio, mouse: bool) {
        use PageUsb::*;
        let inspect = s.hub.display == Display::Inspect;
        let wheel = s.hub.display == Display::Wheel;
        let show = screen(Ui::Show(if inspect {
            Display::Settings
        } else {
            Display::Inspect
        }));
        let mut rows = if mouse {
            vec![
                (76, '\u{e7c9}', "Sensibilité", tab(Sensor)),
                (114, '\u{e710}', "Affectations", tab(Buttons)),
                (152, '\u{e962}', "Molette", screen(Ui::Show(Display::Wheel))),
                (190, '\u{e9e9}', "Configuration HITS", tab(Clicks)),
                (228, '\u{e950}', "Mémoire intégrée", tab(Memory)),
            ]
        } else {
            vec![
                (76, '\u{e7f6}', "Casque", tab(Equalizer)),
                (114, '\u{e720}', "Microphone", tab(Microphone)),
                (152, '\u{e8ab}', "Routage", tab(Mixer)),
                (190, '\u{e7f4}', "Canaux Windows", tab(Windows)),
            ]
        };
        if mouse {
            rows.push((580, '\u{e90f}', "Atelier X3", tab(Workshop)));
        }
        rows.extend([
            (619, '\u{e8a9}', "Préréglages", tab(Presets)),
            (658, '\u{e809}', "Vue 3D", show),
            (
                710,
                '\u{e713}',
                "Paramètres",
                tab(if mouse { Options } else { Sound }),
            ),
        ]);
        for (y, icon, _, action) in &rows {
            let y = *y;
            let on = if inspect {
                *action == show
            } else if wheel {
                y == 152
            } else {
                *action == tab(s.view)
            };
            let b = [8, y, 33, 33];
            let hot = self.bind(b, *action);
            let bg = if on {
                ACCENT_BG
            } else if hot {
                CARD
            } else {
                BG
            };
            if on || hot {
                self.c.rect(b, 7, bg);
            }
            if on {
                self.c.rect([0, y + 6, 2, 21], 1, BLUE);
            }
            if y == 710 {
                self.c.rect([9, 702, 31, 1], 0, EDGE);
            }
            let ink = if on {
                ACCENT
            } else if hot {
                WHITE
            } else {
                SUB
            };
            if y == 76 && mouse {
                for (u, v) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                    self.c.line(
                        &[
                            (24 + u * 4, y + 16 + v * 9),
                            (24 + u * 8, y + 16 + v * 9),
                            (24 + u * 8, y + 16 + v * 5),
                        ],
                        1.5,
                        ink,
                    );
                }
                self.c.dot(24, y + 16, 3, ink);
                self.c.dot(24, y + 16, 2, bg);
            } else if *action == show {
                self.c.line(
                    &[
                        (16, y + 11),
                        (24, y + 7),
                        (32, y + 11),
                        (32, y + 21),
                        (24, y + 26),
                        (16, y + 21),
                        (16, y + 11),
                        (24, y + 16),
                        (32, y + 11),
                    ],
                    1.3,
                    ink,
                );
                self.c.line(&[(24, y + 16), (24, y + 26)], 1.3, ink);
            } else {
                if mouse && y == 114 {
                    self.c.panel([16, y + 8, 17, 17], 2, ink, ink);
                    self.c.rect([17, y + 9, 15, 15], 1, bg);
                }
                self.c
                    .glyph(b, *icon, if y == 114 && mouse { 11 } else { 16 }, ink);
            }
        }
        if let Some((_, _, name, _)) = rows.iter().find(|r| Some(r.3) == self.hover) {
            self.c
                .text([405, usb_header_y(), 295, 31], name, 13, ACCENT);
        }
    }
    fn device_actions(&mut self, s: &Studio, d: Device) {
        self.hub_status(s, d, LEFT, 113);
        self.c.rect([LEFT, 153, SIDE_W, 1], 0, EDGE);
        let rows: &[(&str, PageUsb)] = if d == Device::Mouse {
            &[
                ("Sensibilité", PageUsb::Sensor),
                ("Affectations", PageUsb::Buttons),
                ("Clics HITS", PageUsb::Clicks),
                ("Mémoire intégrée", PageUsb::Memory),
                ("Paramètres", PageUsb::Options),
                ("Atelier X3", PageUsb::Workshop),
            ]
        } else {
            &[
                ("Casque", PageUsb::Equalizer),
                ("Microphone", PageUsb::Microphone),
                ("Routage", PageUsb::Mixer),
                ("Niveaux Windows", PageUsb::Windows),
                ("Son et base", PageUsb::Sound),
            ]
        };
        for (i, (name, view)) in rows.iter().enumerate() {
            self.side_item(168 + i as i32 * 40, name, tab(*view), false, true);
        }
        self.side_item(652, "Profils", tab(PageUsb::Profiles), false, true);
        self.side_item(692, "Préréglages", tab(PageUsb::Presets), false, true);
    }
    fn inspect_usb(&mut self, s: &Studio, d: Device, connected: bool) {
        self.device_actions(s, d);
        self.stage_title(if d == Device::Mouse {
            "PRO X3 SUPERSTRIKE"
        } else {
            "ASTRO A50 X"
        });
        self.render_product(s, d);
        if connected {
            let info = if d == Device::Mouse {
                s.mouse.as_ref().map(|r| {
                    format!(
                        "{} × {} DPI    ·    {} Hz    ·    {}",
                        r.tune.sensor.x,
                        r.tune.sensor.y,
                        r.tune.rate[usize::from(r.wireless)],
                        if r.onboard {
                            format!("Profil interne {}", r.profile)
                        } else {
                            "Mode logiciel".to_string()
                        }
                    )
                })
            } else {
                s.headset.as_ref().map(|r| {
                    format!(
                        "Micro {}    ·    Bluetooth {}",
                        match r.mic {
                            Some(true) => "actif",
                            Some(false) => "coupé",
                            _ => "—",
                        },
                        match r.bluetooth {
                            Some(true) => "actif",
                            Some(false) => "inactif",
                            _ => "—",
                        }
                    )
                })
            };
            self.c
                .mid([X, 645, WIDTH, 25], info.unwrap_or_default(), 14, SOFT);
            self.hub_link(
                [END - 196, 71, 196, 35],
                "Retour aux réglages",
                screen(Ui::Show(Display::Settings)),
            );
        } else {
            let errors = &s.errors[usize::from(d == Device::Headset)];
            self.c.text(
                [X, 109, WIDTH - 175, 32],
                if s.busy() {
                    "Connexion USB…"
                } else if errors.is_empty() {
                    "Hors ligne. Branche l’appareil puis actualise."
                } else {
                    errors
                },
                14,
                SUB,
            );
            self.button(
                [END - 151, 75, 151, 35],
                "Réessayer",
                act(U::Refresh),
                true,
                !s.busy(),
            );
        }
    }
    fn usb_hover(&self, s: &Studio) -> Option<(u8, &'static str, PageUsb)> {
        if s.locked() {
            return None;
        }
        let id = match self.hover {
            Some(A::Studio(U::Part(i))) => i,
            Some(A::Studio(U::Map(i))) if s.view == PageUsb::Buttons => i as u8 + 1,
            Some(A::Studio(U::Side(i))) if s.view == PageUsb::Clicks => i as u8 + 1,
            _ => return None,
        };
        let (label, page) = match (s.view.device()?, id) {
            (Device::Mouse, 1..=5)
                if s.bank.is_some() && (s.view == PageUsb::Buttons || id >= 3) =>
            {
                (memory::KEYS[id as usize - 1], PageUsb::Buttons)
            }
            (Device::Mouse, 1 | 2) => (memory::KEYS[id as usize - 1], PageUsb::Clicks),
            (Device::Mouse, 9) => ("Capteur", PageUsb::Sensor),
            (Device::Headset, 6) => ("Microphone", PageUsb::Microphone),
            (Device::Headset, 7) => ("Oreillette", PageUsb::Equalizer),
            (Device::Headset, 8 | 10) => ("Base de charge", PageUsb::Sound),
            _ => return None,
        };
        Some((id, label, page))
    }
    fn render_product(&mut self, s: &Studio, d: Device) {
        let focus = self.usb_hover(s);
        super::gear_model::draw(&mut self.c, s, d, focus.map(|v| v.0));
        self.bind(HERO, act(U::Drag(Knob::Orbit, 0, 0)));
        let cx = HERO[0] + HERO[2] / 2;
        self.c.panel([cx - 51, 617, 54, 21], 5, CARD, EDGE);
        self.icon([cx - 85, 612, 32, 31], '\u{e738}', 12, act(U::Zoom(-10)));
        self.c.mid(
            [cx - 53, 612, 58, 31],
            format!("{} %", s.camera().zoom),
            211,
            WHITE,
        );
        self.icon([cx + 5, 612, 32, 31], '\u{e710}', 12, act(U::Zoom(10)));
        self.icon([cx + 52, 612, 32, 31], '\u{e72c}', 14, act(U::Home));
        if let Some((_, label, _)) = focus {
            self.c.right([END - 201, 610, 201, 33], label, -14, ACCENT);
        }
    }
    fn usb_footer(&mut self, s: &Studio, d: Option<Device>) {
        let left = if d.is_some() { X } else { 110 };
        let (msg, bad) = s.status();
        let authority = d == Some(Device::Mouse) && s.mouse.as_ref().is_some_and(|r| r.onboard);
        let fallback = if d.is_none() {
            "Les profils sont sauvegardés sur ce PC."
        } else if s.model_visible() {
            "Glisse pour tourner le modèle. Clique pour ouvrir une zone."
        } else if authority && !s.view.internal() {
            "Mémoire intégrée active. Le mode logiciel demande confirmation."
        } else {
            "Les changements restent en aperçu jusqu’à confirmation."
        };
        let text = if !msg.is_empty()
            && (bad || s.busy() || s.dirty() || !msg.starts_with("Lecture USB terminée"))
        {
            msg
        } else {
            fallback
        };
        let (one, two) = super::text::two_lines(text, if d.is_some() { 66 } else { 96 });
        self.c.rect([left, 682, END - left, 1], 0, EDGE);
        self.c.glyph(
            [left, 696, 24, 39],
            if bad { '\u{e7ba}' } else { '\u{e946}' },
            14,
            if bad { RED } else { SUB },
        );
        let width = if d.is_some() { 522 } else { 936 };
        self.c.text(
            [left + 31, if two.is_empty() { 700 } else { 689 }, width, 28],
            one,
            13,
            if bad { RED } else { SOFT },
        );
        self.c.text(
            [left + 31, 714, width, 28],
            two,
            13,
            if bad { RED } else { SUB },
        );
        if let Some(d) = d {
            let internal = s.view.internal();
            let dirty = if s.view == PageUsb::Windows {
                s.changed_windows()
            } else if internal {
                s.changed_bank()
            } else {
                s.changed(d)
            };
            let can = if internal || s.view == PageUsb::Windows {
                dirty && !s.blocked()
            } else {
                s.can_apply(d)
            };
            let label = if internal {
                "Écrire en mémoire"
            } else if authority {
                "Mode logiciel"
            } else {
                "Appliquer"
            };
            self.button(
                [870, 696, 107, 39],
                "Annuler",
                act(U::Reset),
                false,
                dirty && !s.locked(),
            );
            self.button(
                [992, 696, 180, 39],
                label,
                act(U::Apply),
                true,
                can && !s.locked(),
            );
        }
    }
}
