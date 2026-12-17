// Captor Sonus - Spotify-Bereich: Spotify-Links als Eingabe (Phase 4).
//
// Metadaten (Kuenstler, Titel, Album, Laufzeit) kommen keyless von der
// Embed-Seite: das __NEXT_DATA__-JSON, das der Spotify-Embed-Player selbst
// liest. Der Ton kommt von YouTube: jeder Titel wird in eine Suche uebersetzt
// und der Treffer ueber die Laufzeit von Spotify abgeglichen, damit kein
// Live-Mitschnitt und kein Cover einschleicht (gleiche Idee wie spotDL v4,
// siehe FORTSCHRITT-Captor-Sonus).
//
// Bewusst KEIN Spotify-Client-Secret in der App: die Embed-Route braucht
// keinen Schluessel, und ein Secret in einer ausgelieferten App waere
// ohnehin herauszulesen (User-Wunsch/Recherche 2026-12-12).

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::Emitter;

use crate::download::{finde_werkzeug, lies_text_lossy, verberge_fenster, werkzeug_ordner};

/// Ein aufgeloester Spotify-Titel: was das Fenster ankreuzt und wovon der
/// Spaetere Download seine Tags bekommt.
#[derive(Serialize, Deserialize, Clone)]
pub struct SpotifyTitel {
    pub kuenstler: String,
    pub titel: String,
    pub album: String,
    /// Platz auf der Spotify-Listen-Seite (1-basiert); fuer die Reihenfolge
    /// im spaeteren Album-Ordner.
    pub spur: u32,
    pub dauer_sek: u64,
    pub spotify_url: String,
    /// Cover der Platte (og:image der Embed-Seite); None, wenn keins zu
    /// finden war. Der Download brennt es dem m4a als Cover-Art ein.
    #[serde(default)]
    pub artwork: Option<String>,
}

/// Was "Aufloesen" zurueckgibt: die Titel plus die Fehler je Link, damit ein
/// kaputter Link nicht den Rest verschluckt.
#[derive(Serialize)]
pub struct LoesErgebnis {
    pub titel: Vec<SpotifyTitel>,
    pub fehler: Vec<String>,
}

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";

/// Link -> (track|album|playlist, id). Verdraegt ?si=..., /intl-de/ und
/// /embed/; alles andere ist keiner dieser drei Adressen.
fn link_teile(link: &str) -> Option<(String, String)> {
    // Nur echte Spotify-Adressen: wer "spotify" nicht im Schoss traegt,
    // konnte kein Spotify-Link sein (Test-Wunsch: example.com/track/xx ->None).
    if !link.to_lowercase().contains("spotify") {
        return None;
    }
    let pfad = link.trim().split(['?', '#']).next().unwrap_or("");
    let teile: Vec<&str> = pfad.split('/').filter(|s| !s.is_empty()).collect();
    for (i, t) in teile.iter().enumerate() {
        if (*t == "track" || *t == "album" || *t == "playlist") && i + 1 < teile.len() {
            return Some((t.to_string(), teile[i + 1].to_string()));
        }
    }
    None
}

/// Das __NEXT_DATA__-JSON aus dem Embed-HTML (die Daten des Embed-Players).
fn next_data(html: &str) -> Option<serde_json::Value> {
    let marker = "__NEXT_DATA__\" type=\"application/json\">";
    let start = html.find(marker)? + marker.len();
    let ende = html[start..].find("</script>")? + start;
    serde_json::from_str(html[start..ende].trim()).ok()
}

