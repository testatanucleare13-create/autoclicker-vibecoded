//! Built-in UI translations. `AUTOCLICKER_LANG` can override the saved preference or system locale.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Italian,
    English,
    French,
    German,
    Spanish,
    Portuguese,
    Dutch,
    SwissGerman,
    Polish,
    Romanian,
    Czech,
    Slovak,
    Hungarian,
    Swedish,
    Norwegian,
    Danish,
    Finnish,
    Catalan,
    Croatian,
    Turkish,
    Greek,
    Russian,
    Ukrainian,
    Bulgarian,
    Japanese,
    Korean,
    SimplifiedChinese,
    TraditionalChinese,
}

pub const LANGUAGE_NAMES: [&str; 28] = [
    "Italiano",
    "English",
    "Français",
    "Deutsch",
    "Español",
    "Português",
    "Nederlands",
    "Deutsch (Schweiz)",
    "Polski",
    "Română",
    "Čeština",
    "Slovenčina",
    "Magyar",
    "Svenska",
    "Norsk",
    "Dansk",
    "Suomi",
    "Català",
    "Hrvatski",
    "Türkçe",
    "Ελληνικά",
    "Русский",
    "Українська",
    "Български",
    "日本語",
    "한국어",
    "简体中文",
    "繁體中文",
];

const LANGUAGE_CODES: [&str; 28] = [
    "it", "en", "fr", "de", "es", "pt", "nl", "de-CH", "pl", "ro", "cs", "sk", "hu", "sv", "no",
    "da", "fi", "ca", "hr", "tr", "el", "ru", "uk", "bg", "ja", "ko", "zh-CN", "zh-TW",
];

pub fn parse_locale(raw: &str) -> Language {
    let normalized = raw.trim().to_ascii_lowercase();
    if normalized.starts_with("de-ch") || normalized.starts_with("de_ch") {
        return Language::SwissGerman;
    }
    let primary = normalized.split(['.', '@']).next().unwrap_or("");
    if primary == "zh-tw"
        || primary == "zh_tw"
        || primary == "zh-hk"
        || primary == "zh_hk"
        || primary == "zh-mo"
        || primary == "zh_mo"
        || primary.contains("hant")
    {
        return Language::TraditionalChinese;
    }
    match primary.split(['_', '-']).next().unwrap_or("") {
        "en" => Language::English,
        "fr" => Language::French,
        "de" => Language::German,
        "es" => Language::Spanish,
        "pt" => Language::Portuguese,
        "nl" => Language::Dutch,
        "pl" => Language::Polish,
        "ro" => Language::Romanian,
        "cs" => Language::Czech,
        "sk" => Language::Slovak,
        "hu" => Language::Hungarian,
        "sv" => Language::Swedish,
        "no" | "nb" | "nn" => Language::Norwegian,
        "da" => Language::Danish,
        "fi" => Language::Finnish,
        "ca" => Language::Catalan,
        "hr" => Language::Croatian,
        "tr" => Language::Turkish,
        "el" => Language::Greek,
        "ru" => Language::Russian,
        "uk" => Language::Ukrainian,
        "bg" => Language::Bulgarian,
        "ja" => Language::Japanese,
        "ko" => Language::Korean,
        "zh" => Language::SimplifiedChinese,
        _ => Language::Italian,
    }
}

pub fn language() -> Language {
    let raw = std::env::var("AUTOCLICKER_LANG")
        .ok()
        .or_else(|| std::fs::read_to_string(language_file()).ok())
        .or_else(|| std::env::var("LC_ALL").ok())
        .or_else(|| std::env::var("LC_MESSAGES").ok())
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_default();
    parse_locale(&raw)
}

fn language_file() -> std::path::PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(std::path::PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config"))
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join("autoclicker").join("language")
}

pub fn language_index() -> usize {
    language_to_index(language())
}

fn language_to_index(lang: Language) -> usize {
    match lang {
        Language::Italian => 0,
        Language::English => 1,
        Language::French => 2,
        Language::German => 3,
        Language::Spanish => 4,
        Language::Portuguese => 5,
        Language::Dutch => 6,
        Language::SwissGerman => 7,
        Language::Polish => 8,
        Language::Romanian => 9,
        Language::Czech => 10,
        Language::Slovak => 11,
        Language::Hungarian => 12,
        Language::Swedish => 13,
        Language::Norwegian => 14,
        Language::Danish => 15,
        Language::Finnish => 16,
        Language::Catalan => 17,
        Language::Croatian => 18,
        Language::Turkish => 19,
        Language::Greek => 20,
        Language::Russian => 21,
        Language::Ukrainian => 22,
        Language::Bulgarian => 23,
        Language::Japanese => 24,
        Language::Korean => 25,
        Language::SimplifiedChinese => 26,
        Language::TraditionalChinese => 27,
    }
}

pub fn choose_language(index: usize) -> bool {
    let Some(&code) = LANGUAGE_CODES.get(index) else {
        return false;
    };
    let path = language_file();
    if let Some(parent) = path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    std::fs::write(path, code).is_ok()
}

pub fn restart_for_language(index: usize) {
    if !choose_language(index) {
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut command = std::process::Command::new(exe);
        command.arg("--gui").env_remove("AUTOCLICKER_LANG");
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let error = command.exec();
            eprintln!("impossibile riavviare l'interfaccia: {error}");
        }
        #[cfg(not(unix))]
        if command.spawn().is_ok() {
            std::process::exit(0);
        }
    }
}

pub fn t(it: &str) -> String {
    translate_for(language(), it).unwrap_or(it).to_owned()
}

fn translate_for(lang: Language, it: &str) -> Option<&'static str> {
    let effective = match lang {
        Language::SwissGerman => Language::German,
        other => other,
    };
    match effective {
        Language::Italian | Language::SwissGerman => None,
        Language::English => translate_en(it),
        Language::French => translate_fr(it),
        Language::German => translate_de(it),
        Language::Spanish => translate_es(it),
        Language::Portuguese => translate_pt(it),
        Language::Dutch => translate_nl(it),
        Language::Polish => translate_pl(it),
        Language::Romanian => translate_ro(it),
        Language::Czech => translate_cs(it),
        Language::Slovak => translate_sk(it),
        Language::Hungarian => translate_hu(it),
        Language::Swedish => translate_sv(it),
        Language::Norwegian => translate_no(it),
        Language::Danish => translate_da(it),
        Language::Finnish => translate_fi(it),
        Language::Catalan => translate_ca(it),
        Language::Croatian => translate_hr(it),
        Language::Turkish => translate_tr(it),
        Language::Greek => translate_el(it),
        Language::Russian => translate_ru(it),
        Language::Ukrainian => translate_uk(it),
        Language::Bulgarian => translate_bg(it),
        Language::Japanese => translate_ja(it),
        Language::Korean => translate_ko(it),
        Language::SimplifiedChinese => translate_zh_cn(it),
        Language::TraditionalChinese => translate_zh_tw(it),
    }
}

fn translate_en(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Settings · AutoClick",
        "Controllo semplice, click precisi." => "Simple control, precise clicks.",
        "Pronto" => "Ready",
        "Avvia autoclicker" => "Start autoclicker",
        "Impostazioni e profili…" => "Settings and profiles…",
        "Impostazioni" => "Settings",
        "Lingua" => "Language",
        "Modalità scura" => "Dark mode",
        "CONFIGURAZIONE" => "CONFIGURATION",
        "Intervallo (ms)" => "Interval (ms)",
        "Intervallo tra i click (ms)" => "Click interval (ms)",
        "Intervallo massimo (ms)" => "Maximum interval (ms)",
        "Numero di operazioni (0 = infinito)" => "Number of operations (0 = infinite)",
        "Pulsante" => "Mouse button",
        "Pulsante del mouse" => "Mouse button",
        "Sinistro" => "Left",
        "Centrale" => "Middle",
        "Destro" => "Right",
        "Singolo" => "Single",
        "Doppio" => "Double",
        "Pressione prolungata" => "Long press",
        "Modalità" => "Mode",
        "Bilanciato" => "Balanced",
        "Precisione (più CPU)" => "Precision (more CPU)",
        "Timer" => "Timer",
        "Cursore attuale" => "Current cursor",
        "Coordinate fisse" => "Fixed coordinates",
        "Posizione" => "Position",
        "Coordinata X" => "X coordinate",
        "Coordinata Y" => "Y coordinate",
        "Coordinate X / Y" => "X / Y coordinates",
        "Durata pressione (ms)" => "Press duration (ms)",
        "Ritardo avvio (ms)" => "Start delay (ms)",
        "Durata massima (ms)" => "Maximum duration (ms)",
        "Arresta al prossimo input fisico" => "Stop on next physical input",
        "Automatico" => "Automatic",
        "Backend" => "Backend",
        "File profilo" => "Profile file",
        "Carica profilo" => "Load profile",
        "Esporta profilo" => "Export profile",
        "Duplica" => "Duplicate",
        "Cronologia sessioni" => "Session history",
        "Indietro" => "Back",
        "Ferma" => "Stop",
        "Arresto…" => "Stopping…",
        "Arresto in corso…" => "Stopping…",
        "Arresto in corso..." => "Stopping...",
        "Connessione al backend…" => "Connecting to backend…",
        "Completato" => "Completed",
        "Fermato" => "Stopped",
        "Hotkey globale: registrazione…" => "Global hotkey: registering…",
        "Hotkey globale non disponibile: {error}" => "Global hotkey unavailable: {error}",
        "Nessuna sessione registrata" => "No sessions recorded",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Clicks: 0 · Time: 00:00 · Rate: 0.0/s · Backend: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Clicks: 0  |  Time: 00:00  |  Rate: 0.0/s  |  Backend: -"
        }
        "Partenza tra {seconds} s" => "Starting in {seconds} s",
        "Errore: {error}" => "Error: {error}",
        "Impossibile avviare il thread dei click." => "Could not start the click thread.",
        "Profilo salvato: {path}" => "Profile saved: {path}",
        "Profilo caricato: {path}" => "Profile loaded: {path}",
        "Profilo duplicato: {path}" => "Profile duplicated: {path}",
        "Errore profilo: {error}" => "Profile error: {error}",
        "Errore nel leggere la cronologia: {error}" => "Could not read session history: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => "Enter a valid interval (minimum 1 ms).",
        "Avvio..." => "Starting...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "The maximum interval must be at least the minimum interval."
        }
        "Rileva coordinate (3 s)" => "Pick coordinates (3 s)",
        "Anteprima" => "Preview",
        "Inserisci il percorso di un file profilo." => "Enter a profile file path.",
        _ => return None,
    })
}

fn translate_fr(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Paramètres · AutoClick",
        "Controllo semplice, click precisi." => "Contrôle simple, clics précis.",
        "Pronto" => "Prêt",
        "Avvia autoclicker" => "Démarrer l’autoclicker",
        "Impostazioni e profili…" => "Paramètres et profils…",
        "Impostazioni" => "Paramètres",
        "Lingua" => "Langue",
        "Modalità scura" => "Mode sombre",
        "CONFIGURAZIONE" => "CONFIGURATION",
        "Intervallo (ms)" => "Intervalle (ms)",
        "Intervallo tra i click (ms)" => "Intervalle entre clics (ms)",
        "Intervallo massimo (ms)" => "Intervalle maximal (ms)",
        "Numero di operazioni (0 = infinito)" => "Nombre d’opérations (0 = illimité)",
        "Pulsante" => "Bouton",
        "Pulsante del mouse" => "Bouton de la souris",
        "Sinistro" => "Gauche",
        "Centrale" => "Milieu",
        "Destro" => "Droit",
        "Singolo" => "Simple",
        "Doppio" => "Double",
        "Pressione prolungata" => "Pression longue",
        "Modalità" => "Mode",
        "Bilanciato" => "Équilibré",
        "Precisione (più CPU)" => "Précision (plus de CPU)",
        "Timer" => "Minuteur",
        "Cursore attuale" => "Curseur actuel",
        "Coordinate fisse" => "Coordonnées fixes",
        "Posizione" => "Position",
        "Coordinata X" => "Coordonnée X",
        "Coordinata Y" => "Coordonnée Y",
        "Coordinate X / Y" => "Coordonnées X / Y",
        "Durata pressione (ms)" => "Durée de pression (ms)",
        "Ritardo avvio (ms)" => "Délai de démarrage (ms)",
        "Durata massima (ms)" => "Durée maximale (ms)",
        "Arresta al prossimo input fisico" => "Arrêter à la prochaine action physique",
        "Automatico" => "Automatique",
        "Backend" => "Moteur",
        "File profilo" => "Fichier de profil",
        "Carica profilo" => "Charger le profil",
        "Esporta profilo" => "Exporter le profil",
        "Duplica" => "Dupliquer",
        "Cronologia sessioni" => "Historique des sessions",
        "Indietro" => "Retour",
        "Ferma" => "Arrêter",
        "Arresto…" => "Arrêt…",
        "Arresto in corso…" => "Arrêt en cours…",
        "Arresto in corso..." => "Arrêt en cours…",
        "Connessione al backend…" => "Connexion au moteur…",
        "Completato" => "Terminé",
        "Fermato" => "Arrêté",
        "Hotkey globale: registrazione…" => "Raccourci global : enregistrement…",
        "Hotkey globale non disponibile: {error}" => "Raccourci global indisponible : {error}",
        "Nessuna sessione registrata" => "Aucune session enregistrée",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Clics : 0 · Temps : 00:00 · Fréquence : 0,0/s · Moteur : —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Clics : 0  |  Temps : 00:00  |  Fréquence : 0,0/s  |  Moteur : -"
        }
        "Partenza tra {seconds} s" => "Démarrage dans {seconds} s",
        "Errore: {error}" => "Erreur : {error}",
        "Impossibile avviare il thread dei click." => "Impossible de démarrer le thread de clics.",
        "Profilo salvato: {path}" => "Profil enregistré : {path}",
        "Profilo caricato: {path}" => "Profil chargé : {path}",
        "Profilo duplicato: {path}" => "Profil dupliqué : {path}",
        "Errore profilo: {error}" => "Erreur de profil : {error}",
        "Errore nel leggere la cronologia: {error}" => "Impossible de lire l’historique : {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Saisissez un intervalle valide (minimum 1 ms)."
        }
        "Avvio..." => "Démarrage…",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "L’intervalle maximal doit être supérieur ou égal à l’intervalle minimal."
        }
        "Rileva coordinate (3 s)" => "Capturer les coordonnées (3 s)",
        "Anteprima" => "Aperçu",
        "Inserisci il percorso di un file profilo." => "Entrez le chemin d’un fichier de profil.",
        _ => return None,
    })
}

