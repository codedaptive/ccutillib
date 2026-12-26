use crate::descriptor_texts::descriptor_texts;
use crate::has_parent_component::has_parent_component;
use crate::is_absolute_path::is_absolute_path;
use crate::is_drive_relative_path::is_drive_relative_path;
use crate::{Descriptor, Overrides, Problem, Setting};

type BrokenFields = fn(&Descriptor) -> Vec<String>;

pub fn validate_descriptor(
    descriptor: &Descriptor,
    overrides: Overrides,
) -> Result<&Descriptor, Vec<Problem>> {
    let rules: [(&'static str, Setting, BrokenFields); 11] = [
        ("invalid-name", Setting::AcceptInvalidName, invalid_name),
        ("invalid-binary", Setting::AcceptInvalidBinary, invalid_binary),
        ("invalid-source-root", Setting::AcceptInvalidSourceRoot, invalid_source_root),
        ("empty-relay", Setting::AcceptEmptyRelay, empty_relay),
        ("port-zero", Setting::AcceptPortZero, port_zero),
        ("control-characters", Setting::AcceptControlCharacters, control_characters),
        ("escaping-path", Setting::AcceptEscapingPath, escaping_path),
        ("empty-path", Setting::AcceptEmptyPath, empty_path),
        ("empty-hook-event", Setting::AcceptEmptyHookEvent, empty_hook_event),
        ("empty-service-command", Setting::AcceptEmptyServiceCommand, empty_service_command),
        ("invalid-tool-name", Setting::AcceptInvalidToolName, invalid_tool_name),
    ];
    let mut problems = Vec::new();
    for (rule, setting, broken_fields) in rules {
        if overrides.is_on(setting) {
            continue;
        }
        for field in broken_fields(descriptor) {
            problems.push(Problem { field, rule, setting });
        }
    }
    if problems.is_empty() {
        Ok(descriptor)
    } else {
        Err(problems)
    }
}

fn field_when(broken: bool, field: &str) -> Vec<String> {
    broken.then(|| field.to_owned()).into_iter().collect()
}

fn invalid_name(descriptor: &Descriptor) -> Vec<String> {
    let name = &descriptor.name;
    let allowed = |c: char| matches!(c, 'a'..='z' | '0'..='9' | '-');
    field_when(name.is_empty() || !name.chars().all(allowed), "name")
}

fn invalid_binary(descriptor: &Descriptor) -> Vec<String> {
    field_when(!is_absolute_path(&descriptor.binary), "binary")
}

fn invalid_source_root(descriptor: &Descriptor) -> Vec<String> {
    field_when(!is_absolute_path(&descriptor.source_root), "source root")
}

fn empty_relay(descriptor: &Descriptor) -> Vec<String> {
    field_when(descriptor.relay.is_empty(), "relay")
}

fn port_zero(descriptor: &Descriptor) -> Vec<String> {
    field_when(descriptor.port == Some(0), "port")
}

fn control_characters(descriptor: &Descriptor) -> Vec<String> {
    descriptor_texts(descriptor)
        .into_iter()
        .filter(|(_, text)| text.chars().any(char::is_control))
        .map(|(field, _)| field)
        .collect()
}

fn escaping_path(descriptor: &Descriptor) -> Vec<String> {
    let escapes = |path: &str| {
        is_absolute_path(path) || is_drive_relative_path(path) || has_parent_component(path)
    };
    let skills = descriptor.skills.iter().enumerate();
    let hooks = descriptor.hooks.iter().enumerate();
    skills
        .filter(|(_, skill)| escapes(skill))
        .map(|(index, _)| format!("skills {index}"))
        .chain(
            hooks
                .filter(|(_, hook)| escapes(&hook.command))
                .map(|(index, _)| format!("hooks {index} command")),
        )
        .collect()
}

fn empty_path(descriptor: &Descriptor) -> Vec<String> {
    let skills = descriptor.skills.iter().enumerate();
    let hooks = descriptor.hooks.iter().enumerate();
    skills
        .filter(|(_, skill)| skill.is_empty())
        .map(|(index, _)| format!("skills {index}"))
        .chain(
            hooks
                .filter(|(_, hook)| hook.command.is_empty())
                .map(|(index, _)| format!("hooks {index} command")),
        )
        .collect()
}

fn empty_hook_event(descriptor: &Descriptor) -> Vec<String> {
    let hooks = descriptor.hooks.iter().enumerate();
    hooks
        .filter(|(_, hook)| hook.event.is_empty())
        .map(|(index, _)| format!("hooks {index} event"))
        .collect()
}

fn empty_service_command(descriptor: &Descriptor) -> Vec<String> {
    let service = descriptor.service.as_ref();
    field_when(service.is_some_and(|s| s.command.is_empty()), "service command")
}

fn invalid_tool_name(descriptor: &Descriptor) -> Vec<String> {
    let tools = &descriptor.tools;
    let repeats = |index: usize, name: &str| tools.iter().take(index).any(|t| t.name == name);
    tools
        .iter()
        .enumerate()
        .filter(|(index, tool)| tool.name.is_empty() || repeats(*index, &tool.name))
        .map(|(index, _)| format!("tools {index} name"))
        .collect()
}
