use crate::ipv4::Ipv4;

#[derive(Debug)]
pub struct Subnet {
    pub network_address: Ipv4,
    pub prefix: u8,
    pub mask: Ipv4,
    pub broadcast_address: Ipv4,
    pub first_host: Ipv4,
    pub last_host: Ipv4,
    pub usable_hosts: u32,
}

impl Subnet {
    pub fn new(ip: Ipv4, prefix: u8) -> Result<Self, &'static str> {
        if prefix > 32 {
            return Err("The prefix must be between 0 and 32.");
        }

        // Calculate the subnet mask
        let mask_u32 = if prefix == 0 {
            0
        } else {
            u32::MAX << (32 - prefix)
        };

        // Bitwise operations
        let network_u32 = ip.address & mask_u32;
        let broadcast_u32 = network_u32 | !mask_u32;

        // Special cases for /31 and /32 prefixes
        let (first_host_u32, last_host_u32, usable_hosts) = if prefix >= 31 {
            let hosts = if prefix == 31 { 2 } else { 1 };
            (network_u32, broadcast_u32, hosts)
        } else {
            (
                network_u32 + 1,
                broadcast_u32 - 1,
                (!mask_u32).saturating_sub(1),
            )
        };

        Ok(Self {
            network_address: Ipv4::new(network_u32),
            prefix,
            mask: Ipv4::new(mask_u32),
            broadcast_address: Ipv4::new(broadcast_u32),
            first_host: Ipv4::new(first_host_u32),
            last_host: Ipv4::new(last_host_u32),
            usable_hosts,
        })
    }
}