/// Die Embed-Seite eines Tracks/Albums/Playlists holen und die Entity
// herausziehen - dort steht alles: Name, Interpret, Trackliste, Laufzeiten.
fn hole_entity(art: &str, id: &str) -> Result<(serde_json::Value, Option<String>), String> {
    let url = format!("https://open.spotify.com/embed/{art}/{id}");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .build();
    let antwort = agent
        .get(&url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Spotify liess sich nicht erreichen: {e}"))?;
    let mut html = String::new();
    antwort
        .into_reader()
        .read_to_string(&mut html)
        .map_err(|e| format!("Die Embed-Seite liess sich nicht lesen: {e}"))?;
    let root = next_data(&html)
        .ok_or_else(|| "Die Embed-Seite enthielt kein Daten-JSON.".to_string())?;
    let entity = root
        .pointer("/props/pageProps/state/data/entity")
        .cloned()
        .ok_or_else(|| "In den Daten war keine Entity (Track/Album/Playlist).".to_string())?;
    // Das Cover in drei Stufen: erst das og:image der Embed-Seite, dann die
    // Bildfelder der JSON-Entity, dann die erste rohe Bild-Adresse im HTML
    // (image-cdn-fa.spotifycdn.com bzw. i.scdn.co). Der User-Test vom
    // 2026-12-17 zeigte: die Embed-Seite traegt kein og:image mehr, das
    // Cover steht als <img> im Markup - ohne die Stufen bleibt das m4a
    // ohne Plattencover.
    let marker = "og:image\" content=\"";
    let aus_html = html.find(marker).and_then(|pos| {
        let rest = &html[pos + marker.len()..];
        let ende = rest.find('"')?;
        Some(rest[..ende].to_string())
    });
    let aus_json = entity
        .get("imageUrl")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            entity
                .get("image")
                .and_then(|v| v.as_array())
                .and_then(|a| a.first())
                .and_then(|v| {
                    v.get("url")
                        .and_then(|u| u.as_str())
                        .or_else(|| v.as_str())
                })
                .map(|s| s.to_string())
        });
    let cover = aus_html.or(aus_json).or_else(|| erstes_bild_in(&html));
    Ok((entity, cover))
}

/// Die erste rohe Bild-Adresse im HTML: Spotify haelt das Cover inzwischen
/// auf image-cdn-fa.spotifycdn.com (frueher i.scdn.co) - beide Marken werden
/// gesucht, die Adresse laeuft bis zum naechsten Anfuehrungszeichen.
fn erstes_bild_in(html: &str) -> Option<String> {
    for marke in ["https://image-cdn", "https://i.scdn.co"] {
        if let Some(pos) = html.find(marke) {
            let rest = &html[pos..];
            if let Some(ende) = rest.find('"') {
                let url = &rest[..ende];
                if url.len() > marke.len() + 8 {
                    return Some(url.to_string());
                }
            }
        }
    }
    None
}

/// Das Cover als Bytes: ein GET auf das Bild von image-cdn bzw. i.scdn.co.
/// Scheitern ist leise erlaubt - ein fehlendes Cover darf den Lauf nicht
/// kaputtmachen.
fn hole_bild(url: &str) -> Result<Vec<u8>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .build();
    let antwort = agent
        .get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Cover liess sich nicht laden: {e}"))?;
    let mut bytes = Vec::new();
    antwort
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Cover liess sich nicht lesen: {e}"))?;
    Ok(bytes)
}

fn feld(wert: Option<&serde_json::Value>) -> String {
    wert.and_then(|v| v.as_str()).unwrap_or("").trim().to_string()
}

/// Ein Eintrag aus dem JSON (Track oder Listen-Titel) -> SpotifyTitel.
/// Laufzeit kommt in Millisekunden, bei uns in Sekunden.
fn titel_aus_json(
    t: &serde_json::Value,
    album: String,
    url: String,
    spur: u32,
    artwork: Option<String>,
) -> SpotifyTitel {
    SpotifyTitel {
        kuenstler: feld(t.get("subtitle")),
        titel: feld(t.get("title")),
        album,
        spur,
        dauer_sek: t.get("duration").and_then(|v| v.as_u64()).unwrap_or(0) / 1000,
        spotify_url: url,
        artwork,
    }
}

/// Ein Spotify-Link -> alle seine Titel (Track: einer, Album/Playlist: Liste).
fn link_zu_titel(link: &str) -> Result<Vec<SpotifyTitel>, String> {
    let (art, id) = link_teile(link)
        .ok_or_else(|| "Das ist kein Spotify-Link (Track, Album oder Playlist).".to_string())?;
    let (entity, cover) = hole_entity(&art, &id)?;
    let album = feld(entity.get("name"));
    let mut aus = Vec::new();
    if art == "track" {
        aus.push(titel_aus_json(&entity, album.clone(), link.to_string(), 1, cover));
    } else {
        let liste = entity
            .get("trackList")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "Auf dieser Seite liegen keine Titel.".to_string())?;
        for (i, t) in liste.iter().enumerate() {
            aus.push(titel_aus_json(t, album.clone(), link.to_string(), (i + 1) as u32, cover.clone()));
        }
    }
    Ok(aus)
}

