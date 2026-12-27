use std::net::{IpAddr, Ipv6Addr};

use axum::http::HeaderMap;

const UNIDENTIFIED: &str = "unidentified";

pub fn identify_visitor(headers: &HeaderMap, address_header: Option<&str>) -> String {
    match read_address(headers, address_header) {
        Some(IpAddr::V4(address)) => address.to_string(),
        Some(IpAddr::V6(address)) => home_network(address),
        None => UNIDENTIFIED.to_string(),
    }
}

fn read_address(headers: &HeaderMap, address_header: Option<&str>) -> Option<IpAddr> {
    let value = headers.get(address_header?)?;
    let address: IpAddr = value.to_str().ok()?.parse().ok()?;

    Some(address.to_canonical())
}

fn home_network(address: Ipv6Addr) -> String {
    let [a, b, c, d, ..] = address.segments();
    let network = Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0);

    format!("{network}/64")
}
