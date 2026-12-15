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

#[derive(Debug, Clone)]
pub struct SubnetRequirement {
    pub name: String,
    pub needed_hosts: u32,
}

#[derive(Debug)]
pub struct AllocatedSubnet {
    pub name: String,
    pub needed_hosts: u32,
    pub subnet: Subnet,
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

fn get_prefix(needed_hosts: u32) -> u8 {
    let total_ips = needed_hosts.saturating_add(2);
    let power_of_two = if total_ips > (1u32 << 31) {
        0
    } else {
        total_ips.next_power_of_two()
    };
    let host_bits = if power_of_two == 0 {
        32
    } else {
        power_of_two.trailing_zeros().min(32) as u8
    };

    32u8.saturating_sub(host_bits)
}

// VLSM main engine
pub fn allocate_vlsm(
    mut current_ip: Ipv4,
    mut requirement: Vec<SubnetRequirement>,
) -> Result<Vec<AllocatedSubnet>, &'static str> {
    // Sort from highest to lowest based on the required hosts.
    requirement.sort_by_key(|a| std::cmp::Reverse(a.needed_hosts));

    let mut allocations = Vec::new();

    for req in requirement {
        let prefix = get_prefix(req.needed_hosts);
        // Calculate the current subnet
        let subnet = Subnet::new(current_ip, prefix)?;
        // Prepare the base IP for the next cycle.
        let Some(next_addr) = subnet.broadcast_address.address.checked_add(1) else {
            return Err("IPv4 address space exhausted.");
        };
        current_ip = Ipv4::new(next_addr);

        allocations.push(AllocatedSubnet {
            name: req.name,
            needed_hosts: req.needed_hosts,
            subnet,
        });
    }

    Ok(allocations)
}
