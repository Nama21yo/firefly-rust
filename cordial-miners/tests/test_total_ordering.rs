use cordial_miners::{Block, Blocklace, Hash};

#[test]
fn test_causal_history_extraction() {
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
    let x = Block {
        hash: Hash("X".to_string()),
        parents: vec![g.hash.clone()],
        data: "rogue".to_string(),
        validator: "VX".to_string(),
        round: 1,
    };
    let l = Block {
        hash: Hash("L".to_string()),
        parents: vec![a.hash.clone(), b.hash.clone()],
        data: "leader".to_string(),
        validator: "VL".to_string(),
        round: 2,
    };

    blocklace.add_block(g.clone()).expect("G should insert");
    blocklace.add_block(a.clone()).expect("A should insert");
    blocklace.add_block(b.clone()).expect("B should insert");
    blocklace.add_block(x.clone()).expect("X should insert");
    blocklace.add_block(l.clone()).expect("L should insert");

    let history = blocklace.causal_history(&l.hash);

    assert!(history.contains(&g.hash));
    assert!(history.contains(&a.hash));
    assert!(history.contains(&b.hash));
    assert!(!history.contains(&x.hash));
    assert!(!history.contains(&l.hash));
}

#[test]
fn test_deterministic_total_ordering() {
    let mut blocklace = Blocklace::default();

    let g = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    let a = Block {
        hash: Hash("HashA".to_string()),
        parents: vec![g.hash.clone()],
        data: "A".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let b = Block {
        hash: Hash("HashB".to_string()),
        parents: vec![g.hash.clone()],
        data: "B".to_string(),
        validator: "V2".to_string(),
        round: 1,
    };
    let l = Block {
        hash: Hash("HashL".to_string()),
        parents: vec![a.hash.clone(), b.hash.clone()],
        data: "leader".to_string(),
        validator: "VL".to_string(),
        round: 2,
    };

    blocklace.add_block(g.clone()).expect("G should insert");
    blocklace.add_block(a.clone()).expect("A should insert");
    blocklace.add_block(b.clone()).expect("B should insert");
    blocklace.add_block(l.clone()).expect("L should insert");

    let ordered = blocklace.order_dag(&l.hash).expect("order should succeed");
    assert_eq!(ordered, vec![g.hash.clone(), a.hash.clone(), b.hash.clone(), l.hash.clone()]);

    let mut blocklace2 = Blocklace::default();
    let g2 = Block {
        hash: Hash("G".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    let z = Block {
        hash: Hash("HashZ".to_string()),
        parents: vec![g2.hash.clone()],
        data: "Z".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };
    let b2 = Block {
        hash: Hash("HashB".to_string()),
        parents: vec![g2.hash.clone()],
        data: "B".to_string(),
        validator: "V2".to_string(),
        round: 1,
    };
    let l2 = Block {
        hash: Hash("HashL".to_string()),
        parents: vec![z.hash.clone(), b2.hash.clone()],
        data: "leader".to_string(),
        validator: "VL".to_string(),
        round: 2,
    };

    blocklace2.add_block(g2.clone()).expect("G should insert");
    blocklace2.add_block(z.clone()).expect("Z should insert");
    blocklace2.add_block(b2.clone()).expect("B should insert");
    blocklace2.add_block(l2.clone()).expect("L should insert");

    let ordered2 = blocklace2.order_dag(&l2.hash).expect("order should succeed");
    assert_eq!(ordered2, vec![g2.hash.clone(), b2.hash.clone(), z.hash.clone(), l2.hash.clone()]);
}
