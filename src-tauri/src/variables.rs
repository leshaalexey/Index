pub mod global {
    use std::{path::PathBuf, sync::OnceLock};
	use crate::setup::Config;

	pub static LOCAL_CONFIG_DIR_PATH: OnceLock<PathBuf> = OnceLock::new();
	pub static CONFIG: OnceLock<Config> = OnceLock::new();

	pub const USUAL_ERROR: &str = "JUST ERROR, don't worry";
}