/// "Aufloesen": aus den Links (einer pro Zeile) die Titel-Liste bauen.
#[tauri::command]
pub fn spotify_loesen(links: String) -> Result<LoesErgebnis, String> {
    if links.trim().is_empty() {
        return Err("Bitte mindestens einen Spotify-Link einfuegen.".into());
    }
    let mut ergebnis = LoesErgebnis { titel: Vec::new(), fehler: Vec::new() };
    for link in links.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match link_zu_titel(link) {
            Ok(mut ts) => ergebnis.titel.append(&mut ts),
            Err(e) => ergebnis.fehler.push(format!("{link}: {e}")),
        }
    }
    if ergebnis.titel.is_empty() {
        return Err(if ergebnis.fehler.is_empty() {
            "In den Links steckte nichts Verwertbares.".into()
        } else {
            ergebnis.fehler.join("\n")
        });
    }
    Ok(ergebnis)
}

/// Dateinamens-fester "Kuenstler - Titel": Windows mag / \ : * ? " < > | nicht.
fn sicherer_name(kuenstler: &str, titel: &str) -> String {
    let roh = if kuenstler.trim().is_empty() {
        titel.to_string()
    } else {
        format!("{} - {}", kuenstler.trim(), titel.trim())
    };
    let sauber: String = roh
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || (c as u32) < 32 {
                '_'
            } else {
                c
            }
        })
        .collect();
    sauber.trim_end_matches(|c| c == '.' || c == ' ').to_string()
}

/// Ein YouTube-Kandidat aus der Simulation: Titel, Link, Laufzeit in Sekunden.
struct YtKandidat {
    titel: String,
    url: String,
    dauer: Option<u64>,
}

/// Rohe Print-Zeilen (Titel<TAB>URL<TAB>Dauer) in Kandidaten; Muel-Titel wie
/// im Download-Bereich (#-Shorts, Link-Titel) fliegen direkt raus.
fn kandi_aus_roh(roh: &str) -> Vec<YtKandidat> {
    roh.lines()
        .filter_map(|z| {
            let mut teile = z.split('\t');
            let titel = teile.next()?.trim().to_string();
            let url = teile.next()?.trim().to_string();
            let dauer = teile.next().and_then(|d| d.trim().parse::<u64>().ok());
            if titel.is_empty() || url.is_empty() {
                None
            } else {
                Some(YtKandidat { titel, url, dauer })
            }
        })
        .filter(|k| !k.titel.contains('#') && !k.titel.contains("http") && !k.titel.contains("www."))
        .collect()
}

/// Welcher Treffer klingt nach dem Spotify-Titel? Wer innerhalb der
/// Laufzeit-Toleranz liegt, gewinnt; sonst der erste Treffer (besser als
/// nichts - und im Log steht, was genommen wurde).
fn treffer_waehlen(kandi: &[YtKandidat], dauer: u64) -> Option<usize> {
    let tol = (dauer / 10).max(6);
    kandi
        .iter()
        .position(|k| k.dauer.map(|d| d.abs_diff(dauer) <= tol).unwrap_or(false))
        .or_else(|| (!kandi.is_empty()).then_some(0))
}

