mod error;
mod helper;
mod model;

use error::AppError;
use tokio::{
    io::{AsyncReadExt,AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:5050").await?;

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("client added: {addr:?}");

        tokio::spawn(async move {
            if let Err(e) = handle_socket(socket).await {
                eprintln!("error:{e}");
            }
        });
    }
}

async fn handle_socket(socket: TcpStream) -> Result<(), AppError> {
    let (mut reader, mut writer) = socket.into_split();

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

                let s = helper::wincode_serialize(&message)?;
                match writer.write_all(&s).await {
                    Ok(_) => {println!("message passed");
                    }
                    Err(e) => {
                        eprintln!("{e}");
                    }
                };
            }
        }
    }
}
