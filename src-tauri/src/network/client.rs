use std::time::Duration;

use tokio::net::TcpStream;

use super::protocol::{Request, Response};
use super::session::RemoteSession;
use super::transport::{connect_handshake, SecureChannel};
use crate::error::{AppError, AppResult};

async fn handshake_and_hello(
    stream: TcpStream,
    pin: &str,
    my_name: &str,
) -> AppResult<(SecureChannel, String, bool)> {
    let mut chan = connect_handshake(stream, pin).await?;
    chan.send(&Request::Hello {
        name: my_name.to_string(),
    })
    .await?;
    match chan.recv::<Response>().await? {
        Response::Welcome { host_name, write } => Ok((chan, host_name, write)),
        _ => Err(AppError::BadPin),
    }
}

/// Se connecte à un hôte avec le PIN de son invitation.
pub async fn connect(address: &str, pin: &str, my_name: &str) -> AppResult<RemoteSession> {
    let stream = match tokio::time::timeout(Duration::from_secs(5), TcpStream::connect(address))
        .await
    {
        Ok(Ok(stream)) => stream,
        Ok(Err(e)) => return Err(AppError::Net(format!("connexion impossible : {e}"))),
        Err(_) => return Err(AppError::Net("l'hôte ne répond pas (délai dépassé)".into())),
    };

    // Toute erreur pendant l'échange de clés signifie en pratique : PIN faux ou invitation absente.
    match tokio::time::timeout(
        Duration::from_secs(15),
        handshake_and_hello(stream, pin, my_name),
    )
    .await
    {
        Ok(Ok((chan, host_name, write))) => Ok(RemoteSession::new(
            host_name,
            address.to_string(),
            write,
            chan,
        )),
        _ => Err(AppError::BadPin),
    }
}
