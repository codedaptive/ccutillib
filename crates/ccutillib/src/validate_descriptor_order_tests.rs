use crate::validate_descriptor_test_fixtures::{assert_rejected, broken, hook, problem};
use crate::Setting;

#[test]
fn problems_follow_rule_then_field_order() {
    assert_rejected(
        "two rules for one name",
        &broken(|d| d.name = "Cc\nting".into()),
        vec![
            problem("name", "invalid-name", Setting::AcceptInvalidName),
            problem(
                "name",
                "control-characters",
                Setting::AcceptControlCharacters,
            ),
        ],
    );
    assert_rejected(
        "two empty hook events",
        &broken(|d| {
            d.hooks[0].event.clear();
            d.hooks.push(hook("", "hooks/stop.sh", "Bash"));
        }),
        vec![
            problem(
                "hooks 0 event",
                "empty-hook-event",
                Setting::AcceptEmptyHookEvent,
            ),
            problem(
                "hooks 1 event",
                "empty-hook-event",
                Setting::AcceptEmptyHookEvent,
            ),
        ],
    );
}
