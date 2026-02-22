use std::collections::BTreeMap;

use crate::{types::{Vector2, Vector3}, utils::{world_block_to_section, world_chunk_to_region, world_chunk_to_region_chunk, world_section_to_world_chunk}, world::{anvil::AnvilFile, chunk::Chunk, section::Section}};

pub mod anvil;
pub mod chunk;
pub mod tags;
pub mod section;
pub mod block_state;

pub struct World {
    world_path: String,
    pub min_block: Vector3,
    max_block: Vector3,
    loaded_regions: BTreeMap<Vector2, AnvilFile>,
    loaded_chunks: BTreeMap<Vector2, Chunk>,
    pub sections: BTreeMap<Vector3, Section>,
}

impl World {
    pub fn new(
        world_path: String,
        min_block: Vector3,
        max_block: Vector3,
    ) -> Self {
        Self {
            world_path,
            min_block,
            max_block,
            sections: BTreeMap::new(),
            loaded_regions: BTreeMap::new(),
            loaded_chunks: BTreeMap::new(),
        }
    }

    pub fn load(&mut self) {
        let required_sections = self.get_required_sections();

        println!("Required sections: {:?}", required_sections);

        for required_section in required_sections {
            self.load_section(required_section);
        }

    }


    fn load_section(&mut self, section_pos: Vector3) {

        let world_chunk_pos = world_section_to_world_chunk(section_pos);

        if !self.loaded_chunks.contains_key(&world_chunk_pos) {
            self.load_chunk(world_chunk_pos);
        }

        let chunk = self.loaded_chunks.get(&world_chunk_pos).unwrap();

        let section = chunk.get_section(section_pos.1).expect("Section is missing in chunk data!");

        self.sections.insert(section_pos, section.clone());

        
    }

    fn load_chunk(&mut self, world_chunk_pos: Vector2) {
        let region_pos = world_chunk_to_region(world_chunk_pos);

        if !self.loaded_regions.contains_key(&region_pos) {
            println!("Loading region r.{}.{}.mca", region_pos.0, region_pos.1);
            let mut anvil_file = AnvilFile::new(self.world_path.clone(), region_pos);
            anvil_file.load();
            self.loaded_regions.insert(region_pos, anvil_file);
        }

        let region_chunk_pos = world_chunk_to_region_chunk(world_chunk_pos);

        println!("World chunk position: {:?}, region chunk position: {:?}, region position: {:?}", world_chunk_pos, region_chunk_pos, region_pos);

        let anvil_file = self.loaded_regions.get_mut(&region_pos).unwrap();
        let chunk = anvil_file.load_chunk(region_chunk_pos).unwrap();
        self.loaded_chunks.insert(world_chunk_pos, chunk);


    }


    pub fn get_required_sections(&self) -> Vec<Vector3> {
        let mut required_sections = vec![];

        
        let min_section = world_block_to_section(self.min_block);
        let max_section = world_block_to_section(self.max_block);

        for x in min_section.0..=max_section.0 {
            for y in min_section.1..=max_section.1 {
                for z in min_section.2..=max_section.2 {
                    required_sections.push((x, y, z));
                }
            }
        }

        required_sections
    }






}
