//! Golden tests for piston movement rules.
//!
//! Each case states the vanilla 26.3 rule it encodes, with the vanilla
//! method it comes from. Block ids and state ids come from `pumpkin_data`.

use pumpkin_data::{Block, BlockDirection, BlockState};
use pumpkin_util::math::position::BlockPos;

use super::{
    MAX_MOVABLE_BLOCKS, PistonHandler,
    piston::{PistonBlock, PistonProps},
    test_world::TestWorld,
};

// Piston at the origin facing east. Extending pushes the line starting at x = 1.
fn origin() -> BlockPos {
    BlockPos::new(0, 0, 0)
}

fn east_row(world: &mut TestWorld, block: &'static Block, from_x: i32, count: i32) {
    for x in from_x..from_x + count {
        world.set_block(BlockPos::new(x, 0, 0), block);
    }
}

fn is_movable(block: &Block) -> bool {
    PistonBlock::is_movable(
        block,
        block.default_state,
        BlockDirection::North,
        false,
        BlockDirection::North,
    )
}

fn piston_state(extended: bool) -> &'static BlockState {
    let mut props = PistonProps::default(&Block::PISTON);
    props.extended = extended;
    BlockState::from_id(props.to_state_id(&Block::PISTON))
}

// Vanilla: PistonBaseBlock.isPushable returns true for air.
#[test]
fn golden_air_is_movable() {
    assert!(PistonBlock::is_movable(
        &Block::AIR,
        Block::AIR.default_state,
        BlockDirection::North,
        false,
        BlockDirection::North,
    ));
}

// Vanilla: PistonBaseBlock.isPushable allows a plain full block such as stone.
#[test]
fn golden_stone_is_movable() {
    assert!(is_movable(&Block::STONE));
}

// Vanilla: PistonBaseBlock.isPushable hard-codes obsidian as immovable.
#[test]
fn golden_obsidian_is_immovable() {
    assert!(!is_movable(&Block::OBSIDIAN));
}

// Vanilla: PistonBaseBlock.isPushable hard-codes crying obsidian as immovable.
#[test]
fn golden_crying_obsidian_is_immovable() {
    assert!(!is_movable(&Block::CRYING_OBSIDIAN));
}

// Vanilla: PistonBaseBlock.isPushable hard-codes respawn anchor as immovable.
#[test]
fn golden_respawn_anchor_is_immovable() {
    assert!(!is_movable(&Block::RESPAWN_ANCHOR));
}

// Vanilla: PistonBaseBlock.isPushable hard-codes reinforced deepslate as immovable.
#[test]
fn golden_reinforced_deepslate_is_immovable() {
    assert!(!is_movable(&Block::REINFORCED_DEEPSLATE));
}

// Vanilla: bedrock has destroy speed -1, which PistonBaseBlock.isPushable rejects.
#[test]
fn golden_bedrock_is_immovable() {
    assert!(!is_movable(&Block::BEDROCK));
}

// Vanilla: barrier uses PushReaction.BLOCK, so it is immovable.
#[test]
fn golden_barrier_is_immovable() {
    assert!(!is_movable(&Block::BARRIER));
}

// Vanilla: PistonBaseBlock.isPushable rejects blocks with a block entity.
#[test]
fn golden_chest_with_block_entity_is_immovable() {
    assert!(!is_movable(&Block::CHEST));
}

// Vanilla: PistonBaseBlock.isPushable rejects an extended piston base.
#[test]
fn golden_extended_piston_is_immovable() {
    let state = piston_state(true);
    assert!(!PistonBlock::is_movable(
        &Block::PISTON,
        state,
        BlockDirection::North,
        false,
        BlockDirection::North,
    ));
}

// Vanilla: a retracted piston base can be pushed by another piston.
#[test]
fn golden_retracted_piston_is_movable() {
    let state = piston_state(false);
    assert!(PistonBlock::is_movable(
        &Block::PISTON,
        state,
        BlockDirection::North,
        false,
        BlockDirection::North,
    ));
}

// Vanilla: slime block and honey block are the only sticky blocks.
#[test]
fn golden_only_slime_and_honey_are_sticky() {
    assert!(PistonHandler::<TestWorld>::is_block_sticky(
        &Block::SLIME_BLOCK
    ));
    assert!(PistonHandler::<TestWorld>::is_block_sticky(
        &Block::HONEY_BLOCK
    ));
    assert!(!PistonHandler::<TestWorld>::is_block_sticky(&Block::STONE));
}

