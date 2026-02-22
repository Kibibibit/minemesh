use std::collections::BTreeMap;

use crate::world::{
    section::Section,
    tags::{NbtTag, parse_tag},
};

const SECTIONS_KEY: &str = "sections";

pub struct Chunk {
    sections: BTreeMap<i32, Section>,
}

impl Chunk {
    pub fn new(data: &[u8]) -> Self {
        let mut sections: BTreeMap<i32, Section> = BTreeMap::new();
        let (nbt_file, _, _) = parse_tag(data, 0, true).expect("Failed to parse chunk nbt data");

        let chunk_tags = match nbt_file {
            NbtTag::Compound(children) => children,
            _ => {
                panic!("Root tag was not a compound in chunk data!");
            }
        };

        let sections_tag = chunk_tags
            .get(SECTIONS_KEY)
            .expect("Sections key is missing in chunk data!");

        let section_tags: &Vec<NbtTag> = match sections_tag {
            NbtTag::List(children) => children,
            _ => {
                panic!("Sections tag was not a list in chunk data!");
            }
        };

        for section_tag in section_tags {
            match Section::new_with_section_y(section_tag) {
                Some((s, y)) => {
                    sections.insert(y, s);
                }
                None => {}
            };
        }

        Self { sections }
    }

    pub fn get_section(&self, y: i32) -> Option<&Section> {
        self.sections.get(&y)
    }
}
