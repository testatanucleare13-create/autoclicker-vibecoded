use std::os::fd::{AsFd, AsRawFd};
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_pointer::ButtonState, wl_registry, wl_registry::WlRegistry},
};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
    zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

unsafe extern "C" {
    fn poll(fds: *mut PollFd, count: usize, timeout_ms: i32) -> i32;
}

const POLLOUT: i16 = 4;

struct State;

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

wayland_client::delegate_noop!(State: ignore ZwlrVirtualPointerManagerV1);
wayland_client::delegate_noop!(State: ignore ZwlrVirtualPointerV1);

pub struct Session {
    connection: Connection,
    pointer: ZwlrVirtualPointerV1,
    started: std::time::Instant,
}

impl Session {
    pub fn open() -> Result<Self, String> {
        let connection = Connection::connect_to_env()
            .map_err(|error| format!("connessione Wayland non riuscita: {error}"))?;
        let (globals, queue) = registry_queue_init::<State>(&connection)
            .map_err(|error| format!("lettura registry Wayland non riuscita: {error}"))?;
        let qh = queue.handle();
        let manager = globals
            .bind::<ZwlrVirtualPointerManagerV1, _, _>(&qh, 1..=1, ())
            .map_err(|_| "Hyprland non espone zwlr_virtual_pointer_manager_v1".to_string())?;
        let pointer = manager.create_virtual_pointer(None, &qh, ());
        connection
            .flush()
            .map_err(|error| format!("invio richiesta virtual pointer fallito: {error}"))?;
        Ok(Self {
            connection,
            pointer,
            started: std::time::Instant::now(),
        })
    }

    fn timestamp(&self) -> u32 {
        self.started.elapsed().as_millis() as u32
    }

    fn flush(&self, action: &str) -> Result<(), String> {
        loop {
            match self.connection.flush() {
                Ok(()) => return Ok(()),
                Err(wayland_client::backend::WaylandError::Io(error))
                    if error.kind() == std::io::ErrorKind::WouldBlock =>
                {
                    let mut descriptor = PollFd {
                        fd: self.connection.as_fd().as_raw_fd(),
                        events: POLLOUT,
                        revents: 0,
                    };
                    let result = unsafe { poll(&mut descriptor, 1, -1) };
                    if result <= 0 {
                        return Err(format!("attesa socket Wayland fallita durante {action}"));
                    }
                }
                Err(error) => return Err(format!("{action}: {error}")),
            }
        }
    }

    pub fn press(&self, button: u32) -> Result<(), String> {
        self.pointer
            .button(self.timestamp(), button, ButtonState::Pressed);
        self.pointer.frame();
        self.flush("invio click Hyprland fallito")
    }

    pub fn release(&self, button: u32) -> Result<(), String> {
        self.pointer
            .button(self.timestamp(), button, ButtonState::Released);
        self.pointer.frame();
        self.flush("rilascio click Hyprland fallito")
    }

    pub fn click(&self, button: u32) -> Result<(), String> {
        self.pointer
            .button(self.timestamp(), button, ButtonState::Pressed);
        self.pointer.frame();
        self.pointer
            .button(self.timestamp(), button, ButtonState::Released);
        self.pointer.frame();
        self.flush("invio click Hyprland fallito")
    }
}
