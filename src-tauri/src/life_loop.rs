use crate::{setup, variables};

pub fn start() {
	let setup = setup::Setup::new();

	let _ = variables::global::CONFIG.set(setup.init_read()
		.expect("NOT ?init_read()? worked"));
}

pub fn tick() {

	// TODO: IF NEEDED SOMETHING IN  APP LOOP (MAYBE IT PARALLEL WITH TAURI LOOP)

}

pub fn end() {
	// APP END
}