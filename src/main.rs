// Captor Sonus - ein Fenster, zwei Bereiche (Download und Sortieren).
// Phase 1: nur das Geruest mit dem Auris-Look; die Funktion kommt in Phase 2/3.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod download;
mod ordner;
mod pruef_platte;
mod sortier;
mod spotify;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![download::laden, download::pruefen, ordner::gespeicherter_ordner, ordner::speichere_ordner, ordner::gespeicherte_sortierpfade, ordner::speichere_sortierpfade, ordner::waehle_ordner, sortier::status, sortier::merker, sortier::einstellungen, sortier::vorschau, sortier::einsortieren, sortier::rueckgaengig, spotify::spotify_loesen, spotify::spotify_laden, pruef_platte::pruefe_platte])
        .run(tauri::generate_context!())
        .expect("Captor Sonus liess sich nicht starten");
}

