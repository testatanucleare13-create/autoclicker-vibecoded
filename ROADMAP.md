# Autoclicker – Development Roadmap

## Obiettivo del progetto

Trasformare Autoclicker in un'applicazione desktop multipiattaforma, stabile, modulare, performante e ricca di funzionalità.

Piattaforme principali:
- Linux (X11 e Wayland)
- Windows

L'applicazione deve mantenere un'architettura modulare, con una netta separazione tra GUI, motore e backend di input.

## Regole fondamentali per gli agenti AI

1. Prima di modificare un modulo, analizzarne l'implementazione attuale.
2. Non riscrivere componenti funzionanti senza una motivazione tecnica concreta.
3. Non introdurre duplicazioni di codice.
4. Non inserire logica applicativa complessa nella GUI.
5. Il motore deve rimanere indipendente dalla GUI.
6. I backend devono mantenere interfacce coerenti.
7. Ogni modifica deve preservare la compatibilità multipiattaforma.
8. Aggiungere o aggiornare test quando si modifica la logica.
9. Non introdurre dipendenze esterne senza valutarne la necessità.
10. Non implementare funzionalità non richieste durante un intervento.
11. Aggiornare questo documento quando una voce viene completata.
12. Non dichiarare completato un intervento senza aver eseguito le verifiche appropriate.

## P0 – Stabilità e architettura

Obiettivo: consolidare il progetto dopo il big refactoring.

- [x] Eseguire un audit dell'architettura attuale.
- [x] Verificare la separazione tra GUI e motore.
- [x] Valutare la separazione di engine.rs in timer, scheduler ed eventi: timer, scheduler e statistiche sono stati estratti in moduli autonomi; il coordinatore e i test mantengono un'interfaccia interna compatibile. La gestione eventi resta nello scheduler perché non costituisce ancora una responsabilità separata.
- [x] Mantenere engine.rs come coordinatore del motore.
- [x] Verificare le interfacce dei backend; i metodi click ridondanti sono stati rimossi (incluso il backend Windows) e press/release sono l'interfaccia usata dal motore.
- [x] Migliorare i test indipendenti del motore: test mock coprono sequenze single/double/hold, coordinate fisse e correnti, stop_on_input, errore move/press/release, stop su delay/hold/double-click/intervallo, limiti `max_runtime_ms`, `benchmark_clicks` e reset/percentili di `RuntimeStats`.
- [~] Verificare la gestione dei thread: i worker di click GUI e il listener hotkey Linux vengono conservati e attesi alla chiusura; setup/bind/ascolto del portale `GlobalShortcuts` sono cancellabili con `session.close()` limitato (250 ms), il leak `oeffis` sui percorsi di errore Wayland è corretto, la chiusura GTK rimuove `status_timer` e bilancia il refcount di `settings_window`, e la GUI Windows usa `stop_and_join_worker()` senza tenere il lock `APP` durante `join()` con `KillTimer` su `WM_CLOSE`/`WM_DESTROY` e arresto worker prima del riavvio lingua. Restano da verificare la chiusura Windows a runtime e il ciclo del portale durante la chiusura reale (oltre ad allineare `change_language` su Linux).
- [~] Verificare la sincronizzazione degli eventi: testano stop durante hold, wake su finish e start concorrenti (un solo worker può partire), oltre a errori press/release; resta da verificare il coordinamento GUI tra chiusura e aggiornamenti UI in runtime.
- [x] Tentare sempre il rilascio dopo press, anche in caso di errore di press o arresto durante hold; un errore del backend durante release non può essere risolto dal motore.
- [~] Verificare il comportamento di arresto immediato: le attese sono interrompibili, ma le chiamate backend sincrone non lo sono.
- [~] Testare la compilazione su Linux e Windows: Linux verificato localmente; Windows verificato con `cargo check --target x86_64-pc-windows-gnu`, ma runtime e GUI restano da verificare.
- [~] Individuare e correggere eventuali regressioni: `cargo fmt --check`, `cargo check`, `cargo test` (46 test) e `git diff --check` passano su Linux; restano da verificare Windows e la chiusura in una sessione GUI reale.

Criterio di completamento:
Motore stabile, testabile indipendentemente dalla GUI e con gestione sicura degli errori.

## P1 – Funzionalità principali e UX

Obiettivo: migliorare sensibilmente l'esperienza utente.

