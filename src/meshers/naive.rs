use std::hash::Hash;
use std::collections::hash_map::DefaultHasher;
use std::hash::Hasher;

use crate::{
    meshers::{common::{DIRECTION_NORMALS, DIRECTION_NORMALS_F, MeshData, MeshSurface}, mesher::{Mesher, MesherSettings}},
    types::{Vector3, Vector3f},
    utils::{CHUNK_SIZE, DIRECTION_COUNT, DIRECTION_NEGATIVE_X, DIRECTION_NEGATIVE_Y, DIRECTION_NEGATIVE_Z, DIRECTION_POSITIVE_X, DIRECTION_POSITIVE_Y, DIRECTION_POSITIVE_Z},
    world::{World, section::Section},
};


// Naive mesher algorithm that creates 2 tris per face of every block,
// with only some interior culling

pub struct NaiveMesher {
    min_y: i32,
    settings: MesherSettings,
}

const IGNORED_BLOCK_NAMES: [&str; 1] = ["minecraft:air"];

impl Mesher for NaiveMesher {
    fn mesh(&mut self, world: World, output_path: String) {
        self.min_y = world.min_block.1;
        println!("Meshing world with NaiveMesher...");

        let mut mesh = MeshData::new();

        for (section_pos, section) in world.sections.iter() {
            self.mesh_section(section, *section_pos, &mut mesh);
        }

        mesh.write_to_file(&output_path);
    }

    fn new(settings: &MesherSettings) -> Self {
        Self { min_y: 0, settings: settings.clone() }
    }
}

impl NaiveMesher {
    

    fn mesh_section(&self, section: &Section, section_pos: Vector3, mesh_data: &mut MeshData) {
        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for z in 0..CHUNK_SIZE {
                    self.mesh_block(
                        (x as i32, y as i32, z as i32),
                        section,
                        section_pos,
                        mesh_data,
                    );
                }
            }
        }
    }

    fn mesh_block(
        &self,
        block_pos: Vector3,
        section: &Section,
        section_pos: Vector3,
        mesh_data: &mut MeshData,
    ) {
        let block_state = section.get_block(block_pos);

        let mut hasher = DefaultHasher::new();
        block_state.hash(&mut hasher);
        let block_hash = hasher.finish();

        if IGNORED_BLOCK_NAMES.contains(&block_state.name.as_str()) {
            return;
        }

        for face in 0..DIRECTION_COUNT {
            self.mesh_face(block_hash, block_pos, face, section, section_pos, mesh_data);
        }
    }

    fn mesh_face(
        &self,
        block_hash: u64,
        block_pos: Vector3,
        face: usize,
        section: &Section,
        section_pos: Vector3,
        mesh_data: &mut MeshData,
    ) {

        let neighbour_block_pos = (
            block_pos.0 + DIRECTION_NORMALS[face].0,
            block_pos.1 + DIRECTION_NORMALS[face].1,
            block_pos.2 + DIRECTION_NORMALS[face].2,
        );

        if neighbour_block_pos.0 >= 0
            && neighbour_block_pos.0 < CHUNK_SIZE as i32
            && neighbour_block_pos.1 >= 0
            && neighbour_block_pos.1 < CHUNK_SIZE as i32
            && neighbour_block_pos.2 >= 0
            && neighbour_block_pos.2 < CHUNK_SIZE as i32
        {
            let neighbour_block_state = section.get_block(neighbour_block_pos);

            if !IGNORED_BLOCK_NAMES.contains(&neighbour_block_state.name.as_str()) {
                return;
            }   
        }

        let surface = mesh_data.surfaces.entry(block_hash).or_insert(MeshSurface::new());

        let current_index = surface.vertices.len() as u32;

        let (mut world_x, mut world_y, mut world_z) = (
            (section_pos.0 * CHUNK_SIZE as i32 + block_pos.0) as f32,
            (section_pos.1 * CHUNK_SIZE as i32 + block_pos.1) as f32,
            (section_pos.2 * CHUNK_SIZE as i32 + block_pos.2) as f32,
        );

        if self.settings.move_to_origin {
            world_y -= self.min_y as f32;
        }

        let scale = self.settings.scale;
        world_x *= scale;
        world_y *= scale;
        world_z *= scale;

        let (v0, v1, v2, v3):
        (Vector3f, Vector3f, Vector3f, Vector3f)
         = match face {
            DIRECTION_POSITIVE_X => (
                (world_x+scale, world_y, world_z),
                (world_x+scale, world_y, world_z + scale),
                (world_x+scale, world_y + scale, world_z + scale),
                (world_x+scale, world_y + scale, world_z),
            ),
            DIRECTION_NEGATIVE_X => (
                (world_x, world_y + scale, world_z),
                (world_x, world_y + scale, world_z + scale),
                (world_x, world_y, world_z + scale),
                (world_x, world_y, world_z),
            ),
            DIRECTION_POSITIVE_Y => (
                (world_x, world_y + scale, world_z),
                (world_x + scale, world_y + scale, world_z),
                (world_x + scale, world_y + scale, world_z + scale),
                (world_x, world_y + scale, world_z + scale),
            ),
            DIRECTION_NEGATIVE_Y => (
                (world_x + scale, world_y, world_z),
                (world_x, world_y, world_z),
                (world_x, world_y, world_z + scale),
                (world_x + scale, world_y, world_z + scale),
            ),
            DIRECTION_POSITIVE_Z => (
                (world_x, world_y + scale, world_z + scale),
                (world_x + scale, world_y + scale, world_z + scale),
                (world_x + scale, world_y, world_z + scale),
                (world_x, world_y, world_z + scale),
            ),
            DIRECTION_NEGATIVE_Z => (
                (world_x, world_y, world_z),
                (world_x + scale, world_y, world_z),
                (world_x + scale, world_y + scale, world_z),
                (world_x, world_y + scale, world_z),
            ),
            _ => panic!("Invalid face index!"),
        };

        let normal = DIRECTION_NORMALS_F[face];

        surface.vertices.push(v0);
        surface.vertices.push(v1);
        surface.vertices.push(v2);
        surface.vertices.push(v3);

        surface.uvs.push((0.0, 0.0));
        surface.uvs.push((1.0, 0.0));
        surface.uvs.push((1.0, 1.0));
        surface.uvs.push((0.0, 1.0));


        surface.normals.push(normal);
        surface.normals.push(normal);
        surface.normals.push(normal);
        surface.normals.push(normal);

        surface.indices.push(current_index);
        surface.indices.push(current_index + 1);
        surface.indices.push(current_index + 3);
        surface.indices.push(current_index + 1);
        surface.indices.push(current_index + 2);
        surface.indices.push(current_index + 3);
    }
}
