//! Small built-in UI translations. `AUTOCLICKER_LANG` can override the system locale.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language { Italian, English, French, German }

pub fn language() -> Language {
    let raw = std::env::var("AUTOCLICKER_LANG").ok().or_else(|| std::fs::read_to_string(language_file()).ok()).or_else(|| std::env::var("LC_ALL").ok()).or_else(|| std::env::var("LC_MESSAGES").ok()).or_else(|| std::env::var("LANG").ok()).unwrap_or_default().to_ascii_lowercase();
    match raw.split(['_', '-', '.', '@']).next().unwrap_or("") {
        "en" => Language::English, "fr" => Language::French, "de" => Language::German, _ => Language::Italian,
    }
}

fn language_file() -> std::path::PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(std::path::PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("autoclicker").join("language")
}

pub fn language_index() -> usize {
    match language() { Language::Italian => 0, Language::English => 1, Language::French => 2, Language::German => 3 }
}

pub fn choose_language(index: usize) -> bool {
    let code = match index { 0 => "it", 1 => "en", 2 => "fr", 3 => "de", _ => return false };
    let path = language_file();
    if let Some(parent) = path.parent() { if std::fs::create_dir_all(parent).is_err() { return false; } }
    std::fs::write(path, code).is_ok()
}

pub fn restart_for_language(index: usize) {
    if !choose_language(index) { return; }
    if let Ok(exe) = std::env::current_exe() {
        if std::process::Command::new(exe).arg("--gui").env_remove("AUTOCLICKER_LANG").spawn().is_ok() {
            std::process::exit(0);
        }
    }
}

