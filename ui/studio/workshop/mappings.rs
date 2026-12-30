use super::*;
impl Panel {
    pub(super) fn mapping_row(
        &mut self,
        w: &Workshop,
        p: Place,
        caption: &str,
        rect: Box2,
        enabled: bool,
    ) {
        let [x, y, width, h] = rect;
        let a = w.layout().get(p);
        let hot = enabled && !w.armed && self.bind(rect, go(W::Pick(p)));
        let blank = a.native();
        self.c.rect(rect, 10, if hot { 0x323339 } else { TILE });
        self.c.glyph(
            [x + 7, y, 38, h],
            ring::icon(a),
            18,
            if blank { MUTE } else { ACCENT },
        );
        self.c.text([x + 52, y, 117, h], caption, -14, SOFT);
        let name = match p {
            Place::Sector(i) if a == &Binding::Folder && !w.layout().folder_names[i].is_empty() => {
                w.layout().folder_names[i].clone()
            }
            _ if blank && !matches!(p, Place::Button(..)) => "Libre".to_owned(),
            _ => a.label(&w.config),
        };
        self.c.right(
            [x + 158, y, width - 193, h],
            name,
            -14,
            if blank { MUTE } else { WHITE },
        );
        self.c.glyph(
            [x + width - 35, y, 33, h],
            if enabled { '\u{e76c}' } else { '\u{e72e}' },
            13,
            if hot { ACCENT } else { FADE },
        );
    }
    pub(super) fn x3_buttons(&mut self, w: &Workshop) {
        let l = w.layout();
        let frozen = w.armed;
        self.c
            .text([132, 181, 292, 38], "PRO X3 SUPERSTRIKE", -19, WHITE);
        let (status, color) = if w.armed && w.connected {
            ("Affectations en direct", GREEN)
        } else if w.seen.as_ref().is_some_and(|r| r.onboard) {
            ("Mémoire interne", ACCENT)
        } else if w.seen.is_some() {
            ("Mode logiciel", SUB)
        } else {
            ("Édition hors ligne", MUTE)
        };
        self.c.dot(138, 236, 4, color);
        self.c.text([150, 223, 246, 26], status, 14, color);
        self.x3_mouse(w);
        self.x3_card([387, 181, 448, 457], "Boutons de la souris");
        for (i, title) in ["Standard", "G-Shift"].into_iter().enumerate() {
            self.chip(
                [406 + i as i32 * 207, 236, 201, 37],
                title,
                go(W::Layer(i)),
                w.layer == i,
                true,
            );
        }
        for (i, cap) in ["Gauche", "Droit", "Molette", "Précédent", "Suivant"]
            .into_iter()
            .enumerate()
        {
            self.mapping_row(
                w,
                Place::Button(w.layer, i),
                &format!("{}  ·  {cap}", i + 1),
                [406, 286 + i as i32 * 53, 410, 46],
                true,
            );
        }
        self.button(
            [406, 565, 125, 43],
            "Gestes",
            go(W::Gesture),
            false,
            !frozen,
        );
        self.button(
            [539, 565, 136, 43],
            "Menu radial",
            go(W::Tab(Tab::Ring)),
            false,
            true,
        );
        self.button(
            [683, 565, 133, 43],
            "Réinitialiser",
            go(W::Ask(Ask::ResetMap)),
            false,
            !frozen,
        );
        self.x3_card([852, 181, 301, 457], "Profil d’actions");
        self.c.right(
            [1055, 195, 77, 32],
            format!("{} / {}", w.index + 1, w.config.layouts.len()),
            14,
            MUTE,
        );
        self.c.mid([906, 242, 195, 36], &l.name, -19, WHITE);
        let several = w.config.layouts.len() > 1;
        for (x, d, t) in [(870, -1, "‹"), (1098, 1, "›")] {
            self.chip(
                [x, 241, 36, 37],
                t,
                go(W::Layout(d)),
                false,
                several && !frozen,
            );
        }
        self.c.mid(
            [866, 292, 274, 28],
            if l.exe.is_empty() {
                "Toutes les applications"
            } else {
                &l.exe
            },
            14,
            SUB,
        );
        self.button(
            [871, 333, 126, 37],
            "Modifier",
            go(W::Rename),
            false,
            !frozen,
        );
        self.button(
            [1005, 333, 128, 37],
            "Dupliquer",
            go(W::Duplicate),
            false,
            !frozen,
        );
        self.chip(
            [871, 381, 262, 36],
            if w.config.default == w.index {
                "Profil par défaut"
            } else {
                "Utiliser par défaut"
            },
            go(W::DefaultLayout),
            w.config.default == w.index,
            !frozen,
        );
        self.x3_line(871, 434, 262);
        for (i, txt) in [
            "Pour une application, duplique",
            "le profil, puis choisis son fichier",
            ".exe et affecte tes boutons.",
        ]
        .into_iter()
        .enumerate()
        {
            self.c
                .text([873, 449 + i as i32 * 22, 260, 23], txt, 14, SUB);
        }
        self.button(
            [871, 533, 262, 38],
            "Supprimer ce profil",
            go(W::Ask(Ask::DeleteLayout)),
            false,
            several && !frozen,
        );
        self.c.mid(
            [867, 589, 272, 29],
            format!(
                "Clic gauche direct · bouton {}",
                l.primary().unwrap_or_default() + 1
            ),
            13,
            MUTE,
        );
    }
    fn x3_mouse(&mut self, w: &Workshop) {
        crate::ui::gear_model::workshop(&mut self.c);
        for (i, [a, b]) in [[211, 343], [281, 343], [246, 328], [175, 421], [175, 382]]
            .into_iter()
            .enumerate()
        {
            let p = Place::Button(w.layer, i);
            let custom = !w.layout().get(p).native();
            let hot = !w.armed && self.bind([a - 17, b - 17, 34, 34], go(W::Pick(p)));
            self.c
                .dot(a, b, 15, if hot || custom { ACCENT } else { FADE });
            self.c.dot(
                a,
                b,
                13,
                if hot {
                    ACCENT
                } else if custom {
                    ACCENT_BG
                } else {
                    CARD
                },
            );
            self.c.mid(
                [a - 13, b - 13, 26, 26],
                i + 1,
                -13,
                if hot { BG } else { WHITE },
            );
        }
        self.c
            .mid([125, 577, 245, 30], "Sélectionne un bouton", 14, SUB);
        self.c.mid(
            [125, 601, 245, 25],
            "ou sa ligne pour le modifier.",
            13,
            MUTE,
        );
    }
    pub(super) fn x3_ring(&mut self, w: &Workshop) {
        let l = w.layout();
        let center = [365, 410];
        let hover = match self.hover {
            Some(A::Studio(U::Workshop(W::Pick(p)))) => Some(p),
            _ => None,
        };
        let choice = ring::Choice {
            folder: w.folder,
            place: hover.or(w.folder.map(Place::Sector)),
            level: None,
        };
        ring::draw(&mut self.c, center, l, &w.config, choice, true);
        let title = w
            .folder
            .map(|i| l.folder_names[i].as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(if w.folder.is_some() {
                "Contenu du dossier"
            } else {
                "Menu radial"
            });
        self.c.text([622, 179, 308, 37], title, -22, WHITE);
        self.c.right([927, 183, 219, 33], &l.name, -15, ACCENT);
        for i in 0..8 {
            let p = w.folder.map_or(Place::Sector(i), |n| Place::Child(n, i));
            let [a, b] = ring::point(
                center,
                if w.folder.is_some() {
                    ring::OUTER
                } else {
                    ring::INNER
                },
                i,
            );
            if !w.armed {
                self.bind([a - 29, b - 29, 58, 58], go(W::Pick(p)));
            }
            let y = 230 + i as i32 * 40;
            let folder = l.get(p) == &Binding::Folder;
            let label = [
                "Haut",
                "Haut droit",
                "Droite",
                "Bas droit",
                "Bas",
                "Bas gauche",
                "Gauche",
                "Haut gauche",
            ][i];
            self.mapping_row(
                w,
                p,
                &format!("{}  ·  {label}", i + 1),
                [622, y, if folder { 402 } else { 526 }, 35],
                true,
            );
            if folder {
                self.chip(
                    [1031, y, 117, 35],
                    "Ouvrir",
                    go(W::OpenFolder(i)),
                    true,
                    true,
                );
            }
        }
        if w.folder.is_some() {
            self.button(
                [622, 565, 181, 37],
                "Premier cercle",
                go(W::BackFolder),
                false,
                true,
            );
            self.button(
                [812, 565, 140, 37],
                "Renommer",
                go(W::RenameFolder),
                false,
                !w.armed,
            );
        } else {
            self.button(
                [622, 565, 330, 37],
                "Taille et mode de sélection",
                go(W::RingOptions),
                false,
                !w.armed,
            );
        }
        self.button(
            [962, 565, 186, 37],
            "Tester sans action",
            go(W::Preview),
            true,
            true,
        );
        self.c.text(
            [622, 613, 527, 27],
            "Clique pour affecter ou glisse une action pour la déplacer.",
            14,
            SUB,
        );
    }
}
