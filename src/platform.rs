use crate::{Backend, engine::InputBackend};

#[cfg(target_os = "linux")]
#[path = "platform/global_shortcut.rs"]
pub(crate) mod global_shortcut;
#[cfg(target_os = "linux")]
#[path = "platform/hyprland.rs"]
mod hyprland;
#[cfg(target_os = "macos")]
#[path = "platform/macos_input.rs"]
mod macos_input;
#[cfg(target_os = "linux")]
#[path = "platform/wayland.rs"]
mod wayland;
#[cfg(target_os = "windows")]
#[path = "platform/windows_input.rs"]
mod windows_input;
#[cfg(any(
    target_os = "linux",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd"
))]
#[path = "platform/x11.rs"]
mod x11;

/// Concrete, statically dispatched input backend for the current target OS.
pub(crate) enum Clicker {
    #[cfg(target_os = "linux")]
    X11(x11::Display),
    #[cfg(target_os = "linux")]
    Wayland(wayland::Session),
    #[cfg(target_os = "linux")]
    Hyprland(hyprland::Session),
    #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
    X11(x11::Display),
    #[cfg(target_os = "windows")]
    Windows(windows_input::Clicker),
    #[cfg(target_os = "macos")]
    MacOS(macos_input::Clicker),
}

impl Clicker {
    pub(crate) fn open(backend: Backend) -> Result<Self, String> {
        #[cfg(target_os = "linux")]
        {
            return match backend {
                Backend::Auto if std::env::var_os("WAYLAND_DISPLAY").is_some() => {
                    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
                        if let Ok(session) = hyprland::Session::open() {
                            return Ok(Self::Hyprland(session));
                        }
                    }
                    match wayland::Session::open() {
                        Ok(session) => Ok(Self::Wayland(session)),
                        Err(wayland_error) if std::env::var_os("DISPLAY").is_some() => {
                            eprintln!(
                                "Wayland non disponibile ({wayland_error}); ripiego su X11/XWayland, valido solo per finestre X11."
                            );
                            x11::Display::open().map(Self::X11).map_err(|x11_error| {
                                format!("Wayland: {wayland_error}; fallback X11: {x11_error}")
                            })
                        }
                        Err(error) => Err(error),
                    }
                }
                Backend::Auto | Backend::X11 => x11::Display::open().map(Self::X11),
                Backend::Wayland if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() => {
                    hyprland::Session::open().map(Self::Hyprland)
                }
                Backend::Wayland => wayland::Session::open().map(Self::Wayland),
                Backend::Windows => Err("il backend Windows non è disponibile su Linux".into()),
                Backend::MacOS => Err("il backend macOS non è disponibile su Linux".into()),
            };
        }

        #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
        {
            return match backend {
                Backend::Auto | Backend::X11 => x11::Display::open().map(Self::X11),
                Backend::Wayland => Err("il backend Wayland non è disponibile su BSD".into()),
                Backend::Windows => Err("il backend Windows non è disponibile su BSD".into()),
                Backend::MacOS => Err("il backend macOS non è disponibile su BSD".into()),
            };
        }

        #[cfg(target_os = "windows")]
        {
            return match backend {
                Backend::Auto | Backend::Windows => {
                    windows_input::Clicker::open().map(Self::Windows)
                }
                _ => Err("il backend richiesto non è disponibile su Windows".into()),
            };
        }

