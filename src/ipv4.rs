use std::fmt::Display;

#[derive(Debug, Clone, Copy)]
pub struct Ipv4 {
    pub address: u32,
}

impl Ipv4 {
    pub fn new(address: u32) -> Self {
        Self { address }
    }

    // Parse a String to a u32 with bit shifts
    pub fn from_str(ip: &str) -> Result<Self, &'static str> {
        let octets: Vec<&str> = ip.split('.').collect();

        if octets.len() != 4 {
            return Err("Invalid IPv4 format");
        }

        let mut address: u32 = 0;

        for octet_str in octets {
            let octet: u32 = octet_str.parse().map_err(|_| "Invalid number in IP")?;

            if octet > 255 {
                return Err("Octet out of range (0-255)");
            }

            address = (address << 8) | octet;
        }

        Ok(Self { address })
    }
}

impl Display for Ipv4 {
    // Convert the u32 back to "X.X.X.X" string format.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let o1 = (self.address >> 24) & 0xFF;
        let o2 = (self.address >> 16) & 0xFF;
        let o3 = (self.address >> 8) & 0xFF;
        let o4 = self.address & 0xFF;

        write!(f, "{}.{}.{}.{}", o1, o2, o3, o4)
    }
}
