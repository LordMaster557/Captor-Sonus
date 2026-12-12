// Captor Sonus - Platten-Check: die in der Spotify-Sektion aufloesbare
// Trackliste gegen die Tondateien, die im Ordner wirklich liegen. Die Tags
// kommen aus ffprobe (gleicher Leser wie im Sortier-Bereich), die Dateien
// werden nach Spurnummer geordnet und Position fuer Position mit der
// Trackliste verglichen. Die Meldungen sind vorerst deutsch - der Schluessel-
// Schritt folgt wie bei allen uebrigen Rust-Meldungen.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::sortier::{lese_tags, Tags};
use crate::spotify::SpotifyTitel;

/// Ergebnis des Checks: Zahlen fuer die Zaehlerzeile, Abweichungen als Text.
#[derive(Serialize)]
pub struct PruefBericht {
    /// Titel, die verglichen wurden (Anzahl der Ankreuzungen).
    pub alle: u32,
    /// Tondateien, die im Ordner gefunden wurden.
    pub gefunden: u32,
    /// Positionen, an denen Titel und Datei uebereinstimmen.
    pub gut: u32,
    /// Abweichungen und Luecken als Klartext.
    pub probleme: Vec<String>,
}

const AUDIO_ENDUNGEN: [&str; 7] = ["m4a", "mp3", "flac", "ogg", "opus", "wav", "aac"];

/// Fuer den Vergleich: klein, abgeschnitten, Leerzeichen zusammengefasst -
/// sonst muessten die Tags buchstabengetreu wie bei Spotify passen.
fn normalisiert(text: &str) -> String {
    text.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Vergleicht die erwarteten Titel mit den gefundenen Dateien (Titel,
/// Spurnummer, Pfad). Liefert die Anzahl passender Positionen plus Liste
/// der Abweichungen: falsch benannt, ohne Titel-Tag, fehlt oder zusaetzlich.
pub fn vergleiche(erwartet: &[String], gefunden: &[(String, u32, String)]) -> (u32, Vec<String>) {
    let mut gut = 0;
    let mut probleme = Vec::new();
    for (i, erwartet) in erwartet.iter().enumerate() {
        match gefunden.get(i) {
            None => probleme.push(format!("Fehlt auf der Platte: Spur {} '{}'.", i + 1, erwartet)),
            Some((titel, _spur, pfad)) => {
                if normalisiert(titel) == normalisiert(erwartet) {
                    gut += 1;
                } else if titel.trim().is_empty() {
                    probleme.push(format!("Spur {}: keine Titel-Tag in Datei {}.", i + 1, pfad));
                } else {
                    probleme.push(format!(
                        "Spur {}: erwartet '{}', gefunden '{}' ({}).",
                        i + 1, erwartet, titel, pfad
                    ));
                }
            }
        }
    }
    for (titel, _spur, pfad) in gefunden.get(erwartet.len()..).unwrap_or(&[]) {
        let name = if titel.trim().is_empty() {
            Path::new(pfad)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        } else {
            titel.clone()
        };
        probleme.push(format!("Zusaetzlich auf der Platte: '{}' ({}).", name, pfad));
    }
    (gut, probleme)
}

/// Alle Tondateien unterhalb des Ordners, rekursiv gesammelt.
fn sammle_audio(ordner: &Path) -> Vec<PathBuf> {
    let mut dateien: Vec<PathBuf> = Vec::new();
    let mut stapel = vec![ordner.to_path_buf()];
    while let Some(ordner) = stapel.pop() {
        if let Ok(eintraege) = std::fs::read_dir(&ordner) {
            for eintrag in eintraege.flatten() {
                let pfad = eintrag.path();
                if pfad.is_dir() {
                    stapel.push(pfad);
                } else if let Some(endung) = pfad.extension().and_then(|e| e.to_str()) {
                    if AUDIO_ENDUNGEN.contains(&endung.to_lowercase().as_str()) {
                        dateien.push(pfad);
                    }
                }
            }
        }
    }
    dateien
}

/// Der Befehl hinter dem Knopf "Platte pruefen": liest die Tags aller
/// Tondateien im Ordner und vergleicht sie mit der angrenzerten Liste.
#[tauri::command]
pub fn pruefe_platte(
    ordner: String,
    erwartet: Vec<SpotifyTitel>,
) -> Result<PruefBericht, String> {
    let ordner_pfad = Path::new(&ordner);
    if !ordner_pfad.is_dir() {
        return Err(format!("Ordner nicht gefunden: {ordner}"));
    }
    if crate::download::finde_werkzeug("ffprobe.exe").is_none() {
        return Err("ffprobe nicht gefunden - der Check braucht es.".into());
    }
    let mut gelesen: Vec<(String, u32, String)> = Vec::new();
    for pfad in sammle_audio(ordner_pfad) {
        let tags = lese_tags(&pfad).unwrap_or(Tags {
            kuenstler: String::new(),
            album: String::new(),
            titel: String::new(),
            spur: 0,
        });
        gelesen.push((
            tags.titel,
            tags.spur,
            pfad.to_string_lossy().to_string(),
        ));
    }
    // Spurnummern zuerst, Dateien ohne Nummer ans Ende (nach Pfad).
    gelesen.sort_by(|a, b| {
        let sa = if a.1 == 0 { u32::MAX } else { a.1 };
        let sb = if b.1 == 0 { u32::MAX } else { b.1 };
        sa.cmp(&sb).then_with(|| a.2.cmp(&b.2))
    });
    let erwartet_namen: Vec<String> = erwartet.iter().map(|t| t.titel.clone()).collect();
    let (gut, probleme) = vergleiche(&erwartet_namen, &gelesen);
    Ok(PruefBericht {
        alle: erwartet.len() as u32,
        gefunden: gelesen.len() as u32,
        gut,
        probleme,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vergleichen_zaehlt_positionen_und_nennt_abweichungen() {
        let erwartet = vec!["Erster Titel".to_string(), "Zweiter Titel".to_string()];
        let gefunden = vec![
            ("erster titel".to_string(), 1, "a.m4a".to_string()),
            ("Anderer Titel".to_string(), 2, "b.m4a".to_string()),
            ("Dritter".to_string(), 3, "c.m4a".to_string()),
        ];
        let (gut, probleme) = vergleiche(&erwartet, &gefunden);
        assert_eq!(gut, 1);
        assert_eq!(probleme.len(), 2); // falscher Titel auf Spur 2 + zusaetzlich
    }

    #[test]
    fn fehlen_wird_genannt() {
        let erwartet = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        let gefunden = vec![("a".to_string(), 1, "x.m4a".to_string())];
        let (gut, probleme) = vergleiche(&erwartet, &gefunden);
        assert_eq!(gut, 1);
        assert_eq!(probleme.len(), 2); // B und C fehlen
    }

    #[test]
    fn normalisiert_toleriert_gross_klein_und_leerzeichen() {
        assert_eq!(normalisiert("  Er   Titel "), "er titel");
        assert_eq!(normalisiert("ER TITEL"), "er titel");
    }
}