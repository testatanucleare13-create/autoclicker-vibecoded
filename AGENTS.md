# Guida per agenti e collaboratori

## Obiettivo del progetto

AutoClick è un autoclicker scritto in Rust con GUI nativa su Linux e Windows. Il motore temporale e le funzioni CLI sono in `src/main.rs` e `src/engine.rs`; le GUI sono implementate direttamente tramite GTK4 e Win32, senza crate GUI.

## Mappa del codice

- `src/main.rs`: CLI, profili, cronologia sessioni e collegamento tra motore e GUI.
- `src/engine.rs`: facciata pubblica del motore; `src/engine/timer.rs` gestisce attese e benchmark timer, `src/engine/scheduler.rs` orchestra cicli e macro, `src/engine/events.rs` gestisce backend, press/release e statistiche.
- `src/i18n.rs`: scelta lingua, persistenza della preferenza e traduzioni UI.
- `src/gui/linux.rs`: GUI GTK4, profili, hotkey, tema e stato Linux.
- `src/gui/windows.rs`: GUI Win32 e stato Windows.
- `src/platform.rs` e `src/platform/`: backend X11, Wayland e Windows, hotkey globale.
- `packaging/`: script e metadati dei pacchetti.
- `README.md`: istruzioni utente, dipendenze e funzioni disponibili.

## Regole di lavoro

- Mantieni Linux e Windows allineati quando una modifica riguarda UI, lingua o comportamento condiviso.
- Per aggiungere una lingua, aggiorna `Language`, il parsing del locale, `language_index`, `choose_language`, le traduzioni in `t`, e le opzioni del selettore in entrambe le GUI. Aggiorna anche il README.
- Conserva i codici lingua stabili usati nel file di preferenza e supporta `AUTOCLICKER_LANG` come override.
- Non tradurre stringhe tecniche necessarie a profili, CLI, backend o protocolli. Traduci il testo mostrato all’utente.
- Le GUI usano FFI e callback native: mantieni firme, lifetime dei buffer C e indici dei dropdown coerenti con le liste.
- Non aggiungere dipendenze senza una necessità concreta; GTK e Win32 sono chiamati direttamente.
- Evita di cambiare opzioni CLI o formato dei profili durante lavori limitati alla GUI.

## Verifiche

Esegui prima:

```sh
cargo fmt --check
cargo check
cargo test
```

Su Linux, il linking richiede GTK4, GLib/GObject/GIO, libei, liboeffis, X11 e Xtst. La verifica visiva della GUI richiede una sessione grafica funzionante (`DISPLAY` o `WAYLAND_DISPLAY`); la presenza delle variabili da sola non garantisce che il display sia accessibile. Per Windows, verifica anche la compilazione per il target Windows quando il toolchain è disponibile.

## Lavori noti e limiti

- Le traduzioni non sono ancora complete: alcune statistiche, messaggi dinamici ed errori dei backend possono restare in italiano nelle lingue aggiunte.
- La GUI Windows espone meno impostazioni rispetto a quella Linux; non assumere che le due piattaforme abbiano feature identiche.
- Il nome “tedesco svizzero” seleziona il locale `de-CH`, ma al momento riusa le traduzioni tedesche standard. Non è una traduzione dialettale svizzero-tedesca.
- L’ambiente di sviluppo può non avere un display grafico accessibile; in quel caso dichiara il limite invece di considerare un avvio fallito una verifica visiva riuscita.

Quando affronti uno di questi lavori, prima individua tutte le stringhe o i call site coinvolti su entrambe le piattaforme, poi aggiorna i test/documentazione pertinenti e riporta chiaramente ciò che non è stato possibile verificare.

# Instructions for AI Coding Agents

## Project conventions

- Respect the existing Rust architecture.
- Prefer small, incremental changes.
- Avoid monolithic modules.
- Keep GUI, core engine and platform backends separated.
- Reuse existing abstractions whenever possible.
- Follow existing naming and formatting conventions.

## Before coding

- Inspect the relevant source files.
- Read ROADMAP.md.
- Identify existing implementations before creating new ones.
- Explain the proposed changes.
- Identify potential cross-platform compatibility issues.

## During implementation

- Do not perform unrelated refactoring.
- Do not remove existing functionality without approval.
- Avoid unnecessary dependencies.
- Keep platform-specific code isolated.
- Handle errors explicitly.
- Maintain safe input-release behavior.

## After implementation

- Run cargo fmt --check.
- Run cargo check.
- Run relevant cargo test commands.
- Run platform-specific checks when available.
- Report all modified files.
- Report tests executed and their results.
- Update ROADMAP.md when an item is genuinely complete.

## Important

Never claim that Windows, X11 or Wayland functionality has been verified unless the corresponding environment was actually tested.
