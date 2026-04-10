use cordial_miners::{Block, Blocklace, Hash};

#[test]
fn test_add_block_rejects_unknown_parents() {
    let mut blocklace = Blocklace::default();

    let genesis = Block {
        hash: Hash("genesis".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    blocklace.add_block(genesis.clone()).expect("genesis should insert");

    let block_1 = Block {
        hash: Hash("block-1".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "block 1".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    blocklace
        .add_block(block_1)
        .expect("block with known parent should insert");

    let block_2 = Block {
        hash: Hash("block-2".to_string()),
        parents: vec![Hash("unknown-parent".to_string())],
        data: "block 2".to_string(),
        validator: "V2".to_string(),
        round: 1,
    };

    assert!(blocklace.add_block(block_2).is_err());
}

#[test]
fn test_observes_direct_and_indirect_paths() {
    let mut blocklace = Blocklace::default();

    let g = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    let a = Block {
        hash: Hash("A".to_string()),
        parents: vec![g.hash.clone()],
        data: "A".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let b = Block {
        hash: Hash("B".to_string()),
        parents: vec![g.hash.clone()],
        data: "B".to_string(),
        validator: "V2".to_string(),
        round: 1,
    };
    let c = Block {
        hash: Hash("C".to_string()),
        parents: vec![a.hash.clone(), b.hash.clone()],
        data: "C".to_string(),
        validator: "V3".to_string(),
        round: 2,
    };

    blocklace.add_block(g.clone()).expect("G should insert");
    blocklace.add_block(a.clone()).expect("A should insert");
    blocklace.add_block(b.clone()).expect("B should insert");
    blocklace.add_block(c.clone()).expect("C should insert");

    assert!(blocklace.observes(&c.hash, &g.hash));
    assert!(blocklace.observes(&c.hash, &a.hash));
    assert!(!blocklace.observes(&a.hash, &b.hash));
}

#[test]
fn test_add_block_rejects_duplicates() {
    let mut blocklace = Blocklace::default();

    let genesis = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    let a = Block {
        hash: Hash("A".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "A".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };

    blocklace.add_block(genesis).expect("genesis should insert");
    blocklace
        .add_block(a.clone())
        .expect("first insert should succeed");

    assert!(blocklace.add_block(a).is_err());
}

#[test]
fn test_add_block_rejects_self_reference() {
    let mut blocklace = Blocklace::default();

    let genesis = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    blocklace.add_block(genesis).expect("genesis should insert");

    let self_ref = Block {
        hash: Hash("SELF".to_string()),
        parents: vec![Hash("SELF".to_string())],
        data: "self ref".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };

    assert!(blocklace.add_block(self_ref).is_err());
}

#[test]
fn test_approves_detects_equivocation() {
    let mut blocklace = Blocklace::default();

    let g = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    let x = Block {
        hash: Hash("X".to_string()),
        parents: vec![g.hash.clone()],
        data: "X".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let y = Block {
        hash: Hash("Y".to_string()),
        parents: vec![g.hash.clone()],
        data: "Y".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let z = Block {
        hash: Hash("Z".to_string()),
        parents: vec![x.hash.clone(), y.hash.clone()],
        data: "Z".to_string(),
        validator: "V2".to_string(),
        round: 2,
    };

    blocklace.add_block(g).expect("G should insert");
    blocklace.add_block(x.clone()).expect("X should insert");
    blocklace.add_block(y).expect("Y should insert");
    blocklace.add_block(z.clone()).expect("Z should insert");

    assert!(blocklace.observes(&z.hash, &x.hash));
    assert!(!blocklace.approves(&z.hash, &x.hash));
}
