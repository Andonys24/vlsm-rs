mod ipv4;
mod vlsm;

use std::io::{self, Write};

use crate::{
    ipv4::Ipv4,
    vlsm::{SubnetRequirement, allocate_vlsm},
};
use comfy_table::{Table, presets::UTF8_FULL};

fn prompt(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn main() {
    println!("=========================================");
    println!("\tVLSM Calculator - Rust");
    println!("=========================================\n");

    // Request the base IP
    let base_ip = loop {
        let input = prompt("Enter the base network IP (e.g., 192.168.0.0): ");
        match Ipv4::from_str(&input) {
            Ok(ip) => break ip,
            Err(e) => eprintln!("Error: {}. Try again.\n", e),
        }
    };

    let mut requirements = Vec::new();

    println!("\n--- Subnet Entry ---");
    println!("(Press Enter without typing anything in the name field to generate the table)\n");

    // enter subnets dynamically
    loop {
        let name = prompt(&format!("Subnet name #{}: ", requirements.len() + 1));

        if name.is_empty() {
            if requirements.is_empty() {
                eprintln!("You must enter at least one subnet before calculating.\n");
                continue;
            }
            break;
        }

        let hosts = loop {
            let hosts_input = prompt("Number of hosts required: ");

            match hosts_input.parse::<u32>() {
                Ok(n) if n > 0 => break n,
                _ => eprintln!("Enter an integer greater than 0.\n"),
            }
        };

        requirements.push(SubnetRequirement {
            name,
            needed_hosts: hosts,
        });
        println!("Subnet added.\n");
    }

    println!("\nCalculating VLSM table...\n");

    // Generate and display the table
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

    prompt("Press any key to exit...");
}
