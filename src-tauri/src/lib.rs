mod device;

use device::{Command, DeviceHandle, SequenceStepInput};
use std::sync::Mutex;

struct AppState {
    device: Mutex<Option<DeviceHandle>>,
}

#[tauri::command]
fn connect(state: tauri::State<'_, AppState>, app: tauri::AppHandle) -> Result<(), String> {
    let mut device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    // Clean up stale handle if thread already exited (e.g. USB disconnect)
    if let Some(ref handle) = *device {
        if handle.is_finished() {
            drop(device.take());
        } else {
            return Err("Already connected".into());
        }
    }
    match DeviceHandle::connect(app) {
        Ok(handle) => {
            *device = Some(handle);
            Ok(())
        }
        Err(e) => Err(e),
    }
}

#[tauri::command]
fn disconnect(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(mut handle) = device.take() {
        handle.shutdown();
    }
    Ok(())
}

#[tauri::command]
fn set_output(
    state: tauri::State<'_, AppState>,
    enabled: bool,
    voltage: f64,
    current: f64,
) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::SetOutput {
            enabled,
            voltage,
            current,
        })
}

#[tauri::command]
fn set_protection(state: tauri::State<'_, AppState>, ovp: f64, ocp: f64) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::SetProtection { ovp, ocp })
}

#[tauri::command]
fn read_settings(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::ReadSettings)
}

#[tauri::command]
fn get_all_presets(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::GetAllPresets)
}

#[tauri::command]
fn save_preset(
    state: tauri::State<'_, AppState>,
    index: u8,
    voltage: f64,
    current: f64,
    ovp: f64,
    ocp: f64,
) -> Result<(), String> {
    if index == 0 || index > 9 {
        return Err("Only presets P1 through P9 can be changed".into());
    }
    if !(0.0..=30.5).contains(&voltage)
        || !(0.0..=5.05).contains(&current)
        || !(voltage..=30.5).contains(&ovp)
        || !(current..=5.05).contains(&ocp)
    {
        return Err("Preset values are outside the DP100 range".into());
    }
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::SavePreset {
            index,
            voltage,
            current,
            ovp,
            ocp,
        })
}

#[tauri::command]
fn set_system_settings(
    state: tauri::State<'_, AppState>,
    otp: f64,
    opp: f64,
    backlight: u8,
    volume: u8,
    reverse_protection: bool,
    auto_output: bool,
) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::SetSystemSettings {
            otp,
            opp,
            backlight,
            volume,
            reverse_protection,
            auto_output,
        })
}

fn validate_scan(
    scan_mode: u8,
    out_val: f64,
    start: f64,
    end: f64,
    step: f64,
    delay_ms: u64,
) -> Result<(), String> {
    if scan_mode > 1 {
        return Err("Invalid scan mode".into());
    }
    let (fixed_max, scan_max) = if scan_mode == 1 {
        (5.0, 30.0)
    } else {
        (30.0, 5.0)
    };
    if !(0.0..=fixed_max).contains(&out_val)
        || !(0.0..=scan_max).contains(&start)
        || !(0.0..=scan_max).contains(&end)
        || out_val <= 0.0
    {
        return Err("Scan values are outside the DP100 range".into());
    }
    let minimum_step = if scan_mode == 1 { 0.01 } else { 0.001 };
    if (start - end).abs() < f64::EPSILON
        || step.abs() < minimum_step
        || step.abs() > scan_max
        || (end - start).is_sign_positive() != step.is_sign_positive()
    {
        return Err("Scan start/end/step are invalid".into());
    }
    if !(1_000..=9_999_000).contains(&delay_ms) {
        return Err("Scan step duration must be between 1 and 9999 seconds".into());
    }
    Ok(())
}

fn validate_sequence(
    steps: &[SequenceStepInput],
    start_step: u16,
    end_step: u16,
    cycles: u16,
) -> Result<(), String> {
    if steps.is_empty() || steps.len() > 200 {
        return Err("A sequence must contain between 1 and 200 steps".into());
    }
    if start_step == 0
        || end_step < start_step
        || end_step as usize > steps.len()
        || cycles == 0
        || cycles > 999
    {
        return Err("Sequence range or cycle count is invalid".into());
    }
    if steps.iter().any(|step| {
        !(0.0..=30.0).contains(&step.voltage)
            || !(0.0..=5.0).contains(&step.current)
            || step.delay_ms < 1_000
            || step.delay_ms > 9_999_000
    }) {
        return Err("A sequence step is outside the DP100 range".into());
    }
    Ok(())
}