        #[cfg(target_os = "macos")]
        {
            return match backend {
                Backend::Auto | Backend::MacOS => macos_input::Clicker::open().map(Self::MacOS),
                _ => Err("il backend richiesto non è disponibile su macOS".into()),
            };
        }
    }

    pub(crate) fn backend_name(&self) -> &'static str {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(_) => "X11/XWayland",
            #[cfg(target_os = "linux")]
            Self::Wayland(_) => "Wayland",
            #[cfg(target_os = "linux")]
            Self::Hyprland(_) => "Hyprland virtual pointer",
            #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
            Self::X11(_) => "X11/XTest",
            #[cfg(target_os = "windows")]
            Self::Windows(_) => "Windows SendInput",
            #[cfg(target_os = "macos")]
            Self::MacOS(_) => "macOS CoreGraphics",
        }
    }

    pub(crate) fn is_wayland(&self) -> bool {
        #[cfg(target_os = "linux")]
        return matches!(self, Self::Wayland(_) | Self::Hyprland(_));
        #[cfg(not(target_os = "linux"))]
        false
    }

    fn click(&mut self, button: u32) -> Result<(), String> {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(display) => display.click(button),
            #[cfg(target_os = "linux")]
            Self::Wayland(session) => session.click([0x110, 0x112, 0x111][(button - 1) as usize]),
            #[cfg(target_os = "linux")]
            Self::Hyprland(session) => session.click([0x110, 0x112, 0x111][(button - 1) as usize]),
            #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
            Self::X11(display) => display.click(button),
            #[cfg(target_os = "windows")]
            Self::Windows(clicker) => clicker.click(button),
            #[cfg(target_os = "macos")]
            Self::MacOS(clicker) => clicker.click(button),
        }
    }

    fn press(&mut self, button: u32) -> Result<(), String> {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(display) => display.press(button),
            #[cfg(target_os = "linux")]
            Self::Wayland(session) => session.press([0x110, 0x112, 0x111][(button - 1) as usize]),
            #[cfg(target_os = "linux")]
            Self::Hyprland(session) => session.press([0x110, 0x112, 0x111][(button - 1) as usize]),
            #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
            Self::X11(display) => display.press(button),
            #[cfg(target_os = "windows")]
            Self::Windows(clicker) => clicker.press(button),
            #[cfg(target_os = "macos")]
            Self::MacOS(clicker) => clicker.press(button),
        }
    }

    fn release(&mut self, button: u32) -> Result<(), String> {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(display) => display.release(button),
            #[cfg(target_os = "linux")]
            Self::Wayland(session) => session.release([0x110, 0x112, 0x111][(button - 1) as usize]),
            #[cfg(target_os = "linux")]
            Self::Hyprland(session) => {
                session.release([0x110, 0x112, 0x111][(button - 1) as usize])
            }
            #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
            Self::X11(display) => display.release(button),
            #[cfg(target_os = "windows")]
            Self::Windows(clicker) => clicker.release(button),
            #[cfg(target_os = "macos")]
            Self::MacOS(clicker) => clicker.release(button),
        }
    }

    fn move_to(&mut self, x: i32, y: i32) -> Result<(), String> {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(display) => display.move_to(x, y),
            #[cfg(target_os = "linux")]
            Self::Wayland(_) => Err("coordinate fisse non supportate dal backend Wayland; usa il cursore attuale o X11/XWayland".into()),
            #[cfg(target_os = "linux")]
            Self::Hyprland(_) => Err("coordinate fisse non ancora supportate dal backend Hyprland".into()),
            #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
            Self::X11(display) => display.move_to(x, y),
            #[cfg(target_os = "windows")]
            Self::Windows(clicker) => clicker.move_to(x, y),
            #[cfg(target_os = "macos")]
            Self::MacOS(clicker) => clicker.move_to(x, y),
        }
    }

    fn physical_input_active(&self) -> bool {
        match self {
            #[cfg(target_os = "linux")]
            Self::X11(display) => display.physical_input_active(),
            #[cfg(target_os = "linux")]
            Self::Wayland(_) => false,
            #[cfg(target_os = "linux")]
            Self::Hyprland(_) => false,
            #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
            Self::X11(display) => display.physical_input_active(),
            #[cfg(target_os = "windows")]
            Self::Windows(clicker) => clicker.physical_input_active(),
            #[cfg(target_os = "macos")]
            Self::MacOS(_) => false,
        }
    }
}

impl InputBackend for Clicker {
    fn click(&mut self, button: u32) -> Result<(), String> {
        Clicker::click(self, button)
    }

    fn press(&mut self, button: u32) -> Result<(), String> {
        Clicker::press(self, button)
    }

    fn release(&mut self, button: u32) -> Result<(), String> {
        Clicker::release(self, button)
    }

    fn move_to(&mut self, x: i32, y: i32) -> Result<(), String> {
        Clicker::move_to(self, x, y)
    }

    fn physical_input_active(&self) -> bool {
        Clicker::physical_input_active(self)
    }
}
