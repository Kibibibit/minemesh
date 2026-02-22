use crate::world::World;


pub struct MesherSettings {
    pub scale: f32,
    pub move_to_origin: bool,
}


pub trait Mesher {
    fn mesh(&mut self, world: World, output_path: String, settings: &MesherSettings);
}