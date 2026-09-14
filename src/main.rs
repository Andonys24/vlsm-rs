use crate::{
    ipv4::Ipv4,
    vlsm::{Subnet, SubnetRequirement, allocate_vlsm},
};

mod ipv4;
mod vlsm;

fn main() {
    let base_ip_str = "192.168.0.0";
    let base_ip = Ipv4::from_str(base_ip_str).unwrap();
    let requirements = vec![
        SubnetRequirement {
            name: "VLAN 20 - IT".to_string(),
            needed_hosts: 12,
        },
        SubnetRequirement {
            name: "VLAN 10 - Ventas".to_string(),
            needed_hosts: 50,
        },
        SubnetRequirement {
            name: "VLAN 40 - Enlace P2P".to_string(),
            needed_hosts: 2,
        },
        SubnetRequirement {
            name: "VLAN 30 - Directivos".to_string(),
            needed_hosts: 25,
        },
    ];

    println!("Red Base: {}", base_ip_str);
    println!("Calculando VLSM...\n");

    match allocate_vlsm(base_ip, requirements) {
        Ok(allocations) => {
            for alloc in allocations {
                println!(
                    "--- {} (Solicitados: {}) ---",
                    alloc.name, alloc.needed_hosts
                );
                println!(
                    "Red:\t{}/{}",
                    alloc.subnet.network_address, alloc.subnet.prefix
                );
                println!("Mascara:\t{}", alloc.subnet.mask);
                println!(
                    "Rango:\t{} - {}",
                    alloc.subnet.first_host, alloc.subnet.last_host
                );
                println!("Broadcast:\t{}", alloc.subnet.broadcast_address);
                println!(
                    "Disp/Reque:\t{} / {}\n",
                    alloc.subnet.usable_hosts, alloc.needed_hosts
                );
            }
        }
        Err(e) => eprint!("Error en el calculo VLSM: {}", e),
    }
}
