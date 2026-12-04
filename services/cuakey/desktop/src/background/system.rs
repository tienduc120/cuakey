//! What the system settings ask of Windows: how `CuaKey` starts with it, and the shortcut on the desktop.

use cuakey_application::{SystemPrefs, Toggle};
use cuakey_interfaces::Notice;
use platform_windows::{Install, StartupError, StartupMode};

/// What a change of the system settings must do in Windows; `None` leaves that part as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct SystemChanges {
    pub(crate) startup: Option<StartupMode>,
    pub(crate) shortcut: Option<Toggle>,
}

/// Whether `CuaKey`, installed as `install`, runs as administrator for `system`. The Store package cannot elevate, so
/// there the setting, which a zip install may have left on, counts as off.
pub(crate) const fn runs_as_administrator(system: &SystemPrefs, install: Install) -> bool {
    match install {
        Install::Loose => matches!(system.run_as_administrator, Toggle::On),
        Install::Packaged => false,
    }
}

/// How `CuaKey`, installed as `install`, starts with Windows for `system`.
pub(crate) const fn startup_mode(system: &SystemPrefs, install: Install) -> StartupMode {
    match (system.start_with_windows, runs_as_administrator(system, install)) {
        (Toggle::Off, _) => StartupMode::Off,
        (Toggle::On, false) => StartupMode::Normal,
        (Toggle::On, true) => StartupMode::Elevated,
    }
}

/// Why the startup mode is being applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Occasion {
    /// The app started, and keeps Windows in step with the settings.
    Start,
    /// The user changed the settings.
    Change,
}

/// The notice for a startup mode that could not be applied on `occasion`, if any. The user's own choice in Task Manager
/// goes unremarked at start, since the app starts every session; it is pointed out only when the user asks for the
/// opposite.
pub(crate) const fn startup_notice(error: &StartupError, occasion: Occasion) -> Option<Notice> {
    match error {
        StartupError::NeedsElevation => Some(Notice::StartupNeedsAdministrator),
        StartupError::DisabledByUser => match occasion {
            Occasion::Start => None,
            Occasion::Change => Some(Notice::StartupOffInTaskManager),
        },
        StartupError::ProgramPath(_)
        | StartupError::Registry { .. }
        | StartupError::Task { .. }
        | StartupError::PackageStartup { .. }
        | StartupError::PackageStartupOff(_) => Some(Notice::StartupNotChanged),
    }
}

/// What going from `before` to `after` changes in Windows for `CuaKey` installed as `install`.
pub(crate) fn system_changes(before: &SystemPrefs, after: &SystemPrefs, install: Install) -> SystemChanges {
    let starts_differently = before.start_with_windows != after.start_with_windows
        || runs_as_administrator(before, install) != runs_as_administrator(after, install);
    SystemChanges {
        startup: starts_differently.then(|| startup_mode(after, install)),
        shortcut: (before.desktop_shortcut != after.desktop_shortcut).then_some(after.desktop_shortcut),
    }
}

#[cfg(test)]
mod tests;
