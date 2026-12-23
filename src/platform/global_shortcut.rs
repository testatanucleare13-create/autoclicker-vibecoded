use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use futures_util::StreamExt;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

pub(crate) fn listen(
    toggle: Arc<AtomicBool>,
    status: Arc<Mutex<String>>,
    stop: Arc<AtomicBool>,
) -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("runtime hotkey non avviabile: {error}"))?;
    runtime.block_on(async move {
        let app_id = ashpd::AppID::try_from("it.autoclicker")
            .map_err(|error| format!("app ID del portale non valido: {error}"))?;
        ashpd::register_host_app(app_id)
            .await
            .map_err(|error| format!("registrazione app ID nel portale fallita: {error}"))?;
        let portal = GlobalShortcuts::new()
            .await
            .map_err(|error| format!("portale GlobalShortcuts non disponibile: {error}"))?;
        let session = portal
            .create_session(Default::default())
            .await
            .map_err(|error| format!("creazione sessione hotkey fallita: {error}"))?;
        let shortcut = NewShortcut::new(
            "toggle-autoclicker-ctrl-alt-k",
            "Avvia o ferma l'autoclicker",
        )
        .preferred_trigger("CTRL+ALT+K");
        let request = portal
            .bind_shortcuts(&session, &[shortcut], None, Default::default())
            .await
            .map_err(|error| format!("registrazione hotkey fallita: {error}"))?;
        let response = request
            .response()
            .map_err(|error| format!("il portale non ha accettato la hotkey: {error}"))?;
        let bound = response
            .shortcuts()
            .iter()
            .find(|shortcut| shortcut.id() == "toggle-autoclicker-ctrl-alt-k")
            .ok_or_else(|| {
                format!(
                    "il portale non ha registrato la hotkey; scorciatoie restituite: {}",
                    response
                        .shortcuts()
                        .iter()
                        .map(|shortcut| shortcut.id())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
        *status.lock().unwrap() = if bound.trigger_description().is_empty() {
            "Shortcut registrata. Aggiungi al config Lua: hl.bind(\"CTRL + ALT + K\", hl.dsp.global(\"it.autoclicker:toggle-autoclicker-ctrl-alt-k\"))".into()
        } else {
            format!("Hotkey globale: {}", bound.trigger_description())
        };
        let mut activated = portal
            .receive_activated()
            .await
            .map_err(|error| format!("ascolto hotkey fallito: {error}"))?;
        loop {
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => {
                    if stop.load(Ordering::Acquire) {
                        break;
                    }
                }
                event = activated.next() => match event {
                    Some(event) if event.shortcut_id() == "toggle-autoclicker-ctrl-alt-k" => {
                        toggle.store(true, Ordering::Release);
                        *status.lock().unwrap() = "Hotkey globale attiva: Ctrl+Alt+K".into();
                    }
                    Some(_) => {}
                    None => return Err("ascolto della hotkey terminato".into()),
                }
            }
        }
        Ok(())
    })
}
