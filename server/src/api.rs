use crate::{error, helper, model};
use error::AppError;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::mpsc;

impl model::Server {
    pub async fn create(
        &self,
        msg: model::Message,
        user_tx: mpsc::Sender<Vec<u8>>,
    ) -> Result<(), AppError> {
        let mut s = self.server.lock().await;

        let (room_tx, mut room_rx) = mpsc::channel::<Vec<u8>>(100);
        let mut users = HashMap::new();
        users.insert(msg.userid.clone(), user_tx);

        let room = model::Room {
            admin: msg.username,
            roomname: msg.roomname.clone(),
            users,
            tx: room_tx,
        };

        {
            if s.contains_key(&msg.roomname) {
                return Err(AppError::RoomExists);
            }
            s.entry(msg.roomname.clone()).insert_entry(room.clone());
        }
        let server = Arc::clone(&self.server);
        let rm = room.roomname.clone();

        tokio::spawn(async move {
            while let Some(message) = room_rx.recv().await {
                println!("room_tx: {message:?}");

                let s = server.lock().await;

                match s.get(&rm) {
                    Some(r) => {
                        for user_tx in r.users.values() {
                            match user_tx.try_send(message.clone()) {
                                Ok(()) => {}

                                Err(mpsc::error::TrySendError::Full(_)) => {
                                    eprintln!("room/user_tx channel full");
                                }

                                Err(mpsc::error::TrySendError::Closed(_)) => {
                                    eprintln!("room/user_tx channel closed");
                                }
                            }
                        }
                    }

                    None => {
                        eprintln!("Room no longer exists: {rm}");
                        break;
                    }
                }
            }
        });

        Ok(())
    }

    pub async fn join(
        &self,
        msg: model::Message,
        user_spawn_tx: mpsc::Sender<Vec<u8>>,
    ) -> Result<(), AppError> {
        let mut s = self.server.lock().await;

        if !s.contains_key(&msg.roomname) {
            return Err(AppError::DataNotFound);
        }

        let room = s.get_mut(&msg.roomname).ok_or(AppError::DataNotFound)?;
        room.users.insert(msg.userid.clone(), user_spawn_tx);

        let data = model::Message {
            username: msg.username,
            userid: msg.userid,
            roomname: msg.roomname,
            command: model::Commands::Broadcast,
            message: Some("user joined".to_string()),
        };

        let data_serialized = helper::wincode_serialize(&data)?;
        if let Err(e) = room.tx.try_send(data_serialized) {
            eprintln!("join_tx error: {e}");
        }
        Ok(())
    }

    pub async fn room_broadcast(&self, msg: model::Message) -> Result<(), AppError> {
        let mut s = self.server.lock().await;
        if !s.contains_key(&msg.roomname) {
            return Err(AppError::DataNotFound);
        }

        let room = s.get_mut(&msg.roomname).ok_or(AppError::DataNotFound)?;

        let d = helper::wincode_serialize(&msg)?;
        if let Err(e) = room.tx.try_send(d) {
            eprintln!("join_tx error: {e}");
        }

        Ok(())
    }

     pub async fn remove_user(&self, userid: String, username: String) -> Result<(), AppError> {
        let mut s = self.server.lock().await;

        let mut empty_rooms = Vec::new();
        let mut notifications = Vec::new();

        for (roomname, room) in s.iter_mut() {
            if room.users.remove(&userid).is_some() {
                let m = format!("{userid} aka {username} left from {roomname}");

                let msg = model::Message {
                    username: "server".to_string(),
                    userid: userid.clone(),
                    roomname: roomname.clone(),
                    command: model::Commands::Broadcast,
                    message: Some(m),
                };

                notifications.push(msg);
            }

            if room.users.is_empty() {
                empty_rooms.push(roomname.clone());
            }
        }

        for roomname in empty_rooms {
            s.remove(&roomname);
            println!("{roomname} deleted!");
        }
        drop(s);

        for msg in notifications {
            self.room_broadcast(msg).await?;
        }

        Ok(())
    }}
