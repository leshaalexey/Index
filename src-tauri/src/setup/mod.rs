use serde::{Deserialize, Serialize, de::value::Error};
use std::fs;
use crate::variables::{self, global::USUAL_ERROR};
use std::path::PathBuf;


#[derive(Serialize, Deserialize, Debug)]
pub struct Config {

	pub hotkey_config: HotkeyConfig,

}


#[derive(Serialize, Deserialize, Debug)]
pub struct HotkeyConfig {

	pub global_hotkey: String,

}

pub struct Setup {

	config_path: PathBuf,

}


impl Setup {
	pub fn new() -> Self {
		let config_dir = variables::global::LOCAL_CONFIG_DIR_PATH.get()
				.expect("GLOBAL VARIABLE ERROR");

		Self { 

			config_path: config_dir.join("config.toml"),

		}
	}

	pub fn init_read(&self) -> Result<Config, Error> {
		if self.config_path.exists() 
			&& fs::metadata(self.config_path.clone())
				.expect(USUAL_ERROR).len() != 0 
		{

			let contents = fs::read_to_string(self.config_path.clone()).expect("");
			let config: Config = toml::from_str(&contents).expect("");

			Ok(config)

		}
		else {
			let config = self.init_defaults();
			let toml_str = toml::to_string_pretty(&config).expect("");

			fs::write(self.config_path.clone(), toml_str).expect("ERROR CONFIG FILE CREATED");

			Ok(config)
		}

	}

	fn init_defaults(&self) -> Config {
		let hotkeys = self.init_hotkeys();

		Config { 
			
			hotkey_config: hotkeys,
		
		}
	}

	fn init_hotkeys(&self) -> HotkeyConfig {
		let _hotkey = String::from("сtrl+shift+s");
		
		HotkeyConfig { 

			global_hotkey: _hotkey,

		}
	}
	
	fn write() {
		// TODO: SETTINGS WRITING
	}

}