//! Small built-in UI translations. `AUTOCLICKER_LANG` can override the system locale.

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
}

pub fn language() -> Language {
    let raw = std::env::var("AUTOCLICKER_LANG")
        .ok()
        .or_else(|| std::fs::read_to_string(language_file()).ok())
        .or_else(|| std::env::var("LC_ALL").ok())
        .or_else(|| std::env::var("LC_MESSAGES").ok())
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if raw.starts_with("de-ch") {
        return Language::SwissGerman;
    }
    match raw.split(['_', '-', '.', '@']).next().unwrap_or("") {
        "en" => Language::English,
        "fr" => Language::French,
        "de" => Language::German,
        "es" => Language::Spanish,
        "pt" => Language::Portuguese,
        "nl" => Language::Dutch,
        _ => Language::Italian,
    }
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
    match language() {
        Language::Italian => 0,
        Language::English => 1,
        Language::French => 2,
        Language::German => 3,
        Language::Spanish => 4,
        Language::Portuguese => 5,
        Language::Dutch => 6,
        Language::SwissGerman => 7,
    }
}

pub fn choose_language(index: usize) -> bool {
    let code = match index {
        0 => "it",
        1 => "en",
        2 => "fr",
        3 => "de",
        4 => "es",
        5 => "pt",
        6 => "nl",
        7 => "de-CH",
        _ => return false,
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
    let lang = match language() {
        Language::SwissGerman => Language::German,
        other => other,
    };
    match (lang, it) {
        (Language::Italian, _) => it,
        (Language::Spanish, "Impostazioni · AutoClick") => "Ajustes · AutoClick",
        (Language::Spanish, "Controllo semplice, click precisi.") => {
            "Control sencillo, clics precisos."
        }
        (Language::Spanish, "Pronto") => "Listo",
        (Language::Spanish, "Avvia autoclicker") => "Iniciar autoclicker",
        (Language::Spanish, "Impostazioni e profili…") => "Ajustes y perfiles…",
        (Language::Spanish, "Impostazioni") => "Ajustes",
        (Language::Spanish, "Lingua") => "Idioma",
        (Language::Spanish, "Modalità scura") => "Modo oscuro",
        (Language::Spanish, "CONFIGURAZIONE") => "CONFIGURACIÓN",
        (Language::Spanish, "Intervallo (ms)") => "Intervalo (ms)",
        (Language::Spanish, "Intervallo massimo (ms)") => "Intervalo máximo (ms)",
        (Language::Spanish, "Numero di operazioni (0 = infinito)") => {
            "Número de operaciones (0 = infinito)"
        }
        (Language::Spanish, "Pulsante") => "Botón del ratón",
        (Language::Spanish, "Sinistro") => "Izquierdo",
        (Language::Spanish, "Centrale") => "Central",
        (Language::Spanish, "Destro") => "Derecho",
        (Language::Spanish, "Singolo") => "Simple",
        (Language::Spanish, "Doppio") => "Doble",
        (Language::Spanish, "Pressione prolungata") => "Pulsación larga",
        (Language::Spanish, "Modalità") => "Modo",
        (Language::Spanish, "Bilanciato") => "Equilibrado",
        (Language::Spanish, "Precisione (più CPU)") => "Precisión (más CPU)",
        (Language::Spanish, "Timer") => "Temporizador",
        (Language::Spanish, "Cursore attuale") => "Cursor actual",
        (Language::Spanish, "Coordinate fisse") => "Coordenadas fijas",
        (Language::Spanish, "Posizione") => "Posición",
        (Language::Spanish, "Coordinata X") => "Coordenada X",
        (Language::Spanish, "Coordinata Y") => "Coordenada Y",
        (Language::Spanish, "Durata pressione (ms)") => "Duración de pulsación (ms)",
        (Language::Spanish, "Ritardo avvio (ms)") => "Retraso de inicio (ms)",
        (Language::Spanish, "Durata massima (ms)") => "Duración máxima (ms)",
        (Language::Spanish, "Arresta al prossimo input fisico") => {
            "Detener con la próxima acción física"
        }
        (Language::Spanish, "Automatico") => "Automático",
        (Language::Spanish, "Backend") => "Motor",
        (Language::Spanish, "File profilo") => "Archivo de perfil",
        (Language::Spanish, "Carica profilo") => "Cargar perfil",
        (Language::Spanish, "Esporta profilo") => "Exportar perfil",
        (Language::Spanish, "Duplica") => "Duplicar",
        (Language::Spanish, "Cronologia sessioni") => "Historial de sesiones",
        (Language::Spanish, "Indietro") => "Atrás",
        (Language::Spanish, "Ferma") => "Detener",
        (Language::Spanish, "Arresto…") => "Deteniendo…",
        (Language::Spanish, "Arresto in corso…") => "Deteniendo…",
        (Language::Spanish, "Connessione al backend…") => "Conectando al motor…",
        (Language::Spanish, "Completato") => "Completado",
        (Language::Spanish, "Fermato") => "Detenido",
        (Language::Spanish, "Nessuna sessione registrata") => "No hay sesiones registradas",
        (Language::Portuguese, "Impostazioni · AutoClick") => "Configurações · AutoClick",
        (Language::Portuguese, "Controllo semplice, click precisi.") => {
            "Controlo simples, cliques precisos."
        }
        (Language::Portuguese, "Pronto") => "Pronto",
        (Language::Portuguese, "Avvia autoclicker") => "Iniciar autoclicker",
        (Language::Portuguese, "Impostazioni e profili…") => "Configurações e perfis…",
        (Language::Portuguese, "Impostazioni") => "Configurações",
        (Language::Portuguese, "Lingua") => "Idioma",
        (Language::Portuguese, "Modalità scura") => "Modo escuro",
        (Language::Portuguese, "CONFIGURAZIONE") => "CONFIGURAÇÃO",
        (Language::Portuguese, "Intervallo (ms)") => "Intervalo (ms)",
        (Language::Portuguese, "Intervallo massimo (ms)") => "Intervalo máximo (ms)",
        (Language::Portuguese, "Numero di operazioni (0 = infinito)") => {
            "Número de operações (0 = infinito)"
        }
        (Language::Portuguese, "Pulsante") => "Botão do rato",
        (Language::Portuguese, "Sinistro") => "Esquerdo",
        (Language::Portuguese, "Centrale") => "Central",
        (Language::Portuguese, "Destro") => "Direito",
        (Language::Portuguese, "Singolo") => "Simples",
        (Language::Portuguese, "Doppio") => "Duplo",
        (Language::Portuguese, "Pressione prolungata") => "Pressão prolongada",
        (Language::Portuguese, "Modalità") => "Modo",
        (Language::Portuguese, "Bilanciato") => "Equilibrado",
        (Language::Portuguese, "Precisione (più CPU)") => "Precisão (mais CPU)",
        (Language::Portuguese, "Timer") => "Temporizador",
        (Language::Portuguese, "Cursore attuale") => "Cursor atual",
        (Language::Portuguese, "Coordinate fisse") => "Coordenadas fixas",
        (Language::Portuguese, "Posizione") => "Posição",
        (Language::Portuguese, "Coordinata X") => "Coordenada X",
        (Language::Portuguese, "Coordinata Y") => "Coordenada Y",
        (Language::Portuguese, "Durata pressione (ms)") => "Duração da pressão (ms)",
        (Language::Portuguese, "Ritardo avvio (ms)") => "Atraso de início (ms)",
        (Language::Portuguese, "Durata massima (ms)") => "Duração máxima (ms)",
        (Language::Portuguese, "Arresta al prossimo input fisico") => {
            "Parar na próxima ação física"
        }
        (Language::Portuguese, "Automatico") => "Automático",
        (Language::Portuguese, "Backend") => "Motor",
        (Language::Portuguese, "File profilo") => "Ficheiro de perfil",
        (Language::Portuguese, "Carica profilo") => "Carregar perfil",
        (Language::Portuguese, "Esporta profilo") => "Exportar perfil",
        (Language::Portuguese, "Duplica") => "Duplicar",
        (Language::Portuguese, "Cronologia sessioni") => "Histórico de sessões",
        (Language::Portuguese, "Indietro") => "Voltar",
        (Language::Portuguese, "Ferma") => "Parar",
        (Language::Portuguese, "Arresto…") => "A parar…",
        (Language::Portuguese, "Arresto in corso…") => "A parar…",
        (Language::Portuguese, "Connessione al backend…") => "A ligar ao motor…",
        (Language::Portuguese, "Completato") => "Concluído",
        (Language::Portuguese, "Fermato") => "Parado",
        (Language::Portuguese, "Nessuna sessione registrata") => "Nenhuma sessão registada",
        (Language::Dutch, "Impostazioni · AutoClick") => "Instellingen · AutoClick",
        (Language::Dutch, "Controllo semplice, click precisi.") => {
            "Eenvoudige bediening, nauwkeurige klikken."
        }
        (Language::Dutch, "Pronto") => "Gereed",
        (Language::Dutch, "Avvia autoclicker") => "Autoclicker starten",
        (Language::Dutch, "Impostazioni e profili…") => "Instellingen en profielen…",
        (Language::Dutch, "Impostazioni") => "Instellingen",
        (Language::Dutch, "Lingua") => "Taal",
        (Language::Dutch, "Modalità scura") => "Donkere modus",
        (Language::Dutch, "CONFIGURAZIONE") => "CONFIGURATIE",
        (Language::Dutch, "Intervallo (ms)") => "Interval (ms)",
        (Language::Dutch, "Intervallo massimo (ms)") => "Maximaal interval (ms)",
        (Language::Dutch, "Numero di operazioni (0 = infinito)") => {
            "Aantal bewerkingen (0 = onbeperkt)"
        }
        (Language::Dutch, "Pulsante") => "Muisknop",
        (Language::Dutch, "Sinistro") => "Links",
        (Language::Dutch, "Centrale") => "Midden",
        (Language::Dutch, "Destro") => "Rechts",
        (Language::Dutch, "Singolo") => "Enkel",
        (Language::Dutch, "Doppio") => "Dubbel",
        (Language::Dutch, "Pressione prolungata") => "Lang indrukken",
        (Language::Dutch, "Modalità") => "Modus",
        (Language::Dutch, "Bilanciato") => "Gebalanceerd",
        (Language::Dutch, "Precisione (più CPU)") => "Precisie (meer CPU)",
        (Language::Dutch, "Timer") => "Timer",
        (Language::Dutch, "Cursore attuale") => "Huidige cursor",
        (Language::Dutch, "Coordinate fisse") => "Vaste coördinaten",
        (Language::Dutch, "Posizione") => "Positie",
        (Language::Dutch, "Coordinata X") => "X-coördinaat",
        (Language::Dutch, "Coordinata Y") => "Y-coördinaat",
        (Language::Dutch, "Durata pressione (ms)") => "Indrukduur (ms)",
        (Language::Dutch, "Ritardo avvio (ms)") => "Startvertraging (ms)",
        (Language::Dutch, "Durata massima (ms)") => "Maximale duur (ms)",
        (Language::Dutch, "Arresta al prossimo input fisico") => {
            "Stoppen bij de volgende fysieke invoer"
        }
        (Language::Dutch, "Automatico") => "Automatisch",
        (Language::Dutch, "Backend") => "Backend",
        (Language::Dutch, "File profilo") => "Profielbestand",
        (Language::Dutch, "Carica profilo") => "Profiel laden",
        (Language::Dutch, "Esporta profilo") => "Profiel exporteren",
        (Language::Dutch, "Duplica") => "Dupliceren",
        (Language::Dutch, "Cronologia sessioni") => "Sessiegeschiedenis",
        (Language::Dutch, "Indietro") => "Terug",
        (Language::Dutch, "Ferma") => "Stoppen",
        (Language::Dutch, "Arresto…") => "Bezig met stoppen…",
        (Language::Dutch, "Arresto in corso…") => "Bezig met stoppen…",
        (Language::Dutch, "Connessione al backend…") => "Backend verbinden…",
        (Language::Dutch, "Completato") => "Voltooid",
        (Language::Dutch, "Fermato") => "Gestopt",
        (Language::Dutch, "Nessuna sessione registrata") => "Geen sessies geregistreerd",
        (Language::English, "Impostazioni · AutoClick") => "Settings · AutoClick",
        (Language::English, "Controllo semplice, click precisi.") => {
            "Simple control, precise clicks."
        }
        (Language::English, "Pronto") => "Ready",
        (Language::English, "Avvia autoclicker") => "Start autoclicker",
        (Language::English, "Impostazioni e profili…") => "Settings and profiles…",
        (Language::English, "Impostazioni") => "Settings",
        (Language::English, "Lingua") => "Language",
        (Language::English, "Modalità scura") => "Dark mode",
        (Language::English, "CONFIGURAZIONE") => "CONFIGURATION",
        (Language::English, "Intervallo (ms)") => "Interval (ms)",
        (Language::English, "Intervallo massimo (ms)") => "Maximum interval (ms)",
        (Language::English, "Numero di operazioni (0 = infinito)") => {
            "Number of operations (0 = infinite)"
        }
        (Language::English, "Pulsante") => "Mouse button",
        (Language::English, "Sinistro") => "Left",
        (Language::English, "Centrale") => "Middle",
        (Language::English, "Destro") => "Right",
        (Language::English, "Singolo") => "Single",
        (Language::English, "Doppio") => "Double",
        (Language::English, "Pressione prolungata") => "Long press",
        (Language::English, "Modalità") => "Mode",
        (Language::English, "Bilanciato") => "Balanced",
        (Language::English, "Precisione (più CPU)") => "Precision (more CPU)",
        (Language::English, "Timer") => "Timer",
        (Language::English, "Cursore attuale") => "Current cursor",
        (Language::English, "Coordinate fisse") => "Fixed coordinates",
        (Language::English, "Posizione") => "Position",
        (Language::English, "Coordinata X") => "X coordinate",
        (Language::English, "Coordinata Y") => "Y coordinate",
        (Language::English, "Durata pressione (ms)") => "Press duration (ms)",
        (Language::English, "Ritardo avvio (ms)") => "Start delay (ms)",
        (Language::English, "Durata massima (ms)") => "Maximum duration (ms)",
        (Language::English, "Arresta al prossimo input fisico") => "Stop on next physical input",
        (Language::English, "Automatico") => "Automatic",
        (Language::English, "Wayland") => "Wayland",
        (Language::English, "X11") => "X11",
        (Language::English, "Backend") => "Backend",
        (Language::English, "File profilo") => "Profile file",
        (Language::English, "Carica profilo") => "Load profile",
        (Language::English, "Esporta profilo") => "Export profile",
        (Language::English, "Duplica") => "Duplicate",
        (Language::English, "Cronologia sessioni") => "Session history",
        (Language::English, "Indietro") => "Back",
        (Language::English, "Ferma") => "Stop",
        (Language::English, "Arresto…") => "Stopping…",
        (Language::English, "Arresto in corso…") => "Stopping…",
        (Language::English, "Connessione al backend…") => "Connecting to backend…",
        (Language::English, "Completato") => "Completed",
        (Language::English, "Fermato") => "Stopped",
        (Language::English, "Hotkey globale: registrazione…") => "Global hotkey: registering…",
        (Language::English, "Hotkey globale non disponibile: {error}") => {
            "Global hotkey unavailable: {error}"
        }
        (Language::English, "Nessuna sessione registrata") => "No sessions recorded",
        (Language::English, "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —") => {
            "Clicks: 0 · Time: 00:00 · Rate: 0.0/s · Backend: —"
        }
        (Language::English, "Partenza tra {seconds} s") => "Starting in {seconds} s",
        (Language::English, "Errore: {error}") => "Error: {error}",
        (Language::English, "Impossibile avviare il thread dei click.") => {
            "Could not start the click thread."
        }
        (Language::English, "Profilo salvato: {path}") => "Profile saved: {path}",
        (Language::English, "Profilo caricato: {path}") => "Profile loaded: {path}",
        (Language::English, "Profilo duplicato: {path}") => "Profile duplicated: {path}",
        (Language::English, "Errore profilo: {error}") => "Profile error: {error}",
        (Language::English, "Errore nel leggere la cronologia: {error}") => {
            "Could not read session history: {error}"
        }
        (Language::English, "Arresta in corso...") => "Stopping...",
        (Language::English, "Inserisci un intervallo valido (minimo 1 ms).") => {
            "Enter a valid interval (minimum 1 ms)."
        }
        (Language::English, "Avvio...") => "Starting...",
        (
            Language::English,
            "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo.",
        ) => "The maximum interval must be at least the minimum interval.",
        (
            Language::French,
            "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo.",
        ) => "L’intervalle maximal doit être supérieur ou égal à l’intervalle minimal.",
        (
            Language::German,
            "L'intervallo massimo deve essere uguale o superiore all'intervallo minimo.",
        ) => "Das maximale Intervall muss mindestens so groß wie das minimale Intervall sein.",
        (Language::French, "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —") => {
            "Clics : 0 · Temps : 00:00 · Fréquence : 0,0/s · Moteur : —"
        }
        (Language::French, "Partenza tra {seconds} s") => "Démarrage dans {seconds} s",
        (Language::French, "Errore: {error}") => "Erreur : {error}",
        (Language::French, "Impossibile avviare il thread dei click.") => {
            "Impossible de démarrer le thread de clics."
        }
        (Language::French, "Profilo salvato: {path}") => "Profil enregistré : {path}",
        (Language::French, "Profilo caricato: {path}") => "Profil chargé : {path}",
        (Language::French, "Profilo duplicato: {path}") => "Profil dupliqué : {path}",
        (Language::French, "Errore profilo: {error}") => "Erreur de profil : {error}",
        (Language::French, "Errore nel leggere la cronologia: {error}") => {
            "Impossible de lire l’historique : {error}"
        }
        (Language::French, "Arresta in corso...") => "Arrêt en cours…",
        (Language::French, "Inserisci un intervallo valido (minimo 1 ms).") => {
            "Saisissez un intervalle valide (minimum 1 ms)."
        }
        (Language::French, "Avvio...") => "Démarrage…",
        (Language::German, "Click: 0  ·  Tempo: 00:00  ·  Media: 0,0/s  ·  Backend: —") => {
            "Klicks: 0 · Zeit: 00:00 · Rate: 0,0/s · Backend: —"
        }
        (Language::German, "Partenza tra {seconds} s") => "Start in {seconds} s",
        (Language::German, "Errore: {error}") => "Fehler: {error}",
        (Language::German, "Impossibile avviare il thread dei click.") => {
            "Klick-Thread konnte nicht gestartet werden."
        }
        (Language::German, "Profilo salvato: {path}") => "Profil gespeichert: {path}",
        (Language::German, "Profilo caricato: {path}") => "Profil geladen: {path}",
        (Language::German, "Profilo duplicato: {path}") => "Profil dupliziert: {path}",
        (Language::German, "Errore profilo: {error}") => "Profilfehler: {error}",
        (Language::German, "Errore nel leggere la cronologia: {error}") => {
            "Sitzungsverlauf konnte nicht gelesen werden: {error}"
        }
        (Language::German, "Arresta in corso...") => "Wird gestoppt…",
        (Language::German, "Inserisci un intervallo valido (minimo 1 ms).") => {
            "Gültiges Intervall eingeben (mindestens 1 ms)."
        }
        (Language::German, "Avvio...") => "Wird gestartet…",
        (Language::French, "Impostazioni · AutoClick") => "Paramètres · AutoClick",
        (Language::French, "Controllo semplice, click precisi.") => {
            "Contrôle simple, clics précis."
        }
        (Language::French, "Pronto") => "Prêt",
        (Language::French, "Avvia autoclicker") => "Démarrer l’autoclicker",
        (Language::French, "Impostazioni e profili…") => "Paramètres et profils…",
        (Language::French, "Impostazioni") => "Paramètres",
        (Language::French, "Modalità scura") => "Mode sombre",
        (Language::French, "CONFIGURAZIONE") => "CONFIGURATION",
        (Language::French, "Lingua") => "Langue",
        (Language::French, "Intervallo (ms)") => "Intervalle (ms)",
        (Language::French, "Intervallo massimo (ms)") => "Intervalle maximal (ms)",
        (Language::French, "Numero di operazioni (0 = infinito)") => {
            "Nombre d’opérations (0 = illimité)"
        }
        (Language::French, "Pulsante") => "Bouton",
        (Language::French, "Sinistro") => "Gauche",
        (Language::French, "Centrale") => "Milieu",
        (Language::French, "Destro") => "Droit",
        (Language::French, "Singolo") => "Simple",
        (Language::French, "Doppio") => "Double",
        (Language::French, "Pressione prolungata") => "Pression longue",
        (Language::French, "Modalità") => "Mode",
        (Language::French, "Bilanciato") => "Équilibré",
        (Language::French, "Precisione (più CPU)") => "Précision (plus de CPU)",
        (Language::French, "Timer") => "Minuteur",
        (Language::French, "Cursore attuale") => "Curseur actuel",
        (Language::French, "Coordinate fisse") => "Coordonnées fixes",
        (Language::French, "Posizione") => "Position",
        (Language::French, "Coordinata X") => "Coordonnée X",
        (Language::French, "Coordinata Y") => "Coordonnée Y",
        (Language::French, "Durata pressione (ms)") => "Durée de pression (ms)",
        (Language::French, "Ritardo avvio (ms)") => "Délai de démarrage (ms)",
        (Language::French, "Durata massima (ms)") => "Durée maximale (ms)",
        (Language::French, "Arresta al prossimo input fisico") => {
            "Arrêter à la prochaine action physique"
        }
        (Language::French, "Automatico") => "Automatique",
        (Language::French, "Backend") => "Moteur",
        (Language::French, "File profilo") => "Fichier de profil",
        (Language::French, "Carica profilo") => "Charger le profil",
        (Language::French, "Esporta profilo") => "Exporter le profil",
        (Language::French, "Duplica") => "Dupliquer",
        (Language::French, "Cronologia sessioni") => "Historique des sessions",
        (Language::French, "Indietro") => "Retour",
        (Language::French, "Ferma") => "Arrêter",
        (Language::French, "Arresto…") => "Arrêt…",
        (Language::French, "Arresto in corso…") => "Arrêt en cours…",
        (Language::French, "Connessione al backend…") => "Connexion au moteur…",
        (Language::French, "Completato") => "Terminé",
        (Language::French, "Fermato") => "Arrêté",
        (Language::French, "Hotkey globale: registrazione…") => {
            "Raccourci global : enregistrement…"
        }
        (Language::French, "Nessuna sessione registrata") => "Aucune session enregistrée",
        (Language::German, "Impostazioni · AutoClick") => "Einstellungen · AutoClick",
        (Language::German, "Controllo semplice, click precisi.") => {
            "Einfache Steuerung, präzise Klicks."
        }
        (Language::German, "Pronto") => "Bereit",
        (Language::German, "Avvia autoclicker") => "Autoclicker starten",
        (Language::German, "Impostazioni e profili…") => "Einstellungen und Profile…",
        (Language::German, "Impostazioni") => "Einstellungen",
        (Language::German, "Modalità scura") => "Dunkelmodus",
        (Language::German, "CONFIGURAZIONE") => "KONFIGURATION",
        (Language::German, "Lingua") => "Sprache",
        (Language::German, "Intervallo (ms)") => "Intervall (ms)",
        (Language::German, "Intervallo massimo (ms)") => "Maximales Intervall (ms)",
        (Language::German, "Numero di operazioni (0 = infinito)") => {
            "Anzahl der Vorgänge (0 = unbegrenzt)"
        }
        (Language::German, "Pulsante") => "Maustaste",
        (Language::German, "Sinistro") => "Links",
        (Language::German, "Centrale") => "Mitte",
        (Language::German, "Destro") => "Rechts",
        (Language::German, "Singolo") => "Einzeln",
        (Language::German, "Doppio") => "Doppelt",
        (Language::German, "Pressione prolungata") => "Gedrückt halten",
        (Language::German, "Modalità") => "Modus",
        (Language::German, "Bilanciato") => "Ausgewogen",
        (Language::German, "Precisione (più CPU)") => "Präzision (mehr CPU)",
        (Language::German, "Timer") => "Zeitgeber",
        (Language::German, "Cursore attuale") => "Aktueller Cursor",
        (Language::German, "Coordinate fisse") => "Feste Koordinaten",
        (Language::German, "Posizione") => "Position",
        (Language::German, "Coordinata X") => "X-Koordinate",
        (Language::German, "Coordinata Y") => "Y-Koordinate",
        (Language::German, "Durata pressione (ms)") => "Drückdauer (ms)",
        (Language::German, "Ritardo avvio (ms)") => "Startverzögerung (ms)",
        (Language::German, "Durata massima (ms)") => "Maximale Dauer (ms)",
        (Language::German, "Arresta al prossimo input fisico") => {
            "Bei nächster physischer Eingabe stoppen"
        }
        (Language::German, "Automatico") => "Automatisch",
        (Language::German, "Backend") => "Backend",
        (Language::German, "File profilo") => "Profil-Datei",
        (Language::German, "Carica profilo") => "Profil laden",
        (Language::German, "Esporta profilo") => "Profil exportieren",
        (Language::German, "Duplica") => "Duplizieren",
        (Language::German, "Cronologia sessioni") => "Sitzungsverlauf",
        (Language::German, "Indietro") => "Zurück",
        (Language::German, "Ferma") => "Stoppen",
        (Language::German, "Arresto…") => "Wird gestoppt…",
        (Language::German, "Arresto in corso…") => "Wird gestoppt…",
        (Language::German, "Connessione al backend…") => "Backend wird verbunden…",
        (Language::German, "Completato") => "Abgeschlossen",
        (Language::German, "Fermato") => "Gestoppt",
        (Language::German, "Hotkey globale: registrazione…") => {
            "Globaler Hotkey: wird registriert…"
        }
        (Language::German, "Nessuna sessione registrata") => "Keine Sitzungen aufgezeichnet",
        (_, _) => it,
    }
    .to_owned()
}
