//! `std::basic_streambuf<char, char_traits<char>>` — the MSVC buffer
//! machinery that iostreams sit on.
//!
//! The target imports the out-of-line `MSVCP140` bodies of the base class
//! (`setg`, `setp`, `gptr`, `pptr`, `sbumpc`, `sputc`, `xsgetn`, `xsputn`,
//! `underflow`, `uflow`, `overflow`, `pbackfail`, `showmanyc`, `sync`,
//! `setbuf`, `imbue`, `seekoff`, `seekpos`, `_Lock`, `_Unlock`, constructor and
//! destructor). Its own derived classes (`basic_filebuf`, string streams)
//! supply their own vtables; only the base bodies are reconstructed here.
//!
//! Layout and behaviour come from the official header `stl/inc/streambuf`:
//!
//! ```text
//! +0x00  vftable
//! +0x08  char*  _Gfirst    beginning of the read buffer
//! +0x10  char*  _Pfirst    beginning of the write buffer
//! +0x18  char** _IGfirst   pointer to the read-buffer start
//! +0x20  char** _IPfirst   pointer to the write-buffer start
//! +0x28  char*  _Gnext     current read position
//! +0x30  char*  _Pnext     current write position
//! +0x38  char** _IGnext    pointer to the read position
//! +0x40  char** _IPnext    pointer to the write position
//! +0x48  int    _Gcount    read-buffer length
//! +0x4C  int    _Pcount    write-buffer length
//! +0x50  int*   _IGcount   pointer to the read length
//! +0x58  int*   _IPcount   pointer to the write length
//! +0x60  locale* _Plocale  imbued locale
//! ```
//!
//! `_Init()` makes the `I*` pointers point at the object's own fields, so a
//! `setg` writes the object itself. The derived class may re-point them at its
//! own storage with the other `_Init` overload (not imported by the target).
//!
//! provenance: reimplemented — evidence: `stl/inc/streambuf` (layout, `_Init`,
//! `_Gnavail`/`_Pnavail`, `sbumpc`/`sgetc`/`snextc`/`sputc`, `xsgetn`/`xsputn`,
//! the default virtual bodies and the virtual declaration order) and
//! `analysis/imports/Minecraft.Windows.exe.imports.txt` (the 27 imported
//! symbols).

#![allow(clippy::not_unsafe_ptr_arg_deref)]

/// `char_traits<char>::int_type` — `int`, with `eof()` = `-1`.
const EOF: i32 = -1;

/// `std::basic_streambuf<char, char_traits<char>>`.
///
/// The object is a derived class at run time; `basic_streambuf` is its first
/// base subobject, so the pointer the game passes here is also this address.
#[repr(C)]
pub struct Streambuf {
    vtable: *const u8,
    g_first: *mut i8,
    p_first: *mut i8,
    ig_first: *mut *mut i8,
    ip_first: *mut *mut i8,
    g_next: *mut i8,
    p_next: *mut i8,
    ig_next: *mut *mut i8,
    ip_next: *mut *mut i8,
    g_count: i32,
    p_count: i32,
    ig_count: *mut i32,
    ip_count: *mut i32,
    plocale: *mut usize,
}

/// Size of the base subobject, exposed for ABI tests.
pub const STREAMBUF_SIZE: usize = std::mem::size_of::<Streambuf>();

/// Offset at which a `basic_streambuf` ends inside a derived object.
pub const PLOCALE_OFFSET: usize = std::mem::offset_of!(Streambuf, plocale);

fn object(this: *mut u8) -> *mut Streambuf {
    this as *mut Streambuf
}

/// `_Gnavail()` — bytes available in the read buffer.
unsafe fn gnavail(buffer: *const Streambuf) -> i64 {
    // SAFETY: the caller passes a `basic_streambuf` whose `_Init` ran.
    let buffer = unsafe { &*buffer };
    if (*buffer.ig_next).is_null() {
        0
    } else {
        i64::from(*buffer.ig_count)
    }
}

