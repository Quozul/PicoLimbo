use minecraft_protocol::prelude::*;
use pico_nbt::Value as NbtValue;

/// Sets the score of an entry in a scoreboard objective.
///
/// This packet is only required starting from 1.21, the optional display name
/// and number format were added in 1.20.3.
#[derive(PacketOut)]
pub struct SetScorePacket {
    entity_name: String,
    objective_name: String,
    value: VarInt,
    #[protocol_version(min = V1_20_3)]
    display_name: Optional<NbtValue>,
    #[protocol_version(min = V1_20_3)]
    number_format: Optional<VarInt>,
}

impl SetScorePacket {
    /// Creates the score entry if it does not exist yet, or updates its value.
    /// Neither the display name nor the number format are overridden, the score is
    /// displayed as a plain number using the objective settings.
    pub fn set(entity_name: &str, objective_name: &str, value: i32) -> Self {
        Self {
            entity_name: entity_name.to_string(),
            objective_name: objective_name.to_string(),
            value: VarInt::from(value),
            display_name: Optional::None,
            number_format: Optional::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_score_packet_v1_21() {
        let packet = SetScorePacket::set("entry", "test", 42);
        let mut writer = BinaryWriter::new();
        packet.encode(&mut writer, ProtocolVersion::V1_21).unwrap();
        let encoded_packet = writer.into_inner();
        assert_eq!(
            encoded_packet,
            vec![
                0x05, b'e', b'n', b't', b'r', b'y', 0x04, b't', b'e', b's', b't', 0x2a, 0x00, 0x00
            ]
        );
    }
}
