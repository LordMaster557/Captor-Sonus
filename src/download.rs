// Captor Sonus - Phase 2 (erster Schliff): der echte Download.
// Ein Kommando, das yt-dlp als Unterprozess startet und den Fortschritt
// als Ereignisse ("download-log", "download-fertig") ans Fenster gibt.
// Die Motoren yt-dlp und ffmpeg bleiben Werkzeug-Dateien daneben; die App
// bleibt der Dirigent, nicht der Motor.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tauri::Emitter;

// Verbirgt das Konsolen-Fenster, damit beim Start von yt-dlp/ffmpeg/ffprobe
// kein schwarzes CMD aufpoppt. Unter Windows ueber CREATE_NO_WINDOW.
#[cfg(windows)]
pub(crate) fn verberge_fenster(befehl: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    befehl.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub(crate) fn verberge_fenster(_befehl: &mut Command) {}

// Sucht yt-dlp zuerst neben der App (tools\) und zuletzt im PATH - so bleibt
// die App portabel und "out of the Box", ohne personalisierte Pfade im Code.
pub(crate) fn finde_werkzeug(name: &str) -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let neben = dir.join("tools").join(name);
            if neben.exists() {
                return Some(neben);
            }
        }
    }
    for teil in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
        let kandidat = teil.join(name);
        if kandidat.exists() {
            return Some(kandidat);
        }
    }
    None
}

pub(crate) fn werkzeug_ordner(yt: &Path) -> PathBuf {
    yt.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
}

// Wandelt die Eingabe in ein yt-dlp-Ziel um: Links bleiben wie sie sind,
// reine Suchbegriffe werden zu einer YouTube-Music-Suche. So funktionieren
// auch verfallene Chart-Links (OLAK5uy...) nicht mehr als Stolperstein -
// der Nutzer kann einfach den Album-/Kuenstler-Namen eintippen.
fn ist_such_eingabe(eingabe: &str) -> bool {
    !eingabe.trim().contains("://")
}

fn ziel_aus_eingabe(eingabe: &str) -> String {
    let e = eingabe.trim();
    if ist_such_eingabe(eingabe) {
        // 50 statt 15 anfragen: YouTube liefert die Suchantwort je Anfrage
        // unterschiedlich gross aus (manchmal kurz, manchmal mit Mix-Ausspie-
        // lung). Die Zahl in "ytsearchN:" begrenzt NICHTS wirklich (gemessen),
        // sie fordert nur eine groessere Seite an; richtig gekappt wird per
        // --playlist-end bzw. ueber die Ankreuz-Auswahl im Fenster.
        format!("ytsearch100:{e}")
    } else {
        e.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_bleibt_link() {
        assert_eq!(
            ziel_aus_eingabe("https://music.youtube.com/playlist?list=OLAK5uy_x"),
            "https://music.youtube.com/playlist?list=OLAK5uy_x"
        );
    }

    #[test]
    fn begriff_wird_zu_suche() {
        assert_eq!(
            ziel_aus_eingabe("Daft Punk - Random Access Memories"),
            "ytsearch100:Daft Punk - Random Access Memories"
        );
    }

    #[test]
    fn such_vs_link() {
        assert!(ist_such_eingabe("LiSA"));
        assert!(!ist_such_eingabe("https://music.youtube.com/playlist?list=X"));
    }
}

// Die Ton-Qualitaet wird auf yt-dlp-Argumente uebersetzt.
fn qualitaet_argumente(q: &str) -> Vec<String> {
    match q {
        "mp3-320" => vec!["--audio-format".into(), "mp3".into(), "--audio-quality".into(), "0".into()],
        "mp3-192" => vec!["--audio-format".into(), "mp3".into(), "--audio-quality".into(), "192".into()],
        // Standard: bestes m4a/aac, wie die bisherige Bibliothek.
        _ => vec!["--audio-format".into(), "m4a".into(), "--audio-quality".into(), "0".into()],
    }
}

// Ein Kandidat aus der Pruefen-Vorschau: Titel plus Link, damit das Fenster
// eine Ankreuz-Liste bauen kann und nur Geladenes laeuft, was gewaehlt wurde.
#[derive(serde::Serialize, Clone)]
pub struct Kandidat {
    pub titel: String,
    pub url: String,
}

// Zustand fuer einen Tailer-Lauf: Dubletten-Speicher, Zaehler, Limit und
// (bei Pruefen) die Kandidaten-Liste fuer die Ankreuz-Auswahl im Fenster.
// Liest eine Temp-Datei als Text. yt-dlp schreibt bei umgeleitetem stdout
// unter Windows im Legacy-Encoding cp1252 (gemessen ignoriert die exe sowohl
// PYTHONIOENCODING als auch PYTHONUTF8), und read_to_string wuerde ab dem
// ersten defekten Byte die GANZE Datei ablehnen (die Liste blieb bei 5 Titeln
// haengen). Deshalb: erst echtes utf-8 versuchen, sonst selbst cp1252
// dekodieren - Umlaute und Sonderzeichen bleiben so wirklich erhalten.
fn decodiere_cp1252(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| match b {
            0x80 => '\u{20AC}',
            0x82 => '\u{201A}',
            0x83 => '\u{0192}',
            0x84 => '\u{201E}',
            0x85 => '\u{2026}',
            0x86 => '\u{2020}',
            0x87 => '\u{2021}',
            0x88 => '\u{02C6}',
            0x89 => '\u{2030}',
            0x8A => '\u{0160}',
            0x8B => '\u{2039}',
            0x8C => '\u{0152}',
            0x8E => '\u{017D}',
            0x91 => '\u{2018}',
            0x92 => '\u{2019}',
            0x93 => '\u{201C}',
            0x94 => '\u{201D}',
            0x95 => '\u{2022}',
            0x96 => '\u{2013}',
            0x97 => '\u{2014}',
            0x98 => '\u{02DC}',
            0x99 => '\u{2122}',
            0x9A => '\u{0161}',
            0x9B => '\u{203A}',
            0x9C => '\u{0153}',
            0x9E => '\u{017E}',
            0x9F => '\u{0178}',
            // Ab 0xA0 ist cp1252 deckungsgleich mit Latin-1; fuer die seltenen
            // Luecken (0x81, 0x8D, 0x8F) und alles unter 0x80 gilt dieselbe Regel.
            _ => char::from(b),
        })
        .collect()
}

