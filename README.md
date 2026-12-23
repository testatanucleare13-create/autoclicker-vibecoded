# Autoclicker

Autoclicker per Linux e Windows, con interfaccia grafica nativa su entrambe le piattaforme. È scritto in Rust senza crate esterni. Su Linux usa GTK4 e invia eventi via XTest su X11 oppure tramite il portale RemoteDesktop/libei su Wayland. Su Windows usa Win32 e `SendInput`. Il motore temporale è separato dalla GUI e mantiene il backend aperto durante la sessione.

## Compilazione

Su Linux servono Rust/Cargo e le librerie di sviluppo GTK4, `libX11`, `libXtst`, `libei` e `liboeffis`. Su Windows servono Rust/Cargo e il linker Windows (MSVC oppure MinGW); non servono librerie esterne.

```sh
cargo build --release
```

L'eseguibile è `target/release/autoclicker`. Avvialo senza argomenti per aprire la finestra grafica.

## Uso

L'interfaccia grafica è disponibile in 28 lingue: italiano, inglese, francese, tedesco, spagnolo, portoghese, olandese, tedesco svizzero (`de-CH`), polacco, rumeno, ceco, slovacco, ungherese, svedese, norvegese, danese, finlandese, catalano, croato, turco, greco, russo, ucraino, bulgaro, giapponese, coreano, cinese semplificato (`zh-CN`) e cinese tradizionale (`zh-TW`). Scegli la lingua dal menu della finestra (la modifica riavvia l'app e viene salvata). In alternativa, `AUTOCLICKER_LANG=fr ./target/release/autoclicker` forza una lingua per quell'avvio; senza una scelta salvata usa la lingua del sistema.

```sh
./target/release/autoclicker --interval-ms 10 --button left --count 100
```

Per aprire esplicitamente la finestra: `./target/release/autoclicker --gui`.

I profili si possono caricare ed esportare dalla finestra Linux tramite il campo “File profilo”, oppure dalla CLI con `--load-profile profilo.toml` e `--save-profile profilo.json`. L'estensione `.toml` seleziona TOML; JSON è il formato predefinito. Il caricamento può essere seguito da altre opzioni CLI per sovrascrivere singoli valori. `--save-profile` esporta e termina senza avviare i click.

La GUI include “Duplica” per creare una copia del profilo indicato nel campo. Dalla CLI si possono combinare più `--load-profile` in sequenza: i valori del file successivo prevalgono su quelli precedenti. `--history` mostra le sessioni registrate; la GUI mostra le ultime cinque. La cronologia CSV in Linux è salvata sotto `$XDG_STATE_HOME/autoclicker/` oppure `~/.local/state/autoclicker/`, e su Windows sotto `%LOCALAPPDATA%/autoclicker/`.

### Hotkey globale su Hyprland

La GUI Linux registra una scorciatoia tramite il portale XDG GlobalShortcuts e registra l'app host come `it.autoclicker`. Il trigger predefinito è `CTRL+ALT+K`; puoi personalizzarlo all'avvio con `AUTOCLICKER_HOTKEY`, per esempio `AUTOCLICKER_HOTKEY=CTRL+ALT+J ./target/release/autoclicker`. Su Hyprland il portale non applica il `preferred_trigger`; aggiungi quindi al config Lua caricato da Hyprland:

```lua
hl.bind("CTRL + ALT + K", hl.dsp.global("it.autoclicker:toggle-autoclicker-ctrl-alt-k"))
```

Ricarica la configurazione con `hyprctl reload`, avvia l'autoclicker e verifica l'ID con `hyprctl globalshortcuts`. La pressione di `Ctrl+Alt+K` alterna avvio e arresto. Poiché Hyprland non restituisce il trigger configurato al portale, l'app mostra l'istruzione Lua fino alla prima attivazione; dopo aver ricevuto il primo evento mostra la hotkey come attiva. I pacchetti installano anche `it.autoclicker.desktop`, necessario al portale per associare l'app ID.

La finestra mostra click, durata, media al secondo, jitter, latenza delle chiamate al backend, errori e backend attivo. I contatori ripartono a ogni sessione. La cronologia conserva click, durata e media. In Linux mostra inoltre i display rilevati e se il portale D-Bus espone RemoteDesktop. La CLI stampa il riepilogo al termine dell'esecuzione.

Opzioni CLI: `--interval-ms N`, `--button left|middle|right`, `--count N`, `--backend auto|x11|wayland|windows`, `--mode single|double|hold`, `--timer balanced|precision`, `--position current|fixed`, `--x N`, `--y N`, `--points X,Y;X,Y` e `--hold-ms N`. `--count` indica il numero di operazioni pianificate (0 = infinito); in modalità `double` ogni operazione invia due click, mentre le statistiche riportano i click effettivi. I default sono 10 ms, click sinistro, conteggio infinito, backend automatico, modalità singola, timer bilanciato, cursore attuale e pressione di 500 ms. Per esempio: `autoclicker --mode double --position fixed --x 640 --y 360 --count 20` oppure `autoclicker --points '100,200;400,500' --count 20`. Interrompi l'esecuzione infinita con Ctrl+C.

