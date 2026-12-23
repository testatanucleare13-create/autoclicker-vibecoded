use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use futures_util::StreamExt;
use std::{
    future::Future,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

const STOP_POLL_INTERVAL: Duration = Duration::from_millis(50);
const SESSION_CLOSE_TIMEOUT: Duration = Duration::from_millis(250);

async fn wait_for_stop(stop: &AtomicBool) {
    while !stop.load(Ordering::Acquire) {
        tokio::time::sleep(STOP_POLL_INTERVAL).await;
    }
}

async fn run_until_stopped<F, T>(stop: &AtomicBool, future: F) -> Option<T>
where
    F: Future<Output = T>,
{
    if stop.load(Ordering::Acquire) {
        return None;
    }
    tokio::select! {
        biased;
        _ = wait_for_stop(stop) => None,
        value = future => Some(value),
    }
}

pub(crate) fn listen(
    toggle: Arc<AtomicBool>,
    status: Arc<Mutex<String>>,
    stop: Arc<AtomicBool>,
    preferred_trigger: String,
) -> Result<(), String> {
    if stop.load(Ordering::Acquire) {
        return Ok(());
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("runtime hotkey non avviabile: {error}"))?;
    runtime.block_on(async move {
        let Some(setup) = run_until_stopped(&stop, async {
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
            Ok::<_, String>((portal, session))
        })
        .await
        else {
            return Ok(());
        };
        let (portal, session) = setup?;

        let result = run_until_stopped(&stop, async {
            let shortcut = NewShortcut::new(
                "toggle-autoclicker-ctrl-alt-k",
                "Avvia o ferma l'autoclicker",
            )
            .preferred_trigger(preferred_trigger.as_str());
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
                format!("Shortcut registrata. Aggiungi al config Lua: hl.bind(\"{}\", hl.dsp.global(\"it.autoclicker:toggle-autoclicker-ctrl-alt-k\"))", preferred_trigger.replace('+', " + "))
            } else {
                format!("Hotkey globale: {}", bound.trigger_description())
            };
            let mut activated = portal
                .receive_activated()
                .await
                .map_err(|error| format!("ascolto hotkey fallito: {error}"))?;
            while let Some(event) = activated.next().await {
                if event.shortcut_id() == "toggle-autoclicker-ctrl-alt-k" {
                    toggle.store(true, Ordering::Release);
                    *status.lock().unwrap() = format!("Hotkey globale attiva: {}", preferred_trigger);
                }
            }
            Err("ascolto della hotkey terminato".into())
        })
        .await;

        let _ = tokio::time::timeout(SESSION_CLOSE_TIMEOUT, session.close()).await;
        result.unwrap_or(Ok(()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn listen_returns_immediately_when_stop_is_already_set() {
        let toggle = Arc::new(AtomicBool::new(false));
        let status = Arc::new(Mutex::new("init".to_string()));
        let stop = Arc::new(AtomicBool::new(true));

        let result = listen(toggle.clone(), status.clone(), stop, "CTRL+ALT+K".into());

        assert_eq!(result, Ok(()));
        assert!(!toggle.load(Ordering::Acquire));
        assert_eq!(status.lock().unwrap().as_str(), "init");
    }

    #[test]
    fn run_until_stopped_skips_future_when_already_stopped() {
        let stop = AtomicBool::new(true);
        let polled = AtomicBool::new(false);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();

        let result = runtime.block_on(run_until_stopped(&stop, async {
            polled.store(true, Ordering::Release);
            42
        }));

        assert_eq!(result, None);
        assert!(!polled.load(Ordering::Acquire));
    }

    #[test]
    fn run_until_stopped_returns_completed_value() {
        let stop = AtomicBool::new(false);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();

        let result = runtime.block_on(run_until_stopped(&stop, async { 7 }));

        assert_eq!(result, Some(7));
    }

    #[test]
    fn run_until_stopped_cancels_pending_future_on_stop() {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_sender = stop.clone();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();

        let notifier = thread::spawn(move || {
            thread::sleep(Duration::from_millis(20));
            stop_sender.store(true, Ordering::Release);
        });

        let result = runtime.block_on(run_until_stopped(&stop, std::future::pending::<()>()));
        notifier.join().unwrap();

        assert_eq!(result, None);
    }

    #[test]
    fn run_until_stopped_exits_on_stop_even_with_always_ready_stream() {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_sender = stop.clone();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();

        let notifier = thread::spawn(move || {
            thread::sleep(Duration::from_millis(20));
            stop_sender.store(true, Ordering::Release);
        });

        let result = runtime.block_on(run_until_stopped(&stop, async {
            loop {
                tokio::task::yield_now().await;
            }
        }));
        notifier.join().unwrap();

        assert_eq!(result, None);
    }
}
