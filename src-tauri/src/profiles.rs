//! Modos de Snappy: qué tweaks forman cada uno. La interfaz los aplica uno
//! a uno y se salta los que no aplican a tu hardware.

pub struct Profile {
    pub id: &'static str,
    pub tweaks: &'static [&'static str],
}

pub const PROFILES: &[Profile] = &[
    Profile {
        id: "performance",
        tweaks: &[
            // Planificador, energía y GPU
            "optimize_fps_input_lag", "power_max_performance", "power_throttling_off", "graphics_presentation",
            "hags_on", "game_mode_on", "timer_resolution_global", "nvidia_optimize", "amd_optimize", "intel_gpu_performance",
            // Red
            "network_throttling_off", "nagle_off", "nic_low_latency", "delivery_optimization_p2p_off",
            // Juego
            "game_bar_off", "game_enhancers", "raw_mouse", "no_sticky_keys", "no_notification_center",
            // Sistema sin interrupciones
            "reduce_background_services", "browser_background_off", "ntfs_optimize", "menu_show_delay",
            "startup_no_delay", "wu_no_auto_reboot",
            // Privacidad
            "telemetry_minimum", "telemetry_services_off", "no_advertising_id",
            // Apps
            "steam_webhelper_low_priority", "steam_fast_downloads", "vivaldi_memory_saver", "vivaldi_no_background",
        ],
    },
    Profile {
        id: "smooth",
        tweaks: &[
            "optimize_fps_input_lag", "hags_on", "timer_resolution_global", "game_mode_on", "menu_show_delay",
            "startup_no_delay", "fast_shutdown", "taskbar_fast_thumbnails", "explorer_fast", "explorer_compact",
            "classic_context_menu", "no_web_search", "start_no_recommendations", "explorer_no_ads", "settings_no_suggestions",
            "browser_background_off", "reduce_background_services", "ntfs_optimize", "snap_flyout_off",
            "wallpaper_full_quality", "taskbar_no_badges", "delivery_optimization_p2p_off", "wu_no_auto_reboot",
            "vivaldi_smooth_scroll", "vivaldi_memory_saver", "vivaldi_flags", "steam_webhelper_low_priority",
        ],
    },
    Profile {
        id: "clean_desktop",
        tweaks: &[
            "classic_context_menu", "show_extensions", "explorer_hide_gallery", "explorer_hide_home", "explorer_open_thispc",
            "explorer_fast", "no_shortcut_suffix", "no_shortcut_arrow", "desktop_hide_icons", "wallpaper_full_quality",
            "lockscreen_no_tips", "no_logon_blur", "no_startup_sound", "start_no_recommendations", "start_more_pins",
            "no_web_search", "explorer_no_ads", "settings_no_suggestions", "disable_copilot", "no_start_suggested_apps",
            "no_welcome_experience", "search_no_bing_highlights", "taskbar_no_widgets", "taskbar_end_task",
            "taskbar_hide_taskview", "taskbar_no_badges", "snap_flyout_off", "dark_mode",
        ],
    },
    Profile {
        id: "balanced",
        tweaks: &[
            "optimize_fps_input_lag", "game_mode_on", "game_bar_off", "network_throttling_off", "delivery_optimization_p2p_off",
            "telemetry_minimum", "no_advertising_id", "activity_history_off", "tailored_experiences_off",
            "explorer_no_ads", "start_no_recommendations", "show_extensions", "classic_context_menu", "no_web_search",
            "disable_copilot", "menu_show_delay", "startup_no_delay", "browser_background_off", "no_start_suggested_apps",
            "wu_no_auto_reboot", "no_sticky_keys",
        ],
    },
];

#[cfg(test)]
mod t {
    #[test]
    fn profile_ids_exist() {
        for p in super::PROFILES {
            for id in p.tweaks {
                assert!(crate::tweaks::find(id).is_ok(), "tweak inexistente en perfil {}: {id}", p.id);
            }
        }
    }
}
