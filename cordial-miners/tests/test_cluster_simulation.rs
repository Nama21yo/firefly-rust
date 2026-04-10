use cordial_miners::{Block, Blocklace, Hash};

#[test]
fn test_4_node_cluster_achieves_identical_total_order() {
    let genesis = Block {
        hash: Hash("Genesis".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };

    let block_a = Block {
        hash: Hash("A".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "tx-a".to_string(),
        validator: "V1".to_string(),
        round: 1,
    };

    let block_b = Block {
        hash: Hash("B".to_string()),
        parents: vec![genesis.hash.clone()],
        data: "tx-b".to_string(),
        validator: "V2".to_string(),
        round: 1,
    };

    let block_c = Block {
        hash: Hash("C".to_string()),
        parents: vec![block_a.hash.clone()],
        data: "tx-c".to_string(),
        validator: "V3".to_string(),
        round: 2,
    };

    let block_d = Block {
        hash: Hash("D".to_string()),
        parents: vec![block_b.hash.clone()],
        data: "tx-d".to_string(),
        validator: "V4".to_string(),
        round: 2,
    };

    let leader = Block {
        hash: Hash("Leader".to_string()),
        parents: vec![block_c.hash.clone(), block_d.hash.clone()],
        data: "leader-wave".to_string(),
        validator: "V1".to_string(),
        round: 3,
    };

    let sequence_1 = vec![
        genesis.clone(),
        block_a.clone(),
        block_b.clone(),
        block_c.clone(),
        block_d.clone(),
        leader.clone(),
    ];
    let sequence_2 = vec![
        genesis.clone(),
        block_b.clone(),
        block_a.clone(),
        block_d.clone(),
        block_c.clone(),
        leader.clone(),
    ];
    let sequence_3 = vec![
        genesis.clone(),
        block_b.clone(),
        block_d.clone(),
        block_a.clone(),
        block_c.clone(),
        leader.clone(),
    ];
    let sequence_4 = vec![genesis, block_a, block_c, block_b, block_d, leader.clone()];

    let mut node1 = Blocklace::default();
    let mut node2 = Blocklace::default();
    let mut node3 = Blocklace::default();
    let mut node4 = Blocklace::default();

    for block in sequence_1 {
        node1.add_block(block).expect("node1 insert should succeed");
    }
    for block in sequence_2 {
        node2.add_block(block).expect("node2 insert should succeed");
    }
    for block in sequence_3 {
        node3.add_block(block).expect("node3 insert should succeed");
    }
    for block in sequence_4 {
        node4.add_block(block).expect("node4 insert should succeed");
    }

    let node1_order = node1.order_dag(&leader.hash).expect("node1 order should succeed");
    let node2_order = node2.order_dag(&leader.hash).expect("node2 order should succeed");
    let node3_order = node3.order_dag(&leader.hash).expect("node3 order should succeed");
    let node4_order = node4.order_dag(&leader.hash).expect("node4 order should succeed");

    assert_eq!(node1_order, node2_order);
    assert_eq!(node1_order, node3_order);
    assert_eq!(node1_order, node4_order);
}