- [~] Selettore visivo delle coordinate del mouse: aggiunti lettura posizione cursore multipiattaforma (`XQueryPointer` su X11/XWayland, `GetCursorPos` su Windows) e cattura assistita con conto alla rovescia (3 s) in GTK4 e Win32; restano da verificare le GUI a runtime su Linux e Windows.
- [~] Anteprima delle coordinate selezionate: aggiunti etichetta live delle coordinate selezionate e pulsante `Anteprima` con spostamento cursore (`move_cursor_preview`) su Linux (GTK4) e Windows (Win32); restano da verificare le GUI a runtime su Linux e Windows.
- [x] Gestione di più punti di click: punti ordinati configurabili da CLI, profilo e GUI Linux/Windows; il motore cicla i punti per operazione.
- [~] Sequenze di click personalizzabili: passi click/pause configurabili da CLI/profili, editor con aggiunta/rimozione passi su Linux e campo testuale su Windows; resta la modifica e il riordino dei passi.
- [~] Macro CLI e profili: passi click con intervalli distinti e pause, ripetibili con `count`; resta da aggiungere l'editor nella GUI.
- [~] Hotkey personalizzabili: Linux accetta `AUTOCLICKER_HOTKEY` per il trigger preferito; la configurazione GUI e il supporto Windows restano da aggiungere.
- [~] Miglioramento del sistema di profili: validazione dei valori e scrittura tramite file temporaneo; restano da completare gestione versioni, importazione/esportazione robusta e UX GUI.
- [ ] Importazione ed esportazione dei profili.
- [~] Indicatore visivo dello stato del motore: aggiunto `EngineState` in `RunControl` (`Idle`, `Starting`, `Running`, `Stopping`, `Error`) con badge visivo in GTK4 e Win32 e traduzioni i18n; restano da verificare le GUI a runtime su Linux e Windows.
- [~] Miglioramento della gestione degli errori nella GUI: aggiunti banner di errore dedicati e chiudibili nella finestra principale e nelle impostazioni GTK4, validazione percorso profilo vuoto, etichetta di errore dedicata in Win32 con testo rosso (`WM_CTLCOLORSTATIC`) e traduzioni i18n; restano da verificare le GUI a runtime su Linux e Windows.
- [~] Validazione dei parametri: `validate_options` estesa con limiti massimi sicuri (`MAX_INTERVAL_MS`, `MAX_HOLD_MS`, `MAX_DELAY_MS`, `MAX_RUNTIME_MS`), controllo `hold_ms >= 1` in modalità Hold, validazione macro e riuso condiviso in CLI, profili, GUI GTK4 e GUI Win32 (lettura numerica rigorosa); restano da verificare le GUI a runtime su Linux e Windows.

Nota avanzamento: il limite `max_runtime_ms` ora limita anche le attese interne di HOLD e doppio click; test dedicati verificano il rilascio del pulsante e l'omissione del secondo click oltre la scadenza.

Criterio di completamento:
L'utente può configurare, salvare e riutilizzare facilmente le proprie automazioni.

## P2 – Funzionalità avanzate

Obiettivo: differenziare Autoclicker dagli autoclicker tradizionali.

- [ ] Editor visuale delle macro.
- [ ] Scheduler con avvio e arresto programmati.
- [ ] Dashboard delle statistiche.
- [ ] Grafici di jitter e precisione.
- [ ] Gestione avanzata dei profili.
- [ ] Importazione ed esportazione delle macro.
- [ ] System tray.
- [x] Temi chiaro e scuro: la GUI Linux permette di alternare tema chiaro e scuro.
- [ ] Preset di configurazione.
- [ ] Benchmark comparativi dei backend.

## P3 – Distribuzione e maturità

Obiettivo: rendere il progetto pronto per una distribuzione pubblica.

- [ ] GitHub Actions per compilazioni automatiche.
- [ ] Release automatiche.
- [ ] Pacchetti aggiornati per Linux e Windows.
- [ ] Documentazione tecnica.
- [ ] Guida per gli utenti.
- [ ] Changelog.
- [ ] Logging diagnostico.
- [ ] Test su differenti distribuzioni Linux.
- [ ] Firma e verifica degli artefatti.

## P4 – Espansione futura

Obiettivo: ampliare l'ecosistema.

- [ ] Supporto macOS.
- [ ] Sistema di plugin.
- [ ] Libreria di macro condivisibili.
- [ ] Sincronizzazione delle configurazioni.
- [ ] Personalizzazione avanzata dell'interfaccia.
- [ ] Automazioni complesse.

## Modalità di lavoro

Le priorità devono essere affrontate in ordine:

P0 → P1 → P2 → P3 → P4

Non iniziare una nuova priorità se quella precedente presenta problemi critici irrisolti.

Per ogni attività:

1. Analizzare il codice esistente.
2. Individuare i file interessati.
3. Proporre un piano di implementazione.
4. Attendere conferma per modifiche architetturali importanti.
5. Implementare la modifica.
6. Eseguire test e controlli di compilazione.
7. Verificare eventuali regressioni.
8. Aggiornare la checklist di questo documento.

Non considerare una funzionalità completata solo perché il codice è stato scritto: deve essere verificata.

## Stato del progetto

La roadmap è un documento vivo e deve essere aggiornato durante lo sviluppo.

Le funzionalità già esistenti non devono essere reimplementate. Prima di iniziare ogni attività, verificare sempre lo stato attuale del repository.
