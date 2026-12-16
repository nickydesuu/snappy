//! Perfiles de 1 clic: listas de tweaks que se aplican de golpe.
//! Los que no aplican a tu hardware (p. ej. NVIDIA sin GPU NVIDIA) se saltan.

use crate::tweaks;
use serde::Serialize;

pub struct Profile {
    pub id: &'static str,
    pub tweaks: &'static [&'static str],
}

pub const PROFILES: &[Profile] = &[
    Profile {
        id: "competitive",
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
            "taskbar_no_widgets", "taskbar_end_task", "taskbar_hide_taskview", "dark_mode", "accent_cyan",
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

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProfileResult {
    pub applied: Vec<String>,
    pub skipped: Vec<String>,
    pub failed: Vec<(String, String)>,
    pub restart_explorer: bool,
    pub restart_pc: bool,
}

pub fn apply(id: &str) -> ProfileResult {
    let mut r = ProfileResult::default();
    let Some(p) = PROFILES.iter().find(|p| p.id == id) else { return r };
    for tid in p.tweaks {
        let Ok(t) = tweaks::find(tid) else { continue };
        if !t.availability().0 {
            r.skipped.push(t.name.to_string());
            continue;
        }
        if t.is_applied() {
            continue;
        }
        match t.apply() {
            Ok(()) => {
                r.applied.push(t.name.to_string());
                r.restart_explorer |= t.restart_explorer;
                r.restart_pc |= t.restart_pc;
            }
            Err(e) => r.failed.push((t.name.to_string(), e.to_string())),
        }
    }
    r
}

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
