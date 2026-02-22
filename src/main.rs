use crate::meshers::{
    greedy::GreedyMesher,
    mesher::{Mesher, MesherSettings},
};

pub mod world;

pub mod meshers;
pub mod types;
pub mod utils;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 8 {
        eprintln!(
            "Usage: {} <world_path> <x_min> <y_min> <z_min> <x_max> <y_max> <z_max>",
            args[0]
        );
        std::process::exit(1);
    }

    let world_path = &args[1];
    let x_min: i32 = args[2].parse().expect("x_min must be an integer");
    let y_min: i32 = args[3].parse().expect("y_min must be an integer");
    let z_min: i32 = args[4].parse().expect("z_min must be an integer");
    let x_max: i32 = args[5].parse().expect("x_max must be an integer");
    let y_max: i32 = args[6].parse().expect("y_max must be an integer");
    let z_max: i32 = args[7].parse().expect("z_max must be an integer");

    let min_block = (x_min.min(x_max), y_min.min(y_max), z_min.min(z_max));
    let max_block = (x_min.max(x_max), y_min.max(y_max), z_min.max(z_max));

    let mut world = world::World::new(world_path.to_string(), min_block, max_block);

    world.load();

    let mut mesher = GreedyMesher::new(&MesherSettings {
        scale: 0.5,
        move_to_origin: true,
    });

    mesher.mesh(world, "output".to_string());
}