pub fn t(it: &str) -> String {
    match (language(), it) {
        (Language::Italian, _) => it,
        (Language::English, "Impostazioni · AutoClick") => "Settings · AutoClick",
        (Language::English, "Controllo semplice, click precisi.") => "Simple control, precise clicks.",
        (Language::English, "Pronto") => "Ready",
        (Language::English, "Avvia autoclicker") => "Start autoclicker",
        (Language::English, "Impostazioni e profili…") => "Settings and profiles…",
        (Language::English, "Impostazioni") => "Settings",
        (Language::English, "Lingua") => "Language",
        (Language::English, "Modalità scura") => "Dark mode",
        (Language::English, "CONFIGURAZIONE") => "CONFIGURATION",
        (Language::English, "Intervallo (ms)") => "Interval (ms)",
        (Language::English, "Intervallo massimo (ms)") => "Maximum interval (ms)",
        (Language::English, "Numero di click") => "Number of clicks",
        (Language::English, "Pulsante") => "Mouse button",
        (Language::English, "Sinistro") => "Left", (Language::English, "Centrale") => "Middle", (Language::English, "Destro") => "Right",
        (Language::English, "Singolo") => "Single", (Language::English, "Doppio") => "Double", (Language::English, "Pressione prolungata") => "Long press",
        (Language::English, "Modalità") => "Mode", (Language::English, "Bilanciato") => "Balanced", (Language::English, "Precisione (più CPU)") => "Precision (more CPU)",
        (Language::English, "Timer") => "Timer", (Language::English, "Cursore attuale") => "Current cursor", (Language::English, "Coordinate fisse") => "Fixed coordinates", (Language::English, "Posizione") => "Position",
        (Language::English, "Coordinata X") => "X coordinate", (Language::English, "Coordinata Y") => "Y coordinate", (Language::English, "Durata pressione (ms)") => "Press duration (ms)",
        (Language::English, "Ritardo avvio (ms)") => "Start delay (ms)", (Language::English, "Durata massima (ms)") => "Maximum duration (ms)", (Language::English, "Arresta al prossimo input fisico") => "Stop on next physical input",
        (Language::English, "Automatico") => "Automatic", (Language::English, "Wayland") => "Wayland", (Language::English, "X11") => "X11", (Language::English, "Backend") => "Backend",
        (Language::English, "File profilo") => "Profile file", (Language::English, "Carica profilo") => "Load profile", (Language::English, "Esporta profilo") => "Export profile", (Language::English, "Duplica") => "Duplicate",
        (Language::English, "Cronologia sessioni") => "Session history", (Language::English, "Indietro") => "Back", (Language::English, "Ferma") => "Stop",
        (Language::English, "Arresto…") => "Stopping…", (Language::English, "Arresto in corso…") => "Stopping…", (Language::English, "Connessione al backend…") => "Connecting to backend…",
        (Language::English, "Completato") => "Completed", (Language::English, "Fermato") => "Stopped", (Language::English, "Hotkey globale: registrazione…") => "Global hotkey: registering…",
        (Language::English, "Hotkey globale non disponibile: {error}") => "Global hotkey unavailable: {error}",
        (Language::English, "Nessuna sessione registrata") => "No sessions recorded",
        (Language::French, "Impostazioni · AutoClick") => "Paramètres · AutoClick", (Language::French, "Controllo semplice, click precisi.") => "Contrôle simple, clics précis.",
        (Language::French, "Pronto") => "Prêt", (Language::French, "Avvia autoclicker") => "Démarrer l’autoclicker", (Language::French, "Impostazioni e profili…") => "Paramètres et profils…",
        (Language::French, "Impostazioni") => "Paramètres", (Language::French, "Modalità scura") => "Mode sombre", (Language::French, "CONFIGURAZIONE") => "CONFIGURATION",
        (Language::French, "Lingua") => "Langue",
        (Language::French, "Intervallo (ms)") => "Intervalle (ms)", (Language::French, "Intervallo massimo (ms)") => "Intervalle maximal (ms)", (Language::French, "Numero di click") => "Nombre de clics",
        (Language::French, "Pulsante") => "Bouton", (Language::French, "Sinistro") => "Gauche", (Language::French, "Centrale") => "Milieu", (Language::French, "Destro") => "Droit",
        (Language::French, "Singolo") => "Simple", (Language::French, "Doppio") => "Double", (Language::French, "Pressione prolungata") => "Pression longue", (Language::French, "Modalità") => "Mode",
        (Language::French, "Bilanciato") => "Équilibré", (Language::French, "Precisione (più CPU)") => "Précision (plus de CPU)", (Language::French, "Timer") => "Minuteur",
        (Language::French, "Cursore attuale") => "Curseur actuel", (Language::French, "Coordinate fisse") => "Coordonnées fixes", (Language::French, "Posizione") => "Position",
        (Language::French, "Coordinata X") => "Coordonnée X", (Language::French, "Coordinata Y") => "Coordonnée Y", (Language::French, "Durata pressione (ms)") => "Durée de pression (ms)",
        (Language::French, "Ritardo avvio (ms)") => "Délai de démarrage (ms)", (Language::French, "Durata massima (ms)") => "Durée maximale (ms)", (Language::French, "Arresta al prossimo input fisico") => "Arrêter à la prochaine action physique",
        (Language::French, "Automatico") => "Automatique", (Language::French, "Backend") => "Moteur", (Language::French, "File profilo") => "Fichier de profil", (Language::French, "Carica profilo") => "Charger le profil",
        (Language::French, "Esporta profilo") => "Exporter le profil", (Language::French, "Duplica") => "Dupliquer", (Language::French, "Cronologia sessioni") => "Historique des sessions", (Language::French, "Indietro") => "Retour",
        (Language::French, "Ferma") => "Arrêter", (Language::French, "Arresto…") => "Arrêt…", (Language::French, "Arresto in corso…") => "Arrêt en cours…", (Language::French, "Connessione al backend…") => "Connexion au moteur…",
        (Language::French, "Completato") => "Terminé", (Language::French, "Fermato") => "Arrêté", (Language::French, "Hotkey globale: registrazione…") => "Raccourci global : enregistrement…", (Language::French, "Nessuna sessione registrata") => "Aucune session enregistrée",
        (Language::German, "Impostazioni · AutoClick") => "Einstellungen · AutoClick", (Language::German, "Controllo semplice, click precisi.") => "Einfache Steuerung, präzise Klicks.",
        (Language::German, "Pronto") => "Bereit", (Language::German, "Avvia autoclicker") => "Autoclicker starten", (Language::German, "Impostazioni e profili…") => "Einstellungen und Profile…",
        (Language::German, "Impostazioni") => "Einstellungen", (Language::German, "Modalità scura") => "Dunkelmodus", (Language::German, "CONFIGURAZIONE") => "KONFIGURATION",
        (Language::German, "Lingua") => "Sprache",
        (Language::German, "Intervallo (ms)") => "Intervall (ms)", (Language::German, "Intervallo massimo (ms)") => "Maximales Intervall (ms)", (Language::German, "Numero di click") => "Anzahl der Klicks",
        (Language::German, "Pulsante") => "Maustaste", (Language::German, "Sinistro") => "Links", (Language::German, "Centrale") => "Mitte", (Language::German, "Destro") => "Rechts",
        (Language::German, "Singolo") => "Einzeln", (Language::German, "Doppio") => "Doppelt", (Language::German, "Pressione prolungata") => "Gedrückt halten", (Language::German, "Modalità") => "Modus",
        (Language::German, "Bilanciato") => "Ausgewogen", (Language::German, "Precisione (più CPU)") => "Präzision (mehr CPU)", (Language::German, "Timer") => "Zeitgeber",
        (Language::German, "Cursore attuale") => "Aktueller Cursor", (Language::German, "Coordinate fisse") => "Feste Koordinaten", (Language::German, "Posizione") => "Position",
        (Language::German, "Coordinata X") => "X-Koordinate", (Language::German, "Coordinata Y") => "Y-Koordinate", (Language::German, "Durata pressione (ms)") => "Drückdauer (ms)",
        (Language::German, "Ritardo avvio (ms)") => "Startverzögerung (ms)", (Language::German, "Durata massima (ms)") => "Maximale Dauer (ms)", (Language::German, "Arresta al prossimo input fisico") => "Bei nächster physischer Eingabe stoppen",
        (Language::German, "Automatico") => "Automatisch", (Language::German, "Backend") => "Backend", (Language::German, "File profilo") => "Profil-Datei", (Language::German, "Carica profilo") => "Profil laden",
        (Language::German, "Esporta profilo") => "Profil exportieren", (Language::German, "Duplica") => "Duplizieren", (Language::German, "Cronologia sessioni") => "Sitzungsverlauf", (Language::German, "Indietro") => "Zurück",
        (Language::German, "Ferma") => "Stoppen", (Language::German, "Arresto…") => "Wird gestoppt…", (Language::German, "Arresto in corso…") => "Wird gestoppt…", (Language::German, "Connessione al backend…") => "Backend wird verbunden…",
        (Language::German, "Completato") => "Abgeschlossen", (Language::German, "Fermato") => "Gestoppt", (Language::German, "Hotkey globale: registrazione…") => "Globaler Hotkey: wird registriert…", (Language::German, "Nessuna sessione registrata") => "Keine Sitzungen aufgezeichnet",
        (_, _) => it,
    }.to_owned()
}
