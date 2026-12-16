// En release no queremos la consola negra detrás de la ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod bench;
mod commands;
mod error;
mod games;
mod monitor;
mod nvapi;
mod profiles;
mod registry;
mod settings;
mod system;
mod tools;
mod tweaks;

use commands::{app, tools as tool_cmds, tweaks as tweak_cmds};
use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

fn main() {
    let overlay_key = Shortcut::new(Some(Modifiers::ALT), Code::KeyH);

    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        // Alt+H abre/cierra el overlay. Solo existe mientras Snappy está abierto.
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_shortcut(overlay_key)
                .expect("atajo Alt+H")
                .with_handler(move |app, shortcut, event| {
                    if shortcut == &overlay_key && event.state() == ShortcutState::Pressed {
                        let _ = app::toggle_overlay_window(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let window = app.get_webview_window("main").ok_or("no se encontró la ventana principal")?;
            // Mica (Win11) vía DwmSetWindowAttribute; si la build no lo soporta, Acrylic.
            if window_vibrancy::apply_mica(&window, Some(true)).is_err() {
                let _ = window_vibrancy::apply_acrylic(&window, Some((11, 13, 16, 200)));
            }
            // Se crea oculta y se muestra ya con el efecto: sin parpadeo blanco.
            window.show()?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Cerrar la ventana principal cierra todo (overlay incluido):
            // Snappy nunca se queda en segundo plano.
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![
            tweak_cmds::list_tweaks,
            tweak_cmds::get_states,
            tweak_cmds::set_tweak,
            tweak_cmds::revert_all,
            tweak_cmds::apply_profile,
            tweak_cmds::restart_explorer,
            app::system_info,
            app::app_status,
            app::create_restore_point,
            app::ensure_restore_point,
            app::get_settings,
            app::set_settings,
            app::open_data_folder,
            app::open_repo,
            app::hw_snapshot,
            app::toggle_overlay,
            app::bench_cpu,
            app::bench_save,
            app::bench_history,
            app::bench_clear,
            tool_cmds::clean_scan,
            tool_cmds::clean_run,
            tool_cmds::optimize_drives,
            tool_cmds::repair_system,
            tool_cmds::fix_defender,
            tool_cmds::open_driver_page,
            tool_cmds::bloat_list,
            tool_cmds::bloat_remove,
            tool_cmds::dns_test,
            tool_cmds::dns_current,
            tool_cmds::dns_set,
            tool_cmds::games_list,
            tool_cmds::game_apply,
            tool_cmds::game_restore,
            tool_cmds::steam_restart_webhelper,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Snappy");
}
