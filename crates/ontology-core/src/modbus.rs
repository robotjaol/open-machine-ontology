// modbus tcp frames

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ModbusError {
    #[error("frame too short")]
    TooShort,
    #[error("length field mismatch")]
    BadLength,
    #[error("unexpected function {0}")]
    BadFunction(u8),
    #[error("device exception {0}")]
    Exception(u8),
}

// read holding registers request
pub fn build_read_request(transaction_id: u16, unit_id: u8, start: u16, count: u16) -> Vec<u8> {
    let mut frame = Vec::with_capacity(12);
    frame.extend_from_slice(&transaction_id.to_be_bytes());
    frame.extend_from_slice(&0u16.to_be_bytes());
    frame.extend_from_slice(&6u16.to_be_bytes());
    frame.push(unit_id);
    frame.push(3);
    frame.extend_from_slice(&start.to_be_bytes());
    frame.extend_from_slice(&count.to_be_bytes());
    frame
}

// read holding registers reply
pub fn parse_read_response(frame: &[u8]) -> Result<Vec<u16>, ModbusError> {
    if frame.len() < 9 {
        return Err(ModbusError::TooShort);
    }
    let length_field = u16::from_be_bytes([frame[4], frame[5]]) as usize;
    if frame.len() != 6 + length_field {
        return Err(ModbusError::BadLength);
    }
    let function = frame[7];
    if function == 0x83 {
        return Err(ModbusError::Exception(frame[8]));
    }
    if function != 3 {
        return Err(ModbusError::BadFunction(function));
    }
    let byte_count = frame[8] as usize;
    if byte_count % 2 != 0 || frame.len() != 9 + byte_count {
        return Err(ModbusError::BadLength);
    }
    let mut registers = Vec::new();
    for pair in frame[9..].chunks(2) {
        registers.push(u16::from_be_bytes([pair[0], pair[1]]));
    }
    Ok(registers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_is_twelve_bytes() {
        let frame = build_read_request(1, 1, 100, 2);
        assert_eq!(frame.len(), 12);
        assert_eq!(frame[7], 3);
        assert_eq!(&frame[8..10], &[0, 100]);
    }

    #[test]
    fn parse_two_registers() {
        let frame = [0, 1, 0, 0, 0, 7, 1, 3, 4, 0x01, 0x2C, 0x00, 0x0A];
        assert_eq!(parse_read_response(&frame), Ok(vec![300, 10]));
    }

    #[test]
    fn parse_exception() {
        let frame = [0, 1, 0, 0, 0, 3, 1, 0x83, 2];
        assert_eq!(parse_read_response(&frame), Err(ModbusError::Exception(2)));
    }

    #[test]
    fn short_frame_fails() {
        assert_eq!(parse_read_response(&[0, 1, 0]), Err(ModbusError::TooShort));
    }

    #[test]
    fn wrong_length_fails() {
        let frame = [0, 1, 0, 0, 0, 9, 1, 3, 4, 0, 1, 0, 2];
        assert_eq!(parse_read_response(&frame), Err(ModbusError::BadLength));
    }
}
