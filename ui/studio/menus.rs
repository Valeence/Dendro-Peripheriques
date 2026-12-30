use super::*;
pub(super) const LODS: [&str; 3] = ["Basse", "Moyenne", "Haute"];
pub(super) const SURFACES: [&str; 3] = ["Automatique", "Activée", "Désactivée"];
pub(super) const SIDES: [&str; 3] = ["Clic gauche", "Clic droit", "Tous (G + D)"];
pub(super) const AUX: i32 = 951;
pub(super) const AUX_W: i32 = END - AUX;
pub(super) fn rate_top(i: usize) -> i32 {
    if i == 1 {
        197
    } else {
        279
    }
}
pub(super) const SELECT_Y: i32 = 151;
pub(super) const LOD_Y: i32 = 361;
pub(super) const SURFACE_Y: i32 = 443;
pub(super) const PAIR_Y: i32 = 226;

impl Panel {
    pub(in crate::ui) fn hub_popup(&mut self, app: &App) {
        let s = &app.studio;
        let Some(popup) = s.hub.popup else { return };
        let mut items: Vec<(String, A, bool, bool)> = Vec::new();
        let mut row = |text: &str, a: A, selected: bool, enabled: bool| {
            items.push((text.to_owned(), a, selected, enabled))
        };
        let enabled = !s.locked();
        let (x, y, w) = match popup {
            Popup::Device => {
                row(
                    "PRO X3 SUPERSTRIKE",
                    tab(PageUsb::Sensor),
                    s.view.device() == Some(Device::Mouse),
                    true,
                );
                row(
                    "DARK MOUNT   ·   IO Center",
                    A::Gear(Gear::Embed(Vendor::Io)),
                    false,
                    true,
                );
                row(
                    "A50 X",
                    tab(PageUsb::Equalizer),
                    s.view.device() == Some(Device::Headset),
                    true,
                );
                for (name, page) in [
                    ("Profils", PageUsb::Profiles),
                    ("Préréglages", PageUsb::Presets),
                    ("Atelier PRO X3", PageUsb::Workshop),
                ] {
                    row(name, tab(page), s.view == page, true);
                }
                if crate::suite::modules().pc {
                    row("Retour à Mon PC", A::Tab(Page::Home), false, true);
                }
                (54, 59, 327)
            }
            Popup::Profiles => {
                row("Profils de ce PC", tab(PageUsb::Profiles), false, true);
                if s.hub.first != 0 {
                    row("↑  Précédents", screen(Ui::Paging(-8)), false, true);
                }
                for (i, p) in s.book.profiles.iter().enumerate().skip(s.hub.first).take(8) {
                    let supported = (p.values.mouse.is_some() && s.mouse.is_some())
                        || (p.values.headset.is_some() && s.headset.is_some());
                    row(
                        &p.name,
                        screen(Ui::Profile(i)),
                        Some(i) == s.hub.profile.or(s.active),
                        enabled && supported && !s.dirty(),
                    );
                }
                if s.hub.first + 8 < s.book.profiles.len() {
                    row("↓  Suivants", screen(Ui::Paging(8)), false, true);
                }
                if s.dirty() {
                    row(
                        "Termine l’aperçu en cours",
                        screen(Ui::Dismiss),
                        false,
                        false,
                    );
                }
                row("+  Créer un profil", screen(Ui::Create), false, enabled);
                (884, 59, 239)
            }
            Popup::Side => {
                for i in [2, 0, 1] {
                    row(
                        SIDES[i],
                        screen(Ui::Pair(i)),
                        i == if s.sync { 2 } else { s.side },
                        enabled,
                    );
                }
                (LEFT, PAIR_Y + 38, SIDE_W)
            }
            Popup::Rate(index @ 0..=1) => {
                let Some(r) = &s.mouse else { return };
                let editable = enabled && (s.view.internal() || usize::from(r.wireless) == index);
                let rates = if s.view.internal() {
                    s.bank.as_ref().map_or(s.mt.rate, |b| b.rate)
                } else {
                    s.mt.rate
                };
                for (i, hz) in mouse::HZ.into_iter().enumerate() {
                    if r.speeds[index] & (1 << i) != 0 {
                        row(
                            &format!("{hz} Hz"),
                            act(U::Rate(index, hz)),
                            rates[index] == hz,
                            editable,
                        );
                    }
                }
                (AUX, rate_top(index) + 38, AUX_W)
            }
            Popup::Rate(_) => return,
            Popup::Lod => {
                let internal = s.view.internal();
                let sensor = if internal {
                    s.current_stage()
                } else {
                    Some(s.mt.sensor)
                };
                for (i, label) in LODS.iter().enumerate() {
                    let v = i as u8 + 1;
                    row(
                        label,
                        act(if internal { U::StageLod(v) } else { U::Lod(v) }),
                        sensor.is_some_and(|s| s.lod == v),
                        enabled && sensor.is_some(),
                    );
                }
                (AUX, LOD_Y + 38, AUX_W)
            }
            Popup::Surface => {
                for (i, label) in SURFACES.iter().enumerate() {
                    row(
                        label,
                        act(U::Surface(i as u8)),
                        s.mt.surface == i as u8,
                        enabled,
                    );
                }
                (AUX, SURFACE_Y + 38, AUX_W)
            }
            Popup::Slot => {
                for i in 0..5 {
                    let ok = s.image.as_ref().and_then(|image| image.bank(i)).is_some();
                    row(
                        &format!("Profil {}", i + 1),
                        act(U::Slot(i)),
                        i == s.slot,
                        ok && enabled && !s.changed_bank(),
                    );
                }
                (LEFT, SELECT_Y + 38, SIDE_W)
            }
        };
        // À l'ouverture, les cibles de la page deviennent inaccessibles. Le
        // clic extérieur ferme le menu, sans déclencher le contrôle dessous.
        self.zones
            .retain(|(_, a)| matches!(a, A::Minimize | A::Hide | A::Maximize | A::Exit));
        self.bind([0, 22, W, H - 22], screen(Ui::Dismiss));
        let b = [x, y, w, 12 + items.len() as i32 * 36];
        self.c.occlude(b);
        self.c.panel(b, 7, CARD, 0x43423f);
        for (i, (name, action, selected, ok)) in items.into_iter().enumerate() {
            let top = y + 6 + 36 * i as i32;
            let hot = ok && self.bind([x + 4, top, w - 8, 36], action);
            if hot {
                self.c.rect([x + 4, top, w - 8, 36], 4, EDGE);
            }
            let color = if !ok {
                FADE
            } else if selected {
                ACCENT
            } else {
                WHITE
            };
            self.c.text([x + 14, top, w - 40, 36], name, -13, color);
            if selected {
                self.c
                    .glyph([x + w - 34, top, 29, 36], '\u{e73e}', 13, color);
            }
        }
    }
}
