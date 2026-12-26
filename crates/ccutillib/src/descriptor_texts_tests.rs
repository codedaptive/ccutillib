use crate::descriptor_texts::descriptor_texts;
use crate::{Descriptor, Hook, Service, Tier, Tool};

fn minimal() -> Descriptor {
    Descriptor {
        name: "ccting".into(),
        binary: "/bin/ccting".into(),
        source_root: "/opt/ccting".into(),
        relay: "ccting relay".into(),
        port: None,
        skills: vec![],
        hooks: vec![],
        service: None,
        tools: vec![],
    }
}

fn full() -> Descriptor {
    Descriptor {
        port: Some(7878),
        skills: vec!["skills/explore.md".into()],
        hooks: vec![
            Hook {
                event: "PreToolUse".into(),
                command: "hooks/check.sh".into(),
                matcher: Some("Bash".into()),
            },
            Hook {
                event: "SessionStart".into(),
                command: "hooks/start.sh".into(),
                matcher: None,
            },
        ],
        service: Some(Service {
            command: "/bin/serve".into(),
            arguments: vec!["--http".into()],
            environment: vec![("MODE".into(), "server".into())],
        }),
        tools: vec![
            Tool {
                name: "explore".into(),
                tier: Tier::Read,
            },
            Tool {
                name: "save".into(),
                tier: Tier::AdditiveWrite,
            },
        ],
        ..minimal()
    }
}

#[test]
fn every_text_is_labelled_in_contract_order() {
    let rows = [
        (
            "full",
            full(),
            vec![
                ("name", "ccting"),
                ("binary", "/bin/ccting"),
                ("source root", "/opt/ccting"),
                ("relay", "ccting relay"),
                ("skills 0", "skills/explore.md"),
                ("hooks 0 event", "PreToolUse"),
                ("hooks 0 command", "hooks/check.sh"),
                ("hooks 0 matcher", "Bash"),
                ("hooks 1 event", "SessionStart"),
                ("hooks 1 command", "hooks/start.sh"),
                ("service command", "/bin/serve"),
                ("service arguments 0", "--http"),
                ("service environment 0 name", "MODE"),
                ("service environment 0 value", "server"),
                ("tools 0 name", "explore"),
                ("tools 1 name", "save"),
            ],
        ),
        (
            "minimal",
            minimal(),
            vec![
                ("name", "ccting"),
                ("binary", "/bin/ccting"),
                ("source root", "/opt/ccting"),
                ("relay", "ccting relay"),
            ],
        ),
    ];
    for (row, descriptor, expected) in rows {
        let expected: Vec<(String, &str)> = expected
            .into_iter()
            .map(|(field, text)| (field.to_owned(), text))
            .collect();
        assert_eq!(descriptor_texts(&descriptor), expected, "{row}");
    }
}
