use melyth_screen_values::main_menu_bar::{
    MainMenuCommand, MainMenuModifier, MainMenuRole, MainMenuRow, shown_main_menu_bar,
};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::sel;
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::NSString;

use crate::host_menu_choices::HostMenuChoices;
use crate::host_menu_sections::placed_sections;

fn selector_of(command: MainMenuCommand) -> Option<objc2::runtime::Sel> {
    match command {
        MainMenuCommand::AboutApplication => Some(sel!(orderFrontStandardAboutPanel:)),
        MainMenuCommand::Services | MainMenuCommand::Settings | MainMenuCommand::ToggleColumn => None,
        MainMenuCommand::HideApplication => Some(sel!(hide:)),
        MainMenuCommand::HideOtherApplications => Some(sel!(hideOtherApplications:)),
        MainMenuCommand::ShowEveryApplication => Some(sel!(unhideAllApplications:)),
        MainMenuCommand::Quit => Some(sel!(terminate:)),
        MainMenuCommand::Cut => Some(sel!(cut:)),
        MainMenuCommand::Copy => Some(sel!(copy:)),
        MainMenuCommand::Paste => Some(sel!(paste:)),
        MainMenuCommand::SelectAll => Some(sel!(selectAll:)),
        MainMenuCommand::ToggleFullScreen => Some(sel!(toggleFullScreen:)),
        MainMenuCommand::Minimize => Some(sel!(performMiniaturize:)),
        MainMenuCommand::Zoom => Some(sel!(performZoom:)),
        MainMenuCommand::BringAllToFront => Some(sel!(arrangeInFront:)),
    }
}

fn modifier_flags_of(modifiers: &[MainMenuModifier]) -> NSEventModifierFlags {
    let mut flags = NSEventModifierFlags::empty();

    for modifier in modifiers {
        flags |= match modifier {
            MainMenuModifier::Command => NSEventModifierFlags::Command,
            MainMenuModifier::Option => NSEventModifierFlags::Option,
            MainMenuModifier::Control => NSEventModifierFlags::Control,
            MainMenuModifier::Shift => NSEventModifierFlags::Shift,
        };
    }

    flags
}

fn menu_item_of(row: &MainMenuRow, main: MainThreadMarker) -> Retained<NSMenuItem> {
    let Some(command) = row.command else {
        return NSMenuItem::separatorItem(main);
    };

    let row_item = NSMenuItem::new(main);

    row_item.setTitle(&NSString::from_str(&row.label));
    row_item.setKeyEquivalent(&NSString::from_str(&row.key_equivalent));
    row_item.setKeyEquivalentModifierMask(modifier_flags_of(&row.modifiers));

    if let Some(selector) = selector_of(command) {
        unsafe { row_item.setAction(Some(selector)) };
    } else {
        row_item.setEnabled(false);
    }

    row_item
}

pub fn placed_main_menu_bar(main: MainThreadMarker) -> Retained<HostMenuChoices> {
    let application = NSApplication::sharedApplication(main);
    let bar = NSMenu::new(main);
    let target = HostMenuChoices::new();

    for shown in shown_main_menu_bar() {
        let menu = NSMenu::new(main);
        let bar_item = NSMenuItem::new(main);

        menu.setTitle(&NSString::from_str(&shown.title));
        bar_item.setTitle(&NSString::from_str(&shown.title));

        for row in &shown.rows {
            menu.addItem(&menu_item_of(row, main));
        }

        bar_item.setSubmenu(Some(&menu));
        bar.addItem(&bar_item);

        match shown.role {
            MainMenuRole::Windows => application.setWindowsMenu(Some(&menu)),
            MainMenuRole::Help => application.setHelpMenu(Some(&menu)),
            MainMenuRole::Application | MainMenuRole::Standard => {}
        }
    }

    placed_sections(&bar, &target, main);
    application.setMainMenu(Some(&bar));

    target
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_the_application_shows_has_a_title() {
        let shown = shown_main_menu_bar();

        assert!(shown.iter().all(|menu| !menu.title.is_empty()));
        assert!(shown.iter().any(|menu| menu.role == MainMenuRole::Windows));
        assert!(shown.iter().any(|menu| menu.role == MainMenuRole::Help));
    }

    #[test]
    fn every_command_the_menu_bar_names_is_either_wired_or_disabled() {
        for menu in shown_main_menu_bar() {
            for row in menu.rows {
                let Some(command) = row.command else { continue };

                assert!(
                    selector_of(command).is_some()
                        || matches!(
                            command,
                            MainMenuCommand::Services | MainMenuCommand::Settings | MainMenuCommand::ToggleColumn
                        ),
                    "{command:?} is neither wired nor knowingly left out"
                );
            }
        }
    }
}