pub(crate) fn lies_text_lossy(pfad: &std::path::Path) -> String {
    let bytes = match std::fs::read(pfad) {
        Ok(b) => b,
        Err(_) => return String::new(),
    };
    match std::str::from_utf8(&bytes) {
        Ok(text) => text.to_string(),
        Err(_) => decodiere_cp1252(&bytes),
    }
}

struct TailZustand {

    gesehen: std::collections::HashSet<String>,
    zaehler: usize,
    limit: usize,
    limit_erreicht: bool,
    download_limit_gemeldet: bool,
    kandidaten: Vec<Kandidat>,
    // true beim Pruefen: dort werden Raute-Titel gleich im Vorfeld weggeworfen.
    pruefung: bool,
}

impl TailZustand {
    // Eine Zeile aus der Ausgabe-Datei verarbeiten: Dubletten raus, Limit
    // pruefen; bei Pruefen Titel und Link trennen und nur den Titel zeigen.
    fn zeile(&mut self, app: &tauri::AppHandle, roh: &str) {
        let z = roh.trim().to_string();
        if z.contains("Maximum number of downloads reached") {
            self.download_limit_gemeldet = true;
        }
        if z.is_empty() || !self.gesehen.insert(z.clone()) {
            return;
        }
        if self.limit > 0 && self.zaehler >= self.limit {
            self.limit_erreicht = true;
            return;
        }
        let (titel, url) = match z.split_once('\t') {
            Some((t, u)) => (t.trim().to_string(), u.trim().to_string()),
            None => (z.clone(), String::new()),
        };
        // Muel gleich im Vorfeld wegschmeissen (User-Wuensche 2026-12-12):
        // Raute-Titel (#-Shorts und -Clips) und Titel, die selbst Links
        // enthalten - Spread-Kanaele titeln ihre Videos manchmal mit einer
        // watch-URL, das waere kein echtes Suchergebnis. Getestet wird nur
        // der Titel-Teil, nicht die Rohtzeile: hinten steht per Template
        // immer die URL. Beim Pruefen also weder Log noch Ankreuz-Liste;
        // beim Download (pruefung false) stehen hier keine Titel.
        if self.pruefung
            && (titel.contains('#') || titel.contains("http") || titel.contains("www."))
        {
            return;
        }
        self.zaehler += 1;
        let _ = app.emit("download-log", titel.clone());
        if !url.is_empty() {
            self.kandidaten.push(Kandidat { titel, url });
        }
    }
}