/// `_Pnavail()` — free positions in the write buffer.
unsafe fn pnavail(buffer: *const Streambuf) -> i64 {
    // SAFETY: as `gnavail`.
    let buffer = unsafe { &*buffer };
    if (*buffer.ip_next).is_null() {
        0
    } else {
        i64::from(*buffer.ip_count)
    }
}

/// `_Gninc()` — consume one byte, returning its address.
unsafe fn gninc(buffer: *mut Streambuf) -> *mut i8 {
    // SAFETY: as `gnavail`; the caller checked that `_Gnavail() > 0`.
    let buffer = unsafe { &mut *buffer };
    unsafe { *buffer.ig_count -= 1 };
    let current = unsafe { *buffer.ig_next };
    unsafe { *buffer.ig_next = current.add(1) };
    current
}

/// `_Gnpreinc()` — pre-increment the read position.
unsafe fn gnpreinc(buffer: *mut Streambuf) -> *mut i8 {
    // SAFETY: as `gninc`.
    let buffer = unsafe { &mut *buffer };
    unsafe { *buffer.ig_count -= 1 };
    let next = unsafe { (*buffer.ig_next).add(1) };
    unsafe { *buffer.ig_next = next };
    next
}

/// `_Pninc()` — reserve one byte in the write buffer, returning its address.
unsafe fn pninc(buffer: *mut Streambuf) -> *mut i8 {
    // SAFETY: as `gnavail`; the caller checked that `_Pnavail() > 0`.
    let buffer = unsafe { &mut *buffer };
    unsafe { *buffer.ip_count -= 1 };
    let current = unsafe { *buffer.ip_next };
    unsafe { *buffer.ip_next = current.add(1) };
    current
}

/// `_Init()` — point the indirect slots at the object's own fields.
fn init(buffer: *mut Streambuf) {
    // SAFETY: the caller passes a writable `basic_streambuf`.
    unsafe {
        let buffer = &mut *buffer;
        buffer.ig_first = std::ptr::addr_of_mut!(buffer.g_first);
        buffer.ip_first = std::ptr::addr_of_mut!(buffer.p_first);
        buffer.ig_next = std::ptr::addr_of_mut!(buffer.g_next);
        buffer.ip_next = std::ptr::addr_of_mut!(buffer.p_next);
        buffer.ig_count = std::ptr::addr_of_mut!(buffer.g_count);
        buffer.ip_count = std::ptr::addr_of_mut!(buffer.p_count);
    }
    let this = buffer as *mut u8;
    setp(this, std::ptr::null_mut(), std::ptr::null_mut());
    setg(
        this,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
    );
}

/// `char_traits<char>::to_int_type`.
fn to_int_type(value: i8) -> i32 {
    i32::from(value as u8)
}

// ---------------------------------------------------------------------------
// constructor / destructor
// ---------------------------------------------------------------------------

/// `basic_streambuf::basic_streambuf()`.
///
/// Allocates the `_Plocale` object holding the classic locale and runs
/// `_Init()`. The vtable is left untouched: the derived constructor stores it.
pub extern "win64" fn ctor(this: *mut u8) {
    if this.is_null() {
        return;
    }
    let buffer = object(this);
    // SAFETY: `buffer` is a `basic_streambuf` supplied by the caller.
    unsafe { (*buffer).plocale = crate::msvcpp_locale::new_locale_box() }
    init(buffer);
}

/// `basic_streambuf::~basic_streambuf()`.
///
/// Frees the `_Plocale` object this implementation allocated in [`ctor`].
pub extern "win64" fn dtor(this: *mut u8) {
    if this.is_null() {
        return;
    }
    let buffer = object(this);
    // SAFETY: `_Plocale` was allocated by `ctor` with `new_locale_box`.
    unsafe {
        if !(*buffer).plocale.is_null() {
            crate::msvcpp_locale::locale_free((*buffer).plocale.cast::<u8>());
            (*buffer).plocale = std::ptr::null_mut();
        }
    }
}

