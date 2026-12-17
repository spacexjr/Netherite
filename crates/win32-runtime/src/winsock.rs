//! Winsock (`WS2_32.dll`) entry points.
//!
//! `Minecraft.Windows.exe` imports part of `WS2_32.dll` **by ordinal** (see
//! `analysis/imports/Minecraft.Windows.exe.imports.txt`, section `WS2_32.dll`).
//! Ordinal imports carry no name, so they cannot go through the
//! name-keyed resolver; [`ordinal_address`] maps them explicitly.
//!
//! Ordinal numbers follow the canonical `ws2_32.def` layout:
//! `1 accept, 2 bind, 3 closesocket, 4 connect, 5 getpeername, 6 getsockname,
//! 7 getsockopt, 8 htonl, 9 htons, 10 ioctlsocket, 11 inet_addr, 12 inet_ntoa,
//! 13 listen, 14 ntohl, 15 ntohs, …`.
//!
//! provenance: reimplemented — evidence:
//! `analysis/imports/Minecraft.Windows.exe.imports.txt`.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

/// `u_long WSAAPI htonl(u_long hostlong)`
pub extern "win64" fn htonl(hostlong: u32) -> u32 {
    hostlong.to_be()
}

/// `u_short WSAAPI htons(u_short hostshort)`
pub extern "win64" fn htons(hostshort: u16) -> u16 {
    hostshort.to_be()
}

/// `u_long WSAAPI ntohl(u_long netlong)`
pub extern "win64" fn ntohl(netlong: u32) -> u32 {
    u32::from_be(netlong)
}

/// `u_short WSAAPI ntohs(u_short netshort)`
pub extern "win64" fn ntohs(netshort: u16) -> u16 {
    u16::from_be(netshort)
}

/// Resolve a `WS2_32.dll` import by ordinal, or `None` when not implemented.
///
/// Only the byte-order ordinals are reconstructed so far; they were the first
/// ones the game's startup path reached (ordinal 8, `htonl`). Socket calls
/// still return `None` and keep the explicit-failure stub.
/// Generic not-implemented socket entry point returning SOCKET_ERROR (-1).
/// provenance: reimplemented — evidence: WS2_32.dll ordinal layout.
pub extern "win64" fn wsa_not_implemented() -> i32 {
    -1
}

pub fn ordinal_address(ordinal: u16) -> Option<u64> {
    let address = match ordinal {
        1 => wsa_not_implemented as *const () as usize as u64,
        2 => wsa_not_implemented as *const () as usize as u64,
        3 => wsa_not_implemented as *const () as usize as u64,
        4 => wsa_not_implemented as *const () as usize as u64,
        5 => wsa_not_implemented as *const () as usize as u64,
        6 => wsa_not_implemented as *const () as usize as u64,
        7 => wsa_not_implemented as *const () as usize as u64,
        8 => htonl as *const () as usize as u64,
        9 => htons as *const () as usize as u64,
        10 => wsa_not_implemented as *const () as usize as u64,
        11 => wsa_not_implemented as *const () as usize as u64,
        12 => wsa_not_implemented as *const () as usize as u64,
        13 => wsa_not_implemented as *const () as usize as u64,
        14 => ntohl as *const () as usize as u64,
        15 => ntohs as *const () as usize as u64,
        16 => wsa_not_implemented as *const () as usize as u64,
        17 => wsa_not_implemented as *const () as usize as u64,
        18 => wsa_not_implemented as *const () as usize as u64,
        19 => wsa_not_implemented as *const () as usize as u64,
        20 => wsa_not_implemented as *const () as usize as u64,
        21 => wsa_not_implemented as *const () as usize as u64,
        22 => wsa_not_implemented as *const () as usize as u64,
        23 => wsa_not_implemented as *const () as usize as u64,
        57 => wsa_not_implemented as *const () as usize as u64,
        111 => wsa_not_implemented as *const () as usize as u64,
        112 => wsa_not_implemented as *const () as usize as u64,
        115 => wsa_not_implemented as *const () as usize as u64,
        116 => wsa_not_implemented as *const () as usize as u64,
        151 => wsa_not_implemented as *const () as usize as u64,
        _ => return None,
    };
    Some(address)
}

