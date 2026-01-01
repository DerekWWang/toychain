mod toychain;

fn main() {
    println!("Hello, world!");
    let mut chain = toychain::Chain::new(String::from("Miner1"), 8);
    chain.new_transaction(String::from("Alice"), String::from("Bob"), 50.0);
    chain.generate_block();

    chain.new_transaction(String::from("Bob"), String::from("Charlie"), 25.0);
    chain.new_transaction(String::from("Alice"), String::from("Charlie"), 30.0);
    chain.generate_block();
}
