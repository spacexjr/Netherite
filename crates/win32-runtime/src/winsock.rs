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
pub fn ordinal_address(ordinal: u16) -> Option<u64> {
    let address = match ordinal {
        8 => htonl as *const () as usize as u64,
        9 => htons as *const () as usize as u64,
        14 => ntohl as *const () as usize as u64,
        15 => ntohs as *const () as usize as u64,
        _ => return None,
    };
    Some(address)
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
        assert!(ordinal_address(1).is_none());
    }
}