// Vanilla: honey and slime do not stick to each other, in either order.
#[test]
fn golden_honey_and_slime_do_not_stick() {
    assert!(!PistonHandler::<TestWorld>::is_adjacent_block_stuck(
        &Block::HONEY_BLOCK,
        &Block::SLIME_BLOCK,
    ));
    assert!(!PistonHandler::<TestWorld>::is_adjacent_block_stuck(
        &Block::SLIME_BLOCK,
        &Block::HONEY_BLOCK,
    ));
}

// Vanilla: slime or honey sticks to any other pushable block.
#[test]
fn golden_sticky_block_sticks_to_stone() {
    assert!(PistonHandler::<TestWorld>::is_adjacent_block_stuck(
        &Block::SLIME_BLOCK,
        &Block::STONE,
    ));
    assert!(PistonHandler::<TestWorld>::is_adjacent_block_stuck(
        &Block::HONEY_BLOCK,
        &Block::STONE,
    ));
    assert!(PistonHandler::<TestWorld>::is_adjacent_block_stuck(
        &Block::STONE,
        &Block::SLIME_BLOCK,
    ));
}

// Vanilla: two plain blocks never stick together.
#[test]
fn golden_plain_blocks_do_not_stick() {
    assert!(!PistonHandler::<TestWorld>::is_adjacent_block_stuck(
        &Block::STONE,
        &Block::STONE,
    ));
}

// Vanilla: PistonStructureResolver limits a push to 12 blocks (MAX_PUSH_DEPTH).
#[test]
fn golden_push_limit_is_twelve_blocks() {
    assert_eq!(MAX_MOVABLE_BLOCKS, 12);
}

// Vanilla: PistonStructureResolver pushes a line of up to MAX_PUSH_DEPTH (12) blocks.
#[test]
fn golden_push_twelve_blocks_succeeds() {
    let mut world = TestWorld::new();
    east_row(&mut world, &Block::STONE, 1, 12);
    let mut handler = PistonHandler::new(&world, origin(), BlockDirection::East, true);
    assert!(handler.calculate_push());
    assert_eq!(handler.moved_blocks.len(), 12);
}

// Vanilla: PistonStructureResolver refuses a line of 13 blocks, so nothing moves.
#[test]
fn golden_push_thirteen_blocks_fails() {
    let mut world = TestWorld::new();
    east_row(&mut world, &Block::STONE, 1, 13);
    let mut handler = PistonHandler::new(&world, origin(), BlockDirection::East, true);
    assert!(!handler.calculate_push());
}

// Vanilla: a sticky piston retracting pulls the block touching its head's slot.
#[test]
fn golden_sticky_piston_pulls_one_block() {
    let mut world = TestWorld::new();
    world.set_block(BlockPos::new(1, 0, 0), &Block::PISTON_HEAD);
    world.set_block(BlockPos::new(2, 0, 0), &Block::SLIME_BLOCK);
    let mut handler = PistonHandler::new(&world, origin(), BlockDirection::East, false);
    assert!(handler.calculate_push());
    assert_eq!(handler.moved_blocks, vec![BlockPos::new(2, 0, 0)]);
}

// Vanilla: PistonStructureResolver.addBlockLine drags blocks stuck to a slime block
// on the sides perpendicular to the motion.
#[test]
fn golden_slime_block_drags_attached_block() {
    let mut world = TestWorld::new();
    world.set_block(BlockPos::new(1, 0, 0), &Block::SLIME_BLOCK);
    world.set_block(BlockPos::new(1, 1, 0), &Block::STONE);
    let mut handler = PistonHandler::new(&world, origin(), BlockDirection::East, true);
    assert!(handler.calculate_push());
    assert_eq!(handler.moved_blocks.len(), 2);
    assert!(handler.moved_blocks.contains(&BlockPos::new(1, 1, 0)));
}

// Vanilla: isAdjacentBlockStuck returns false for honey next to slime, so the slime stays.
#[test]
fn golden_honey_block_does_not_drag_adjacent_slime() {
    let mut world = TestWorld::new();
    world.set_block(BlockPos::new(1, 0, 0), &Block::HONEY_BLOCK);
    world.set_block(BlockPos::new(1, 1, 0), &Block::SLIME_BLOCK);
    let mut handler = PistonHandler::new(&world, origin(), BlockDirection::East, true);
    assert!(handler.calculate_push());
    assert_eq!(handler.moved_blocks, vec![BlockPos::new(1, 0, 0)]);
}
