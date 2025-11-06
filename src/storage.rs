use sled;
use crate::block::Block;
use serde_json;

#[derive(Clone)]
pub struct Storage {
    db: sled::Db,
}

impl Storage {
    pub fn new(path: &str) -> Self {
        let db = sled::open(path).expect("❌ Failed to open Sled database");
        Storage { db }
    }

    pub fn save_block(&self, block: &Block) {
        let key = format!("block_{}", block.index);
        let value = serde_json::to_string(block).unwrap();
        self.db.insert(key, value.as_bytes()).unwrap();
        self.db.flush().unwrap();
    }

    pub fn load_block(&self, index: u64) -> Option<Block> {
        let key = format!("block_{}", index);
        if let Some(value) = self.db.get(key).unwrap() {
            let block: Block = serde_json::from_slice(&value).unwrap();
            Some(block)
        } else {
            None
        }
    }

    pub fn load_chain(&self) -> Vec<Block> {
        let mut chain = vec![];
        let mut index = 0;
        while let Some(block) = self.load_block(index) {
            chain.push(block);
            index += 1;
        }
        chain
    }

       /// 🧹 Clear the entire blockchain database
    pub fn clear(&self) {
        println!("⚠️  Clearing blockchain storage...");
        self.db.clear().expect("❌ Failed to clear database");
        self.db.flush().unwrap();
        println!("✅ All blockchain data deleted from Sled storage!");
    }
    
}
