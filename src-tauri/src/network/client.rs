use std::time::Duration;

use tokio::net::TcpStream;

use super::protocol::{PairingGrant, Request, Response};
use super::session::RemoteSession;
use super::transport::{connect_pin_handshake, connect_resume_handshake, SecureChannel};
use crate::error::{AppError, AppResult};

pub struct Connected {
    pub session: RemoteSession,
    pub host_id: String,
    /// Présent seulement au premier appairage, si l'hôte a accepté de mémoriser l'appareil.
    pub grant: Option<PairingGrant>,
}

async fn tcp_connect(address: &str) -> AppResult<TcpStream> {
    match tokio::time::timeout(Duration::from_secs(5), TcpStream::connect(address)).await {
        Ok(Ok(stream)) => Ok(stream),
        Ok(Err(e)) => Err(AppError::Net(format!("connexion impossible : {e}"))),
        Err(_) => Err(AppError::Net("l'hôte ne répond pas (délai dépassé)".into())),
    }
}

async fn finish(mut chan: SecureChannel, my_name: &str, address: &str) -> AppResult<Connected> {
    chan.send(&Request::Hello {
        name: my_name.to_string(),
    })
    .await?;
    match chan.recv::<Response>().await? {
        Response::Welcome {
            host_id,
            host_name,
            write,
            pairing,
        } => Ok(Connected {
            session: RemoteSession::new(host_id.clone(), host_name, address.to_string(), write, chan),
            host_id,
            grant: pairing,
        }),
        _ => Err(AppError::BadPin),
    }
}

async fn pin_flow(stream: TcpStream, pin: &str, my_name: &str, address: &str) -> AppResult<Connected> {
    let chan = connect_pin_handshake(stream, pin).await?;
    finish(chan, my_name, address).await
}

async fn key_flow(
    stream: TcpStream,
    device_id: &str,
    key: &[u8; 32],
    my_name: &str,
    address: &str,
) -> AppResult<Connected> {
    let chan = connect_resume_handshake(stream, device_id, key).await?;
    finish(chan, my_name, address).await
}

/// Première connexion : appairage avec le PIN de l'invitation.
pub async fn connect_with_pin(address: &str, pin: &str, my_name: &str) -> AppResult<Connected> {
    let stream = tcp_connect(address).await?;
    // Toute erreur pendant l'échange de clés signifie en pratique : PIN faux ou invitation absente.
    match tokio::time::timeout(Duration::from_secs(15), pin_flow(stream, pin, my_name, address)).await {
        Ok(Ok(connected)) => Ok(connected),
        _ => Err(AppError::BadPin),
    }
}

/// Reconnexion sans PIN, avec la clé mémorisée lors d'un précédent appairage.
pub async fn connect_with_key(
    address: &str,
    device_id: &str,
    key: &[u8; 32],
    my_name: &str,
) -> AppResult<Connected> {
    let stream = tcp_connect(address).await?;
    match tokio::time::timeout(
        Duration::from_secs(15),
        key_flow(stream, device_id, key, my_name, address),
    )
    .await
    {
        Ok(Ok(connected)) => Ok(connected),
        _ => Err(AppError::Remote(
            "Reconnexion refusée : l'hôte ne reconnaît plus cet appareil (accès révoqué ?). Oubliez-le puis demandez une nouvelle invitation.".into(),
        )),
    }
}
