use std::path::Path;

use super::{
    BatteryRules, Install, Instances, RunLevel, StartupMode, Step, Trigger, quoted_path, run_value, steps, task_spec,
};

#[test]
fn run_value_quotes_path() {
    let value = run_value(Path::new(r"C:\Program Files\CuaKey\cuakey.exe"), "--startup");

    assert_eq!(
        value, r#""C:\Program Files\CuaKey\cuakey.exe" --startup"#,
        "a path with spaces is quoted, and the arguments follow it"
    );
}

#[test]
fn the_task_runs_the_quoted_path() {
    assert_eq!(
        quoted_path(Path::new(r"C:\Program Files\CuaKey\cuakey.exe")),
        r#""C:\Program Files\CuaKey\cuakey.exe""#,
        "the task keeps its arguments apart from the path"
    );
}

#[test]
fn task_settings_suit_a_long_running_typing_app() {
    let spec = task_spec();

    assert_eq!(spec.trigger, Trigger::AtLogon, "the task starts when the user signs in");
    assert_eq!(
        spec.run_level,
        RunLevel::Highest,
        "the task runs with the highest rights"
    );
    assert_eq!(
        spec.battery,
        BatteryRules {
            disallow_start: false,
            stop_when_leaving_mains: false,
        },
        "the task starts on battery and keeps running on it"
    );
    assert_eq!(spec.time_limit, "PT0S", "the task is never stopped for running long");
    assert_eq!(spec.priority, 4, "the task runs at normal priority");
    assert_eq!(spec.instances, Instances::IgnoreNew, "a second start is ignored");
}

#[test]
fn the_step_that_can_need_elevation_goes_first() {
    assert_eq!(
        steps(Install::Loose, StartupMode::Off),
        [Step::DeleteTask, Step::DeleteRunValue],
        "off removes both, task first"
    );
    assert_eq!(
        steps(Install::Loose, StartupMode::Normal),
        [Step::DeleteTask, Step::SetRunValue],
        "a normal start drops the task before it adds the registry value"
    );
    assert_eq!(
        steps(Install::Loose, StartupMode::Elevated),
        [Step::CreateTask, Step::DeleteRunValue],
        "an elevated start creates the task before it drops the registry value"
    );
}

#[test]
fn a_packaged_app_starts_through_its_package_not_the_run_key() {
    assert_eq!(
        steps(Install::Packaged, StartupMode::Off),
        [Step::DeleteTask, Step::DeleteRunValue, Step::DisablePackageStartup],
        "off removes the task and turns the package's startup off"
    );
    assert_eq!(
        steps(Install::Packaged, StartupMode::Normal),
        [Step::DeleteTask, Step::DeleteRunValue, Step::EnablePackageStartup],
        "Windows never reads a packaged app's own copy of the Run key, so the package's startup takes its place"
    );
    assert_eq!(
        steps(Install::Packaged, StartupMode::Elevated),
        [Step::CreateTask, Step::DeleteRunValue, Step::DisablePackageStartup],
        "the package's startup cannot run elevated, so the task does it"
    );
}

#[test]
fn a_packaged_app_removes_the_run_value_a_loose_copy_left() {
    for mode in [StartupMode::Off, StartupMode::Normal, StartupMode::Elevated] {
        assert!(
            steps(Install::Packaged, mode).contains(&Step::DeleteRunValue),
            "a loose copy's Run value would start that copy beside the package at sign-in ({mode:?})"
        );
    }
}

#[cfg(windows)]
mod package_startup_outcome {
    use windows::ApplicationModel::StartupTaskState;

    use super::super::system::{StartupError, enable_outcome};

    #[test]
    fn an_enabled_task_is_success() {
        enable_outcome(StartupTaskState::Enabled).unwrap();
        assert!(
            enable_outcome(StartupTaskState::EnabledByPolicy).is_ok(),
            "a policy that keeps it on is on as well"
        );
    }

    #[test]
    fn a_task_the_user_turned_off_says_so() {
        assert!(
            matches!(
                enable_outcome(StartupTaskState::DisabledByUser),
                Err(StartupError::DisabledByUser)
            ),
            "only the user can turn it on again, in Task Manager, so the app must tell them"
        );
    }

