//! OS-generated pairing credentials and assigned private IPv4 addresses.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use std::{io, net::Ipv4Addr};

pub fn create_token() -> io::Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes)
        .map_err(|_| io::Error::other("Could not generate a secure token."))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

pub fn valid_token(token: &str) -> bool {
    token.len() == 43
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub fn matches_bearer(header: Option<&str>, token: &str) -> bool {
    if !valid_token(token) {
        return false;
    }
    let expected = format!("Bearer {token}");
    let Some(header) = header.filter(|h| h.len() == expected.len()) else {
        return false;
    };
    header
        .bytes()
        .zip(expected.bytes())
        .fold(0, |diff, (a, b)| diff | (a ^ b))
        == 0
}

pub fn private_ipv4_addresses() -> io::Result<Vec<Ipv4Addr>> {
    let mut addresses = assigned_ipv4_addresses()?;
    addresses.retain(Ipv4Addr::is_private);
    addresses.sort_unstable();
    addresses.dedup();
    Ok(addresses)
}

#[cfg(unix)]
fn assigned_ipv4_addresses() -> io::Result<Vec<Ipv4Addr>> {
    let mut head = std::ptr::null_mut();
    // getifaddrs owns the linked list until freeifaddrs; sockaddr_in is read only
    // after checking its family. The address integer is stored in network order.
    unsafe {
        if libc::getifaddrs(&mut head) != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut current = head;
        let mut addresses = Vec::new();
        while let Some(interface) = current.as_ref() {
            if interface.ifa_flags & libc::IFF_UP as u32 != 0
                && !interface.ifa_addr.is_null()
                && (*interface.ifa_addr).sa_family as i32 == libc::AF_INET
            {
                let address = &*(interface.ifa_addr as *const libc::sockaddr_in);
                addresses.push(Ipv4Addr::from(address.sin_addr.s_addr.to_ne_bytes()));
            }
            current = interface.ifa_next;
        }
        libc::freeifaddrs(head);
        Ok(addresses)
    }
}

#[cfg(windows)]
fn assigned_ipv4_addresses() -> io::Result<Vec<Ipv4Addr>> {
    use windows_sys::Win32::{
        NetworkManagement::IpHelper::{
            GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST,
            GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
        },
        Networking::WinSock::{AF_INET, SOCKADDR_IN},
    };
    let mut size = 15_000u32;
    for _ in 0..3 {
        // u64 storage supplies the alignment required by IP_ADAPTER_ADDRESSES_LH.
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        let head = buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        unsafe {
            let result = GetAdaptersAddresses(
                AF_INET as u32,
                GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER,
                std::ptr::null(),
                head,
                &mut size,
            );
            if result == 111 {
                continue;
            } // ERROR_BUFFER_OVERFLOW: adapter list changed.
            if result == 232 {
                return Ok(Vec::new());
            } // ERROR_NO_DATA.
            if result != 0 {
                return Err(io::Error::from_raw_os_error(result as i32));
            }
            let mut addresses = Vec::new();
            let mut current = head;
            while let Some(adapter) = current.as_ref() {
                if adapter.OperStatus == 1 {
                    let mut unicast = adapter.FirstUnicastAddress;
                    while let Some(address) = unicast.as_ref() {
                        let socket = address.Address.lpSockaddr;
                        if !socket.is_null()
                            && (*socket).sa_family == AF_INET
                            && address.Address.iSockaddrLength as usize
                                >= std::mem::size_of::<SOCKADDR_IN>()
                        {
                            let socket = &*socket.cast::<SOCKADDR_IN>();
                            addresses
                                .push(Ipv4Addr::from(socket.sin_addr.S_un.S_addr.to_ne_bytes()));
                        }
                        unicast = address.Next;
                    }
                }
                current = adapter.Next;
            }
            return Ok(addresses);
        }
    }
    Err(io::Error::other(
        "Network interfaces changed; refresh the address list.",
    ))
}

#[cfg(not(any(unix, windows)))]
fn assigned_ipv4_addresses() -> io::Result<Vec<Ipv4Addr>> {
    Ok(Vec::new())
}
