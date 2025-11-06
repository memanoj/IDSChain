# IDSChain

# 🧱 Simple Rust Blockchain with Sled Storage

A lightweight, educational blockchain implementation in **Rust** — featuring persistent storage using **Sled**, tampering simulation, validation, and automatic repair.  
Perfect for learning blockchain fundamentals like hashing, immutability, and data integrity.

---

## 🚀 Features

✅ **Block creation & hashing** using SHA-256  
✅ **Persistent storage** via [Sled](https://github.com/spacejam/sled) embedded database  
✅ **Genesis block auto-generation**  
✅ **Blockchain integrity validation**  
✅ **Tamper simulation** and detection  
✅ **Automatic repair** of chain links  
✅ **Simple CLI interface** for experimentation  

---

## ⚙️ Installation & Setup

### 🦀 1. Install Rust (if not already installed)

If you don’t have Rust installed, run the following command in your terminal:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then follow the on-screen instructions.  
Once installed, verify with:

```bash
rustc --version
```

If you see output like `rustc 1.xx.x (yyyy-mm-dd)`, Rust is installed successfully.  
For more info, visit the official Rust installation page:  
👉 [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)

---

### 📦 2. Clone the repository
```bash
git clone https://github.com/memanoj/IDSChain.git
cd rust-blockchain
```

### 🔧 3. Build the project
```bash
cargo build
```

### ▶️ 4. Run the blockchain CLI
```bash
cargo run
```

---

## 🧩 CLI Commands

Once running, you can interact with the blockchain using these commands:

| Command | Description |
|----------|-------------|
| `add <data>` | Add a new block with your data |
| `print` | Display the entire blockchain |
| `validate` | Check blockchain integrity |
| `temper <index> <new_data>` | Simulate tampering on a specific block |
| `repair` | Repair hashes and links using stored data |
| `clear` | Clear blockchain from memory and database |
| `exit` | Exit the program |

---

## 💡 Example Usage

```bash
> add Hello Blockchain!
✅ Block #1 added successfully and saved to Sled DB!

> print
------------------------------
Block #0
Timestamp: 1730880000000
Data: Genesis Block
Prev Hash: 0
Hash: 4a8c...

------------------------------
Block #1
Timestamp: 1730880012450
Data: Hello Blockchain!
Prev Hash: 4a8c...
Hash: b1e3...

> validate
✅ Blockchain passed all integrity checks.
```

Tamper and repair demo:
```bash
> temper 1 "Tampered Data!"
⚠️  Block #1 data tampered successfully!

> validate
⚠️  Block #1 data/hash mismatch! Possible tampering.
❌ Blockchain integrity compromised!

> repair
🔧 Starting blockchain repair...
✅ Blockchain has been repaired successfully!

> validate
✅ Blockchain passed all integrity checks.
```

---

## 🧰 Tech Stack

- **Rust** — safe and fast systems programming  
- **Sled** — embedded key-value store  
- **Serde / Serde JSON** — for serializing blocks  
- **Sha2 crate** — for secure hashing  

---

## 🧪 Learning Outcomes

This project helps you understand:
- How blockchain data immutability works  
- How hashes link blocks together  
- How tampering detection and repair work  
- How persistence is added to a blockchain  

---

## 🧼 Reset or Clean Database

To clear all blockchain data:

```bash
> clear
⚠️  Clearing blockchain storage...
✅ Blockchain memory and storage cleared!
```

---

## 🧑‍💻 Author

**Manoj Kumar**  
📧 [https://memanoj.netlify.app/]  
🐙 [GitHub Profile](https://github.com/memanoj)

---

## 🪪 License

This project is licensed under the **MIT License**.  
You’re free to use, modify, and distribute it for educational or personal projects.
# IDSChain
