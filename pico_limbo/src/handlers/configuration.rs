use crate::handlers::play::fetch_minecraft_profile::fetch_minecraft_profile;
use crate::handlers::play::send_chunks_circularly::{CircularChunkPacketIterator, SpiralIterator};
use crate::registry_provider::{DEFAULT_REGISTRY_PROVIDER_MODE, load_registry_provider};
use crate::server::batch::Batch;
use crate::server::client_state::ClientState;
use crate::server::game_mode::GameMode;
use crate::server::packet_handler::{PacketHandler, PacketHandlerError};
use crate::server::packet_registry::PacketRegistry;
use crate::server_brand::SERVER_BRAND;
use crate::server_state::{
    ServerCommand, ServerState, TabList, Title, TitleType, resolve_placeholders,
};
use minecraft_packets::configuration::acknowledge_finish_configuration_packet::AcknowledgeConfigurationPacket;
use minecraft_packets::login::Property;
use minecraft_packets::play::boss_bar_packet::BossBarPacket;
use minecraft_packets::play::client_bound_player_abilities_packet::ClientBoundPlayerAbilitiesPacket;
use minecraft_packets::play::client_bound_plugin_message_packet::PlayClientBoundPluginMessagePacket;
use minecraft_packets::play::commands_packet::{
    Command, CommandArgument, CommandsPacket, StringBehavior,
};
use minecraft_packets::play::game_event_packet::GameEventPacket;
use minecraft_packets::play::legacy_chat_message_packet::LegacyChatMessagePacket;
use minecraft_packets::play::legacy_set_title_packet::LegacySetTitlePacket;
use minecraft_packets::play::login_packet::LoginPacket;
use minecraft_packets::play::player_info_update_packet::PlayerInfoUpdatePacket;
use minecraft_packets::play::set_action_bar_text_packet::SetActionBarTextPacket;
use minecraft_packets::play::set_chunk_cache_center_packet::SetCenterChunkPacket;
use minecraft_packets::play::set_default_spawn_position_packet::SetDefaultSpawnPositionPacket;
use minecraft_packets::play::set_display_objective_packet::SetDisplayObjectivePacket;
use minecraft_packets::play::set_entity_data_packet::SetEntityMetadataPacket;
use minecraft_packets::play::set_objective_packet::SetObjectivePacket;
use minecraft_packets::play::set_score_packet::SetScorePacket;
use minecraft_packets::play::set_subtitle_text_packet::SetSubtitleTextPacket;
use minecraft_packets::play::set_title_text_packet::SetTitleTextPacket;
use minecraft_packets::play::set_titles_animation::SetTitlesAnimationPacket;
use minecraft_packets::play::synchronize_player_position_packet::SynchronizePlayerPositionPacket;
use minecraft_packets::play::system_chat_message_packet::SystemChatMessagePacket;
use minecraft_packets::play::tab_list_packet::TabListPacket;
use minecraft_packets::play::update_light_packet::UpdateLightPacket;
use minecraft_packets::play::update_time_packet::UpdateTimePacket;
use minecraft_protocol::prelude::{Dimension as ProtocolDimension, ProtocolVersion, State};
use pico_registries::Identifier;
use pico_registries::registry_provider::{Dimension as RegistryDimension, DimensionInfo};
use pico_structures::prelude::SchematicError;
use pico_text_component::prelude::{Component, parse_mini_message};
use std::num::TryFromIntError;

impl PacketHandler for AcknowledgeConfigurationPacket {
    fn handle(
        &self,
        client_state: &mut ClientState,
        server_state: &ServerState,
    ) -> Result<Batch, PacketHandlerError> {
        let mut batch = Batch::new();
        send_play_packets(&mut batch, client_state, server_state)?;
        Ok(batch)
    }
}

