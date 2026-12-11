use std::{collections::HashMap, sync::Arc};
use tokio::sync::{Mutex, mpsc};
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

#[derive(Debug, Clone)]
pub struct Room {
    pub admin: String,
    pub roomname: String,
    pub users: HashMap<String, mpsc::Sender<Vec<u8>>>,
    pub tx: mpsc::Sender<Vec<u8>>,
}

#[derive(Debug, Clone)]
pub struct Server {
    pub server: Arc<Mutex<HashMap<String, Room>>>,
}
