use crate::config::MqttConfig;
use crate::source::{AcquireError, Source};
use ontology_core::mqtt::{build_connect, build_ping, build_subscribe, parse_packet, Packet};
use ontology_core::{RawReading, RawValue};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(5);
const KEEP_ALIVE: u16 = 30;

struct Link {
    stream: TcpStream,
    buffer: Vec<u8>,
    last_ping: Instant,
}

pub struct MqttSource {
    config: MqttConfig,
    link: Option<Link>,
}

// text payload to value
pub fn payload_value(payload: &[u8]) -> RawValue {
    let text = String::from_utf8_lossy(payload).trim().to_string();
    if let Ok(number) = text.parse::<f64>() {
        return RawValue::Float(number);
    }
    match text.to_ascii_lowercase().as_str() {
        "true" | "on" => return RawValue::Bool(true),
        "false" | "off" => return RawValue::Bool(false),
        _ => {}
    }
    // json with value field
    if text.starts_with('{') {
        if let Some(position) = text.find("\"value\"") {
            let rest = text[position + 7..].trim_start_matches([' ', ':']);
            let end = rest.find([',', '}']).unwrap_or(rest.len());
            if let Ok(number) = rest[..end].trim().parse::<f64>() {
                return RawValue::Float(number);
            }
        }
    }
    RawValue::Text(text)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_millis() as u64)
        .unwrap_or(0)
}

impl MqttSource {
    pub fn new(config: MqttConfig) -> Self {
        MqttSource { config, link: None }
    }

    // read until a packet fits
    async fn next_packet(link: &mut Link) -> Result<Packet, AcquireError> {
        loop {
            if let Some((packet, used)) = parse_packet(&link.buffer)? {
                link.buffer.drain(..used);
                return Ok(packet);
            }
            let mut chunk = [0u8; 2048];
            let count = link.stream.read(&mut chunk).await?;
            if count == 0 {
                return Err(AcquireError::Closed);
            }
            link.buffer.extend_from_slice(&chunk[..count]);
        }
    }

    async fn connect(&self) -> Result<Link, AcquireError> {
        let stream = TcpStream::connect(&self.config.address).await?;
        let mut link = Link { stream, buffer: Vec::new(), last_ping: Instant::now() };
        let login = match (&self.config.username, &self.config.password) {
            (Some(user), Some(password)) => Some((user.as_str(), password.as_str())),
            _ => None,
        };
        link.stream.write_all(&build_connect(&self.config.client_id, KEEP_ALIVE, login)?).await?;
        match Self::next_packet(&mut link).await? {
            Packet::ConnAck { code: 0 } => {}
            Packet::ConnAck { code } => return Err(AcquireError::Mqtt(ontology_core::mqtt::MqttError::Refused(code))),
            _ => return Err(AcquireError::Mqtt(ontology_core::mqtt::MqttError::BadPacket)),
        }
        link.stream.write_all(&build_subscribe(1, &self.config.topics)?).await?;
        loop {
            match Self::next_packet(&mut link).await? {
                Packet::SubAck => break,
                // data may arrive early
                Packet::Publish { .. } | Packet::PingResp | Packet::Other(_) => continue,
                Packet::ConnAck { .. } => continue,
            }
        }
        Ok(link)
    }

    async fn collect(&mut self) -> Result<Vec<RawReading>, AcquireError> {
        if self.link.is_none() {
            self.link = Some(timeout(WAIT, self.connect()).await.map_err(|_| AcquireError::Timeout)??);
        }
        let window = Duration::from_millis(self.config.interval_ms);
        let name = self.config.name.clone();
        let link = self.link.as_mut().expect("link is set");
        let started = Instant::now();
        let mut readings = Vec::new();
        if link.last_ping.elapsed() > Duration::from_secs(KEEP_ALIVE as u64 / 2) {
            link.stream.write_all(&build_ping()).await?;
            link.last_ping = Instant::now();
        }
        loop {
            // drain what is buffered
            while let Some((packet, used)) = parse_packet(&link.buffer)? {
                link.buffer.drain(..used);
                if let Packet::Publish { topic, payload } = packet {
                    readings.push(RawReading {
                        source: name.clone(),
                        tag: topic,
                        value: payload_value(&payload),
                        timestamp_ms: now_ms(),
                    });
                }
            }
            let left = window.saturating_sub(started.elapsed());
            if left.is_zero() {
                break;
            }
            let mut chunk = [0u8; 2048];
            match timeout(left, link.stream.read(&mut chunk)).await {
                Ok(Ok(0)) => return Err(AcquireError::Closed),
                Ok(Ok(count)) => link.buffer.extend_from_slice(&chunk[..count]),
                Ok(Err(error)) => return Err(error.into()),
                Err(_) => break,
            }
        }
        Ok(readings)
    }
}

impl Source for MqttSource {
    fn name(&self) -> &str {
        &self.config.name
    }

    async fn poll(&mut self) -> Result<Vec<RawReading>, AcquireError> {
        let result = self.collect().await;
        // reconnect after any error
        if result.is_err() {
            self.link = None;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[test]
    fn payload_forms() {
        assert_eq!(payload_value(b" 21.5 "), RawValue::Float(21.5));
        assert_eq!(payload_value(b"ON"), RawValue::Bool(true));
        assert_eq!(payload_value(br#"{"value": 7.25, "unit":"bar"}"#), RawValue::Float(7.25));
        assert_eq!(payload_value(b"hello"), RawValue::Text("hello".to_string()));
    }

    // tiny broker, one client
    async fn fake_broker(connack_code: u8) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = vec![0u8; 512];
            // connect
            let _ = socket.read(&mut buffer).await.unwrap();
            socket.write_all(&[0x20, 0x02, 0x00, connack_code]).await.unwrap();
            if connack_code != 0 {
                return;
            }
            // subscribe
            let _ = socket.read(&mut buffer).await.unwrap();
            socket.write_all(&[0x90, 0x03, 0x00, 0x01, 0x00]).await.unwrap();
            for value in ["10.5", "11.5"] {
                let topic = b"plant/temp";
                let mut frame = vec![0x30, (2 + topic.len() + value.len()) as u8, 0, topic.len() as u8];
                frame.extend_from_slice(topic);
                frame.extend_from_slice(value.as_bytes());
                socket.write_all(&frame).await.unwrap();
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        });
        address
    }

    fn config(address: String) -> MqttConfig {
        MqttConfig {
            name: "broker".to_string(),
            address,
            client_id: "test".to_string(),
            topics: vec!["plant/#".to_string()],
            interval_ms: 300,
            username: None,
            password: None,
        }
    }

    #[tokio::test]
    async fn receives_published_values() {
        let address = fake_broker(0).await;
        let mut source = MqttSource::new(config(address));
        let readings = source.poll().await.unwrap();
        assert_eq!(readings.len(), 2);
        assert_eq!(readings[0].tag, "plant/temp");
        assert_eq!(readings[1].value, RawValue::Float(11.5));
    }

    #[tokio::test]
    async fn broker_refusal_is_reported() {
        let address = fake_broker(5).await;
        let mut source = MqttSource::new(config(address));
        assert!(source.poll().await.is_err());
    }

    #[tokio::test]
    async fn closed_port_is_reported() {
        let mut source = MqttSource::new(config("127.0.0.1:1".to_string()));
        assert!(source.poll().await.is_err());
    }
}
