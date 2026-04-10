use comm::rust::peer_node::PeerNode;
use models::rust::casper::pretty_printer::PrettyPrinter;
use models::rust::casper::protocol::casper_message::BlockMessage;
use tokio::io::AsyncWriteExt;

const CAPTURE_PATH: &str = "captured_block.txt";

pub fn capture_incoming_block(peer: &PeerNode, block: &BlockMessage) {
    let peer = peer.clone();
    let block = block.clone();

    tokio::spawn(async move {
        let payload = format!(
            "captured_at_unix_ms: {}\nsource_peer: {:#?}\n{}\n\n",
            now_unix_ms(),
            peer,
            format_block_section(&block)
        );

        match tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(CAPTURE_PATH)
            .await
        {
            Ok(mut file) => {
                if let Err(error) = file.write_all(payload.as_bytes()).await {
                    tracing::warn!("Failed to write captured block dump: {}", error);
                }
            }
            Err(error) => {
                tracing::warn!("Failed to open captured block dump file: {}", error);
            }
        }
    });
}

pub fn capture_local_block(source: &str, block: &BlockMessage) {
    append_capture_entry(format!(
        "captured_at_unix_ms: {}\nsource: {}\n{}\n\n",
        now_unix_ms(),
        source,
        format_block_section(block)
    ));
}

pub fn capture_propose_outcome(source: &str, outcome: impl std::fmt::Debug) {
    append_capture_entry(format!(
        "captured_at_unix_ms: {}\nsource: {}\npropose_outcome: {:#?}\n\n",
        now_unix_ms(),
        source,
        outcome
    ));
}

pub fn capture_stage(stage: &str, payload: impl std::fmt::Debug) {
    append_capture_entry(format!(
        "captured_at_unix_ms: {}\nstage: {}\npayload: {:#?}\n\n",
        now_unix_ms(),
        stage,
        payload
    ));
}

fn append_capture_entry(payload: String) {
    tokio::spawn(async move {
        match tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(CAPTURE_PATH)
            .await
        {
            Ok(mut file) => {
                if let Err(error) = file.write_all(payload.as_bytes()).await {
                    tracing::warn!("Failed to write captured block dump: {}", error);
                }
            }
            Err(error) => {
                tracing::warn!("Failed to open captured block dump file: {}", error);
            }
        }
    });
}

fn now_unix_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn format_block_section(block: &BlockMessage) -> String {
    format!(
        "block_format_type: BlockMessage\nblock_hash_hex: {}\nblock_pretty: {}\nblock_payload_debug: {:#?}",
        PrettyPrinter::build_string_no_limit(&block.block_hash),
        PrettyPrinter::build_string_block_message(block, true),
        block
    )
}
