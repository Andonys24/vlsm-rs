use comfy_table::{Table, presets::UTF8_FULL};

use crate::{
    ipv4::Ipv4,
    vlsm::{SubnetRequirement, allocate_vlsm},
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

    println!("Calculando VLSM para la red base: {}\n", base_ip_str);

    match allocate_vlsm(base_ip, requirements) {
        Ok(allocations) => {
            let mut table = Table::new();

            table
                .load_style(UTF8_FULL)
                .style_mut()
                .with_rounded_corners();
            table.set_header(vec![
                "Name (VLAN)",
                "Req / Disp",
                "Network / Prefix",
                "Mask",
                "Useful Range",
                "Broadcast",
            ]);

            for alloc in allocations {
                table.add_row(vec![
                    alloc.name,
                    format!("{} / {}", alloc.needed_hosts, alloc.subnet.usable_hosts),
                    format!("{}/{}", alloc.subnet.network_address, alloc.subnet.prefix),
                    alloc.subnet.mask.to_string(),
                    format!("{} - {}", alloc.subnet.first_host, alloc.subnet.last_host),
                    alloc.subnet.broadcast_address.to_string(),
                ]);
            }

            println!("{table}");
        }
        Err(e) => eprintln!("Error in VLSM calculation: {}", e),
    }
}
