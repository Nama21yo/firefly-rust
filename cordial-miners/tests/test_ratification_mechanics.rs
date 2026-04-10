use std::collections::HashMap;

use cordial_miners::{Block, Blocklace, Hash};

#[test]
fn test_block_round_calculation() {
    let mut blocklace = Blocklace::default();

    let genesis = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    blocklace.add_block(genesis.clone()).expect("genesis should insert");

    let a = Block {
        hash: Hash("A".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "A".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    blocklace.add_block(a.clone()).expect("A should insert");
    assert_eq!(blocklace.blocks.get(&a.hash).unwrap().round, 1);

    let b = Block {
        hash: Hash("B".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "B".to_string(),
        validator: "V2".to_string(),
        round: 1,
    };
    blocklace.add_block(b.clone()).expect("B should insert");
    assert_eq!(blocklace.blocks.get(&b.hash).unwrap().round, 1);

    let c = Block {
        hash: Hash("C".to_string()),
        parents: vec![a.hash.clone(), b.hash.clone()],
        data: "C".to_string(),
        validator: "V3".to_string(),
        round: 2,
    };
    blocklace.add_block(c.clone()).expect("C should insert");
    assert_eq!(blocklace.blocks.get(&c.hash).unwrap().round, 2);
}

#[test]
fn test_ratifies_threshold() {
    let mut blocklace = Blocklace::default();

    let mut weights = HashMap::new();
    weights.insert("V1".to_string(), 10);
    weights.insert("V2".to_string(), 10);
    weights.insert("V3".to_string(), 10);
    weights.insert("V4".to_string(), 10);

    let g = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    let target = Block {
        hash: Hash("T".to_string()),
        parents: vec![g.hash.clone()],
        data: "target".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let v2 = Block {
        hash: Hash("V2A".to_string()),
        parents: vec![target.hash.clone()],
        data: "v2 approves".to_string(),
        validator: "V2".to_string(),
        round: 2,
    };
    let v3 = Block {
        hash: Hash("V3A".to_string()),
        parents: vec![target.hash.clone()],
        data: "v3 approves".to_string(),
        validator: "V3".to_string(),
        round: 2,
    };
    let observer = Block {
        hash: Hash("OBS".to_string()),
        parents: vec![v2.hash.clone(), v3.hash.clone()],
        data: "observer".to_string(),
        validator: "V4".to_string(),
        round: 3,
    };
    let blind_observer = Block {
        hash: Hash("BLIND".to_string()),
        parents: vec![target.hash.clone()],
        data: "blind observer".to_string(),
        validator: "V4".to_string(),
        round: 2,
    };

    blocklace.add_block(g).expect("G should insert");
    blocklace.add_block(target.clone()).expect("T should insert");
    blocklace.add_block(v2).expect("V2 should insert");
    blocklace.add_block(v3).expect("V3 should insert");
    blocklace
        .add_block(observer.clone())
        .expect("observer should insert");
    blocklace
        .add_block(blind_observer.clone())
        .expect("blind observer should insert");

    assert!(blocklace.ratifies(&observer.hash, &target.hash, &weights));
    assert!(!blocklace.ratifies(&blind_observer.hash, &target.hash, &weights));
}

#[test]
fn test_super_ratifies_threshold() {
    let mut blocklace = Blocklace::default();

    let mut weights = HashMap::new();
    weights.insert("V1".to_string(), 10);
    weights.insert("V2".to_string(), 10);
    weights.insert("V3".to_string(), 10);
    weights.insert("V4".to_string(), 10);

    let g = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    let target = Block {
        hash: Hash("T".to_string()),
        parents: vec![g.hash.clone()],
        data: "target".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let v2 = Block {
        hash: Hash("V2A".to_string()),
        parents: vec![target.hash.clone()],
        data: "v2 approves".to_string(),
        validator: "V2".to_string(),
        round: 2,
    };
    let v3 = Block {
        hash: Hash("V3A".to_string()),
        parents: vec![target.hash.clone()],
        data: "v3 approves".to_string(),
        validator: "V3".to_string(),
        round: 2,
    };

    let r1 = Block {
        hash: Hash("R1".to_string()),
        parents: vec![v2.hash.clone(), v3.hash.clone()],
        data: "v1 ratifier".to_string(),
        validator: "V1".to_string(),
        round: 3,
    };
    let r2 = Block {
        hash: Hash("R2".to_string()),
        parents: vec![v2.hash.clone(), v3.hash.clone()],
        data: "v2 ratifier".to_string(),
        validator: "V2".to_string(),
        round: 3,
    };
    let r3 = Block {
        hash: Hash("R3".to_string()),
        parents: vec![v2.hash.clone(), v3.hash.clone()],
        data: "v3 ratifier".to_string(),
        validator: "V3".to_string(),
        round: 3,
    };

    let apex = Block {
        hash: Hash("APEX".to_string()),
        parents: vec![r1.hash.clone(), r2.hash.clone(), r3.hash.clone()],
        data: "apex observer".to_string(),
        validator: "V4".to_string(),
        round: 4,
    };

    blocklace.add_block(g).expect("G should insert");
    blocklace.add_block(target.clone()).expect("T should insert");
    blocklace.add_block(v2.clone()).expect("V2 should insert");
    blocklace.add_block(v3.clone()).expect("V3 should insert");
    blocklace.add_block(r1).expect("R1 should insert");
    blocklace.add_block(r2).expect("R2 should insert");
    blocklace.add_block(r3).expect("R3 should insert");
    blocklace.add_block(apex.clone()).expect("APEX should insert");

    assert!(blocklace.super_ratifies(&apex.hash, &target.hash, &weights));
}