/// `locale basic_streambuf::pubimbue(const locale& _Newlocale)` — body.
///
/// Saves the current locale, runs the virtual `imbue` (the base body does
/// nothing and no class the target links overrides it), then stores the new
/// locale. The returned locale is a copy, so it holds its own reference.
pub fn pubimbue(this: *mut u8, new_locale: *const u8) -> usize {
    if this.is_null() || new_locale.is_null() {
        return 0;
    }
    let buffer = object(this);
    imbue(this, new_locale);
    // SAFETY: `_Plocale` is a heap `locale` created by `ctor`.
    let slot = unsafe { (*buffer).plocale };
    let old = crate::msvcpp_locale::locale_copy(slot.cast::<u8>() as *const u8);
    crate::msvcpp_locale::locale_assign(slot.cast::<u8>(), new_locale);
    old
}

/// `locale basic_streambuf::getloc() const` — a copy of the imbued locale.
pub fn getloc(this: *const u8) -> usize {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is a `basic_streambuf`.
    let slot = unsafe { (*object(this as *mut u8)).plocale };
    if slot.is_null() {
        return 0;
    }
    crate::msvcpp_locale::locale_copy(slot.cast::<u8>() as *const u8)
}

// ---------------------------------------------------------------------------
// buffer accessors
// ---------------------------------------------------------------------------

/// `char* basic_streambuf::eback() const` — `*_IGfirst`.
pub extern "win64" fn eback(this: *const u8) -> *mut i8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: the caller passes a `basic_streambuf`.
    unsafe { *(*object(this as *mut u8)).ig_first }
}

/// `char* basic_streambuf::gptr() const` — `*_IGnext`.
pub extern "win64" fn gptr(this: *const u8) -> *mut i8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: as `eback`.
    unsafe { *(*object(this as *mut u8)).ig_next }
}

/// `char* basic_streambuf::egptr() const` — `*_IGnext + *_IGcount`.
pub extern "win64" fn egptr(this: *const u8) -> *mut i8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    let buffer = object(this as *mut u8);
    // SAFETY: as `eback`.
    unsafe {
        (*buffer)
            .ig_next
            .read()
            .add((*buffer).ig_count.read() as usize)
    }
}

/// `char* basic_streambuf::pbase() const` — `*_IPfirst`.
pub extern "win64" fn pbase(this: *const u8) -> *mut i8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: as `eback`, for the write buffer.
    unsafe { *(*object(this as *mut u8)).ip_first }
}

/// `char* basic_streambuf::pptr() const` — `*_IPnext`.
pub extern "win64" fn pptr(this: *const u8) -> *mut i8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: as `pbase`.
    unsafe { *(*object(this as *mut u8)).ip_next }
}

/// `char* basic_streambuf::epptr() const` — `*_IPnext + *_IPcount`.
pub extern "win64" fn epptr(this: *const u8) -> *mut i8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    let buffer = object(this as *mut u8);
    // SAFETY: as `pbase`.
    unsafe {
        (*buffer)
            .ip_next
            .read()
            .add((*buffer).ip_count.read() as usize)
    }
}

/// `void basic_streambuf::setg(char* _First, char* _Next, char* _Last)`.
///
/// `null` for `_Last` means "no read buffer": the count becomes zero only if
/// `_Last` equals `_Next`, so the caller passes three consistent pointers.
pub extern "win64" fn setg(this: *mut u8, first: *mut i8, next: *mut i8, last: *mut i8) {
    if this.is_null() {
        return;
    }
    let buffer = object(this);
    // SAFETY: the caller passes a `basic_streambuf`.
    unsafe {
        *(*buffer).ig_first = first;
        *(*buffer).ig_next = next;
        let count = if last.is_null() && next.is_null() {
            0
        } else {
            (last as isize - next as isize) as i32
        };
        *(*buffer).ig_count = count;
    }
}

/// `void basic_streambuf::setp(char* _First, char* _Last)`.
pub extern "win64" fn setp(this: *mut u8, first: *mut i8, last: *mut i8) {
    if this.is_null() {
        return;
    }
    let buffer = object(this);
    // SAFETY: the caller passes a `basic_streambuf`.
    unsafe {
        *(*buffer).ip_first = first;
        *(*buffer).ip_next = first;
        let count = if last.is_null() && first.is_null() {
            0
        } else {
            (last as isize - first as isize) as i32
        };
        *(*buffer).ip_count = count;
    }
}