/// `HANDLE WSACreateEvent(void)`
pub extern "win64" fn wsa_create_event() -> usize {
    0x1000usize
}

/// `BOOL WSACloseEvent(WSAEVENT)`
pub extern "win64" fn wsa_close_event(_h: usize) -> i32 {
    1
}

/// `BOOL WSASetEvent(WSAEVENT)`
pub extern "win64" fn wsa_set_event(_h: usize) -> i32 {
    1
}

/// `BOOL WSAResetEvent(WSAEVENT)`
pub extern "win64" fn wsa_reset_event(_h: usize) -> i32 {
    1
}

/// `DWORD WSAWaitForMultipleEvents(...)`
pub extern "win64" fn wsa_wait_for_multiple_events(
    _c: u32,
    _h: *const usize,
    _wait: i32,
    _alert: i32,
    _io: i32,
) -> u32 {
    0
}

/// `int WSAEventSelect(SOCKET, WSAEVENT, long)`
pub extern "win64" fn wsa_event_select(_s: usize, _h: usize, _events: i32) -> i32 {
    0
}

/// `int WSAEnumNetworkEvents(SOCKET, WSAEVENT, LPWSANETWORKEVENTS)`
pub extern "win64" fn wsa_enum_network_events(_s: usize, _h: usize, _net: *mut u8) -> i32 {
    0
}

/// `int WSAIoctl(...)`
pub extern "win64" fn wsa_ioctl(
    _s: usize,
    _code: u32,
    _in_buf: *mut u8,
    _in_len: u32,
    _out_buf: *mut u8,
    _out_len: u32,
    _returned: *mut u32,
    _ovl: *mut u8,
    _comp: usize,
) -> i32 {
    -1i32 // SOCKET_ERROR
}

extern "C" {
    #[link_name = "getaddrinfo"]
    fn libc_getaddrinfo(
        node: *const i8,
        service: *const i8,
        hints: *const u8,
        res: *mut *mut u8,
    ) -> i32;
    #[link_name = "freeaddrinfo"]
    fn libc_freeaddrinfo(res: *mut u8);
    #[link_name = "inet_ntop"]
    fn libc_inet_ntop(af: i32, src: *const u8, dst: *mut i8, size: u32) -> *const i8;
}

/// `int getaddrinfo(...)` — delegates to libc.
pub extern "win64" fn getaddrinfo(
    node: *const i8,
    service: *const i8,
    hints: *const u8,
    res: *mut *mut u8,
) -> i32 {
    unsafe { libc_getaddrinfo(node, service, hints, res) }
}

/// `void freeaddrinfo(...)` — delegates to libc.
pub extern "win64" fn freeaddrinfo(res: *mut u8) {
    unsafe { libc_freeaddrinfo(res) }
}

/// `const char *inet_ntop(...)` — delegates to libc.
pub extern "win64" fn inet_ntop(af: i32, src: *const u8, dst: *mut i8, size: u32) -> *const i8 {
    unsafe { libc_inet_ntop(af, src, dst, size) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_order_round_trips() {
        assert_eq!(htonl(0x0102_0304), 0x0403_0201);
        assert_eq!(ntohl(0x0403_0201), 0x0102_0304);
        assert_eq!(htons(0x0102), 0x0201);
        assert_eq!(ntohs(0x0201), 0x0102);
        assert_eq!(htonl(ntohl(0xdead_beef)), 0xdead_beef);
    }

    #[test]
    fn ordinals_8_9_14_15_resolve() {
        for ord in [8u16, 9, 14, 15] {
            assert!(ordinal_address(ord).is_some(), "ordinal {ord}");
        }
    }
}
