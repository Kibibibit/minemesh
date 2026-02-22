use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::{
    meshers::mesher::{Mesher, MesherSettings},
    types::Vector3,
    utils::CHUNK_SIZE,
    world::block_state::BlockState,
};

pub struct GreedyMesher {
    min_y: i32,
    processed_voxels: HashSet<Vector3>,
    settings: MesherSettings,
    block_state_cache: HashMap<String, Value>,
}

impl Mesher for GreedyMesher {
    fn mesh(&mut self, world: crate::world::World, output_path: String) {
        self.min_y = world.min_block.1;
        println!("Meshing world with GreedyMesher...");

        let mut mesh = crate::meshers::common::MeshData::new();

        for (section_pos, section) in world.sections.iter() {
            self.mesh_section(section, *section_pos, &mut mesh);
        }

        mesh.write_to_file(&output_path);
    }

    fn new(settings: &MesherSettings) -> Self {
        Self {
            min_y: 0,
            processed_voxels: HashSet::new(),
            settings: settings.clone(),
            block_state_cache: HashMap::new(),
        }
    }
}

impl GreedyMesher {
    pub fn mesh_section(
        &mut self,
        section: &crate::world::section::Section,
        section_pos: crate::types::Vector3,
        mesh_data: &mut crate::meshers::common::MeshData,
    ) {

        self.processed_voxels.clear();

        println!("Meshing section at position: {:?}", section_pos);
        // Greedy things to consider:
        // Can only merge faces that are the same type and same orientation. We can use the block hash for this, as that includes properties.
        // We need to account for transparent materials
        // Blocks that do not use a cube mesh will need to be meshed separately (e.g. stairs, slabs, etc.)

        for x in 0..CHUNK_SIZE as i32 {
            for y in 0..CHUNK_SIZE as i32 {
                for z in 0..CHUNK_SIZE as i32 {
                    self.mesh_block((x, y, z), section, section_pos, mesh_data);
                }
            }
        }
    }

    fn mesh_block(
        &mut self,
        block_pos: crate::types::Vector3,
        section: &crate::world::section::Section,
        section_pos: crate::types::Vector3,
        mesh_data: &mut crate::meshers::common::MeshData,
    ) {
        if self.processed_voxels.contains(&block_pos) {
            return;
        }
        self.processed_voxels.insert(block_pos);

        let block_state = section.get_block(block_pos);
        self.load_block_state_file(&block_state);
    }

    fn load_block_state_file(&mut self, block_state: &BlockState) {

        let block_state_key = block_state.name.split(":").nth(1).unwrap().to_string();

        if self.block_state_cache.contains_key(&block_state_key) {
            return;
        }

        let block_state_path = format!("textures/assets/minecraft/blockstates/{}.json", block_state_key);

        // Load the block state file and parse it to get the model and texture information
        let raw_string = std::fs::read_to_string(block_state_path).expect("Failed to read block state file!");
        let block_state_json: Value = serde_json::from_str(raw_string.as_str()).expect("Failed to parse block state JSON!");

        println!("Block state JSON: {} {:#?}", block_state_key, block_state_json);

        self.block_state_cache.insert(block_state_key, block_state_json);

    }
}
