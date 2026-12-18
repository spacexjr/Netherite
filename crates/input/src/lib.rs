// provenance: reimplemented — evidence: Linux input-event-codes.h, evdev protocol
//
// input: abstração de entrada (teclado, mouse, gamepad) para Netherite.
// Parsing de eventos Linux input (struct input_event) e mapeamento de keycodes.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum InputError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("short read: expected {expected} bytes, got {got}")]
    ShortRead { expected: usize, got: usize },
    #[error("invalid event type: {0}")]
    InvalidType(u16),
}

/// Tipos de evento Linux input.
pub const EV_SYN: u16 = 0;
pub const EV_KEY: u16 = 1;
pub const EV_REL: u16 = 2;
pub const EV_ABS: u16 = 3;

/// Valores de tecla.
pub const KEY_RELEASE: i32 = 0;
pub const KEY_PRESS: i32 = 1;
pub const KEY_REPEAT: i32 = 2;

/// Eixos relativos.
pub const REL_X: u16 = 0;
pub const REL_Y: u16 = 1;
pub const REL_WHEEL: u16 = 8;

/// Eixos absolutos (gamepad).
pub const ABS_X: u16 = 0;
pub const ABS_Y: u16 = 1;
pub const ABS_RX: u16 = 3;
pub const ABS_RY: u16 = 4;
pub const ABS_HAT0X: u16 = 16;
pub const ABS_HAT0Y: u16 = 17;

/// struct input_event (Linux, 64-bit).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputEvent {
    pub sec: i64,
    pub usec: i64,
    pub type_: u16,
    pub code: u16,
    pub value: i32,
}

impl InputEvent {
    pub const SIZE: usize = 24;

    pub fn from_bytes(buf: &[u8]) -> Result<Self, InputError> {
        if buf.len() < Self::SIZE {
            return Err(InputError::ShortRead {
                expected: Self::SIZE,
                got: buf.len(),
            });
        }
        // SAFETY: buf tem pelo menos SIZE bytes; InputEvent é repr(C) POD.
        let ev: Self = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const Self) };
        Ok(ev)
    }

    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        // SAFETY: repr(C) POD.
        let mut out = [0u8; Self::SIZE];
        unsafe {
            std::ptr::copy_nonoverlapping(
                self as *const Self as *const u8,
                out.as_mut_ptr(),
                Self::SIZE,
            );
        }
        out
    }

    pub fn is_key(&self) -> bool {
        self.type_ == EV_KEY
    }
    pub fn is_rel(&self) -> bool {
        self.type_ == EV_REL
    }
    pub fn is_abs(&self) -> bool {
        self.type_ == EV_ABS
    }
    pub fn is_syn(&self) -> bool {
        self.type_ == EV_SYN
    }
}

/// Mapeamento de keycode Linux → nome legível.
pub fn keycode_name(code: u16) -> &'static str {
    match code {
        1 => "ESC",
        2..=10 => "1-9",
        11 => "0",
        14 => "BACKSPACE",
        15 => "TAB",
        28 => "ENTER",
        29 => "CTRL",
        42 => "SHIFT",
        56 => "ALT",
        57 => "SPACE",
        103 => "UP",
        105 => "LEFT",
        106 => "RIGHT",
        108 => "DOWN",
        _ => "UNKNOWN",
    }
}

/// Estado de um dispositivo de entrada.
#[derive(Debug, Clone, Default)]
pub struct InputState {
    pub keys_down: std::collections::HashSet<u16>,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub mouse_buttons: u8,
    pub wheel: i32,
    pub gamepad_axes: [i32; 6],
    pub gamepad_buttons: u32,
}

impl InputState {
    pub fn apply(&mut self, ev: &InputEvent) {
        match ev.type_ {
            EV_KEY => {
                if ev.value == KEY_PRESS || ev.value == KEY_REPEAT {
                    self.keys_down.insert(ev.code);
                } else if ev.value == KEY_RELEASE {
                    self.keys_down.remove(&ev.code);
                }
                // mouse buttons são EV_KEY com códigos 272..279
                if (272..=279).contains(&ev.code) {
                    let bit = 1u8 << (ev.code - 272);
                    if ev.value == KEY_PRESS || ev.value == KEY_REPEAT {
                        self.mouse_buttons |= bit;
                    } else {
                        self.mouse_buttons &= !bit;
                    }
                }
            }
            EV_REL => match ev.code {
                REL_X => self.mouse_x += ev.value,
                REL_Y => self.mouse_y += ev.value,
                REL_WHEEL => self.wheel += ev.value,
                _ => {}
            },
            EV_ABS => {
                let idx = ev.code as usize;
                if idx < self.gamepad_axes.len() {
                    self.gamepad_axes[idx] = ev.value;
                }
            }
            _ => {}
        }
    }

    pub fn is_key_down(&self, code: u16) -> bool {
        self.keys_down.contains(&code)
    }
}

/// Parser de stream de bytes em eventos.
pub struct EventReader {
    buf: Vec<u8>,
}

impl EventReader {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn push(&mut self, data: &[u8]) {
        self.buf.extend_from_slice(data);
    }

    /// Retorna eventos completos disponíveis.
    pub fn drain(&mut self) -> Vec<InputEvent> {
        let mut out = Vec::new();
        while self.buf.len() >= InputEvent::SIZE {
            match InputEvent::from_bytes(&self.buf) {
                Ok(ev) => {
                    out.push(ev);
                    self.buf.drain(..InputEvent::SIZE);
                }
                Err(_) => break,
            }
        }
        out
    }

