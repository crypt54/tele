use wincode::{SchemaRead, SchemaWrite};

#[derive(SchemaRead, SchemaWrite, Debug)]
pub enum Commands {
    Create,
    Join,
    Broadcast,
}

#[derive(SchemaRead, SchemaWrite, Debug)]
pub struct Message {
    pub username: String,
    pub userid: String,
    pub roomname: String,
    pub command: Commands,
    pub message: Option<String>,
}
