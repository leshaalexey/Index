use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyEventReceiver, GlobalHotKeyManager, hotkey::{Code, HotKey, Modifiers},
};
use crate::variables::global::{ USUAL_ERROR, CONFIG };


struct GHotkey {

	hotkey: HotKey,
	receiver: GlobalHotKeyEventReceiver

}

impl GHotkey {
	pub fn new(&self) -> GHotkey {
		let manager = GlobalHotKeyManager::new().expect(USUAL_ERROR);

		let parsed_keys = self.parse_hotkey(self.get_global_hotkey());
		let hotkey = HotKey::new(parsed_keys.0, parsed_keys.1);

		let _ = manager.register(hotkey);
		let receiver = GlobalHotKeyEvent::receiver().clone();


		GHotkey { 

			hotkey,
			receiver

		}

	}

	// NOW IT MUST BE CALL ONLY IN LOOPS
	pub fn 

	fn get_global_hotkey(&self) -> &str {
		&CONFIG.get()
			.expect(USUAL_ERROR).hotkey_config.global_hotkey
	}

	fn parse_hotkey(&self, input: &str) -> (Option<Modifiers>, Code) {
		let mut modifiers = Modifiers::empty();
		let mut key: Option<Code> = None;

		for part in input.split('+') {
			let p = part.trim().to_lowercase();

			match p.as_str() {
				"ctrl" | "control" => modifiers |= Modifiers::CONTROL,
				"shift" => modifiers |= Modifiers::SHIFT,
				"alt" | "option" => modifiers |= Modifiers::ALT,
				"super" | "cmd" | "command" | "win" | "meta" => modifiers |= Modifiers::SUPER,

				"a" => key = Some(Code::KeyA),
				"b" => key = Some(Code::KeyB),
				"c" => key = Some(Code::KeyC),
				"d" => key = Some(Code::KeyD),
				"e" => key = Some(Code::KeyE),
				"f" => key = Some(Code::KeyF),
				"g" => key = Some(Code::KeyG),
				"h" => key = Some(Code::KeyH),
				"i" => key = Some(Code::KeyI),
				"j" => key = Some(Code::KeyJ),
				"k" => key = Some(Code::KeyK),
				"l" => key = Some(Code::KeyL),
				"m" => key = Some(Code::KeyM),
				"n" => key = Some(Code::KeyN),
				"o" => key = Some(Code::KeyO),
				"p" => key = Some(Code::KeyP),
				"q" => key = Some(Code::KeyQ),
				"r" => key = Some(Code::KeyR),
				"s" => key = Some(Code::KeyS),
				"t" => key = Some(Code::KeyT),
				"u" => key = Some(Code::KeyU),
				"v" => key = Some(Code::KeyV),
				"w" => key = Some(Code::KeyW),
				"x" => key = Some(Code::KeyX),
				"y" => key = Some(Code::KeyY),
				"z" => key = Some(Code::KeyZ),

				"0" => key = Some(Code::Digit0),
				"1" => key = Some(Code::Digit1),
				"2" => key = Some(Code::Digit2),
				"3" => key = Some(Code::Digit3),
				"4" => key = Some(Code::Digit4),
				"5" => key = Some(Code::Digit5),
				"6" => key = Some(Code::Digit6),
				"7" => key = Some(Code::Digit7),
				"8" => key = Some(Code::Digit8),
				"9" => key = Some(Code::Digit9),

				"f1" => key = Some(Code::F1),
				"f2" => key = Some(Code::F2),
				"f3" => key = Some(Code::F3),
				"f4" => key = Some(Code::F4),
				"f5" => key = Some(Code::F5),
				"f6" => key = Some(Code::F6),
				"f7" => key = Some(Code::F7),
				"f8" => key = Some(Code::F8),
				"f9" => key = Some(Code::F9),
				"f10" => key = Some(Code::F10),
				"f11" => key = Some(Code::F11),
				"f12" => key = Some(Code::F12),

				"space" => key = Some(Code::Space),
				"tab" => key = Some(Code::Tab),
				"enter" | "return" => key = Some(Code::Enter),
				"esc" | "escape" => key = Some(Code::Escape),
				"backspace" => key = Some(Code::Backspace),

				_ => return (None, None.unwrap())
			}
		}

		(Option::Some(modifiers), key.unwrap())
	}
}