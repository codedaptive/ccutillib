mod arch;
#[cfg(feature = "config-file")]
pub mod config_file;
mod descriptor;
mod descriptor_texts;
mod has_parent_component;
mod hook;
mod is_absolute_path;
mod is_drive_relative_path;
mod os;
mod overrides;
mod overrides_is_on;
mod overrides_with;
mod platform_selection;
mod problem;
mod select_platform;
mod service;
mod setting;
mod setting_bit;
mod setting_name;
mod tier;
mod tool;
mod validate_descriptor;
pub use arch::Arch;
pub use descriptor::Descriptor;
pub use hook::Hook;
pub use os::Os;
pub use overrides::Overrides;
pub use platform_selection::PlatformSelection;
pub use problem::Problem;
pub use select_platform::select_platform;
pub use service::Service;
pub use setting::Setting;
pub use tier::Tier;
pub use tool::Tool;
pub use validate_descriptor::validate_descriptor;
#[cfg(test)]
mod descriptor_texts_tests;
#[cfg(test)]
mod has_parent_component_tests;
#[cfg(test)]
mod is_absolute_path_tests;
#[cfg(test)]
mod is_drive_relative_path_tests;
#[cfg(test)]
mod overrides_is_on_tests;
#[cfg(test)]
mod overrides_with_tests;
#[cfg(test)]
mod select_platform_tests;
#[cfg(test)]
mod setting_bit_tests;
#[cfg(test)]
mod setting_name_tests;
#[cfg(test)]
mod validate_descriptor_fields_tests;
#[cfg(test)]
mod validate_descriptor_lists_tests;
#[cfg(test)]
mod validate_descriptor_order_tests;
#[cfg(test)]
mod validate_descriptor_override_fields_tests;
#[cfg(test)]
mod validate_descriptor_override_lists_tests;
#[cfg(test)]
mod validate_descriptor_paths_tests;
#[cfg(test)]
mod validate_descriptor_test_fixtures;
#[cfg(test)]
mod validate_descriptor_whole_tests;