/// `void basic_streambuf::gbump(int _Off)` — not imported by the target, but
/// `xsgetn` needs it.
fn gbump(buffer: *mut Streambuf, offset: i32) {
    // SAFETY: the caller passes a `basic_streambuf` with an initialised read
    // buffer.
    unsafe {
        *(*buffer).ig_count -= offset;
        let current = *(*buffer).ig_next;
        *(*buffer).ig_next = current.add(offset as usize);
    }
}

/// `void basic_streambuf::pbump(int _Off)` — used by `xsputn`.
fn pbump(buffer: *mut Streambuf, offset: i32) {
    // SAFETY: as `gbump`, for the write buffer.
    unsafe {
        *(*buffer).ip_count -= offset;
        let current = *(*buffer).ip_next;
        *(*buffer).ip_next = current.add(offset as usize);
    }
}

/// `pbump` for callers outside this module (`msvcpp_iostream`).
pub fn p_bump(this: *mut u8, offset: i32) {
    if !this.is_null() {
        pbump(object(this), offset);
    }
}

/// `gbump` for callers outside this module (`msvcpp_iostream`).
pub fn g_bump(this: *mut u8, offset: i32) {
    if !this.is_null() {
        gbump(object(this), offset);
    }
}

// ---------------------------------------------------------------------------
// character operations
// ---------------------------------------------------------------------------

/// `int_type basic_streambuf::sbumpc()`.
pub extern "win64" fn sbumpc(this: *mut u8) -> i32 {
    if this.is_null() {
        return EOF;
    }
    let buffer = object(this);
    // SAFETY: `buffer` is a `basic_streambuf`.
    if unsafe { gnavail(buffer) } > 0 {
        // SAFETY: a positive availability means the read position is usable.
        to_int_type(unsafe { *gninc(buffer) })
    } else {
        uflow(this)
    }
}

/// `int_type basic_streambuf::sgetc()`.
pub extern "win64" fn sgetc(this: *mut u8) -> i32 {
    if this.is_null() {
        return EOF;
    }
    let buffer = object(this);
    // SAFETY: `buffer` is a `basic_streambuf`.
    if unsafe { gnavail(buffer) } > 0 {
        // SAFETY: the read position points at a readable byte.
        to_int_type(unsafe { **(*buffer).ig_next })
    } else {
        underflow(this)
    }
}

/// `int_type basic_streambuf::snextc()`.
pub extern "win64" fn snextc(this: *mut u8) -> i32 {
    if this.is_null() {
        return EOF;
    }
    let buffer = object(this);
    // SAFETY: `buffer` is a `basic_streambuf`.
    if unsafe { gnavail(buffer) } > 1 {
        // SAFETY: at least two bytes are readable.
        to_int_type(unsafe { *gnpreinc(buffer) })
    } else {
        let bumped = sbumpc(this);
        if bumped == EOF {
            EOF
        } else {
            sgetc(this)
        }
    }
}

/// `int_type basic_streambuf::sputc(char _Ch)`.
pub extern "win64" fn sputc(this: *mut u8, value: i8) -> i32 {
    if this.is_null() {
        return EOF;
    }
    let buffer = object(this);
    // SAFETY: `buffer` is a `basic_streambuf`.
    if unsafe { pnavail(buffer) } > 0 {
        // SAFETY: a positive availability means the write position is usable.
        unsafe { *pninc(buffer) = value };
        to_int_type(value)
    } else {
        overflow(this, to_int_type(value))
    }
}

