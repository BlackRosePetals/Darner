//! Darner's F1 Lighting rows and its ray tracing rows (Picture tab), as start options
//! (`super::extra::STARTS`): their value tables, which of them apply at once, which show the
//! one way this build works, and the variables `darner run` sets from the menu's file
//! ([`lighting_choices`]).
//!
//! What each drives (crate `darner-gpu`): `ambient` (Light estimate, Neutral probe light,
//! Reflection estimate, Fog cap, Foliage speck fix), `mirror` (Mirror light), `planes` (Gray
//! shadow lift, live), `lighting_passes` and `pipeline::make` (Water light, Heap defrag and
//! heat haze, Distant RT shadows), `rt_mode` (Ray tracing). Exposure is the base's own row
//! (`DARNER_EXPOSURE`, the same variable as Darner's).

use std::path::Path;

/// Light estimate (`DARNER_AMBIENT`): Darner's play default 0.8 first.
pub(super) const LIGHT_ESTIMATE: &[(&str, &str)] = &[("0.8", "0.8"), ("1", "1"), ("0.5", "0.5"), ("0", "menu.choice.off")];

/// Gray shadow lift (`DARNER_SHADOW_LIFT`): 0 to 0.3 in tenths of the most.
pub(super) const SHADOW_LIFT: &[(&str, &str)] = &[
    ("0", "look.start.shadow_lift.off"),
    ("0.03", "10%"),
    ("0.06", "20%"),
    ("0.09", "30%"),
    ("0.12", "40%"),
    ("0.15", "50%"),
    ("0.18", "60%"),
    ("0.21", "70%"),
    ("0.24", "80%"),
    ("0.27", "90%"),
    ("0.3", "look.start.shadow_lift.max"),
];

/// Neutral probe light (`DARNER_PROBE_NEUTRAL`): off unless set, as Darner runs it.
pub(super) const NEUTRAL_PROBE: &[(&str, &str)] = &[("0", "menu.choice.off"), ("0.3", "look.start.neutral_probe.on")];

/// Fog cap (`DARNER_AMBIENT_AIR`): Darner's play default 1 first.
pub(super) const FOG_CAP: &[(&str, &str)] =
    &[("1", "1"), ("0.5", "0.5"), ("0.6", "0.6"), ("0.75", "0.75"), ("1.5", "1.5"), ("2", "2"), ("0", "look.start.fog_cap.none")];

/// Heap defrag and heat haze (`DARNER_LEAVE_OUT`, written whole by the row).
pub(super) const LEAVE_OUT: &[(&str, &str)] =
    &[("", "look.start.leave_out.run"), ("02384a60fda6f2d0,731a39171b568298", "look.start.leave_out.left_out")];

/// Repainted textures (`DARNER_PAINTED_EVERY`): Darner's values, shown, not taken ([`NOT_HERE`]).
pub(super) const REPAINTED: &[(&str, &str)] =
    &[("", "menu.choice.off"), ("1", "look.start.repainted_textures.every"), ("4", "look.start.repainted_textures.every_4")];

/// Mirror light (`DARNER_MIRROR_AMBIENT`): 1 unless set.
pub(super) const MIRROR_LIGHT: &[(&str, &str)] =
    &[("", "look.start.mirror_light.default"), ("0", "menu.choice.off"), ("2", "2"), ("4", "4")];

/// Ray tracing (`DARNER_MENU_RT`): hardware, Darner's play default, first.
pub(super) const RAY_TRACING: &[(&str, &str)] = &[
    ("hardware", "look.start.ray_tracing.hardware"),
    ("software", "look.start.ray_tracing.software"),
    ("off", "menu.choice.off"),
];

/// RT build: this build's structures are always built in place, in the title's memory.
pub(super) const HW_RT_HOST: &[(&str, &str)] = &[("inplace", "look.start.hw_rt_host.inplace")];
/// RT hit triangles: always read (the positions' pool of `crate::rt`).
pub(super) const HW_RT_POSITIONS: &[(&str, &str)] = &[("1", "menu.choice.on")];
/// RT compaction: as the title asks for it.
pub(super) const HW_RT_COMPACT: &[(&str, &str)] = &[("title", "look.start.hw_rt_compact.title")];

/// Rows that show the one way this build works (no other value is taken): Darner's hardware
/// ray tracing switches, whose choices belong to its own builder.
const BASE_WAY: &[&str] = &["hw_rt_host", "hw_rt_positions", "hw_rt_compact"];

/// Rows whose feature is not in this build: Darner's looks at textures picked by index
/// (`draw.rs` `RECHECK_FRAMES`), which this base does not have (it hears of every change to a
/// texture's memory instead, `crate::descriptor::stage`).
const NOT_HERE: &[&str] = &["repainted_textures"];

/// Rows that apply at once.
const LIVE: &[&str] = &["shadow_lift"];

