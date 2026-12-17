// En release no queremos la consola negra detrás de la ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod bench;
mod commands;
mod error;
mod games;
mod layout;
mod monitor;
mod nvapi;
mod palette;
mod profiles;
mod registry;
mod rescue;
mod settings;
mod steam_watch;
mod system;
mod tools;
mod tweaks;

use commands::{app, tools as tool_cmds, tweaks as tweak_cmds};
use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const OVERLAY_KEY: Shortcut = Shortcut { mods: Modifiers::ALT, key: Code::KeyH, id: 0 };

fn main() {
    // Modo vigilante de Steam: sin ventana ni Tauri ni admin, solo espera eventos.
    if std::env::args().any(|a| a == steam_watch::ARG) {
        steam_watch::run();
        return;
    }
    // Snappy cambia ajustes del sistema: se pide a sí mismo permisos de
    // administrador. Si el usuario cancela, no se abre (como antes). En
    // desarrollo se abre sin ellos y la app lo avisa.
    #[cfg(not(debug_assertions))]
    if !system::is_elevated() && !std::env::args().any(|a| a == system::ELEVATED_ARG) {
        if let system::Relaunch::Started | system::Relaunch::Cancelled = system::relaunch_elevated() {
            return;
        }
    }
    tauri::Builder::default()
        // Abrir Snappy por segunda vez solo trae al frente la ventana que ya existe.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        // Alt+H abre/cierra el overlay. Solo existe mientras Snappy está abierto.
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if shortcut.key == Code::KeyH && event.state() == ShortcutState::Pressed {
                        let _ = app::toggle_overlay_window(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            // Si otro programa ya usa Alt+H, Snappy arranca igual: el overlay
            // sigue disponible desde su botón en Monitor.
            let _ = app.global_shortcut().register(OVERLAY_KEY);

            let window = app.get_webview_window("main").ok_or("no se encontró la ventana principal")?;
            // Mica (Win11) vía DwmSetWindowAttribute; si la build no lo soporta, Acrylic.
            if window_vibrancy::apply_mica(&window, Some(true)).is_err() {
                let _ = window_vibrancy::apply_acrylic(&window, Some((11, 13, 16, 200)));
            }
            // Tamaño y zoom según la pantalla; se crea oculta y se muestra ya
            // ajustada y con el efecto: sin parpadeo blanco ni saltos.
            layout::fit_on_start(&window);
            window.show()?;
            // Tras una actualización el vigilante de Steam pudo quedar parado.
            std::thread::spawn(steam_watch::ensure_running);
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
            tweak_cmds::list_profiles,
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
            app::bench_system,
            app::bench_save,
            app::bench_history,
            app::bench_clear,
            app::palette_current,
            app::palette_apply,
            app::palette_reset,
            tool_cmds::clean_scan,
            tool_cmds::clean_run,
            tool_cmds::rescue_list,
            tool_cmds::rescue_run,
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
            tool_cmds::steam_shutdown,
            tool_cmds::app_installed,
            tool_cmds::install_app,
            tool_cmds::uninstall_app,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Snappy");
}
