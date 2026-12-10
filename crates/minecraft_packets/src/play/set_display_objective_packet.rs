use minecraft_protocol::prelude::*;

/// Sets the objective displayed in one of the scoreboard slots.
///
/// This packet is only required starting from 1.21.
#[derive(PacketOut)]
pub struct SetDisplayObjectivePacket {
    position: VarInt,
    objective_name: String,
}

impl SetDisplayObjectivePacket {
    /// Position 1 is the sidebar, the only slot a limbo server needs.
    pub fn sidebar(objective_name: &str) -> Self {
        Self {
            position: VarInt::from(1),
            objective_name: objective_name.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_display_objective_packet_v1_21() {
        let packet = SetDisplayObjectivePacket::sidebar("test");
        let mut writer = BinaryWriter::new();
        packet.encode(&mut writer, ProtocolVersion::V1_21).unwrap();
        let encoded_packet = writer.into_inner();
        assert_eq!(encoded_packet, vec![0x01, 0x04, b't', b'e', b's', b't']);
    }
}