    #[test]
    fn a_task_left_off_otherwise_keeps_its_state() {
        assert!(matches!(
            enable_outcome(StartupTaskState::DisabledByPolicy),
            Err(StartupError::PackageStartupOff(3))
        ));
    }
}

#[cfg(windows)]
mod task_errors {
    use windows::Win32::Foundation::{E_ACCESSDENIED, E_FAIL, ERROR_FILE_NOT_FOUND};

    use super::super::system::{StartupError, create_task_error, delete_task_error};

    #[test]
    fn denied_task_change_needs_elevation() {
        let denied = || windows::core::Error::from(E_ACCESSDENIED);

        assert!(matches!(create_task_error(denied()), StartupError::NeedsElevation));
        assert!(matches!(delete_task_error(denied()), Err(StartupError::NeedsElevation)));
    }

    #[test]
    fn deleting_a_missing_task_is_success() {
        let missing = windows::core::Error::from(ERROR_FILE_NOT_FOUND.to_hresult());

        assert!(
            delete_task_error(missing).is_ok(),
            "there is no task, which is the wanted state"
        );
    }

    #[test]
    fn other_task_failures_keep_their_cause() {
        let error = windows::core::Error::from(E_FAIL);

        assert!(matches!(delete_task_error(error), Err(StartupError::Task { .. })));
    }
}

#[cfg(windows)]
mod registry {
    use std::path::Path;

    use super::super::system::{delete_run_value, read_run_value, set_run_value};
    use super::run_value;

    /// Removes the test value even when an assertion fails.
    struct Cleanup(String);

    impl Drop for Cleanup {
        fn drop(&mut self) {
            drop(delete_run_value(&self.0));
        }
    }

    #[test]
    #[ignore = "writes to the current user's registry"]
    fn startup_registry_round_trip() {
        let name = format!("CuaKeyTest-{}", std::process::id());
        let _cleanup = Cleanup(name.clone());
        let exe = Path::new(r"C:\Program Files\CuaKey\cuakey.exe");

        set_run_value(&name, exe, "--startup").unwrap();
        let written = read_run_value(&name).unwrap();
        delete_run_value(&name).unwrap();
        let after_delete = read_run_value(&name).unwrap();
        let second_delete = delete_run_value(&name);

        assert_eq!(
            written,
            Some(run_value(exe, "--startup")),
            "the value reads back as it was written"
        );
        assert_eq!(after_delete, None, "the value is gone after the delete");
        assert!(second_delete.is_ok(), "deleting what is not there is success");
    }
}

#[cfg(windows)]
mod live_task {
    use std::path::Path;

    use super::super::system::delete_task_error;
    use super::{quoted_path, task_spec};
    use crate::task_scheduler::{self, Registered};

    /// Deletes the test task even when an assertion fails.
    struct Cleanup(String);

    impl Drop for Cleanup {
        fn drop(&mut self) {
            drop(task_scheduler::delete(&self.0));
        }
    }

    #[test]
    #[ignore = "registers a scheduled task; needs an elevated process"]
    fn startup_task_round_trip() {
        let name = format!("CuaKeyTest-{}", std::process::id());
        let _cleanup = Cleanup(name.clone());
        // A program that does not exist, so the task would run nothing if the cleanup ever failed.
        let exe = Path::new(r"C:\CuaKeyTest\missing.exe");
        let spec = task_spec();

        task_scheduler::create(&name, exe, "--startup").unwrap();
        let registered = task_scheduler::read_back(&name).unwrap();
        task_scheduler::delete(&name).unwrap();
        let second_delete = task_scheduler::delete(&name).or_else(delete_task_error);

        assert_eq!(
            registered,
            Registered {
                disallow_start: spec.battery.disallow_start,
                stop_when_leaving_mains: spec.battery.stop_when_leaving_mains,
                time_limit: spec.time_limit.to_owned(),
                priority: spec.priority,
                run_level_highest: true,
                trigger_user: task_scheduler::expected_trigger_user().unwrap(),
                action_path: quoted_path(exe),
                action_arguments: "--startup".to_owned(),
            },
            "the task reads back as it was registered"
        );
        assert!(second_delete.is_ok(), "deleting a task that is not there is success");
    }
}
