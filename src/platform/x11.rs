use std::ffi::{c_char, c_int, c_void};

#[link(name = "X11")]
unsafe extern "C" {
    fn XOpenDisplay(name: *const c_char) -> *mut c_void;
    fn XCloseDisplay(display: *mut c_void) -> c_int;
    fn XFlush(display: *mut c_void) -> c_int;
    fn XDefaultRootWindow(display: *mut c_void) -> usize;
}

#[link(name = "Xtst")]
unsafe extern "C" {
    fn XTestFakeButtonEvent(display: *mut c_void, button: u32, press: c_int, delay: u64) -> c_int;
    fn XTestFakeMotionEvent(
        display: *mut c_void,
        screen: c_int,
        x: c_int,
        y: c_int,
        delay: u64,
    ) -> c_int;
    fn XQueryKeymap(display: *mut c_void, keys: *mut c_char) -> c_int;
    fn XQueryPointer(
        display: *mut c_void,
        window: usize,
        root: *mut usize,
        child: *mut usize,
        root_x: *mut c_int,
        root_y: *mut c_int,
        win_x: *mut c_int,
        win_y: *mut c_int,
        mask: *mut u32,
    ) -> c_int;
}

pub struct Display(*mut c_void);

impl Display {
    pub fn open() -> Result<Self, String> {
        let ptr = unsafe { XOpenDisplay(std::ptr::null()) };
        if ptr.is_null() {
            Err("impossibile aprire il display X11 (verifica DISPLAY e XTest)".into())
        } else {
            Ok(Self(ptr))
        }
    }

    pub fn press(&self, button: u32) -> Result<(), String> {
        unsafe {
            if XTestFakeButtonEvent(self.0, button, 1, 0) == 0 {
                return Err("XTest non è riuscito a inviare il click".into());
            }
            XFlush(self.0);
        }
        Ok(())
    }
    pub fn release(&self, button: u32) -> Result<(), String> {
        unsafe {
            if XTestFakeButtonEvent(self.0, button, 0, 0) == 0 {
                return Err("XTest non è riuscito a rilasciare il pulsante".into());
            }
            XFlush(self.0);
        }
        Ok(())
    }
    pub fn move_to(&self, x: i32, y: i32) -> Result<(), String> {
        unsafe {
            if XTestFakeMotionEvent(self.0, 0, x, y, 0) == 0 {
                return Err("XTest non è riuscito a spostare il puntatore".into());
            }
            XFlush(self.0);
        }
        Ok(())
    }
    pub fn cursor_position(&self) -> Result<(i32, i32), String> {
        unsafe {
            let mut root = 0usize;
            let mut child = 0usize;
            let mut rx = 0;
            let mut ry = 0;
            let mut wx = 0;
            let mut wy = 0;
            let mut mask = 0;
            if XQueryPointer(
                self.0,
                XDefaultRootWindow(self.0),
                &mut root,
                &mut child,
                &mut rx,
                &mut ry,
                &mut wx,
                &mut wy,
                &mut mask,
            ) == 0
            {
                return Err("impossibile leggere la posizione del cursore X11".into());
            }
            Ok((rx, ry))
        }
    }
    pub fn physical_input_active(&self) -> bool {
        unsafe {
            let mut keys = [0i8; 32];
            let mut root = 0usize;
            let mut child = 0usize;
            let mut rx = 0;
            let mut ry = 0;
            let mut wx = 0;
            let mut wy = 0;
            let mut mask = 0;
            XQueryKeymap(self.0, keys.as_mut_ptr());
            let key_down = keys.iter().any(|b| *b != 0);
            let pointer = XQueryPointer(
                self.0,
                XDefaultRootWindow(self.0),
                &mut root,
                &mut child,
                &mut rx,
                &mut ry,
                &mut wx,
                &mut wy,
                &mut mask,
            ) != 0;
            key_down || (pointer && mask & 0x1f00 != 0)
        }
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        unsafe {
            XCloseDisplay(self.0);
        }
    }
}