fn translate_de(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Einstellungen · AutoClick",
        "Controllo semplice, click precisi." => "Einfache Steuerung, präzise Klicks.",
        "Pronto" => "Bereit",
        "Avvia autoclicker" => "Autoclicker starten",
        "Impostazioni e profili…" => "Einstellungen und Profile…",
        "Impostazioni" => "Einstellungen",
        "Lingua" => "Sprache",
        "Modalità scura" => "Dunkelmodus",
        "CONFIGURAZIONE" => "KONFIGURATION",
        "Intervallo (ms)" => "Intervall (ms)",
        "Intervallo tra i click (ms)" => "Klickintervall (ms)",
        "Intervallo massimo (ms)" => "Maximales Intervall (ms)",
        "Numero di operazioni (0 = infinito)" => "Anzahl der Vorgänge (0 = unbegrenzt)",
        "Pulsante" => "Maustaste",
        "Pulsante del mouse" => "Maustaste",
        "Sinistro" => "Links",
        "Centrale" => "Mitte",
        "Destro" => "Rechts",
        "Singolo" => "Einzeln",
        "Doppio" => "Doppelt",
        "Pressione prolungata" => "Gedrückt halten",
        "Modalità" => "Modus",
        "Bilanciato" => "Ausgewogen",
        "Precisione (più CPU)" => "Präzision (mehr CPU)",
        "Timer" => "Zeitgeber",
        "Cursore attuale" => "Aktueller Cursor",
        "Coordinate fisse" => "Feste Koordinaten",
        "Posizione" => "Position",
        "Coordinata X" => "X-Koordinate",
        "Coordinata Y" => "Y-Koordinate",
        "Coordinate X / Y" => "X- / Y-Koordinaten",
        "Durata pressione (ms)" => "Drückdauer (ms)",
        "Ritardo avvio (ms)" => "Startverzögerung (ms)",
        "Durata massima (ms)" => "Maximale Dauer (ms)",
        "Arresta al prossimo input fisico" => "Bei nächster physischer Eingabe stoppen",
        "Automatico" => "Automatisch",
        "Backend" => "Backend",
        "File profilo" => "Profil-Datei",
        "Carica profilo" => "Profil laden",
        "Esporta profilo" => "Profil exportieren",
        "Duplica" => "Duplizieren",
        "Cronologia sessioni" => "Sitzungsverlauf",
        "Indietro" => "Zurück",
        "Ferma" => "Stoppen",
        "Arresto…" => "Wird gestoppt…",
        "Arresto in corso…" => "Wird gestoppt…",
        "Arresto in corso..." => "Wird gestoppt…",
        "Connessione al backend…" => "Backend wird verbunden…",
        "Completato" => "Abgeschlossen",
        "Fermato" => "Gestoppt",
        "Hotkey globale: registrazione…" => "Globaler Hotkey: wird registriert…",
        "Hotkey globale non disponibile: {error}" => "Globaler Hotkey nicht verfügbar: {error}",
        "Nessuna sessione registrata" => "Keine Sitzungen aufgezeichnet",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Klicks: 0 · Zeit: 00:00 · Rate: 0,0/s · Backend: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Klicks: 0  |  Zeit: 00:00  |  Rate: 0,0/s  |  Backend: -"
        }
        "Partenza tra {seconds} s" => "Start in {seconds} s",
        "Errore: {error}" => "Fehler: {error}",
        "Impossibile avviare il thread dei click." => "Klick-Thread konnte nicht gestartet werden.",
        "Profilo salvato: {path}" => "Profil gespeichert: {path}",
        "Profilo caricato: {path}" => "Profil geladen: {path}",
        "Profilo duplicato: {path}" => "Profil dupliziert: {path}",
        "Errore profilo: {error}" => "Profilfehler: {error}",
        "Errore nel leggere la cronologia: {error}" => {
            "Sitzungsverlauf konnte nicht gelesen werden: {error}"
        }
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Gültiges Intervall eingeben (mindestens 1 ms)."
        }
        "Avvio..." => "Wird gestartet…",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Das maximale Intervall muss mindestens so groß wie das minimale Intervall sein."
        }
        "Rileva coordinate (3 s)" => "Koordinaten erfassen (3 s)",
        "Anteprima" => "Vorschau",
        "Inserisci il percorso di un file profilo." => "Geben Sie den Pfad einer Profildatei ein.",
        _ => return None,
    })
}

fn translate_es(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Ajustes · AutoClick",
        "Controllo semplice, click precisi." => "Control sencillo, clics precisos.",
        "Pronto" => "Listo",
        "Avvia autoclicker" => "Iniciar autoclicker",
        "Impostazioni e profili…" => "Ajustes y perfiles…",
        "Impostazioni" => "Ajustes",
        "Lingua" => "Idioma",
        "Modalità scura" => "Modo oscuro",
        "CONFIGURAZIONE" => "CONFIGURACIÓN",
        "Intervallo (ms)" => "Intervalo (ms)",
        "Intervallo tra i click (ms)" => "Intervalo entre clics (ms)",
        "Intervallo massimo (ms)" => "Intervalo máximo (ms)",
        "Numero di operazioni (0 = infinito)" => "Número de operaciones (0 = infinito)",
        "Pulsante" => "Botón del ratón",
        "Pulsante del mouse" => "Botón del ratón",
        "Sinistro" => "Izquierdo",
        "Centrale" => "Central",
        "Destro" => "Derecho",
        "Singolo" => "Simple",
        "Doppio" => "Doble",
        "Pressione prolungata" => "Pulsación larga",
        "Modalità" => "Modo",
        "Bilanciato" => "Equilibrado",
        "Precisione (più CPU)" => "Precisión (más CPU)",
        "Timer" => "Temporizador",
        "Cursore attuale" => "Cursor actual",
        "Coordinate fisse" => "Coordenadas fijas",
        "Posizione" => "Posición",
        "Coordinata X" => "Coordenada X",
        "Coordinata Y" => "Coordenada Y",
        "Coordinate X / Y" => "Coordenadas X / Y",
        "Durata pressione (ms)" => "Duración de pulsación (ms)",
        "Ritardo avvio (ms)" => "Retraso de inicio (ms)",
        "Durata massima (ms)" => "Duración máxima (ms)",
        "Arresta al prossimo input fisico" => "Detener con la próxima acción física",
        "Automatico" => "Automático",
        "Backend" => "Motor",
        "File profilo" => "Archivo de perfil",
        "Carica profilo" => "Cargar perfil",
        "Esporta profilo" => "Exportar perfil",
        "Duplica" => "Duplicar",
        "Cronologia sessioni" => "Historial de sesiones",
        "Indietro" => "Atrás",
        "Ferma" => "Detener",
        "Arresto…" => "Deteniendo…",
        "Arresto in corso…" => "Deteniendo…",
        "Arresto in corso..." => "Deteniendo...",
        "Connessione al backend…" => "Conectando al motor…",
        "Completato" => "Completado",
        "Fermato" => "Detenido",
        "Hotkey globale: registrazione…" => "Atajo global: registrando…",
        "Hotkey globale non disponibile: {error}" => "Atajo global no disponible: {error}",
        "Nessuna sessione registrata" => "No hay sesiones registradas",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Clics: 0 · Tiempo: 00:00 · Media: 0,0/s · Motor: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Clics: 0  |  Tiempo: 00:00  |  Media: 0.0/s  |  Motor: -"
        }
        "Partenza tra {seconds} s" => "Inicio en {seconds} s",
        "Errore: {error}" => "Error: {error}",
        "Impossibile avviare il thread dei click." => "No se pudo iniciar el hilo de clics.",
        "Profilo salvato: {path}" => "Perfil guardado: {path}",
        "Profilo caricato: {path}" => "Perfil cargado: {path}",
        "Profilo duplicato: {path}" => "Perfil duplicado: {path}",
        "Errore profilo: {error}" => "Error de perfil: {error}",
        "Errore nel leggere la cronologia: {error}" => "Error al leer el historial: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Introduce un intervalo válido (mínimo 1 ms)."
        }
        "Avvio..." => "Iniciando...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "El intervalo máximo debe ser igual o superior al intervalo mínimo."
        }
        "Rileva coordinate (3 s)" => "Capturar coordenadas (3 s)",
        "Anteprima" => "Vista previa",
        "Inserisci il percorso di un file profilo." => "Introduce la ruta de un archivo de perfil.",
        _ => return None,
    })
}

fn translate_pt(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Configurações · AutoClick",
        "Controllo semplice, click precisi." => "Controlo simples, cliques precisos.",
        "Pronto" => "Pronto",
        "Avvia autoclicker" => "Iniciar autoclicker",
        "Impostazioni e profili…" => "Configurações e perfis…",
        "Impostazioni" => "Configurações",
        "Lingua" => "Idioma",
        "Modalità scura" => "Modo escuro",
        "CONFIGURAZIONE" => "CONFIGURAÇÃO",
        "Intervallo (ms)" => "Intervalo (ms)",
        "Intervallo tra i click (ms)" => "Intervalo entre cliques (ms)",
        "Intervallo massimo (ms)" => "Intervalo máximo (ms)",
        "Numero di operazioni (0 = infinito)" => "Número de operações (0 = infinito)",
        "Pulsante" => "Botão do rato",
        "Pulsante del mouse" => "Botão do rato",
        "Sinistro" => "Esquerdo",
        "Centrale" => "Central",
        "Destro" => "Direito",
        "Singolo" => "Simples",
        "Doppio" => "Duplo",
        "Pressione prolungata" => "Pressão prolongada",
        "Modalità" => "Modo",
        "Bilanciato" => "Equilibrado",
        "Precisione (più CPU)" => "Precisão (mais CPU)",
        "Timer" => "Temporizador",
        "Cursore attuale" => "Cursor atual",
        "Coordinate fisse" => "Coordenadas fixas",
        "Posizione" => "Posição",
        "Coordinata X" => "Coordenada X",
        "Coordinata Y" => "Coordenada Y",
        "Coordinate X / Y" => "Coordenadas X / Y",
        "Durata pressione (ms)" => "Duração da pressão (ms)",
        "Ritardo avvio (ms)" => "Atraso de início (ms)",
        "Durata massima (ms)" => "Duração máxima (ms)",
        "Arresta al prossimo input fisico" => "Parar na próxima ação física",
        "Automatico" => "Automático",
        "Backend" => "Motor",
        "File profilo" => "Ficheiro de perfil",
        "Carica profilo" => "Carregar perfil",
        "Esporta profilo" => "Exportar perfil",
        "Duplica" => "Duplicar",
        "Cronologia sessioni" => "Histórico de sessões",
        "Indietro" => "Voltar",
        "Ferma" => "Parar",
        "Arresto…" => "A parar…",
        "Arresto in corso…" => "A parar…",
        "Arresto in corso..." => "A parar...",
        "Connessione al backend…" => "A ligar ao motor…",
        "Completato" => "Concluído",
        "Fermato" => "Parado",
        "Hotkey globale: registrazione…" => "Atalho global: a registar…",
        "Hotkey globale non disponibile: {error}" => "Atalho global indisponível: {error}",
        "Nessuna sessione registrata" => "Nenhuma sessão registada",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Cliques: 0 · Tempo: 00:00 · Média: 0,0/s · Motor: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Cliques: 0  |  Tempo: 00:00  |  Média: 0.0/s  |  Motor: -"
        }
        "Partenza tra {seconds} s" => "A iniciar em {seconds} s",
        "Errore: {error}" => "Erro: {error}",
        "Impossibile avviare il thread dei click." => {
            "Não foi possível iniciar a thread de cliques."
        }
        "Profilo salvato: {path}" => "Perfil guardado: {path}",
        "Profilo caricato: {path}" => "Perfil carregado: {path}",
        "Profilo duplicato: {path}" => "Perfil duplicado: {path}",
        "Errore profilo: {error}" => "Erro de perfil: {error}",
        "Errore nel leggere la cronologia: {error}" => "Erro ao ler o histórico: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Introduza um intervalo válido (mínimo 1 ms)."
        }
        "Avvio..." => "A iniciar...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "O intervalo máximo deve ser igual ou superior ao intervalo mínimo."
        }
        "Rileva coordinate (3 s)" => "Capturar coordenadas (3 s)",
        "Anteprima" => "Pré-visualizar",
        "Inserisci il percorso di un file profilo." => {
            "Introduza o caminho de um ficheiro de perfil."
        }
        _ => return None,
    })
}

fn translate_nl(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Instellingen · AutoClick",
        "Controllo semplice, click precisi." => "Eenvoudige bediening, nauwkeurige klikken.",
        "Pronto" => "Gereed",
        "Avvia autoclicker" => "Autoclicker starten",
        "Impostazioni e profili…" => "Instellingen en profielen…",
        "Impostazioni" => "Instellingen",
        "Lingua" => "Taal",
        "Modalità scura" => "Donkere modus",
        "CONFIGURAZIONE" => "CONFIGURATIE",
        "Intervallo (ms)" => "Interval (ms)",
        "Intervallo tra i click (ms)" => "Klikinterval (ms)",
        "Intervallo massimo (ms)" => "Maximaal interval (ms)",
        "Numero di operazioni (0 = infinito)" => "Aantal bewerkingen (0 = onbeperkt)",
        "Pulsante" => "Muisknop",
        "Pulsante del mouse" => "Muisknop",
        "Sinistro" => "Links",
        "Centrale" => "Midden",
        "Destro" => "Rechts",
        "Singolo" => "Enkel",
        "Doppio" => "Dubbel",
        "Pressione prolungata" => "Lang indrukken",
        "Modalità" => "Modus",
        "Bilanciato" => "Gebalanceerd",
        "Precisione (più CPU)" => "Precisie (meer CPU)",
        "Timer" => "Timer",
        "Cursore attuale" => "Huidige cursor",
        "Coordinate fisse" => "Vaste coördinaten",
        "Posizione" => "Positie",
        "Coordinata X" => "X-coördinaat",
        "Coordinata Y" => "Y-coördinaat",
        "Coordinate X / Y" => "X- / Y-coördinaten",
        "Durata pressione (ms)" => "Indrukduur (ms)",
        "Ritardo avvio (ms)" => "Startvertraging (ms)",
        "Durata massima (ms)" => "Maximale duur (ms)",
        "Arresta al prossimo input fisico" => "Stoppen bij de volgende fysieke invoer",
        "Automatico" => "Automatisch",
        "Backend" => "Backend",
        "File profilo" => "Profielbestand",
        "Carica profilo" => "Profiel laden",
        "Esporta profilo" => "Profiel exporteren",
        "Duplica" => "Dupliceren",
        "Cronologia sessioni" => "Sessiegeschiedenis",
        "Indietro" => "Terug",
        "Ferma" => "Stoppen",
        "Arresto…" => "Bezig met stoppen…",
        "Arresto in corso…" => "Bezig met stoppen…",
        "Arresto in corso..." => "Bezig met stoppen...",
        "Connessione al backend…" => "Backend verbinden…",
        "Completato" => "Voltooid",
        "Fermato" => "Gestopt",
        "Hotkey globale: registrazione…" => "Globale sneltoets: registreren…",
        "Hotkey globale non disponibile: {error}" => "Globale sneltoets niet beschikbaar: {error}",
        "Nessuna sessione registrata" => "Geen sessies geregistreerd",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Klikken: 0 · Tijd: 00:00 · Snelheid: 0,0/s · Backend: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Klikken: 0  |  Tijd: 00:00  |  Snelheid: 0.0/s  |  Backend: -"
        }
        "Partenza tra {seconds} s" => "Start over {seconds} s",
        "Errore: {error}" => "Fout: {error}",
        "Impossibile avviare il thread dei click." => "Kan de klikthread niet starten.",
        "Profilo salvato: {path}" => "Profiel opgeslagen: {path}",
        "Profilo caricato: {path}" => "Profiel geladen: {path}",
        "Profilo duplicato: {path}" => "Profiel gedupliceerd: {path}",
        "Errore profilo: {error}" => "Profielfout: {error}",
        "Errore nel leggere la cronologia: {error}" => "Kan sessiegeschiedenis niet lezen: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Voer een geldig interval in (minimaal 1 ms)."
        }
        "Avvio..." => "Starten...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Het maximale interval moet minstens gelijk zijn aan het minimale interval."
        }
        "Rileva coordinate (3 s)" => "Coördinaten vastleggen (3 s)",
        "Anteprima" => "Voorbeeld",
        "Inserisci il percorso di un file profilo." => "Voer het pad van een profielbestand in.",
        _ => return None,
    })
}