/// Whether the row's value cannot be changed here ([`BASE_WAY`], [`NOT_HERE`]).
pub(super) fn locked(key: &str) -> bool {
    BASE_WAY.contains(&key) || NOT_HERE.contains(&key)
}

/// The note under a locked row's help, if it is one.
pub(super) fn locked_note(key: &str) -> Option<&'static str> {
    if BASE_WAY.contains(&key) {
        Some("look.start.base_way")
    } else if NOT_HERE.contains(&key) {
        Some("look.start.not_here")
    } else {
        None
    }
}

/// Whether the row applies at once.
pub(super) fn live(key: &str) -> bool {
    LIVE.contains(&key)
}

/// A live row set to `value`: applied now. False for any other row.
pub(super) fn set_live(key: &str, value: &str) -> bool {
    match key {
        "shadow_lift" => {
            darner_gpu::planes::set_shadow_lift(value);
            true
        }
        _ => false,
    }
}

/// The rows `darner run` hands to the layer as variables: (row, variable).
const VARIABLES: &[(&str, &str)] = &[
    ("light_estimate", "DARNER_AMBIENT"),
    ("shadow_lift", "DARNER_SHADOW_LIFT"),
    ("neutral_probe", "DARNER_PROBE_NEUTRAL"),
    ("reflection_estimate", "DARNER_AMBIENT_SPECULAR"),
    ("fog_cap", "DARNER_AMBIENT_AIR"),
    ("water_light", "DARNER_WATER_LIGHT"),
    ("leave_out", "DARNER_LEAVE_OUT"),
    ("distant_rt_shadows", "DARNER_DISTANT_RT_SHADOWS"),
    ("chroma_scrub", "DARNER_AMBIENT_CHROMA_SCRUB"),
    ("mirror_light", "DARNER_MIRROR_AMBIENT"),
    ("ray_tracing", "DARNER_MENU_RT"),
];

/// The variable a row's kept value gives, if it is one of the row's values.
fn variable_for(key: &str, kept: &str) -> Option<(&'static str, &'static str)> {
    let (_, var) = VARIABLES.iter().find(|(k, _)| *k == key)?;
    let start = &super::extra::STARTS[super::extra::start(key)?];
    let (value, _) = start.values.iter().find(|(v, _)| *v == kept)?;
    Some((var, value))
}

/// At the start (`darner run`): each row's kept value as its variable, unless the environment
/// already sets it.
pub fn lighting_choices(settings: &Path) {
    for (key, var) in VARIABLES {
        if std::env::var_os(var).is_some() {
            continue;
        }
        let Some(kept) = super::menu_value(settings, key) else { continue };
        if let Some((var, value)) = variable_for(key, &kept) {
            // SAFETY: at the start, before any thread of ours reads the environment.
            unsafe { std::env::set_var(var, value) };
            super::set_by_menu(var);
            println!("settings       menu: {var}={value}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row named here is a start option with its variable, and each start option's
    /// values are told apart.
    #[test]
    fn every_row_is_a_start_option() {
        for (key, var) in VARIABLES {
            let i = super::super::extra::start(key).unwrap_or_else(|| panic!("{key}"));
            let o = &super::super::extra::STARTS[i];
            assert_eq!(o.first, Some(*var), "{key}");
            let mut seen: Vec<&str> = o.values.iter().map(|v| v.0).collect();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), o.values.len(), "{key}");
        }
        for key in BASE_WAY.iter().chain(NOT_HERE) {
            assert!(super::super::extra::start(key).is_some(), "{key}");
            assert!(locked(key) && locked_note(key).is_some());
        }
    }

    #[test]
    fn kept_values_become_variables_only_when_they_are_the_rows() {
        assert_eq!(variable_for("light_estimate", "0"), Some(("DARNER_AMBIENT", "0")));
        assert_eq!(variable_for("ray_tracing", "off"), Some(("DARNER_MENU_RT", "off")));
        assert_eq!(variable_for("ray_tracing", "sideways"), None);
        assert_eq!(variable_for("hw_rt_host", "inplace"), None);
        assert_eq!(
            variable_for("leave_out", "02384a60fda6f2d0,731a39171b568298"),
            Some(("DARNER_LEAVE_OUT", "02384a60fda6f2d0,731a39171b568298"))
        );
    }

    /// Darner's shipped defaults are the rows' first values (what an unsaved row runs with).
    #[test]
    fn the_defaults_are_darners() {
        assert_eq!(LIGHT_ESTIMATE[0].0, "0.8");
        assert_eq!(FOG_CAP[0].0, "1");
        assert_eq!(SHADOW_LIFT[0].0, "0");
        assert_eq!(NEUTRAL_PROBE[0].0, "0");
        assert_eq!(LEAVE_OUT[0].0, "");
        assert_eq!(MIRROR_LIGHT[0].0, "");
        assert_eq!(RAY_TRACING[0].0, "hardware");
        assert!(live("shadow_lift") && !live("light_estimate"));
    }
}
