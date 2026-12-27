use std::net::{IpAddr, Ipv6Addr};

use axum::http::HeaderMap;

const UNIDENTIFIED: &str = "unidentified";

pub struct Visitor {
    pub home: String,
    pub neighborhood: String,
}

impl Visitor {
    pub fn identify(headers: &HeaderMap, address_header: Option<&str>) -> Self {
        match read_address(headers, address_header) {
            Some(IpAddr::V4(address)) => Self::without_neighbors(address.to_string()),
            Some(IpAddr::V6(address)) => Self {
                home: home_network(address),
                neighborhood: neighborhood_network(address),
            },
            None => Self::without_neighbors(UNIDENTIFIED.to_string()),
        }
    }

    fn without_neighbors(home: String) -> Self {
        Self {
            neighborhood: home.clone(),
            home,
        }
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

fn neighborhood_network(address: Ipv6Addr) -> String {
    let [a, b, c, ..] = address.segments();
    let network = Ipv6Addr::new(a, b, c, 0, 0, 0, 0, 0);

    format!("{network}/48")
}