La CLI supporta macro con `--macro`, e le GUI Linux e Windows includono un campo Macro per inserire la stessa sequenza: `click:NUMERO@INTERVALLO[-MASSIMO]` invia quel numero di operazioni con intervallo fisso o casuale, mentre `pause:MS` attende la durata indicata. Esempio: `autoclicker --count 2 --macro 'click:3@100-250,pause:1000,click:1@50'`. `--count` ripete l'intera sequenza; `0` la ripete senza limite. La modalità selezionata (`single`, `double` o `hold`) si applica a ogni operazione click e le statistiche continuano a contare i click effettivi. Le macro si salvano anche nei profili CLI JSON/TOML tramite il campo `macro`. Su Linux l'editor include controlli per aggiungere passi click e pause e rimuovere l'ultimo passo; su Windows è disponibile l'inserimento della sequenza testuale. Riordino e modifica dei singoli passi restano da completare.

Per misurare il timer senza confondere i risultati con l'invio dei click, esegui `autoclicker --benchmark-timer 1000 --interval-ms 10 --timer balanced` (oppure `precision`). Il benchmark attende le scadenze monotone e riporta il ritardo medio, p95, p99 e massimo. Non apre il backend di input, non invia click e non registra una sessione nella cronologia. I risultati misurano comunque la schedulazione del sistema operativo e possono variare con carico, alimentazione e attività concorrenti del dispositivo.

Il timer bilanciato usa un'attesa risvegliabile e interrompibile, senza polling ogni 20 ms. Il timer di precisione dorme fino agli ultimi 200 µs e poi attende attivamente: limita la sola attesa attiva agli ultimi 200 µs per scadenza, ma può aumentare l'uso CPU. Il motore usa scadenze monotone, evita raffiche di recupero se il sistema è in ritardo e non alloca memoria per ogni click. Jitter e latenza mostrati sono misure software: la latenza backend copre la chiamata di invio, non il momento in cui il compositor o l'applicazione presenta il click.

Le GUI consentono di impostare intervallo (Linux anche casuale), ritardo iniziale, durata massima e stop al successivo input fisico. Il ritardo pianifica l'avvio relativo alla pressione di Avvia; la durata massima pianifica l'arresto automatico. La CLI espone `--interval-max-ms`, `--delay-ms`, `--max-runtime-ms` e `--stop-on-input`. Lo stop su input fisico funziona su X11/XWayland e Windows; il portale Wayland su Hyprland non offre la cattura globale necessaria.

Le modalità disponibili sono click singolo, doppio click (50 ms tra i due eventi) e pressione mantenuta per la durata impostata. La posizione fissa sposta il puntatore alle coordinate dello schermo prima di cliccare; `--points '100,200;400,500'` alterna in ordine i punti e ricomincia dal primo. La posizione corrente lascia il puntatore dov'è.

La sessione Wayland richiede che il backend del compositor esponga XDG RemoteDesktop v2. In modalità automatica, se il portale rifiuta la sessione e `DISPLAY` è disponibile, l'app prova X11/XWayland e mostra un avviso: quel ripiego può raggiungere solo applicazioni X11, non finestre Wayland native. Wayland consente il click sulla posizione attuale del cursore; le coordinate fisse non sono disponibili tramite il backend attuale. La libreria liboeffis usata per la sessione non espone le opzioni `persist_mode` e `restore_token`, quindi l'app non può salvare l'autorizzazione del portale; la conferma dipende dal compositor.

Su Windows `SendInput` rispetta i limiti di integrità/UIPI del sistema e non può iniettare input in finestre con privilegi superiori. L'intervallo è una richiesta: la latenza effettiva dipende dal sistema operativo.

## Pacchetti Linux

Per creare e installare un pacchetto Debian/Ubuntu, installa le dipendenze di compilazione indicate sopra e `dpkg-dev`, poi esegui `bash packaging/build-deb.sh`. Il `.deb` viene creato in `target/` e installato con `sudo dpkg -i`.

Per generare un AppImage servono `linuxdeploy` con il plugin AppImage, oltre alle dipendenze di compilazione. Esegui `bash packaging/build-appimage.sh`; l'immagine viene salvata in `target/`. XDG RemoteDesktop e il backend del compositor restano servizi del sistema ospite anche quando l'app è distribuita come AppImage.

Su Arch Linux installa `base-devel`, Rust/Cargo e le dipendenze native dichiarate nel `PKGBUILD`, poi esegui `bash packaging/build-arch.sh`; il pacchetto `.pkg.tar.zst` viene scritto in `target/` e installato con `sudo pacman -U`.

## Windows portable

Da PowerShell su Windows con Rust installato, esegui `./packaging/build-windows-portable.ps1`. Crea `target/autoclicker-<version>-windows-x86_64-portable.zip`, contenente l'eseguibile, l'icona e il manifest DPI-aware. Estrai la cartella e avvia `autoclicker.exe`; non richiede installazione.

## Verifica

`cargo test` esegue i test del parser JSON/TOML dei profili, delle importazioni multiple, degli intervalli e del timer interrompibile.
