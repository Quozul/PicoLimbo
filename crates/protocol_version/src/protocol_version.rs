use protocol_version_macro::Pvn;
use std::cmp::PartialEq;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Pvn)]
#[repr(i32)]
pub enum ProtocolVersion {
    #[default]
    #[pvn(known_packs = ["26.4.1"], humanized = "26.4.1")]
    V26_4_1 = 779,
    #[pvn(known_packs = ["26.4"], humanized = "26.4")]
    V26_4 = 778,
    #[pvn(known_packs = ["26.3"], humanized = "26.3")]
    V26_3 = 777,
    #[pvn(known_packs = ["26.2"])]
    V26_2 = 776,
    #[pvn(known_packs = ["26.1", "26.1.1", "26.1.2"])]
    V26_1 = 775,
    #[pvn(packets = V1_21_9, known_packs = ["1.21.11"])]
    V1_21_11 = 774,
    #[pvn(data = V1_21_6, known_packs = ["1.21.9", "1.21.10"])]
    V1_21_9 = 773,
    #[pvn(packets = V1_21_6, data = V1_21_6, known_packs = ["1.21.7", "1.21.8"])]
    V1_21_7 = 772,
    #[pvn(known_packs = ["1.21.6"])]
    V1_21_6 = 771,
    #[pvn(known_packs = ["1.21.5"])]
    V1_21_5 = 770,
    #[pvn(known_packs = ["1.21.4"])]
    V1_21_4 = 769,
    /// Docs: https://minecraft.wiki/w/Java_Edition_protocol/Packets?oldid=2780220
    #[pvn(known_packs = ["1.21.2", "1.21.3"])]
    V1_21_2 = 768,
    #[pvn(known_packs = ["1.21", "1.21.1"])]
    V1_21 = 767,

    #[pvn(known_packs = ["1.20.5", "1.20.6"])]
    V1_20_5 = 766,
    #[pvn(data = V1_20_2)]
    V1_20_3 = 765,
    V1_20_2 = 764,
    V1_20 = 763,

    V1_19_4 = 762,
    #[pvn(data = V1_19)]
    V1_19_3 = 761,
    #[pvn(data = V1_19)]
    V1_19_1 = 760,
    V1_19 = 759,

    #[pvn(packets = V1_18)]
    V1_18_2 = 758,
    V1_18 = 757,

    #[pvn(packets = V1_17, data = V1_17)]
    V1_17_1 = 756,
    V1_17 = 755,

    #[pvn(packets = V1_16_2, data = V1_16_2)]
    V1_16_4 = 754,
    #[pvn(packets = V1_16_2, data = V1_16_2)]
    V1_16_3 = 753,
    V1_16_2 = 751,
    #[pvn(packets = V1_16, data = V1_16)]
    V1_16_1 = 736,
    V1_16 = 735,

    #[pvn(packets = V1_15)]
    V1_15_2 = 578,
    #[pvn(packets = V1_15)]
    V1_15_1 = 575,
    V1_15 = 573,

    #[pvn(packets = V1_14)]
    V1_14_4 = 498,
    #[pvn(packets = V1_14)]
    V1_14_3 = 490,
    #[pvn(packets = V1_14)]
    V1_14_2 = 485,
    #[pvn(packets = V1_14)]
    V1_14_1 = 480,
    V1_14 = 477,

    #[pvn(packets = V1_13)]
    V1_13_2 = 404,
    #[pvn(packets = V1_13)]
    V1_13_1 = 401,
    V1_13 = 393,

    #[pvn(packets = V1_12_1)]
    V1_12_2 = 340,
    V1_12_1 = 338,
    V1_12 = 335,

    #[pvn(packets = V1_11)]
    V1_11_1 = 316,
    V1_11 = 315,

    V1_10 = 210,

    V1_9_3 = 110,
    #[pvn(packets = V1_9)]
    V1_9_2 = 109,
    #[pvn(packets = V1_9)]
    V1_9_1 = 108,
    V1_9 = 107,