fn translate_pl(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Ustawienia · AutoClick",
        "Controllo semplice, click precisi." => "Prosta obsługa, precyzyjne kliknięcia.",
        "Pronto" => "Gotowy",
        "Avvia autoclicker" => "Uruchom autoclicker",
        "Impostazioni e profili…" => "Ustawienia i profile…",
        "Impostazioni" => "Ustawienia",
        "Lingua" => "Język",
        "Modalità scura" => "Tryb ciemny",
        "CONFIGURAZIONE" => "KONFIGURACJA",
        "Intervallo (ms)" => "Interwał (ms)",
        "Intervallo tra i click (ms)" => "Interwał między kliknięciami (ms)",
        "Intervallo massimo (ms)" => "Maksymalny interwał (ms)",
        "Numero di operazioni (0 = infinito)" => "Liczba operacji (0 = nieskończona)",
        "Pulsante" => "Przycisk myszy",
        "Pulsante del mouse" => "Przycisk myszy",
        "Sinistro" => "Lewy",
        "Centrale" => "Środkowy",
        "Destro" => "Prawy",
        "Singolo" => "Pojedyncze",
        "Doppio" => "Podwójne",
        "Pressione prolungata" => "Przytrzymanie",
        "Modalità" => "Tryb",
        "Bilanciato" => "Zrównoważony",
        "Precisione (più CPU)" => "Precyzyjny (więcej CPU)",
        "Timer" => "Zegar",
        "Cursore attuale" => "Bieżący kursor",
        "Coordinate fisse" => "Stałe współrzędne",
        "Posizione" => "Pozycja",
        "Coordinata X" => "Współrzędna X",
        "Coordinata Y" => "Współrzędna Y",
        "Coordinate X / Y" => "Współrzędne X / Y",
        "Durata pressione (ms)" => "Czas przytrzymania (ms)",
        "Ritardo avvio (ms)" => "Opóźnienie startu (ms)",
        "Durata massima (ms)" => "Maksymalny czas (ms)",
        "Arresta al prossimo input fisico" => "Zatrzymaj przy następnej aktywności fizycznej",
        "Automatico" => "Automatyczny",
        "Backend" => "Silnik",
        "File profilo" => "Plik profilu",
        "Carica profilo" => "Wczytaj profil",
        "Esporta profilo" => "Eksportuj profil",
        "Duplica" => "Duplikuj",
        "Cronologia sessioni" => "Historia sesji",
        "Indietro" => "Wstecz",
        "Ferma" => "Zatrzymaj",
        "Arresto…" => "Zatrzymywanie…",
        "Arresto in corso…" => "Zatrzymywanie…",
        "Arresto in corso..." => "Zatrzymywanie...",
        "Connessione al backend…" => "Łączenie z silnikiem…",
        "Completato" => "Zakończono",
        "Fermato" => "Zatrzymano",
        "Hotkey globale: registrazione…" => "Globalny skrót: rejestrowanie…",
        "Hotkey globale non disponibile: {error}" => "Globalny skrót niedostępny: {error}",
        "Nessuna sessione registrata" => "Brak zapisanych sesji",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Kliknięcia: 0 · Czas: 00:00 · Średnia: 0,0/s · Silnik: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Kliknięcia: 0  |  Czas: 00:00  |  Średnia: 0.0/s  |  Silnik: -"
        }
        "Partenza tra {seconds} s" => "Start za {seconds} s",
        "Errore: {error}" => "Błąd: {error}",
        "Impossibile avviare il thread dei click." => "Nie można uruchomić wątku kliknięć.",
        "Profilo salvato: {path}" => "Zapisano profil: {path}",
        "Profilo caricato: {path}" => "Wczytano profil: {path}",
        "Profilo duplicato: {path}" => "Zduplikowano profil: {path}",
        "Errore profilo: {error}" => "Błąd profilu: {error}",
        "Errore nel leggere la cronologia: {error}" => "Błąd odczytu historii: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Wpisz prawidłowy interwał (minimum 1 ms)."
        }
        "Avvio..." => "Uruchamianie...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Maksymalny interwał musi być równy lub większy od minimalnego."
        }
        "Rileva coordinate (3 s)" => "Pobierz współrzędne (3 s)",
        "Anteprima" => "Podgląd",
        "Inserisci il percorso di un file profilo." => "Wpisz ścieżkę pliku profilu.",
        _ => return None,
    })
}

fn translate_ro(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Setări · AutoClick",
        "Controllo semplice, click precisi." => "Control simplu, clicuri precise.",
        "Pronto" => "Pregătit",
        "Avvia autoclicker" => "Pornește autoclicker",
        "Impostazioni e profili…" => "Setări și profiluri…",
        "Impostazioni" => "Setări",
        "Lingua" => "Limbă",
        "Modalità scura" => "Mod întunecat",
        "CONFIGURAZIONE" => "CONFIGURARE",
        "Intervallo (ms)" => "Interval (ms)",
        "Intervallo tra i click (ms)" => "Interval între clicuri (ms)",
        "Intervallo massimo (ms)" => "Interval maxim (ms)",
        "Numero di operazioni (0 = infinito)" => "Număr de operații (0 = infinit)",
        "Pulsante" => "Buton mouse",
        "Pulsante del mouse" => "Butonul mouse-ului",
        "Sinistro" => "Stânga",
        "Centrale" => "Mijloc",
        "Destro" => "Dreapta",
        "Singolo" => "Simplu",
        "Doppio" => "Dublu",
        "Pressione prolungata" => "Apăsare lungă",
        "Modalità" => "Mod",
        "Bilanciato" => "Echilibrat",
        "Precisione (più CPU)" => "Precizie (mai mult CPU)",
        "Timer" => "Temporizator",
        "Cursore attuale" => "Cursor curent",
        "Coordinate fisse" => "Coordonate fixe",
        "Posizione" => "Poziție",
        "Coordinata X" => "Coordonata X",
        "Coordinata Y" => "Coordonata Y",
        "Coordinate X / Y" => "Coordonate X / Y",
        "Durata pressione (ms)" => "Durată apăsare (ms)",
        "Ritardo avvio (ms)" => "Întârziere pornire (ms)",
        "Durata massima (ms)" => "Durată maximă (ms)",
        "Arresta al prossimo input fisico" => "Oprește la următoarea acțiune fizică",
        "Automatico" => "Automat",
        "Backend" => "Motor",
        "File profilo" => "Fișier profil",
        "Carica profilo" => "Încarcă profil",
        "Esporta profilo" => "Exportă profil",
        "Duplica" => "Duplică",
        "Cronologia sessioni" => "Istoric sesiuni",
        "Indietro" => "Înapoi",
        "Ferma" => "Oprește",
        "Arresto…" => "Se oprește…",
        "Arresto in corso…" => "Se oprește…",
        "Arresto in corso..." => "Se oprește...",
        "Connessione al backend…" => "Conectare la motor…",
        "Completato" => "Finalizat",
        "Fermato" => "Oprit",
        "Hotkey globale: registrazione…" => "Scurtătură globală: înregistrare…",
        "Hotkey globale non disponibile: {error}" => "Scurtătură globală indisponibilă: {error}",
        "Nessuna sessione registrata" => "Nicio sesiune înregistrată",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Clicuri: 0 · Timp: 00:00 · Medie: 0,0/s · Motor: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Clicuri: 0  |  Timp: 00:00  |  Medie: 0.0/s  |  Motor: -"
        }
        "Partenza tra {seconds} s" => "Pornire în {seconds} s",
        "Errore: {error}" => "Eroare: {error}",
        "Impossibile avviare il thread dei click." => "Nu s-a putut porni firul de clicuri.",
        "Profilo salvato: {path}" => "Profil salvat: {path}",
        "Profilo caricato: {path}" => "Profil încărcat: {path}",
        "Profilo duplicato: {path}" => "Profil duplicat: {path}",
        "Errore profilo: {error}" => "Eroare profil: {error}",
        "Errore nel leggere la cronologia: {error}" => "Eroare la citirea istoricului: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Introdu un interval valid (minim 1 ms)."
        }
        "Avvio..." => "Se pornește...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Intervalul maxim trebuie să fie egal sau mai mare decât intervalul minim."
        }
        "Rileva coordinate (3 s)" => "Captează coordonatele (3 s)",
        "Anteprima" => "Previzualizare",
        "Inserisci il percorso di un file profilo." => "Introduceți calea unui fișier de profil.",
        _ => return None,
    })
}

fn translate_cs(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Nastavení · AutoClick",
        "Controllo semplice, click precisi." => "Jednoduché ovládání, přesné kliknutí.",
        "Pronto" => "Připraveno",
        "Avvia autoclicker" => "Spustit autoclicker",
        "Impostazioni e profili…" => "Nastavení a profily…",
        "Impostazioni" => "Nastavení",
        "Lingua" => "Jazyk",
        "Modalità scura" => "Tmavý režim",
        "CONFIGURAZIONE" => "KONFIGURACE",
        "Intervallo (ms)" => "Interval (ms)",
        "Intervallo tra i click (ms)" => "Interval mezi kliknutími (ms)",
        "Intervallo massimo (ms)" => "Maximální interval (ms)",
        "Numero di operazioni (0 = infinito)" => "Počet operací (0 = nekonečno)",
        "Pulsante" => "Tlačítko myši",
        "Pulsante del mouse" => "Tlačítko myši",
        "Sinistro" => "Levé",
        "Centrale" => "Prostřední",
        "Destro" => "Pravé",
        "Singolo" => "Jednoduché",
        "Doppio" => "Dvojité",
        "Pressione prolungata" => "Dlouhé stisknutí",
        "Modalità" => "Režim",
        "Bilanciato" => "Vyvážený",
        "Precisione (più CPU)" => "Přesnost (vyšší CPU)",
        "Timer" => "Časovač",
        "Cursore attuale" => "Aktuální kurzor",
        "Coordinate fisse" => "Pevné souřadnice",
        "Posizione" => "Pozice",
        "Coordinata X" => "Souřadnice X",
        "Coordinata Y" => "Souřadnice Y",
        "Coordinate X / Y" => "Souřadnice X / Y",
        "Durata pressione (ms)" => "Doba stisku (ms)",
        "Ritardo avvio (ms)" => "Zpoždění startu (ms)",
        "Durata massima (ms)" => "Maximální doba (ms)",
        "Arresta al prossimo input fisico" => "Zastavit při dalším fyzickém vstupu",
        "Automatico" => "Automaticky",
        "Backend" => "Backend",
        "File profilo" => "Soubor profilu",
        "Carica profilo" => "Načíst profil",
        "Esporta profilo" => "Exportovat profil",
        "Duplica" => "Duplikovat",
        "Cronologia sessioni" => "Historie relací",
        "Indietro" => "Zpět",
        "Ferma" => "Zastavit",
        "Arresto…" => "Zastavování…",
        "Arresto in corso…" => "Zastavování…",
        "Arresto in corso..." => "Zastavování...",
        "Connessione al backend…" => "Připojování k backendu…",
        "Completato" => "Dokončeno",
        "Fermato" => "Zastaveno",
        "Hotkey globale: registrazione…" => "Globální zkratka: registrace…",
        "Hotkey globale non disponibile: {error}" => "Globální zkratka nedostupná: {error}",
        "Nessuna sessione registrata" => "Žádné zaznamenané relace",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Kliknutí: 0 · Čas: 00:00 · Rychlost: 0,0/s · Backend: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Kliknutí: 0  |  Čas: 00:00  |  Rychlost: 0.0/s  |  Backend: -"
        }
        "Partenza tra {seconds} s" => "Start za {seconds} s",
        "Errore: {error}" => "Chyba: {error}",
        "Impossibile avviare il thread dei click." => "Nepodařilo se spustit vlákno klikání.",
        "Profilo salvato: {path}" => "Profil uložen: {path}",
        "Profilo caricato: {path}" => "Profil načten: {path}",
        "Profilo duplicato: {path}" => "Profil duplikován: {path}",
        "Errore profilo: {error}" => "Chyba profilu: {error}",
        "Errore nel leggere la cronologia: {error}" => "Chyba při čtení historie: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Zadejte platný interval (minimálně 1 ms)."
        }
        "Avvio..." => "Spouštění...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Maximální interval musí být stejný nebo větší než minimální."
        }
        "Rileva coordinate (3 s)" => "Zachytit souřadnice (3 s)",
        "Anteprima" => "Náhled",
        "Inserisci il percorso di un file profilo." => "Zadejte cestu k souboru profilu.",
        _ => return None,
    })
}

