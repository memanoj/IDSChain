use crate::block::Block;
use crate::storage::Storage;

pub struct Blockchain {
    pub chain: Vec<Block>,
    pub storage: Storage,
} 

impl Blockchain {
  pub fn new() -> Self {
        let storage = Storage::new("blockchain_db");
        let mut chain = storage.load_chain();
        if chain.is_empty() {
            let genesis = Block::new(0, "Genesis Block".to_string(), "0".to_string());
            storage.save_block(&genesis);
            chain.push(genesis);
            println!("🧱 Created new Genesis Block and initialized blockchain.");
        } else {
            println!("📦 Loaded {} blocks from Sled database.", chain.len());
        }

        Blockchain { chain, storage }
    }


  pub fn add_block(&mut self, data: String) {
    // Handle empty chain case — create genesis block if missing
    if self.chain.is_empty() {
        let genesis = Block::new(0, "Genesis Block".to_string(), "0".to_string());
        self.storage.save_block(&genesis);
        self.chain.push(genesis);
    }

    // Get the previous block (safe unwrap since chain is not empty now)
    let last_block = self.chain.last().unwrap().clone();
    if self.storage.load_block(last_block.index + 1).is_some() {
    println!("⚠️  Block #{} already exists in DB, skipping add.", last_block.index + 1);
    return;
    }

    // Create the new block
    let new_block = Block::new(last_block.index + 1, data, last_block.hash.clone());

    // ✅ Save to in-memory chain
    self.chain.push(new_block.clone());

    // ✅ Persist block to Sled storage
    self.storage.save_block(&new_block);

    println!("✅ Block #{} added successfully and saved to Sled DB!", new_block.index);
}
    pub fn print_chain(&self) {
        for block in &self.chain {
            println!("{}", block);
        }
    }

pub fn is_valid(&self) -> bool {
    for i in 0..self.chain.len() {
        let block = &self.chain[i];

        let recalculated_hash = Block::calculate_hash(
            block.index,
            block.timestamp,
            &block.data,
            &block.previous_hash,
        );

        if block.hash != recalculated_hash {
            println!("⚠️  Block #{} data/hash mismatch! Possible tampering.", i);
            return false;
        }

        if i > 0 {
            let prev = &self.chain[i - 1];
            if block.previous_hash != prev.hash {
                println!("❌ Chain broken between block #{} and #{}", i - 1, i);
                return false;
            }
        }
    }

    println!("✅ Blockchain passed all integrity checks.");
    true
}

pub fn temper_block(&mut self, index: usize, new_data: String) {

    if index < self.chain.len() {
        self.chain[index].data = new_data;
        println!("⚠️  Block #{} data tampered successfully!", index);
    } else {
        println!("❌ Invalid block index!");
    }
}

/// 🛠️ Repair method — rebuilds hashes and links from genesis
pub fn repair(&mut self) {
    println!("🔧 Starting blockchain repair...");

    // Step 1: Load the clean chain from the persistent storage
    let db_chain = self.storage.load_chain();

    if db_chain.is_empty() {
        println!("⚠️  No stored chain found in database. Nothing to repair.");
        return;
    }

    // Step 2: Compare each block with the stored version
    for i in 0..self.chain.len().min(db_chain.len()) {
        let memory_block = &self.chain[i];
        let stored_block = &db_chain[i];

        // Compare data or hash — if either differs, restore from DB
        if memory_block.data != stored_block.data || memory_block.hash != stored_block.hash {
            println!("⚠️  Restoring Block #{} from Sled storage...", i);
            self.chain[i] = stored_block.clone();
        }
    }

    // Step 3: Rebuild proper hash links across all blocks
    for i in 1..self.chain.len() {
        self.chain[i].previous_hash = self.chain[i - 1].hash.clone();
        self.chain[i].hash = Block::calculate_hash(
            self.chain[i].index,
            self.chain[i].timestamp,
            &self.chain[i].data,
            &self.chain[i].previous_hash,
        );
    }

    println!("✅ Blockchain has been repaired successfully!");
}

 pub fn clear_storage(&mut self) {
        self.storage.clear();
        self.chain.clear();
        println!("✅ Blockchain memory and storage cleared!");
    }

}