/// yt-dlp still in Temp-Dateien laufen lassen (gleiche Regeln wie der
/// Download-Bereich: keine Roehre - siehe dort - und kein Konsolenfenster).
/// Gibt den Pfad der Ausgabe-Datei zurueck, damit der Caller lesen kann.
fn yt_lauf(yt: &Path, args: &[&str], suffix: &str) -> Result<PathBuf, String> {
    let ausgabe_pfad = std::env::temp_dir().join(format!("captor-sonus-sp-{suffix}.log"));
    let fehler_pfad = std::env::temp_dir().join(format!("captor-sonus-sp-{suffix}-fehler.log"));
    let ausgabe_datei = std::fs::File::create(&ausgabe_pfad)
        .map_err(|e| format!("Die Ausgabe-Datei liess sich nicht anlegen: {e}"))?;
    let fehler_datei = std::fs::File::create(&fehler_pfad)
        .map_err(|e| format!("Die Fehler-Datei ließ sich nicht anlegen: {e}"))?;
    let mut befehl = Command::new(yt);
    befehl
        .args(args)
        .stdout(std::process::Stdio::from(ausgabe_datei))
        .stderr(std::process::Stdio::from(fehler_datei));
    verberge_fenster(&mut befehl);
    let status = befehl
        .spawn()
        .map_err(|e| format!("yt-dlp liess sich nicht starten: {e}"))?
        .wait()
        .map_err(|e| format!("yt-dlp liess sich nicht zu Ende bringen: {e}"))?;
    if !status.success() {
        let fehler = lies_text_lossy(&fehler_pfad);
        let _ = std::fs::remove_file(&fehler_pfad);
        let letzte = fehler
            .lines()
            .rev()
            .find(|z| !z.trim().is_empty())
            .unwrap_or("")
            .to_string();
        return Err(format!(
            "yt-dlp endete mit Code {}. {}",
            status.code().unwrap_or(-1),
            letzte
        ));
    }
    let _ = std::fs::remove_file(&fehler_pfad);
    Ok(ausgabe_pfad)
}

/// Simulierte YouTube-Suche: die Kandidaten (Titel, URL, Laufzeit) der
/// ersten fuenf Treffer, noch ohne Download.
fn yt_suche(yt: &Path, frage: &str) -> Result<Vec<YtKandidat>, String> {
    let print = "%(title)s\t%(webpage_url)s\t%(duration)s";
    let yt_frage = format!("ytsearch5:{frage}");
    let pfad = yt_lauf(
        yt,
        &[
            "--simulate",
            "--ignore-errors",
            "--playlist-end",
            "5",
            "--print",
            print,
            &yt_frage,
        ],
        "suche",
    )?;
    Ok(kandi_aus_roh(&lies_text_lossy(&pfad)))
}

