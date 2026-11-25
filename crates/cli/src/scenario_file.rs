//! Reading scenario files from disk.

use std::fs;
use std::path::Path;

use anyhow::Context;
use sim::Scenario;

/// The scenario used when none is given, relative to the repository root.
pub const DEFAULT_PATH: &str = "scenarios/first_launch.toml";

/// Reads and parses the scenario at `path`.
pub fn load(path: &Path) -> anyhow::Result<Scenario> {
    let text =
        fs::read_to_string(path).with_context(|| format!("could not read {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("could not parse {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_scenario_loads_and_builds() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(DEFAULT_PATH);
        let scenario = load(&path).expect("default scenario loads");
        assert!(scenario.build().is_ok());
    }
}