// yt-dlp schreibt seine Ausgabe in eine Temp-Datei; ein Tailer-Thread liest die
// Datei im Takt und sendet neue Zeilen an die App. Grund: Eine live gelesene
// stdout-Röhre liess yt-dlp unter Windows nach wenigen Zeilen mit
// "OSError: [Errno 22] Invalid argument" sterben (Exit-Code 120) - in eine Datei
// geschrieben ueberlebt der Lauf sauber (gemessen: 15/15 Titel, Exit 0).
// limit = 0: kein Limit (Download). limit > 0: nach limit Titeln das Kind
// abschiessen und beenden (Pruefen-Vorschau). pruefung = Wortwahl der Meldung.
fn starte_ausgabe_tailer(
    app: tauri::AppHandle,
    mut kind: std::process::Child,
    pfad: std::path::PathBuf,
    stderr_pfad: std::path::PathBuf,
    limit: usize,
    pruefung: bool,
) {
    std::thread::spawn(move || {
        let mut zustand = TailZustand {
            gesehen: std::collections::HashSet::new(),
            zaehler: 0,
            limit,
            limit_erreicht: false,
            // true, sobald yt-dlp selbst meldet, dass --max-downloads gestoppt
            // hat: dann ist ein Exit-Code ungleich 0 der gewuenschte Schluss.
            download_limit_gemeldet: false,
            kandidaten: Vec::new(),
            pruefung,
        };

        loop {
            let inhalt = lies_text_lossy(&pfad);
            for zeile in inhalt.lines() {
                zustand.zeile(&app, zeile);
                if zustand.limit_erreicht {
                    break;
                }
            }
            if zustand.limit_erreicht {
                break;
            }
            match kind.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(300)),
                Err(_) => break,
            }
        }

        let status = if zustand.limit_erreicht {
            let _ = kind.kill();
            kind.wait().ok()
        } else {
            match kind.wait() {
                Ok(s) => {
                    // letzte Zeilen nachliefern, die zwischen dem letzten Takt-
                    // Lesen und dem Ende des Kindes geschrieben wurden
                    let inhalt = lies_text_lossy(&pfad);
                    for zeile in inhalt.lines() {
                        zustand.zeile(&app, zeile);
                        if zustand.limit_erreicht {
                            break;
                        }
                    }
                    Some(s)
                }
                Err(_) => None,
            }
        };

        // stderr mitzaehlen: mit --ignore-errors endet yt-dlp mit Code 1, wenn
        // Einzel-Eintraege scheitern (Premium-only, Regionsperre, geloescht) -
        // die Arbeit ist dann aber durch: "fertig mit Nachweis", kein Absturz.
        let inhalt = lies_text_lossy(&stderr_pfad);
        let fehler = inhalt.lines().filter(|z| z.starts_with("ERROR")).count();
        let _ = std::fs::remove_file(&stderr_pfad);

        let meldung = if zustand.limit_erreicht {
            format!("Prüfung beendet ({} Titel).", zustand.zaehler)
        } else {
            match status {
                None => "yt-dlp liess sich nicht zu Ende bringen.".to_string(),
                Some(s) if s.success() || zustand.download_limit_gemeldet => {
                    if zustand.download_limit_gemeldet && !s.success() {
                        "Fertig. (--max-downloads hat am Limit gestoppt, wie gewuenscht.)".to_string()
                    } else if pruefung {
                        "Prüfung beendet.".to_string()
                    } else {
                        "Fertig.".to_string()
                    }
                }
                Some(_) if fehler > 0 => {
                    let was = if fehler == 1 {
                        "Ein Titel wurde".to_string()
                    } else {
                        format!("{fehler} Titel wurden")
                    };
                    if pruefung {
                        format!("Prüfung beendet. ({was} von YouTube abgelehnt und übersprungen.)")
                    } else {
                        format!("Fertig. ({was} von YouTube abgelehnt und übersprungen.)")
                    }
                }
                Some(s) => format!("yt-dlp endete mit Code {}.", s.code().unwrap_or(-1)),
            }
        };
        let _ = app.emit("download-fertig", meldung);
        if pruefung {
            // Die komplette Auswahlliste (Titel + Link) ans Fenster geben.
            let _ = app.emit("pruefen-ergebnis", zustand.kandidaten);
        }
        // Die stdout-Datei bleibt liegen (beim naechsten Lauf wird sie ueber-
        // schrieben): bei merkwuerdigen kurzen Listen kann man dort nachlesen,
        // was yt-dlp wirklich geschrieben hat. Nur die stderr-Datei faellt weg.
    });
}

