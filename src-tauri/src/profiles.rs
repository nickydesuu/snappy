//! Perfiles de 1 clic: qué tweaks forman cada perfil.
//! La interfaz los aplica uno a uno (y se salta los que no aplican a tu hardware).

pub struct Profile {
    pub id: &'static str,
    pub tweaks: &'static [&'static str],
}

pub const PROFILES: &[Profile] = &[
    Profile {
        id: "smooth",
        tweaks: &[
            "optimize_fps_input_lag", "hags_on", "timer_resolution_global", "game_mode_on", "menu_show_delay",
            "explorer_fast", "classic_context_menu", "no_web_search", "start_no_recommendations", "explorer_no_ads",
            "settings_no_suggestions", "browser_background_off", "reduce_background_services", "ntfs_optimize",
            "snap_flyout_off", "wallpaper_full_quality", "taskbar_no_badges", "vivaldi_smooth_scroll", "vivaldi_memory_saver",
        ],
    },
    Profile {
        id: "performance",
        tweaks: &[
            "optimize_fps_input_lag", "power_max_performance", "graphics_presentation", "hags_on",
            "game_mode_on", "timer_resolution_global", "network_throttling_off", "nagle_off",
            "nic_low_latency", "game_bar_off", "game_enhancers", "reduce_background_services",
            "browser_background_off", "raw_mouse", "menu_show_delay", "telemetry_minimum",
            "telemetry_services_off", "no_advertising_id", "nvidia_optimize", "amd_optimize",
            "intel_gpu_performance", "ntfs_optimize", "no_notification_center",
        ],
    },
    Profile {
        id: "clean_desktop",
        tweaks: &[
            "classic_context_menu", "show_extensions", "explorer_hide_gallery", "explorer_open_thispc",
            "explorer_fast", "no_shortcut_suffix", "no_shortcut_arrow", "lockscreen_no_tips",
            "start_no_recommendations", "no_web_search", "explorer_no_ads", "settings_no_suggestions",
            "disable_copilot", "no_start_suggested_apps", "no_welcome_experience", "search_no_bing_highlights",
            "taskbar_no_widgets", "taskbar_end_task", "taskbar_hide_taskview", "dark_mode", "desktop_hide_icons", "wallpaper_full_quality",
        ],
    },
    Profile {
        id: "balanced",
        tweaks: &[
            "optimize_fps_input_lag", "game_mode_on", "game_bar_off", "network_throttling_off",
            "telemetry_minimum", "no_advertising_id", "activity_history_off", "tailored_experiences_off",
            "explorer_no_ads", "start_no_recommendations", "show_extensions", "classic_context_menu",
            "menu_show_delay", "browser_background_off", "no_start_suggested_apps",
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
