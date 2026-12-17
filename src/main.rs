// Captor Sonus - ein Fenster, vier Bereiche: YT-Download, Spotify,
// Sortieren und die Werkzeuge-Stand-Anzeige mit Update-Knopf.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod download;
mod ordner;
mod pruef_platte;
mod sortier;
mod spotify;
mod werkzeuge;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![download::laden, download::pruefen, download::oeffne_ordner, ordner::gespeicherter_ordner, ordner::speichere_ordner, ordner::gespeicherte_sortierpfade, ordner::speichere_sortierpfade, ordner::waehle_ordner, sortier::status, sortier::merker, sortier::karte_anlegen, sortier::editor_laden, sortier::editor_speichern, sortier::einstellungen, sortier::vorschau, sortier::einsortieren, sortier::rueckgaengig, spotify::spotify_loesen, spotify::spotify_laden, pruef_platte::pruefe_platte, werkzeuge::werkzeuge_status, werkzeuge::werkzeuge_aktualisieren])
        .run(tauri::generate_context!())
        .expect("Captor Sonus liess sich nicht starten");
}