    pub fn buffered(&self) -> usize {
        self.buf.len()
    }
}

impl Default for EventReader {
    fn default() -> Self {
        Self::new()
    }
}

/// Dispositivo evdev (abre /dev/input/eventN e lê eventos).
pub struct EvdevDevice {
    path: std::path::PathBuf,
    file: std::fs::File,
}

impl EvdevDevice {
    /// Abre um dispositivo evdev pelo caminho.
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, InputError> {
        use std::fs::OpenOptions;
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new().read(true).open(&path)?;
        Ok(Self { path, file })
    }

    /// Lê até `max` eventos disponíveis (não bloqueante se O_NONBLOCK).
    pub fn read_events(&mut self, max: usize) -> Result<Vec<InputEvent>, InputError> {
        use std::io::Read;
        let mut buf = vec![0u8; InputEvent::SIZE * max];
        let n = self.file.read(&mut buf)?;
        let mut out = Vec::new();
        let mut off = 0;
        while off + InputEvent::SIZE <= n {
            let ev = InputEvent::from_bytes(&buf[off..])?;
            out.push(ev);
            off += InputEvent::SIZE;
        }
        Ok(out)
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }
}

/// Lista caminhos /dev/input/event* disponíveis.
pub fn list_event_devices() -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/dev/input") {
        for e in entries.flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("event") {
                out.push(e.path());
            }
        }
    }
    out.sort();
    out
}

/// Lista caminhos /dev/input/js* (joydev) disponíveis (gamepads legados).
pub fn list_js_devices() -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/dev/input") {
        for e in entries.flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("js") {
                out.push(e.path());
            }
        }
    }
    out.sort();
    out
}

/// Tenta abrir um gamepad pelo caminho jsN e ler o número de eixos/botões.
/// Retorna (num_axes, num_buttons) se sucesso.
pub fn probe_js_device(path: &std::path::Path) -> Option<(u8, u8)> {
    use std::fs::OpenOptions;
    use std::os::unix::io::AsRawFd;
    let f = OpenOptions::new().read(true).open(path).ok()?;
    // JSIOCGAXES = 0x80016a11, JSIOCGBUTTONS = 0x80016a12 (Linux joydev).
    const JSIOCGAXES: u64 = 0x80016a11;
    const JSIOCGBUTTONS: u64 = 0x80016a12;
    let fd = f.as_raw_fd();
    let mut axes: u8 = 0;
    let mut buttons: u8 = 0;
    unsafe {
        // ioctl(fd, JSIOCGAXES, &axes)
        libc_ioctl(fd, JSIOCGAXES, &mut axes as *mut u8 as usize);
        libc_ioctl(fd, JSIOCGBUTTONS, &mut buttons as *mut u8 as usize);
    }
    Some((axes, buttons))
}

extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
}
fn libc_ioctl(fd: i32, request: u64, arg: usize) {
    unsafe {
        ioctl(fd, request, arg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_event_size() {
        assert_eq!(std::mem::size_of::<InputEvent>(), InputEvent::SIZE);
    }

    #[test]
    fn roundtrip_bytes() {
        let ev = InputEvent {
            sec: 10,
            usec: 20,
            type_: EV_KEY,
            code: 28,
            value: KEY_PRESS,
        };
        let b = ev.to_bytes();
        let ev2 = InputEvent::from_bytes(&b).unwrap();
        assert_eq!(ev, ev2);
    }

    #[test]
    fn short_read() {
        let b = [0u8; 10];
        assert!(matches!(
            InputEvent::from_bytes(&b),
            Err(InputError::ShortRead { .. })
        ));
    }

    #[test]
    fn apply_key_press_release() {
        let mut st = InputState::default();
        let press = InputEvent {
            sec: 0,
            usec: 0,
            type_: EV_KEY,
            code: 28,
            value: KEY_PRESS,
        };
        st.apply(&press);
        assert!(st.is_key_down(28));
        let release = InputEvent {
            sec: 0,
            usec: 0,
            type_: EV_KEY,
            code: 28,
            value: KEY_RELEASE,
        };
        st.apply(&release);
        assert!(!st.is_key_down(28));
    }

    #[test]
    fn apply_mouse_rel() {
        let mut st = InputState::default();
        let ev = InputEvent {
            sec: 0,
            usec: 0,
            type_: EV_REL,
            code: REL_X,
            value: 5,
        };
        st.apply(&ev);
        assert_eq!(st.mouse_x, 5);
    }

    #[test]
    fn apply_mouse_button() {
        let mut st = InputState::default();
        let ev = InputEvent {
            sec: 0,
            usec: 0,
            type_: EV_KEY,
            code: 272,
            value: KEY_PRESS,
        };
        st.apply(&ev);
        assert_eq!(st.mouse_buttons, 1);
    }

    #[test]
    fn event_reader_drain() {
        let mut r = EventReader::new();
        let ev = InputEvent {
            sec: 1,
            usec: 2,
            type_: EV_SYN,
            code: 0,
            value: 0,
        };
        r.push(&ev.to_bytes());
        r.push(&[0u8; 5]); // parcial
        let drained = r.drain();
        assert_eq!(drained.len(), 1);
        assert_eq!(r.buffered(), 5);
    }

    #[test]
    fn keycode_name_known() {
        assert_eq!(keycode_name(28), "ENTER");
        assert_eq!(keycode_name(57), "SPACE");
    }
}
