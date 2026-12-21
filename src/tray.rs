use std::collections::HashMap;

use anyhow::{Context, Result};
use muda::{
    CheckMenuItem, ContextMenu, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu,
};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::branding::{APP_DESCRIPTION, APP_NAME, APP_VERSION};
use crate::catalog;
use crate::state::MenuAction;

pub struct MenuBindings {
    pub actions: HashMap<MenuId, MenuAction>,
    pub check_items: HashMap<&'static str, CheckMenuItem>,
}

fn menu_label(text: &str) -> String {
    text.replace('&', "&&")
}

pub fn build() -> Result<(TrayIcon, MenuBindings)> {
    let menu = Menu::new();
    let mut actions = HashMap::new();
    let mut check_items = HashMap::new();

    let background = Submenu::new("Background Sounds", true);
    for category in catalog::CATEGORIES {
        let submenu = Submenu::new(menu_label(category.name), true);
        for slug in category.sounds {
            let sound = catalog::sound_by_slug(slug)
                .with_context(|| format!("missing embedded sound {slug}"))?;
            let id = MenuId::new(format!("sound:{slug}"));
            let item =
                CheckMenuItem::with_id(id.clone(), menu_label(sound.title), true, false, None);
            submenu
                .append(&item)
                .with_context(|| format!("failed to append menu item {}", sound.title))?;
            actions.insert(id, MenuAction::Sound(sound));
            check_items.insert(sound.slug, item);
        }
        background
            .append(&submenu)
            .with_context(|| format!("failed to append category {}", category.name))?;
    }
    menu.append(&background)
        .context("failed to append background sounds menu")?;

    menu.append(&PredefinedMenuItem::separator())
        .context("failed to append separator")?;
    let app_info = MenuItem::new(format!("{APP_NAME} {APP_VERSION}"), false, None);
    menu.append(&app_info)
        .context("failed to append app info item")?;

    menu.append(&PredefinedMenuItem::separator())
        .context("failed to append separator")?;
    let reset_id = MenuId::new("reset");
    let reset = MenuItem::with_id(reset_id.clone(), "Reset", true, None);
    menu.append(&reset)
        .context("failed to append reset item")?;
    actions.insert(reset_id, MenuAction::Reset);

    let quit_id = MenuId::new("quit");
    let quit = MenuItem::with_id(quit_id.clone(), "Quit", true, None);
    menu.append(&quit).context("failed to append quit item")?;
    actions.insert(quit_id, MenuAction::Quit);

    let image = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .context("failed to decode tray icon")?
        .into_rgba8();
    let (width, height) = image.dimensions();
    let icon = Icon::from_rgba(image.into_raw(), width, height)
        .context("failed to create tray icon")?;

    let menu_box: Box<dyn ContextMenu> = Box::new(menu);
    let tray_icon = TrayIconBuilder::new()
        .with_menu(menu_box)
        .with_tooltip(APP_DESCRIPTION)
        .with_title(APP_NAME)
        .with_icon(icon)
        .build()
        .context("failed to create system tray icon")?;

    Ok((
        tray_icon,
        MenuBindings {
            actions,
            check_items,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ampersand_is_escaped_for_muda_menus() {
        assert_eq!(menu_label("Coastal & Ocean"), "Coastal && Ocean");
        assert_eq!(menu_label("Water Sounds"), "Water Sounds");
    }
}