fn translate_sk(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Nastavenia · AutoClick",
        "Controllo semplice, click precisi." => "Jednoduché ovládanie, presné kliknutia.",
        "Pronto" => "Pripravené",
        "Avvia autoclicker" => "Spustiť autoclicker",
        "Impostazioni e profili…" => "Nastavenia a profily…",
        "Impostazioni" => "Nastavenia",
        "Lingua" => "Jazyk",
        "Modalità scura" => "Tmavý režim",
        "CONFIGURAZIONE" => "KONFIGURÁCIA",
        "Intervallo (ms)" => "Interval (ms)",
        "Intervallo tra i click (ms)" => "Interval medzi kliknutiami (ms)",
        "Intervallo massimo (ms)" => "Maximálny interval (ms)",
        "Numero di operazioni (0 = infinito)" => "Počet operácií (0 = nekonečno)",
        "Pulsante" => "Tlačidlo myši",
        "Pulsante del mouse" => "Tlačidlo myši",
        "Sinistro" => "Ľavé",
        "Centrale" => "Stredné",
        "Destro" => "Pravé",
        "Singolo" => "Jednoduché",
        "Doppio" => "Dvojité",
        "Pressione prolungata" => "Dlhé stlačenie",
        "Modalità" => "Režim",
        "Bilanciato" => "Vyvážený",
        "Precisione (più CPU)" => "Presnosť (viac CPU)",
        "Timer" => "Časovač",
        "Cursore attuale" => "Aktuálny kurzor",
        "Coordinate fisse" => "Pevné súradnice",
        "Posizione" => "Pozícia",
        "Coordinata X" => "Súradnica X",
        "Coordinata Y" => "Súradnica Y",
        "Coordinate X / Y" => "Súradnice X / Y",
        "Durata pressione (ms)" => "Dĺžka stlačenia (ms)",
        "Ritardo avvio (ms)" => "Oneskorenie spustenia (ms)",
        "Durata massima (ms)" => "Maximálna dĺžka (ms)",
        "Arresta al prossimo input fisico" => "Zastaviť pri ďalšom fyzickom vstupe",
        "Automatico" => "Automaticky",
        "Backend" => "Backend",
        "File profilo" => "Súbor profilu",
        "Carica profilo" => "Načítať profil",
        "Esporta profilo" => "Exportovať profil",
        "Duplica" => "Duplikovať",
        "Cronologia sessioni" => "História relácií",
        "Indietro" => "Späť",
        "Ferma" => "Zastaviť",
        "Arresto…" => "Zastavuje sa…",
        "Arresto in corso…" => "Zastavuje sa…",
        "Arresto in corso..." => "Zastavuje sa...",
        "Connessione al backend…" => "Pripája sa k backendu…",
        "Completato" => "Dokončené",
        "Fermato" => "Zastavené",
        "Hotkey globale: registrazione…" => "Globálna skratka: registrácia…",
        "Hotkey globale non disponibile: {error}" => "Globálna skratka nedostupná: {error}",
        "Nessuna sessione registrata" => "Žiadne zaznamenané relácie",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Kliknutia: 0 · Čas: 00:00 · Rýchlosť: 0,0/s · Backend: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Kliknutia: 0  |  Čas: 00:00  |  Rýchlosť: 0.0/s  |  Backend: -"
        }
        "Partenza tra {seconds} s" => "Štart za {seconds} s",
        "Errore: {error}" => "Chyba: {error}",
        "Impossibile avviare il thread dei click." => "Nepodarilo sa spustiť vlákno kliknutia.",
        "Profilo salvato: {path}" => "Profil uložený: {path}",
        "Profilo caricato: {path}" => "Profil načítaný: {path}",
        "Profilo duplicato: {path}" => "Profil duplikovaný: {path}",
        "Errore profilo: {error}" => "Chyba profilu: {error}",
        "Errore nel leggere la cronologia: {error}" => "Chyba pri čítaní histórie: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Zadajte platný interval (minimálne 1 ms)."
        }
        "Avvio..." => "Spúšťa sa...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Maximálny interval musí byť rovnaký alebo väčší ako minimálny."
        }
        "Rileva coordinate (3 s)" => "Zachytiť súradnice (3 s)",
        "Anteprima" => "Náhľad",
        "Inserisci il percorso di un file profilo." => "Zadajte cestu k súboru profilu.",
        _ => return None,
    })
}

fn translate_hu(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Beállítások · AutoClick",
        "Controllo semplice, click precisi." => "Egyszerű vezérlés, pontos kattintások.",
        "Pronto" => "Kész",
        "Avvia autoclicker" => "Autoclicker indítása",
        "Impostazioni e profili…" => "Beállítások és profilok…",
        "Impostazioni" => "Beállítások",
        "Lingua" => "Nyelv",
        "Modalità scura" => "Sötét mód",
        "CONFIGURAZIONE" => "KONFIGURÁCIÓ",
        "Intervallo (ms)" => "Időköz (ms)",
        "Intervallo tra i click (ms)" => "Kattintások közötti időköz (ms)",
        "Intervallo massimo (ms)" => "Maximális időköz (ms)",
        "Numero di operazioni (0 = infinito)" => "Műveletek száma (0 = végtelen)",
        "Pulsante" => "Egérgomb",
        "Pulsante del mouse" => "Egérgomb",
        "Sinistro" => "Bal",
        "Centrale" => "Középső",
        "Destro" => "Jobb",
        "Singolo" => "Szimpla",
        "Doppio" => "Dupla",
        "Pressione prolungata" => "Hosszú lenyomás",
        "Modalità" => "Mód",
        "Bilanciato" => "Kiegyensúlyozott",
        "Precisione (più CPU)" => "Pontos (több CPU)",
        "Timer" => "Időzítő",
        "Cursore attuale" => "Jelenlegi kurzor",
        "Coordinate fisse" => "Rögzített koordináták",
        "Posizione" => "Pozíció",
        "Coordinata X" => "X koordináta",
        "Coordinata Y" => "Y koordináta",
        "Coordinate X / Y" => "X / Y koordináták",
        "Durata pressione (ms)" => "Lenyomás hossza (ms)",
        "Ritardo avvio (ms)" => "Indítási késleltetés (ms)",
        "Durata massima (ms)" => "Maximális időtartam (ms)",
        "Arresta al prossimo input fisico" => "Leállítás a következő fizikai bemenetnél",
        "Automatico" => "Automatikus",
        "Backend" => "Háttérrendszer",
        "File profilo" => "Profilfájl",
        "Carica profilo" => "Profil betöltése",
        "Esporta profilo" => "Profil exportálása",
        "Duplica" => "Duplikálás",
        "Cronologia sessioni" => "Munkamenet-előzmények",
        "Indietro" => "Vissza",
        "Ferma" => "Leállítás",
        "Arresto…" => "Leállítás…",
        "Arresto in corso…" => "Leállítás folyamatban…",
        "Arresto in corso..." => "Leállítás folyamatban...",
        "Connessione al backend…" => "Csatlakozás a háttérrendszerhez…",
        "Completato" => "Befejezve",
        "Fermato" => "Leállítva",
        "Hotkey globale: registrazione…" => "Globális gyorsbillentyű: regisztrálás…",
        "Hotkey globale non disponibile: {error}" => {
            "Globális gyorsbillentyű nem elérhető: {error}"
        }
        "Nessuna sessione registrata" => "Nincs rögzített munkamenet",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Kattintás: 0 · Idő: 00:00 · Átlag: 0,0/mp · Háttérrendszer: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Kattintás: 0  |  Idő: 00:00  |  Átlag: 0.0/mp  |  Háttérrendszer: -"
        }
        "Partenza tra {seconds} s" => "Indulás {seconds} mp múlva",
        "Errore: {error}" => "Hiba: {error}",
        "Impossibile avviare il thread dei click." => {
            "Nem sikerült elindítani a kattintási szálat."
        }
        "Profilo salvato: {path}" => "Profil mentve: {path}",
        "Profilo caricato: {path}" => "Profil betöltve: {path}",
        "Profilo duplicato: {path}" => "Profil duplikálva: {path}",
        "Errore profilo: {error}" => "Profilhiba: {error}",
        "Errore nel leggere la cronologia: {error}" => "Hiba az előzmények olvasásakor: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Adjon meg érvényes időközt (minimum 1 ms)."
        }
        "Avvio..." => "Indítás...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "A maximális időköznek nagyobbnak vagy egyenlőnek kell lennie a minimálisnál."
        }
        "Rileva coordinate (3 s)" => "Koordináták rögzítése (3 mp)",
        "Anteprima" => "Előnézet",
        "Inserisci il percorso di un file profilo." => "Adja meg a profilfájl elérési útját.",
        _ => return None,
    })
}

fn translate_sv(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Inställningar · AutoClick",
        "Controllo semplice, click precisi." => "Enkel kontroll, exakta klick.",
        "Pronto" => "Redo",
        "Avvia autoclicker" => "Starta autoclicker",
        "Impostazioni e profili…" => "Inställningar och profiler…",
        "Impostazioni" => "Inställningar",
        "Lingua" => "Språk",
        "Modalità scura" => "Mörkt läge",
        "CONFIGURAZIONE" => "KONFIGURATION",
        "Intervallo (ms)" => "Intervall (ms)",
        "Intervallo tra i click (ms)" => "Klickintervall (ms)",
        "Intervallo massimo (ms)" => "Maximalt intervall (ms)",
        "Numero di operazioni (0 = infinito)" => "Antal åtgärder (0 = oändligt)",
        "Pulsante" => "Musknapp",
        "Pulsante del mouse" => "Musknapp",
        "Sinistro" => "Vänster",
        "Centrale" => "Mitten",
        "Destro" => "Höger",
        "Singolo" => "Enkel",
        "Doppio" => "Dubbel",
        "Pressione prolungata" => "Långt tryck",
        "Modalità" => "Läge",
        "Bilanciato" => "Balanserad",
        "Precisione (più CPU)" => "Precision (mer CPU)",
        "Timer" => "Timer",
        "Cursore attuale" => "Nuvarande markör",
        "Coordinate fisse" => "Fasta koordinater",
        "Posizione" => "Position",
        "Coordinata X" => "X-koordinat",
        "Coordinata Y" => "Y-koordinat",
        "Coordinate X / Y" => "X- / Y-koordinater",
        "Durata pressione (ms)" => "Trycklängd (ms)",
        "Ritardo avvio (ms)" => "Startfördröjning (ms)",
        "Durata massima (ms)" => "Maximal varaktighet (ms)",
        "Arresta al prossimo input fisico" => "Stoppa vid nästa fysiska inmatning",
        "Automatico" => "Automatisk",
        "Backend" => "Backend",
        "File profilo" => "Profilfil",
        "Carica profilo" => "Ladda profil",
        "Esporta profilo" => "Exportera profil",
        "Duplica" => "Duplicera",
        "Cronologia sessioni" => "Sessionshistorik",
        "Indietro" => "Tillbaka",
        "Ferma" => "Stoppa",
        "Arresto…" => "Stoppar…",
        "Arresto in corso…" => "Stoppar…",
        "Arresto in corso..." => "Stoppar...",
        "Connessione al backend…" => "Ansluter till backend…",
        "Completato" => "Slutförd",
        "Fermato" => "Stoppad",
        "Hotkey globale: registrazione…" => "Global snabbtangent: registrerar…",
        "Hotkey globale non disponibile: {error}" => {
            "Global snabbtangent inte tillgänglig: {error}"
        }
        "Nessuna sessione registrata" => "Inga sessioner registrerade",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Klick: 0 · Tid: 00:00 · Snitt: 0,0/s · Backend: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Klick: 0  |  Tid: 00:00  |  Snitt: 0.0/s  |  Backend: -"
        }
        "Partenza tra {seconds} s" => "Startar om {seconds} s",
        "Errore: {error}" => "Fel: {error}",
        "Impossibile avviare il thread dei click." => "Kunde inte starta klicktråden.",
        "Profilo salvato: {path}" => "Profil sparad: {path}",
        "Profilo caricato: {path}" => "Profil laddad: {path}",
        "Profilo duplicato: {path}" => "Profil duplicerad: {path}",
        "Errore profilo: {error}" => "Profilfel: {error}",
        "Errore nel leggere la cronologia: {error}" => "Kunde inte läsa historiken: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Ange ett giltigt intervall (minst 1 ms)."
        }
        "Avvio..." => "Startar...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Det maximala intervallet måste vara minst lika stort som det minimala."
        }
        "Rileva coordinate (3 s)" => "Hämta koordinater (3 s)",
        "Anteprima" => "Förhandsvisning",
        "Inserisci il percorso di un file profilo." => "Ange sökvägen till en profilfil.",
        _ => return None,
    })
}

fn translate_no(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Innstillinger · AutoClick",
        "Controllo semplice, click precisi." => "Enkel kontroll, presise klikk.",
        "Pronto" => "Klar",
        "Avvia autoclicker" => "Start autoclicker",
        "Impostazioni e profili…" => "Innstillinger og profiler…",
        "Impostazioni" => "Innstillinger",
        "Lingua" => "Språk",
        "Modalità scura" => "Mørk modus",
        "CONFIGURAZIONE" => "KONFIGURASJON",
        "Intervallo (ms)" => "Intervall (ms)",
        "Intervallo tra i click (ms)" => "Klikkintervall (ms)",
        "Intervallo massimo (ms)" => "Maksimalt intervall (ms)",
        "Numero di operazioni (0 = infinito)" => "Antall handlinger (0 = uendelig)",
        "Pulsante" => "Museknapp",
        "Pulsante del mouse" => "Museknapp",
        "Sinistro" => "Venstre",
        "Centrale" => "Midtre",
        "Destro" => "Høyre",
        "Singolo" => "Enkelt",
        "Doppio" => "Dobbelt",
        "Pressione prolungata" => "Langt trykk",
        "Modalità" => "Modus",
        "Bilanciato" => "Balansert",
        "Precisione (più CPU)" => "Presisjon (mer CPU)",
        "Timer" => "Tidtaker",
        "Cursore attuale" => "Nåværende peker",
        "Coordinate fisse" => "Faste koordinater",
        "Posizione" => "Posisjon",
        "Coordinata X" => "X-koordinat",
        "Coordinata Y" => "Y-koordinat",
        "Coordinate X / Y" => "X- / Y-koordinater",
        "Durata pressione (ms)" => "Trykkvarighet (ms)",
        "Ritardo avvio (ms)" => "Startforsinkelse (ms)",
        "Durata massima (ms)" => "Maksimal varighet (ms)",
        "Arresta al prossimo input fisico" => "Stopp ved neste fysiske inndata",
        "Automatico" => "Automatisk",
        "Backend" => "Backend",
        "File profilo" => "Profilfil",
        "Carica profilo" => "Last inn profil",
        "Esporta profilo" => "Eksporter profil",
        "Duplica" => "Dupliser",
        "Cronologia sessioni" => "Økthistorikk",
        "Indietro" => "Tilbake",
        "Ferma" => "Stopp",
        "Arresto…" => "Stopper…",
        "Arresto in corso…" => "Stopper…",
        "Arresto in corso..." => "Stopper...",
        "Connessione al backend…" => "Kobler til backend…",
        "Completato" => "Fullført",
        "Fermato" => "Stoppet",
        "Hotkey globale: registrazione…" => "Global hurtigtast: registrerer…",
        "Hotkey globale non disponibile: {error}" => "Global hurtigtast ikke tilgjengelig: {error}",
        "Nessuna sessione registrata" => "Ingen økter registrert",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Klikk: 0 · Tid: 00:00 · Snitt: 0,0/s · Backend: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Klikk: 0  |  Tid: 00:00  |  Snitt: 0.0/s  |  Backend: -"
        }
        "Partenza tra {seconds} s" => "Starter om {seconds} s",
        "Errore: {error}" => "Feil: {error}",
        "Impossibile avviare il thread dei click." => "Kunne ikke starte klikktråden.",
        "Profilo salvato: {path}" => "Profil lagret: {path}",
        "Profilo caricato: {path}" => "Profil lastet: {path}",
        "Profilo duplicato: {path}" => "Profil duplisert: {path}",
        "Errore profilo: {error}" => "Profilfeil: {error}",
        "Errore nel leggere la cronologia: {error}" => "Kunne ikke lese historikk: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Skriv inn et gyldig intervall (minimum 1 ms)."
        }
        "Avvio..." => "Starter...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Maksimalt intervall må være minst like stort som minimalt intervall."
        }
        "Rileva coordinate (3 s)" => "Hent koordinater (3 s)",
        "Anteprima" => "Forhåndsvisning",
        "Inserisci il percorso di un file profilo." => "Skriv inn banen til en profilfil.",
        _ => return None,
    })
}

