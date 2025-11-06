mod block;
mod blockchain;
mod utils;
mod storage;

use blockchain::Blockchain;
use std::io::{self, Write};

fn main() {
    let mut blockchain = Blockchain::new();

    println!("🚀 Simple CLI Blockchain in Rust");
    println!("Commands:");
    println!("  add <data>       → Add new block");
    println!("  print            → Print blockchain");
    println!("  validate         → Check chain integrity");
    println!("  temper <i> <msg> → Modify a block (simulate tampering)");
    println!("  repair           → Fix blockchain hashes and links");
    println!("  clear            → Clearing blockchain storage");
    println!("  exit             → Quit the program\n");

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        let mut parts = input.splitn(3, ' ');
        let command = parts.next().unwrap_or("").to_lowercase();

        match command.as_str() {
            "add" => {
                let data = parts.collect::<Vec<&str>>().join(" ");
                if data.is_empty() {
                    println!("⚠️  Please provide data for the block.\n");
                } else {
                    blockchain.add_block(data);
                    println!("✅ Block added successfully!\n");
                }
            }

                // 🧱 New Command: repair blockchain
            "repair" => {
                blockchain.repair();
                println!("✅ Blockchain has been repaired successfully!\n");
            }

            "print" => blockchain.print_chain(),
            "clear" => blockchain.clear_storage(),

            "validate" => {
                let valid = blockchain.is_valid();
                if valid {
                    println!("✅ Blockchain is valid.\n");
                } else {
                    println!("❌ Blockchain integrity compromised!\n");
                }
            }

            "temper" => {
                let index_str = parts.next();
                let new_data = parts.collect::<Vec<&str>>().join(" ");

                if let Some(idx) = index_str {
                    if let Ok(i) = idx.parse::<usize>() {
                        if new_data.is_empty() {
                            println!("⚠️  Provide new data to modify the block.\n");
                        } else {
                            blockchain.temper_block(i, new_data);
                        }
                    } else {
                        println!("⚠️  Invalid index.\n");
                    }
                } else {
                    println!("⚠️  Usage: temper <index> <new_data>\n");
                }
            }

            "exit" => {
                println!("\n👋 Exiting...");
                break;
            }

            _ => {
                println!("⚠️  Unknown command! Try: add | print | validate | temper | exit\n");
            }
        }
    }
}
