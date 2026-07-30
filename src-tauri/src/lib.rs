mod variables;
mod life_loop;
mod core;
mod setup;
mod hotkey;

use tauri::Manager;
use life_loop::{ 
    start,
    tick,
    end,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::thread::spawn(|| {
        // sleep after looping to start() can be correct
        std::thread::sleep(std::time::Duration::from_millis(50));

        loop {

            tick();
            std::thread::sleep(std::time::Duration::from_millis(50));

        }
    });

    tauri::Builder::default()
        .setup(|app| {
            let _ = variables::global::LOCAL_CONFIG_DIR_PATH.set(app.path().app_local_data_dir()?);
            start();

            Ok(())
        }) 
        .build(tauri::generate_context!())
        .expect("failed to run tauri application")
        .run(|_app_handle, event| match event {
            tauri::RunEvent::ExitRequested { api, .. } => {
                end();

                api.prevent_exit(); 
            }
            _ => {  }
        });
}