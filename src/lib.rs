//! Abood Client — Horizon 26.3 project entry point.
//!
//! This is deliberately a safe project scaffold, not a functioning combat client.
//! Client-side combat, inventory mutation, and entity-hitbox APIs have not yet been
//! implemented or verified against the pinned Horizon SDK.

/// Project feature identifiers. These are metadata only; they do not activate cheats.
pub mod features {
    /// Planned automatic totem management.
    pub const AUTO_TOTEM: &str = "auto_totem";
    /// Planned target-assist functionality for private/test worlds only.
    pub const TARGET_ASSIST: &str = "target_assist";
    /// Planned entity hitbox visualization/testing.
    pub const HITBOX_TOOLS: &str = "hitbox_tools";
}

/// Build marker used by tests and CI.
pub const CLIENT_NAME: &str = "Abood Client";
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
