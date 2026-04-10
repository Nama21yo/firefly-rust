use cordial_miners::{Block, Blocklace, BlocklaceAdapter, GrpcBlockMessage, Hash};

#[test]
fn test_adapter_accepts_valid_grpc_message() {
    let mut blocklace = Blocklace::default();

    let genesis = Block {
        hash: Hash("genesis".to_string()),
        parents: vec![],
        data: "genesis".to_string(),
        validator: "V0".to_string(),
        round: 0,
    };
    blocklace.add_block(genesis.clone()).expect("genesis should insert");

    let msg = GrpcBlockMessage {
        block_hash_hex: "block-1".to_string(),
        parents_hash_list: vec![genesis.hash.0.clone()],
        sender: "V1".to_string(),
        payload: "payload".to_string(),
    };

    {
        let mut adapter = BlocklaceAdapter::new(&mut blocklace);
        assert!(adapter.receive_broadcast(msg).is_ok());
    }

    assert!(blocklace
        .blocks
        .contains_key(&Hash("block-1".to_string())));
}

#[test]
fn test_adapter_rejects_orphan_grpc_message() {
    let mut blocklace = Blocklace::default();

    let msg = GrpcBlockMessage {
        block_hash_hex: "orphan".to_string(),
        parents_hash_list: vec!["missing-parent".to_string()],
        sender: "V2".to_string(),
        payload: "orphan payload".to_string(),
    };

    let mut adapter = BlocklaceAdapter::new(&mut blocklace);
    let err = adapter
        .receive_broadcast(msg)
        .expect_err("orphan should fail");

    assert!(err.contains("missing parent"));
}
