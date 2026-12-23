use std::{
    ffi::{c_char, c_int, c_void},
    os::fd::RawFd,
    ptr,
};

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}

#[link(name = "ei")]
unsafe extern "C" {
    fn ei_new_sender(data: *mut c_void) -> *mut c_void;
    fn ei_unref(ei: *mut c_void) -> *mut c_void;
    fn ei_setup_backend_fd(ei: *mut c_void, fd: c_int) -> c_int;
    fn ei_get_fd(ei: *mut c_void) -> c_int;
    fn ei_dispatch(ei: *mut c_void);
    fn ei_get_event(ei: *mut c_void) -> *mut c_void;
    fn ei_event_get_type(event: *mut c_void) -> c_int;
    fn ei_event_get_device(event: *mut c_void) -> *mut c_void;
    fn ei_event_get_seat(event: *mut c_void) -> *mut c_void;
    fn ei_event_unref(event: *mut c_void) -> *mut c_void;
    fn ei_device_ref(device: *mut c_void) -> *mut c_void;
    fn ei_device_unref(device: *mut c_void) -> *mut c_void;
    fn ei_seat_bind_capabilities(seat: *mut c_void, ...);
    fn ei_device_start_emulating(device: *mut c_void, sequence: u32);
    fn ei_device_button_button(device: *mut c_void, button: u32, press: bool);
    fn ei_device_frame(device: *mut c_void, time: u64);
    fn ei_now(ei: *mut c_void) -> u64;
}

#[link(name = "oeffis")]
unsafe extern "C" {
    fn oeffis_new(data: *mut c_void) -> *mut c_void;
    fn oeffis_unref(ctx: *mut c_void) -> *mut c_void;
    fn oeffis_get_fd(ctx: *mut c_void) -> c_int;
    fn oeffis_get_eis_fd(ctx: *mut c_void) -> c_int;
    fn oeffis_create_session(ctx: *mut c_void, devices: u32);
    fn oeffis_dispatch(ctx: *mut c_void);
    fn oeffis_get_event(ctx: *mut c_void) -> c_int;
    fn oeffis_get_error_message(ctx: *mut c_void) -> *const c_char;
}

#[link(name = "c")]
unsafe extern "C" {
    fn poll(fds: *mut PollFd, nfds: usize, timeout: c_int) -> c_int;
}

const POLLIN: i16 = 1;
const OEFFIS_NONE: c_int = 0;
const OEFFIS_CONNECTED: c_int = 1;
const OEFFIS_CLOSED: c_int = 2;
const OEFFIS_DISCONNECTED: c_int = 3;
const EI_DISCONNECT: c_int = 2;
const EI_SEAT_ADDED: c_int = 3;
const EI_DEVICE_ADDED: c_int = 5;
const EI_DEVICE_RESUMED: c_int = 8;

fn wait_fd(fd: RawFd, timeout: c_int) -> Result<bool, String> {
    let mut pfd = PollFd {
        fd,
        events: POLLIN,
        revents: 0,
    };
    let rc = unsafe { poll(&mut pfd, 1, timeout) };
    if rc < 0 {
        Err("attesa eventi Wayland fallita".into())
    } else {
        Ok(rc > 0)
    }
}

fn error(ctx: *mut c_void) -> String {
    let msg = unsafe { oeffis_get_error_message(ctx) };
    let message = if msg.is_null() {
        "connessione al portale RemoteDesktop non riuscita".to_string()
    } else {
        unsafe { std::ffi::CStr::from_ptr(msg) }
            .to_string_lossy()
            .into_owned()
    };
    if message.contains("RemoteDesktop.version") {
        format!(
            "Il portale XDG non espone l'interfaccia RemoteDesktop necessaria ({message}). Verifica di avere installato e avviato il backend del portale per il tuo compositor; libei richiede RemoteDesktop API v2."
        )
    } else {
        message
    }
}

pub struct Session {
    portal: *mut c_void,
    ei: *mut c_void,
    device: *mut c_void,
    ready: bool,
    sequence: u32,
}

