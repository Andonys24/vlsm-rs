# vlsm-rs 🚀

A blazingly fast, interactive Variable Length Subnet Mask (VLSM) calculator written in pure Rust.

Unlike traditional calculators that rely on heavy string manipulation or floating-point math, `vlsm-rs` treats IPv4 addresses as they are intended to be: **32-bit unsigned integers (`u32`)**. By utilizing low-level bitwise operations (`&`, `|`, `!`, `<<`), it calculates perfect subnet allocations with maximum CPU efficiency.

## ✨ Features

- **Interactive CLI:** A user-friendly, step-by-step terminal interface.
- **Auto-Sorting:** Automatically sorts your subnet requirements from largest to smallest (the golden rule of VLSM) to prevent overlaps and wasted space.
- **Zero-Allocation Math:** Core logic runs entirely on integer bit shifts and boolean algebra.
- **Beautiful Output:** Renders a clean, highly readable UTF-8 table in your terminal.

## 🛠️ Installation

Make sure you have [Rust and Cargo](https://www.rust-lang.org/tools/install) installed on your system.

1. Clone the repository:
   git clone https://github.com/Andonys24/vlsm-rs.git
   cd vlsm-rs

2. Build and run the project:
   cargo run --release

_(Alternatively, you can build the binary with `cargo build --release` and run the executable found in `./target/release/vlsm-rs`)_

## 🚀 How to Use

1. Launch the application.
2. Enter your **Base Network IP** (e.g., `192.168.0.0`).
3. Enter the **Name** and the **Number of Hosts** required for each subnet.
4. When you are done adding subnets, simply **press Enter** on a blank name prompt.
5. The engine will instantly calculate the prefixes, masks, ranges, and broadcast addresses, and display them in a structured table.

### Example Output

```
=========================================
	VLSM Calculator - Rust
=========================================

Enter the base network IP (e.g., 192.168.0.0): 192.168.0.0

--- Subnet Entry ---
(Press Enter without typing anything in the name field to generate the table)

Subnet name #1: Sales VLAN
Number of hosts required: 50
Subnet added.

Subnet name #2: IT VLAN
Number of hosts required: 12
Subnet added.

Subnet name #3:

Calculating VLSM table...

┌─────────────┬────────────┬──────────────────┬─────────────────┬─────────────────────────────┬──────────────┐
│ Name (VLAN) ┆ Req / Disp ┆ Network / Prefix ┆ Mask            ┆ Useful Range                ┆ Broadcast    │
╞═════════════╪════════════╪══════════════════╪═════════════════╪═════════════════════════════╪══════════════╡
│ Sales VLAN  ┆ 50 / 62    ┆ 192.168.0.0/26   ┆ 255.255.255.192 ┆ 192.168.0.1 - 192.168.0.62  ┆ 192.168.0.63 │
├╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
│ IT VLAN     ┆ 12 / 14    ┆ 192.168.0.64/28  ┆ 255.255.255.240 ┆ 192.168.0.65 - 192.168.0.78 ┆ 192.168.0.79 │
└─────────────┴────────────┴──────────────────┴─────────────────┴─────────────────────────────┴──────────────┘
Press any key to exit...
```

## 🧠 The Bitwise Magic (Under the Hood)

In this project, an IP address is parsed into a single `u32` (unsigned 32-bit integer). This allows us to calculate network addresses, broadcast addresses, and masks in microseconds using basic boolean algebra:

```rust
let network_address = ip & mask;                  // Logical AND
let broadcast_address = network_address | !mask;  // Logical OR with inverted mask
```

This guarantees memory safety, prevents string allocation overhead, and utilizes the CPU's native binary operations.

## License

This project is open-source and available under the MIT License.
