use ontology_core::modbus::ModbusError;
use ontology_core::mqtt::MqttError;
use ontology_core::RawReading;
use std::future::Future;

#[derive(Debug, thiserror::Error)]
pub enum AcquireError {
    #[error("network error: {0}")]
    Io(#[from] std::io::Error),
    #[error("device did not answer in time")]
    Timeout,
    #[error("bad frame length {0}")]
    BadFrame(usize),
    #[error("modbus error: {0}")]
    Modbus(#[from] ModbusError),
    #[error("mqtt error: {0}")]
    Mqtt(#[from] MqttError),
    #[error("connection closed by peer")]
    Closed,
}

// one place data comes from
pub trait Source {
    fn name(&self) -> &str;
    fn poll(&mut self) -> impl Future<Output = Result<Vec<RawReading>, AcquireError>> + Send;
}

impl Source for crate::config::AnySource {
    fn name(&self) -> &str {
        match self {
            crate::config::AnySource::Modbus(source) => source.name(),
            crate::config::AnySource::Mqtt(source) => source.name(),
            crate::config::AnySource::Sim(source) => source.name(),
        }
    }

    async fn poll(&mut self) -> Result<Vec<RawReading>, AcquireError> {
        match self {
            crate::config::AnySource::Modbus(source) => source.poll().await,
            crate::config::AnySource::Mqtt(source) => source.poll().await,
            crate::config::AnySource::Sim(source) => source.poll().await,
        }
    }
}
