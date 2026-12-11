mod api;
mod error;
mod helper;
mod model;

use error::AppError;
use std::{collections::HashMap, sync::Arc};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream, tcp::OwnedWriteHalf},
    sync::{Mutex, mpsc},
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:5050").await?;
    let server = model::Server {
        server: Arc::new(Mutex::new(HashMap::new())),
    };

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("client added: {addr:?}");

        let server_clone = server.clone();

        tokio::spawn(async move {
            if let Err(e) = handle_socket(socket, server_clone).await {
                eprintln!("error:{e}");
            }
        });
    }
}

async fn handle_socket(socket: TcpStream, server: model::Server) -> Result<(), AppError> {
    let (mut reader, writer) = socket.into_split();
    let writer_arc = Arc::new(Mutex::new(writer));
    let (user_spawn_tx, mut user_spawn_rx) = mpsc::channel::<Vec<u8>>(100);

    tokio::spawn(async move {
        while let Some(msg) = user_spawn_rx.recv().await {
            println!("user_spawn_rx: {msg:?}");
            let mut w = writer_arc.lock().await;
            if let Err(e) = w.write_all(&msg).await {
                eprintln!("{e}");
            }
        }
    });

    loop {
        let mut payload = [0u8; 4];
        match reader.read_exact(&mut payload).await {
            Err(e) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    return Err(AppError::Io(e));
                }
            }

            Ok(_) => {
                let payload_size = u32::from_be_bytes(payload) as usize;
                let mut msg_vec = vec![0u8; payload_size];

                reader.read_exact(&mut msg_vec).await?;
                let message = helper::wincode_deserialize(msg_vec.clone())?;

                println!("{message:?}");

                // let s = helper::wincode_serialize(&message)?;
                // match writer.write_all(&s).await {
                //     Ok(_) => {
                //         println!("message passed");
                //     }
                //     Err(e) => {
                //         eprintln!("{e}");
                //     }
                // };

                match message.command {
                    model::Commands::Create => {
                        model::Server::create(&server.clone(), message, user_spawn_tx.clone())
                            .await?;
                    }
                    model::Commands::Join => {
                        model::Server::join(&server.clone(), message, user_spawn_tx.clone())
                            .await?;
                    }
                    model::Commands::Broadcast => {}
                }
            }
        }
    }
}
