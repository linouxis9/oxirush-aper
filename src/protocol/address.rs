//! The IP addresses of a transport layer address (TS 38.414, TS 36.414).

use core::net::{Ipv4Addr, Ipv6Addr};

/// Returns the IPv4 address and the IPv6 address of a transport layer address of `length`
/// bits.
///
/// Both are `None` for a string that is not 32, 128 or 160 bits long.
#[doc(hidden)]
pub fn __ip_addresses(octets: &[u8], length: usize) -> (Option<Ipv4Addr>, Option<Ipv6Addr>) {
    let v4 = |octets: &[u8]| <[u8; 4]>::try_from(octets).ok().map(Ipv4Addr::from);
    let v6 = |octets: &[u8]| <[u8; 16]>::try_from(octets).ok().map(Ipv6Addr::from);
    match (length, octets.len()) {
        (32, 4) => (v4(octets), None),
        (128, 16) => (None, v6(octets)),
        (160, 20) => (v4(&octets[..4]), v6(&octets[4..])),
        _ => (None, None),
    }
}

/// Writes the conversions of the type `$name`, a transport layer address, from and to IP
/// addresses.
#[doc(hidden)]
#[macro_export]
macro_rules! __ip_address_conversions {
    ($name:ident) => {
        /// 32 bits.
        impl From<::core::net::Ipv4Addr> for $name<'_> {
            fn from(address: ::core::net::Ipv4Addr) -> Self {
                Self($crate::BitString::from(address.octets()))
            }
        }

        /// 128 bits.
        impl From<::core::net::Ipv6Addr> for $name<'_> {
            fn from(address: ::core::net::Ipv6Addr) -> Self {
                Self($crate::BitString::from(address.octets()))
            }
        }

        /// 32 bits for an IPv4 address, 128 bits for an IPv6 address.
        impl From<::core::net::IpAddr> for $name<'_> {
            fn from(address: ::core::net::IpAddr) -> Self {
                match address {
                    ::core::net::IpAddr::V4(address) => address.into(),
                    ::core::net::IpAddr::V6(address) => address.into(),
                }
            }
        }

        /// Both addresses of a node, in 160 bits: the IPv4 address, then the IPv6 address.
        impl From<(::core::net::Ipv4Addr, ::core::net::Ipv6Addr)> for $name<'_> {
            fn from((v4, v6): (::core::net::Ipv4Addr, ::core::net::Ipv6Addr)) -> Self {
                let mut octets = [0; 20];
                octets[..4].copy_from_slice(&v4.octets());
                octets[4..].copy_from_slice(&v6.octets());
                Self($crate::BitString::from(octets))
            }
        }

        impl $name<'_> {
            /// Returns the IPv4 address and the IPv6 address.
            ///
            /// A string of 32 bits has the first, one of 128 bits the second and one of 160
            /// bits both. A string of another length has none.
            pub fn ip_addresses(
                &self,
            ) -> (Option<::core::net::Ipv4Addr>, Option<::core::net::Ipv6Addr>) {
                $crate::protocol::__ip_addresses(self.0.as_octets(), self.0.len())
            }
        }
    };
}
