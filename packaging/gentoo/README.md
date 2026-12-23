# Overlay Gentoo sperimentale

L'ebuild `app-misc/autoclicker/autoclicker-0.1.0.ebuild` compila il programma con
Cargo in modalità offline tramite `cargo.eclass` e installa il binario, la voce
.desktop e l'icona.

## Prova locale

Copia `packaging/gentoo/app-misc/autoclicker` in un overlay Gentoo (per esempio
`/var/db/repos/local/app-misc/autoclicker`), poi genera il Manifest e compila:

```sh
cd /var/db/repos/local/app-misc/autoclicker
ebuild autoclicker-0.1.0.ebuild manifest
emerge -av =app-misc/autoclicker-0.1.0
```

GTK4, X11/XTest e libei sono dichiarati come dipendenze. Il backend Wayland
richiede anche liboeffis: verificare che la versione Gentoo installata da
`dev-libs/libei` installi la libreria e i file di sviluppo liboeffis. Se non li
fornisce, servirà un ebuild overlay dedicato per liboeffis prima che il backend
Wayland possa essere collegato.

Questo è un primo ebuild non ancora validato con Portage su Gentoo; le versioni
delle crate provengono dal `Cargo.lock` del progetto.