    V1_8 = 47,

    #[pvn(packets = V1_7_2)]
    V1_7_6 = 5,
    V1_7_2 = 4,

    /// A special value to represent any protocol version.
    Any = -1,

    /// A special value to represent an unknown protocol version.
    #[pvn(packets = Any)]
    Unsupported = -2,
}

impl ProtocolVersion {
    #[inline]
    pub fn between_inclusive(&self, min_version: Self, max_version: Self) -> bool {
        self >= &min_version && self <= &max_version
    }

    #[inline]
    pub fn is_after_inclusive(&self, other: Self) -> bool {
        self >= &other
    }

    #[inline]
    pub fn is_before_inclusive(&self, max_version: Self) -> bool {
        self <= &max_version
    }

    #[inline]
    pub fn supports_configuration_state(&self) -> bool {
        self.is_after_inclusive(ProtocolVersion::V1_20_2)
    }

    #[inline]
    pub fn is_modern(&self) -> bool {
        self.is_after_inclusive(ProtocolVersion::V1_13)
    }

    #[inline]
    pub fn has_registries(&self) -> bool {
        self.is_after_inclusive(ProtocolVersion::V1_16)
    }

    #[inline]
    pub fn is_any(&self) -> bool {
        *self == Self::Any
    }

    #[inline]
    pub fn is_unsupported(&self) -> bool {
        *self == Self::Unsupported
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_version_ordering() {
        let v1_21 = ProtocolVersion::V1_21;
        let v1_21_2 = ProtocolVersion::V1_21_2;
        let v1_21_4 = ProtocolVersion::V1_21_4;

        assert!(v1_21 < v1_21_2);
        assert!(v1_21_2 < v1_21_4);
        assert!(v1_21_4 > v1_21_2);
        assert_eq!(v1_21_4, v1_21_4);
        assert_ne!(v1_21_2, v1_21_4);
    }

    #[test]
    fn test_reports() {
        let v1_7_6 = ProtocolVersion::V1_7_6;
        let v1_7_2 = ProtocolVersion::V1_7_2;

        assert_eq!(v1_7_6.packets(), v1_7_2);
        assert_eq!(v1_7_2.packets(), v1_7_2);
    }

    #[test]
    fn test_unknown_versions_fall_back_to_latest() {
        // A snapshot/pre-release newer than the latest known one.
        assert_eq!(ProtocolVersion::from(i32::MAX), ProtocolVersion::latest());
        // A brand-new stable release (the number right after the latest stable),
        // served with the latest implementation until support is added.
        assert_eq!(ProtocolVersion::from(999), ProtocolVersion::latest());
    }

    #[test]
    fn test_v26_4_1_stable_is_supported() {
        // The stable 26.4.1 release uses protocol 779, unlike the
        // 26.4.1-rc-4 development version which used the dev protocol
        // number 1073742181 (30th bit set).
        assert_eq!(
            ProtocolVersion::try_from(779).unwrap(),
            ProtocolVersion::V26_4_1
        );
        assert_eq!(ProtocolVersion::from(779), ProtocolVersion::V26_4_1);
        assert_eq!(ProtocolVersion::latest(), ProtocolVersion::V26_4_1);
        assert_eq!(ProtocolVersion::V26_4_1.humanize(), "26.4.1");
        assert_eq!(ProtocolVersion::V26_4_1.known_packs(), &["26.4.1"]);
    }

    #[test]
    fn test_unknown_versions_older_than_everything_fall_back_to_oldest() {
        assert_eq!(ProtocolVersion::from(3), ProtocolVersion::oldest());
    }

    #[test]
    fn test_strict_lookup_rejects_unknown_versions() {
        // The path used when `allow_unsupported_versions` is disabled.
        assert!(ProtocolVersion::try_from(999).is_err());
    }

    #[test]
    fn oldest() {
        let oldest = ProtocolVersion::oldest();
        let v1_7_2 = ProtocolVersion::V1_7_2;

        assert_eq!(oldest, v1_7_2);
    }
}