fn build_login_packet(
    protocol_version: ProtocolVersion,
    spawn_dimension: ProtocolDimension,
) -> Result<LoginPacket, PacketHandlerError> {
    let registry_provider =
        load_registry_provider(protocol_version, &DEFAULT_REGISTRY_PROVIDER_MODE)?;
    if protocol_version.between_inclusive(ProtocolVersion::V1_7_2, ProtocolVersion::V1_15_2) {
        Ok(LoginPacket::with_dimension_pre_v1_16(spawn_dimension))
    } else if protocol_version.between_inclusive(ProtocolVersion::V1_16, ProtocolVersion::V1_16_1)
        || protocol_version.between_inclusive(ProtocolVersion::V1_19, ProtocolVersion::V1_20)
    {
        let registry_codec = registry_provider.get_registry_codec_v1_16()?;
        Ok(LoginPacket::with_registry_codec(
            spawn_dimension,
            registry_codec,
        ))
    } else if protocol_version.between_inclusive(ProtocolVersion::V1_16_2, ProtocolVersion::V1_18_2)
    {
        let registry_codec = registry_provider.get_registry_codec_v1_16()?;
        let dimension_codec = registry_provider
            .get_dimension_codec_v1_16_2(to_registry_dimension(spawn_dimension))?;
        Ok(LoginPacket::with_dimension_codec(
            spawn_dimension,
            registry_codec,
            dimension_codec,
        ))
    } else if protocol_version.between_inclusive(ProtocolVersion::V1_20_2, ProtocolVersion::V1_20_3)
    {
        Ok(LoginPacket::with_dimension_post_v1_20_2(spawn_dimension))
    } else if protocol_version.is_after_inclusive(ProtocolVersion::V1_20_5) {
        let dimension_type =
            registry_provider.get_dimension_info(to_registry_dimension(spawn_dimension))?;
        Ok(LoginPacket::with_dimension_index(
            spawn_dimension,
            i32::try_from(dimension_type.protocol_id)?,
        ))
    } else {
        Err(PacketHandlerError::invalid_state(&format!(
            "Cannot build login packet for version {protocol_version}",
        )))
    }
}

const fn to_registry_dimension(protocol_dimension: ProtocolDimension) -> RegistryDimension {
    match protocol_dimension {
        ProtocolDimension::Overworld => RegistryDimension::Overworld,
        ProtocolDimension::Nether => RegistryDimension::Nether,
        ProtocolDimension::End => RegistryDimension::End,
    }
}

const F64_CONVERSION_FAILED: &str = "Conversion failed: Invalid or out-of-range float";

fn safe_f64_to_i32(f: f64) -> Option<i32> {
    if f.is_finite() && f >= f64::from(i32::MIN) && f <= f64::from(i32::MAX) {
        #[allow(clippy::cast_possible_truncation)]
        Some(f as i32)
    } else {
        None
    }
}

fn world_position_to_chunk_position(
    position: (f64, f64),
) -> Result<(i32, i32), PacketHandlerError> {
    let chunk_x = safe_f64_to_i32((position.0 / 16.0).floor())
        .ok_or_else(|| PacketHandlerError::invalid_state(F64_CONVERSION_FAILED))?;
    let chunk_z = safe_f64_to_i32((position.1 / 16.0).floor())
        .ok_or_else(|| PacketHandlerError::invalid_state(F64_CONVERSION_FAILED))?;
    Ok((chunk_x, chunk_z))
}

impl From<SchematicError> for PacketHandlerError {
    fn from(value: SchematicError) -> Self {
        Self::Custom(value.to_string())
    }
}

