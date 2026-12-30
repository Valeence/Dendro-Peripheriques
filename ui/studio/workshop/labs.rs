use super::*;
use x::{
    battery,
    labs::{FIELD, RADIUS, TARGETS},
    sensitivity::estimate,
};
impl Panel {
    pub(super) fn x3_aim(&mut self, w: &Workshop) {
        let aim = w.aim.as_ref();
        let running = aim.is_some_and(|a| !a.done());
        self.c.panel(FIELD, 13, WELL, EDGE);
        for i in 0..28 {
            for j in 0..17 {
                self.c.dot(142 + i * 26, 202 + j * 26, 1, 0x2a2b31);
            }
        }
        if let Some(a) = aim.filter(|a| !a.done()) {
            let [x, y] = a.target;
            self.c.dot(x, y, RADIUS + 7, ACCENT_BG);
            self.c.dot(x, y, RADIUS, ACCENT);
            self.c.dot(x, y, RADIUS - 4, WELL);
            self.c.dot(x, y, RADIUS / 3, WHITE);
        } else if let Some(a) = aim {
            self.c.mid([154, 275, 668, 45], "SCORE", -15, ACCENT);
            self.c.mid([154, 315, 668, 100], a.score(), -72, WHITE);
            self.c.mid(
                [154, 437, 668, 35],
                format!(
                    "{} / 20 cibles   ·   {} ms en moyenne",
                    a.tally[0],
                    a.mean()
                ),
                -21,
                SOFT,
            );
            let advice = if a.tally[2] > a.tally[3] + 2 {
                "Tu dépasses souvent la cible. Essaie un palier plus bas."
            } else if a.tally[3] > a.tally[2] + 2 {
                "Tes mouvements sont souvent trop courts. Essaie un palier plus haut."
            } else {
                "Garde le même geste pour comparer plusieurs paliers."
            };
            self.c.mid([154, 492, 668, 35], advice, 16, SUB);
        } else {
            for rad in [76, 54, 32, 12] {
                self.c
                    .dot(492, 320, rad, if rad == 12 { ACCENT } else { 0x28528c });
                if rad > 12 {
                    self.c.dot(492, 320, rad - 2, WELL);
                }
            }
            self.c
                .mid([151, 421, 684, 44], "Trouve ta sensibilité", -25, WHITE);
            self.c.mid(
                [153, 477, 681, 29],
                "Vise le centre de 20 cibles, aussi vite et précisément que possible.",
                16,
                SOFT,
            );
            self.c.mid(
                [154, 516, 681, 30],
                "Le score combine précision et vitesse.",
                15,
                SUB,
            );
        }
        let dpi = aim
            .map(|a| a.dpi)
            .or_else(|| w.seen.as_ref().map(|r| r.tune.sensor));
        self.c
            .text([890, 189, 259, 40], "Test de visée", -23, WHITE);
        self.c.text(
            [890, 233, 260, 32],
            dpi.map_or_else(
                || "PRO X3 hors ligne".to_string(),
                |d| format!("{} × {} DPI", d.x, d.y),
            ),
            -16,
            ACCENT,
        );
        let done = aim.map_or(0, |a| a.times.len());
        self.c.rect([890, 282, 260, 6], 3, EDGE);
        self.c
            .rect([890, 282, 260 * done as i32 / TARGETS as i32, 6], 3, ACCENT);
        let tally = aim.map_or([0; 4], |a| a.tally);
        for (i, (k, v)) in [
            ("Essais", format!("{done} / {TARGETS}")),
            ("Cibles touchées", tally[0].to_string()),
            ("En plein centre", tally[1].to_string()),
            ("Trop loin", tally[2].to_string()),
            ("Trop court", tally[3].to_string()),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 302 + i as i32 * 39;
            self.c.text([891, y, 177, 34], k, 15, SUB);
            self.c.right([1067, y, 81, 34], v, -16, WHITE);
        }
        self.x3_line(890, 510, 260);
        if let Some((dpi, score)) = w.previous {
            self.c.text(
                [890, 523, 260, 30],
                format!("Avant · {score} pts à {dpi} DPI"),
                14,
                SUB,
            );
        }
        self.button(
            [889, 574, 260, 45],
            if running {
                "Arrêter"
            } else if aim.is_some() {
                "Recommencer"
            } else {
                "Commencer"
            },
            go(if running { W::AimStop } else { W::Aim }),
            true,
            running || dpi.is_some(),
        );
    }
    pub(super) fn x3_calibrate(&mut self, app: &App) {
        let w = &app.studio.workshop;
        self.x3_preset_head(w, "Calibration HERO");
        self.x3_card([131, 240, 594, 394], "Deux souris, une même distance");
        for (i, t) in [
            "1    Branche une deuxième souris et indique ses DPI.",
            "2    Pose-la à côté de la PRO X3. Lance la mesure.",
            "3    Déplace-les ensemble, en ligne droite, sur environ 25,4 cm.",
        ]
        .into_iter()
        .enumerate()
        {
            self.c
                .text([151, 299 + 32 * i as i32, 550, 31], t, 15, SOFT);
        }
        self.c.text(
            [152, 420, 292, 40],
            "DPI de la souris de référence",
            15,
            SUB,
        );
        if !w.calibrating {
            self.x3_field(app, F::Source, [505, 418, 197, 40], "800");
        } else {
            self.c.right([506, 418, 196, 40], w.baseline, -17, WHITE);
        }
        let counts = w.calibration.as_ref().map_or([0.; 2], |c| c.counts);
        let pct = w.calibration.as_ref().map_or(0., |c| c.progress());
        self.c.rect([152, 484, 549, 8], 4, EDGE);
        self.c.rect([152, 484, (549. * pct) as i32, 8], 4, GREEN);
        self.c.text(
            [152, 502, 547, 28],
            format!(
                "Référence  {:.0}    ·    PRO X3  {:.0}    ·    {:.0} %",
                counts[0],
                counts[1],
                pct * 100.
            ),
            14,
            SUB,
        );
        self.button(
            [152, 560, 550, 46],
            if w.calibrating {
                "Arrêter la mesure"
            } else {
                "Lancer la mesure"
            },
            go(W::Calibrate),
            true,
            w.calibrating || w.seen.is_some() && !w.armed,
        );
        self.x3_card([742, 240, 409, 394], "Correction du profil");
        self.c.text([762, 300, 366, 29], &w.layout().name, 15, SUB);
        self.c.text(
            [762, 332, 366, 57],
            format!("× {:.4}", w.layout().correction as f64 / 10000.),
            -36,
            WHITE,
        );
        self.x3_line(762, 407, 366);
        if let Some((actual, scale)) = w.factor {
            self.c.text(
                [762, 429, 367, 32],
                if actual == 0 {
                    "Mesure enregistrée".into()
                } else {
                    format!("Mesuré · {actual} DPI")
                },
                16,
                SOFT,
            );
            self.c.text(
                [762, 465, 366, 38],
                format!("Correction proposée · × {:.4}", scale as f64 / 10000.),
                -17,
                GREEN,
            );
        } else {
            self.c.text(
                [762, 432, 366, 31],
                "Seuls les deux compteurs de distance",
                15,
                SUB,
            );
            self.c.text(
                [762, 463, 366, 30],
                "sont utilisés, pendant 60 s au maximum.",
                15,
                SUB,
            );
        }
        self.button(
            [762, 560, 142, 46],
            "Réinitialiser",
            go(W::ClearFactor),
            false,
            !w.armed && !w.calibrating,
        );
        self.button(
            [914, 560, 216, 46],
            "Lier au profil",
            go(W::UseFactor),
            true,
            w.factor.is_some() && !w.calibrating && !w.armed,
        );
    }
    pub(super) fn x3_power(&mut self, w: &Workshop) {
        let mouse = w.seen.as_ref();
        let pct = mouse.and_then(|m| m.battery);
        let power = mouse.and_then(|m| estimate(pct?, m.tune.rate[1], m.tune.clicks));
        self.x3_card([130, 184, 617, 452], "Autonomie sans fil");
        self.chip(
            [513, 198, 212, 34],
            "Copies et mémoire",
            go(W::Memory),
            false,
            !w.occupied(),
        );
        self.c.text(
            [151, 242, 202, 67],
            pct.map_or_else(|| "—".into(), |v| format!("{v} %")),
            -44,
            WHITE,
        );
        self.c.text(
            [356, 245, 371, 56],
            power.map_or_else(
                || "Lecture requise".into(),
                |v| format!("≈ {:.0} h d’utilisation", v.hours),
            ),
            -25,
            GREEN,
        );
        self.c.rect([152, 315, 570, 9], 4, EDGE);
        self.c.rect(
            [152, 315, 570 * pct.unwrap_or(0) as i32 / 100, 9],
            4,
            if pct.unwrap_or(0) < 20 { ACCENT } else { GREEN },
        );
        let note = match (mouse, power) {
            (Some(m), Some(v)) => format!(
                "{} Hz   ·   Système {:.2} mW   ·   Radio {:.2} mW",
                m.tune.rate[1], v.system, v.radio
            ),
            _ => "Relis la batterie et les réglages de la souris.".into(),
        };
        self.c.text([152, 337, 573, 29], note, 15, SOFT);
        self.c.text(
            [152, 365, 575, 25],
            "Estimation en activité continue selon la fréquence et les clics haptiques.",
            14,
            SUB,
        );
        if let Some(version) = &w.firmware {
            self.c.text(
                [152, 390, 575, 25],
                format!("Micrologiciel de la souris · {version}"),
                13,
                MUTE,
            );
        }
        self.x3_line(151, 420, 574);
        self.c
            .text([152, 436, 354, 33], "Sept derniers jours", -17, WHITE);
        self.c.right(
            [464, 437, 259, 30],
            format!("{} mesures", w.samples.len()),
            14,
            MUTE,
        );
        for i in 0..=4 {
            self.c.rect([154, 485 + i * 23, 568, 1], 0, EDGE);
        }
        let now = battery::now();
        let mut last = None;
        for s in &w.samples {
            let age = now.saturating_sub(s.time);
            if age > battery::WEEK {
                continue;
            }
            let point = (
                720 - (age * 565 / battery::WEEK) as i32,
                577 - 91 * s.level as i32 / 100,
            );
            if let Some((at, xy)) = last {
                if s.time.saturating_sub(at) <= 3600 {
                    self.c.line(&[xy, point], 2., GREEN);
                }
            }
            self.c
                .dot(point.0, point.1, 2, if s.charge { ACCENT } else { GREEN });
            last = Some((s.time, point));
        }
        if w.samples.is_empty() {
            self.c.mid(
                [160, 511, 552, 39],
                "Active le suivi pour commencer l’historique.",
                15,
                MUTE,
            );
        }
        self.c.text([152, 587, 184, 26], "Il y a 7 jours", 13, FADE);
        self.c.right([503, 587, 219, 26], "Maintenant", 13, FADE);
        self.x3_card([764, 184, 387, 452], "Suivi et notifications");
        for (i, (a, label, value)) in [
            (W::Watch, "Suivi de la batterie", w.config.battery_watch),
            (W::Toast, "Afficher les changements DPI", w.config.toast),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 245 + i as i32 * 49;
            self.c.text([784, y, 273, 32], label, 15, SOFT);
            self.toggle([1076, y + 3, 50, 26], go(a), value, true);
        }
        self.c
            .text([784, 346, 180, 35], "Alerte batterie", 15, SOFT);
        self.chip(
            [967, 346, 39, 34],
            "−",
            go(W::Alert(-5)),
            false,
            w.config.battery_alert > 5,
        );
        self.c.mid(
            [1006, 346, 82, 34],
            format!("{} %", w.config.battery_alert),
            -15,
            WHITE,
        );
        self.chip(
            [1088, 346, 39, 34],
            "+",
            go(W::Alert(5)),
            false,
            w.config.battery_alert < 40,
        );
        self.x3_line(784, 404, 343);
        self.c
            .text([784, 424, 340, 36], "Molette · BHOP", -17, WHITE);
        self.c.text(
            [785, 470, 205, 34],
            w.wheel.map_or_else(
                || "Non lu".to_owned(),
                |v| {
                    if v == 0 {
                        "Désactivé".into()
                    } else {
                        format!("Délai · {} ms", v as u16 * 10)
                    }
                },
            ),
            15,
            SUB,
        );
        self.button(
            [990, 467, 137, 38],
            "Régler",
            go(W::Wheel),
            false,
            w.wheel.is_some() && !w.occupied() && mouse.is_some_and(|r| !r.onboard),
        );
        self.c.text(
            [784, 520, 344, 28],
            "Le réglage direct exige le mode logiciel.",
            14,
            SUB,
        );
        self.button(
            [784, 567, 343, 44],
            "Relire la PRO X3",
            go(W::Read),
            true,
            !w.occupied(),
        );
    }
}
