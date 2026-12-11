use crate::{error::AppError, model};

pub fn wincode_serialize(msg: &model::Message) -> Result<Vec<u8>, AppError> {
    let msg_serialize = wincode::serialize(&msg)?;
    let msg_len = msg_serialize.len() as u32;

    let mut msg_vec = Vec::new();
    msg_vec.extend_from_slice(&msg_len.to_be_bytes());
    msg_vec.extend_from_slice(&msg_serialize);
    Ok(msg_vec)
}

pub fn wincode_deserialize(msg: Vec<u8>) -> Result<model::Message, AppError>{
    Ok(wincode::deserialize(&msg)?)
}
