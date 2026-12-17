// Captor Sonus - Werkzeuge: der Stand der Programme, die neben der App
// liegen (yt-dlp, ffmpeg, ffprobe), plus ein Check von yt-dlp gegen die
// neueste GitHub-Version. Das Update selbst laeuft ueber yt-dlps eigenes
// Selbst-Update (-U): der offizielle Mechanismus, der die exe sauber
// ersetzt. ffmpeg bleibt bewusst Handarbeit: die Windows-Builds kommen
// mit Varianten (LGPL gegen GPL), und yt-dlp scheitert selten an ihnen -
// ein Automatik-Ersatz hier wuerde mehr Risiko einbauen als Nutzen.

use std::process::Command;

use serde::Serialize;

use crate::download::finde_werkzeug;

/// Eine Zeile fuer die Maske: wer es ist, wo er liegt, welche Version.
#[derive(Serialize)]
pub struct Werkzeile {
    pub name: String,
    /// Pfad zur exe; leer, wenn das Werkzeug ueberhaupt nicht gefunden wurde.
    pub pfad: String,
    /// Lokale Version; leer, wenn nicht gefunden oder nicht lesbar.
    pub version: String,
}

#[derive(Serialize)]
pub struct WerkzeugeStatus {
    pub zeilen: Vec<Werkzeile>,
    /// Neueste yt-dlp-Version laut GitHub; leer, wenn der Check ausfiel
    /// (offline oder API nicht erreichbar) - dann zeigt die Maske
    /// einfach nichts "Neues".
    pub yt_dlp_neu: String,
    /// True, wenn die GitHub-Version von der lokalen abweicht.
    pub yt_dlp_update: bool,
}

// Die erste Zeile der Ausgabe, abgeschnitten; leer bei jedem Fehler.
// Fenster verbergen wie ueberall sonst: kein schwarzes CMD-Fenster auf.
fn erste_zeile(pfad: &std::path::Path, arg: &str) -> String {
    let mut befehl = Command::new(pfad);
    befehl.arg(arg);
    crate::download::verberge_fenster(&mut befehl);
    match befehl.output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string(),
        Err(_) => String::new(),
    }
}

// Der Versions-Teil einer Zeile: bei yt-dlp ist die ganze erste Zeile die
// Version ("2026.12.08"), bei ffmpeg/ffprobe steht dort "ffmpeg version
// n7.1.1 ... Copyright ..." - da zaehlt das dritte Wort.
fn version_von(name: &str) -> Werkzeile {
    let Some(pfad) = finde_werkzeug(name) else {
        return Werkzeile { name: name.to_string(), pfad: String::new(), version: String::new() };
    };
    let roh = if name == "yt-dlp.exe" {
        erste_zeile(&pfad, "--version")
    } else {
        erste_zeile(&pfad, "-version")
            .split_whitespace()
            .nth(2)
            .unwrap_or("")
            .to_string()
    };
    Werkzeile {
        name: name.to_string(),
        pfad: pfad.to_string_lossy().to_string(),
        version: roh,
    }
}

// Die neueste yt-dlp-Version von GitHub (Release-Tags wie "2026.12.08").
// ureq statt reqwest: kleiner, steht schon im Boot fuer die iTunes-Frage.
fn yt_dlp_neu_steht_auf_github() -> String {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(10))
        .build();
    let antwort = agent
        .get("https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest")
        .set("User-Agent", "captor-sonus")
        .set("Accept", "application/vnd.github+json")
        .call();
    match antwort {
        Ok(res) => {
            let roh = res.into_string().unwrap_or_default();
            serde_json::from_str::<serde_json::Value>(&roh)
                .ok()
                .and_then(|j| {
                    j.get("tag_name")
                        .and_then(|t| t.as_str())
                        .map(|s| s.to_string())
                })
                .unwrap_or_default()
        }
        Err(_) => String::new(),
    }
}

/// Der Befehl hinter "Pruefen": lokale Staende sammeln, GitHub gegenhalten.
#[tauri::command]
pub fn werkzeuge_status() -> WerkzeugeStatus {
    let zeilen = vec![
        version_von("yt-dlp.exe"),
        version_von("ffmpeg.exe"),
        version_von("ffprobe.exe"),
    ];
    let neu = yt_dlp_neu_steht_auf_github();
    let lokal = zeilen[0].version.trim().to_string();
    let update = !neu.is_empty() && !lokal.is_empty() && neu != lokal;
    WerkzeugeStatus { zeilen, yt_dlp_neu: neu, yt_dlp_update: update }
}

/// Der python.exe-Nachbar einer pip-Installation: Scripts\yt-dlp.exe liegt
/// zwei Ebenen unter dem Interpreter, also Scripts -> Python -> python.exe.
fn pip_python(yt_dlp: &std::path::Path) -> Option<std::path::PathBuf> {
    let python = yt_dlp.parent()?.parent()?.join("python.exe");
    python.exists().then_some(python)
}

/// Der Befehl hinter "Aktualisieren": erst yt-dlps eigenes Selbst-Update
/// (-U). Kommt von pip die klare Verweigerung ("Use that to update"), dann
/// uebernimmt der Knopf die offizielle pip-Aktualisierung - sonst bleibt
/// fuer pip-Installationen nur eine Fehlermeldung uebrig, die nichts hilft.
/// async, weil ein pip-Update gut zwanzig Sekunden dauern kann und ein
/// synchroner Dauerlauf die WebView2-Pumpe hungern wuerde (Stoerfall
/// 2026-12-17 bei der Cover-Pflege).
#[tauri::command]
pub async fn werkzeuge_aktualisieren() -> Result<String, String> {
    let pfad = finde_werkzeug("yt-dlp.exe")
        .ok_or_else(|| "yt-dlp wurde nicht gefunden - erst in den tools-Ordner legen.".to_string())?;
    let mut befehl = Command::new(&pfad);
    befehl.arg("-U");
    crate::download::verberge_fenster(&mut befehl);
    let ausgabe = befehl
        .output()
        .map_err(|e| format!("yt-dlp ließ sich nicht starten: {e}"))?;
    let text = String::from_utf8_lossy(&ausgabe.stdout).trim().to_string();
    if ausgabe.status.success() {
        return Ok(if text.is_empty() {
            "yt-dlp wurde aktualisiert.".to_string()
        } else {
            text
        });
    }
    let stderr = String::from_utf8_lossy(&ausgabe.stderr).trim().to_string();
    if stderr.to_lowercase().contains("pip") {
        if let Some(python) = pip_python(&pfad) {
            let mut pip = Command::new(python);
            pip.args(["-m", "pip", "install", "-U", "yt-dlp"]);
            crate::download::verberge_fenster(&mut pip);
            if let Ok(out) = pip.output() {
                let roh = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if out.status.success() {
                    return Ok(if roh.is_empty() {
                        "yt-dlp wurde ueber pip aktualisiert.".to_string()
                    } else {
                        roh
                    });
                }
                let perr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                return Err(if perr.is_empty() {
                    format!("pip-Update endete mit Code {}.", out.status.code().unwrap_or(-1))
                } else {
                    perr
                });
            }
            return Err(
                "pip liesse sich nicht starten - aktualisiere yt-dlp bitte manuell mit: python -m pip install -U yt-dlp".to_string(),
            );
        }
    }
    Err(if stderr.is_empty() {
        format!("yt-dlp -U endete mit Code {}.", ausgabe.status.code().unwrap_or(-1))
    } else {
        stderr
    })
}