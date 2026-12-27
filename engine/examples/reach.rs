//! Does WhatsApp still talk to this version? Connects like the app does, waits for the first QR code and hangs up.
//!
//! No account takes part: the device is made up for this one run, nothing is linked, and the code is never printed.
//! The monthly check runs it, see docs/MAINTENANCE.md.
//!
//! Usage: cargo run -p whatslight-engine --example reach

use std::process::ExitCode;
use std::time::{Duration, Instant};

use engine::backend::host_owned_presence;
use engine::transport::HappyEyeballsTransportFactory;
use whatsapp_rust::prelude::Bot;
use whatsapp_rust::store::SqliteStore;
use whatsapp_rust::types::events::Event;

const PATIENCE: Duration = Duration::from_secs(90);

#[tokio::main]
async fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    match reach().await {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("{reason}");
            ExitCode::FAILURE
        }
    }
}

async fn reach() -> Result<String, String> {
    let folder = tempfile::tempdir().map_err(|error| format!("No folder for the made-up device: {error}"))?;
    let store = SqliteStore::open(&folder.path().join("session.db").to_string_lossy())
        .await
        .map_err(|error| format!("No store for the made-up device: {error}"))?;
    let (tell, mut told) = tokio::sync::mpsc::unbounded_channel();
    let bot = host_owned_presence(Bot::builder().with_backend(store))
        .with_transport_factory(HappyEyeballsTransportFactory::new())
        .on_event(move |event, _| {
            let news = match event.as_ref() {
                Event::PairingQrCode(_) => Some(Ok(())),
                Event::ClientOutdated(_) => Some(Err("WhatsApp calls this version outdated".to_owned())),
                Event::ConnectFailure(failure) => Some(Err(format!("WhatsApp refused the connection: {:?}", failure.reason))),
                Event::TemporaryBan(ban) => Some(Err(format!("WhatsApp refused this computer for a while: {:?}", ban.code))),
                _ => None,
            };
            if let Some(news) = news {
                let _ = tell.send(news);
            }
            async {}
        })
        .build()
        .await
        .map_err(|error| format!("The client did not start: {error}"))?;
    let begun = Instant::now();
    let handle = bot.spawn();
    let answer = tokio::time::timeout(PATIENCE, told.recv()).await;
    let device = handle.client().persistence_manager().get_device_snapshot();
    let version = format!("{}.{}.{}", device.app_version_primary, device.app_version_secondary, device.app_version_tertiary);
    let _ = handle.shutdown().await;
    match answer {
        Ok(Some(Ok(()))) => Ok(format!(
            "WhatsApp answered version {version} with a code for linking after {:.1} s",
            begun.elapsed().as_secs_f32()
        )),
        Ok(Some(Err(reason))) => Err(format!("{reason} (version {version})")),
        Ok(None) => Err(format!("The client ended without an answer (version {version})")),
        Err(_) => Err(format!("No code for linking within {} s (version {version})", PATIENCE.as_secs())),
    }
}
