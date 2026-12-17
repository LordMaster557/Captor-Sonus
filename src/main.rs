// Captor Sonus - ein Fenster, vier Bereiche: YT-Download, Spotify,
// Sortieren und die Werkzeuge-Stand-Anzeige mit Update-Knopf.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cover;
mod download;
mod ordner;
mod pruef_platte;
mod sortier;
mod spotify;
mod werkzeuge;

use std::sync::atomic::{AtomicU64, Ordering};
use tauri::Manager;

/// Das Lebenszeichen des Fensters: app.js meldet alle fuenf Sekunden per
/// cs_heartbeat, hier zaehlt die Uhr mit. Steht der Wert still, ist der
/// WebView2-Renderer fort - der Fall, in dem das Fenster sich am
/// 2026-12-17 zweimal verabschiedet hat (schwarz/weiss, kein Klick).
static LETZTES_LEBENSZEICHEN: AtomicU64 = AtomicU64::new(0);

#[tauri::command]
fn cs_heartbeat() {
    LETZTES_LEBENSZEICHEN.store(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        Ordering::Relaxed,
    );
}

/// Der ehrliche-Klopf-Teil: eine MessageBox ueber die System-DLL, damit der
/// Watchdog kein neues Crate braucht und auch dann noch sprechen kann, wenn
/// das Fenster selbst fort ist.
#[cfg(windows)]
mod klopfen {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, typ: u32) -> i32;
    }
    pub fn klopf(text: &str, unterschrift: &str) {
        let t: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let u: Vec<u16> = unterschrift.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            MessageBoxW(std::ptr::null_mut(), t.as_ptr(), u.as_ptr(), 0x40 | 0x10);
        }
    }
}

/// Der Watchdog-Thread: prueft alle fuenf Sekunden das Lebenszeichen und
/// klopft an, wenn es laenger als 25 Sekunden still ist - einmal je Episode,
/// damit nicht jede Sekunde ein Klopfer ans Fenster faellt.
fn starte_watchdog(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let mut gemeldet = false;
        let start = std::time::Instant::now();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            // Gnadenfrist beim Start: das Fenster darf zeit brauchen.
            if start.elapsed().as_secs() < 30 {
                continue;
            }
            // Kein Fenster mehr: es gibt nichts anzuklopfen, Thread darf raus.
            if app.get_webview_window("main").is_none() {
                break;
            }
            let jetzt = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let alt = LETZTES_LEBENSZEICHEN.load(Ordering::Relaxed);
            let still = jetzt.saturating_sub(alt);
            if alt == 0 || still > 25 {
                if !gemeldet {
                    gemeldet = true;
                    #[cfg(windows)]
                    klopfen::klopf(
                        &format!(
                            "Das Fenster hat sich verabschiedet: der WebView2-Renderer ist fort (seit {still} Sekunden kein Lebenszeichen).\n\n\
                             Speichere, was ging, und starte die App neu - Regal und Regeln liegen unveraendert auf der Platte.\n\n\
                             The window is gone: the WebView2 renderer died. Save what you can and restart the app."
                        ),
                        "Captor Sonus - Watchdog",
                    );
                }
            } else {
                gemeldet = false;
            }
        }
    });
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            starte_watchdog(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![cs_heartbeat, download::laden, download::pruefen, download::oeffne_ordner, ordner::gespeicherter_ordner, ordner::speichere_ordner, ordner::gespeicherte_sortierpfade, ordner::speichere_sortierpfade, ordner::waehle_ordner, sortier::status, sortier::merker, sortier::karte_anlegen, sortier::editor_laden, sortier::editor_speichern, sortier::einstellungen, sortier::vorschau, sortier::einsortieren, sortier::rueckgaengig, spotify::spotify_loesen, spotify::spotify_laden, pruef_platte::pruefe_platte, werkzeuge::werkzeuge_status, werkzeuge::werkzeuge_aktualisieren, cover::cover_nachuesten])
        .run(tauri::generate_context!())
        .expect("Captor Sonus liess sich nicht starten");
}

