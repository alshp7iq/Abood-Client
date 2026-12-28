use mod_api::{self, Hooks};

/// Abood Client mod implementation.
#[derive(Default)]
struct AboodClient;

#[mod_api::horizon_mod]
impl Hooks for AboodClient {}

/// Project feature identifiers.
pub mod features {
    /// Planned automatic totem management.
    pub const AUTO_TOTEM: &str = "auto_totem";

    /// Planned target-assist functionality.
    pub const TARGET_ASSIST: &str = "target_assist";

    /// Planned entity hitbox tools.
    pub const HITBOX_TOOLS: &str = "hitbox_tools";
}

/// Project name.
pub const CLIENT_NAME: &str = "Abood Client";

/// Target Minecraft game version.
pub const TARGET_GAME: &str = "26.3";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_metadata_is_present() {
        assert_eq!(CLIENT_NAME, "Abood Client");
        assert_eq!(TARGET_GAME, "26.3");
    }

    #[test]
    fn planned_features_have_stable_ids() {
        assert_eq!(features::AUTO_TOTEM, "auto_totem");
        assert_eq!(features::TARGET_ASSIST, "target_assist");
        assert_eq!(features::HITBOX_TOOLS, "hitbox_tools");
    }
}