fn translate_da(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Indstillinger · AutoClick",
        "Controllo semplice, click precisi." => "Enkel styring, præcise klik.",
        "Pronto" => "Klar",
        "Avvia autoclicker" => "Start autoclicker",
        "Impostazioni e profili…" => "Indstillinger og profiler…",
        "Impostazioni" => "Indstillinger",
        "Lingua" => "Sprog",
        "Modalità scura" => "Mørk tilstand",
        "CONFIGURAZIONE" => "KONFIGURATION",
        "Intervallo (ms)" => "Interval (ms)",
        "Intervallo tra i click (ms)" => "Klikinterval (ms)",
        "Intervallo massimo (ms)" => "Maksimalt interval (ms)",
        "Numero di operazioni (0 = infinito)" => "Antal handlinger (0 = uendelig)",
        "Pulsante" => "Museknap",
        "Pulsante del mouse" => "Museknap",
        "Sinistro" => "Venstre",
        "Centrale" => "Midterste",
        "Destro" => "Højre",
        "Singolo" => "Enkelt",
        "Doppio" => "Dobbelt",
        "Pressione prolungata" => "Langt tryk",
        "Modalità" => "Tilstand",
        "Bilanciato" => "Balanceret",
        "Precisione (più CPU)" => "Præcision (mere CPU)",
        "Timer" => "Timer",
        "Cursore attuale" => "Nuværende markør",
        "Coordinate fisse" => "Faste koordinater",
        "Posizione" => "Position",
        "Coordinata X" => "X-koordinat",
        "Coordinata Y" => "Y-koordinat",
        "Coordinate X / Y" => "X- / Y-koordinater",
        "Durata pressione (ms)" => "Trykvarighed (ms)",
        "Ritardo avvio (ms)" => "Startforsinkelse (ms)",
        "Durata massima (ms)" => "Maksimal varighed (ms)",
        "Arresta al prossimo input fisico" => "Stop ved næste fysiske input",
        "Automatico" => "Automatisk",
        "Backend" => "Backend",
        "File profilo" => "Profilfil",
        "Carica profilo" => "Indlæs profil",
        "Esporta profilo" => "Eksportér profil",
        "Duplica" => "Duplikér",
        "Cronologia sessioni" => "Sessionshistorik",
        "Indietro" => "Tilbage",
        "Ferma" => "Stop",
        "Arresto…" => "Stopper…",
        "Arresto in corso…" => "Stopper…",
        "Arresto in corso..." => "Stopper...",
        "Connessione al backend…" => "Forbinder til backend…",
        "Completato" => "Fuldført",
        "Fermato" => "Stoppet",
        "Hotkey globale: registrazione…" => "Global genvej: registrerer…",
        "Hotkey globale non disponibile: {error}" => "Global genvej ikke tilgængelig: {error}",
        "Nessuna sessione registrata" => "Ingen sessioner registreret",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Klik: 0 · Tid: 00:00 · Gns.: 0,0/s · Backend: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Klik: 0  |  Tid: 00:00  |  Gns.: 0.0/s  |  Backend: -"
        }
        "Partenza tra {seconds} s" => "Starter om {seconds} s",
        "Errore: {error}" => "Fejl: {error}",
        "Impossibile avviare il thread dei click." => "Kunne ikke starte kliktråden.",
        "Profilo salvato: {path}" => "Profil gemt: {path}",
        "Profilo caricato: {path}" => "Profil indlæst: {path}",
        "Profilo duplicato: {path}" => "Profil duplikeret: {path}",
        "Errore profilo: {error}" => "Profilfejl: {error}",
        "Errore nel leggere la cronologia: {error}" => "Kunne ikke læse historik: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Indtast et gyldigt interval (mindst 1 ms)."
        }
        "Avvio..." => "Starter...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Maksimumintervallet skal være mindst lige så stort som minimumsintervallet."
        }
        "Rileva coordinate (3 s)" => "Hent koordinater (3 s)",
        "Anteprima" => "Forhåndsvisning",
        "Inserisci il percorso di un file profilo." => "Indtast stien til en profilfil.",
        _ => return None,
    })
}

fn translate_fi(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Asetukset · AutoClick",
        "Controllo semplice, click precisi." => "Helppo hallinta, tarkat napsautukset.",
        "Pronto" => "Valmis",
        "Avvia autoclicker" => "Käynnistä autoclicker",
        "Impostazioni e profili…" => "Asetukset ja profiilit…",
        "Impostazioni" => "Asetukset",
        "Lingua" => "Kieli",
        "Modalità scura" => "Tumma tila",
        "CONFIGURAZIONE" => "MÄÄRITYKSET",
        "Intervallo (ms)" => "Väli (ms)",
        "Intervallo tra i click (ms)" => "Napsautusväli (ms)",
        "Intervallo massimo (ms)" => "Enimmäisväli (ms)",
        "Numero di operazioni (0 = infinito)" => "Toimintojen määrä (0 = loputon)",
        "Pulsante" => "Hiiren painike",
        "Pulsante del mouse" => "Hiiren painike",
        "Sinistro" => "Vasen",
        "Centrale" => "Keski",
        "Destro" => "Oikea",
        "Singolo" => "Yksi",
        "Doppio" => "Kaksois",
        "Pressione prolungata" => "Pitkä painallus",
        "Modalità" => "Tila",
        "Bilanciato" => "Tasapainotettu",
        "Precisione (più CPU)" => "Tarkka (enemmän CPU:ta)",
        "Timer" => "Ajastin",
        "Cursore attuale" => "Nykyinen osoitin",
        "Coordinate fisse" => "Kiinteät koordinaatit",
        "Posizione" => "Sijainti",
        "Coordinata X" => "X-koordinaatti",
        "Coordinata Y" => "Y-koordinaatti",
        "Coordinate X / Y" => "X- / Y-koordinaatit",
        "Durata pressione (ms)" => "Painalluksen kesto (ms)",
        "Ritardo avvio (ms)" => "Käynnistysviive (ms)",
        "Durata massima (ms)" => "Enimmäiskesto (ms)",
        "Arresta al prossimo input fisico" => "Pysäytä seuraavasta fyysisestä syötteestä",
        "Automatico" => "Automaattinen",
        "Backend" => "Taustajärjestelmä",
        "File profilo" => "Profiilitiedosto",
        "Carica profilo" => "Lataa profiili",
        "Esporta profilo" => "Vie profiili",
        "Duplica" => "Monista",
        "Cronologia sessioni" => "Istuntohistoria",
        "Indietro" => "Takaisin",
        "Ferma" => "Pysäytä",
        "Arresto…" => "Pysäytetään…",
        "Arresto in corso…" => "Pysäytetään…",
        "Arresto in corso..." => "Pysäytetään...",
        "Connessione al backend…" => "Yhdistetään taustajärjestelmään…",
        "Completato" => "Valmis",
        "Fermato" => "Pysäytetty",
        "Hotkey globale: registrazione…" => "Yleinen pikanäppäin: rekisteröidään…",
        "Hotkey globale non disponibile: {error}" => {
            "Yleinen pikanäppäin ei ole käytettävissä: {error}"
        }
        "Nessuna sessione registrata" => "Ei tallennettuja istuntoja",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Napsautukset: 0 · Aika: 00:00 · Keskiarvo: 0,0/s · Tausta: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Napsautukset: 0  |  Aika: 00:00  |  Keskiarvo: 0.0/s  |  Tausta: -"
        }
        "Partenza tra {seconds} s" => "Käynnistyy {seconds} s kuluttua",
        "Errore: {error}" => "Virhe: {error}",
        "Impossibile avviare il thread dei click." => "Napsautussäiettä ei voitu käynnistää.",
        "Profilo salvato: {path}" => "Profiili tallennettu: {path}",
        "Profilo caricato: {path}" => "Profiili ladattu: {path}",
        "Profilo duplicato: {path}" => "Profiili monistettu: {path}",
        "Errore profilo: {error}" => "Profiilivirhe: {error}",
        "Errore nel leggere la cronologia: {error}" => "Virhe historian lukemisessa: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Anna kelvollinen väli (vähintään 1 ms)."
        }
        "Avvio..." => "Käynnistetään...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Enimmäisvälin on oltava vähintään yhtä suuri kuin vähimmäisvälin."
        }
        "Rileva coordinate (3 s)" => "Poimi koordinaatit (3 s)",
        "Anteprima" => "Esikatselu",
        "Inserisci il percorso di un file profilo." => "Anna profiilitiedoston polku.",
        _ => return None,
    })
}

fn translate_ca(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Configuració · AutoClick",
        "Controllo semplice, click precisi." => "Control senzill, clics precisos.",
        "Pronto" => "Preparat",
        "Avvia autoclicker" => "Inicia l’autoclicker",
        "Impostazioni e profili…" => "Configuració i perfils…",
        "Impostazioni" => "Configuració",
        "Lingua" => "Idioma",
        "Modalità scura" => "Mode fosc",
        "CONFIGURAZIONE" => "CONFIGURACIÓ",
        "Intervallo (ms)" => "Interval (ms)",
        "Intervallo tra i click (ms)" => "Interval entre clics (ms)",
        "Intervallo massimo (ms)" => "Interval màxim (ms)",
        "Numero di operazioni (0 = infinito)" => "Nombre d’operacions (0 = infinit)",
        "Pulsante" => "Botó del ratolí",
        "Pulsante del mouse" => "Botó del ratolí",
        "Sinistro" => "Esquerre",
        "Centrale" => "Central",
        "Destro" => "Dret",
        "Singolo" => "Simple",
        "Doppio" => "Doble",
        "Pressione prolungata" => "Pulsació llarga",
        "Modalità" => "Mode",
        "Bilanciato" => "Equilibrat",
        "Precisione (più CPU)" => "Precisió (més CPU)",
        "Timer" => "Temporitzador",
        "Cursore attuale" => "Cursor actual",
        "Coordinate fisse" => "Coordenades fixes",
        "Posizione" => "Posició",
        "Coordinata X" => "Coordenada X",
        "Coordinata Y" => "Coordenada Y",
        "Coordinate X / Y" => "Coordenades X / Y",
        "Durata pressione (ms)" => "Durada de pulsació (ms)",
        "Ritardo avvio (ms)" => "Retard d’inici (ms)",
        "Durata massima (ms)" => "Durada màxima (ms)",
        "Arresta al prossimo input fisico" => "Atura en la propera entrada física",
        "Automatico" => "Automàtic",
        "Backend" => "Motor",
        "File profilo" => "Fitxer de perfil",
        "Carica profilo" => "Carrega perfil",
        "Esporta profilo" => "Exporta perfil",
        "Duplica" => "Duplica",
        "Cronologia sessioni" => "Historial de sessions",
        "Indietro" => "Enrere",
        "Ferma" => "Atura",
        "Arresto…" => "Aturant…",
        "Arresto in corso…" => "Aturant…",
        "Arresto in corso..." => "Aturant...",
        "Connessione al backend…" => "Connectant al motor…",
        "Completato" => "Completat",
        "Fermato" => "Aturat",
        "Hotkey globale: registrazione…" => "Drecera global: registrant…",
        "Hotkey globale non disponibile: {error}" => "Drecera global no disponible: {error}",
        "Nessuna sessione registrata" => "Cap sessió registrada",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Clics: 0 · Temps: 00:00 · Mitjana: 0,0/s · Motor: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Clics: 0  |  Temps: 00:00  |  Mitjana: 0.0/s  |  Motor: -"
        }
        "Partenza tra {seconds} s" => "Inici en {seconds} s",
        "Errore: {error}" => "Error: {error}",
        "Impossibile avviare il thread dei click." => "No s’ha pogut iniciar el fil de clics.",
        "Profilo salvato: {path}" => "Perfil desat: {path}",
        "Profilo caricato: {path}" => "Perfil carregat: {path}",
        "Profilo duplicato: {path}" => "Perfil duplicat: {path}",
        "Errore profilo: {error}" => "Error de perfil: {error}",
        "Errore nel leggere la cronologia: {error}" => "Error en llegir l’historial: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Introdueix un interval vàlid (mínim 1 ms)."
        }
        "Avvio..." => "Iniciant...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "L’interval màxim ha de ser igual o superior a l’interval mínim."
        }
        "Rileva coordinate (3 s)" => "Captura coordenades (3 s)",
        "Anteprima" => "Previsualització",
        "Inserisci il percorso di un file profilo." => "Introdueix el camí d’un fitxer de perfil.",
        _ => return None,
    })
}

