#[repr(C)]
#[derive(Clone, Copy)]
struct MouseInput {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    flags: u32,
    time: u32,
    extra: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
union InputData {
    mouse: MouseInput,
    alignment: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Input {
    kind: u32,
    data: InputData,
}

#[repr(C)]
struct CursorPoint {
    x: i32,
    y: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetAsyncKeyState(key: i32) -> i16;
    fn GetCursorPos(point: *mut CursorPoint) -> i32;
}

pub struct Clicker;
impl Clicker {
    pub fn open() -> Result<Self, String> {
        Ok(Self)
    }
    fn send(&self, button: u32, pressed: bool) -> Result<(), String> {
        let (down_flag, up_flag) = match button {
            1 => (0x0002, 0x0004),
            2 => (0x0020, 0x0040),
            3 => (0x0008, 0x0010),
            _ => return Err("pulsante Windows non valido".into()),
        };
        let make = |flags| Input {
            kind: 0,
            data: InputData {
                mouse: MouseInput {
                    dx: 0,
                    dy: 0,
                    mouse_data: 0,
                    flags,
                    time: 0,
                    extra: 0,
                },
            },
        };
        let event = make(if pressed { down_flag } else { up_flag });
        let sent = unsafe { SendInput(1, &event, std::mem::size_of::<Input>() as i32) };
        if sent == 1 {
            Ok(())
        } else {
            Err("SendInput non è riuscito a inviare il click (controlla i permessi/UIPI)".into())
        }
    }
    pub fn press(&self, button: u32) -> Result<(), String> {
        self.send(button, true)
    }
    pub fn release(&self, button: u32) -> Result<(), String> {
        self.send(button, false)
    }
    pub fn move_to(&self, x: i32, y: i32) -> Result<(), String> {
        let width = (unsafe { GetSystemMetrics(0) }).max(2) - 1;
        let height = (unsafe { GetSystemMetrics(1) }).max(2) - 1;
        let nx = (i64::from(x.clamp(0, width)) * 65535 / i64::from(width)) as i32;
        let ny = (i64::from(y.clamp(0, height)) * 65535 / i64::from(height)) as i32;
        let event = Input {
            kind: 0,
            data: InputData {
                mouse: MouseInput {
                    dx: nx,
                    dy: ny,
                    mouse_data: 0,
                    flags: 0x8001,
                    time: 0,
                    extra: 0,
                },
            },
        };
        if unsafe { SendInput(1, &event, std::mem::size_of::<Input>() as i32) } == 1 {
            Ok(())
        } else {
            Err("SendInput non è riuscito a spostare il puntatore".into())
        }
    }
    pub fn cursor_position() -> Result<(i32, i32), String> {
        let mut point = CursorPoint { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut point) } == 0 {
            return Err("GetCursorPos non è riuscito a leggere le coordinate".into());
        }
        Ok((point.x, point.y))
    }
    pub fn physical_input_active(&self) -> bool {
        unsafe {
            (1..=5).any(|key| GetAsyncKeyState(key) < 0)
                || (0x08..=0xFE).any(|key| GetAsyncKeyState(key) < 0)
        }
    }
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<Input>() == 40);
#[cfg(target_pointer_width = "32")]
const _: () = assert!(std::mem::size_of::<Input>() == 28);
