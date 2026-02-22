use std::collections::BTreeMap;

use crate::world::tags::NbtTag;

const BLOCK_NAME_KEY: &str = "Name";
const BLOCK_PROPS_KEY: &str = "Properties";


#[derive(Debug)]
#[derive(Clone)]
pub struct BlockState {
    pub name: String,
    pub properties: BTreeMap<String, String>,
}

impl BlockState {
    pub fn from_tag(tag: &NbtTag) -> Result<Self, String> {
        let map = match tag {
            NbtTag::Compound(x) => x,
            _ => return Err("Block state tag is not a compound!".to_string()),
        };

        let name = match map
            .get(BLOCK_NAME_KEY)
            .expect("Name missing in block_state!")
        {
            NbtTag::String(x) => x.clone(),
            _ => return Err("Block state name is not a string!".to_string()),
        };

        let properties = if map.contains_key(BLOCK_PROPS_KEY) {
            let nbt_map: BTreeMap<String, String> = match map
                .get(BLOCK_PROPS_KEY)
                .expect("Properties missing in block state")
            {
                NbtTag::Compound(x) => x
                    .iter()
                    .map(|(k, v)| {
                        let val = match v {
                            NbtTag::String(s) => s.clone(),
                            _ => panic!("Property {} is not a string!", k),
                        };
                        (k.clone(), val)
                    })
                    .collect(),

                _ => return Err("Block state properties are not compound!".to_string()),
            };
            nbt_map
        } else {
            BTreeMap::<String, String>::new()
        };

        return Ok(Self { name, properties });
    }
}