/// `streamsize basic_streambuf::xsgetn(char* _Ptr, streamsize _Count)`.
pub extern "win64" fn xsgetn(this: *mut u8, destination: *mut i8, count: i64) -> i64 {
    if this.is_null() || destination.is_null() || count <= 0 {
        return 0;
    }
    let buffer = object(this);
    let mut destination = destination;
    let mut remaining = count;
    while remaining > 0 {
        // SAFETY: `buffer` is a `basic_streambuf`.
        let mut available = unsafe { gnavail(buffer) };
        if available > 0 {
            if remaining < available {
                available = remaining;
            }
            // SAFETY: the read window and the destination own `available`
            // bytes each.
            unsafe {
                std::ptr::copy_nonoverlapping(*(*buffer).ig_next, destination, available as usize);
                destination = destination.add(available as usize);
                gbump(buffer, available as i32);
            }
            remaining -= available;
        } else {
            let meta = uflow(this);
            if meta == EOF {
                break;
            }
            // SAFETY: `remaining > 0`, so the destination has room.
            unsafe {
                *destination = meta as u8 as i8;
                destination = destination.add(1);
            }
            remaining -= 1;
        }
    }
    count - remaining
}

/// `streamsize basic_streambuf::xsputn(const char* _Ptr, streamsize _Count)`.
pub extern "win64" fn xsputn(this: *mut u8, source: *const i8, count: i64) -> i64 {
    if this.is_null() || source.is_null() || count <= 0 {
        return 0;
    }
    let buffer = object(this);
    let mut source = source;
    let mut remaining = count;
    while remaining > 0 {
        // SAFETY: `buffer` is a `basic_streambuf`.
        let mut available = unsafe { pnavail(buffer) };
        if available > 0 {
            if remaining < available {
                available = remaining;
            }
            // SAFETY: the write window and the source own `available` bytes.
            unsafe {
                std::ptr::copy_nonoverlapping(source, *(*buffer).ip_next, available as usize);
                source = source.add(available as usize);
                pbump(buffer, available as i32);
            }
            remaining -= available;
        } else {
            // SAFETY: `remaining > 0`, so the source has a byte to read.
            let meta = unsafe { overflow(this, to_int_type(*source)) };
            if meta == EOF {
                break;
            }
            // SAFETY: same as above.
            unsafe { source = source.add(1) };
            remaining -= 1;
        }
    }
    count - remaining
}

// ---------------------------------------------------------------------------
// virtual bodies
// ---------------------------------------------------------------------------

/// `int_type basic_streambuf::underflow()` — the base returns `eof()`.
pub extern "win64" fn underflow(_this: *mut u8) -> i32 {
    EOF
}

/// `int_type basic_streambuf::uflow()` — call `underflow()` and consume.
pub extern "win64" fn uflow(this: *mut u8) -> i32 {
    if this.is_null() {
        return EOF;
    }
    if underflow(this) == EOF {
        EOF
    } else {
        // SAFETY: `uflow` only consumes when `underflow` reported a byte, so
        // the read position is usable.
        to_int_type(unsafe { *gninc(object(this)) })
    }
}

/// `int_type basic_streambuf::pbackfail(int_type)` — the base fails.
pub extern "win64" fn pbackfail(_this: *mut u8, _value: i32) -> i32 {
    EOF
}

/// `int_type basic_streambuf::overflow(int_type)` — the base fails.
pub extern "win64" fn overflow(_this: *mut u8, _value: i32) -> i32 {
    EOF
}

/// `streamsize basic_streambuf::showmanyc()` — the base reports zero.
pub extern "win64" fn showmanyc(_this: *mut u8) -> i64 {
    0
}

/// `int basic_streambuf::sync()` — the base does nothing and succeeds.
pub extern "win64" fn sync(_this: *mut u8) -> i32 {
    0
}

/// `basic_streambuf* basic_streambuf::setbuf(char*, streamsize)` — returns
/// `this`.
pub extern "win64" fn setbuf(this: *mut u8, _buffer: *mut i8, _count: i64) -> *mut u8 {
    this
}

/// `void basic_streambuf::imbue(const locale&)` — the base does nothing.
pub extern "win64" fn imbue(_this: *mut u8, _locale: *const u8) {}

/// Size of `fpos<mbstate_t>` in the x64 ABI: `streamoff` (8) plus
/// `mbstate_t` (8, from `corecrt_wchar.h`).
pub const FPOS_SIZE: usize = 16;

