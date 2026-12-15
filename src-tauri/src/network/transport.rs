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

/// Première trame d'une connexion : appairage par PIN (SPAKE2)…
pub const MODE_PIN: u8 = 1;
/// …ou reconnexion avec la clé d'un appareil mémorisé.
pub const MODE_RESUME: u8 = 2;
const DEVICE_ID_LEN: usize = 36;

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

// ------------------------------------------------------------------ hôte

/// Lit la première trame : un octet de mode, puis le contenu.
pub async fn read_first_frame(stream: &mut TcpStream) -> AppResult<(u8, Vec<u8>)> {
    let frame = read_frame(stream, MAX_HANDSHAKE_FRAME).await?;
    let (mode, rest) = frame
        .split_first()
        .ok_or_else(|| AppError::Net("trame vide".into()))?;
    Ok((*mode, rest.to_vec()))
}

/// Hôte, mode PIN : échange de clés SPAKE2 avec le PIN de l'invitation.
pub async fn accept_pin_handshake(
    mut stream: TcpStream,
    guest_msg: &[u8],
    pin: &str,
) -> AppResult<SecureChannel> {
    let (pairing, msg_host) = Pairing::start_host(pin);
    write_frame(&mut stream, &msg_host).await?;
    let shared = pairing.finish(guest_msg)?;
    let keys = keys::derive(&shared);
    Ok(SecureChannel::new(
        stream,
        &keys.host_to_client,
        &keys.client_to_host,
    ))
}

/// Décode la trame de reconnexion : identifiant d'appareil (36 caractères) + nonce de l'invité.
pub fn parse_resume(payload: &[u8]) -> AppResult<(String, [u8; 16])> {
    if payload.len() != DEVICE_ID_LEN + 16 {
        return Err(AppError::Net("trame de reconnexion invalide".into()));
    }
    let id = std::str::from_utf8(&payload[..DEVICE_ID_LEN])
        .map_err(|_| AppError::Net("identifiant invalide".into()))?
        .to_string();
    let mut nonce = [0u8; 16];
    nonce.copy_from_slice(&payload[DEVICE_ID_LEN..]);
    Ok((id, nonce))
}

/// Hôte, mode reconnexion : clés dérivées de la clé mémorisée et de deux nonces frais.
pub async fn accept_resume_handshake(
    mut stream: TcpStream,
    key: &[u8; 32],
    nonce_guest: &[u8; 16],
) -> AppResult<SecureChannel> {
    let nonce_host = keys::random16();
    write_frame(&mut stream, &nonce_host).await?;
    let keys = keys::derive_resume(key, nonce_guest, &nonce_host);
    Ok(SecureChannel::new(
        stream,
        &keys.host_to_client,
        &keys.client_to_host,
    ))
}

// ---------------------------------------------------------------- invité

/// Invité, mode PIN.
pub async fn connect_pin_handshake(mut stream: TcpStream, pin: &str) -> AppResult<SecureChannel> {
    let (pairing, msg_guest) = Pairing::start_guest(pin);
    let mut frame = vec![MODE_PIN];
    frame.extend_from_slice(&msg_guest);
    write_frame(&mut stream, &frame).await?;
    let msg_host = read_frame(&mut stream, MAX_HANDSHAKE_FRAME).await?;
    let shared = pairing.finish(&msg_host)?;
    let keys = keys::derive(&shared);
    Ok(SecureChannel::new(
        stream,
        &keys.client_to_host,
        &keys.host_to_client,
    ))
}

/// Invité, mode reconnexion.
pub async fn connect_resume_handshake(
    mut stream: TcpStream,
    device_id: &str,
    key: &[u8; 32],
) -> AppResult<SecureChannel> {
    let nonce_guest = keys::random16();
    let mut frame = vec![MODE_RESUME];
    frame.extend_from_slice(device_id.as_bytes());
    frame.extend_from_slice(&nonce_guest);
    write_frame(&mut stream, &frame).await?;

    let reply = read_frame(&mut stream, MAX_HANDSHAKE_FRAME).await?;
    let nonce_host: [u8; 16] = reply
        .as_slice()
        .try_into()
        .map_err(|_| AppError::Net("réponse invalide".into()))?;
    let keys = keys::derive_resume(key, &nonce_guest, &nonce_host);
    Ok(SecureChannel::new(
        stream,
        &keys.client_to_host,
        &keys.host_to_client,
    ))
}