// "In Explorer oeffnen": der Ordner eines Bereichs in Windows Explorer
// oeffnen. Geprueft wird nur die Existenz - was Explorer danach macht, ist
// seinerseits Sache. Ein leer oder ungueltiger Pfad ist ein freundlicher
// Fehler, kein Absturz.
#[tauri::command]
pub fn oeffne_ordner(pfad: String) -> Result<(), String> {
    let p = PathBuf::from(pfad.trim());
    if p.as_os_str().is_empty() || !p.exists() {
        return Err("Der Ordner existiert nicht (oder wurde noch nicht gewaehlt).".into());
    }
    Command::new("explorer.exe")
        .arg(&p)
        .spawn()
        .map_err(|e| format!("Explorer liess sich nicht starten: {e}"))?;
    Ok(())
}

// Adressen als yt-dlp-Argumente: alles, was mit "-" beginnt, deutet yt-dlp
// als Option (--exec eingeschlossen, Sicherheits-Check 2026-12-13). Eine
// solche Zeichenkette wird als Adresse abgelehnt, damit fremder Text nie
// als Programm-Option in den Aufruf wandert. Steuerzeichen taugen ebenfalls
// nicht als Adresse und koennen die Zeilenparser von yt-dlp stoeren.
fn pruefe_adresse(eingabe: &str) -> Result<(), String> {
    if eingabe.starts_with('-') {
        return Err(
            "Eine Adresse darf nicht mit '-' beginnen - das wuerde yt-dlp als Option deuten."
                .into(),
        );
    }
    if eingabe.chars().any(char::is_control) {
        return Err("Eine Adresse darf keine Steuerzeichen enthalten.".into());
    }
    Ok(())
}