/// Ein Titel durch: Suche bei YouTube, Laufzeit-Abgleich, Download als
/// "Kuenstler - Titel.m4a", danach die Spotify-Tags drueberstempeln.
fn lade_einzeln(
    yt: &Path,
    werkzeuge: &Path,
    ffmpeg: Option<&Path>,
    ziel: &Path,
    t: &SpotifyTitel,
) -> Result<String, String> {
    // 1) Suche - nur simuliert, noch wird nichts geladen.
    let mut kandi = yt_suche(yt, &format!("{} {}", t.kuenstler, t.titel))?;
    // Zweiter Anlauf mit nur dem Titel: bei japanischen Kuenstler-Namen
    // findet die Kombination oft nichts, der Titel allein schon.
    if kandi.is_empty() && !t.titel.trim().is_empty() {
        if let Ok(mehr) = yt_suche(yt, t.titel.trim()) {
            if !mehr.is_empty() {
                kandi = mehr;
            }
        }
    }
    let idx = treffer_waehlen(&kandi, t.dauer_sek).ok_or_else(|| {
        "YouTube kannte diesen Titel nicht (keiner der Treffer passte)".to_string()
    })?;
    let treffer = &kandi[idx];

    // 2) Download als "Kuenstler - Titel.m4a" (Vorhandenes bleibt in Ruhe).
    let name = sicherer_name(&t.kuenstler, &t.titel);
    let endpfad = ziel.join(format!("{name}.m4a"));
    if endpfad.exists() {
        return Ok(format!("{name} lag schon da - übersprungen."));
    }
    let output_vorlage = ziel.join(format!("{name}.%(ext)s")).to_string_lossy().into_owned();
    // --ffmpeg-location muss auf den Ordner mit ffmpeg UND ffprobe zeigen -
    // nicht zwingend auf den tools-Ordner neben yt-dlp: kommen die Werkzeuge
    // ueber den PATH, meldete yt-dlp sonst "ffprobe and ffmpeg not found"
    // (User-Test 2026-12-17). Also: der gefundene ffmpeg-Pfad, notfalls der
    // tools-Ordner als Rueckfall.
    let ffmpeg_ordner = ffmpeg
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| werkzeuge.to_path_buf());
    let werkzeug_text = ffmpeg_ordner.to_string_lossy().into_owned();
    let download_args: Vec<&str> = vec![
        "-x",
        "--embed-metadata",
        "--audio-format",
        "m4a",
        "--audio-quality",
        "0",
        "--ffmpeg-location",
        &werkzeug_text,
        "-o",
        &output_vorlage,
        &treffer.url,
    ];
    let mut lauf = yt_lauf(yt, &download_args, "laden");
    if lauf.is_err() {
        // 403/Throttling ist oft fluechtig: ein zweiter Anlauf nach kurzer
        // Atempause faengt die eine oder andere Nummer.
        std::thread::sleep(std::time::Duration::from_secs(2));
        lauf = yt_lauf(yt, &download_args, "laden");
    }
    lauf?;
    if !endpfad.exists() {
        return Err(format!("{name}: der Download endete ohne Datei."));
    }

    // 3) Spotify-Tags ueber die YouTube-Tags (ffmpeg, -c copy = kein
    // Re-Encode, nur Kuvert neu beschriftet). Das Cover dazu, wenn es eins
    // gibt und ffmpeg mitmischt: zweiter Input, als attached_pic gemerket.
    let mut nachweis = format!("{name} (YouTube-Titel: {})", treffer.titel);
    let art_pfad = match (&t.artwork, ffmpeg) {
        (Some(url), Some(_)) => {
            let tmp_art = ziel.join(format!("{name}.art"));
            hole_bild(url)
                .ok()
                .and_then(|bytes| std::fs::write(&tmp_art, bytes).ok())
                .map(|_| tmp_art)
        }
        _ => None,
    };
    match ffmpeg {
        None => nachweis.push_str(", ohne Nachstanzen (ffmpeg nicht gefunden) - YouTube-Tags bleiben"),
        Some(ff) => {
            let tmp = ziel.join(format!("{name}.tag.m4a"));
            match tagge(ff, &endpfad, &tmp, t, art_pfad.as_deref()) {
                Ok(()) => {
                    let _ = std::fs::remove_file(&endpfad);
                    match std::fs::rename(&tmp, &endpfad) {
                        Ok(()) => nachweis.push_str(", Tags von Spotify nachgestanzt"),
                        Err(e) => nachweis.push_str(&format!(", Tags ließen sich nicht übernehmen ({e})")),
                    }
                    if art_pfad.is_some() {
                        nachweis.push_str(" (inkl. Cover)");
                    }
                }
                Err((e, mit_cover)) => {
                    let _ = std::fs::remove_file(&tmp);
                    if mit_cover {
                        // Das Cover war der Verdächtige: einmal ohne es, damit
                        // mindestens die Tags ankommen.
                        match tagge(ff, &endpfad, &tmp, t, None) {
                            Ok(()) => {
                                let _ = std::fs::remove_file(&endpfad);
                                let _ = std::fs::rename(&tmp, &endpfad);
                                nachweis.push_str(
                                    ", Tags von Spotify nachgestanzt (Cover liess sich nicht einbetten)",
                                );
                            }
                            Err((_, _)) => nachweis.push_str(&format!(", Taggen mit ffmpeg scheiterte: {e}")),
                        }
                    } else {
                        nachweis.push_str(&format!(", Taggen mit ffmpeg scheiterte: {e}"));
                    }
                }
            }
        }
    }
    if let Some(art) = &art_pfad {
        let _ = std::fs::remove_file(art);
    }
    Ok(nachweis)
}

