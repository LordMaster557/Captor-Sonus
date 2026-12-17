// Captor Sonus - Cover-Nachuesten: alte Ordner bekommen ihr Plattencover
// nach, ohne dass etwas neu geladen wird. Die Tags der Datei sagen, wonach
// gesucht wird (Kuenstler + Album bzw. Titel), iTunes liefert das Cover
// ohne Schluessel aus der oeffentlichen Suche, ffmpeg brennt es als
// attached_pic ein. Wer schon ein Cover hat, bleibt in Ruhe - der Lauf ist
// deshalb gefahrlos wiederholbar (User-Wunsch nach dem Review 2026-12-17).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;
use tauri::Emitter;

use crate::download::{finde_werkzeug, verberge_fenster};
use crate::sortier::lese_tags;

/// Was der Lauf am Ende zaehlt: geprueft, eingelegt, hatte-schon-Cover und
/// die Namen dessen, was keine Adresse gefunden hat.
#[derive(Serialize, Clone)]
pub struct CoverBericht {
    pub geprueft: u32,
    pub eingelegt: u32,
    pub hatte_schon: u32,
    pub nicht_gefunden: Vec<String>,
}

/// Fuer den Album-Vergleich: klein, ohne Satzzeichen, Leerzeichen gefaltet.
/// Umlaute bleiben, wie sie stehen - iTunes und unsere Tags sprechen beide.
fn normalisiere(w: &str) -> String {
    w.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Prozent-Kodierung fuer die iTunes-Suche (wie im Genre-Chain: nur
/// Buchstaben, Zahlen und -_.~ bleiben, der Rest wird zu %XX).
fn kodiere(text: &str) -> String {
    let mut out = String::new();
    for b in text.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// Hat die Datei schon ein Cover (attached_pic)? Bei Fehlern gilt "nein" -
/// besser nachruesten als ueberspringen und nichts tun.
fn hat_cover(ffprobe: &Path, pfad: &Path) -> bool {
    let mut befehl = Command::new(ffprobe);
    verberge_fenster(&mut befehl);
    befehl.args([
        "-v",
        "error",
        "-show_entries",
        "stream=codec_type:stream_disposition=attached_pic",
        "-of",
        "csv",
        "-i",
    ]);
    befehl.arg(pfad);
    match befehl.output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).contains("video,1"),
        Err(_) => false,
    }
}

/// Die iTunes-Antwort durchsuchen: erst ein Album-Name, der zum Album-Tag
/// passt, sonst der erste Treffer. Die Adresse wird von 100x100 auf 600x600
/// gehoben, damit das Cover in den Playern scharf bleibt.
fn cover_aus_antwort(text: &str, album: &str) -> Option<String> {
    let json: serde_json::Value = serde_json::from_str(text).ok()?;
    let treffer = json.get("results")?.as_array()?;
    let album_norm = normalisiere(album);
    let mut erster = None;
    for t in treffer {
        let art = t.get("artworkUrl100")?.as_str()?;
        let name = t.get("collectionName").and_then(|v| v.as_str()).unwrap_or("");
        if album_norm.is_empty() || normalisiere(name).contains(&album_norm) {
            return Some(grossbild(art));
        }
        if erster.is_none() {
            erster = Some(grossbild(art));
        }
    }
    erster
}

fn grossbild(art: &str) -> String {
    art.replace("100x100", "600x600")
}

/// iTunes fragen: erst nach Kuenstler + Album, dann nach Kuenstler + Titel.
/// Ohne Schluessel, oeffentliche Suche - wie im Genre-Chain.
fn cover_url(kuenstler: &str, album: &str, titel: &str) -> Option<String> {
    let kuenstler = kuenstler.trim();
    for frag in [
        format!("{kuenstler} {}", album.trim()),
        format!("{kuenstler} {}", titel.trim()),
    ] {
        if frag.trim().chars().count() < 3 {
            continue;
        }
        let url = format!(
            "https://itunes.apple.com/search?term={}&entity=album&limit=10",
            kodiere(&frag)
        );
        if let Ok(antwort) = ureq::get(&url).call() {
            if let Ok(text) = antwort.into_string() {
                if let Some(url) = cover_aus_antwort(&text, album) {
                    return Some(url);
                }
            }
        }
    }
    None
}

/// Das Bild als Bytes holen; Scheitern zaehlt als "nicht gefunden".
fn hole_bild(url: &str) -> Result<Vec<u8>, String> {
    let antwort = ureq::get(url)
        .set("User-Agent", "CaptorSonus/0.1")
        .call()
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    antwort
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// Alle m4a-Dateien unter ordner einsammeln (rekursiv, Reihenfolge wie
/// read_dir liefert - fuer den Bericht egal, fuer den User gleich gueltig).
fn sammle(ordner: &Path, out: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(ordner) {
        Ok(e) => e,
        Err(_) => return,
    };
    for e in entries.flatten() {
        let pfad = e.path();
        if pfad.is_dir() {
            sammle(&pfad, out);
        } else if pfad
            .extension()
            .map(|x| x.eq_ignore_ascii_case("m4a"))
            .unwrap_or(false)
        {
            out.push(pfad);
        }
    }
}

/// Der Nachpflege-Lauf: Pruefung sofort (Ordner und Werkzeuge muessen da
/// sein), die eigentliche Arbeit - pro Datei pruefen, suchen, einbrennen -
/// laeuft im Hintergrund und meldet sich zeilenweise ueber cover-log; das
/// Urteil kommt am Ende als cover-fertig. Grund fuer den Thread: ein
/// synchroner Dauerlauf hungert die WebView2-Nachrichtenpumpe, der
/// Herzschlag wurde still und der Watchdog schlug an (User-Stoerfall
/// 2026-12-17 mit 132 Dateien).
#[tauri::command]
pub fn cover_nachuesten(app: tauri::AppHandle, ordner: String) -> Result<u32, String> {
    let ziel = PathBuf::from(ordner.trim());
    if !ziel.exists() {
        return Err(format!("Dieser Ordner existiert nicht: {}", ziel.display()));
    }
    let ffprobe = finde_werkzeug("ffprobe.exe").ok_or_else(|| {
        "ffprobe wurde nicht gefunden. Lege es in den tools-Ordner neben der App.".to_string()
    })?;
    let ffmpeg = finde_werkzeug("ffmpeg.exe").ok_or_else(|| {
        "ffmpeg wurde nicht gefunden. Lege es in den tools-Ordner neben der App.".to_string()
    })?;
    let mut dateien = Vec::new();
    sammle(&ziel, &mut dateien);
    let anzahl = dateien.len() as u32;
    std::thread::spawn(move || {
        let mut ber = CoverBericht {
            geprueft: 0,
            eingelegt: 0,
            hatte_schon: 0,
            nicht_gefunden: Vec::new(),
        };
        for d in &dateien {
            ber.geprueft += 1;
            let name = d
                .file_name()
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_else(|| "?".into());
            if hat_cover(&ffprobe, d) {
                ber.hatte_schon += 1;
                let _ = app.emit("cover-log", format!("· {name} (hatte schon eins)"));
                continue;
            }
            let tags = match lese_tags(d) {
                Some(t) => t,
                None => {
                    ber.nicht_gefunden.push(name.clone());
                    let _ = app.emit("cover-log", format!("! {name} (keine Tags gelesen)"));
                    continue;
                }
            };
            let Some(url) = cover_url(&tags.kuenstler, &tags.album, &tags.titel) else {
                ber.nicht_gefunden.push(name.clone());
                let _ = app.emit("cover-log", format!("! {name} (kein Cover gefunden)"));
                continue;
            };
            let Ok(bytes) = hole_bild(&url) else {
                ber.nicht_gefunden.push(name.clone());
                let _ = app.emit("cover-log", format!("! {name} (Bild nicht ladbar)"));
                continue;
            };
            let art_pfad = std::env::temp_dir().join(format!("cs-cover-{}.img", std::process::id()));
            if std::fs::write(&art_pfad, &bytes).is_err() {
                ber.nicht_gefunden.push(name.clone());
                let _ = app.emit("cover-log", format!("! {name} (Temp-Datei)"));
                continue;
            }
            // Einbrennen wie beim Download: zweiter Input, attached_pic, -c
            // copy (kein Re-Encode). Schiegt das Einbrennen, zaehlt die Datei
            // als nicht gefunden - die Originaldatei bleibt unangetastet.
            let tmp = d.with_extension("cover.m4a");
            let mut befehl = Command::new(&ffmpeg);
            verberge_fenster(&mut befehl);
            befehl
                .args(["-y", "-loglevel", "error", "-nostdin", "-i"])
                .arg(d)
                .arg("-i")
                .arg(&art_pfad)
                .args(["-map", "0:a", "-map", "1", "-c", "copy", "-disposition:v", "attached_pic"])
                .arg(&tmp);
            let gelang = befehl.output().map(|o| o.status.success()).unwrap_or(false);
            let _ = std::fs::remove_file(&art_pfad);
            if gelang {
                let _ = std::fs::remove_file(d);
                if std::fs::rename(&tmp, d).is_ok() {
                    ber.eingelegt += 1;
                    let _ = app.emit("cover-log", format!("✓ {name}"));
                    continue;
                }
            }
            let _ = std::fs::remove_file(&tmp);
            ber.nicht_gefunden.push(format!("{name} (einbrennen fehlgeschlagen)"));
            let _ = app.emit("cover-log", format!("! {name} (Einbrennen fehlgeschlagen)"));
        }
        let _ = app.emit("cover-fertig", ber);
    });
    Ok(anzahl)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalisiert_fuer_den_albumvergleich() {
        assert_eq!(normalisiere("In tiefem Fall"), normalisiere("IN TIEFEM  FALL"));
        assert_eq!(normalisiere("L'âme Immortelle"), normalisiere("Lâme Immortelle"));
        assert_ne!(normalisiere("Ungelebte Leben"), normalisiere("In tiefem Fall"));
    }

    #[test]
    fn grossbild_hobert_die_adresse_auf() {
        assert_eq!(
            grossbild("https://is5-ssl.mzstatic.com/image/thumb/Ab12/100x100bb.jpg"),
            "https://is5-ssl.mzstatic.com/image/thumb/Ab12/600x600bb.jpg"
        );
    }
}