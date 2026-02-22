use crate::types::{Vector2, Vector3};


pub const DIRECTION_COUNT: usize = 6;
pub const DIRECTION_POSITIVE_X: usize = 0;
pub const DIRECTION_NEGATIVE_X: usize = 1;
pub const DIRECTION_POSITIVE_Y: usize = 2;
pub const DIRECTION_NEGATIVE_Y: usize = 3;
pub const DIRECTION_POSITIVE_Z: usize = 4;
pub const DIRECTION_NEGATIVE_Z: usize = 5;

pub const CHUNK_SIZE: usize = 16;

pub fn world_block_to_region(block_pos: Vector3) -> Vector2 {
    (
        // simply floor divide by 512
        block_pos.0 >> 9,
        block_pos.2 >> 9,
    )
}

pub fn world_block_to_world_chunk(block_pos: Vector3) -> Vector2 {
    (
        // simply floor divide by 32 (32 chunks to a region)
        block_pos.0 >> 4,
        block_pos.2 >> 4,
    )
}

pub fn world_chunk_to_region(chunk_pos: Vector2) -> Vector2 {
    (
        chunk_pos.0 >> 5,
        chunk_pos.1 >> 5,
    )
}

pub fn world_chunk_to_region_chunk(chunk_pos: Vector2) -> Vector2 {
    (
        chunk_pos.0 & 31,
        chunk_pos.1 & 31,
    )
}


pub fn world_block_to_section(block_pos: Vector3) -> Vector3 {
    // There are 16 blocks to a section, but the y axis is a little different.
    // Y = -64 is in section -4, so we need to add 64 to the y coordinate before floor dividing by 16, then subtract 4 from the result.
    (
        block_pos.0 >> 4,
        ((block_pos.1 + 64) >> 4) - 4,
        block_pos.2 >> 4,
    )
}

pub fn world_section_to_world_chunk(section_pos: Vector3) -> Vector2 {
    // Just take the x/z coordinates
    (
        section_pos.0,
        section_pos.2,
    )
}