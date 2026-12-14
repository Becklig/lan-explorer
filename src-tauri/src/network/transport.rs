use serde::de::DeserializeOwned;
use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::crypto::aead::Cipher;
use crate::crypto::keys;
use crate::crypto::pairing::Pairing;
use crate::error::{AppError, AppResult};

const MAX_FRAME: usize = 16 * 1024 * 1024;
const MAX_HANDSHAKE_FRAME: usize = 256;

async fn write_frame(stream: &mut TcpStream, data: &[u8]) -> AppResult<()> {
    let len = u32::try_from(data.len()).map_err(|_| AppError::Net("message trop long".into()))?;
    stream.write_all(&len.to_be_bytes()).await?;
    stream.write_all(data).await?;
    Ok(())
}

async fn read_frame(stream: &mut TcpStream, max: usize) -> AppResult<Vec<u8>> {
    let mut len_buf = [0u8; 4];
    stream.read_exact(&mut len_buf).await?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len > max {
        return Err(AppError::Net("message trop long".into()));
    }
    let mut buf = vec![0u8; len];
    stream.read_exact(&mut buf).await?;
    Ok(buf)
}

/// Canal TCP chiffré : chaque message est un JSON scellé en ChaCha20-Poly1305.
pub struct SecureChannel {
    stream: TcpStream,
    send: Cipher,
    recv: Cipher,
}

impl SecureChannel {
    fn new(stream: TcpStream, send_key: &[u8; 32], recv_key: &[u8; 32]) -> Self {
        Self {
            stream,
            send: Cipher::new(send_key),
            recv: Cipher::new(recv_key),
        }
    }

    pub async fn send<T: Serialize>(&mut self, msg: &T) -> AppResult<()> {
        let json = serde_json::to_vec(msg).map_err(|e| AppError::Net(e.to_string()))?;
        let sealed = self.send.seal(&json)?;
        write_frame(&mut self.stream, &sealed).await
    }

    pub async fn recv<T: DeserializeOwned>(&mut self) -> AppResult<T> {
        let frame = read_frame(&mut self.stream, MAX_FRAME).await?;
        let plain = self.recv.open(&frame)?;
        serde_json::from_slice(&plain).map_err(|e| AppError::Net(e.to_string()))
    }
}

/// Côté hôte : échange de clés SPAKE2 avec le PIN de l'invitation.
pub async fn accept_handshake(mut stream: TcpStream, pin: &str) -> AppResult<SecureChannel> {
    let (pairing, msg_host) = Pairing::start_host(pin);
    let msg_guest = read_frame(&mut stream, MAX_HANDSHAKE_FRAME).await?;
    write_frame(&mut stream, &msg_host).await?;
    let shared = pairing.finish(&msg_guest)?;
    let keys = keys::derive(&shared);
    Ok(SecureChannel::new(
        stream,
        &keys.host_to_client,
        &keys.client_to_host,
    ))
}

/// Côté invité : même échange, avec le PIN saisi par l'utilisateur.
pub async fn connect_handshake(mut stream: TcpStream, pin: &str) -> AppResult<SecureChannel> {
    let (pairing, msg_guest) = Pairing::start_guest(pin);
    write_frame(&mut stream, &msg_guest).await?;
    let msg_host = read_frame(&mut stream, MAX_HANDSHAKE_FRAME).await?;
    let shared = pairing.finish(&msg_host)?;
    let keys = keys::derive(&shared);
    Ok(SecureChannel::new(
        stream,
        &keys.client_to_host,
        &keys.host_to_client,
    ))
}
