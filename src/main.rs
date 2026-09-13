use crate::{ipv4::Ipv4, vlsm::Subnet};

mod ipv4;
mod vlsm;

fn main() {
    let ip_str = "192.168.1.100";
    let prefix = 26;

    match Ipv4::from_str(ip_str) {
        Ok(ip) => {
            println!("IP Base: {}/{}", ip_str, prefix);

            match Subnet::new(ip, prefix) {
                Ok(subnet) => {
                    println!("--- Resultados Bitwise ---");
                    println!("Mascara de red: {}/{}", subnet.mask, subnet.prefix);
                    println!("Direccion de red: {}", subnet.network_address);
                    println!("Primera IP util: {}", subnet.first_host);
                    println!("Ultima IP util: {}", subnet.last_host);
                    println!("Direccion de Broadcast: {}", subnet.broadcast_address);
                    println!("Host utiles: {}", subnet.usable_hosts);
                }
                Err(e) => eprintln!("Error al calcular subred: {}", e),
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}
