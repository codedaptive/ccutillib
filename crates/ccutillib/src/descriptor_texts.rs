use crate::Descriptor;

pub(crate) fn descriptor_texts(descriptor: &Descriptor) -> Vec<(String, &str)> {
    let mut texts = vec![
        ("name".to_owned(), descriptor.name.as_str()),
        ("binary".to_owned(), descriptor.binary.as_str()),
        ("source root".to_owned(), descriptor.source_root.as_str()),
        ("relay".to_owned(), descriptor.relay.as_str()),
    ];
    for (index, skill) in descriptor.skills.iter().enumerate() {
        texts.push((format!("skills {index}"), skill));
    }
    for (index, hook) in descriptor.hooks.iter().enumerate() {
        texts.push((format!("hooks {index} event"), &hook.event));
        texts.push((format!("hooks {index} command"), &hook.command));
        if let Some(matcher) = &hook.matcher {
            texts.push((format!("hooks {index} matcher"), matcher));
        }
    }
    if let Some(service) = &descriptor.service {
        texts.push(("service command".to_owned(), &service.command));
        for (index, argument) in service.arguments.iter().enumerate() {
            texts.push((format!("service arguments {index}"), argument));
        }
        for (index, (name, value)) in service.environment.iter().enumerate() {
            texts.push((format!("service environment {index} name"), name));
            texts.push((format!("service environment {index} value"), value));
        }
    }
    for (index, tool) in descriptor.tools.iter().enumerate() {
        texts.push((format!("tools {index} name"), &tool.name));
    }
    texts
}
