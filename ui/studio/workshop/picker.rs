use super::*;
impl Panel {
    pub(super) fn x3_pager(&mut self, at: [i32; 2], first: usize, len: usize, step: usize) {
        let [a, b] = at;
        self.chip(
            [a, b, 40, 34],
            "‹",
            go(W::Previous(-(step as i32))),
            false,
            first > 0,
        );
        self.c.mid(
            [a + 41, b, 78, 34],
            format!("{} / {}", 1 + first / step, len.div_ceil(step).max(1)),
            14,
            SUB,
        );
        self.chip(
            [a + 120, b, 40, 34],
            "›",
            go(W::Previous(step as i32)),
            false,
            first + step < len,
        );
    }
    pub(super) fn x3_modal(&mut self, app: &App, modal: Modal) {
        let w = &app.studio.workshop;
        let head = match modal {
            Modal::Confirm(_) => "Confirmation",
            Modal::Pick(..) => "Choisir une action",
            Modal::Name => "Préréglage personnel",
            Modal::Layout(true) => "Dupliquer le profil",
            Modal::Layout(false) => "Modifier le profil",
            Modal::Presets => "Préréglages",
            Modal::Gestures => "Gestes de la souris",
            Modal::Wheel => "Molette · BHOP",
            Modal::RingOptions => "Réglages du menu radial",
            Modal::FolderName => "Nom du dossier",
            Modal::Memory => "Sauvegardes de la souris",
            Modal::Factory => "Restaurer les profils d’usine",
        };
        self.c.text([136, 179, 650, 40], head, -22, WHITE);
        self.button([1027, 180, 118, 39], "Retour", go(W::Cancel), false, true);
        self.x3_line(134, 232, 1012);
        match modal {
            Modal::Memory => {
                let ready = app.studio.image.is_some() && !app.studio.busy();
                self.c.text(
                    [150, 259, 930, 35],
                    "Copier les cinq profils lus dans un fichier local",
                    -20,
                    WHITE,
                );
                self.c.text(
                    [150, 302, 685, 30],
                    "Actualise la souris pour inclure les derniers réglages internes.",
                    15,
                    SUB,
                );
                self.button(
                    [847, 290, 273, 44],
                    "Sauvegarder cette lecture",
                    go(W::Snapshot),
                    false,
                    ready,
                );
                self.x3_line(150, 363, 967);
                self.c.text(
                    [150, 380, 947, 32],
                    "Ouvrir un profil en aperçu",
                    -18,
                    WHITE,
                );
                for (n, title) in ["Dernière copie manuelle", "Avant restauration d’usine"]
                    .into_iter()
                    .enumerate()
                {
                    let y = 430 + n as i32 * 48;
                    self.c.text([150, y, 340, 38], title, 15, SOFT);
                    for j in 0..5 {
                        self.chip(
                            [550 + j as i32 * 114, y, 105, 38],
                            format!("Profil {}", j + 1),
                            go(W::LoadBackup(j, n == 1)),
                            false,
                            ready,
                        );
                    }
                }
                self.c.text(
                    [150, 569, 602, 32],
                    "La restauration d’usine exige le câble USB et le mode logiciel.",
                    14,
                    SUB,
                );
                self.button(
                    [847, 564, 273, 42],
                    "Restauration d’usine…",
                    go(W::Factory),
                    false,
                    ready
                        && app
                            .studio
                            .mouse
                            .as_ref()
                            .is_some_and(|r| !r.wireless && !r.onboard),
                );
            }
            Modal::Factory => {
                self.c.text(
                    [225, 275, 849, 41],
                    "Remplacer les cinq profils de la souris ?",
                    -24,
                    RED,
                );
                for (i,t) in [
                    "Les profils internes seront remplacés par le profil d’usine de cette PRO X3.",
                    "Seul le premier restera activé. Une copie sera vérifiée avant toute écriture.",
                    "Une interruption peut laisser une restauration partielle. Ne débranche pas la souris.",
                    "Pour confirmer, saisis RESTAURER en majuscules."
                ].into_iter().enumerate(){self.c.text([225,338+i as i32*34,840,31],t,16,SOFT);}
                self.x3_field(app, F::Text, [225, 506, 472, 47], "Confirmation");
                self.button(
                    [710, 506, 351, 47],
                    "Restaurer les cinq profils",
                    go(W::ConfirmFactory),
                    false,
                    w.text == "RESTAURER",
                );
            }
            Modal::RingOptions => {
                let l = w.layout();
                self.c
                    .text([237, 253, 826, 35], "Taille des deux cercles", -17, WHITE);
                for (i, t) in ["Petit", "Moyen", "Grand"].into_iter().enumerate() {
                    self.chip(
                        [237 + i as i32 * 274, 300, 262, 42],
                        t,
                        go(W::Size(i as u8)),
                        l.size == i as u8,
                        true,
                    );
                }
                self.chip(
                    [237, 365, 399, 42],
                    "Maintenir et relâcher",
                    go(W::SelectByClick(false)),
                    !l.click_menu,
                    true,
                );
                self.chip(
                    [646, 365, 401, 42],
                    "Cliquer ou choisir de 1 à 8",
                    go(W::SelectByClick(true)),
                    l.click_menu,
                    true,
                );
                if l.click_menu {
                    for (i,s) in [
                        "Appuie une fois pour ouvrir le menu. Clique sur une icône ou utilise les touches 1 à 8.",
                        "Les touches du haut sont réservées pendant l’ouverture, si Windows les laisse disponibles.",
                        "Survole le son ou la luminosité et tourne la molette pour ajuster le niveau.",
                        "Clique au centre pour revenir. Échap ou un clic droit ferme le menu."
                    ].iter().enumerate() {
                        self.c.text([237,438+41*i as i32,815,30],*s,15,if i==0{WHITE}else{SUB});
                    }
                    return;
                }
                self.c.text(
                    [237, 433, 660, 36],
                    "Mesurer le geste depuis le point de départ",
                    -17,
                    WHITE,
                );
                self.toggle([993, 438, 48, 26], go(W::Guided), l.guided, true);
                self.c.text([237,470,807,32],if l.guided{"Près du bord, le geste part du clic initial."}else{"Pointeur libre. La sélection suit la position par rapport au centre du menu."},15,SUB);
                self.c
                    .text([237, 510, 472, 40], "Distance avant la sélection", 16, SOFT);
                self.chip(
                    [793, 510, 56, 40],
                    "−",
                    go(W::Distance(-5)),
                    false,
                    l.guided && l.distance > 10,
                );
                self.c.mid(
                    [852, 510, 136, 40],
                    format!("{} px", l.distance),
                    -18,
                    if l.guided { WHITE } else { MUTE },
                );
                self.chip(
                    [989, 510, 56, 40],
                    "+",
                    go(W::Distance(5)),
                    false,
                    l.guided && l.distance < 80,
                );
                self.c.mid([234,570,816,31],"Maintiens le bouton et relâche dans une direction. Reviens au centre pour annuler.",14,SUB);
            }
            Modal::FolderName => {
                self.c.text(
                    [338, 312, 585, 33],
                    "Nom visible dans le menu radial",
                    -16,
                    SOFT,
                );
                self.x3_field(app, F::Name, [338, 361, 585, 45], "Dossier");
                self.button(
                    [338, 461, 585, 44],
                    "Enregistrer le nom",
                    go(W::SaveFolder),
                    true,
                    true,
                );
            }
            Modal::Pick(p, k) => self.x3_picker(app, p, k),
            Modal::Confirm(q) => {
                let (title,details,extra,call)=match q{
                    Ask::Arm=>("Activer les affectations temporaires ?","La PRO X3 doit être en mode logiciel. Les boutons choisis pourront exécuter des actions dans la fenêtre active.","Contrôle les macros et les applications de tes profils. Arrêter rétablit les boutons et les DPI de départ.","Activer"),
                    Ask::Hotkey=>("Réserver F8 pour cette session ?","F8 ouvre le menu du profil actif. Choisis au clic ou au relâchement selon le mode de sélection.","Le raccourci est global. Vérifie les actions du profil avant de l’utiliser, y compris si tu es en jeu.","Activer F8"),
                    Ask::Wheel=>("Appliquer le délai de molette ?","Le mode logiciel doit déjà être actif. Dendro App relira la valeur sur la PRO X3 après la modification.","Aucun profil de la mémoire interne ne sera programmé.","Appliquer"),
                    Ask::DeleteLayout=>("Supprimer cette disposition ?","Les boutons, les deux cercles et les paliers associés à ce profil seront retirés.","Les macros et la bibliothèque de préréglages seront conservées.","Supprimer"),
                    Ask::DeleteMacro=>("Supprimer cette macro ?","Les boutons et secteurs qui utilisent cette macro reprendront leur valeur par défaut.","Les autres macros et les profils de la souris seront conservés.","Supprimer"),
                    Ask::DeletePreset=>("Supprimer ce préréglage ?","Les valeurs déjà chargées dans tes profils resteront disponibles.","Seul le préréglage de l’atelier sera supprimé.","Supprimer"),
                    Ask::Replace=>("Remplacer le préréglage ?","Un réglage porte déjà ce nom dans l’atelier.","Les profils de périphériques et les imports G HUB restent intacts.","Remplacer"),
                    Ask::ResetMap=>("Rétablir les boutons par défaut ?","Les affectations standard et G-Shift de ce profil seront effacées.","Les menus radiaux, les macros et les DPI seront conservés.","Réinitialiser"),
                };
                self.c.glyph([597, 268, 88, 57], '\u{e946}', 35, ACCENT);
                self.c.mid([150, 332, 980, 42], title, -23, WHITE);
                self.c.mid([148, 387, 988, 32], details, 16, SOFT);
                self.c.mid([148, 423, 988, 32], extra, 15, SUB);
                if q == Ask::Arm && w.config.layouts.iter().any(|l| l.primary() != Some(0)) {
                    self.c.mid([148,465,988,30], format!(
                        "Clic gauche sur le bouton {} de ce profil · Ctrl + Alt + Retour arrière pour tout arrêter",
                        w.layout().primary().unwrap_or_default()+1), -16, ACCENT);
                }
                if q == Ask::Wheel {
                    self.c.mid(
                        [381, 461, 522, 30],
                        format!(
                            "{} ms → {} ms",
                            w.wheel.unwrap_or_default() as u16 * 10,
                            w.wheel_target
                        ),
                        -17,
                        ACCENT,
                    );
                }
                self.button([510, 522, 260, 47], call, go(W::Confirm), true, true);
            }
            Modal::Layout(_) | Modal::Name => {
                let layout = modal != Modal::Name;
                self.c.text([354, 286, 575, 30], "Nom", -16, SOFT);
                self.x3_field(
                    app,
                    if layout { F::LayoutName } else { F::Name },
                    [354, 325, 575, 46],
                    "Nom unique",
                );
                if layout {
                    self.c.text(
                        [354, 391, 575, 31],
                        "Application associée · facultatif",
                        -16,
                        SOFT,
                    );
                    self.x3_field(app, F::Exe, [354, 431, 414, 46], "exemple.exe");
                    self.button(
                        [780, 431, 149, 46],
                        "Parcourir",
                        go(W::SelectApp),
                        false,
                        true,
                    );
                }
                self.button(
                    [354, 525, 575, 46],
                    "Enregistrer",
                    go(if layout { W::SaveLayout } else { W::Store }),
                    true,
                    !w.name.trim().is_empty(),
                );
            }
            Modal::Presets => {
                let entries = w.names();
                self.x3_pager([840, 181], w.first, entries.len(), 14);
                for (i, s) in entries.iter().enumerate().skip(w.first).take(14) {
                    let row = i - w.first;
                    let r = [
                        135 + row as i32 % 2 * 512,
                        254 + row as i32 / 2 * 54,
                        499,
                        47,
                    ];
                    let label = format!(
                        "{}    ·    {}",
                        if i < w.stock() {
                            "Intégré"
                        } else {
                            "Personnel"
                        },
                        s
                    );
                    self.chip(r, label, go(W::Load(i)), Some(i) == w.preset, true);
                }
                if entries.is_empty() {
                    self.c
                        .mid([142, 402, 980, 50], "Aucune mesure enregistrée.", 18, SUB);
                }
            }
            Modal::Gestures => {
                self.c.text([139,257,965,33],"Affecte « Gestes » à un bouton. Maintiens-le et déplace la souris avant de le relâcher.",16,SUB);
                for (i, label) in ["Haut", "Droite", "Bas", "Gauche", "Clic court"]
                    .into_iter()
                    .enumerate()
                {
                    self.mapping_row(
                        w,
                        Place::Gesture(i),
                        label,
                        [142, 314 + i as i32 * 56, 573, 49],
                        true,
                    );
                }
                self.c.text(
                    [760, 313, 380, 30],
                    "Ensembles prêts à l’emploi",
                    -17,
                    WHITE,
                );
                for (i, label) in ["Navigation", "Fenêtres", "Multimédia", "Défilement"]
                    .into_iter()
                    .enumerate()
                {
                    self.chip(
                        [760, 360 + i as i32 * 54, 378, 46],
                        label,
                        go(W::GestureSet(i)),
                        false,
                        !w.armed,
                    );
                }
            }
            Modal::Wheel => {
                self.c.text(
                    [242, 282, 786, 36],
                    "Délai de défilement en mode logiciel",
                    -21,
                    WHITE,
                );
                self.c.text(
                    [242, 327, 786, 30],
                    "Choisis 100 à 1 000 ms, par pas de 10 ms. Zéro désactive BHOP.",
                    16,
                    SUB,
                );
                self.toggle(
                    [242, 394, 48, 26],
                    go(W::ToggleWheel),
                    w.wheel_target != 0,
                    true,
                );
                self.x3_field(app, F::Wheel, [309, 384, 145, 45], "ms");
                self.c.text([468, 385, 68, 43], "ms", 17, SOFT);
                for (i, n) in [10u8, 30, 50, 100].into_iter().enumerate() {
                    self.chip(
                        [567 + i as i32 * 111, 386, 102, 40],
                        format!("{} ms", 10 * n as u16),
                        go(W::WheelValue(n)),
                        w.wheel_target == 10 * n as u16,
                        true,
                    );
                }
                self.c.text(
                    [242, 458, 786, 32],
                    format!(
                        "Valeur lue sur la souris · {} ms",
                        u16::from(w.wheel.unwrap_or(0)) * 10
                    ),
                    15,
                    SUB,
                );
                self.button(
                    [242, 520, 760, 47],
                    "Vérifier et appliquer",
                    go(W::Ask(Ask::Wheel)),
                    true,
                    w.wheel.is_some() && w.wheel_target <= 1000,
                );
            }
        }
    }
    fn x3_picker(&mut self, app: &App, p: Place, mode: Picker) {
        let w = &app.studio.workshop;
        for (i, (k, t)) in [
            (Picker::Actions, "Actions"),
            (Picker::Macros, "Macros"),
            (Picker::Profiles, "Profils"),
            (Picker::Shortcut, "Raccourci"),
            (Picker::Text, "Texte"),
            (Picker::Web, "Site web"),
        ]
        .into_iter()
        .enumerate()
        {
            self.chip(
                [135 + i as i32 * 117, 251, 109, 37],
                t,
                go(W::Picker(k)),
                mode == k,
                true,
            );
        }
        self.button(
            [840, 251, 156, 37],
            "Application…",
            go(W::Program),
            false,
            true,
        );
        self.button(
            [1005, 251, 140, 37],
            "Dossier",
            go(W::Folder),
            false,
            matches!(p, Place::Sector(_)),
        );
        match mode {
            Picker::Profiles => {
                self.c.text(
                    [135, 308, 812, 36],
                    "Basculer les boutons et le menu vers le profil choisi.",
                    15,
                    SUB,
                );
                self.x3_pager([986, 306], w.first, w.config.layouts.len(), 12);
                for (i, l) in w.config.layouts.iter().enumerate().skip(w.first).take(12) {
                    let row = i - w.first;
                    self.chip(
                        [
                            135 + row as i32 % 2 * 510,
                            359 + row as i32 / 2 * 46,
                            499,
                            39,
                        ],
                        format!("Profil {} · {}", i + 1, l.name),
                        go(W::ProfileBind(i)),
                        *w.layout().get(p) == Binding::Profile(i),
                        true,
                    );
                }
            }
            Picker::Actions | Picker::Macros => {
                let actions = w.options(p);
                let items = if mode == Picker::Actions {
                    actions.len()
                } else {
                    w.config.macros.len()
                };
                if mode == Picker::Actions {
                    self.x3_field(
                        app,
                        F::Filter,
                        [135, 305, 378, 38],
                        "Rechercher une action…",
                    );
                } else {
                    self.c.text(
                        [135, 305, 812, 38],
                        "Choisis une macro enregistrée dans l’onglet Macros.",
                        15,
                        SUB,
                    );
                }
                self.x3_pager([986, 306], w.first, items, 24);
                if items == 0 {
                    self.c.mid(
                        [166, 416, 945, 44],
                        if mode == Picker::Actions {
                            "Aucune action trouvée"
                        } else {
                            "Aucune macro enregistrée"
                        },
                        17,
                        SUB,
                    );
                }
                for i in (w.first..items).take(24) {
                    let row = i - w.first;
                    let b = if mode == Picker::Actions {
                        Binding::Quick(actions[i])
                    } else {
                        Binding::Macro(w.config.macros[i].id)
                    };
                    let cmd = if mode == Picker::Actions {
                        W::Quick(actions[i])
                    } else {
                        W::MacroBind(w.config.macros[i].id)
                    };
                    let rect = [
                        135 + (row % 4) as i32 * 255,
                        361 + (row / 4) as i32 * 46,
                        246,
                        39,
                    ];
                    let active = w.layout().get(p) == &b;
                    let hot = self.bind(rect, go(cmd));
                    let [x, y, _, h] = rect;
                    self.c.rect(
                        rect,
                        8,
                        if active {
                            ACCENT_BG
                        } else if hot {
                            EDGE
                        } else {
                            CARD
                        },
                    );
                    self.c.glyph(
                        [x + 3, y, 42, h],
                        ring::icon(&b),
                        16,
                        if active || hot { ACCENT } else { SUB },
                    );
                    self.c.text(
                        [x + 46, y, 192, h],
                        b.label(&w.config),
                        -14,
                        if active { ACCENT } else { WHITE },
                    );
                }
            }
            Picker::Shortcut => {
                self.c.mid(
                    [145, 335, 986, 37],
                    "Appuie sur les touches ensemble, puis relâche. Échap annule la capture.",
                    16,
                    SUB,
                );
                self.c.mid(
                    [145, 401, 986, 50],
                    if w.capture && w.shortcut.is_empty() {
                        "En attente…".into()
                    } else {
                        Binding::Keys(w.shortcut.clone()).label(&w.config)
                    },
                    -27,
                    WHITE,
                );
                self.button(
                    [405, 508, 226, 44],
                    if w.capture {
                        "Arrêter"
                    } else {
                        "Capturer les touches"
                    },
                    go(W::Capture),
                    false,
                    true,
                );
                self.button(
                    [645, 508, 223, 44],
                    "Affecter",
                    go(W::Other),
                    true,
                    !w.capture && !w.shortcut.is_empty(),
                );
            }
            Picker::Text | Picker::Web => {
                let web = mode == Picker::Web;
                self.c.text(
                    [251, 345, 780, 36],
                    if web {
                        "Adresse HTTPS"
                    } else {
                        "Texte à saisir · n’enregistre aucun secret"
                    },
                    -17,
                    SOFT,
                );
                self.x3_field(
                    app,
                    F::Text,
                    [251, 397, 780, 45],
                    if web { "https://…" } else { "Ton texte…" },
                );
                self.button(
                    [251, 492, 780, 46],
                    "Affecter",
                    go(W::Other),
                    true,
                    !w.text.trim().is_empty(),
                );
            }
        }
    }
}