pub fn send_play_packets(
    batch: &mut Batch,
    client_state: &mut ClientState,
    server_state: &ServerState,
) -> Result<(), PacketHandlerError> {
    batch.queue_both_state_change(State::Play);
    let protocol_version = client_state.protocol_version();
    let view_distance = server_state.view_distance();
    let dimension = server_state.spawn_dimension();
    let reduced_debug_info = server_state.reduced_debug_info();

    let game_mode = {
        let expected_game_mode = server_state.game_mode();
        let is_spectator = expected_game_mode == GameMode::Spectator;

        if protocol_version.is_before_inclusive(ProtocolVersion::V1_7_6) && is_spectator {
            GameMode::Creative
        } else {
            expected_game_mode
        }
    };

    let packet = build_login_packet(protocol_version, dimension)?
        .set_game_mode(
            protocol_version,
            game_mode.value(),
            server_state.is_hardcore(),
        )
        .set_view_distance(view_distance)
        .set_reduced_debug_info(reduced_debug_info);
    batch.queue(|| PacketRegistry::Login(Box::new(packet)));

    let is_flying = game_mode == GameMode::Spectator;
    let fly = server_state.fly();
    let allow_flying = fly.allow_flight || is_flying;
    let packet = ClientBoundPlayerAbilitiesPacket::builder()
        .allow_flying(allow_flying)
        .creative(game_mode == GameMode::Creative)
        .flying(fly.flying || is_flying)
        .flying_speed(fly.flying_speed)
        .build();
    batch.queue(|| PacketRegistry::ClientBoundPlayerAbilities(packet));
    client_state.set_is_flight_allowed(allow_flying);
    client_state.set_is_flying(is_flying);

    let (x, y, z) = server_state.spawn_position();
    if protocol_version.is_after_inclusive(ProtocolVersion::V1_19) {
        // Send Set Default Spawn Position
        let packet = SetDefaultSpawnPositionPacket::new(dimension, x, y, z);
        batch.queue(|| PacketRegistry::SetDefaultSpawnPosition(packet));
    }

    // Send Synchronize Player Position
    let (yaw, pitch) = server_state.spawn_rotation();
    let packet = SynchronizePlayerPositionPacket::new(x, y, z, yaw, pitch);
    batch.queue(|| PacketRegistry::SynchronizePlayerPosition(packet));
    client_state.set_feet_position(y);

    if protocol_version.is_after_inclusive(ProtocolVersion::V1_13) {
        send_commands_packet(batch, protocol_version, server_state);
    }

    // The brand is not visible for clients prior to 1.13, no need to send it
    // The brand is sent during the configuration state after 1.20.2 included
    if protocol_version.between_inclusive(ProtocolVersion::V1_13, ProtocolVersion::V1_20) {
        let packet = PlayClientBoundPluginMessagePacket::brand(SERVER_BRAND);
        batch.queue(|| PacketRegistry::PlayClientBoundPluginMessage(packet));
    }

    if let Some(component) = server_state.welcome_message() {
        send_message(batch, component, protocol_version);
    }

    let ticks = server_state.time_world_ticks();
    let lock_time = server_state.is_time_locked();
    let packet = UpdateTimePacket::new(ticks, !lock_time);
    batch.queue(|| PacketRegistry::UpdateTime(packet));

    if protocol_version.is_after_inclusive(ProtocolVersion::V1_8) {
        send_action_bar_packet(batch, server_state, protocol_version);
        send_skin_packets(batch, client_state, server_state);
        send_tab_list_packets(batch, server_state);
        send_title_text_packets(batch, server_state, protocol_version);
    }
    if protocol_version.is_after_inclusive(ProtocolVersion::V1_9) {
        send_boss_bar_packets(batch, server_state);
    }

    if protocol_version.is_after_inclusive(ProtocolVersion::V1_21) {
        send_scoreboard_packets(batch, server_state);
    }

    if protocol_version.is_after_inclusive(ProtocolVersion::V1_13) {
        send_world(batch, protocol_version, server_state)?;
    }
    Ok(())
}

fn send_tab_list_packets(batch: &mut Batch, server_state: &ServerState) {
    if let Some(TabList { header, footer }) = server_state.tab_list() {
        let packet = TabListPacket::new(header, footer);
        batch.queue(|| PacketRegistry::TabList(packet));
    }
}

