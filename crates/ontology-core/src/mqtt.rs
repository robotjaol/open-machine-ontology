// mqtt 3.1.1 packets

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum MqttError {
    #[error("connection refused, code {0}")]
    Refused(u8),
    #[error("bad packet")]
    BadPacket,
    #[error("text too long")]
    TooLong,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Packet {
    ConnAck { code: u8 },
    SubAck,
    Publish { topic: String, payload: Vec<u8> },
    PingResp,
    Other(u8),
}

fn push_text(out: &mut Vec<u8>, text: &str) -> Result<(), MqttError> {
    if text.len() > u16::MAX as usize {
        return Err(MqttError::TooLong);
    }
    out.extend_from_slice(&(text.len() as u16).to_be_bytes());
    out.extend_from_slice(text.as_bytes());
    Ok(())
}

// variable length number
fn push_length(out: &mut Vec<u8>, mut length: usize) {
    loop {
        let mut byte = (length % 128) as u8;
        length /= 128;
        if length > 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if length == 0 {
            break;
        }
    }
}

fn wrap(first: u8, body: Vec<u8>) -> Vec<u8> {
    let mut frame = vec![first];
    push_length(&mut frame, body.len());
    frame.extend(body);
    frame
}

pub fn build_connect(
    client_id: &str,
    keep_alive_s: u16,
    login: Option<(&str, &str)>,
) -> Result<Vec<u8>, MqttError> {
    let mut body = Vec::new();
    push_text(&mut body, "MQTT")?;
    body.push(4);
    // clean session, optional login
    body.push(if login.is_some() { 0xC2 } else { 0x02 });
    body.extend_from_slice(&keep_alive_s.to_be_bytes());
    push_text(&mut body, client_id)?;
    if let Some((user, password)) = login {
        push_text(&mut body, user)?;
        push_text(&mut body, password)?;
    }
    Ok(wrap(0x10, body))
}

pub fn build_subscribe(packet_id: u16, topics: &[String]) -> Result<Vec<u8>, MqttError> {
    let mut body = Vec::new();
    body.extend_from_slice(&packet_id.to_be_bytes());
    for topic in topics {
        push_text(&mut body, topic)?;
        // qos zero
        body.push(0);
    }
    Ok(wrap(0x82, body))
}

pub fn build_ping() -> Vec<u8> {
    vec![0xC0, 0x00]
}

// first packet in buffer
pub fn parse_packet(buffer: &[u8]) -> Result<Option<(Packet, usize)>, MqttError> {
    if buffer.len() < 2 {
        return Ok(None);
    }
    let first = buffer[0];
    let mut length = 0usize;
    let mut multiplier = 1usize;
    let mut index = 1;
    loop {
        if index >= buffer.len() {
            return Ok(None);
        }
        let byte = buffer[index];
        length += (byte & 0x7F) as usize * multiplier;
        index += 1;
        if byte & 0x80 == 0 {
            break;
        }
        multiplier *= 128;
        if multiplier > 128 * 128 * 128 {
            return Err(MqttError::BadPacket);
        }
    }
    if buffer.len() < index + length {
        return Ok(None);
    }
    let body = &buffer[index..index + length];
    let total = index + length;
    let packet = match first >> 4 {
        2 => {
            if body.len() < 2 {
                return Err(MqttError::BadPacket);
            }
            Packet::ConnAck { code: body[1] }
        }
        9 => Packet::SubAck,
        13 => Packet::PingResp,
        3 => parse_publish(first, body)?,
        other => Packet::Other(other),
    };
    Ok(Some((packet, total)))
}

fn parse_publish(first: u8, body: &[u8]) -> Result<Packet, MqttError> {
    if body.len() < 2 {
        return Err(MqttError::BadPacket);
    }
    let topic_length = u16::from_be_bytes([body[0], body[1]]) as usize;
    let mut start = 2 + topic_length;
    if body.len() < start {
        return Err(MqttError::BadPacket);
    }
    let topic = String::from_utf8_lossy(&body[2..start]).to_string();
    // qos above zero has an id
    if (first >> 1) & 0x03 > 0 {
        start += 2;
    }
    if body.len() < start {
        return Err(MqttError::BadPacket);
    }
    Ok(Packet::Publish {
        topic,
        payload: body[start..].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connect_has_protocol_name() {
        let frame = build_connect("gw", 60, None).unwrap();
        assert_eq!(frame[0], 0x10);
        assert_eq!(&frame[4..8], b"MQTT");
        assert_eq!(&frame[frame.len() - 2..], b"gw");
    }

    #[test]
    fn connect_with_login_sets_flags() {
        let frame = build_connect("gw", 60, Some(("user", "pw"))).unwrap();
        assert_eq!(frame[9], 0xC2);
        assert!(frame.ends_with(b"pw"));
    }

    #[test]
    fn subscribe_lists_topics() {
        let frame = build_subscribe(1, &["a/b".to_string(), "c".to_string()]).unwrap();
        assert_eq!(frame[0], 0x82);
        assert_eq!(frame.len(), 2 + 2 + (2 + 3 + 1) + (2 + 1 + 1));
    }

    #[test]
    fn connack_code_is_read() {
        let (packet, used) = parse_packet(&[0x20, 0x02, 0x00, 0x05]).unwrap().unwrap();
        assert_eq!(packet, Packet::ConnAck { code: 5 });
        assert_eq!(used, 4);
    }

    #[test]
    fn publish_gives_topic_and_payload() {
        let mut frame = vec![0x30, 9, 0, 3];
        frame.extend_from_slice(b"t/1");
        frame.extend_from_slice(b"21.5");
        let (packet, used) = parse_packet(&frame).unwrap().unwrap();
        assert_eq!(
            packet,
            Packet::Publish {
                topic: "t/1".to_string(),
                payload: b"21.5".to_vec()
            }
        );
        assert_eq!(used, frame.len());
    }

    #[test]
    fn qos_one_skips_packet_id() {
        let mut frame = vec![0x32, 8, 0, 1, b't', 0, 7];
        frame.extend_from_slice(b"abc");
        let (packet, _) = parse_packet(&frame).unwrap().unwrap();
        assert_eq!(
            packet,
            Packet::Publish {
                topic: "t".to_string(),
                payload: b"abc".to_vec()
            }
        );
    }

    #[test]
    fn partial_frame_waits() {
        assert_eq!(parse_packet(&[0x30, 9, 0, 3, b't']).unwrap(), None);
        assert_eq!(parse_packet(&[0x30]).unwrap(), None);
    }

    #[test]
    fn two_packets_parse_one_at_a_time() {
        let data = [0xD0, 0x00, 0x90, 0x03, 0, 1, 0];
        let (first, used) = parse_packet(&data).unwrap().unwrap();
        assert_eq!(first, Packet::PingResp);
        let (second, _) = parse_packet(&data[used..]).unwrap().unwrap();
        assert_eq!(second, Packet::SubAck);
    }

    #[test]
    fn long_length_uses_two_bytes() {
        let mut out = Vec::new();
        push_length(&mut out, 321);
        assert_eq!(out, vec![0xC1, 0x02]);
    }

    #[test]
    fn broken_publish_is_error() {
        assert_eq!(parse_packet(&[0x30, 1, 0xFF]), Err(MqttError::BadPacket));
    }
}