#[tauri::command]
fn start_scan(
    state: tauri::State<'_, AppState>,
    scan_mode: u8,
    out_val: f64,
    start: f64,
    end: f64,
    step: f64,
    delay_ms: u64,
) -> Result<(), String> {
    validate_scan(scan_mode, out_val, start, end, step, delay_ms)?;
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::StartScan {
            scan_mode,
            out_val,
            start,
            end,
            step,
            delay_ms,
        })
}

#[tauri::command]
fn stop_scan(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::StopScan)
}

#[tauri::command]
fn start_sequence(
    state: tauri::State<'_, AppState>,
    steps: Vec<SequenceStepInput>,
    start_step: u16,
    end_step: u16,
    cycles: u16,
) -> Result<(), String> {
    validate_sequence(&steps, start_step, end_step, cycles)?;
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::StartSequence {
            steps,
            start_step,
            end_step,
            cycles,
        })
}

#[tauri::command]
fn pause_sequence(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::PauseSequence)
}

#[tauri::command]
fn resume_sequence(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::ResumeSequence)
}

#[tauri::command]
fn stop_sequence(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::StopSequence)
}

#[tauri::command]
fn set_poll_rate(state: tauri::State<'_, AppState>, ms: u64) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::SetPollRate { ms })
}

#[tauri::command]
fn start_logging(state: tauri::State<'_, AppState>, path: String) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::StartLogging { path })
}

#[tauri::command]
fn set_debug_log(enabled: bool) -> Result<String, String> {
    device::set_debug_logging(enabled);
    Ok(device::get_debug_log_path())
}

#[tauri::command]
fn get_debug_log_path() -> String {
    device::get_debug_log_path()
}

#[tauri::command]
fn stop_logging(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::StopLogging)
}

#[tauri::command]
fn activate_preset(state: tauri::State<'_, AppState>, index: u8) -> Result<(), String> {
    if index > 9 {
        return Err("Invalid preset index".into());
    }
    let device = state.device.lock().unwrap_or_else(|e| e.into_inner());
    device
        .as_ref()
        .ok_or("Not connected")?
        .send(Command::ActivatePreset { index })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            device: Mutex::new(None),
        })
        .setup(|_app| {
            #[cfg(target_os = "macos")]
            {
                use tauri::Manager;
                if let Some(window) = _app.get_webview_window("main") {
                    use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
                    let _ = apply_vibrancy(&window, NSVisualEffectMaterial::Sidebar, None, None);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            connect,
            disconnect,
            set_output,
            set_protection,
            read_settings,
            get_all_presets,
            save_preset,
            activate_preset,
            set_system_settings,
            start_scan,
            stop_scan,
            start_sequence,
            pause_sequence,
            resume_sequence,
            stop_sequence,
            set_poll_rate,
            start_logging,
            stop_logging,
            set_debug_log,
            get_debug_log_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::{validate_scan, validate_sequence, SequenceStepInput};

    #[test]
    fn accepts_valid_current_and_voltage_scans() {
        assert!(validate_scan(0, 5.0, 0.0, 5.0, 0.001, 1_000).is_ok());
        assert!(validate_scan(1, 1.0, 30.0, 0.0, -0.01, 9_999_000).is_ok());
    }

    #[test]
    fn rejects_unsafe_or_non_progressing_scans() {
        assert!(validate_scan(0, 0.0, 0.0, 1.0, 0.1, 1_000).is_err());
        assert!(validate_scan(0, 5.0, 0.0, 1.0, -0.1, 1_000).is_err());
        assert!(validate_scan(1, 1.0, 0.0, 1.0, 0.001, 1_000).is_err());
        assert!(validate_scan(1, 1.0, 0.0, 1.0, 0.01, 999).is_err());
    }

    #[test]
    fn validates_sequence_limits() {
        let steps: Vec<_> = (0..200)
            .map(|_| SequenceStepInput {
                voltage: 30.0,
                current: 5.0,
                delay_ms: 1_000,
            })
            .collect();
        assert!(validate_sequence(&steps, 1, 200, 999).is_ok());
        assert!(validate_sequence(&steps, 0, 200, 1).is_err());
        assert!(validate_sequence(&steps, 1, 200, 0).is_err());

        let invalid = vec![SequenceStepInput {
            voltage: 30.01,
            current: 1.0,
            delay_ms: 1_000,
        }];
        assert!(validate_sequence(&invalid, 1, 1, 1).is_err());
    }
}