/// `void basic_streambuf::_Lock()` — base body is empty.
pub extern "win64" fn lock(_this: *mut u8) {}

/// `void basic_streambuf::_Unlock()` — base body is empty.
pub extern "win64" fn unlock(_this: *mut u8) {}

/// `pos_type basic_streambuf::seekoff(...)` — returns `pos_type(-1)`.
///
/// `pos_type` is `fpos<mbstate_t>` = `{ streamoff _Fpos; mbstate_t _Mystate; }`
/// (16 bytes in the x64 ABI: 8 for `streamoff`, 8 for `mbstate_t`, which is
/// `{ unsigned long; unsigned short; unsigned short; }` in `corecrt_wchar.h`),
/// so it comes back through a hidden return buffer.
pub extern "win64" fn seekoff(
    result: *mut u8,
    _this: *mut u8,
    _offset: i64,
    _way: i32,
    _mode: i32,
) -> *mut u8 {
    invalid_position(result)
}

/// `pos_type basic_streambuf::seekpos(pos_type, openmode)` — `pos_type(-1)`.
///
/// The `pos_type` argument is passed by value in memory, so it arrives as a
/// pointer after the hidden return buffer and `this`.
pub extern "win64" fn seekpos(
    result: *mut u8,
    _this: *mut u8,
    _position: *const u8,
    _mode: i32,
) -> *mut u8 {
    invalid_position(result)
}