#[tauri::command]
pub fn laden(
    app: tauri::AppHandle,
    url: String,
    ordner: String,
    qualitaet: String,
    auswahl: Option<Vec<String>>,
) -> Result<String, String> {
    // Aus der Pruefen-Auswahlliste: nur diese Links laden (die Auswahl
    // schlaegt das Eingabefeld). Leer = wie bisher: das Feld als Ziel nehmen.
    let urls: Vec<String> = auswahl
        .unwrap_or_default()
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .collect();
    if url.trim().is_empty() && urls.is_empty() {
        return Err("Bitte eine Adresse (Link) oder einen Suchbegriff einfuegen.".into());
    }
    if ordner.trim().is_empty() {
        return Err("Bitte einen Zielordner angeben.".into());
    }
    // Jede Adresse, die spaeter als yt-dlp-Argument wandert, durch das Tor:
    // fuehrende Minus oder Steuerzeichen sind keine Adresse (siehe pruefe_adresse).
    for u in &urls {
        pruefe_adresse(u)?;
    }
    if !url.trim().is_empty() && !ist_such_eingabe(&url) {
        pruefe_adresse(&url)?;
    }
    let ziel = PathBuf::from(ordner.trim());
    if !ziel.exists() {
        return Err(format!("Dieser Ordner existiert nicht: {}", ziel.display()));
    }

    let yt = finde_werkzeug("yt-dlp.exe").ok_or_else(|| {
        "yt-dlp wurde nicht gefunden. Lege es in den tools-Ordner neben der App.".to_string()
    })?;
    let ordner_werkzeuge = werkzeug_ordner(&yt);
    // --ffmpeg-location zeigt auf den Ordner mit ffmpeg UND ffprobe: der
    // tatsächlich gefundene ffmpeg-Pfad, nicht blind der yt-dlp-Ordner -
    // sonst meldet yt-dlp "ffprobe and ffmpeg not found", wenn die Werkzeuge
    // ueber den PATH kommen (User-Test 2026-12-17).
    let ffmpeg_ordner = finde_werkzeug("ffmpeg.exe")
        .as_deref()
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| ordner_werkzeuge.clone());

    // Ausgabe in eine Temp-Datei statt in eine Röhre (siehe starte_ausgabe_tailer).
    let ausgabe_pfad = std::env::temp_dir().join("captor-sonus-laden-ausgabe.log");
    let ausgabe_datei = std::fs::File::create(&ausgabe_pfad)
        .map_err(|e| format!("Die Ausgabe-Datei liess sich nicht anlegen: {e}"))?;
    // stderr wird mitgezeichnet (nicht im Fenster gezeigt), damit am Ende
        // gezaehlt werden kann, wie viele Eintraege YouTube abgelehnt hat.
    let fehler_pfad = std::env::temp_dir().join("captor-sonus-laden-fehler.log");
    let fehler_datei = std::fs::File::create(&fehler_pfad)
        .map_err(|e| format!("Die Fehler-Datei ließ sich nicht anlegen: {e}"))?;

    // Dedupe und Fortsetzung: yt-dlp merkt jeden erfolgreich geladenen Titel in
    // dieser Datei und ueberspringt ihn in spaeteren Laeufen - abgebrochene
    // Laeufe holen damit nur noch den Rest nach. Die Datei liegt im Zielordner,
    // wandert mit ihm und kann jederzeit geloescht werden, um das Gedaechtnis
    // zurueckzusetzen. (Nicht im Pruefen-Modus: dort soll alles sichtbar sein.)
    let archiv_pfad = ziel.join("captor-sonus-archiv.txt");

    let mut befehl = Command::new(&yt);
    befehl
        .arg("--download-archive")
        .arg(&archiv_pfad)
        // Das Video-Thumbnail als Cover mit einbrennen (ffmpeg sitzt dabei):
        // der Player zeigt dann das echte Bild statt eines schwarzen Rahmens.
        .arg("--embed-thumbnail")
        // Einzel-Eintraege, die YouTube ablehnt (Premium-only, Regionsperre),
        // sollen den Lauf nicht abbrechen lassen: ueberspringen und weiter.
        .arg("--ignore-errors")
        .arg("-x")
        .arg("--embed-metadata")
        .args(qualitaet_argumente(&qualitaet))
        // Wie im Spotify-Bereich: der Ordner mit ffmpeg/ffprobe, nicht blind
        // der tools-Ordner neben yt-dlp (User-Test 2026-12-17).
        .arg("--ffmpeg-location")
        .arg(&ffmpeg_ordner)
        .arg("-o")
        .arg(ziel.join("%(title)s.%(ext)s"))
        .stdout(Stdio::from(ausgabe_datei))
        // stderr zeigt die App nie an, aber wird mitgezeichnet: die Fehler-
        // zaehlung am Laufende braucht es fuer die freundliche Endmeldung.
        // (Die fruehere Todesfalle war die stdout-Roehre: siehe Tailer.)
        .stderr(Stdio::from(fehler_datei));

    if urls.is_empty() {
        befehl.arg(ziel_aus_eingabe(&url));
        // WICHTIG bei Suchbegriffen: Die Zahl in "ytsearch100:" begrenzt yt-dlp in der
        // Praxis NICHT (gemessen: deutlich mehr Zeilen als angefragt).
        // --playlist-end kapppt die Trefferliste wirklich und stoppt das Nachladen
        // weiterer Suchseiten. Bei echten Links wird NICHT gekapppt, damit ganze
        // Album-Playlists vollstaendig laden.
        // Zusaetzlich --max-downloads: die harte Garantie fuer maximal 100 Dateien,
        // auch wenn yt-dlp verschachtelte Playlists oder Dubletten ausspuckt.
        // (Wer mehr oder anders will: erst Pruefen druecken und ankreuzen.)
        if ist_such_eingabe(&url) {
            befehl.arg("--playlist-end").arg("100");
            befehl.arg("--max-downloads").arg("100");
        }
    } else {
        // Auswahl-Modus: jede angekreuzte Adresse ist ein eigenes Ziel.
        // --max-downloads auf die Anzahl = harte Garantie fuer genau die Auswahl.
        for u in &urls {
            befehl.arg(u);
        }
        befehl.arg("--max-downloads").arg(urls.len().to_string());
    }

    verberge_fenster(&mut befehl);
    let kind = befehl.spawn().map_err(|e| format!("yt-dlp liess sich nicht starten: {e}"))?;

    //FORTSCHRITT als Tailer-Thread: liest die Ausgabe-Datei im Takt mit, damit
    // das Fenster frei bleibt (und yt-dlp nicht an einer Röhre stirbt).
    starte_ausgabe_tailer(app.clone(), kind, ausgabe_pfad, fehler_pfad, 0, false);

    if urls.is_empty() {
        Ok("Download gestartet.".into())
    } else {
        Ok(format!("Download gestartet ({} Titel aus der Auswahl).", urls.len()))
    }
}

