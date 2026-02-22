use std::collections::BTreeMap;

const TAG_END: u8 = 0;
const TAG_BYTE: u8 = 1;
const TAG_SHORT: u8 = 2;
const TAG_INT: u8 = 3;
const TAG_LONG: u8 = 4;
const TAG_FLOAT: u8 = 5;
const TAG_DOUBLE: u8 = 6;
const TAG_BYTE_ARRAY: u8 = 7;
const TAG_STRING: u8 = 8;
const TAG_LIST: u8 = 9;
const TAG_COMPOUND: u8 = 10;
const TAG_INT_ARRAY: u8 = 11;
const TAG_LONG_ARRAY: u8 = 12;

#[derive(Debug)]
pub enum NbtTag {
    End,
    Byte(i8),
    #[allow(dead_code)]
    Short(i16),
    #[allow(dead_code)]
    Int(i32),
    #[allow(dead_code)]
    Long(i64),
    #[allow(dead_code)]
    Float(f32),
    #[allow(dead_code)]
    Double(f64),
    #[allow(dead_code)]
    ByteArray(Vec<i8>),
    String(String),
    List(Vec<NbtTag>),
    Compound(BTreeMap<String, NbtTag>),
    #[allow(dead_code)]
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

pub fn parse_tag(
    data: &[u8],
    start_index: usize,
    tag_named: bool,
) -> Result<(NbtTag, usize, Option<String>), String> {
    let mut ptr: usize = start_index;
    let id_byte = data[ptr];
    ptr += 1;
    let name_length: usize;
    let name: Option<String>;
    if tag_named && id_byte != TAG_END {
        name_length = u16::from_be_bytes([data[ptr], data[ptr + 1]]) as usize;
        ptr += 2;
        let raw_name = str::from_utf8(&data[ptr..ptr + name_length])
            .map_err(|err| err.to_string())?
            .to_string();
        ptr += name_length;
        name = Some(raw_name);
    } else {
        name = None;
    }

    let (tag_result, new_ptr) = parse_tag_payload(id_byte, data, ptr)?;
    ptr = new_ptr;

    Ok((tag_result, ptr, name))
}

fn parse_tag_payload(
    tag_id: u8,
    data: &[u8],
    start_index: usize,
) -> Result<(NbtTag, usize), String> {
    let mut ptr = start_index;
    let tag_result: NbtTag;

    match tag_id {
        // TAG_END will never have a name, so always none here
        TAG_END => {
            tag_result = NbtTag::End;
        }
        TAG_BYTE => {
            tag_result = NbtTag::Byte(i8::from_be_bytes([data[ptr]]));
            ptr += 1;
        }
        TAG_SHORT => {
            tag_result = NbtTag::Short(i16::from_be_bytes([data[ptr], data[ptr + 1]]));
            ptr += 2;
        }
        TAG_INT => {
            tag_result = NbtTag::Int(i32::from_be_bytes([
                data[ptr],
                data[ptr + 1],
                data[ptr + 2],
                data[ptr + 3],
            ]));
            ptr += 4;
        }
        TAG_LONG => {
            tag_result = NbtTag::Long(i64::from_be_bytes([
                data[ptr],
                data[ptr + 1],
                data[ptr + 2],
                data[ptr + 3],
                data[ptr + 4],
                data[ptr + 5],
                data[ptr + 6],
                data[ptr + 7],
            ]));
            ptr += 8;
        }
        TAG_FLOAT => {
            tag_result = NbtTag::Float(f32::from_be_bytes([
                data[ptr],
                data[ptr + 1],
                data[ptr + 2],
                data[ptr + 3],
            ]));
            ptr += 4;
        }
        TAG_DOUBLE => {
            tag_result = NbtTag::Double(f64::from_be_bytes([
                data[ptr],
                data[ptr + 1],
                data[ptr + 2],
                data[ptr + 3],
                data[ptr + 4],
                data[ptr + 5],
                data[ptr + 6],
                data[ptr + 7],
            ]));
            ptr += 8;
        }
        TAG_BYTE_ARRAY => {
            let array_size: usize =
                i32::from_be_bytes([data[ptr], data[ptr + 1], data[ptr + 2], data[ptr + 3]])
                    as usize;
            ptr += 4;
            let data_array = &data[ptr..ptr + array_size];
            let byte_array: Vec<i8> = data_array
                .to_vec()
                .iter()
                .map(|f| i8::from_be_bytes([*f]))
                .collect();
            ptr += array_size;
            tag_result = NbtTag::ByteArray(byte_array)
        }
        TAG_STRING => {
            let string_length = u16::from_be_bytes([data[ptr], data[ptr + 1]]) as usize;
            ptr += 2;
            let string_data = str::from_utf8(&data[ptr..ptr + string_length])
                .map_err(|err| err.to_string())?
                .to_string();
            ptr += string_length;
            tag_result = NbtTag::String(string_data);
        }
        TAG_LIST => {
            let child_id: u8 = data[ptr];
            ptr += 1;

            let list_size =
                u32::from_be_bytes([data[ptr], data[ptr + 1], data[ptr + 2], data[ptr + 3]])
                    as usize;
            ptr += 4;

            let mut child_tags: Vec<NbtTag> = Vec::with_capacity(list_size);

            for _idx in 0..list_size {
                let (child_tag, new_ptr) = parse_tag_payload(child_id, data, ptr)?;
                child_tags.push(child_tag);
                ptr = new_ptr;
            }
            tag_result = NbtTag::List(child_tags);
        }
        TAG_COMPOUND => {
            let mut child_tags: BTreeMap<String, NbtTag> = BTreeMap::new();

            let mut next_tag_id: u8 = data[ptr];
            while next_tag_id != TAG_END {
                let (child_tag, new_ptr, child_name_option) = parse_tag(data, ptr, true)?;
                let child_name: String;
                match child_name_option {
                    None => return Err("Missing name for child tag!".to_string()),
                    Some(s) => child_name = s,
                }

                if child_tags.contains_key(&child_name) {
                    return Err(format!("Duplicate key {} in compound tag!", child_name));
                }

                child_tags.insert(child_name, child_tag);

                ptr = new_ptr;
                next_tag_id = data[ptr];
            }

            ptr += 1;
            tag_result = NbtTag::Compound(child_tags);
        }
        TAG_INT_ARRAY => {

            let list_size =
                i32::from_be_bytes([data[ptr], data[ptr + 1], data[ptr + 2], data[ptr + 3]])
                    as usize;
            ptr += 4;

            let mut elements: Vec<i32> = Vec::with_capacity(list_size);

            for _idx in 0..list_size {
                elements.push(i32::from_be_bytes([
                    data[ptr],
                    data[ptr + 1],
                    data[ptr + 2],
                    data[ptr + 3],
                ]));
                ptr += 4;
            }
            tag_result = NbtTag::IntArray(elements);
        }
        TAG_LONG_ARRAY => {
           

            let list_size =
                i32::from_be_bytes([data[ptr], data[ptr + 1], data[ptr + 2], data[ptr + 3]])
                    as usize;
            ptr += 4;

            let mut elements: Vec<i64> = Vec::with_capacity(list_size);

            for _idx in 0..list_size {
                elements.push(i64::from_be_bytes([
                    data[ptr],
                    data[ptr + 1],
                    data[ptr + 2],
                    data[ptr + 3],
                    data[ptr + 4],
                    data[ptr + 5],
                    data[ptr + 6],
                    data[ptr + 7],
                ]));
                ptr += 8;
            }

            tag_result = NbtTag::LongArray(elements);
        }

        _ => return Err(format!("Unknown tag id {}", tag_id)),
    }

    Ok((tag_result, ptr))
}