fn send_boss_bar_packets(batch: &mut Batch, server_state: &ServerState) {
    if let Some(boss_bar) = server_state.boss_bar() {
        let packet = BossBarPacket::add(
            &boss_bar.title,
            boss_bar.health,
            boss_bar.color,
            boss_bar.division,
        );
        batch.queue(|| PacketRegistry::BossBar(packet));
    }
}

const SCOREBOARD_OBJECTIVE_NAME: &str = "picolimbo";

fn send_scoreboard_packets(batch: &mut Batch, server_state: &ServerState) {
    let Some(scoreboard) = server_state.scoreboard() else {
        return;
    };

    let packet = SetObjectivePacket::create(SCOREBOARD_OBJECTIVE_NAME, &scoreboard.title);
    batch.queue(|| PacketRegistry::SetObjective(packet));
    let packet = SetDisplayObjectivePacket::sidebar(SCOREBOARD_OBJECTIVE_NAME);
    batch.queue(|| PacketRegistry::SetDisplayObjective(packet));

    let online_players = server_state.online_players();
    let max_players = server_state.max_players();
    let line_count = scoreboard.lines.len();
    for (index, line) in scoreboard.lines.iter().enumerate() {
        let content = resolve_placeholders(line, online_players, max_players);
        let Ok(component) = parse_mini_message(&content) else {
            continue;
        };
        // Score holders are unique identifiers: two identical lines would be merged
        // into a single score, invisible reset codes tell duplicates apart.
        let mut entity_name = component.to_legacy_text();
        for _ in 0..index {
            entity_name.push_str("\u{a7}r");
        }
        let value = i32::try_from(line_count - index).unwrap_or(i32::MAX);
        batch.queue(move || {
            PacketRegistry::SetScore(SetScorePacket::set(
                &entity_name,
                SCOREBOARD_OBJECTIVE_NAME,
                value,
            ))
        });
    }
}

fn send_title_text_packets(
    batch: &mut Batch,
    server_state: &ServerState,
    protocol_version: ProtocolVersion,
) {
    if let Some(Title {
        content,
        fade_in,
        stay,
        fade_out,
    }) = server_state.title()
    {
        if protocol_version.is_after_inclusive(ProtocolVersion::V1_17) {
            let animation_packet = SetTitlesAnimationPacket::new(*fade_in, *stay, *fade_out);
            batch.queue(|| PacketRegistry::SetTitlesAnimation(animation_packet));

            match content {
                TitleType::Title(title) => {
                    let title_packet = SetTitleTextPacket::new(title);
                    batch.queue(|| PacketRegistry::SetTitleText(title_packet));
                }
                TitleType::Subtitle(subtitle) => {
                    let subtitle_packet = SetSubtitleTextPacket::new(subtitle);
                    batch.queue(|| PacketRegistry::SetSubtitleText(subtitle_packet));
                }
                TitleType::Both { title, subtitle } => {
                    let title_packet = SetTitleTextPacket::new(title);
                    batch.queue(|| PacketRegistry::SetTitleText(title_packet));
                    let subtitle_packet = SetSubtitleTextPacket::new(subtitle);
                    batch.queue(|| PacketRegistry::SetSubtitleText(subtitle_packet));
                }
            }
        } else {
            let animation_packet = LegacySetTitlePacket::set_animation(*fade_in, *stay, *fade_out);
            batch.queue(|| PacketRegistry::LegacySetTitle(animation_packet));

            match content {
                TitleType::Title(title) => {
                    let title_packet = LegacySetTitlePacket::set_title(title);
                    batch.queue(|| PacketRegistry::LegacySetTitle(title_packet));
                }
                TitleType::Subtitle(subtitle) => {
                    let subtitle_packet = LegacySetTitlePacket::set_subtitle(subtitle);
                    batch.queue(|| PacketRegistry::LegacySetTitle(subtitle_packet));
                }
                TitleType::Both { title, subtitle } => {
                    let title_packet = LegacySetTitlePacket::set_title(title);
                    batch.queue(|| PacketRegistry::LegacySetTitle(title_packet));
                    let subtitle_packet = LegacySetTitlePacket::set_subtitle(subtitle);
                    batch.queue(|| PacketRegistry::LegacySetTitle(subtitle_packet));
                }
            }
        }
    }
}

