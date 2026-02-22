use std::{fmt::Error, fs, vec};

use zlib_rs::{InflateConfig, decompress_slice};

use crate::{types::Vector2, world::chunk::Chunk};



pub struct AnvilFile {
    pub x: i32,
    pub z: i32,
    path: String,
    data: Vec<u8>,
    pub min_block: Vector2,
    pub max_block: Vector2,
}

const ZLIB_COMPRESSION: u8 = 2;
const NO_COMPRESSION: u8 = 3;

impl AnvilFile {
    pub fn new(world_path: String, pos: (i32, i32)) -> Self {
        let (x, z) = pos;
        Self {
            x,
            z,
            path: format!("{world_path}/region/r.{x}.{z}.mca"),
            data: vec![],
            min_block: (x << 9, z << 9),
            max_block: ((x << 9) + 512, (z << 9) + 512),
        }
    }

    pub fn load(&mut self) {
        self.data = fs::read(self.path.clone()).expect("AnvilFile::load failed!");
        println!("Successfully loaded r.{}.{}.mca", self.x, self.z);
        println!(
            "Can now see blocks from {:?} to {:?}",
            self.min_block, self.max_block
        );
    }

    pub fn load_chunk(&mut self, chunk_pos: (i32, i32)) -> Result<Chunk, Error>{
        // TODO: Make sure its a valid range
        let (chunk_x, chunk_z) = chunk_pos;
        let offset: usize = (4 * ((chunk_x & 31) + (chunk_z & 31) * 32))
            .try_into()
            .unwrap();

        let chunk_offset: usize = u32::from_be_bytes([
            0,
            self.data[offset],
            self.data[offset + 1],
            self.data[offset + 2],
        ]) as usize
            * 4096;



        let chunk_length: usize = (u32::from_be_bytes([
            self.data[chunk_offset],
            self.data[chunk_offset + 1],
            self.data[chunk_offset + 2],
            self.data[chunk_offset + 3],
        ]) as usize)
            - 1; // Subtracting the compression type byte

        let compression_type = self.data[chunk_offset + 4];


        let chunk_data_slice: &mut [u8] = &mut self.data[chunk_offset + 5..chunk_offset + 5 + chunk_length];
        
        let uncompressed_data: Vec<u8>;

        if compression_type == ZLIB_COMPRESSION {
            let mut output = vec![0u8; 1024 * 1024];
            let config = InflateConfig::default();
            
            let (decompressed_slice, return_code) = decompress_slice(&mut output, chunk_data_slice, config);
            if return_code == zlib_rs::ReturnCode::Ok {
                uncompressed_data = decompressed_slice.to_vec();
            } else {
                return Err(Error)
            }
        } else if compression_type != NO_COMPRESSION {
            return Err(Error)
        } else {
            uncompressed_data = chunk_data_slice.to_vec();
        }

        Ok( Chunk::new(&uncompressed_data))
        }


}
