#[cfg(not(target_arch = "wasm32"))]
use std::io::{ErrorKind, Read, Write};
#[cfg(not(target_arch = "wasm32"))]
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

use crate::battle::ClashGrade;
use crate::custom_vessel::VesselBlueprint;

pub const DEFAULT_PVP_PORT: u16 = 7878;
#[cfg(not(target_arch = "wasm32"))]
pub const LAN_DISCOVERY_PORT: u16 = 7879;

/// Detects the machine's primary LAN IPv4 address without sending any network packets.
#[cfg(not(target_arch = "wasm32"))]
pub fn detect_local_ipv4() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                let ip = addr.ip();
                if ip.is_ipv4() && !ip.is_loopback() {
                    return ip.to_string();
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

#[cfg(target_arch = "wasm32")]
pub fn detect_local_ipv4() -> String {
    "Web Build (Desktop Req.)".to_string()
}

fn sanitize_field(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '|' && *c != '\n' && *c != '\r' && *c != ';')
        .take(24)
        .collect()
}

fn grade_to_char(g: ClashGrade) -> &'static str {
    match g {
        ClashGrade::Perfect => "P",
        ClashGrade::Good => "G",
        ClashGrade::Miss => "M",
    }
}

fn grade_from_str(s: &str) -> ClashGrade {
    match s.trim() {
        "P" => ClashGrade::Perfect,
        "G" => ClashGrade::Good,
        _ => ClashGrade::Miss,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PvpMsg {
    Hello {
        player_name: String,
        slots: [usize; 3],
        custom: VesselBlueprint,
    },
    StartMatch {
        host_goes_first: bool,
    },
    UseSkill {
        skill_idx: usize,
        strike_grade: ClashGrade,
    },
    ParryResult {
        parry_grade: ClashGrade,
    },
    SwitchUnit {
        party_idx: usize,
    },
    Guard,
    Rematch,
    Leave,
}

impl PvpMsg {
    pub fn encode(&self) -> String {
        match self {
            PvpMsg::Hello {
                player_name,
                slots,
                custom,
            } => {
                let packed_bp = custom
                    .serialize()
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
                    .join(";");
                format!(
                    "HELLO|{}|{},{},{}|{}",
                    sanitize_field(player_name),
                    slots[0],
                    slots[1],
                    slots[2],
                    packed_bp
                )
            }
            PvpMsg::StartMatch { host_goes_first } => {
                format!("START|{}", if *host_goes_first { 1 } else { 0 })
            }
            PvpMsg::UseSkill {
                skill_idx,
                strike_grade,
            } => {
                format!("SKILL|{}|{}", skill_idx, grade_to_char(*strike_grade))
            }
            PvpMsg::ParryResult { parry_grade } => {
                format!("PARRY|{}", grade_to_char(*parry_grade))
            }
            PvpMsg::SwitchUnit { party_idx } => format!("SWITCH|{}", party_idx),
            PvpMsg::Guard => "GUARD".to_string(),
            PvpMsg::Rematch => "REMATCH".to_string(),
            PvpMsg::Leave => "LEAVE".to_string(),
        }
    }

    pub fn decode(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.trim().split('|').collect();
        let tag = *parts.first()?;
        match tag {
            "HELLO" if parts.len() >= 4 => {
                let player_name = parts[1].to_string();
                let mut slots = [0usize, 1, 2];
                for (i, s) in parts[2].split(',').take(3).enumerate() {
                    if let Ok(v) = s.trim().parse::<usize>() {
                        slots[i] = v.min(16);
                    }
                }
                let unpacked = parts[3..].join("|").replace(';', "\n");
                let custom = VesselBlueprint::deserialize(&unpacked);
                Some(PvpMsg::Hello {
                    player_name,
                    slots,
                    custom,
                })
            }
            "START" if parts.len() >= 2 => Some(PvpMsg::StartMatch {
                host_goes_first: parts[1].trim() == "1",
            }),
            "SKILL" if parts.len() >= 3 => {
                let skill_idx = parts[1].trim().parse::<usize>().ok()?;
                let strike_grade = grade_from_str(parts[2]);
                Some(PvpMsg::UseSkill {
                    skill_idx,
                    strike_grade,
                })
            }
            "PARRY" if parts.len() >= 2 => Some(PvpMsg::ParryResult {
                parry_grade: grade_from_str(parts[1]),
            }),
            "SWITCH" if parts.len() >= 2 => {
                let party_idx = parts[1].trim().parse::<usize>().ok()?;
                Some(PvpMsg::SwitchUnit { party_idx })
            }
            "GUARD" => Some(PvpMsg::Guard),
            "REMATCH" => Some(PvpMsg::Rematch),
            "LEAVE" => Some(PvpMsg::Leave),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum NetEvent {
    PeerConnected(String),
    Message(PvpMsg),
    Disconnected(String),
}

#[cfg(not(target_arch = "wasm32"))]
enum NetRole {
    Host {
        listener: TcpListener,
        stream: Option<TcpStream>,
        beacon_sock: Option<UdpSocket>,
        beacon_timer: f32,
        local_ip: String,
        port: u16,
    },
    Client {
        stream: TcpStream,
    },
}

#[cfg(not(target_arch = "wasm32"))]
pub struct PvpSession {
    role: NetRole,
    read_buf: String,
    peer_addr: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl PvpSession {
    pub fn host(port: u16) -> Result<Self, String> {
        let listener = TcpListener::bind(("0.0.0.0", port))
            .map_err(|e| format!("Failed to host on port {}: {}", port, e))?;
        listener
            .set_nonblocking(true)
            .map_err(|e| format!("Non-blocking error: {}", e))?;

        let beacon_sock = UdpSocket::bind("0.0.0.0:0").ok();
        if let Some(ref s) = beacon_sock {
            let _ = s.set_broadcast(true);
            let _ = s.set_nonblocking(true);
        }

        Ok(Self {
            role: NetRole::Host {
                listener,
                stream: None,
                beacon_sock,
                beacon_timer: 0.0,
                local_ip: detect_local_ipv4(),
                port,
            },
            read_buf: String::new(),
            peer_addr: None,
        })
    }

    pub fn connect(addr_input: &str) -> Result<Self, String> {
        let trimmed = addr_input.trim();
        let target = if trimmed.contains(':') {
            trimmed.to_string()
        } else {
            format!("{}:{}", trimmed, DEFAULT_PVP_PORT)
        };
        let sock_addr: SocketAddr = target
            .parse()
            .map_err(|_| format!("Invalid IP:Port '{}'", target))?;

        let stream = TcpStream::connect_timeout(&sock_addr, Duration::from_millis(1600))
            .map_err(|e| format!("Could not connect to {}: {}", target, e))?;
        let _ = stream.set_nodelay(true);
        stream
            .set_nonblocking(true)
            .map_err(|e| format!("Non-blocking error: {}", e))?;

        Ok(Self {
            role: NetRole::Client { stream },
            read_buf: String::new(),
            peer_addr: Some(target),
        })
    }

    pub fn is_host(&self) -> bool {
        matches!(self.role, NetRole::Host { .. })
    }

    pub fn is_connected(&self) -> bool {
        match &self.role {
            NetRole::Host { stream, .. } => stream.is_some(),
            NetRole::Client { .. } => true,
        }
    }

    pub fn host_display_addr(&self) -> Option<String> {
        match &self.role {
            NetRole::Host { local_ip, port, .. } => Some(format!("{}:{}", local_ip, port)),
            NetRole::Client { .. } => self.peer_addr.clone(),
        }
    }

    pub fn send(&mut self, msg: &PvpMsg) -> Result<(), String> {
        let line = format!("{}\n", msg.encode());
        let stream_opt = match &mut self.role {
            NetRole::Host { stream, .. } => stream.as_mut(),
            NetRole::Client { stream } => Some(stream),
        };
        if let Some(stream) = stream_opt {
            stream
                .write_all(line.as_bytes())
                .map_err(|e| format!("Send failed: {}", e))?;
            let _ = stream.flush();
            Ok(())
        } else {
            Err("Not connected to opponent yet.".to_string())
        }
    }

    pub fn poll(&mut self, dt: f32, host_label: &str, vessel_label: &str) -> Vec<NetEvent> {
        let mut out = Vec::new();

        // 1. Accept incoming client & broadcast LAN discovery beacon if hosting and waiting
        if let NetRole::Host {
            listener,
            stream,
            beacon_sock,
            beacon_timer,
            port,
            ..
        } = &mut self.role
        {
            if stream.is_none() {
                match listener.accept() {
                    Ok((s, addr)) => {
                        let _ = s.set_nodelay(true);
                        let _ = s.set_nonblocking(true);
                        *stream = Some(s);
                        let addr_str = addr.ip().to_string();
                        self.peer_addr = Some(addr_str.clone());
                        out.push(NetEvent::PeerConnected(addr_str));
                    }
                    Err(ref e) if e.kind() == ErrorKind::WouldBlock => {}
                    Err(_) => {}
                }

                *beacon_timer -= dt;
                if *beacon_timer <= 0.0 {
                    *beacon_timer = 0.55;
                    if let Some(sock) = beacon_sock {
                        let payload = format!(
                            "SHRINE_PVP|{}|{}|{}",
                            sanitize_field(host_label),
                            *port,
                            sanitize_field(vessel_label)
                        );
                        let _ = sock.send_to(
                            payload.as_bytes(),
                            ("255.255.255.255", LAN_DISCOVERY_PORT),
                        );
                        let _ = sock.send_to(
                            payload.as_bytes(),
                            ("127.0.0.1", LAN_DISCOVERY_PORT),
                        );
                    }
                }
            }
        }

        // 2. Non-blocking TCP read & line framing
        let mut disconnect_reason: Option<String> = None;
        let stream_opt = match &mut self.role {
            NetRole::Host { stream, .. } => stream.as_mut(),
            NetRole::Client { stream } => Some(stream),
        };
        if let Some(stream) = stream_opt {
            let mut tmp = [0u8; 2048];
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => {
                        disconnect_reason = Some("Opponent disconnected.".to_string());
                        break;
                    }
                    Ok(n) => {
                        if let Ok(chunk) = std::str::from_utf8(&tmp[..n]) {
                            self.read_buf.push_str(chunk);
                        }
                    }
                    Err(ref e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) => {
                        disconnect_reason = Some(format!("Connection lost: {}", e));
                        break;
                    }
                }
            }
        }

        while let Some(nl) = self.read_buf.find('\n') {
            let line = self.read_buf[..nl].trim().to_string();
            self.read_buf.drain(..=nl);
            if let Some(msg) = PvpMsg::decode(&line) {
                out.push(NetEvent::Message(msg));
            }
        }

        if let Some(reason) = disconnect_reason {
            if let NetRole::Host { stream, .. } = &mut self.role {
                *stream = None;
            }
            out.push(NetEvent::Disconnected(reason));
        }

        out
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone)]
pub struct DiscoveredServer {
    pub host_name: String,
    pub vessel_name: String,
    pub addr: String,
    pub last_seen: Instant,
}

#[cfg(not(target_arch = "wasm32"))]
pub struct LanBrowser {
    sock: Option<UdpSocket>,
    pub servers: Vec<DiscoveredServer>,
}

#[cfg(not(target_arch = "wasm32"))]
impl LanBrowser {
    pub fn new() -> Self {
        let sock = UdpSocket::bind(("0.0.0.0", LAN_DISCOVERY_PORT)).ok();
        if let Some(ref s) = sock {
            let _ = s.set_nonblocking(true);
        }
        Self {
            sock,
            servers: Vec::new(),
        }
    }

    pub fn poll(&mut self) {
        if let Some(ref sock) = self.sock {
            let mut buf = [0u8; 512];
            loop {
                match sock.recv_from(&mut buf) {
                    Ok((n, src)) => {
                        if let Ok(text) = std::str::from_utf8(&buf[..n]) {
                            let parts: Vec<&str> = text.trim().split('|').collect();
                            if parts.len() >= 4 && parts[0] == "SHRINE_PVP" {
                                let host_name = parts[1].to_string();
                                let port: u16 = parts[2].parse().unwrap_or(DEFAULT_PVP_PORT);
                                let vessel_name = parts[3].to_string();
                                let addr = format!("{}:{}", src.ip(), port);
                                if let Some(existing) =
                                    self.servers.iter_mut().find(|s| s.addr == addr)
                                {
                                    existing.host_name = host_name;
                                    existing.vessel_name = vessel_name;
                                    existing.last_seen = Instant::now();
                                } else {
                                    self.servers.push(DiscoveredServer {
                                        host_name,
                                        vessel_name,
                                        addr,
                                        last_seen: Instant::now(),
                                    });
                                }
                            }
                        }
                    }
                    Err(ref e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(_) => break,
                }
            }
        }
        let now = Instant::now();
        self.servers
            .retain(|s| now.duration_since(s.last_seen) < Duration::from_secs(4));
    }
}

#[cfg(target_arch = "wasm32")]
pub struct PvpSession;

#[cfg(target_arch = "wasm32")]
impl PvpSession {
    pub fn host(_port: u16) -> Result<Self, String> {
        Err("LAN TCP/UDP PvP requires the Windows Desktop build (Ashveil.exe).".to_string())
    }

    pub fn connect(_addr_input: &str) -> Result<Self, String> {
        Err("LAN TCP/UDP PvP requires the Windows Desktop build (Ashveil.exe).".to_string())
    }

    pub fn is_host(&self) -> bool {
        false
    }

    pub fn is_connected(&self) -> bool {
        false
    }

    pub fn host_display_addr(&self) -> Option<String> {
        None
    }

    pub fn send(&mut self, _msg: &PvpMsg) -> Result<(), String> {
        Err("LAN PvP unavailable in browser.".to_string())
    }

    pub fn poll(&mut self, _dt: f32, _host_label: &str, _vessel_label: &str) -> Vec<NetEvent> {
        Vec::new()
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone)]
pub struct DiscoveredServer {
    pub host_name: String,
    pub vessel_name: String,
    pub addr: String,
}

#[cfg(target_arch = "wasm32")]
pub struct LanBrowser {
    pub servers: Vec<DiscoveredServer>,
}

#[cfg(target_arch = "wasm32")]
impl LanBrowser {
    pub fn new() -> Self {
        Self {
            servers: Vec::new(),
        }
    }

    pub fn poll(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom_vessel::{BackPart, CrownPart, TailPart, VesselFinish, VesselFrame, WeaponPart};

    #[test]
    fn hello_message_roundtrips_custom_vessel_blueprint() {
        let custom = VesselBlueprint {
            name: "Valkor".into(),
            frame: VesselFrame::Golem,
            back: BackPart::GaleWings,
            tail: TailPart::TectonicTail,
            crown: CrownPart::BoneHalo,
            weapon: WeaponPart::EarthMaul,
            finish: VesselFinish::AlabasterGold,
        };
        let msg = PvpMsg::Hello {
            player_name: "HostOne".into(),
            slots: [0, 3, 5],
            custom: custom.clone(),
        };
        let wire = msg.encode();
        let decoded = PvpMsg::decode(&wire).expect("decode HELLO");
        assert_eq!(msg, decoded);
    }

    #[test]
    fn loopback_host_and_client_exchange_messages() {
        // Bind ephemeral port for test isolation
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let mut host = PvpSession::host(port).unwrap();
        let mut client = PvpSession::connect(&format!("127.0.0.1:{}", port)).unwrap();

        // Host accepts client
        let mut connected = false;
        for _ in 0..20 {
            let evs = host.poll(0.05, "Host", "Kurogane");
            if evs.iter().any(|e| matches!(e, NetEvent::PeerConnected(_))) {
                connected = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(connected, "Host should accept localhost client");

        let skill_msg = PvpMsg::UseSkill {
            skill_idx: 1,
            strike_grade: ClashGrade::Perfect,
        };
        client.send(&skill_msg).unwrap();

        let mut received = None;
        for _ in 0..20 {
            for ev in host.poll(0.05, "Host", "Kurogane") {
                if let NetEvent::Message(m) = ev {
                    received = Some(m);
                }
            }
            if received.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(received, Some(skill_msg));
    }
}