fn send_action_bar_packet(
    batch: &mut Batch,
    server_state: &ServerState,
    protocol_version: ProtocolVersion,
) {
    if let Some(action_bar) = server_state.action_bar() {
        if protocol_version.is_after_inclusive(ProtocolVersion::V1_17) {
            let packet = SetActionBarTextPacket::new(action_bar);
            batch.queue(|| PacketRegistry::SetActionBarText(packet));
        } else if protocol_version.is_after_inclusive(ProtocolVersion::V1_11) {
            let packet = LegacySetTitlePacket::action_bar(action_bar);
            batch.queue(|| PacketRegistry::LegacySetTitle(packet));
        } else {
            let packet = LegacyChatMessagePacket::game_info(action_bar);
            batch.queue(|| PacketRegistry::LegacyChatMessage(packet));
        }
    }
}

fn send_skin_packets(batch: &mut Batch, client_state: &ClientState, server_state: &ServerState) {
    let fetch_player_skins = server_state.fetch_player_skins();
    let is_player_listed = server_state.is_player_listed();
    let unique_id = client_state.get_unique_id();
    let protocol_version = client_state.protocol_version();

    // The skin doesn't render before 1.14, probably because there is no world?
    // However, it does render in 1.8, indicated that the packet is well implemented
    // For 1.7.x, it seems like the skin is not sent in this packet
    if protocol_version.is_after_inclusive(ProtocolVersion::V1_8) && !unique_id.is_nil() {
        let username = client_state.get_username();
        let textures = client_state.get_textures();

        batch.queue_async(move || async move {
            let textures: Option<Property> = if textures.is_some() {
                textures
            } else if fetch_player_skins {
                fetch_minecraft_profile(unique_id)
                    .await
                    .ok()
                    .and_then(|profile| profile.try_get_textures())
                    .map(|profile_property| {
                        let textures: Property = profile_property.into();
                        textures
                    })
            } else {
                None
            };

            let packet = if let Some(textures) = textures {
                PlayerInfoUpdatePacket::skin(username, unique_id, textures, is_player_listed)
            } else {
                PlayerInfoUpdatePacket::skinless(username, unique_id, is_player_listed)
            };
            PacketRegistry::PlayerInfoUpdate(packet)
        });
    }

    // There are no skin layers before 1.8 so no need to send this packet
    if protocol_version.is_after_inclusive(ProtocolVersion::V1_8) {
        let packet = SetEntityMetadataPacket::skin_layers(1);
        batch.queue(|| PacketRegistry::SetEntityMetadata(packet));
    }
}

fn send_commands_packet(
    batch: &mut Batch,
    protocol_version: ProtocolVersion,
    server_state: &ServerState,
) {
    let mut commands = vec![];
    if let ServerCommand::Enabled { alias } = server_state.server_commands().spawn() {
        commands.push(Command::no_arguments(alias));
    }
    if let ServerCommand::Enabled { alias } = server_state.server_commands().fly() {
        commands.push(Command::no_arguments(alias));
    }
    if let ServerCommand::Enabled { alias } = server_state.server_commands().fly_speed() {
        commands.push(Command::new(
            alias,
            vec![CommandArgument::float("speed", 0.0, 1.0)],
        ));
    }
    if protocol_version.is_after_inclusive(ProtocolVersion::V1_20_5)
        && let ServerCommand::Enabled { alias } = server_state.server_commands().transfer()
    {
        commands.push(Command::with_required_arguments(
            alias,
            vec![
                CommandArgument::string("hostname", StringBehavior::SingleWord),
                CommandArgument::integer("port", 0, 65535),
            ],
            1,
        ));
    }
    let packet = CommandsPacket::new(commands);
    batch.queue(|| PacketRegistry::Commands(packet));
}