impl Session {
    pub fn open() -> Result<Self, String> {
        unsafe {
            let portal = oeffis_new(ptr::null_mut());
            if portal.is_null() {
                return Err("impossibile inizializzare il portale Wayland".into());
            }
            let mut session = Self {
                portal,
                ei: ptr::null_mut(),
                device: ptr::null_mut(),
                ready: false,
                sequence: 0,
            };
            // Richiede esclusivamente il dispositivo puntatore. Il compositor mostra la richiesta di autorizzazione.
            oeffis_create_session(portal, 1 << 1);
            loop {
                wait_fd(oeffis_get_fd(portal), -1)?;
                oeffis_dispatch(portal);
                match oeffis_get_event(portal) {
                    OEFFIS_NONE => continue,
                    OEFFIS_CONNECTED => break,
                    OEFFIS_CLOSED => {
                        return Err("sessione RemoteDesktop chiusa dal compositor".into());
                    }
                    OEFFIS_DISCONNECTED => return Err(error(portal)),
                    _ => return Err(error(portal)),
                }
            }

            let fd = oeffis_get_eis_fd(portal);
            if fd < 0 {
                return Err(error(portal));
            }
            let ei = ei_new_sender(ptr::null_mut());
            if ei.is_null() {
                return Err("inizializzazione libei non riuscita".into());
            }
            if ei_setup_backend_fd(ei, fd) < 0 {
                ei_unref(ei);
                return Err("connessione libei non riuscita".into());
            }
            session.ei = ei;
            session.pump(true)?;
            Ok(session)
        }
    }

    fn pump(&mut self, wait_for_device: bool) -> Result<(), String> {
        unsafe {
            let fd = ei_get_fd(self.ei);
            loop {
                if wait_for_device && !self.ready {
                    wait_fd(fd, -1)?;
                } else if !wait_for_device && !wait_fd(fd, 0)? {
                    break;
                }
                ei_dispatch(self.ei);
                loop {
                    let event = ei_get_event(self.ei);
                    if event.is_null() {
                        break;
                    }
                    match ei_event_get_type(event) {
                        EI_SEAT_ADDED => {
                            // libei capability values: POINTER=1, BUTTON=6.
                            ei_seat_bind_capabilities(
                                ei_event_get_seat(event),
                                1 as c_int,
                                6 as c_int,
                                ptr::null_mut::<c_void>(),
                            );
                        }
                        EI_DEVICE_ADDED => {
                            let device = ei_event_get_device(event);
                            if !device.is_null() && self.device.is_null() {
                                self.device = ei_device_ref(device);
                            }
                        }
                        EI_DEVICE_RESUMED if !self.device.is_null() => {
                            self.sequence = self.sequence.wrapping_add(1).max(1);
                            ei_device_start_emulating(self.device, self.sequence);
                            self.ready = true;
                        }
                        6 => {
                            self.ready = false;
                            if !self.device.is_null() {
                                ei_device_unref(self.device);
                                self.device = ptr::null_mut();
                            }
                        }
                        7 => self.ready = false,
                        EI_DISCONNECT => {
                            ei_event_unref(event);
                            return Err("il compositor ha interrotto la sessione di input".into());
                        }
                        _ => {}
                    }
                    ei_event_unref(event);
                }
                if self.ready {
                    return Ok(());
                }
            }
            Ok(())
        }
    }

    pub fn press(&mut self, button: u32) -> Result<(), String> {
        self.pump(false)?;
        if !self.ready {
            return Err("il compositor non ha fornito un dispositivo puntatore attivo".into());
        }
        unsafe {
            ei_device_button_button(self.device, button, true);
            ei_device_frame(self.device, ei_now(self.ei));
        }
        Ok(())
    }
    pub fn release(&mut self, button: u32) -> Result<(), String> {
        unsafe {
            ei_device_button_button(self.device, button, false);
            ei_device_frame(self.device, ei_now(self.ei));
        }
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            if !self.device.is_null() {
                ei_device_unref(self.device);
            }
            if !self.ei.is_null() {
                ei_unref(self.ei);
            }
            oeffis_unref(self.portal);
        }
    }
}
