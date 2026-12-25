use super::started_by_startup_task;

#[test]
fn a_process_outside_a_package_was_not_started_by_its_startup_task() {
    assert!(
        !started_by_startup_task(),
        "Windows starts only a packaged app through its startup task, and the test runs unpackaged"
    );
}
