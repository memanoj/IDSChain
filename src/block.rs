use std::fmt;
use crate::utils::{current_timestamp, calculate_sha256};
use serde::{Serialize, Deserialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: u128,
    pub data: String,
    pub previous_hash: String,
    pub hash: String,
}

impl Block {
    pub fn new(index: u64, data: String, previous_hash: String) -> Self {
        let timestamp = current_timestamp();
        let hash = Block::calculate_hash(index, timestamp, &data, &previous_hash);

        Block {
            index,
            timestamp,
            data,
            previous_hash,
            hash,
        }
    }

    pub fn calculate_hash(index: u64, timestamp: u128, data: &str, previous_hash: &str) -> String {
        let content = format!("{}{}{}{}", index, timestamp, data, previous_hash);
        calculate_sha256(&content)
    }
}

impl fmt::Display for Block {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "\n------------------------------\n\
             Block #{}\n\
             Timestamp: {}\n\
             Data: {}\n\
             Prev Hash: {}\n\
             Hash: {}\n",
            self.index, self.timestamp, self.data, self.previous_hash, self.hash
        )
    }
}