// "Pruefen": laesst yt-dlp nur simulieren und listet die gefundenen Titel auf,
// ohne etwas zu laden. So sieht man vorab, ob ein Linkueberhaupt geht und was
// auf ihm liegt (bei Album-/Playlist-Links alle Tracks).
#[tauri::command]
pub fn pruefen(app: tauri::AppHandle, url: String) -> Result<String, String> {
    if url.trim().is_empty() {
        return Err("Bitte eine Adresse (Link) oder einen Suchbegriff einfuegen.".into());
    }
    // wie in laden(): Adressen durch das Tor, Suchbegriffe tragen das
    // ytsearch-Praefix mit sich und koennen deshalb nicht als Option starten.
    if !ist_such_eingabe(&url) {
        pruefe_adresse(&url)?;
    }
    let yt = finde_werkzeug("yt-dlp.exe").ok_or_else(|| {
        "yt-dlp wurde nicht gefunden. Lege es in den tools-Ordner neben der App.".to_string()
    })?;

    // Ausgabe in eine Temp-Datei statt in eine Röhre (siehe starte_ausgabe_tailer).
    let ausgabe_pfad = std::env::temp_dir().join("captor-sonus-pruefen-ausgabe.log");
    let ausgabe_datei = std::fs::File::create(&ausgabe_pfad)
        .map_err(|e| format!("Die Ausgabe-Datei liess sich nicht anlegen: {e}"))?;
    // stderr wird mitgezeichnet (nicht im Fenster gezeigt), damit am Ende
    // gezaehlt werden kann, wie viele Eintraege YouTube abgelehnt hat.
    let fehler_pfad = std::env::temp_dir().join("captor-sonus-pruefen-fehler.log");
    let fehler_datei = std::fs::File::create(&fehler_pfad)
        .map_err(|e| format!("Die Fehler-Datei ließ sich nicht anlegen: {e}"))?;

    let mut befehl = Command::new(&yt);
    befehl
        // Einzel-Eintraege, die YouTube ablehnt (Premium-only, Regionsperre),
        // sollen die ganze Liste nicht abbrechen lassen: ueberspringen, weiter.
        .arg("--ignore-errors")
        .arg("--simulate")
        .arg("--print")
        // Titel und Link, mit Tab getrennt: der Tailer zerlegt beides und gibt
        // dem Fenster so eine Ankreuz-Liste (Auswahl + Ausschluss-Begriffe).
        .arg("%(title)s\t%(webpage_url)s")
        .arg(ziel_aus_eingabe(&url))
        .stdout(Stdio::from(ausgabe_datei))
        // stderr zeigt die App nie an, aber wird mitgezeichnet: die Fehler-
        // zaehlung am Laufende braucht es fuer die freundliche Endmeldung.
        // (Die fruehere Todesfalle war die stdout-Roehre: siehe Tailer.)
        .stderr(Stdio::from(fehler_datei));

    // Wie in laden(), nur als Vorschau: bei Suchbegriffen bis zu 50 Kandidaten
    // listen (--playlist-end begrenzt die Trefferliste wirklich). Das Fenster
    // kreuzt an, was geladen wird - mehr Auswahl heisst mehr Kontrolle.
    if ist_such_eingabe(&url) {
        befehl.arg("--playlist-end").arg("100");
    }

    verberge_fenster(&mut befehl);
    let kind = befehl.spawn().map_err(|e| format!("yt-dlp liess sich nicht starten: {e}"))?;

    // Vorschau als Tailer-Thread: liest die Ausgabe-Datei im Takt mit und raeumt
    // Dubletten weg. Nur bei Suchbegriffen wird nach 50 Titeln abgeschnitten;
    // bei echten Links/Playlists wird alles gezeigt, damit ein grosses Album
    // nicht abgeschnitten wirkt.
    let vorschau_limit = if ist_such_eingabe(&url) { 100 } else { 0 };
    starte_ausgabe_tailer(app.clone(), kind, ausgabe_pfad, fehler_pfad, vorschau_limit, true);

    Ok("Prüfung gestartet.".into())
}
