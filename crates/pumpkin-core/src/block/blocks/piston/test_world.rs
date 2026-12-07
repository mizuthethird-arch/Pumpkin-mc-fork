//! In-memory block accessor for piston tests. Unset positions read as air.

use pumpkin_data::{Block, BlockState, BlockStateId};
use pumpkin_util::math::position::BlockPos;
use pumpkin_world::world::BlockAccessor;
use rustc_hash::FxHashMap;

#[derive(Default)]
pub struct TestWorld {
    blocks: FxHashMap<BlockPos, BlockStateId>,
}

impl TestWorld {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_block(&mut self, pos: BlockPos, block: &'static Block) {
        self.blocks.insert(pos, block.default_state.id);
    }

    pub fn set_state(&mut self, pos: BlockPos, state_id: BlockStateId) {
        self.blocks.insert(pos, state_id);
    }
}

impl BlockAccessor for TestWorld {
    fn get_block(&self, position: &BlockPos) -> &'static Block {
        Block::from_state_id(self.get_block_state_id(position))
    }

    fn get_block_state(&self, position: &BlockPos) -> &'static BlockState {
        BlockState::from_id(self.get_block_state_id(position))
    }

    fn get_block_state_id(&self, position: &BlockPos) -> BlockStateId {
        self.blocks
            .get(position)
            .copied()
            .unwrap_or(Block::AIR.default_state.id)
    }

    fn get_block_and_state(&self, position: &BlockPos) -> (&'static Block, &'static BlockState) {
        BlockState::from_id_with_block(self.get_block_state_id(position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_position_reads_as_air() {
        let world = TestWorld::new();
        assert_eq!(world.get_block(&BlockPos::ZERO), &Block::AIR);
    }

    #[test]
    fn set_block_reads_back_the_same_block_and_state() {
        let mut world = TestWorld::new();
        let pos = BlockPos::new(3, 4, 5);
        world.set_block(pos, &Block::STONE);

        assert_eq!(world.get_block(&pos), &Block::STONE);
        assert_eq!(
            world.get_block_state_id(&pos),
            Block::STONE.default_state.id
        );
        let (block, state) = world.get_block_and_state(&pos);
        assert_eq!(block, &Block::STONE);
        assert_eq!(state.id, Block::STONE.default_state.id);
    }

    #[test]
    fn set_block_overwrites_previous_block() {
        let mut world = TestWorld::new();
        let pos = BlockPos::ZERO;
        world.set_block(pos, &Block::STONE);
        world.set_block(pos, &Block::SLIME_BLOCK);
        assert_eq!(world.get_block(&pos), &Block::SLIME_BLOCK);
    }
}