/// Die Spotify-Tags (und optional das Cover) mit ffmpeg auf die Datei:
/// -c copy heisst kein Re-Encode, nur das Kuvert neu beschriftet. Das Cover
/// kommt als zweiter Input und wird als attached_pic gemerkt, damit der
/// Player das Plattencover zeigt. Im Fehler steht, ob das Cover dabei war -
/// dann darf der Aufrufer einmal ohne es versuchen.
fn tagge(
    ff: &Path,
    endpfad: &Path,
    tmp: &Path,
    t: &SpotifyTitel,
    art: Option<&Path>,
) -> Result<(), (String, bool)> {
    let mut befehl = Command::new(ff);
    befehl
        .args(["-y", "-loglevel", "error", "-nostdin", "-i"])
        .arg(endpfad);
    let mit_cover = art.is_some();
    if let Some(art) = art {
        befehl
            .arg("-i")
            .arg(art)
            .args(["-map", "0:a", "-map", "1", "-disposition:v", "attached_pic"]);
    }
    befehl.arg("-c").arg("copy");
    if !t.titel.trim().is_empty() {
        befehl.args(["-metadata", &format!("title={}", t.titel.trim())]);
    }
    if !t.kuenstler.trim().is_empty() {
        befehl.args(["-metadata", &format!("artist={}", t.kuenstler.trim())]);
    }
    if !t.album.trim().is_empty() {
        befehl.args(["-metadata", &format!("album={}", t.album.trim())]);
    }
    // Die Spotify-Nummer als Track-Tag: der Sortierer liest sie spaeter
    // und bringt die Titel des Albums in genau diese Reihenfolge.
    if t.spur > 0 {
        befehl.args(["-metadata", &format!("track={}", t.spur)]);
    }
    befehl.arg(tmp);
    verberge_fenster(&mut befehl);
    match befehl.output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err((
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
            mit_cover,
        )),
        Err(e) => Err((format!("ffmpeg liess sich nicht starten ({e})"), mit_cover)),
    }
}

/// Der Download-Lauf: arbeitet die angekreuzten Titel der Reihe nach im
/// Hintergrund ab; das Fenster bleibt frei, Meldungen kommen als
/// "sp-log"/"sp-fertig" zurueck.
/// Das Urteil eines Umzugs als Daten: ok, wie viele geladen sind, und wer
/// sich beschwert hat - uebersetzt wird das im Fenster.
#[derive(serde::Serialize, Clone)]
pub struct SpFertig {
    pub ok: bool,
    pub geladen: u32,
    pub fehler: Vec<String>,
}