pub fn send_message(batch: &mut Batch, component: &Component, protocol_version: ProtocolVersion) {
    if protocol_version.is_after_inclusive(ProtocolVersion::V1_19) {
        let packet = SystemChatMessagePacket::component(component);
        batch.queue(|| PacketRegistry::SystemChatMessage(packet));
    } else {
        let packet = LegacyChatMessagePacket::system(component);
        batch.queue(|| PacketRegistry::LegacyChatMessage(packet));
    }
}

fn send_world(
    batch: &mut Batch,
    protocol_version: ProtocolVersion,
    server_state: &ServerState,
) -> Result<(), PacketHandlerError> {
    let view_distance = server_state.view_distance();
    let dimension = server_state.spawn_dimension();
    let (x, _, z) = server_state.spawn_position();
    let registry_provider =
        load_registry_provider(protocol_version, &DEFAULT_REGISTRY_PROVIDER_MODE)?;

    if protocol_version.is_after_inclusive(ProtocolVersion::V1_20_3) {
        // Send Game Event
        let packet = GameEventPacket::start_waiting_for_chunks(0.0);
        batch.queue(|| PacketRegistry::GameEvent(packet));
    }

    let center_chunk = world_position_to_chunk_position((x, z))?;
    if protocol_version.is_after_inclusive(ProtocolVersion::V1_19) {
        let packet = SetCenterChunkPacket::new(center_chunk.0, center_chunk.1);
        batch.queue(|| PacketRegistry::SetCenterChunk(packet));
    }

    // Send Chunk Data and Update Light
    let biome_id = registry_provider
        .get_biome_protocol_id(&Identifier::vanilla_unchecked("plains"))
        .unwrap_or(1); // Plains biome ID is 1 before 1.13

    let dimension_info = if protocol_version.is_after_inclusive(ProtocolVersion::V1_16) {
        registry_provider.get_dimension_info(to_registry_dimension(dimension))?
    } else {
        DimensionInfo::new_legacy(dimension.legacy_i8(), dimension.identifier())
    };

    let chunk_data_iter = CircularChunkPacketIterator::new(
        center_chunk,
        view_distance,
        server_state.world(),
        i32::try_from(biome_id)?,
        &dimension_info,
        protocol_version,
    );
    batch.chain_iter(chunk_data_iter);

    if protocol_version.between_inclusive(ProtocolVersion::V1_14, ProtocolVersion::V1_17_1) {
        let light_iter = SpiralIterator::new(center_chunk.0, center_chunk.1, view_distance).map(
            move |(chunk_x, chunk_z)| {
                let packet = UpdateLightPacket::full_bright(chunk_x, chunk_z, protocol_version);
                PacketRegistry::UpdateLight(Box::new(packet))
            },
        );
        batch.chain_iter(light_iter);
    }
    Ok(())
}