fn translate_hr(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Postavke · AutoClick",
        "Controllo semplice, click precisi." => "Jednostavno upravljanje, precizni klikovi.",
        "Pronto" => "Spremno",
        "Avvia autoclicker" => "Pokreni autoclicker",
        "Impostazioni e profili…" => "Postavke i profili…",
        "Impostazioni" => "Postavke",
        "Lingua" => "Jezik",
        "Modalità scura" => "Tamni način",
        "CONFIGURAZIONE" => "KONFIGURACIJA",
        "Intervallo (ms)" => "Interval (ms)",
        "Intervallo tra i click (ms)" => "Interval između klikova (ms)",
        "Intervallo massimo (ms)" => "Maksimalni interval (ms)",
        "Numero di operazioni (0 = infinito)" => "Broj radnji (0 = beskonačno)",
        "Pulsante" => "Tipka miša",
        "Pulsante del mouse" => "Tipka miša",
        "Sinistro" => "Lijeva",
        "Centrale" => "Srednja",
        "Destro" => "Desna",
        "Singolo" => "Jednostruki",
        "Doppio" => "Dvostruki",
        "Pressione prolungata" => "Dugi pritisak",
        "Modalità" => "Način",
        "Bilanciato" => "Uravnoteženo",
        "Precisione (più CPU)" => "Preciznost (više CPU-a)",
        "Timer" => "Mjerač vremena",
        "Cursore attuale" => "Trenutni pokazivač",
        "Coordinate fisse" => "Fiksne koordinate",
        "Posizione" => "Položaj",
        "Coordinata X" => "X koordinata",
        "Coordinata Y" => "Y koordinata",
        "Coordinate X / Y" => "X / Y koordinate",
        "Durata pressione (ms)" => "Trajanje pritiska (ms)",
        "Ritardo avvio (ms)" => "Odgoda pokretanja (ms)",
        "Durata massima (ms)" => "Maksimalno trajanje (ms)",
        "Arresta al prossimo input fisico" => "Zaustavi pri sljedećem fizičkom unosu",
        "Automatico" => "Automatski",
        "Backend" => "Pozadina",
        "File profilo" => "Datoteka profila",
        "Carica profilo" => "Učitaj profil",
        "Esporta profilo" => "Izvezi profil",
        "Duplica" => "Dupliciraj",
        "Cronologia sessioni" => "Povijest sesija",
        "Indietro" => "Natrag",
        "Ferma" => "Zaustavi",
        "Arresto…" => "Zaustavljanje…",
        "Arresto in corso…" => "Zaustavljanje…",
        "Arresto in corso..." => "Zaustavljanje...",
        "Connessione al backend…" => "Povezivanje s pozadinom…",
        "Completato" => "Dovršeno",
        "Fermato" => "Zaustavljeno",
        "Hotkey globale: registrazione…" => "Globalni prečac: registracija…",
        "Hotkey globale non disponibile: {error}" => "Globalni prečac nije dostupan: {error}",
        "Nessuna sessione registrata" => "Nema zabilježenih sesija",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Klikovi: 0 · Vrijeme: 00:00 · Prosjek: 0,0/s · Pozadina: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Klikovi: 0  |  Vrijeme: 00:00  |  Prosjek: 0.0/s  |  Pozadina: -"
        }
        "Partenza tra {seconds} s" => "Pokretanje za {seconds} s",
        "Errore: {error}" => "Greška: {error}",
        "Impossibile avviare il thread dei click." => "Nije moguće pokrenuti nit klikova.",
        "Profilo salvato: {path}" => "Profil spremljen: {path}",
        "Profilo caricato: {path}" => "Profil učitan: {path}",
        "Profilo duplicato: {path}" => "Profil dupliciran: {path}",
        "Errore profilo: {error}" => "Greška profila: {error}",
        "Errore nel leggere la cronologia: {error}" => "Greška pri čitanju povijesti: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Unesite valjani interval (najmanje 1 ms)."
        }
        "Avvio..." => "Pokretanje...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Maksimalni interval mora biti jednak ili veći od minimalnog."
        }
        "Rileva coordinate (3 s)" => "Uhvati koordinate (3 s)",
        "Anteprima" => "Pregled",
        "Inserisci il percorso di un file profilo." => "Unesite putanju datoteke profila.",
        _ => return None,
    })
}

fn translate_tr(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Ayarlar · AutoClick",
        "Controllo semplice, click precisi." => "Basit kontrol, hassas tıklamalar.",
        "Pronto" => "Hazır",
        "Avvia autoclicker" => "Otomatik tıklayıcıyı başlat",
        "Impostazioni e profili…" => "Ayarlar ve profiller…",
        "Impostazioni" => "Ayarlar",
        "Lingua" => "Dil",
        "Modalità scura" => "Karanlık mod",
        "CONFIGURAZIONE" => "YAPILANDIRMA",
        "Intervallo (ms)" => "Aralık (ms)",
        "Intervallo tra i click (ms)" => "Tıklama aralığı (ms)",
        "Intervallo massimo (ms)" => "Maksimum aralık (ms)",
        "Numero di operazioni (0 = infinito)" => "İşlem sayısı (0 = sınırsız)",
        "Pulsante" => "Fare düğmesi",
        "Pulsante del mouse" => "Fare düğmesi",
        "Sinistro" => "Sol",
        "Centrale" => "Orta",
        "Destro" => "Sağ",
        "Singolo" => "Tekli",
        "Doppio" => "Çift",
        "Pressione prolungata" => "Uzun basma",
        "Modalità" => "Mod",
        "Bilanciato" => "Dengeli",
        "Precisione (più CPU)" => "Hassas (daha fazla CPU)",
        "Timer" => "Zamanlayıcı",
        "Cursore attuale" => "Mevcut imleç",
        "Coordinate fisse" => "Sabit koordinatlar",
        "Posizione" => "Konum",
        "Coordinata X" => "X koordinatı",
        "Coordinata Y" => "Y koordinatı",
        "Coordinate X / Y" => "X / Y koordinatları",
        "Durata pressione (ms)" => "Basma süresi (ms)",
        "Ritardo avvio (ms)" => "Başlangıç gecikmesi (ms)",
        "Durata massima (ms)" => "Maksimum süre (ms)",
        "Arresta al prossimo input fisico" => "Sonraki fiziksel girişte durdur",
        "Automatico" => "Otomatik",
        "Backend" => "Arka uç",
        "File profilo" => "Profil dosyası",
        "Carica profilo" => "Profil yükle",
        "Esporta profilo" => "Profili dışa aktar",
        "Duplica" => "Çoğalt",
        "Cronologia sessioni" => "Oturum geçmişi",
        "Indietro" => "Geri",
        "Ferma" => "Durdur",
        "Arresto…" => "Durduruluyor…",
        "Arresto in corso…" => "Durduruluyor…",
        "Arresto in corso..." => "Durduruluyor...",
        "Connessione al backend…" => "Arka uca bağlanılıyor…",
        "Completato" => "Tamamlandı",
        "Fermato" => "Durduruldu",
        "Hotkey globale: registrazione…" => "Genel kısayol: kaydediliyor…",
        "Hotkey globale non disponibile: {error}" => "Genel kısayol kullanılamıyor: {error}",
        "Nessuna sessione registrata" => "Kayıtlı oturum yok",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Tıklama: 0 · Süre: 00:00 · Ortalama: 0,0/sn · Arka uç: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Tıklama: 0  |  Süre: 00:00  |  Ortalama: 0.0/sn  |  Arka uç: -"
        }
        "Partenza tra {seconds} s" => "{seconds} sn içinde başlıyor",
        "Errore: {error}" => "Hata: {error}",
        "Impossibile avviare il thread dei click." => "Tıklama iş parçacığı başlatılamadı.",
        "Profilo salvato: {path}" => "Profil kaydedildi: {path}",
        "Profilo caricato: {path}" => "Profil yüklendi: {path}",
        "Profilo duplicato: {path}" => "Profil çoğaltıldı: {path}",
        "Errore profilo: {error}" => "Profil hatası: {error}",
        "Errore nel leggere la cronologia: {error}" => "Geçmiş okunurken hata: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => "Geçerli bir aralık girin (en az 1 ms).",
        "Avvio..." => "Başlatılıyor...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Maksimum aralık minimum aralığa eşit veya daha büyük olmalıdır."
        }
        "Rileva coordinate (3 s)" => "Koordinatları yakala (3 sn)",
        "Anteprima" => "Önizleme",
        "Inserisci il percorso di un file profilo." => "Bir profil dosyasının yolunu girin.",
        _ => return None,
    })
}

fn translate_el(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Ρυθμίσεις · AutoClick",
        "Controllo semplice, click precisi." => "Απλός έλεγχος, ακριβή κλικ.",
        "Pronto" => "Έτοιμο",
        "Avvia autoclicker" => "Έναρξη autoclicker",
        "Impostazioni e profili…" => "Ρυθμίσεις και προφίλ…",
        "Impostazioni" => "Ρυθμίσεις",
        "Lingua" => "Γλώσσα",
        "Modalità scura" => "Σκούρα λειτουργία",
        "CONFIGURAZIONE" => "ΔΙΑΜΟΡΦΩΣΗ",
        "Intervallo (ms)" => "Διάστημα (ms)",
        "Intervallo tra i click (ms)" => "Διάστημα μεταξύ κλικ (ms)",
        "Intervallo massimo (ms)" => "Μέγιστο διάστημα (ms)",
        "Numero di operazioni (0 = infinito)" => "Αριθμός ενεργειών (0 = άπειρο)",
        "Pulsante" => "Κουμπί ποντικιού",
        "Pulsante del mouse" => "Κουμπί ποντικιού",
        "Sinistro" => "Αριστερό",
        "Centrale" => "Μεσαίο",
        "Destro" => "Δεξί",
        "Singolo" => "Μονό",
        "Doppio" => "Διπλό",
        "Pressione prolungata" => "Παρατεταμένο πάτημα",
        "Modalità" => "Λειτουργία",
        "Bilanciato" => "Ισορροπημένο",
        "Precisione (più CPU)" => "Ακρίβεια (περισσότερη CPU)",
        "Timer" => "Χρονόμετρο",
        "Cursore attuale" => "Τρέχων δείκτης",
        "Coordinate fisse" => "Σταθερές συντεταγμένες",
        "Posizione" => "Θέση",
        "Coordinata X" => "Συντεταγμένη X",
        "Coordinata Y" => "Συντεταγμένη Y",
        "Coordinate X / Y" => "Συντεταγμένες X / Y",
        "Durata pressione (ms)" => "Διάρκεια πατήματος (ms)",
        "Ritardo avvio (ms)" => "Καθυστέρηση έναρξης (ms)",
        "Durata massima (ms)" => "Μέγιστη διάρκεια (ms)",
        "Arresta al prossimo input fisico" => "Διακοπή στην επόμενη φυσική είσοδο",
        "Automatico" => "Αυτόματο",
        "Backend" => "Μηχανισμός",
        "File profilo" => "Αρχείο προφίλ",
        "Carica profilo" => "Φόρτωση προφίλ",
        "Esporta profilo" => "Εξαγωγή προφίλ",
        "Duplica" => "Αντιγραφή",
        "Cronologia sessioni" => "Ιστορικό συνεδριών",
        "Indietro" => "Πίσω",
        "Ferma" => "Διακοπή",
        "Arresto…" => "Διακοπή…",
        "Arresto in corso…" => "Διακοπή σε εξέλιξη…",
        "Arresto in corso..." => "Διακοπή σε εξέλιξη...",
        "Connessione al backend…" => "Σύνδεση στον μηχανισμό…",
        "Completato" => "Ολοκληρώθηκε",
        "Fermato" => "Σταμάτησε",
        "Hotkey globale: registrazione…" => "Καθολική συντόμευση: εγγραφή…",
        "Hotkey globale non disponibile: {error}" => "Καθολική συντόμευση μη διαθέσιμη: {error}",
        "Nessuna sessione registrata" => "Δεν υπάρχουν καταγεγραμμένες συνεδρίες",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Κλικ: 0 · Χρόνος: 00:00 · Μέσος όρος: 0,0/δ · Μηχανισμός: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Κλικ: 0  |  Χρόνος: 00:00  |  Μέσος όρος: 0.0/δ  |  Μηχανισμός: -"
        }
        "Partenza tra {seconds} s" => "Έναρξη σε {seconds} δ",
        "Errore: {error}" => "Σφάλμα: {error}",
        "Impossibile avviare il thread dei click." => "Αδυναμία εκκίνησης νήματος κλικ.",
        "Profilo salvato: {path}" => "Το προφίλ αποθηκεύτηκε: {path}",
        "Profilo caricato: {path}" => "Το προφίλ φορτώθηκε: {path}",
        "Profilo duplicato: {path}" => "Το προφίλ αντιγράφηκε: {path}",
        "Errore profilo: {error}" => "Σφάλμα προφίλ: {error}",
        "Errore nel leggere la cronologia: {error}" => "Σφάλμα ανάγνωσης ιστορικού: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Εισαγάγετε έγκυρο διάστημα (τουλάχιστον 1 ms)."
        }
        "Avvio..." => "Εκκίνηση...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Το μέγιστο διάστημα πρέπει να είναι ίσο ή μεγαλύτερο από το ελάχιστο."
        }
        "Rileva coordinate (3 s)" => "Λήψη συντεταγμένων (3 δ)",
        "Anteprima" => "Προεπισκόπηση",
        "Inserisci il percorso di un file profilo." => {
            "Εισαγάγετε τη διαδρομή ενός αρχείου προφίλ."
        }
        _ => return None,
    })
}

fn translate_ru(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Настройки · AutoClick",
        "Controllo semplice, click precisi." => "Простое управление, точные клики.",
        "Pronto" => "Готово",
        "Avvia autoclicker" => "Запустить автокликер",
        "Impostazioni e profili…" => "Настройки и профили…",
        "Impostazioni" => "Настройки",
        "Lingua" => "Язык",
        "Modalità scura" => "Тёмная тема",
        "CONFIGURAZIONE" => "КОНФИГУРАЦИЯ",
        "Intervallo (ms)" => "Интервал (мс)",
        "Intervallo tra i click (ms)" => "Интервал между кликами (мс)",
        "Intervallo massimo (ms)" => "Макс. интервал (мс)",
        "Numero di operazioni (0 = infinito)" => "Число операций (0 = бесконечно)",
        "Pulsante" => "Кнопка мыши",
        "Pulsante del mouse" => "Кнопка мыши",
        "Sinistro" => "Левая",
        "Centrale" => "Средняя",
        "Destro" => "Правая",
        "Singolo" => "Одиночный",
        "Doppio" => "Двойной",
        "Pressione prolungata" => "Удержание",
        "Modalità" => "Режим",
        "Bilanciato" => "Сбалансированный",
        "Precisione (più CPU)" => "Точный (больше CPU)",
        "Timer" => "Таймер",
        "Cursore attuale" => "Текущий курсор",
        "Coordinate fisse" => "Фиксированные координаты",
        "Posizione" => "Позиция",
        "Coordinata X" => "Координата X",
        "Coordinata Y" => "Координата Y",
        "Coordinate X / Y" => "Координаты X / Y",
        "Durata pressione (ms)" => "Длительность нажатия (мс)",
        "Ritardo avvio (ms)" => "Задержка запуска (мс)",
        "Durata massima (ms)" => "Макс. длительность (мс)",
        "Arresta al prossimo input fisico" => "Остановить при физическом вводе",
        "Automatico" => "Автоматически",
        "Backend" => "Бэкенд",
        "File profilo" => "Файл профиля",
        "Carica profilo" => "Загрузить профиль",
        "Esporta profilo" => "Экспортировать профиль",
        "Duplica" => "Дублировать",
        "Cronologia sessioni" => "История сеансов",
        "Indietro" => "Назад",
        "Ferma" => "Остановить",
        "Arresto…" => "Остановка…",
        "Arresto in corso…" => "Остановка…",
        "Arresto in corso..." => "Остановка...",
        "Connessione al backend…" => "Подключение к бэкенду…",
        "Completato" => "Завершено",
        "Fermato" => "Остановлено",
        "Hotkey globale: registrazione…" => "Глобальная клавиша: регистрация…",
        "Hotkey globale non disponibile: {error}" => "Глобальная клавиша недоступна: {error}",
        "Nessuna sessione registrata" => "Нет записанных сеансов",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Клики: 0 · Время: 00:00 · Частота: 0,0/с · Бэкенд: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Клики: 0  |  Время: 00:00  |  Частота: 0.0/с  |  Бэкенд: -"
        }
        "Partenza tra {seconds} s" => "Старт через {seconds} с",
        "Errore: {error}" => "Ошибка: {error}",
        "Impossibile avviare il thread dei click." => "Не удалось запустить поток кликов.",
        "Profilo salvato: {path}" => "Профиль сохранён: {path}",
        "Profilo caricato: {path}" => "Профиль загружен: {path}",
        "Profilo duplicato: {path}" => "Профиль дублирован: {path}",
        "Errore profilo: {error}" => "Ошибка профиля: {error}",
        "Errore nel leggere la cronologia: {error}" => "Ошибка чтения истории: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Введите допустимый интервал (минимум 1 мс)."
        }
        "Avvio..." => "Запуск...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Максимальный интервал должен быть не меньше минимального."
        }
        "Rileva coordinate (3 s)" => "Захватить координаты (3 с)",
        "Anteprima" => "Предпросмотр",
        "Inserisci il percorso di un file profilo." => "Введите путь к файлу профиля.",
        _ => return None,
    })
}

