//! Golden tests for piston movement rules.
//!
//! Each case states the vanilla 26.3 rule it encodes, with the vanilla
//! method it comes from. Block ids and state ids come from `pumpkin_data`.

use pumpkin_data::{Block, BlockDirection, BlockState};

use super::{
    MAX_MOVABLE_BLOCKS, PistonHandler,
    piston::{PistonBlock, PistonProps},
};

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
    assert!(PistonHandler::is_block_sticky(&Block::SLIME_BLOCK));
    assert!(PistonHandler::is_block_sticky(&Block::HONEY_BLOCK));
    assert!(!PistonHandler::is_block_sticky(&Block::STONE));
}

// Vanilla: honey and slime do not stick to each other, in either order.
#[test]
fn golden_honey_and_slime_do_not_stick() {
    assert!(!PistonHandler::is_adjacent_block_stuck(
        &Block::HONEY_BLOCK,
        &Block::SLIME_BLOCK,
    ));
    assert!(!PistonHandler::is_adjacent_block_stuck(
        &Block::SLIME_BLOCK,
        &Block::HONEY_BLOCK,
    ));
}

// Vanilla: slime or honey sticks to any other pushable block.
#[test]
fn golden_sticky_block_sticks_to_stone() {
    assert!(PistonHandler::is_adjacent_block_stuck(
        &Block::SLIME_BLOCK,
        &Block::STONE,
    ));
    assert!(PistonHandler::is_adjacent_block_stuck(
        &Block::HONEY_BLOCK,
        &Block::STONE,
    ));
    assert!(PistonHandler::is_adjacent_block_stuck(
        &Block::STONE,
        &Block::SLIME_BLOCK,
    ));
}

// Vanilla: two plain blocks never stick together.
#[test]
fn golden_plain_blocks_do_not_stick() {
    assert!(!PistonHandler::is_adjacent_block_stuck(
        &Block::STONE,
        &Block::STONE,
    ));
}

// Vanilla: PistonStructureResolver limits a push to 12 blocks (MAX_PUSH_DEPTH).
#[test]
fn golden_push_limit_is_twelve_blocks() {
    assert_eq!(MAX_MOVABLE_BLOCKS, 12);
}
