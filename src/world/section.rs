use crate::{
    types::Vector3, utils::CHUNK_SIZE, world::{block_state::BlockState, tags::NbtTag}
};

const Y_LEVEL_KEY: &str = "Y";
const BLOCK_STATES_KEY: &str = "block_states";
const PALETTE_KEY: &str = "palette";
const DATA_KEY: &str = "data";

#[derive(Clone)]
pub struct Section {
    pub is_uniform: bool,
    pub palette: Vec<BlockState>,
    pub block_data: Vec<usize>,
}

impl Section {
    pub fn new_with_section_y(section_tag: &NbtTag) -> Option<(Self, i32)> {
        let section_map = match section_tag {
            NbtTag::Compound(m) => m,
            _ => panic!("Section tag was not a compound!"),
        };

        let y_level_index: i8 = match section_map
            .get(Y_LEVEL_KEY)
            .expect("Expected y level key to be present in section!")
        {
            NbtTag::Byte(x) => *x,
            _ => {
                panic!("Y Level tag was not a byte!");
            }
        };

        if y_level_index < -4 {
            return None;
        }

        let block_states = match section_map
            .get(BLOCK_STATES_KEY)
            .expect("Expected block_states to be present in section!")
        {
            NbtTag::Compound(x) => x,
            _ => {
                panic!("Block states tag was not a compound!");
            }
        };

        let palette: Vec<BlockState> = match block_states
            .get(PALETTE_KEY)
            .expect("Expected palette to be in section")
        {
            NbtTag::List(x) => x,
            _ => {
                panic!("Palette tag was not a list!");
            }
        }
        .iter()
        .map(|block_tag| BlockState::from_tag(block_tag).expect("Failed to parse block_state!"))
        .collect();

        if palette.len() == 1 {
            return Some((
                Self {
                    is_uniform: true,
                    palette,
                    block_data: vec![],
                },
                y_level_index as i32,
            ));
        }

        let compressed_data = match block_states
            .get(DATA_KEY)
            .expect("Expected data for block states that are non-uniform")
        {
            NbtTag::LongArray(x) => x,
            _ => panic!("Data in block_states is not a long array!"),
        };

        let uncompressed_block_data =
            Self::change_array_element_size(compressed_data, palette.len());

        Some((
            Self {
                palette,
                is_uniform: false,
                block_data: uncompressed_block_data,
            },
            y_level_index as i32,
        ))
    }

    fn change_array_element_size(block_states: &Vec<i64>, palette_size: usize) -> Vec<usize> {
        let bits_per_block = palette_size.next_power_of_two().trailing_zeros().max(4) as i32;

        let mut result: Vec<usize> = vec![0; CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE];
        let bit_mask: i64 = (1 << bits_per_block) - 1;

        let mut long_index = 0;
        let mut bit_offset = 0;

        for y in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    // Check if there's enough space in the current long
                    if bit_offset + bits_per_block > 64 {
                        // Not enough space, move to the next long
                        bit_offset = 0;
                        long_index += 1;
                    }

                    let v = ((block_states[long_index] >> bit_offset) & bit_mask) as usize;

                    result[z * CHUNK_SIZE * CHUNK_SIZE + y * CHUNK_SIZE + x] = v;

                    bit_offset += bits_per_block;
                }
            }
        }

        result
    }

    pub fn get_block(&self, pos: Vector3) -> &BlockState {
        if self.is_uniform {
            return &self.palette[0];
        }

        if (pos.0 < 0 || pos.0 >= CHUNK_SIZE as i32 || pos.1 < 0 || pos.1 >= CHUNK_SIZE as i32 || pos.2 < 0 || pos.2 >= CHUNK_SIZE as i32) {
            panic!("Block position {:?} is out of bounds in section!", pos);
        }

        let (x, y, z) = pos;
        let index = (z as usize) * CHUNK_SIZE * CHUNK_SIZE + (y as usize) * CHUNK_SIZE + (x as usize);
        &self.palette[self.block_data[index]]
    }
}