fn translate_uk(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Налаштування · AutoClick",
        "Controllo semplice, click precisi." => "Просте керування, точні кліки.",
        "Pronto" => "Готово",
        "Avvia autoclicker" => "Запустити автоклікер",
        "Impostazioni e profili…" => "Налаштування та профілі…",
        "Impostazioni" => "Налаштування",
        "Lingua" => "Мова",
        "Modalità scura" => "Темна тема",
        "CONFIGURAZIONE" => "КОНФІГУРАЦІЯ",
        "Intervallo (ms)" => "Інтервал (мс)",
        "Intervallo tra i click (ms)" => "Інтервал між кліками (мс)",
        "Intervallo massimo (ms)" => "Макс. інтервал (мс)",
        "Numero di operazioni (0 = infinito)" => "Кількість операцій (0 = нескінченно)",
        "Pulsante" => "Кнопка миші",
        "Pulsante del mouse" => "Кнопка миші",
        "Sinistro" => "Ліва",
        "Centrale" => "Середня",
        "Destro" => "Права",
        "Singolo" => "Одиночний",
        "Doppio" => "Подвійний",
        "Pressione prolungata" => "Утримання",
        "Modalità" => "Режим",
        "Bilanciato" => "Збалансований",
        "Precisione (più CPU)" => "Точний (більше CPU)",
        "Timer" => "Таймер",
        "Cursore attuale" => "Поточний курсор",
        "Coordinate fisse" => "Фіксовані координати",
        "Posizione" => "Позиція",
        "Coordinata X" => "Координата X",
        "Coordinata Y" => "Координата Y",
        "Coordinate X / Y" => "Координати X / Y",
        "Durata pressione (ms)" => "Тривалість натискання (мс)",
        "Ritardo avvio (ms)" => "Затримка запуску (мс)",
        "Durata massima (ms)" => "Макс. тривалість (мс)",
        "Arresta al prossimo input fisico" => "Зупинити при фізичному введенні",
        "Automatico" => "Автоматично",
        "Backend" => "Бекенд",
        "File profilo" => "Файл профілю",
        "Carica profilo" => "Завантажити профіль",
        "Esporta profilo" => "Експортувати профіль",
        "Duplica" => "Дублювати",
        "Cronologia sessioni" => "Історія сеансів",
        "Indietro" => "Назад",
        "Ferma" => "Зупинити",
        "Arresto…" => "Зупинка…",
        "Arresto in corso…" => "Зупинка…",
        "Arresto in corso..." => "Зупинка...",
        "Connessione al backend…" => "Підключення до бекенду…",
        "Completato" => "Завершено",
        "Fermato" => "Зупинено",
        "Hotkey globale: registrazione…" => "Глобальна клавіша: реєстрація…",
        "Hotkey globale non disponibile: {error}" => "Глобальна клавіша недоступна: {error}",
        "Nessuna sessione registrata" => "Немає записаних сеансів",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Кліки: 0 · Час: 00:00 · Частота: 0,0/с · Бекенд: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Кліки: 0  |  Час: 00:00  |  Частота: 0.0/с  |  Бекенд: -"
        }
        "Partenza tra {seconds} s" => "Старт через {seconds} с",
        "Errore: {error}" => "Помилка: {error}",
        "Impossibile avviare il thread dei click." => "Не вдалося запустити потік кліків.",
        "Profilo salvato: {path}" => "Профіль збережено: {path}",
        "Profilo caricato: {path}" => "Профіль завантажено: {path}",
        "Profilo duplicato: {path}" => "Профіль дубльовано: {path}",
        "Errore profilo: {error}" => "Помилка профілю: {error}",
        "Errore nel leggere la cronologia: {error}" => "Помилка читання історії: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Введіть коректний інтервал (мінімум 1 мс)."
        }
        "Avvio..." => "Запуск...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Максимальний інтервал має бути не меншим за мінімальний."
        }
        "Rileva coordinate (3 s)" => "Захопити координати (3 с)",
        "Anteprima" => "Перегляд",
        "Inserisci il percorso di un file profilo." => "Введіть шлях до файлу профілю.",
        _ => return None,
    })
}

fn translate_bg(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "Настройки · AutoClick",
        "Controllo semplice, click precisi." => "Лесен контрол, точни кликове.",
        "Pronto" => "Готово",
        "Avvia autoclicker" => "Стартирай autoclicker",
        "Impostazioni e profili…" => "Настройки и профили…",
        "Impostazioni" => "Настройки",
        "Lingua" => "Език",
        "Modalità scura" => "Тъмен режим",
        "CONFIGURAZIONE" => "КОНФИГУРАЦИЯ",
        "Intervallo (ms)" => "Интервал (ms)",
        "Intervallo tra i click (ms)" => "Интервал между кликовете (ms)",
        "Intervallo massimo (ms)" => "Максимален интервал (ms)",
        "Numero di operazioni (0 = infinito)" => "Брой операции (0 = безкрайно)",
        "Pulsante" => "Бутон на мишката",
        "Pulsante del mouse" => "Бутон на мишката",
        "Sinistro" => "Ляв",
        "Centrale" => "Среден",
        "Destro" => "Десен",
        "Singolo" => "Единичен",
        "Doppio" => "Двоен",
        "Pressione prolungata" => "Задържане",
        "Modalità" => "Режим",
        "Bilanciato" => "Балансиран",
        "Precisione (più CPU)" => "Прецизен (повече CPU)",
        "Timer" => "Таймер",
        "Cursore attuale" => "Текущ курсор",
        "Coordinate fisse" => "Фиксирани координати",
        "Posizione" => "Позиция",
        "Coordinata X" => "Координата X",
        "Coordinata Y" => "Координата Y",
        "Coordinate X / Y" => "Координати X / Y",
        "Durata pressione (ms)" => "Продължителност на натискане (ms)",
        "Ritardo avvio (ms)" => "Забавяне при старт (ms)",
        "Durata massima (ms)" => "Максимална продължителност (ms)",
        "Arresta al prossimo input fisico" => "Спри при следващ физически вход",
        "Automatico" => "Автоматично",
        "Backend" => "Бекенд",
        "File profilo" => "Файл с профил",
        "Carica profilo" => "Зареди профил",
        "Esporta profilo" => "Експортирай профил",
        "Duplica" => "Дублирай",
        "Cronologia sessioni" => "История на сесиите",
        "Indietro" => "Назад",
        "Ferma" => "Спри",
        "Arresto…" => "Спиране…",
        "Arresto in corso…" => "Спиране…",
        "Arresto in corso..." => "Спиране...",
        "Connessione al backend…" => "Свързване с бекенда…",
        "Completato" => "Завършено",
        "Fermato" => "Спряно",
        "Hotkey globale: registrazione…" => "Глобален клавиш: регистриране…",
        "Hotkey globale non disponibile: {error}" => "Глобалният клавиш не е наличен: {error}",
        "Nessuna sessione registrata" => "Няма записани сесии",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "Кликове: 0 · Време: 00:00 · Средно: 0,0/s · Бекенд: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "Кликове: 0  |  Време: 00:00  |  Средно: 0.0/s  |  Бекенд: -"
        }
        "Partenza tra {seconds} s" => "Старт след {seconds} s",
        "Errore: {error}" => "Грешка: {error}",
        "Impossibile avviare il thread dei click." => "Нишката за кликове не можа да се стартира.",
        "Profilo salvato: {path}" => "Профилът е запазен: {path}",
        "Profilo caricato: {path}" => "Профилът е зареден: {path}",
        "Profilo duplicato: {path}" => "Профилът е дублиран: {path}",
        "Errore profilo: {error}" => "Грешка в профила: {error}",
        "Errore nel leggere la cronologia: {error}" => "Грешка при четене на историята: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "Въведете валиден интервал (минимум 1 ms)."
        }
        "Avvio..." => "Стартиране...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "Максималният интервал трябва да е равен или по-голям от минималния."
        }
        "Rileva coordinate (3 s)" => "Улови координати (3 с)",
        "Anteprima" => "Преглед",
        "Inserisci il percorso di un file profilo." => "Въведете път до профилен файл.",
        _ => return None,
    })
}

fn translate_ja(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "設定 · AutoClick",
        "Controllo semplice, click precisi." => "シンプルな操作、正確なクリック。",
        "Pronto" => "準備完了",
        "Avvia autoclicker" => "オートクリッカーを開始",
        "Impostazioni e profili…" => "設定とプロファイル…",
        "Impostazioni" => "設定",
        "Lingua" => "言語",
        "Modalità scura" => "ダークモード",
        "CONFIGURAZIONE" => "構成",
        "Intervallo (ms)" => "間隔 (ms)",
        "Intervallo tra i click (ms)" => "クリック間隔 (ms)",
        "Intervallo massimo (ms)" => "最大間隔 (ms)",
        "Numero di operazioni (0 = infinito)" => "回数 (0 = 無制限)",
        "Pulsante" => "マウスボタン",
        "Pulsante del mouse" => "マウスボタン",
        "Sinistro" => "左",
        "Centrale" => "中央",
        "Destro" => "右",
        "Singolo" => "シングル",
        "Doppio" => "ダブル",
        "Pressione prolungata" => "長押し",
        "Modalità" => "モード",
        "Bilanciato" => "バランス",
        "Precisione (più CPU)" => "高精度 (CPU負荷増)",
        "Timer" => "タイマー",
        "Cursore attuale" => "現在のカーソル位置",
        "Coordinate fisse" => "固定座標",
        "Posizione" => "位置",
        "Coordinata X" => "X座標",
        "Coordinata Y" => "Y座標",
        "Coordinate X / Y" => "X / Y 座標",
        "Durata pressione (ms)" => "押下時間 (ms)",
        "Ritardo avvio (ms)" => "開始遅延 (ms)",
        "Durata massima (ms)" => "最大実行時間 (ms)",
        "Arresta al prossimo input fisico" => "次の物理入力で停止",
        "Automatico" => "自動",
        "Backend" => "バックエンド",
        "File profilo" => "プロファイルファイル",
        "Carica profilo" => "プロファイル読込",
        "Esporta profilo" => "プロファイル出力",
        "Duplica" => "複製",
        "Cronologia sessioni" => "セッション履歴",
        "Indietro" => "戻る",
        "Ferma" => "停止",
        "Arresto…" => "停止中…",
        "Arresto in corso…" => "停止中…",
        "Arresto in corso..." => "停止中...",
        "Connessione al backend…" => "バックエンドに接続中…",
        "Completato" => "完了",
        "Fermato" => "停止しました",
        "Hotkey globale: registrazione…" => "グローバルホットキー: 登録中…",
        "Hotkey globale non disponibile: {error}" => "グローバルホットキー利用不可: {error}",
        "Nessuna sessione registrata" => "記録されたセッションはありません",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "クリック: 0 · 時間: 00:00 · 平均: 0.0/秒 · バックエンド: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "クリック: 0  |  時間: 00:00  |  平均: 0.0/秒  |  バックエンド: -"
        }
        "Partenza tra {seconds} s" => "{seconds} 秒後に開始",
        "Errore: {error}" => "エラー: {error}",
        "Impossibile avviare il thread dei click." => "クリックスレッドを開始できませんでした。",
        "Profilo salvato: {path}" => "プロファイルを保存しました: {path}",
        "Profilo caricato: {path}" => "プロファイルを読み込みました: {path}",
        "Profilo duplicato: {path}" => "プロファイルを複製しました: {path}",
        "Errore profilo: {error}" => "プロファイルエラー: {error}",
        "Errore nel leggere la cronologia: {error}" => "履歴の読み込みエラー: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => {
            "有効な間隔を入力してください (最小 1 ms)。"
        }
        "Avvio..." => "開始中...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "最大間隔は最小間隔以上である必要があります。"
        }
        "Rileva coordinate (3 s)" => "座標を取得 (3秒)",
        "Anteprima" => "プレビュー",
        "Inserisci il percorso di un file profilo." => {
            "プロファイルファイルのパスを入力してください。"
        }
        _ => return None,
    })
}

fn translate_ko(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "설정 · AutoClick",
        "Controllo semplice, click precisi." => "간편한 제어, 정밀한 클릭.",
        "Pronto" => "준비됨",
        "Avvia autoclicker" => "오토클리커 시작",
        "Impostazioni e profili…" => "설정 및 프로필…",
        "Impostazioni" => "설정",
        "Lingua" => "언어",
        "Modalità scura" => "다크 모드",
        "CONFIGURAZIONE" => "구성",
        "Intervallo (ms)" => "간격 (ms)",
        "Intervallo tra i click (ms)" => "클릭 간격 (ms)",
        "Intervallo massimo (ms)" => "최대 간격 (ms)",
        "Numero di operazioni (0 = infinito)" => "작업 횟수 (0 = 무한)",
        "Pulsante" => "마우스 버튼",
        "Pulsante del mouse" => "마우스 버튼",
        "Sinistro" => "왼쪽",
        "Centrale" => "가운데",
        "Destro" => "오른쪽",
        "Singolo" => "단일",
        "Doppio" => "더블",
        "Pressione prolungata" => "길게 누르기",
        "Modalità" => "모드",
        "Bilanciato" => "균형",
        "Precisione (più CPU)" => "정밀 (CPU 사용 증가)",
        "Timer" => "타이머",
        "Cursore attuale" => "현재 커서",
        "Coordinate fisse" => "고정 좌표",
        "Posizione" => "위치",
        "Coordinata X" => "X 좌표",
        "Coordinata Y" => "Y 좌표",
        "Coordinate X / Y" => "X / Y 좌표",
        "Durata pressione (ms)" => "누름 시간 (ms)",
        "Ritardo avvio (ms)" => "시작 지연 (ms)",
        "Durata massima (ms)" => "최대 실행 시간 (ms)",
        "Arresta al prossimo input fisico" => "다음 물리적 입력 시 중지",
        "Automatico" => "자동",
        "Backend" => "백엔드",
        "File profilo" => "프로필 파일",
        "Carica profilo" => "프로필 불러오기",
        "Esporta profilo" => "프로필 내보내기",
        "Duplica" => "복제",
        "Cronologia sessioni" => "세션 기록",
        "Indietro" => "뒤로",
        "Ferma" => "중지",
        "Arresto…" => "중지 중…",
        "Arresto in corso…" => "중지 중…",
        "Arresto in corso..." => "중지 중...",
        "Connessione al backend…" => "백엔드에 연결 중…",
        "Completato" => "완료됨",
        "Fermato" => "중지됨",
        "Hotkey globale: registrazione…" => "전역 단축키: 등록 중…",
        "Hotkey globale non disponibile: {error}" => "전역 단축키 사용 불가: {error}",
        "Nessuna sessione registrata" => "기록된 세션 없음",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "클릭: 0 · 시간: 00:00 · 평균: 0.0/초 · 백엔드: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "클릭: 0  |  시간: 00:00  |  평균: 0.0/초  |  백엔드: -"
        }
        "Partenza tra {seconds} s" => "{seconds}초 후 시작",
        "Errore: {error}" => "오류: {error}",
        "Impossibile avviare il thread dei click." => "클릭 스레드를 시작할 수 없습니다.",
        "Profilo salvato: {path}" => "프로필 저장됨: {path}",
        "Profilo caricato: {path}" => "프로필 불러옴: {path}",
        "Profilo duplicato: {path}" => "프로필 복제됨: {path}",
        "Errore profilo: {error}" => "프로필 오류: {error}",
        "Errore nel leggere la cronologia: {error}" => "기록 읽기 오류: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => "유효한 간격을 입력하세요 (최소 1 ms).",
        "Avvio..." => "시작 중...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "최대 간격은 최소 간격보다 크거나 같아야 합니다."
        }
        "Rileva coordinate (3 s)" => "좌표 가져오기 (3초)",
        "Anteprima" => "미리보기",
        "Inserisci il percorso di un file profilo." => "프로필 파일 경로를 입력하세요.",
        _ => return None,
    })
}

