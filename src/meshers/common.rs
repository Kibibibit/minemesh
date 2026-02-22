use std::{
    collections::BTreeMap,
    io::{BufWriter, Write},
};

use crate::{
    types::{Vector2f, Vector3, Vector3f},
    utils::DIRECTION_COUNT, world::block_state::BlockState,
};

pub const DIRECTION_NORMALS: [Vector3; DIRECTION_COUNT] = [
    (1, 0, 0),  // positive x
    (-1, 0, 0), // negative x
    (0, 1, 0),  // positive y
    (0, -1, 0), // negative y
    (0, 0, 1),  // positive z
    (0, 0, -1), // negative z
];

pub const DIRECTION_NORMALS_F: [Vector3f; DIRECTION_COUNT] = [
    (1.0, 0.0, 0.0),  // positive x
    (-1.0, 0.0, 0.0), // negative x
    (0.0, 1.0, 0.0),  // positive y
    (0.0, -1.0, 0.0), // negative y
    (0.0, 0.0, 1.0),  // positive z
    (0.0, 0.0, -1.0), // negative z
];

pub struct MeshData {
    pub surfaces: BTreeMap<u64, MeshSurface>,
}

pub struct MeshSurface {
    pub vertices: Vec<Vector3f>,
    pub normals: Vec<Vector3f>,
    pub indices: Vec<u32>,
    pub uvs: Vec<Vector2f>,
}

impl MeshData {
    pub fn new() -> Self {
        Self {
            surfaces: BTreeMap::new(),
        }
    }

    pub fn add_surface(&mut self, block_hash: u64, surface: MeshSurface) {
        self.surfaces.insert(block_hash, surface);
    }

    pub fn write_to_file(&self, path: &str) {
        let obj_file_name = path.split(".").nth(0).unwrap_or(path);
        let obj_path = format!("{}.obj", obj_file_name);
        let mtl_path = format!("{}.mtl", obj_file_name);

        let mut obj_file =
            BufWriter::new(std::fs::File::create(&obj_path).expect("Failed to create obj file!"));

        let mut mtl_file =
            BufWriter::new(std::fs::File::create(&mtl_path).expect("Failed to create mtl file!"));

        writeln!(obj_file, "mtllib {}", mtl_path).expect("Failed to write mtllib to obj file!");

        let mut previous_vertex_count = 0;
        for surface_idx in 0..self.surfaces.len() {
            let surface_name = self.surfaces.keys().nth(surface_idx).unwrap();
            let surface = self.surfaces.get(surface_name).unwrap();

            let surface_parsed_name = format!("block_{}", surface_name);

            writeln!(obj_file, "# Surface: {}", surface_name)
                .expect("Failed to write surface comment!");

            // Add a setting for seperate objects per block type? Or chunks or something

            writeln!(obj_file, "usemtl {}", surface_parsed_name)
                .expect("Failed to write material!");
            for vertex in &surface.vertices {
                writeln!(obj_file, "v {} {} {}", vertex.0, vertex.1, vertex.2)
                    .expect("Failed to write vertex to mesh file!");
            }

            for uv in &surface.uvs {
                writeln!(obj_file, "vt {} {}", uv.0, uv.1)
                    .expect("Failed to write UV to mesh file!");
            }

            for normal in &surface.normals {
                writeln!(obj_file, "vn {} {} {}", normal.0, normal.1, normal.2)
                    .expect("Failed to write normal to mesh file!");
            }

            for indices in surface.indices.chunks(3) {
                let ix = indices[0] + 1 + previous_vertex_count;
                let iy = indices[1] + 1 + previous_vertex_count;
                let iz = indices[2] + 1 + previous_vertex_count;

                writeln!(
                    obj_file,
                    "f {}/{}/{} {}/{}/{} {}/{}/{}",
                    ix, ix, ix, iy, iy, iy, iz, iz, iz
                )
                .expect("Failed to write face to mesh file!");
            }

            previous_vertex_count += surface.vertices.len() as u32;

            let texture_path = format!(
                "textures/assets/minecraft/textures/block/{}.png",
                surface_parsed_name
            );

            if !std::path::Path::new(&texture_path).exists() {
                println!(
                    "Warning: Texture file {} does not exist! The material will be created without a texture reference.",
                    texture_path
                );
            }

            writeln!(mtl_file, "# Material for surface: {}", surface_name)
                .expect("Failed to write material comment!");
            writeln!(mtl_file, "newmtl {}", surface_parsed_name)
                .expect("Failed to write newmtl to mtl file!");

            writeln!(mtl_file, "map_Kd -blendu -blendv {}", texture_path)
                .expect("Failed to write map_Kd to mtl file!");

        }
    }
}

impl MeshSurface {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            uvs: Vec::new(),
        }
    }
}
