use std::collections::HashMap;

use cordial_miners::{Block, Blocklace, Hash};

#[test]
fn test_is_cordial_meets_supermajority() {
    let mut blocklace = Blocklace::default();

    let mut validator_weights = HashMap::new();
    validator_weights.insert("V1".to_string(), 10);
    validator_weights.insert("V2".to_string(), 10);
    validator_weights.insert("V3".to_string(), 10);
    validator_weights.insert("V4".to_string(), 10);

    let genesis = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "GEN".to_string(),
        round: 0,
    };
    let block_target = Block {
        hash: Hash("T".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "target".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let v2_block = Block {
        hash: Hash("V2B".to_string()),
        parents: vec![block_target.hash.clone()],
        data: "v2 approves target".to_string(),
        validator: "V2".to_string(),
        round: 2,
    };
    let v3_block = Block {
        hash: Hash("V3B".to_string()),
        parents: vec![block_target.hash.clone()],
        data: "v3 approves target".to_string(),
        validator: "V3".to_string(),
        round: 2,
    };

    blocklace.add_block(genesis).expect("genesis should insert");
    blocklace
        .add_block(block_target.clone())
        .expect("target should insert");
    blocklace.add_block(v2_block).expect("V2 block should insert");
    blocklace.add_block(v3_block).expect("V3 block should insert");

    assert!(blocklace.is_cordial(&block_target.hash, &validator_weights));
}

#[test]
fn test_is_not_cordial_below_threshold() {
    let mut blocklace = Blocklace::default();

    let mut validator_weights = HashMap::new();
    validator_weights.insert("V1".to_string(), 10);
    validator_weights.insert("V2".to_string(), 10);
    validator_weights.insert("V3".to_string(), 10);
    validator_weights.insert("V4".to_string(), 10);

    let genesis = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "GEN".to_string(),
        round: 0,
    };
    let block_target = Block {
        hash: Hash("T".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "target".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let v2_block = Block {
        hash: Hash("V2B".to_string()),
        parents: vec![block_target.hash.clone()],
        data: "v2 approves target".to_string(),
        validator: "V2".to_string(),
        round: 2,
    };
    let v3_block = Block {
        hash: Hash("V3B".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "v3 does not observe target".to_string(),
        validator: "V3".to_string(),
        round: 1,
    };
    let v4_block = Block {
        hash: Hash("V4B".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "v4 does not observe target".to_string(),
        validator: "V4".to_string(),
        round: 1,
    };

    blocklace.add_block(genesis).expect("genesis should insert");
    blocklace
        .add_block(block_target.clone())
        .expect("target should insert");
    blocklace.add_block(v2_block).expect("V2 block should insert");
    blocklace.add_block(v3_block).expect("V3 block should insert");
    blocklace.add_block(v4_block).expect("V4 block should insert");

    assert!(!blocklace.is_cordial(&block_target.hash, &validator_weights));
}
