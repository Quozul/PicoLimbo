use minecraft_protocol::prelude::*;
use pico_nbt::Value as NbtValue;
use pico_text_component::prelude::Component;

/// Creates or updates a scoreboard objective.
///
/// This packet is only required starting from 1.21, the objective type field
/// was added in 1.20.3 and only integers are supported for now.
#[derive(PacketOut)]
pub struct SetObjectivePacket {
    objective_name: String,
    mode: i8,
    display_name: Component,
    #[protocol_version(min = V1_20_3)]
    objective_type: VarInt,
    #[protocol_version(min = V1_20_3)]
    number_format: Optional<NbtValue>,
}

impl SetObjectivePacket {
    /// Mode 0 creates the objective, the render type is set to `integer`.
    pub fn create(objective_name: &str, display_name: &Component) -> Self {
        Self {
            objective_name: objective_name.to_string(),
            mode: 0,
            display_name: display_name.clone(),
            objective_type: VarInt::from(0),
            number_format: Optional::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_objective_packet_v1_21() {
        let packet = SetObjectivePacket::create("test", &Component::new("Title"));
        let mut writer = BinaryWriter::new();
        packet.encode(&mut writer, ProtocolVersion::V1_21).unwrap();
        let encoded_packet = writer.into_inner();
        assert_eq!(encoded_packet[0..6], [0x04, b't', b'e', b's', b't', 0x00]);
        assert_eq!(encoded_packet[encoded_packet.len() - 1], 0x00);
    }
}