fn invalid_position(result: *mut u8) -> *mut u8 {
    if !result.is_null() {
        // SAFETY: `result` points at the caller's `fpos<mbstate_t>` buffer,
        // which is 16 bytes: `streamoff` plus `mbstate_t`.
        unsafe {
            std::ptr::write_bytes(result, 0, FPOS_SIZE);
            std::ptr::write_unaligned(result as *mut i64, -1);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a `basic_streambuf` on the stack, like the game's own fields.
    fn new_buffer() -> Box<Streambuf> {
        // SAFETY: the storage is zeroed and then initialised by `ctor`.
        let mut buffer: Box<Streambuf> = unsafe { Box::new(std::mem::zeroed()) };
        ctor(buffer.as_mut() as *mut Streambuf as *mut u8);
        buffer
    }

    #[test]
    fn layout_matches_the_msvc_offsets() {
        assert_eq!(std::mem::offset_of!(Streambuf, g_first), 0x08);
        assert_eq!(std::mem::offset_of!(Streambuf, p_first), 0x10);
        assert_eq!(std::mem::offset_of!(Streambuf, ig_first), 0x18);
        assert_eq!(std::mem::offset_of!(Streambuf, ip_first), 0x20);
        assert_eq!(std::mem::offset_of!(Streambuf, g_next), 0x28);
        assert_eq!(std::mem::offset_of!(Streambuf, p_next), 0x30);
        assert_eq!(std::mem::offset_of!(Streambuf, ig_next), 0x38);
        assert_eq!(std::mem::offset_of!(Streambuf, ip_next), 0x40);
        assert_eq!(std::mem::offset_of!(Streambuf, g_count), 0x48);
        assert_eq!(std::mem::offset_of!(Streambuf, p_count), 0x4C);
        assert_eq!(std::mem::offset_of!(Streambuf, ig_count), 0x50);
        assert_eq!(std::mem::offset_of!(Streambuf, ip_count), 0x58);
        assert_eq!(STREAMBUF_SIZE, 0x68);
        assert_eq!(PLOCALE_OFFSET, 0x60);
    }

    #[test]
    fn constructor_initialises_both_buffers_and_the_locale() {
        let buffer = new_buffer();
        let this = buffer.as_ref() as *const Streambuf as *mut u8;
        assert!(eback(this as *const u8).is_null());
        assert!(gptr(this as *const u8).is_null());
        assert!(egptr(this as *const u8).is_null());
        assert!(pbase(this as *const u8).is_null());
        assert!(pptr(this as *const u8).is_null());
        assert!(epptr(this as *const u8).is_null());
        // SAFETY: the object was constructed by `ctor`.
        unsafe {
            assert!(!(*object(this)).plocale.is_null());
            assert_eq!(
                *(*object(this)).plocale,
                crate::msvcpp_locale::get_global_locale() as usize
            );
            // The indirect slots point at the object's own fields.
            assert_eq!(
                (*object(this)).ig_count,
                std::ptr::addr_of!((*object(this)).g_count) as *mut i32
            );
            assert_eq!(
                (*object(this)).ip_first,
                std::ptr::addr_of!((*object(this)).p_first) as *mut *mut i8
            );
        }
    }

    #[test]
    fn get_area_accessors_follow_setg() {
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        let mut storage = [b'a' as i8, b'b' as i8, b'c' as i8, b'd' as i8];
        let first = storage.as_mut_ptr();
        setg(this, first, unsafe { first.add(1) }, unsafe {
            first.add(4)
        });
        assert_eq!(eback(this as *const u8), first);
        assert_eq!(gptr(this as *const u8), unsafe { first.add(1) });
        assert_eq!(egptr(this as *const u8), unsafe { first.add(4) });
        // SAFETY: `setg` filled the object.
        assert_eq!(unsafe { (*object(this)).g_count }, 3);
    }

    #[test]
    fn put_area_accessors_follow_setp() {
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        let mut storage = [0i8; 4];
        let first = storage.as_mut_ptr();
        setp(this, first, unsafe { first.add(4) });
        assert_eq!(pbase(this as *const u8), first);
        assert_eq!(pptr(this as *const u8), first);
        assert_eq!(epptr(this as *const u8), unsafe { first.add(4) });
        // SAFETY: `setp` filled the object.
        assert_eq!(unsafe { (*object(this)).p_count }, 4);
    }

    #[test]
    fn sbumpc_reads_and_advances_then_reports_eof() {
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        let mut storage = *b"ab";
        let first = storage.as_mut_ptr() as *mut i8;
        setg(this, first, first, unsafe { first.add(2) });

        assert_eq!(sgetc(this), i32::from(b'a'));
        assert_eq!(gptr(this as *const u8), first, "sgetc must not advance");
        assert_eq!(sbumpc(this), i32::from(b'a'));
        assert_eq!(sbumpc(this), i32::from(b'b'));
        // The buffer is empty: the base `uflow`/`underflow` report eof.
        assert_eq!(sbumpc(this), EOF);
        assert_eq!(sgetc(this), EOF);
    }

    #[test]
    fn snextc_skips_one_byte_and_sgetc_does_not() {
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        let mut storage = *b"xyz";
        let first = storage.as_mut_ptr() as *mut i8;
        setg(this, first, first, unsafe { first.add(3) });
        assert_eq!(snextc(this), i32::from(b'y'));
        assert_eq!(sgetc(this), i32::from(b'y'));
        assert_eq!(sbumpc(this), i32::from(b'y'));
        // One byte left: `1 < _Gnavail()` is false, so `snextc` bumps past 'z'
        // and then reads, which hits the empty buffer and reports eof — the
        // documented MSVC behaviour, not a bug here.
        assert_eq!(snextc(this), EOF);
        assert_eq!(gptr(this as *const u8), unsafe { first.add(3) });
    }

    #[test]
    fn sputc_writes_into_the_put_area_and_fails_when_full() {
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        let mut storage = [0i8; 2];
        let first = storage.as_mut_ptr();
        setp(this, first, unsafe { first.add(2) });
        assert_eq!(sputc(this, b'h' as i8), i32::from(b'h'));
        assert_eq!(sputc(this, b'i' as i8), i32::from(b'i'));
        assert_eq!(pptr(this as *const u8), unsafe { first.add(2) });
        // Full: the base `overflow` fails with eof.
        assert_eq!(sputc(this, b'!' as i8), EOF);
        assert_eq!(storage, [b'h' as i8, b'i' as i8]);
    }

    #[test]
    fn xsgetn_copies_the_read_area_and_stops_at_eof() {
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        let mut storage = *b"hello";
        let first = storage.as_mut_ptr() as *mut i8;
        setg(this, first, first, unsafe { first.add(5) });

        let mut out = [0i8; 8];
        // Asking for more than available returns only what exists.
        assert_eq!(xsgetn(this, out.as_mut_ptr(), 8), 5);
        assert_eq!(
            &out[..5].iter().map(|b| *b as u8).collect::<Vec<_>>(),
            b"hello"
        );
        assert_eq!(gptr(this as *const u8), unsafe { first.add(5) });
        assert_eq!(xsgetn(this, out.as_mut_ptr(), 8), 0);
        // A null destination or a non-positive count copies nothing.
        assert_eq!(xsgetn(this, std::ptr::null_mut(), 4), 0);
        assert_eq!(xsgetn(this, out.as_mut_ptr(), 0), 0);
    }

    #[test]
    fn xsgetn_moves_one_byte_at_a_time_without_a_read_area() {
        // No read area: `_Gnavail()` is 0, so `xsgetn` asks `uflow` per byte,
        // and the base `uflow` reports eof after the first miss.
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        let mut out = [0i8; 4];
        assert_eq!(xsgetn(this, out.as_mut_ptr(), 4), 0);
    }

    #[test]
    fn xsputn_fills_the_put_area_and_stops_at_full() {
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        let mut storage = [0i8; 3];
        let first = storage.as_mut_ptr();
        setp(this, first, unsafe { first.add(3) });

        assert_eq!(xsputn(this, b"abcdef".as_ptr() as *const i8, 6), 3);
        assert_eq!(
            &storage.iter().map(|b| *b as u8).collect::<Vec<_>>(),
            b"abc"
        );
        assert_eq!(xsputn(this, b"x".as_ptr() as *const i8, 1), 0);
        assert_eq!(xsputn(this, std::ptr::null(), 1), 0);
    }

    #[test]
    fn base_virtuals_report_the_documented_values() {
        let buffer = new_buffer();
        let this = buffer.as_ref() as *const Streambuf as *mut u8;
        assert_eq!(underflow(this), EOF);
        assert_eq!(uflow(this), EOF);
        assert_eq!(pbackfail(this, 0), EOF);
        assert_eq!(overflow(this, 0), EOF);
        assert_eq!(showmanyc(this), 0);
        assert_eq!(sync(this), 0);
        assert_eq!(setbuf(this, std::ptr::null_mut(), 0), this);
        imbue(this, std::ptr::null());
        lock(this);
        unlock(this);
    }

    #[test]
    fn seek_helpers_write_an_invalid_position() {
        let mut position = [0xAAu8; 24];
        let returned = seekoff(position.as_mut_ptr(), std::ptr::null_mut(), 5, 0, 3);
        assert_eq!(returned, position.as_mut_ptr());
        // `pos_type(-1)` in the first eight bytes, the rest cleared.
        assert_eq!(i64::from_ne_bytes(position[..8].try_into().unwrap()), -1);
        assert!(position[8..FPOS_SIZE].iter().all(|byte| *byte == 0));
        // The bytes beyond `fpos` are left alone.
        assert!(position[FPOS_SIZE..].iter().all(|byte| *byte == 0xAA));

        let mut second = [0u8; 24];
        seekpos(
            second.as_mut_ptr(),
            std::ptr::null_mut(),
            std::ptr::null(),
            0,
        );
        assert_eq!(i64::from_ne_bytes(second[..8].try_into().unwrap()), -1);
        // A null result buffer must not crash.
        assert!(seekoff(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0).is_null());
    }

    #[test]
    fn destructor_releases_the_locale_and_nulls_it() {
        let mut buffer = new_buffer();
        let this = buffer.as_mut() as *mut Streambuf as *mut u8;
        // SAFETY: `ctor` allocated `_Plocale`.
        unsafe { assert!(!(*object(this)).plocale.is_null()) };
        dtor(this);
        // SAFETY: `dtor` nulls the field; a second call is a no-op.
        unsafe { assert!((*object(this)).plocale.is_null()) };
        dtor(this);
        // Null `this` is ignored by every entry point.
        ctor(std::ptr::null_mut());
        dtor(std::ptr::null_mut());
    }
}
