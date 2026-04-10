use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Hash(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub hash: Hash,
    pub parents: Vec<Hash>,
    pub data: String,
    pub validator: String,
    pub round: u64,
}

#[derive(Default)]
pub struct Blocklace {
    pub blocks: HashMap<Hash, Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrpcBlockMessage {
    pub block_hash_hex: String,
    pub parents_hash_list: Vec<String>,
    pub sender: String,
    pub payload: String,
}

pub struct BlocklaceAdapter<'a> {
    blocklace: &'a mut Blocklace,
}

impl<'a> BlocklaceAdapter<'a> {
    pub fn new(blocklace: &'a mut Blocklace) -> Self { Self { blocklace } }

    pub fn receive_broadcast(&mut self, msg: GrpcBlockMessage) -> Result<(), String> {
        let parents: Vec<Hash> = msg.parents_hash_list.into_iter().map(Hash).collect();
        let round = self.blocklace.expected_round_for_parents(&parents)?;

        let block = Block {
            hash: Hash(msg.block_hash_hex),
            parents,
            data: msg.payload,
            validator: msg.sender,
            round,
        };

        self.blocklace.add_block(block)
    }
}

impl Blocklace {
    fn expected_round_for_parents(&self, parents: &[Hash]) -> Result<u64, String> {
        if parents.is_empty() {
            return Ok(0);
        }

        let mut max_parent_round = 0u64;
        for parent in parents {
            let parent_block = self
                .blocks
                .get(parent)
                .ok_or_else(|| format!("missing parent: {}", parent.0))?;
            max_parent_round = max_parent_round.max(parent_block.round);
        }

        Ok(max_parent_round + 1)
    }

    fn has_supermajority(
        &self,
        validators: &HashSet<String>,
        validator_weights: &HashMap<String, u64>,
    ) -> bool {
        let total_weight: u64 = validator_weights.values().copied().sum();
        let threshold: u64 = (total_weight * 2) / 3;
        let approving_weight: u64 = validators
            .iter()
            .map(|validator| validator_weights.get(validator).copied().unwrap_or(0))
            .sum();

        approving_weight > threshold
    }

    pub fn add_block(&mut self, block: Block) -> Result<(), String> {
        if self.blocks.contains_key(&block.hash) {
            return Err(format!("duplicate block hash: {}", block.hash.0));
        }

        if block.parents.iter().any(|parent| parent == &block.hash) {
            return Err(format!("self-referential parent: {}", block.hash.0));
        }

        let expected_round = self.expected_round_for_parents(&block.parents)?;
        if block.round != expected_round {
            return Err(format!(
                "invalid round for {}: expected {}, got {}",
                block.hash.0, expected_round, block.round
            ));
        }

        self.blocks.insert(block.hash.clone(), block);
        Ok(())
    }

    pub fn observes(&self, b: &Hash, b_prime: &Hash) -> bool {
        if b == b_prime {
            return true;
        }

        let mut visited: HashSet<Hash> = HashSet::new();
        let mut queue: VecDeque<Hash> = VecDeque::new();
        queue.push_back(b.clone());

        while let Some(current) = queue.pop_front() {
            if !visited.insert(current.clone()) {
                continue;
            }

            let Some(block) = self.blocks.get(&current) else {
                continue;
            };

            for parent in &block.parents {
                if parent == b_prime {
                    return true;
                }

                if !visited.contains(parent) {
                    queue.push_back(parent.clone());
                }
            }
        }

        false
    }

    pub fn approves(&self, b: &Hash, b_prime: &Hash) -> bool {
        if !self.observes(b, b_prime) {
            return false;
        }

        let Some(target_block) = self.blocks.get(b_prime) else {
            return false;
        };

        let validator = &target_block.validator;

        for candidate in self.blocks.values() {
            if candidate.validator != *validator {
                continue;
            }

            if !self.observes(b, &candidate.hash) {
                continue;
            }

            let candidate_observes_b_prime = self.observes(&candidate.hash, b_prime);
            let b_prime_observes_candidate = self.observes(b_prime, &candidate.hash);

            if !candidate_observes_b_prime && !b_prime_observes_candidate {
                return false;
            }
        }

        true
    }

    pub fn is_cordial(&self, target_block: &Hash, validator_weights: &HashMap<String, u64>) -> bool {
        let mut approving_validators: HashSet<String> = HashSet::new();

        for block in self.blocks.values() {
            if self.approves(&block.hash, target_block) {
                approving_validators.insert(block.validator.clone());
            }
        }

        self.has_supermajority(&approving_validators, validator_weights)
    }