impl From<TryFromIntError> for PacketHandlerError {
    fn from(_: TryFromIntError) -> Self {
        Self::custom("failed to cast int")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::batch::BatchStream;
    use futures::StreamExt;
    use minecraft_protocol::prelude::Direction;

    fn server_state() -> ServerState {
        let mut builder = ServerState::builder();
        builder.view_distance(0).welcome_message("Hello, World!");
        builder.build().unwrap()
    }

    async fn assert_play_state(batch: &mut BatchStream) {
        batch.assert_client_state(State::Play).await;
        batch.assert_server_state(State::Play).await;
    }

    fn client(protocol: ProtocolVersion) -> ClientState {
        let mut cs = ClientState::default();
        cs.set_protocol_version(protocol);
        let previous_state = if protocol.supports_configuration_state() {
            State::Configuration
        } else {
            State::Login
        };
        cs.set_state(Direction::Clientbound, previous_state);
        cs.set_state(Direction::Serverbound, previous_state);
        cs
    }

    #[tokio::test]
    async fn test_v1_20_3_play_packets() {
        // Given
        let mut client_state = client(ProtocolVersion::V1_20_3);
        let server_state = server_state();
        let mut batch = Batch::new();

        // When
        send_play_packets(&mut batch, &mut client_state, &server_state).unwrap();
        let mut batch = batch.into_stream();

        // Then
        assert_play_state(&mut batch).await;
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Login(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ClientBoundPlayerAbilities(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetDefaultSpawnPosition(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SynchronizePlayerPosition(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Commands(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SystemChatMessage(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::UpdateTime(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetEntityMetadata(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::GameEvent(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetCenterChunk(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ChunkDataAndUpdateLight(_)
        ));
        assert!(batch.next().await.is_none());
    }

    #[tokio::test]
    async fn test_v1_19_play_packets() {
        // Given
        let mut client_state = client(ProtocolVersion::V1_19);
        let server_state = server_state();
        let mut batch = Batch::new();

        // When
        send_play_packets(&mut batch, &mut client_state, &server_state).unwrap();
        let mut batch = batch.into_stream();

        // Then
        assert_play_state(&mut batch).await;
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Login(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ClientBoundPlayerAbilities(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetDefaultSpawnPosition(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SynchronizePlayerPosition(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Commands(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::PlayClientBoundPluginMessage(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SystemChatMessage(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::UpdateTime(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetEntityMetadata(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetCenterChunk(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ChunkDataAndUpdateLight(_)
        ));
        assert!(batch.next().await.is_none());
    }

    #[tokio::test]
    async fn test_v1_14_play_packets() {
        // Given
        let mut client_state = client(ProtocolVersion::V1_14);
        let server_state = server_state();
        let mut batch = Batch::new();

        // When
        send_play_packets(&mut batch, &mut client_state, &server_state).unwrap();
        let mut batch = batch.into_stream();

        // Then
        assert_play_state(&mut batch).await;
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Login(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ClientBoundPlayerAbilities(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SynchronizePlayerPosition(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Commands(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::PlayClientBoundPluginMessage(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::LegacyChatMessage(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::UpdateTime(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetEntityMetadata(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ChunkDataAndUpdateLight(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::UpdateLight(_)
        ));
        assert!(batch.next().await.is_none());
    }

    #[tokio::test]
    async fn test_v1_13_play_packets() {
        // Given
        let mut client_state = client(ProtocolVersion::V1_13);
        let server_state = server_state();
        let mut batch = Batch::new();

        // When
        send_play_packets(&mut batch, &mut client_state, &server_state).unwrap();
        let mut batch = batch.into_stream();

        // Then
        assert_play_state(&mut batch).await;
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Login(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ClientBoundPlayerAbilities(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SynchronizePlayerPosition(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Commands(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::PlayClientBoundPluginMessage(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::LegacyChatMessage(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::UpdateTime(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetEntityMetadata(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ChunkDataAndUpdateLight(_)
        ));
        assert!(batch.next().await.is_none());
    }

    #[tokio::test]
    async fn test_pre_modern_play_packets() {
        // Given
        let mut client_state = client(ProtocolVersion::V1_12_2);
        let server_state = server_state();
        let mut batch = Batch::new();

        // When
        send_play_packets(&mut batch, &mut client_state, &server_state).unwrap();
        let mut batch = batch.into_stream();

        // Then
        assert_play_state(&mut batch).await;
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::Login(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::ClientBoundPlayerAbilities(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SynchronizePlayerPosition(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::LegacyChatMessage(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::UpdateTime(_)
        ));
        assert!(matches!(
            batch.next().await.unwrap().unwrap_packet(),
            PacketRegistry::SetEntityMetadata(_)
        ));
        assert!(batch.next().await.is_none());
    }
}
