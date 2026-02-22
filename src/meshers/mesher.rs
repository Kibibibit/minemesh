use crate::world::World;

#[derive(Debug, Clone)]
pub struct MesherSettings {
    pub scale: f32,
    pub move_to_origin: bool,
}


pub trait Mesher {
    fn new(settings: &MesherSettings) -> Self where Self: Sized;

    fn mesh(&mut self, world: World, output_path: String);
}