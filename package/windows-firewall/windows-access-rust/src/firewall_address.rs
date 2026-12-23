//! What:
//!     Canonical forms of Windows Firewall remote address text.
//! Why:
//!     Windows writes single IPv4 hosts as a /32 netmask,
//!     single IPv6 hosts as a one-address range and LocalSubnet in its own case,
//!     so reading a rule must give back the same WindowsRule that was written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function canonicalAddress(text: string): string
//! ```

/// What:
///     `std::net::IpAddr` parses and prints IP addresses in a canonical form.
///     `Ipv4Addr` and `Ipv6Addr` are the two concrete address kinds it wraps.
/// Why:
///     Windows may return an address in another spelling than the one written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isIP } from 'node:net';
/// ```
use std::net::{
    IpAddr,
    Ipv4Addr,
};

/// What:
///     `DEFAULT_REMOTE_ADDRESSES` is Windows' text for no remote address limit.
/// Why:
///     Empty text and `*` both mean no address limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_REMOTE_ADDRESSES = "*";
/// ```
const DEFAULT_REMOTE_ADDRESSES: &str = "*";
/// What:
///     `LOCAL_SUBNET_ADDRESS` is Windows' name for the local subnet.
/// Why:
///     LocalSubnet compares without letter case and Windows returns its own spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCAL_SUBNET_ADDRESS = "LocalSubnet";
/// ```
const LOCAL_SUBNET_ADDRESS: &str = "LocalSubnet";

/// What:
///     `canonical_address` turns one address token into the form both writing and reading use,
///     so a WindowsRule read back equals the one written.
///     Unrecognised tokens stay trimmed text,
///     and empty text or `*` stays `*`.
/// Why:
///     Windows rewrites IPv4 hosts as netmasks,
///     IPv6 hosts as ranges and local subnet case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function canonicalAddress(text: string): string
/// ```
pub(crate) fn canonical_address(text: &str) -> String {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return DEFAULT_REMOTE_ADDRESSES.to_string();
    }
    if trimmed.eq_ignore_ascii_case(LOCAL_SUBNET_ADDRESS) {
        return LOCAL_SUBNET_ADDRESS.to_string();
    }
    if let Some((left, right)) = trimmed.split_once('-') {
        let start: Option<IpAddr> = left.parse().ok();
        let end: Option<IpAddr> = right.parse().ok();
        if let (Some(start_address), Some(end_address)) = (start, end) {
            if start_address == end_address {
                return start_address.to_string();
            }
            return format!("{start_address}-{end_address}");
        }
        return trimmed.to_string();
    }
    if let Some((base, mask)) = trimmed.split_once('/') {
        if let Some(canonical) = canonical_cidr(base, mask) {
            return canonical;
        }
        return trimmed.to_string();
    }
    return match trimmed.parse::<IpAddr>() {
        Ok(address) => address.to_string(),
        Err(_) => trimmed.to_string(),
    };
}

/// What:
///     `canonical_cidr` turns one address and prefix or netmask into canonical text,
///     dropping a full-width host mask and turning a dotted IPv4 netmask into a prefix length.
/// Why:
///     Windows returns `1.2.3.4/255.255.255.255` for a written `1.2.3.4`
///     and `10.0.0.0/255.0.0.0` for a written `10.0.0.0/8`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function canonicalCidr(base: string, mask: string): string | undefined
/// ```
fn canonical_cidr(
    base: &str,
    mask: &str,
) -> Option<String> {
    let address: IpAddr = base.parse().ok()?;
    let prefix: u8 = match address {
        IpAddr::V4(ipv4) => {
            return canonical_ipv4_cidr(ipv4, mask);
        }
        IpAddr::V6(_) => {
            let parsed: u8 = mask.parse().ok()?;
            if parsed > 128 {
                return None;
            }
            parsed
        }
    };
    if prefix == 128 {
        return Some(address.to_string());
    }
    return Some(format!("{address}/{prefix}"));
}

/// What:
///     `canonical_ipv4_cidr` turns an IPv4 address with a prefix or dotted netmask into canonical text.
/// Why:
///     Windows returns IPv4 netmasks in dotted form and hosts as `/255.255.255.255`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function canonicalIpv4Cidr(address: Ipv4Addr, mask: string): string | undefined
/// ```
fn canonical_ipv4_cidr(
    address: Ipv4Addr,
    mask: &str,
) -> Option<String> {
    let prefix: u8 = if let Ok(number) = mask.parse::<u8>() {
        if number > 32 {
            return None;
        }
        number
    } else {
        let netmask: Ipv4Addr = mask.parse().ok()?;
        ipv4_mask_prefix(netmask)?
    };
    if prefix == 32 {
        return Some(address.to_string());
    }
    return Some(format!("{address}/{prefix}"));
}

/// What:
///     `ipv4_mask_prefix` counts a contiguous leading run of one bits in a dotted IPv4 netmask.
/// Why:
///     A Windows dotted netmask becomes the prefix length a written address uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ipv4MaskPrefix(mask: Ipv4Addr): number | undefined
/// ```
fn ipv4_mask_prefix(mask: Ipv4Addr) -> Option<u8> {
    let bits: u32 = u32::from(mask);
    let mut prefix: u8 = 0;
    while prefix < 32 && (bits & (0x8000_0000u32 >> prefix)) != 0 {
        prefix += 1;
    }
    let remaining_mask: u32 = 0xFFFF_FFFFu32.checked_shr(u32::from(prefix)).unwrap_or(0);
    if bits & remaining_mask != 0 {
        return None;
    }
    return Some(prefix);
}

/// What:
///     `mod tests` declares `src/firewall_address_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls check that the measured Windows address forms read back canonical and that an unknown token stays trimmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `firewall_address_tests.rs` beside `firewall_address.rs`.
/// ```
#[cfg(test)]
#[path = "firewall_address_tests.rs"]
mod tests;
