use super::*;
fn percent(value: Option<u8>, max: u16) -> String {
    value.map_or_else(
        || "—".into(),
        |v| format!("{} %", (u16::from(v) * 100 + max / 2) / max),
    )
}
fn dec(v: f32) -> String {
    format!("{v:.2}").replace('.', ",")
}
use super::components::preset_title;
use crate::peripherals::studio::EQ_SPAN;
const EQ_X: i32 = 370;
const TOP: i32 = 198;
const HEIGHT: i32 = 302;
const MID: i32 = TOP + HEIGHT / 2;
fn freq_x(hz: u16) -> i32 {
    EQ_X + ((hz.clamp(20, 20000) as f32 / 20.).log10() / 3. * EQ_SPAN as f32).round() as i32
}
fn hz_label(hz: u16) -> String {
    if hz.is_multiple_of(1000) {
        format!("{}k", hz / 1000)
    } else if hz >= 1000 && hz.is_multiple_of(100) {
        format!("{:.1}k", hz as f32 / 1000.).replace('.', ",")
    } else {
        hz.to_string()
    }
}
// Réponse indicative de dix filtres en cloche. Un calcul continu en
// fréquence reste valable quand deux points se croisent ou se superposent.
// Ce tracé n'effectue aucun traitement sur les échantillons audio.
fn response(curve: &headset::Curve) -> Vec<(i32, i32)> {
    let bands = curve.map(|b| {
        (
            f32::from(b.hz),
            f32::from(b.q) / 32.,
            10f32.powf(f32::from(b.gain) / 400.),
        )
    });
    (0..=EQ_SPAN)
        .step_by(2)
        .map(|p| {
            let hz = 20. * 1000f32.powf(p as f32 / EQ_SPAN as f32);
            let mut power = 1.;
            for (center, q, gain) in bands {
                let d = (q * (hz / center - center / hz)).powi(2);
                power *= (d + gain) / (d + gain.recip());
            }
            let offset = 10. * power.log10().clamp(-0.6, 0.6) * HEIGHT as f32 / 12.;
            (EQ_X + p, MID - offset.round() as i32)
        })
        .collect()
}
const GATES: [(u8, &str); 4] = [
    (0, "Désactivée"),
    (1, "Nuit"),
    (2, "Maison"),
    (4, "Tournoi"),
];
impl Panel {
    pub(super) fn usb_eq(&mut self, app: &App) {
        let s = &app.studio;
        let mic = s.eq_target() == headset::MIC;
        let group = if mic { 3 } else { 2 };
        if mic {
            self.side_tabs(
                111,
                &[
                    ("ÉGALISEUR", screen(Ui::Noise(false))),
                    ("NOISE GATE", screen(Ui::Noise(true))),
                ],
                usize::from(s.hub.gate),
            );
            if s.hub.gate {
                self.title_tools(s, "Porte de bruit du microphone");
                self.side_heading(159, "Environnement");
                for (i, (v, label)) in GATES.into_iter().enumerate() {
                    self.side_item(
                        198 + i as i32 * 36,
                        label,
                        act(U::Gate(v)),
                        s.ht.gate == Some(v),
                        s.ht.gate.is_some() && !s.locked(),
                    );
                }
                self.c.text(
                    [X, 196, WIDTH, 36],
                    "Réduction du bruit ambiant",
                    -18,
                    WHITE,
                );
                self.c.text([X,241,WIDTH,33],"La porte de bruit limite les sons qui passent dans le microphone lorsque tu ne parles pas.",15,SUB);
                for (i, (v, label)) in GATES.into_iter().enumerate() {
                    self.chip(
                        cell([X, 314, WIDTH - 100, 47], i, 4, 12),
                        label,
                        act(U::Gate(v)),
                        s.ht.gate == Some(v),
                        s.ht.gate.is_some() && !s.locked(),
                    );
                }
                if s.ht.gate.is_none() {
                    self.c.text(
                        [X, 384, WIDTH, 29],
                        "Commande indisponible sur cette base.",
                        14,
                        SUB,
                    );
                }
                self.c
                    .text([X, 466, 400, 34], "Retour du microphone", -15, WHITE);
                self.rail(s, Knob::Side, [X + 6, 511, 485, 36], s.ht.side.is_some());
                self.steps(
                    s,
                    Knob::Side,
                    [X + 522, 510, 130, 38],
                    percent(s.ht.side, 6),
                );
                return;
            }
        } else {
            self.side_tools(group);
        }
        let names = if mic {
            ["Neutre", "Clarté", "Chaleur", "Conversation"]
        } else {
            ["Neutre", "Précision", "Musique", "Voix"]
        };
        let choice = s.hub.eq[s.eq_target()];
        let fallback = choice
            .and_then(|i| names.get(i))
            .copied()
            .unwrap_or("Paramètres actuels");
        self.title_tools(s, &preset_title(s, group, fallback));
        self.side_heading(158, "Préréglages sélectionnés");
        for (i, label) in names.into_iter().enumerate() {
            self.side_item(
                195 + 33 * i as i32,
                label,
                act(U::Preset(i)),
                choice == Some(i),
                s.curve().is_some() && !s.locked(),
            );
        }
        self.preset_list(s, group, 341, 9);
        let Some(curve) = s.curve() else {
            self.c.mid(
                [X, 343, WIDTH, 58],
                "Égaliseur indisponible sur cette base",
                -19,
                SOFT,
            );
            return;
        };
        let advanced = s.hub.advanced;
        let hot = self.bind([END - 177, 102, 177, 34], screen(Ui::Advanced));
        self.c.panel(
            [END - 165, 112, 14, 14],
            2,
            if advanced { BLUE } else { 0 },
            if advanced || hot { BLUE } else { SUB },
        );
        if advanced {
            self.c.glyph([END - 165, 112, 14, 14], '\u{e73e}', 10, 0);
        }
        self.c.text(
            [END - 140, 102, 140, 34],
            "Réglages avancés",
            -13,
            if hot { ACCENT } else { WHITE },
        );
        let x_of = |i: usize| {
            if advanced {
                freq_x(curve[i].hz)
            } else {
                EQ_X + EQ_SPAN * i as i32 / 9
            }
        };
        for j in 0..5 {
            let y = TOP + HEIGHT * j / 4;
            if j > 0 && j < 4 {
                self.c.rect(
                    [EQ_X - 34, y, EQ_SPAN + 68, 1],
                    0,
                    if j == 2 { 0x3a3b3e } else { 0x202124 },
                );
            }
            self.c.text(
                [X, y - 13, 41, 26],
                if j == 2 {
                    "0 dB".into()
                } else {
                    (6 - j * 3).to_string()
                },
                12,
                SUB,
            );
        }
        self.c.mid([END - 29, 155, 33, 26], "Hz", 13, SUB);
        if advanced {
            for decade in [10, 100, 1000, 10000] {
                for digit in 1..10 {
                    let hz = decade * digit;
                    if !(20..=20000).contains(&hz) {
                        continue;
                    }
                    let x = freq_x(hz as u16);
                    self.c.rect(
                        [x, TOP, 1, HEIGHT],
                        0,
                        if digit == 1 { EDGE } else { 0x191a1c },
                    );
                    if [1, 2, 3, 5].contains(&digit) {
                        self.c
                            .mid([x - 21, 155, 42, 26], hz_label(hz as u16), 12, SUB);
                    }
                }
            }
            let points = response(curve);
            for (x, y) in &points {
                if *y == MID {
                    continue;
                }
                self.c
                    .rect([*x, MID.min(*y), 2, (MID - *y).abs()], 0, 0x042336);
            }
            self.c.line(&points, 2., BLUE);
        }
        // Le point sélectionné garde la priorité en cas de superposition.
        for i in (0..10)
            .filter(|i| *i != s.band)
            .chain(std::iter::once(s.band))
        {
            let band = curve[i];
            let x = x_of(i);
            let y = MID - (i32::from(band.gain) * HEIGHT / 240);
            let active = s.band == i;
            let target = if advanced {
                [x - 12, y - 12, 24, 24]
            } else {
                [x - 36, TOP - 10, 72, HEIGHT + 20]
            };
            let hot = !s.locked()
                && self.bind(target, act(U::Drag(Knob::Gain(i), TOP + HEIGHT, -HEIGHT)));
            if !advanced {
                let b = [x - 33, 150, 66, 34];
                let over = self.bind(b, act(U::Band(i)));
                self.c.mid(
                    b,
                    hz_label(band.hz),
                    -13,
                    if active || over { ACCENT } else { SOFT },
                );
                self.c.rect(
                    [x - 1, TOP, 2, HEIGHT],
                    1,
                    if hot { 0x73767a } else { 0x333438 },
                );
                if y != MID {
                    self.c
                        .rect([x - 1, y.min(MID), 3, (y - MID).abs()], 1, BLUE);
                }
            }
            if active || hot {
                self.c.dot(x, y, 10, if hot { 0x075788 } else { 0x303134 });
            }
            self.c.dot(x, y, if hot { 7 } else { 6 }, WHITE);
        }
        if advanced {
            self.c.text(
                [X, 521, WIDTH, 28],
                "Glisse un point pour régler la fréquence et le gain. Courbe indicative.",
                13,
                SUB,
            );
        } else {
            for (i, text) in ["Basses", "Médiums", "Aigus"].into_iter().enumerate() {
                self.c.mid(
                    [EQ_X - 45 + i as i32 * EQ_SPAN / 2, 522, 90, 25],
                    text,
                    13,
                    SUB,
                );
            }
        }
        let selected = curve[s.band];
        for (x, name) in [
            (X, "Bande"),
            (X + 128, "Fréquence"),
            (X + 361, "Gain"),
            (X + 566, "Facteur Q"),
        ] {
            self.c.text([x, 564, 149, 25], name, -14, WHITE);
        }
        for (x, delta, ch) in [(X, -1, '\u{e76b}'), (X + 73, 1, '\u{e76c}')] {
            let i = (s.band as i32 + delta).rem_euclid(10) as usize;
            self.icon([x, 596, 30, 36], ch, 12, act(U::Band(i)));
        }
        self.c
            .mid([X + 31, 596, 41, 36], (s.band + 1).to_string(), -14, WHITE);
        self.number_field(
            app,
            Knob::Hz,
            [X + 128, 595, 159, 37],
            format!("{} Hz", selected.hz),
        );
        self.steps(
            s,
            Knob::Gain(s.band),
            [X + 361, 595, 154, 37],
            format!("{} dB", dec(selected.gain as f32 / 20.)),
        );
        self.steps(
            s,
            Knob::Q,
            [X + 566, 595, 158, 37],
            format!("{:.3}", selected.q as f32 / 32.).replace('.', ","),
        );
        self.rail(s, Knob::Hz, [X + 134, 638, 146, 24], true);
        self.rail(s, Knob::Gain(s.band), [X + 367, 638, 142, 24], true);
        self.rail(s, Knob::Q, [X + 572, 638, 146, 24], true);
    }
}
impl Panel {
    pub(super) fn usb_sound(&mut self, app: &App) {
        let s = &app.studio;
        self.title_tools(s, "A50 X");
        self.hub_status(s, Device::Headset, LEFT, 113);
        for (i, (k, label, v)) in [
            (Knob::Volume, "Volume du casque", percent(s.ht.volume, 21)),
            (Knob::Side, "Retour du micro", percent(s.ht.side, 6)),
            (
                Knob::Light,
                "Luminosité de la base",
                percent(s.ht.light, 100),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 171 + i as i32 * 104;
            self.c.text([LEFT, y, SIDE_W, 26], label, -14, WHITE);
            self.rail(s, k, [LEFT + 5, y + 29, SIDE_W - 10, 28], true);
            self.steps(s, k, [LEFT + 30, y + 62, SIDE_W - 60, 30], v);
        }
        self.side_heading(494, "Porte de bruit du micro");
        for (i, (v, name)) in GATES.into_iter().enumerate() {
            self.side_item(
                532 + i as i32 * 32,
                name,
                act(U::Gate(v)),
                s.ht.gate == Some(v),
                s.ht.gate.is_some() && !s.locked(),
            );
        }
        self.render_product(s, Device::Headset);
        self.c
            .text([X, 163, 234, 26], "Équilibre jeu / voix", -15, WHITE);
        self.c
            .text([X, 190, 224, 24], "Réglable sur le casque", 13, SUB);
        self.c.text([X, 225, 42, 26], "Voix", 12, SOFT);
        self.c.right([X + 175, 225, 36, 26], "Jeu", 12, SOFT);
        for i in 0..13 {
            let active = s.headset.as_ref().and_then(|r| r.mix) == Some(i);
            self.c.rect(
                cell([X + 37, 234, 139, 8], i as usize, 13, 4),
                2,
                if active {
                    BLUE
                } else if i == 6 {
                    FADE
                } else {
                    EDGE
                },
            );
        }
        self.hub_link(
            [END - 156, 69, 156, 34],
            "Canaux Windows",
            tab(PageUsb::Windows),
        );
    }
    fn mixer_line(&mut self, s: &Studio, k: Knob, y: i32, label: &str, muted: bool, value: String) {
        let enabled = !s.locked() && s.range(k).is_some();
        let action = match k {
            Knob::Channel(i) => U::Mute(i),
            Knob::Windows(i) => U::WinMute(i),
            _ => return,
        };
        self.c.text(
            [X + 7, y, 170, 39],
            label,
            -15,
            if enabled { WHITE } else { FADE },
        );
        let b = [X + 187, y, 39, 39];
        let hot = enabled && self.bind(b, act(action));
        let color = if muted {
            0xff3c53
        } else if hot {
            ACCENT_BG
        } else {
            0
        };
        self.c.panel(
            b,
            6,
            color,
            if muted {
                color
            } else if hot {
                ACCENT
            } else {
                EDGE
            },
        );
        self.c.glyph(
            b,
            if muted { '\u{e74f}' } else { '\u{e767}' },
            15,
            if enabled { WHITE } else { FADE },
        );
        self.rail(s, k, [X + 249, y + 1, 342, 36], enabled);
        self.c.text([X + 246, y + 34, 48, 20], "0", 11, FADE);
        self.c.right([X + 546, y + 34, 50, 20], "100", 11, FADE);
        self.steps(s, k, [X + 616, y, 126, 39], value);
    }
    pub(super) fn usb_stream(&mut self, s: &Studio) {
        self.title_tools(s, &preset_title(s, 4, "Sortie de diffusion"));
        self.side_tools(4);
        self.side_heading(154, "Préréglages sélectionnés");
        self.side_item(
            191,
            "Réglages de la base",
            act(U::ResetMixer),
            s.hub.preset[4].is_none(),
            !s.locked(),
        );
        self.preset_list(s, 4, 243, 11);
        let Some(channels) = s.ht.mixer.as_ref() else {
            self.c.mid(
                [X, 342, WIDTH, 53],
                "Routage indisponible sur cette base",
                -19,
                SOFT,
            );
            return;
        };
        for (i, label) in ["Port de stream", "Sortie micro", "Jeu", "Bluetooth", "Voix"]
            .into_iter()
            .enumerate()
        {
            let c = channels[i];
            self.mixer_line(
                s,
                Knob::Channel(i),
                183 + 76 * i as i32,
                label,
                c.mute,
                percent(Some(c.level), 32),
            );
        }
        self.c.text(
            [X, 580, WIDTH, 32],
            "Ces niveaux sont indépendants du volume d’écoute.",
            14,
            SUB,
        );
    }
    pub(super) fn usb_windows(&mut self, s: &Studio) {
        self.title_tools(s, "Niveaux Windows");
        self.side_heading(118, "A50 X");
        self.side_item(156, "Canaux Windows", tab(PageUsb::Windows), true, true);
        self.side_item(191, "Routage", tab(PageUsb::Mixer), false, true);
        self.side_item(226, "Casque et base", tab(PageUsb::Sound), false, true);
        if s.windows.is_none() {
            self.c.mid(
                [X, 349, WIDTH, 64],
                "Canaux Windows non reconnus. Vérifie l’entrée PC de la base.",
                15,
                SOFT,
            );
            return;
        }
        for (i, label) in crate::peripherals::endpoints::LABELS.iter().enumerate() {
            let y = 193 + i as i32 * 83;
            let v = s.levels[i];
            self.mixer_line(
                s,
                Knob::Windows(i),
                y,
                label,
                v.is_some_and(|v| v.muted),
                v.map_or_else(|| "—".into(), |v| format!("{} %", v.level)),
            );
            if let Some(peak) = s.peaks.and_then(|p| p[i]) {
                self.c
                    .text([X + 761, y, 104, 39], format!("Crête  {peak} %"), 13, GREEN);
            }
        }
        self.button(
            [X, 559, 205, 42],
            "Mesurer les crêtes",
            act(U::Peaks),
            false,
            !s.busy(),
        );
        self.c.text(
            [X + 225, 559, 540, 42],
            "1,6 s  ·  Flux actifs sans enregistrement",
            13,
            SUB,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn response_is_flat_at_zero_and_finite_with_matching_bands() {
        let mut curve = headset::flat(headset::HEAD);
        assert!(response(&curve).iter().all(|(_, y)| *y == MID));
        for b in &mut curve {
            b.hz = 1000;
            b.gain = 120;
            b.q = 255;
        }
        assert!(response(&curve)
            .iter()
            .all(|(_, y)| (TOP..=MID).contains(y)));
        assert_eq!(freq_x(20), EQ_X);
        assert_eq!(freq_x(20000), EQ_X + EQ_SPAN);
    }
}
