use super::*;
impl Panel {
    pub(super) fn usb_profiles(&mut self, app: &App) {
        let s = &app.studio;
        let editor = &s.editor;
        if let Some(apps) = &editor.choices {
            self.c.panel([255, 111, 778, 541], 17, PANEL, EDGE);
            self.c
                .text([284, 131, 518, 42], "Applications ouvertes", -22, WHITE);
            self.button([889, 132, 116, 41], "Retour", act(U::Back), false, true);
            if apps.is_empty() {
                self.c.mid(
                    [279, 321, 710, 52],
                    "Aucune application à associer.",
                    16,
                    SUB,
                );
            }
            for (i, name) in apps.iter().enumerate().skip(editor.first).take(APPS) {
                let y = 192 + (i - editor.first) as i32 * 48;
                self.chip(
                    [282, y, 723, 41],
                    name,
                    act(U::Choose(i)),
                    editor.exe == *name,
                    true,
                );
            }
            self.usb_flip(282, 586, editor.first, apps.len(), APPS);
            return;
        }
        let list = &s.book.profiles;
        self.c.panel([109, 112, 413, 546], 16, PANEL, EDGE);
        self.c.text([131, 130, 263, 38], "Mes profils", -21, WHITE);
        self.button([389, 129, 111, 39], "Nouveau", act(U::New), false, true);
        if list.is_empty() {
            self.c.glyph([225, 298, 180, 60], '\u{e8b7}', 38, SUB);
            self.c
                .mid([128, 372, 374, 34], "Aucun profil enregistré", -18, SOFT);
            self.c.mid(
                [128, 407, 374, 27],
                "Choisis les réglages à garder à droite.",
                14,
                SUB,
            );
        }
        for (i, p) in list.iter().enumerate().skip(editor.list_start).take(ROWS) {
            let y = 186 + (i - editor.list_start) as i32 * 58;
            let b = [127, y, 377, 53];
            let hot = self.bind(b, act(U::Select(i)));
            let active = editor.selected == Some(i);
            self.c.rect(
                b,
                8,
                if active {
                    ACCENT_BG
                } else if hot {
                    EDGE
                } else {
                    CARD
                },
            );
            self.c.text(
                [140, y + 2, 277, 25],
                &p.name,
                -15,
                if active { ACCENT } else { WHITE },
            );
            let subtitle = if p.exe.is_empty() {
                p.values.label()
            } else {
                &p.exe
            };
            self.c.text([140, y + 25, 337, 23], subtitle, 13, SUB);
            if s.book.startup == Some(i) {
                self.c.right([402, y + 3, 88, 24], "Bureau", 13, ACCENT);
            }
            if s.active == Some(i) {
                self.c.dot(488, y + 35, 4, GREEN);
            }
        }
        self.usb_flip(130, 603, editor.list_start, list.len(), ROWS);
        self.c.panel([539, 112, 635, 546], 16, PANEL, EDGE);
        let x = 566;
        self.c.text(
            [x, 130, 361, 38],
            if s.selected().is_some() {
                "Modifier le profil"
            } else {
                "Nouveau profil"
            },
            -21,
            WHITE,
        );
        self.c.text([x, 185, 550, 25], "Nom du profil", 14, SUB);
        self.field(app, Field::GearName, [x, 215, 580, 44], "Ex. Compétition");
        self.c.text(
            [x, 273, 550, 25],
            "Application associée  ·  facultatif",
            14,
            SUB,
        );
        self.field(app, Field::GearExe, [x, 303, 392, 44], "Ex. cs2.exe");
        self.button(
            [968, 303, 178, 44],
            "Applications…",
            act(U::Apps),
            false,
            true,
        );
        self.c
            .text([x, 365, 580, 26], "Inclure les réglages en aperçu", 14, SUB);
        for (i, label) in ["PRO X3  ·  Souris", "A50 X  ·  Casque"]
            .into_iter()
            .enumerate()
        {
            let connected = if i == 0 {
                s.mouse.is_some()
            } else {
                s.headset.is_some()
            };
            self.chip(
                [x + i as i32 * 294, 397, 285, 41],
                label,
                act(U::Include(i)),
                editor.include[i],
                connected || editor.include[i],
            );
        }
        let existing = s.selected().is_some();
        let busy = s.locked();
        self.button(
            [x, 457, 169, 44],
            "Charger",
            act(U::Load),
            false,
            existing && !busy,
        );
        self.button(
            [744, 457, 154, 44],
            "Supprimer",
            act(U::Remove),
            false,
            existing && !busy,
        );
        self.button(
            [908, 457, 238, 44],
            if existing {
                "Remplacer le profil"
            } else {
                "Enregistrer le profil"
            },
            act(U::Store),
            true,
            !s.save_values().empty() && !busy,
        );
        self.c.rect([x, 524, 580, 1], 0, EDGE);
        self.c
            .text([x, 539, 448, 29], "Profil du bureau", -15, SOFT);
        self.toggle(
            [1046, 537, 100, 35],
            act(U::Startup),
            existing && editor.selected == s.book.startup,
            existing && !busy,
        );
        self.c
            .text([x, 575, 461, 30], "Changement automatique", -15, SOFT);
        self.toggle(
            [1046, 574, 100, 35],
            act(U::Automatic),
            s.book.enabled,
            !list.is_empty() && !busy,
        );
        self.c.text(
            [x, 609, 582, 27],
            if app.paused {
                "Détection en pause dans Dendro App."
            } else {
                "L’application au premier plan a priorité sur le profil du bureau."
            },
            13,
            SUB,
        );
    }
    fn usb_flip(&mut self, x: i32, y: i32, first: usize, len: usize, rows: usize) {
        if len <= rows {
            self.c.text(
                [x, y, 332, 34],
                if rows == ROWS {
                    format!("{} / 64 profils", len)
                } else {
                    format!("{len} applications")
                },
                13,
                SUB,
            );
            return;
        }
        self.button(
            [x, y, 49, 35],
            "‹",
            act(U::Flip(-(rows as i32))),
            false,
            first > 0,
        );
        self.c.mid(
            [x + 54, y, 137, 35],
            format!("{}–{} sur {}", first + 1, (first + rows).min(len), len),
            14,
            SUB,
        );
        self.button(
            [x + 197, y, 49, 35],
            "›",
            act(U::Flip(rows as i32)),
            false,
            first + rows < len,
        );
    }
    pub(in crate::ui) fn usb_confirm(&mut self, s: &Studio, q: Confirm) {
        let (title, details, button) = match q {
            Confirm::Apply(Device::Mouse) => {
                let t = s.mt;
                let wi = s.mouse.as_ref().is_some_and(|r| r.wireless);
                ("Appliquer à la PRO X3 ?",[
                    format!("{} × {} DPI  ·  {} Hz  ·  Décrochage {}",t.sensor.x,t.sensor.y,t.rate[usize::from(wi)],t.sensor.lod),
                    format!("Activation gauche / droite  ·  {} / {}     Retour haptique  ·  {} / {}",t.clicks[0].point,t.clicks[1].point,t.clicks[0].force,t.clicks[1].force),
                    "Passage en mode logiciel. Les profils internes restent intacts.".to_string()
                ],"Appliquer")
            }
            Confirm::Apply(Device::Headset) => {
                let old = s.headset.as_ref().map(|r| r.tune).unwrap_or_default();
                let t = s.ht;
                let list = [
                    (old.light != t.light, "Lumière"),
                    (old.gate != t.gate, "Porte de bruit"),
                    (old.side != t.side, "Retour micro"),
                    (old.mixer != t.mixer, "Diffusion"),
                    (old.eq[0] != t.eq[0], "EQ micro"),
                    (old.eq[1] != t.eq[1], "EQ casque"),
                ]
                .into_iter()
                .filter_map(|(v, label)| v.then_some(label))
                .collect::<Vec<_>>()
                .join("  ·  ");
                let volume = if old.volume == t.volume {
                    "Volume du casque inchangé".into()
                } else {
                    format!(
                        "Volume du casque   {} → {} sur 21",
                        old.volume.unwrap_or(0),
                        t.volume.unwrap_or(0)
                    )
                };
                (
                    "Appliquer à l’A50 X ?",
                    [
                        volume,
                        list,
                        "Le son peut changer immédiatement. Commence à faible volume.".into(),
                    ],
                    "Appliquer",
                )
            }
            Confirm::Program | Confirm::Availability => {
                let mut brief = format!("Profil interne {} de la PRO X3", s.slot + 1);
                if let Some(b) = &s.bank {
                    if q == Confirm::Availability {
                        brief.push_str(if b.enabled {
                            "  ·  Retirer du cycle"
                        } else {
                            "  ·  Ajouter au cycle"
                        });
                    } else if let Some(v) = b.stages[b.default as usize] {
                        brief.push_str(&format!("  ·  {} × {} DPI par défaut", v.x, v.y));
                    }
                }
                (
                    "Écrire dans la mémoire de la souris ?",
                    [
                        brief,
                        "Une sauvegarde sera créée avant l’écriture permanente.".into(),
                        "Garde la souris et le récepteur connectés jusqu’à la vérification.".into(),
                    ],
                    "Écrire en mémoire",
                )
            }
            Confirm::Windows => {
                let mut names = vec![];
                if let Some(old) = s.windows.as_ref() {
                    for (i, v) in s.levels.iter().enumerate() {
                        if let Some(v) = v.filter(|_| old.values[i] != *v) {
                            names.push(format!(
                                "{} {} %{}",
                                crate::peripherals::endpoints::LABELS[i],
                                v.level,
                                if v.muted { " (coupé)" } else { "" }
                            ));
                        }
                    }
                }
                (
                    "Modifier les niveaux Windows ?",
                    [
                        names
                            .iter()
                            .take(2)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("   ·   "),
                        names
                            .iter()
                            .skip(2)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("   ·   "),
                        "Son et micro de l’A50 X uniquement. Vérifie le volume avant de valider."
                            .into(),
                    ],
                    "Appliquer",
                )
            }
            Confirm::Activate => (
                "Activer la mémoire interne ?",
                [
                    format!("La PRO X3 utilisera le profil {}.", s.slot + 1),
                    "La sensibilité et les affectations peuvent changer immédiatement.".into(),
                    "Les profils logiciels de la souris seront suspendus.".into(),
                ],
                "Activer le profil",
            ),
            Confirm::Remove => (
                "Supprimer le profil local ?",
                [
                    s.editor.name.clone(),
                    "Les profils internes de la souris resteront intacts.".into(),
                    "Les réglages actifs sont conservés hors automatisation.".into(),
                ],
                "Supprimer",
            ),
            Confirm::Automatic => (
                "Activer les profils automatiques ?",
                [
                    "Les réglages suivront l’application au premier plan et le bureau.".into(),
                    "La sensibilité, le son et le retour micro peuvent changer.".into(),
                    "Le volume, le mixage et les profils internes restent manuels.".into(),
                ],
                "Activer",
            ),
            Confirm::Replace => (
                "Enregistrer ces réglages ?",
                [
                    s.editor.name.clone(),
                    format!("Aperçu actuel  ·  {}", s.save_values().label()),
                    "Les profils automatiques actifs seront réévalués.".into(),
                ],
                "Enregistrer",
            ),
            Confirm::Import => (
                "Importer les préréglages G HUB ?",
                [
                    "Dendro App lira uniquement les réglages PRO X3 et A50 X sur ce PC.".into(),
                    "Cette copie locale remplacera le dernier import, sans changer tes profils."
                        .into(),
                    "G HUB restera fermé. Rien ne sera appliqué aux appareils.".into(),
                ],
                "Importer",
            ),
            Confirm::Refresh => (
                "Abandonner les aperçus ?",
                [
                    "Les réglages non appliqués seront remplacés par ceux des appareils.".into(),
                    "Les profils locaux et internes seront conservés.".into(),
                    String::new(),
                ],
                "Actualiser",
            ),
        };
        self.c.panel([288, 188, 708, 356], 18, 0x131311, 0x393935);
        self.c.text([325, 219, 632, 45], title, -25, WHITE);
        for (i, line) in details.into_iter().enumerate() {
            self.c.text(
                [326, 287 + i as i32 * 40, 628, 32],
                line,
                15,
                if i == 2 { ACCENT } else { SOFT },
            );
        }
        self.button([326, 456, 137, 47], "Annuler", A::Cancel, false, true);
        self.button([731, 456, 226, 47], button, A::Confirm, true, !s.busy());
    }
}
impl Panel {
    pub(super) fn usb_presets(&mut self, app: &App) {
        let s = &app.studio;
        self.c.panel([109, 112, 1065, 546], 16, PANEL, EDGE);
        self.c
            .text([133, 125, 348, 42], "Préréglages importés", -21, WHITE);
        self.field(
            app,
            Field::GearSearch,
            [509, 127, 353, 41],
            "Rechercher par nom ou valeur…",
        );
        if !s.preset_filter.is_empty() {
            self.icon([868, 127, 42, 41], '\u{e894}', 15, act(U::ClearSearch));
        }
        self.button(
            [925, 127, 226, 41],
            "Importer de G HUB",
            act(U::Import),
            false,
            !s.busy(),
        );
        for (i, group) in crate::peripherals::import::GROUPS.iter().enumerate() {
            let n = s
                .book
                .presets
                .iter()
                .filter(|v| v.group() == i && s.matches_preset(v))
                .count();
            self.chip(
                [132 + i as i32 * 205, 189, 197, 38],
                format!("{group}   {n}"),
                act(U::Group(i)),
                s.group == i,
                true,
            );
        }
        let count = s.group_size();
        if count == 0 {
            self.c.mid(
                [136, 339, 1014, 46],
                if !s.preset_filter.is_empty() {
                    "Aucun résultat dans cette catégorie"
                } else if s.book.presets.is_empty() {
                    "Aucun préréglage importé"
                } else {
                    "Aucun préréglage dans cette catégorie"
                },
                -21,
                SOFT,
            );
            self.c.mid([136,389,1014,34],if !s.preset_filter.is_empty() {"Essaie un autre mot ou sélectionne une autre catégorie."} else {"Importe les réglages de ce PC pour les utiliser ici, même après avoir retiré G HUB."},15,SUB);
        }
        for (n, (i, p)) in s
            .book
            .presets
            .iter()
            .enumerate()
            .filter(|(_, p)| p.group() == s.group && s.matches_preset(p))
            .skip(s.first_preset)
            .take(12)
            .enumerate()
        {
            let x = 132 + (n % 3) as i32 * 343;
            let y = 246 + (n / 3) as i32 * 85;
            let b = [x, y, 333, 75];
            let hot = !s.locked() && self.bind(b, act(U::Take(i)));
            self.c.panel(
                b,
                9,
                if hot { ACCENT_BG } else { CARD },
                if hot { ACCENT } else { EDGE },
            );
            self.c.text(
                [x + 14, y + 8, 289, 29],
                &p.name,
                -15,
                if p.current { ACCENT } else { WHITE },
            );
            self.c.text([x + 14, y + 38, 293, 25], p.detail(), 13, SUB);
            self.c.glyph([x + 295, y + 19, 30, 35], '\u{e76c}', 13, SUB);
        }
        self.c.text(
            [133, 598, 727, 35],
            "Sélectionne un préréglage pour le prévisualiser. En bleu, la sélection importée.",
            14,
            SUB,
        );
        if count > 12 {
            self.usb_flip(904, 597, s.first_preset, count, 12);
        }
    }
}
