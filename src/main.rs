use crate::ipv4::Ipv4;

mod ipv4;

fn main() {
    let ip_str = "192.168.1.100";

    match Ipv4::from_str(ip_str) {
        Ok(ip) => {
            println!("IP Original: {}", ip_str);
            println!("Representacion en bits (u32): {}", ip.address);
            println!("Representacion hexadecimal: {:#010X}", ip.address);
            println!("Convertido de vuelta: {}", ip);
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}
