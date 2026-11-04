use super::Activity;
use crate::{ActivityMessage, actived_socket_path, async_socket::SocketStream};
use anyhow::Result;
use tokio::sync::mpsc;

pub async fn spawn(tx: mpsc::UnboundedSender<Activity>) -> Result<()> {
    let mut stream = SocketStream::connect(actived_socket_path()).await?;
    tokio::spawn(async move {
        loop {
            match stream.recv::<ActivityMessage>().await {
                Ok(msg) => {
                    if tx.send(Activity::IdleSince(msg.last_input)).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    log::warn!("Activity daemon disconnected: {e:?}");
                    break;
                }
            }
        }
    });
    Ok(())
}
