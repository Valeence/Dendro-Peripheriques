//! Atelier PRO X3. Les commandes de session sont toujours visibles, y compris
//! pendant l'essai de la course ou dans le sélecteur d'actions.
use super::*;
use crate::peripherals::workshop::{
    self as x,
    catalog::{Binding, Place},
    ring, Action as W, Confirm as Ask, Entry as F, Modal, Picker, Tab, Workshop,
};
fn go(a: W) -> A {
    act(U::Workshop(a))
}
const TILE: Ink = CARD;
const MUTE: Ink = SUB;
impl Panel {
    pub(super) fn x3(&mut self, app: &App) {
        let s = &app.studio;
        let w = &s.workshop;
        for (i, (t, label)) in Tab::ALL.into_iter().enumerate() {
            let x = 109 + i as i32 * 134;
            let b = [x, 109, 127, 39];
            let hot = self.bind(b, go(W::Tab(t)));
            if t == w.tab {
                self.c.rect([x + 60, 146, 6, 6], 1, BLUE);
            } else if hot {
                self.c.rect(b, 8, CARD);
            }
            self.c
                .mid(b, label, -14, if t == w.tab || hot { WHITE } else { SUB });
        }
        self.c.panel([109, 163, 1065, 495], 10, PANEL, EDGE);
        self.x3_content(app);
        let (studio, err) = s.status();
        let fallback = if w.armed {
            "Affectations temporaires actives"
        } else {
            "Réglages enregistrés localement. Active les boutons quand tu es prêt."
        };
        let (msg, bad) = if s.busy() && !w.occupied() || s.conflict.is_some() {
            (studio, err)
        } else if !w.info.is_empty() {
            (w.info.as_str(), w.error)
        } else if s.mouse.is_none() && !s.errors[0].is_empty() {
            (s.errors[0].as_str(), true)
        } else {
            (fallback, false)
        };
        let (a, b) = crate::ui::text::two_lines(msg, 69);
        self.c.glyph(
            [110, 680, 33, 42],
            if bad { '\u{e7ba}' } else { '\u{e946}' },
            17,
            if bad { RED } else { SUB },
        );
        self.c.text(
            [150, if b.is_empty() { 686 } else { 673 }, 540, 30],
            a,
            14,
            if bad { RED } else { SOFT },
        );
        self.c
            .text([150, 698, 540, 27], b, 14, if bad { RED } else { SUB });
        self.chip(
            [700, 680, 135, 43],
            if w.hotkey {
                "F8 · activé"
            } else {
                "F8 · menu"
            },
            go(W::Shortcut),
            w.hotkey,
            w.modal.is_none(),
        );
        let name = if w.armed {
            &w.active().name
        } else {
            &w.layout().name
        };
        self.c.right([842, 682, 126, 37], name, -14, SUB);
        self.button(
            [981, 680, 193, 43],
            if w.armed {
                "Arrêter les actions"
            } else {
                "Activer les boutons"
            },
            go(if w.armed { W::Stop } else { W::Ask(Ask::Arm) }),
            true,
            w.armed || w.modal.is_none() && !s.busy() && !app.paused,
        );
    }
    fn x3_field(&mut self, app: &App, entry: F, rect: Box2, placeholder: &str) {
        self.field(app, Field::Workshop(entry), rect, placeholder);
    }
    fn x3_card(&mut self, b: Box2, label: &str) {
        self.c.panel(b, 13, WELL, EDGE);
        self.c
            .text([b[0] + 18, b[1] + 13, b[2] - 36, 32], label, -17, WHITE);
    }
    fn x3_line(&mut self, x: i32, y: i32, w: i32) {
        self.c.rect([x, y, w, 1], 0, EDGE);
    }
    fn x3_content(&mut self, app: &App) {
        let w = &app.studio.workshop;
        if let Some(modal) = w.modal {
            self.x3_modal(app, modal);
            return;
        }
        match w.tab {
            Tab::Buttons => self.x3_buttons(w),
            Tab::Ring => self.x3_ring(w),
            Tab::Macros => self.x3_macros(app),
            Tab::Dpi => self.x3_dpi(app),
            Tab::Hits => self.x3_hits(app),
            Tab::Aim => self.x3_aim(w),
            Tab::Calibration => self.x3_calibrate(app),
            Tab::Power => self.x3_power(w),
        }
    }
}
mod editor;
mod labs;
mod mappings;
mod picker;
mod sensitivity;
