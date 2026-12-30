use super::{extensions::{Renderer, Slot}, *};
use crate::peripherals::studio::{Action, HERO};

pub static DEVICES: Renderer = Renderer {
    pick: Some(|app, x, y| gear_model::pick(&app.studio, x, y).map(|id| A::Studio(Action::Part(id)))),
    clear: Some(gear_model::clear),
    motion: Some(|view, s| {
        let d = s.view.device()?;
        Some(gear_model::with_model(s, d, true, |img| view.surface.patch(HERO, img)))
    }),
    ..Renderer::new(Slot::Devices, |ui, app, heading| {
        if heading { ui.hub_titlebar(app); }
        else if let Some(Prompt::Studio(q)) = app.prompt { ui.usb_confirm(&app.studio, q); }
        else { ui.peripherals(app); }
    })
};