fn translate_zh_cn(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "设置 · AutoClick",
        "Controllo semplice, click precisi." => "简单控制，精准点击。",
        "Pronto" => "就绪",
        "Avvia autoclicker" => "启动自动点击器",
        "Impostazioni e profili…" => "设置与配置文件…",
        "Impostazioni" => "设置",
        "Lingua" => "语言",
        "Modalità scura" => "深色模式",
        "CONFIGURAZIONE" => "配置",
        "Intervallo (ms)" => "间隔 (ms)",
        "Intervallo tra i click (ms)" => "点击间隔 (ms)",
        "Intervallo massimo (ms)" => "最大间隔 (ms)",
        "Numero di operazioni (0 = infinito)" => "操作次数 (0 = 无限)",
        "Pulsante" => "鼠标按键",
        "Pulsante del mouse" => "鼠标按键",
        "Sinistro" => "左键",
        "Centrale" => "中键",
        "Destro" => "右键",
        "Singolo" => "单击",
        "Doppio" => "双击",
        "Pressione prolungata" => "长按",
        "Modalità" => "模式",
        "Bilanciato" => "平衡",
        "Precisione (più CPU)" => "高精度 (更高 CPU)",
        "Timer" => "计时器",
        "Cursore attuale" => "当前光标",
        "Coordinate fisse" => "固定坐标",
        "Posizione" => "位置",
        "Coordinata X" => "X 坐标",
        "Coordinata Y" => "Y 坐标",
        "Coordinate X / Y" => "X / Y 坐标",
        "Durata pressione (ms)" => "按住时长 (ms)",
        "Ritardo avvio (ms)" => "启动延迟 (ms)",
        "Durata massima (ms)" => "最大运行时长 (ms)",
        "Arresta al prossimo input fisico" => "下次物理输入时停止",
        "Automatico" => "自动",
        "Backend" => "后端",
        "File profilo" => "配置文件",
        "Carica profilo" => "加载配置",
        "Esporta profilo" => "导出配置",
        "Duplica" => "复制",
        "Cronologia sessioni" => "会话历史",
        "Indietro" => "返回",
        "Ferma" => "停止",
        "Arresto…" => "正在停止…",
        "Arresto in corso…" => "正在停止…",
        "Arresto in corso..." => "正在停止...",
        "Connessione al backend…" => "正在连接后端…",
        "Completato" => "已完成",
        "Fermato" => "已停止",
        "Hotkey globale: registrazione…" => "全局快捷键: 注册中…",
        "Hotkey globale non disponibile: {error}" => "全局快捷键不可用: {error}",
        "Nessuna sessione registrata" => "暂无会话记录",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "点击: 0 · 时长: 00:00 · 速率: 0.0/秒 · 后端: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "点击: 0  |  时长: 00:00  |  速率: 0.0/秒  |  后端: -"
        }
        "Partenza tra {seconds} s" => "{seconds} 秒后开始",
        "Errore: {error}" => "错误: {error}",
        "Impossibile avviare il thread dei click." => "无法启动点击线程。",
        "Profilo salvato: {path}" => "配置已保存: {path}",
        "Profilo caricato: {path}" => "配置已加载: {path}",
        "Profilo duplicato: {path}" => "配置已复制: {path}",
        "Errore profilo: {error}" => "配置错误: {error}",
        "Errore nel leggere la cronologia: {error}" => "读取历史记录出错: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => "请输入有效的间隔 (最小 1 ms)。",
        "Avvio..." => "正在启动...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "最大间隔必须大于或等于最小间隔。"
        }
        "Rileva coordinate (3 s)" => "拾取坐标 (3秒)",
        "Anteprima" => "预览",
        "Inserisci il percorso di un file profilo." => "请输入配置文件路径。",
        _ => return None,
    })
}

fn translate_zh_tw(it: &str) -> Option<&'static str> {
    Some(match it {
        "Impostazioni · AutoClick" => "設定 · AutoClick",
        "Controllo semplice, click precisi." => "簡單控制，精準點擊。",
        "Pronto" => "就緒",
        "Avvia autoclicker" => "啟動自動點擊器",
        "Impostazioni e profili…" => "設定與設定檔…",
        "Impostazioni" => "設定",
        "Lingua" => "語言",
        "Modalità scura" => "深色模式",
        "CONFIGURAZIONE" => "組態",
        "Intervallo (ms)" => "間隔 (ms)",
        "Intervallo tra i click (ms)" => "點擊間隔 (ms)",
        "Intervallo massimo (ms)" => "最大間隔 (ms)",
        "Numero di operazioni (0 = infinito)" => "操作次數 (0 = 無限)",
        "Pulsante" => "滑鼠按鍵",
        "Pulsante del mouse" => "滑鼠按鍵",
        "Sinistro" => "左鍵",
        "Centrale" => "中鍵",
        "Destro" => "右鍵",
        "Singolo" => "單擊",
        "Doppio" => "雙擊",
        "Pressione prolungata" => "長按",
        "Modalità" => "模式",
        "Bilanciato" => "平衡",
        "Precisione (più CPU)" => "高精準 (較高 CPU)",
        "Timer" => "計時器",
        "Cursore attuale" => "目前游標",
        "Coordinate fisse" => "固定座標",
        "Posizione" => "位置",
        "Coordinata X" => "X 座標",
        "Coordinata Y" => "Y 座標",
        "Coordinate X / Y" => "X / Y 座標",
        "Durata pressione (ms)" => "按住時間 (ms)",
        "Ritardo avvio (ms)" => "啟動延遲 (ms)",
        "Durata massima (ms)" => "最長執行時間 (ms)",
        "Arresta al prossimo input fisico" => "下次實體輸入時停止",
        "Automatico" => "自動",
        "Backend" => "後端",
        "File profilo" => "設定檔路徑",
        "Carica profilo" => "載入設定檔",
        "Esporta profilo" => "匯出設定檔",
        "Duplica" => "複製",
        "Cronologia sessioni" => "工作階段記錄",
        "Indietro" => "返回",
        "Ferma" => "停止",
        "Arresto…" => "正在停止…",
        "Arresto in corso…" => "正在停止…",
        "Arresto in corso..." => "正在停止...",
        "Connessione al backend…" => "正在連接後端…",
        "Completato" => "已完成",
        "Fermato" => "已停止",
        "Hotkey globale: registrazione…" => "全域快捷鍵: 註冊中…",
        "Hotkey globale non disponibile: {error}" => "全域快捷鍵無法使用: {error}",
        "Nessuna sessione registrata" => "尚無工作階段記錄",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —" => {
            "點擊: 0 · 時間: 00:00 · 速率: 0.0/秒 · 後端: —"
        }
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -" => {
            "點擊: 0  |  時間: 00:00  |  速率: 0.0/秒  |  後端: -"
        }
        "Partenza tra {seconds} s" => "{seconds} 秒後開始",
        "Errore: {error}" => "錯誤: {error}",
        "Impossibile avviare il thread dei click." => "無法啟動點擊執行緒。",
        "Profilo salvato: {path}" => "設定檔已儲存: {path}",
        "Profilo caricato: {path}" => "設定檔已載入: {path}",
        "Profilo duplicato: {path}" => "設定檔已複製: {path}",
        "Errore profilo: {error}" => "設定檔錯誤: {error}",
        "Errore nel leggere la cronologia: {error}" => "讀取記錄失敗: {error}",
        "Inserisci un intervallo valido (minimo 1 ms)." => "請輸入有效的間隔 (最少 1 ms)。",
        "Avvio..." => "正在啟動...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo." => {
            "最大間隔必須大於或等於最小間隔。"
        }
        "Rileva coordinate (3 s)" => "擷取座標 (3秒)",
        "Anteprima" => "預覽",
        "Inserisci il percorso di un file profilo." => "請輸入設定檔路徑。",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_LANGUAGES: [Language; 28] = [
        Language::Italian,
        Language::English,
        Language::French,
        Language::German,
        Language::Spanish,
        Language::Portuguese,
        Language::Dutch,
        Language::SwissGerman,
        Language::Polish,
        Language::Romanian,
        Language::Czech,
        Language::Slovak,
        Language::Hungarian,
        Language::Swedish,
        Language::Norwegian,
        Language::Danish,
        Language::Finnish,
        Language::Catalan,
        Language::Croatian,
        Language::Turkish,
        Language::Greek,
        Language::Russian,
        Language::Ukrainian,
        Language::Bulgarian,
        Language::Japanese,
        Language::Korean,
        Language::SimplifiedChinese,
        Language::TraditionalChinese,
    ];

    const UI_KEYS: [&str; 69] = [
        "Impostazioni · AutoClick",
        "Controllo semplice, click precisi.",
        "Pronto",
        "Avvia autoclicker",
        "Impostazioni e profili…",
        "Impostazioni",
        "Lingua",
        "Modalità scura",
        "CONFIGURAZIONE",
        "Intervallo (ms)",
        "Intervallo tra i click (ms)",
        "Intervallo massimo (ms)",
        "Numero di operazioni (0 = infinito)",
        "Pulsante",
        "Pulsante del mouse",
        "Sinistro",
        "Centrale",
        "Destro",
        "Singolo",
        "Doppio",
        "Pressione prolungata",
        "Modalità",
        "Bilanciato",
        "Precisione (più CPU)",
        "Timer",
        "Cursore attuale",
        "Coordinate fisse",
        "Posizione",
        "Coordinata X",
        "Coordinata Y",
        "Coordinate X / Y",
        "Durata pressione (ms)",
        "Ritardo avvio (ms)",
        "Durata massima (ms)",
        "Arresta al prossimo input fisico",
        "Automatico",
        "Backend",
        "File profilo",
        "Carica profilo",
        "Esporta profilo",
        "Duplica",
        "Cronologia sessioni",
        "Indietro",
        "Ferma",
        "Arresto…",
        "Arresto in corso…",
        "Arresto in corso...",
        "Connessione al backend…",
        "Completato",
        "Fermato",
        "Hotkey globale: registrazione…",
        "Hotkey globale non disponibile: {error}",
        "Nessuna sessione registrata",
        "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —",
        "Click: 0  |  Tempo: 00:00  |  Media: 0.0/s  |  Backend: -",
        "Partenza tra {seconds} s",
        "Errore: {error}",
        "Impossibile avviare il thread dei click.",
        "Profilo salvato: {path}",
        "Profilo caricato: {path}",
        "Profilo duplicato: {path}",
        "Errore profilo: {error}",
        "Errore nel leggere la cronologia: {error}",
        "Inserisci un intervallo valido (minimo 1 ms).",
        "Avvio...",
        "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo.",
        "Rileva coordinate (3 s)",
        "Anteprima",
        "Inserisci il percorso di un file profilo.",
    ];

    #[test]
    fn all_languages_have_consistent_indices_and_round_trip_codes() {
        assert_eq!(LANGUAGE_NAMES.len(), ALL_LANGUAGES.len());
        assert_eq!(LANGUAGE_CODES.len(), ALL_LANGUAGES.len());
        for (index, &lang) in ALL_LANGUAGES.iter().enumerate() {
            assert_eq!(language_to_index(lang), index);
            assert_eq!(parse_locale(LANGUAGE_CODES[index]), lang);
        }
    }

    #[test]
    fn locale_parser_handles_posix_bcp47_and_fallbacks() {
        assert_eq!(parse_locale("de_CH.UTF-8"), Language::SwissGerman);
        assert_eq!(parse_locale("de-CH\n"), Language::SwissGerman);
        assert_eq!(parse_locale("zh_TW.UTF-8"), Language::TraditionalChinese);
        assert_eq!(parse_locale("zh-Hant-HK"), Language::TraditionalChinese);
        assert_eq!(parse_locale("zh_CN.UTF-8"), Language::SimplifiedChinese);
        assert_eq!(parse_locale("zh-Hans"), Language::SimplifiedChinese);
        assert_eq!(parse_locale("nb_NO.UTF-8"), Language::Norwegian);
        assert_eq!(parse_locale("nn_NO"), Language::Norwegian);
        assert_eq!(parse_locale("pl_PL.UTF-8"), Language::Polish);
        assert_eq!(parse_locale("uk_UA.UTF-8"), Language::Ukrainian);
        assert_eq!(parse_locale("ja_JP.UTF-8"), Language::Japanese);
        assert_eq!(parse_locale("ko_KR.UTF-8"), Language::Korean);
        assert_eq!(parse_locale("unknown"), Language::Italian);
        assert_eq!(parse_locale(""), Language::Italian);
    }

    #[test]
    fn every_translation_covers_all_ui_keys_and_preserves_placeholders() {
        for &lang in &ALL_LANGUAGES {
            if matches!(lang, Language::Italian | Language::SwissGerman) {
                continue;
            }
            for &key in &UI_KEYS {
                let translated = translate_for(lang, key)
                    .unwrap_or_else(|| panic!("missing translation for {lang:?}: {key:?}"));
                assert!(!translated.is_empty());
                for placeholder in ["{error}", "{seconds}", "{path}"] {
                    assert_eq!(
                        key.contains(placeholder),
                        translated.contains(placeholder),
                        "placeholder mismatch for {lang:?} on {key:?}: {translated:?}"
                    );
                }
            }
        }
    }
}
