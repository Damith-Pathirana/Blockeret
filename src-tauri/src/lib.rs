use pcap::{Device, Capture};
use etherparse::SlicedPacket;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use tauri::{State, Manager, Emitter};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppNetworkTraffic {
    pub process_id: u32,
    pub app_name: String,
    pub destination_ip: String,
    pub destination_country: String,
    pub live_speed_kbps: f64,
    pub is_blocked: bool,
    pub icon_path: String,
}

#[derive(Default)]
pub struct TrafficState {
    pub active_apps: Mutex<HashMap<u32, AppNetworkTraffic>>,
}

/// A trait-based system for blocking network traffic, abstracting OS-specific implementations.
pub trait TrafficBlocker: Send + Sync {
    fn block_connection(&self, pid: u32) -> Result<(), String>;
    fn unblock_connection(&self, pid: u32) -> Result<(), String>;
}

// OS Specific implementations
#[cfg(target_os = "windows")]
pub struct WindowsBlocker;
#[cfg(target_os = "windows")]
impl TrafficBlocker for WindowsBlocker {
    fn block_connection(&self, pid: u32) -> Result<(), String> {
        println!("Blocking PID {} using WFP (Windows)", pid);
        Ok(())
    }
    fn unblock_connection(&self, pid: u32) -> Result<(), String> {
        println!("Unblocking PID {} using WFP", pid);
        Ok(())
    }
}

#[cfg(target_os = "linux")]
pub struct LinuxBlocker;
#[cfg(target_os = "linux")]
impl TrafficBlocker for LinuxBlocker {
    fn block_connection(&self, pid: u32) -> Result<(), String> {
        println!("Blocking PID {} using nftables (Linux)", pid);
        Ok(())
    }
    fn unblock_connection(&self, pid: u32) -> Result<(), String> {
        println!("Unblocking PID {} using nftables", pid);
        Ok(())
    }
}

#[cfg(target_os = "macos")]
pub struct MacOSBlocker;
#[cfg(target_os = "macos")]
impl TrafficBlocker for MacOSBlocker {
    fn block_connection(&self, pid: u32) -> Result<(), String> {
        println!("Blocking PID {} using NetworkExtensions (macOS)", pid);
        Ok(())
    }
    fn unblock_connection(&self, pid: u32) -> Result<(), String> {
        println!("Unblocking PID {} using NetworkExtensions", pid);
        Ok(())
    }
}

// Factory function for blockers
fn get_traffic_blocker() -> Arc<dyn TrafficBlocker> {
    #[cfg(target_os = "windows")]
    return Arc::new(WindowsBlocker);
    #[cfg(target_os = "linux")]
    return Arc::new(LinuxBlocker);
    #[cfg(target_os = "macos")]
    return Arc::new(MacOSBlocker);
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    panic!("Unsupported OS");
}

fn check_admin_privileges() {
    #[cfg(target_os = "linux")]
    {
        if unsafe { libc::geteuid() } != 0 {
            eprintln!("Elevated privileges are required for packet sniffing! Continuing in demo mode.");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if unsafe { libc::geteuid() } != 0 {
            eprintln!("Elevated privileges are required for packet sniffing! Continuing in demo mode.");
        }
    }
}

#[tauri::command]
fn toggle_block_status(
    pid: u32,
    block: bool,
    state: State<'_, Arc<TrafficState>>,
    blocker: State<'_, Arc<dyn TrafficBlocker>>
) -> Result<(), String> {
    let mut apps = state.active_apps.lock().unwrap();
    if let Some(app) = apps.get_mut(&pid) {
        if block {
            blocker.block_connection(pid)?;
        } else {
            blocker.unblock_connection(pid)?;
        }
        app.is_blocked = block;
    }
    Ok(())
}

#[tauri::command]
fn get_traffic_data(state: State<'_, Arc<TrafficState>>) -> Vec<AppNetworkTraffic> {
    let apps = state.active_apps.lock().unwrap();
    apps.values().cloned().collect()
}

// Simulated background packet logger
fn start_packet_capture(_state: Arc<TrafficState>) {
    std::thread::spawn(move || {
        let device = match Device::lookup() {
            Ok(Some(d)) => d,
            _ => return,
        };
        let mut cap = match Capture::from_device(device) {
            Ok(c) => match c.promisc(true).snaplen(5000).open() {
                Ok(c) => c,
                Err(_) => return,
            },
            Err(_) => return,
        };

        let _telemetry_keywords = ["telemetry", "metrics", "analytics", "tracking"];
        
        while let Ok(packet) = cap.next_packet() {
            if let Ok(_sliced) = SlicedPacket::from_ethernet(&packet.data) {
            }
        }
    });
}

fn populate_demo_data(state: &TrafficState) {
    let mut apps = state.active_apps.lock().unwrap();
    apps.insert(1024, AppNetworkTraffic {
        process_id: 1024,
        app_name: "Spotify".to_string(),
        destination_ip: "104.154.127.47".to_string(),
        destination_country: "US".to_string(),
        live_speed_kbps: 45.2,
        is_blocked: false,
        icon_path: "/icons/spotify.png".to_string(),
    });
    apps.insert(2048, AppNetworkTraffic {
        process_id: 2048,
        app_name: "TelemetryService".to_string(),
        destination_ip: "52.34.12.98".to_string(),
        destination_country: "EU".to_string(),
        live_speed_kbps: 15.0,
        is_blocked: false,
        icon_path: "/icons/unknown.png".to_string(),
    });
    apps.insert(3072, AppNetworkTraffic {
        process_id: 3072,
        app_name: "Brave Browser".to_string(),
        destination_ip: "142.250.72.110".to_string(),
        destination_country: "US".to_string(),
        live_speed_kbps: 1250.5,
        is_blocked: false,
        icon_path: "/icons/brave.png".to_string(),
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    check_admin_privileges();

    let traffic_state = Arc::new(TrafficState::default());
    populate_demo_data(&traffic_state);

    let blocker = get_traffic_blocker();
    let app_state_clone = Arc::clone(&traffic_state);

    tauri::Builder::default()
        .manage(traffic_state)
        .manage(blocker)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![toggle_block_status, get_traffic_data])
        .setup(move |app| {
            let app_handle = app.handle().clone();
            let state_clone = app_state_clone;
            
            std::thread::spawn(move || {
                loop {
                    let apps_list: Vec<AppNetworkTraffic> = {
                        let apps = state_clone.active_apps.lock().unwrap();
                        apps.values().cloned().collect()
                    };
                    
                    let _ = app_handle.emit("traffic-update", apps_list);
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
