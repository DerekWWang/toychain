use time::OffsetDateTime;
use serde_derive::Serialize;
use sha2::Sha256;
use sha2::Digest;

#[derive(Serialize, Clone, Debug)]
pub struct Transaction {
    from: String,
    to: String,
    amount: f32,
}

#[derive(Serialize, Clone, Debug)]
pub struct BlockHeader {
    timestamp: i64,
    previous_hash: String,
    merkle_root: String,
    nonce: u32,
    difficulty: u32,
}

#[derive(Clone, Serialize, Debug)]
pub struct Block {
    header : BlockHeader,
    transactions: Vec<Transaction>,
    count: u32,
}

pub struct Chain {
    chain: Vec<Block>,
    current_transactions: Vec<Transaction>,
    difficulty: u32,
    miner_address: String,
    reward: f32,
}

impl Chain {
    pub fn new(miner_address: String, difficulty: u32) -> Chain {
        let mut chain = Chain {
            chain: Vec::new(),
            current_transactions: Vec::new(), 
            difficulty,
            miner_address,
            reward: 100.0
        };

        chain.generate_block();
        chain
    }

    pub fn new_transaction(self: &mut Chain, sender: String, receiver: String, amount: f32) -> bool {
        let transaction = Transaction {
            from: sender,
            to: receiver,
            amount,
        };
        self.current_transactions.push(transaction);
        true
    }

    pub fn get_previous_hash(&self) -> String {
        let block = match self.chain.last() {
            Some(b) => b,
            None => return String::from_utf8(vec![0; 64]).unwrap(),
        };

        Chain::generate_hash(&block.header)
    }

    pub fn generate_block(&mut self) -> bool {
        let header = BlockHeader {
            timestamp: OffsetDateTime::now_utc().unix_timestamp(),
            nonce: 0,
            previous_hash: self.get_previous_hash(),
            difficulty: self.difficulty,
            merkle_root: String::new(),
        };

        let reward_transaction = Transaction {
            to: self.miner_address.clone(),
            from: String::from("Root"),
            amount: self.reward
        };

        let mut block = Block {
            header,
            count: 0,
            transactions: vec![]
        };

        block.transactions.push(reward_transaction);
        block.transactions.append(&mut self.current_transactions);
        block.count = block.transactions.len() as u32;
        block.header.merkle_root = Chain::get_merkle(block.transactions.clone());
        Chain::get_proof_of_work(&mut block.header);

        println!("{:?}", &block);
        self.chain.push(block);
        true
    }

    pub fn get_merkle(current_transactions: Vec<Transaction>) -> String {
        let mut merkle = Vec::new();

        for t in &current_transactions {
            let txn_hash = Chain::generate_hash(t);
            merkle.push(txn_hash);
        }

        if merkle.len() % 2 == 1 {
            let last = merkle.last().cloned().unwrap();
            merkle.push(last);
        }

        while merkle.len() > 1 {
            let mut h1 = merkle.remove(0);
            let mut h2 = merkle.remove(0);
            h1.push_str(&mut h2);
            let nh = Chain::generate_hash(&h1);
            merkle.push(nh);
        }

        merkle.pop().unwrap()
    }

    pub fn get_proof_of_work(header: &mut BlockHeader) {
        loop {
            let hash = Chain::generate_hash(header);
            let prefix = "0".repeat(header.difficulty as usize);
            if hash.starts_with(&prefix) {
                break;
            } else {
                header.nonce += 1;
            }
        }
    }

    pub fn generate_hash<T: serde::Serialize>(item: &T) -> String {
        let serialized = serde_json::to_string(item).unwrap();
        Chain::nhash(2, serialized)
    }

    pub fn nhash(n: u32, input: String) -> String {
        let mut result = input;
        for _ in 0..n {
            let mut hasher = Sha256::new();
            hasher.update(result.as_bytes());
            let hash = hasher.finalize();
            result = hex::encode(hash);
        }

        result
    }
}