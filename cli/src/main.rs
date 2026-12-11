mod error;
mod helper;
mod model;

use error::AppError;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{
        TcpStream,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let stream = TcpStream::connect("127.0.0.1:5050").await?;
    let (mut reader, mut writer) = stream.into_split();

    tokio::spawn(async move {
        if let Err(e) = listen_server(&mut reader).await {
            eprintln!("listen_server: {e}");
        }
    });

    let mut username = String::new();
    let mut userid = String::new();
    let mut roomname = String::new();
    let mut command = String::new();

    println!("enter username: ");
    std::io::stdin().read_line(&mut username)?;
    let username = username.trim();

    println!("enter userid: ");
    std::io::stdin().read_line(&mut userid)?;
    let userid = userid.trim();

    println!("enter roomname: ");
    std::io::stdin().read_line(&mut roomname)?;
    let roomname = roomname.trim();

    println!("enter command: ");
    std::io::stdin().read_line(&mut command)?;
    let command = command.trim();

    let msg = model::Message {
        username: username.to_string(),
        roomname: roomname.to_string(),
        userid: userid.to_string(),
        command: match command {
            "c" => model::Commands::Create,

            "j" => model::Commands::Join,

            "b" => model::Commands::Broadcast,
            _ => {
                println!("Invalid command!");
                return Ok(());
            }
        },
        message: None,
    };

    let data = helper::wincode_serialize(&msg)?;
    writer.write_all(&data).await?;

    loop {
        let mut message = String::new();

        println!("enter message:");
        std::io::stdin().read_line(&mut message)?;
        let message = message.trim();
        let m = model::Message {
            username: username.to_string(),
            roomname: roomname.to_string(),
            userid: userid.to_string(),
            command: model::Commands::Broadcast,
            message: Some(message.to_string()),
        };
        if !message.is_empty() {
            send_message(&mut writer, &m).await?;
        }
    }
}

async fn listen_server(reader: &mut OwnedReadHalf) -> Result<(), AppError> {
    println!("listening...");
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
                let message: model::Message = helper::wincode_deserialize(msg_vec)?;

                println!("{message:?}");
            }
        }
    }
}

async fn send_message(writer: &mut OwnedWriteHalf, msg: &model::Message) -> Result<(), AppError> {
    let data = helper::wincode_serialize(msg)?;
    writer.write_all(&data).await?;
    Ok(())
}
