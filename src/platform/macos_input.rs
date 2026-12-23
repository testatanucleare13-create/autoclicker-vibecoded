use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreate(source: *mut c_void) -> *mut c_void;
    fn CGEventCreateMouseEvent(
        source: *mut c_void,
        event_type: u32,
        point: CGPoint,
        button: u32,
    ) -> *mut c_void;
    fn CGEventGetLocation(event: *mut c_void) -> CGPoint;
    fn CGEventPost(tap: u32, event: *mut c_void);
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(value: *const c_void);
}

const LEFT: u32 = 0;
const RIGHT: u32 = 1;
const CENTER: u32 = 2;
const LEFT_DOWN: u32 = 1;
const LEFT_UP: u32 = 2;
const RIGHT_DOWN: u32 = 3;
const RIGHT_UP: u32 = 4;
const MOVED: u32 = 5;
const OTHER_DOWN: u32 = 25;
const OTHER_UP: u32 = 26;
const HID_TAP: u32 = 0;

pub struct Clicker;
impl Clicker {
    pub fn open() -> Result<Self, String> {
        Ok(Self)
    }
    fn post(&self, x: i32, y: i32, event_type: u32, button: u32) -> Result<(), String> {
        unsafe {
            let event = CGEventCreateMouseEvent(
                std::ptr::null_mut(),
                event_type,
                CGPoint {
                    x: x as f64,
                    y: y as f64,
                },
                button,
            );
            if event.is_null() {
                return Err("CoreGraphics non ha creato l'evento mouse".into());
            }
            CGEventPost(HID_TAP, event);
            CFRelease(event);
        }
        Ok(())
    }
    fn button(button: u32) -> Result<(u32, u32, u32), String> {
        match button {
            1 => Ok((LEFT_DOWN, LEFT_UP, LEFT)),
            2 => Ok((OTHER_DOWN, OTHER_UP, CENTER)),
            3 => Ok((RIGHT_DOWN, RIGHT_UP, RIGHT)),
            _ => Err("pulsante mouse non valido".into()),
        }
    }
    pub fn click(&self, button: u32) -> Result<(), String> {
        self.press(button)?;
        self.release(button)
    }
    pub fn press(&self, button: u32) -> Result<(), String> {
        let (down, _, native) = Self::button(button)?;
        let p = self.position()?;
        self.post(p.0, p.1, down, native)
    }
    pub fn release(&self, button: u32) -> Result<(), String> {
        let (_, up, native) = Self::button(button)?;
        let p = self.position()?;
        self.post(p.0, p.1, up, native)
    }
    pub fn move_to(&self, x: i32, y: i32) -> Result<(), String> {
        self.post(x, y, MOVED, LEFT)
    }
    fn position(&self) -> Result<(i32, i32), String> {
        unsafe {
            let event = CGEventCreate(std::ptr::null_mut());
            if event.is_null() {
                return Err("CoreGraphics non ha letto la posizione del cursore".into());
            }
            let p = CGEventGetLocation(event);
            CFRelease(event);
            Ok((p.x as i32, p.y as i32))
        }
    }
    pub fn physical_input_active(&self) -> bool {
        false
    }
}
