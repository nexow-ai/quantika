//! The menu bar on a Mac. Its Quit asks the engine first, as closing the window does.

use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tao::event_loop::EventLoopProxy;

use crate::Told;

/// Puts the menus in the bar, for as long as what it returns is kept.
pub fn show(proxy: EventLoopProxy<Told>) -> muda::Result<Menu> {
    let quit = Accelerator::new(Modifiers::META, Code::KeyQ);
    let quit = MenuItem::new("Quit Quantika", true, Some(quit));
    let app = Submenu::with_items(
        "Quantika",
        true,
        &[
            &PredefinedMenuItem::about(None, None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &quit,
        ],
    )?;
    let edit = Submenu::with_items(
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ],
    )?;
    let menu = Menu::with_items(&[&app, &edit])?;
    menu.init_for_nsapp();
    let quit = quit.id().clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if *event.id() == quit {
            let _ = proxy.send_event(Told::Touched(r#"{"do":"quit"}"#.into()));
        }
    }));
    Ok(menu)
}
