//! Nœud Pont en ligne de commande, sans fenêtre.
//!
//! Sert à lancer un second appareil sur la même machine :
//! `pont-node serve --alias "Pixel de Régis" --port 53327 --data /tmp/pont-pixel --auto-accept`
//! `pont-node send --data /tmp/pont-envoi --to 127.0.0.1:53317 --file ./notes.txt`

use std::net::IpAddr;
use std::path::PathBuf;
use std::time::Duration;

use pont_core::{Node, NodeConfig};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("serve");
    if let Err(error) = run(command, &args).await {
        eprintln!("pont-node : {error}");
        std::process::exit(1);
    }
}

async fn run(command: &str, args: &[String]) -> pont_core::Result<()> {
    match command {
        "serve" => serve(args).await,
        "send" => send(args).await,
        "help" | "--help" | "-h" => {
            println!(
                "pont-node serve --alias NOM --port 53317 --data DOSSIER --download DOSSIER [--auto-accept] [--no-multicast]\n\
                 pont-node send --data DOSSIER --to IP:PORT --file CHEMIN [--file CHEMIN]"
            );
            Ok(())
        }
        other => Err(pont_core::PontError::Message(format!(
            "commande inconnue : {other}"
        ))),
    }
}

async fn serve(args: &[String]) -> pont_core::Result<()> {
    let data = required(args, "--data")?;
    let alias = optional(args, "--alias").unwrap_or_else(|| "Pont".into());
    let port = optional(args, "--port")
        .and_then(|value| value.parse().ok())
        .unwrap_or(53317);
    let download = optional(args, "--download")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(&data).join("recus"));
    let mut config = NodeConfig::new(&data, download);
    config.alias = alias.clone();
    config.force_alias = Some(alias);
    config.https_port = port;
    config.enable_multicast = !has_flag(args, "--no-multicast");
    config.ask_confirmation = !has_flag(args, "--auto-accept");
    config.visible = true;
    let node = Node::start(config).await?;
    println!(
        "en écoute sur https://0.0.0.0:{} — code {}",
        node.https_port(),
        node.trust_code()
    );
    tokio::signal::ctrl_c().await.ok();
    node.shutdown();
    tokio::time::sleep(Duration::from_millis(50)).await;
    Ok(())
}

async fn send(args: &[String]) -> pont_core::Result<()> {
    let data = required(args, "--data")?;
    let target = required(args, "--to")?;
    let (ip, port) = parse_target(&target)?;
    let files = all_values(args, "--file");
    if files.is_empty() {
        return Err(pont_core::PontError::Message(
            "ajoutez au moins un --file".into(),
        ));
    }
    let mut config = NodeConfig::new(&data, PathBuf::from(&data).join("recus"));
    config.alias = optional(args, "--alias").unwrap_or_else(|| "Pont".into());
    config.https_port = 0;
    config.enable_multicast = false;
    config.ask_confirmation = false;
    let node = Node::start(config).await?;
    let peer = node.add_by_address(ip, port, None).await?;
    println!(
        "destinataire {} — code {}",
        peer.alias, peer.trust_code
    );
    let paths = files.into_iter().map(PathBuf::from).collect();
    let snapshot = node.send_paths(&peer.fingerprint, paths).await?;
    println!(
        "terminé : {} ({} octets)",
        snapshot.status, snapshot.bytes_done
    );
    node.shutdown();
    Ok(())
}

fn parse_target(value: &str) -> pont_core::Result<(IpAddr, u16)> {
    let (ip, port) = value.rsplit_once(':').ok_or_else(|| {
        pont_core::PontError::Message("format attendu : IP:PORT".into())
    })?;
    let ip: IpAddr = ip.parse().map_err(|_| {
        pont_core::PontError::Message(format!("adresse invalide : {ip}"))
    })?;
    let port: u16 = port.parse().map_err(|_| {
        pont_core::PontError::Message(format!("port invalide : {port}"))
    })?;
    Ok((ip, port))
}

fn optional(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == key)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

fn required(args: &[String], key: &str) -> pont_core::Result<String> {
    optional(args, key).ok_or_else(|| pont_core::PontError::Message(format!("manque {key}")))
}

fn has_flag(args: &[String], key: &str) -> bool {
    args.iter().any(|arg| arg == key)
}

fn all_values(args: &[String], key: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut index = 0;
    while index < args.len() {
        if args[index] == key {
            if let Some(value) = args.get(index + 1) {
                values.push(value.clone());
            }
        }
        index += 1;
    }
    values
}
