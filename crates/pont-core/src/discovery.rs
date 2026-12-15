//! Découverte UDP multicast, façon LocalSend : groupe `224.0.0.167`.
//!
//! Deux instances sur la même machine peuvent écouter grâce à `SO_REUSEPORT`.
//! Chaque annonce est vérifiée par une poignée de main TLS épinglée sur
//! l'empreinte annoncée, pour ne pas afficher un appareil usurpé.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::Arc;
use std::time::Duration;

use socket2::{Domain, Protocol, Socket, Type};
use tokio::net::UdpSocket;

use crate::client::probe_peer;
use crate::protocol::{DeviceAnnouncement, MULTICAST_ADDR, DEFAULT_PORT};
use crate::state::NodeInner;
use crate::util::{
    current_ssid, is_usable_unicast, is_virtual_adapter, pick_ipv4, select_lan_ipv4,
};

pub async fn run(node: Arc<NodeInner>) {
    let mut net_state = multicast_interfaces();
    let mut socket = match bind_multicast(node.multicast_port, net_state.0, &net_state.1) {
        Ok(socket) => Some(socket),
        Err(error) => {
            tracing::warn!(
                "multicast indisponible sur le port {} : {error}",
                node.multicast_port
            );
            None
        }
    };
    let mut buffer = vec![0_u8; 4096];
    let mut announce = tokio::time::interval(Duration::from_secs(2));
    let mut prune = tokio::time::interval(Duration::from_secs(3));
    let mut refresh = tokio::time::interval(Duration::from_secs(15));
    loop {
        tokio::select! {
            _ = node.cancel.cancelled() => break,
            _ = announce.tick() => {
                if node.is_visible() {
                    if let Some(socket) = &socket {
                        if let Ok(bytes) = serde_json::to_vec(&node.announcement(true)) {
                            let destination = format!("{MULTICAST_ADDR}:{}", node.multicast_port);
                            if let Err(error) = socket.send_to(&bytes, destination).await {
                                tracing::debug!("annonce non envoyée : {error}");
                            }
                        }
                    }
                }
            }
            _ = prune.tick() => node.prune_peers(),
            _ = refresh.tick() => {
                if let Some(ip) = pick_ipv4() {
                    *node.local_ip.write().unwrap_or_else(|error| error.into_inner()) = Some(ip);
                }
                *node.ssid.write().unwrap_or_else(|error| error.into_inner()) = current_ssid();
                let next_state = multicast_interfaces();
                if socket.is_none() || next_state != net_state {
                    socket = None;
                    match bind_multicast(node.multicast_port, next_state.0, &next_state.1) {
                        Ok(rebound) => {
                            socket = Some(rebound);
                            net_state = next_state;
                        }
                        Err(error) => {
                            tracing::warn!(
                                "multicast indisponible sur le port {} : {error}",
                                node.multicast_port
                            );
                        }
                    }
                }
            }
            received = recv(&socket, &mut buffer) => {
                if let Some((count, address)) = received {
                    handle_packet(&node, &buffer[..count], address);
                }
            }
        }
    }
}

async fn recv(socket: &Option<UdpSocket>, buffer: &mut [u8]) -> Option<(usize, SocketAddr)> {
    let Some(socket) = socket else {
        std::future::pending::<()>().await;
        return None;
    };
    socket.recv_from(buffer).await.ok()
}

fn handle_packet(node: &Arc<NodeInner>, bytes: &[u8], address: SocketAddr) {
    let Ok(announcement) = serde_json::from_slice::<DeviceAnnouncement>(bytes) else {
        return;
    };
    if announcement.fingerprint == node.identity.fingerprint {
        return;
    }
    if announcement.protocol != "https" {
        return;
    }
    if announcement.fingerprint.len() != 64 {
        return;
    }
    let ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip,
        std::net::IpAddr::V6(ip) => {
            let Some(mapped) = ip.to_ipv4_mapped() else {
                return;
            };
            mapped
        }
    };
    let port = if announcement.port == 0 {
        DEFAULT_PORT
    } else {
        announcement.port
    };
    if node.has_verified_peer(&announcement.fingerprint) {
        node.touch_peer(&announcement.fingerprint);
        return;
    }
    if node.probe_blocked(&announcement.fingerprint) {
        return;
    }
    {
        let mut verifying = node
            .verifying
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if !verifying.insert(announcement.fingerprint.clone()) {
            return;
        }
    }
    let node = node.clone();
    let fingerprint = announcement.fingerprint.clone();
    let register = announcement.announce.unwrap_or(false);
    tokio::spawn(async move {
        match probe_peer(
            &node,
            std::net::IpAddr::V4(ip),
            port,
            Some(&fingerprint),
            register,
        )
        .await
        {
            Ok(peer) => node.upsert_peer(peer),
            Err(error) => {
                tracing::debug!("pair {ip}:{port} ignoré : {error}");
                node.block_probe(&fingerprint);
            }
        }
        node.verifying
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(&fingerprint);
    });
}

fn multicast_interfaces() -> (Option<Ipv4Addr>, Vec<Ipv4Addr>) {
    let outbound = select_lan_ipv4()
        .filter(|choice| !choice.virtual_adapter)
        .map(|choice| choice.ip);
    let interfaces = crate::util::ipv4_interfaces();
    let physical: Vec<Ipv4Addr> = interfaces
        .iter()
        .filter(|interface| {
            is_usable_unicast(interface.ip) && !is_virtual_adapter(&interface.name)
        })
        .map(|interface| interface.ip)
        .collect();
    let mut joined = if physical.is_empty() {
        interfaces
            .iter()
            .filter(|interface| is_usable_unicast(interface.ip))
            .map(|interface| interface.ip)
            .collect()
    } else {
        physical
    };
    joined.sort();
    joined.dedup();
    (outbound, joined)
}

fn bind_multicast(
    port: u16,
    outbound: Option<Ipv4Addr>,
    lan_ips: &[Ipv4Addr],
) -> std::io::Result<UdpSocket> {
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    socket.set_reuse_address(true)?;
    // `SO_REUSEPORT` n'existe pas sous Windows. `SO_REUSEADDR` suffit pour
    // partager le port multicast ; une seconde instance y est moins fiable.
    #[cfg(unix)]
    socket.set_reuse_port(true)?;
    socket.set_multicast_loop_v4(true)?;
    let address = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port);
    socket.bind(&socket2::SockAddr::from(address))?;
    // Sans interface explicite, Windows envoie le multicast par la carte par
    // défaut, souvent WSL ou Hyper-V. On épingle la carte du réseau local.
    if let Some(ip) = outbound {
        let _ = socket.set_multicast_if_v4(&ip);
    }
    if !join_lan_groups(&socket, lan_ips) {
        socket.join_multicast_v4(&Ipv4Addr::new(224, 0, 0, 167), &Ipv4Addr::UNSPECIFIED)?;
    }
    socket.set_nonblocking(true)?;
    let standard: std::net::UdpSocket = socket.into();
    UdpSocket::from_std(standard)
}

/// Rejoint `224.0.0.167` sur chaque carte physique. Retourne faux si aucune
/// jointure n'a réussi (l'appelant retombe alors sur l'interface par défaut).
fn join_lan_groups(socket: &Socket, lan_ips: &[Ipv4Addr]) -> bool {
    let mut joined = false;
    for ip in lan_ips {
        if socket
            .join_multicast_v4(&Ipv4Addr::new(224, 0, 0, 167), ip)
            .is_ok()
        {
            joined = true;
        }
    }
    joined
}
