use cuakey_application::{InterfaceLanguageValue, SystemPrefs, ThemeValue, Toggle};
use cuakey_interfaces::Notice;
use platform_windows::{Install, StartupError, StartupMode};

use super::{Occasion, SystemChanges, runs_as_administrator, startup_mode, startup_notice, system_changes};

#[test]
fn a_startup_the_user_turned_off_in_task_manager_stays_off_quietly_at_start() {
    let notice = startup_notice(&StartupError::DisabledByUser, Occasion::Start);

    assert_eq!(
        notice, None,
        "the app starts every session, and must not nag about the user's own choice"
    );
}

#[test]
fn turning_startup_on_against_task_manager_says_where_to_turn_it_on() {
    let notice = startup_notice(&StartupError::DisabledByUser, Occasion::Change);

    assert_eq!(notice, Some(Notice::StartupOffInTaskManager));
}

#[test]
fn a_task_change_refused_for_rights_asks_for_administrator_at_any_time() {
    for occasion in [Occasion::Start, Occasion::Change] {
        assert_eq!(
            startup_notice(&StartupError::NeedsElevation, occasion),
            Some(Notice::StartupNeedsAdministrator)
        );
    }
}

#[test]
fn a_startup_task_windows_left_off_is_not_changed() {
    let notice = startup_notice(&StartupError::PackageStartupOff(3), Occasion::Change);

    assert_eq!(notice, Some(Notice::StartupNotChanged));
}

fn system() -> SystemPrefs {
    SystemPrefs {
        start_with_windows: Toggle::On,
        show_settings_at_startup: Toggle::On,
        run_as_administrator: Toggle::Off,
        desktop_shortcut: Toggle::Off,
        interface_language: InterfaceLanguageValue::English,
        theme: ThemeValue::Light,
    }
}

#[test]
fn startup_follows_start_with_windows_and_run_as_administrator() {
    let off = SystemPrefs {
        start_with_windows: Toggle::Off,
        run_as_administrator: Toggle::On,
        ..system()
    };
    let elevated = SystemPrefs {
        run_as_administrator: Toggle::On,
        ..system()
    };

    assert_eq!(startup_mode(&off, Install::Loose), StartupMode::Off);
    assert_eq!(startup_mode(&system(), Install::Loose), StartupMode::Normal);
    assert_eq!(startup_mode(&elevated, Install::Loose), StartupMode::Elevated);
}

#[test]
fn the_zip_install_runs_as_administrator_when_asked() {
    let elevated = SystemPrefs {
        run_as_administrator: Toggle::On,
        ..system()
    };

    assert!(runs_as_administrator(&elevated, Install::Loose));
    assert!(!runs_as_administrator(&system(), Install::Loose));
}

#[test]
fn the_store_install_never_runs_as_administrator() {
    let elevated = SystemPrefs {
        run_as_administrator: Toggle::On,
        ..system()
    };

    let runs_elevated = runs_as_administrator(&elevated, Install::Packaged);

    assert!(
        !runs_elevated,
        "the Store package cannot elevate; a setting kept from the zip must not make it try"
    );
}

#[test]
fn the_store_install_starts_with_normal_rights_whatever_the_setting() {
    let elevated = SystemPrefs {
        run_as_administrator: Toggle::On,
        ..system()
    };

    let mode = startup_mode(&elevated, Install::Packaged);

    assert_eq!(
        mode,
        StartupMode::Normal,
        "the package's own startup task, not a scheduled task with the highest rights"
    );
}

#[test]
fn in_the_store_install_the_administrator_setting_changes_nothing_in_windows() {
    let elevated = SystemPrefs {
        run_as_administrator: Toggle::On,
        ..system()
    };

    let changes = system_changes(&system(), &elevated, Install::Packaged);

    assert_eq!(changes, SystemChanges::default());
}

#[test]
fn nothing_is_applied_when_nothing_changed() {
    let shown = SystemPrefs {
        show_settings_at_startup: Toggle::Off,
        ..system()
    };

    assert_eq!(
        system_changes(&system(), &system(), Install::Loose),
        SystemChanges::default()
    );
    assert_eq!(
        system_changes(&system(), &shown, Install::Loose),
        SystemChanges::default(),
        "showing the settings at start changes nothing in Windows"
    );
}

#[test]
fn a_change_to_how_cuakey_starts_applies_the_new_mode() {
    let elevated = SystemPrefs {
        run_as_administrator: Toggle::On,
        ..system()
    };
    let off = SystemPrefs {
        start_with_windows: Toggle::Off,
        ..system()
    };

    assert_eq!(
        system_changes(&system(), &elevated, Install::Loose).startup,
        Some(StartupMode::Elevated)
    );
    assert_eq!(
        system_changes(&system(), &off, Install::Loose).startup,
        Some(StartupMode::Off)
    );
}

#[test]
fn a_change_to_the_shortcut_puts_it_on_or_takes_it_off() {
    let with_shortcut = SystemPrefs {
        desktop_shortcut: Toggle::On,
        ..system()
    };

    assert_eq!(
        system_changes(&system(), &with_shortcut, Install::Loose),
        SystemChanges {
            startup: None,
            shortcut: Some(Toggle::On),
        }
    );
    assert_eq!(
        system_changes(&with_shortcut, &system(), Install::Loose).shortcut,
        Some(Toggle::Off)
    );
}
