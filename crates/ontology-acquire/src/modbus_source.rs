use crate::config::ModbusConfig;
use crate::source::{AcquireError, Source};
use ontology_core::modbus::{build_read_request, parse_read_response};
use ontology_core::{RawReading, RawValue};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(2);

pub struct ModbusSource {
    config: ModbusConfig,
    transaction: u16,
}

impl ModbusSource {
    pub fn new(config: ModbusConfig) -> Self {
        ModbusSource { config, transaction: 0 }
    }

    // one request and reply
    async fn read_registers(
        &mut self,
        stream: &mut TcpStream,
        start: u16,
        count: u16,
    ) -> Result<Vec<u16>, AcquireError> {
        self.transaction = self.transaction.wrapping_add(1);
        let request = build_read_request(self.transaction, self.config.unit_id, start, count);
        stream.write_all(&request).await?;

        let mut header = [0u8; 6];
        stream.read_exact(&mut header).await?;
        let length = u16::from_be_bytes([header[4], header[5]]) as usize;
        if length < 3 || length > 260 {
            return Err(AcquireError::BadFrame(length));
        }
        let mut body = vec![0u8; length];
        stream.read_exact(&mut body).await?;

        let mut frame = header.to_vec();
        frame.extend_from_slice(&body);
        Ok(parse_read_response(&frame)?)
    }

    async fn poll_once(&mut self) -> Result<Vec<RawReading>, AcquireError> {
        let mut stream = TcpStream::connect(&self.config.address).await?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|time| time.as_millis() as u64).unwrap_or(0);

        let mut readings = Vec::new();
        let points = self.config.points.clone();
        for point in points {
            let registers = self.read_registers(&mut stream, point.start, point.count).await?;
            readings.push(RawReading {
                source: self.config.name.clone(),
                tag: point.tag,
                value: RawValue::Registers(registers),
                timestamp_ms: now,
            });
        }
        Ok(readings)
    }
}

impl Source for ModbusSource {
    fn name(&self) -> &str {
        &self.config.name
    }

    async fn poll(&mut self) -> Result<Vec<RawReading>, AcquireError> {
        match timeout(WAIT, self.poll_once()).await {
            Ok(result) => result,
            Err(_) => Err(AcquireError::Timeout),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ModbusPointConfig;
    use tokio::net::TcpListener;

    // fake device, value is start address
    async fn fake_device(exception: bool) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        tokio::spawn(async move {
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                tokio::spawn(async move {
                    let mut request = [0u8; 12];
                    while socket.read_exact(&mut request).await.is_ok() {
                        let start = u16::from_be_bytes([request[8], request[9]]);
                        let count = u16::from_be_bytes([request[10], request[11]]);
                        let mut reply = vec![request[0], request[1], 0, 0];
                        if exception {
                            reply.extend_from_slice(&[0, 3, request[6], 0x83, 2]);
                        } else {
                            let length = 3 + 2 * count;
                            reply.extend_from_slice(&length.to_be_bytes());
                            reply.extend_from_slice(&[request[6], 3, (2 * count) as u8]);
                            for offset in 0..count {
                                reply.extend_from_slice(&(start + offset).to_be_bytes());
                            }
                        }
                        socket.write_all(&reply).await.unwrap();
                    }
                });
            }
        });
        address
    }

    fn config(address: String) -> ModbusConfig {
        ModbusConfig {
            name: "plc1".to_string(),
            address,
            unit_id: 1,
            interval_ms: 100,
            points: vec![
                ModbusPointConfig { tag: "Filler1_Temp_PV".to_string(), start: 100, count: 1 },
                ModbusPointConfig { tag: "Filler1_GoodCount".to_string(), start: 200, count: 2 },
            ],
        }
    }

    #[tokio::test]
    async fn reads_every_point() {
        let address = fake_device(false).await;
        let mut source = ModbusSource::new(config(address));
        let readings = source.poll().await.unwrap();
        assert_eq!(readings.len(), 2);
        assert_eq!(readings[0].value, RawValue::Registers(vec![100]));
        assert_eq!(readings[1].value, RawValue::Registers(vec![200, 201]));
        assert_eq!(readings[0].source, "plc1");
    }

    #[tokio::test]
    async fn reports_device_exception() {
        let address = fake_device(true).await;
        let mut source = ModbusSource::new(config(address));
        let result = source.poll().await;
        assert!(matches!(result, Err(AcquireError::Modbus(_))));
    }

    #[tokio::test]
    async fn reports_connection_refused() {
        let mut source = ModbusSource::new(config("127.0.0.1:1".to_string()));
        assert!(matches!(source.poll().await, Err(AcquireError::Io(_))));
    }
}
