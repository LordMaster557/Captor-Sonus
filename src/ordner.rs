// Captor Sonus: Zielordner merken und auswaehlen.
// Gespeichert wird neben der App (portabel), damit nichts fest eingebaut ist
// und der Ordner beim naechsten Start trotzdem vorausgefuellt wird.

use std::path::PathBuf;

fn datei() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.join("captor-sonus.ini")))
        .unwrap_or_else(|| PathBuf::from("captor-sonus.ini"))
}

// Die ini bleibt key=value-Zeilen. Beim Schreiben werden vorhandene Schluessel
// erhalten (sonst radierete speichere_ordner die Merk-Notizen von Stapel/Regal).
fn werte_lesen() -> Vec<(String, String)> {
    std::fs::read_to_string(datei())
        .ok()
        .map(|t| {
            t.lines()
                .filter_map(|z| z.split_once('='))
                .map(|(k, v)| (k.trim().to_string(), v.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

fn werte_schreiben(aenderungen: &[(&str, String)]) {
    let mut zeilen = werte_lesen();
    for (schluessel, wert) in aenderungen {
        match zeilen.iter_mut().find(|(k, _)| k == schluessel) {
            Some(e) => e.1 = wert.clone(),
            None => zeilen.push((schluessel.to_string(), wert.clone())),
        }
    }
    let text: String = zeilen.iter().map(|(k, v)| format!("{}={}\n", k, v)).collect();
    let _ = std::fs::write(datei(), text);
}

fn wert(schluessel: &str) -> String {
    werte_lesen()
        .into_iter()
        .find(|(k, _)| k == schluessel)
        .map(|(_, v)| v)
        .unwrap_or_default()
}

#[tauri::command]
pub fn gespeicherter_ordner() -> String {
    wert("zielordner")
}

#[tauri::command]
pub fn speichere_ordner(ordner: String) {
    werte_schreiben(&[("zielordner", ordner.trim().to_string())]);
}

// Stapel und Regal werden genauso gemerkt wie der Download-Ordner: die
// Sortier-Maske war nach einem Neustart leer, und das fuehlte sich wie
// "nichts zum Einsortieren" an, obwohl der Stapel voll war.
#[derive(serde::Serialize)]
pub struct SortierPfade {
    pub stapel: String,
    pub regal: String,
}

#[tauri::command]
pub fn gespeicherte_sortierpfade() -> SortierPfade {
    SortierPfade {
        stapel: wert("stapel"),
        regal: wert("regal"),
    }
}

#[tauri::command]
pub fn speichere_sortierpfade(stapel: String, regal: String) {
    werte_schreiben(&[
        ("stapel", stapel.trim().to_string()),
        ("regal", regal.trim().to_string()),
    ]);
}

// Oeffnet den nativen Windows-Ordner-Dialog und gibt den gewaehlten Pfad zurueck.
#[tauri::command]
pub fn waehle_ordner() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Zielordner waehlen")
        .pick_folder()
        .map(|p| p.to_string_lossy().into_owned())
}