#[tauri::command]
pub fn spotify_laden(
    app: tauri::AppHandle,
    titel: Vec<SpotifyTitel>,
    ordner: String,
) -> Result<u32, String> {
    if titel.is_empty() {
        return Err("Bitte erst auflösen und mindestens einen Titel ankreuzen.".into());
    }
    if ordner.trim().is_empty() {
        return Err("Bitte einen Zielordner angeben.".into());
    }
    let ziel = PathBuf::from(ordner.trim());
    if !ziel.exists() {
        return Err(format!("Dieser Ordner existiert nicht: {}", ziel.display()));
    }
    let yt = finde_werkzeug("yt-dlp.exe").ok_or_else(|| {
        "yt-dlp wurde nicht gefunden. Lege es in den tools-Ordner neben der App.".to_string()
    })?;
    let werkzeuge = werkzeug_ordner(&yt);
    let ffmpeg = finde_werkzeug("ffmpeg.exe");
    let anzahl = titel.len();
    std::thread::spawn(move || {
        let mut geladen = 0;
        let mut klagen: Vec<String> = Vec::new();
        // Die Gescheiterten mit ihrer ersten Klage: der Nachlauf gibt ihnen
        // noch eine Runde (403 und Throttling sind fluechtig - der eine oder
        // andere Titel geht im zweiten Anlauf ueber die Buehne, User-Test
        // 2026-12-17 mit der fehlenden Regret-Nummer).
        let mut missraten: Vec<(SpotifyTitel, String)> = Vec::new();
        for (i, t) in titel.iter().enumerate() {
            let _ = app.emit(
                "sp-log",
                format!("({}/{}) {} - {}", i + 1, anzahl, t.kuenstler, t.titel),
            );
            match lade_einzeln(&yt, &werkzeuge, ffmpeg.as_deref(), &ziel, t) {
                Ok(was) => {
                    geladen += 1;
                    let _ = app.emit("sp-log", format!("   {was}"));
                }
                // Mit Titel-Name, damit die Schlusssammlung nicht anonymous
                // bleibt - der User soll sehen, welche Nummer fehlt.
                Err(e) => missraten.push((t.clone(), format!("{} - {}: {e}", t.kuenstler, t.titel))),
            }
        }
        // Der Nachlauf: nur die Gescheiterten bekommen noch eine Runde nach
        // vier Sekunden Atempause; die Geschafften werden nicht doppelt
        // angefasst. Was auch im Nachlauf bleibt, steht im Urteil.
        if !missraten.is_empty() {
            let _ = app.emit(
                "sp-log",
                format!(
                    "Nachlauf: {} Titel noch einmal, nach vier Sekunden Atempause...",
                    missraten.len()
                ),
            );
            std::thread::sleep(std::time::Duration::from_secs(4));
            let mut uebrig: Vec<String> = Vec::new();
            for (t, erste_klage) in missraten {
                match lade_einzeln(&yt, &werkzeuge, ffmpeg.as_deref(), &ziel, &t) {
                    Ok(was) => {
                        geladen += 1;
                        let _ = app.emit("sp-log", format!("   Nachlauf gelang: {was}"));
                    }
                    Err(_) => uebrig.push(erste_klage),
                }
            }
            klagen = uebrig;
        }
        // Das Urteil reist als Daten, nicht als deutscher Fliesstext: das
        // Fenster baut den Satz in seiner Sprache. Der alte Ankerteil im
        // Frontend (/^Fertig/) faellt weg - ok ist jetzt ein echtes Feld.
        let bericht = SpFertig {
            ok: klagen.is_empty(),
            geladen: geladen as u32,
            fehler: klagen,
        };
        let _ = app.emit("sp-fertig", bericht);
    });
    Ok(anzahl as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_teile_kennt_alle_wegs() {
        assert_eq!(
            link_teile("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC?si=abc"),
            Some(("track".to_string(), "4uLU6hMCjMI75M1A2tKUQC".to_string()))
        );
        assert_eq!(
            link_teile("open.spotify.com/intl-de/album/2I2DbkSLXDCCo097uevmah"),
            Some(("album".to_string(), "2I2DbkSLXDCCo097uevmah".to_string()))
        );
        assert_eq!(
            link_teile("https://open.spotify.com/embed/playlist/37i9dQZF1DXcBWIGoYBM5M"),
            Some(("playlist".to_string(), "37i9dQZF1DXcBWIGoYBM5M".to_string()))
        );
        assert_eq!(link_teile("https://example.com/track/xx"), None);
        assert_eq!(link_teile("Daft Punk - Random Access Memories"), None);
    }

    #[test]
    fn next_data_findet_das_json() {
        let html = concat!(
            "<html><head><script id=\"__NEXT_DATA__\" type=\"application/json\">",
            "{\"props\":{\"pageProps\":{\"state\":{\"data\":{\"entity\":{\"name\":\"N\"}}}}}}",
            "</script></head></html>"
        );
        let root = next_data(html).expect("JSON sollte drin sein");
        assert_eq!(root.pointer("/props/pageProps/state/data/entity/name").and_then(|v| v.as_str()), Some("N"));
        assert!(next_data("<html>nothing here</html>").is_none());
    }

    #[test]
    fn kandi_liest_dreispalter_und_filtert_muel_aus() {
        let roh = "Song\turl1\t222\nMuell #Shorts\turl2\t50\nkaputt\t\t\nGut\turl3\tNA\n";
        let k = kandi_aus_roh(roh);
        assert_eq!(k.len(), 2);
        assert_eq!(k[0].dauer, Some(222));
        assert_eq!(k[1].dauer, None);
    }

    #[test]
    fn treffer_waehrt_das_richtige() {
        let kandi = vec![
            YtKandidat { titel: "Song (Live)".into(), url: "u1".into(), dauer: Some(300) },
            YtKandidat { titel: "Song".into(), url: "u2".into(), dauer: Some(222) },
        ];
        assert_eq!(treffer_waehlen(&kandi, 220), Some(1));
        // nichts in Toleranz: der erste Treffer gewinnt (steht im Log)
        let weit = vec![YtKandidat { titel: "x".into(), url: "u".into(), dauer: Some(999) }];
        assert_eq!(treffer_waehlen(&weit, 220), Some(0));
        assert_eq!(treffer_waehlen(&[], 220), None);
    }

    #[test]
    fn name_wird_sauber() {
        assert_eq!(sicherer_name("AC/DC: <Test>", "T.N.T?"), "AC_DC_ _Test_ - T.N.T_");
        assert_eq!(sicherer_name("", "Solo"), "Solo");
        assert_eq!(sicherer_name("Band ", "Titel."), "Band - Titel");
    }
}