    pub fn ratifies(
        &self,
        observer: &Hash,
        target: &Hash,
        validator_weights: &HashMap<String, u64>,
    ) -> bool {
        let Some(observer_block) = self.blocks.get(observer) else {
            return false;
        };

        let mut approving_validators: HashSet<String> = HashSet::new();

        if self.approves(observer, target) {
            approving_validators.insert(observer_block.validator.clone());
        }

        for observed_hash in self.causal_history(observer) {
            if self.approves(&observed_hash, target) {
                if let Some(observed_block) = self.blocks.get(&observed_hash) {
                    approving_validators.insert(observed_block.validator.clone());
                }
            }
        }

        self.has_supermajority(&approving_validators, validator_weights)
    }

    pub fn super_ratifies(
        &self,
        observer: &Hash,
        target: &Hash,
        validator_weights: &HashMap<String, u64>,
    ) -> bool {
        let Some(observer_block) = self.blocks.get(observer) else {
            return false;
        };

        let mut ratifying_validators: HashSet<String> = HashSet::new();

        if self.ratifies(observer, target, validator_weights) {
            ratifying_validators.insert(observer_block.validator.clone());
        }

        for observed_hash in self.causal_history(observer) {
            if self.ratifies(&observed_hash, target, validator_weights) {
                if let Some(observed_block) = self.blocks.get(&observed_hash) {
                    ratifying_validators.insert(observed_block.validator.clone());
                }
            }
        }

        self.has_supermajority(&ratifying_validators, validator_weights)
    }

    pub fn causal_history(&self, leader: &Hash) -> Vec<Hash> {
        let mut visited: HashSet<Hash> = HashSet::new();
        let mut queue: VecDeque<Hash> = VecDeque::new();

        let Some(leader_block) = self.blocks.get(leader) else {
            return Vec::new();
        };

        for parent in &leader_block.parents {
            queue.push_back(parent.clone());
        }

        while let Some(current) = queue.pop_front() {
            if !visited.insert(current.clone()) {
                continue;
            }

            if let Some(block) = self.blocks.get(&current) {
                for parent in &block.parents {
                    if !visited.contains(parent) {
                        queue.push_back(parent.clone());
                    }
                }
            }
        }

        visited.into_iter().collect()
    }

    pub fn order_dag(&self, leader: &Hash) -> Result<Vec<Hash>, String> {
        if !self.blocks.contains_key(leader) {
            return Err(format!("leader block not found: {}", leader.0));
        }

        let mut ordered = self.causal_history(leader);

        ordered.sort_by(|x, y| {
            if self.observes(x, y) && !self.observes(y, x) {
                std::cmp::Ordering::Greater
            } else if self.observes(y, x) && !self.observes(x, y) {
                std::cmp::Ordering::Less
            } else {
                x.0.cmp(&y.0)
            }
        });

        ordered.push(leader.clone());
        Ok(ordered)
    }
}

pub trait RSpaceStorage {
    fn save(&mut self, block: &Block) -> Result<(), String>;
    fn retrieve(&self, hash: &Hash) -> Result<Option<Block>, String>;
}

#[derive(Default)]
pub struct MockRSpace {
    entries: HashMap<Hash, Block>,
}

impl MockRSpace {
    pub fn new() -> Self {
        Self::default()
    }
}

impl RSpaceStorage for MockRSpace {
    fn save(&mut self, block: &Block) -> Result<(), String> {
        self.entries.insert(block.hash.clone(), block.clone());
        Ok(())
    }

    fn retrieve(&self, hash: &Hash) -> Result<Option<Block>, String> {
        Ok(self.entries.get(hash).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Hash, MockRSpace, RSpaceStorage};

    #[test]
    fn test_block_instantiation_with_multiple_parents() {
        let p1 = Hash("parent-1".to_string());
        let p2 = Hash("parent-2".to_string());
        let p3 = Hash("parent-3".to_string());

        let block = Block {
            hash: Hash("block-1".to_string()),
            parents: vec![p1.clone(), p2.clone(), p3.clone()],
            data: "payload".to_string(),
            validator: "V1".to_string(),
            round: 42,
        };

        assert_eq!(block.parents.len(), 3);
        assert_eq!(block.parents[0], p1);
        assert_eq!(block.parents[1], p2);
        assert_eq!(block.parents[2], p3);
    }

    #[test]
    fn test_mock_rspace_save_and_retrieve() {
        let mut storage = MockRSpace::new();
        let block = Block {
            hash: Hash("block-2".to_string()),
            parents: vec![
                Hash("parent-a".to_string()),
                Hash("parent-b".to_string()),
                Hash("parent-c".to_string()),
            ],
            data: "multi-parent data".to_string(),
            validator: "V2".to_string(),
            round: 42,
        };

        storage.save(&block).expect("save should succeed");
        let retrieved = storage
            .retrieve(&block.hash)
            .expect("retrieve should succeed");

        assert_eq!(retrieved, Some(block));
    }
}
